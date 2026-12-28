//! CRUD HTTP de trabajadores (incluye técnicos, secretaría, administración y transporte).

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::concurrency::huella_trabajador;
use super::forms::{parsear_i32, siguiente_id, FormTrabajador, FormVersion};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::constants::FuncionTrabajador;
use crate::model::Trabajador;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

fn funciones() -> Vec<Value> {
    FuncionTrabajador::TODAS
        .iter()
        .map(|funcion| json!({ "valor": funcion.nombre(), "texto": funcion.nombre() }))
        .collect()
}

fn formulario_desde_trabajador(trabajador: &Trabajador) -> FormTrabajador {
    FormTrabajador {
        id: trabajador.id().to_string(),
        nombre_completo: trabajador.nombre_completo().to_string(),
        funcion: trabajador.funcion().nombre().to_string(),
        _csrf: String::new(),
        version: huella_trabajador(trabajador),
    }
}

fn render_formulario(
    estado: &AppState,
    sesion: &SesionActual,
    formulario: &FormTrabajador,
    es_edicion: bool,
    error: Option<String>,
    estado_http: StatusCode,
) -> Response {
    render::renderizar_estado(
        estado,
        "trabajador_form.html",
        json!({
            "titulo": if es_edicion { "Editar trabajador" } else { "Nuevo trabajador" },
            "nav": "trabajadores",
            "usuario": sesion.usuario,
            "csrf": sesion.csrf,
            "flash": estado.tomar_flash(&sesion.token),
            "form": formulario,
            "es_edicion": es_edicion,
            "funciones": funciones(),
            "error": error,
        }),
        estado_http,
    )
}

pub async fn listar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<Vec<Value>, PersistenciaError> {
        let trabajadores = LaboratorioRepositoryImpl::new().obtener_trabajadores()?;
        Ok(trabajadores
            .iter()
            .map(|trabajador| {
                json!({
                    "id": trabajador.id(),
                    "nombre_completo": trabajador.nombre_completo(),
                    "funcion": trabajador.funcion().nombre(),
                    "es_tecnico": trabajador.es_tecnico(),
                    "huella": huella_trabajador(trabajador),
                })
            })
            .collect())
    })
    .await;

    match resultado {
        Ok(trabajadores) => render::renderizar(
            &estado,
            "trabajadores_lista.html",
            json!({
                "titulo": "Trabajadores y técnicos",
                "nav": "trabajadores",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "trabajadores": trabajadores,
            }),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar los trabajadores",
            &mensaje_error(&error),
        ),
    }
}

pub async fn nuevo(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<i32, PersistenciaError> {
        let trabajadores = LaboratorioRepositoryImpl::new().obtener_trabajadores()?;
        Ok(siguiente_id(
            trabajadores.iter().map(|trabajador| trabajador.id()),
        ))
    })
    .await;

    match resultado {
        Ok(id) => {
            let formulario = FormTrabajador {
                id: id.to_string(),
                funcion: FuncionTrabajador::TECNICO.nombre().to_string(),
                ..FormTrabajador::default()
            };
            render_formulario(&estado, &sesion, &formulario, false, None, StatusCode::OK)
        }
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al preparar el formulario",
            &mensaje_error(&error),
        ),
    }
}

pub async fn crear(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Form(formulario): Form<FormTrabajador>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let datos = formulario.clone();
    let resultado = bloqueante(move || -> Result<(), PersistenciaError> {
        let id = parsear_i32(&datos.id, "El ID del trabajador debe ser un número entero.")?;
        let funcion = FuncionTrabajador::desde_texto(&datos.funcion)?;
        let trabajador = Trabajador::new(id, &datos.nombre_completo, funcion)?;
        LaboratorioRepositoryImpl::new().insertar_trabajador(&trabajador)?;
        Ok(())
    })
    .await;

    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "exito",
            "Trabajador creado correctamente.",
        ),
        Err(error) => render_formulario(
            &estado,
            &sesion,
            &formulario,
            false,
            Some(mensaje_error(&error)),
            StatusCode::OK,
        ),
    }
}

pub async fn editar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
) -> Response {
    let resultado =
        bloqueante(move || LaboratorioRepositoryImpl::new().obtener_trabajador_por_id(id)).await;

    match resultado {
        Ok(Some(trabajador)) => {
            let formulario = formulario_desde_trabajador(&trabajador);
            render_formulario(&estado, &sesion, &formulario, true, None, StatusCode::OK)
        }
        Ok(None) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Trabajador no encontrado",
            "No existe un trabajador con el identificador indicado.",
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar el trabajador",
            &mensaje_error(&error),
        ),
    }
}

pub async fn actualizar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormTrabajador>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual =
        match bloqueante(move || LaboratorioRepositoryImpl::new().obtener_trabajador_por_id(id))
            .await
        {
            Ok(actual) => actual,
            Err(error) => {
                return render::pagina_error(
                    &estado,
                    Some(&sesion.usuario),
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error al consultar el trabajador",
                    &mensaje_error(&error),
                )
            }
        };
    let Some(mut trabajador) = actual else {
        return render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Trabajador no encontrado",
            "El trabajador que desea actualizar ya no existe.",
        );
    };

    if formulario.version != huella_trabajador(&trabajador) {
        let actualizado = formulario_desde_trabajador(&trabajador);
        return render_formulario(
            &estado,
            &sesion,
            &actualizado,
            true,
            Some(
                "El trabajador fue modificado por otro usuario. Revise los datos actuales y vuelva a intentar."
                    .to_string(),
            ),
            StatusCode::CONFLICT,
        );
    }

    let funcion = match FuncionTrabajador::desde_texto(&formulario.funcion) {
        Ok(funcion) => funcion,
        Err(error) => {
            return render_formulario(
                &estado,
                &sesion,
                &formulario,
                true,
                Some(error.mensaje().to_string()),
                StatusCode::OK,
            )
        }
    };
    if let Err(error) = trabajador.set_nombre_completo(&formulario.nombre_completo) {
        return render_formulario(
            &estado,
            &sesion,
            &formulario,
            true,
            Some(error.mensaje().to_string()),
            StatusCode::OK,
        );
    }
    trabajador.set_funcion(funcion);

    match bloqueante(move || LaboratorioRepositoryImpl::new().actualizar_trabajador(&trabajador))
        .await
    {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "exito",
            "Trabajador actualizado correctamente.",
        ),
        Err(error) => render_formulario(
            &estado,
            &sesion,
            &formulario,
            true,
            Some(mensaje_error(&error)),
            StatusCode::OK,
        ),
    }
}

pub async fn eliminar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormVersion>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual =
        match bloqueante(move || LaboratorioRepositoryImpl::new().obtener_trabajador_por_id(id))
            .await
        {
            Ok(actual) => actual,
            Err(error) => {
                return redirigir(
                    &estado,
                    &sesion,
                    "/trabajadores",
                    "error",
                    mensaje_error(&error),
                )
            }
        };
    let Some(trabajador) = actual else {
        return redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "error",
            "El trabajador ya no existe.",
        );
    };
    if formulario.version != huella_trabajador(&trabajador) {
        return redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "error",
            "El trabajador fue modificado por otro usuario. Revise la lista antes de eliminarlo.",
        );
    }

    match bloqueante(move || LaboratorioRepositoryImpl::new().eliminar_trabajador(id)).await {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "exito",
            "Trabajador eliminado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            "/trabajadores",
            "error",
            format!(
                "No se pudo eliminar el trabajador: {}",
                mensaje_error(&error)
            ),
        ),
    }
}
