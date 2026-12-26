//! CRUD HTTP de pacientes.

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::concurrency::huella_paciente;
use super::forms::{parsear_i32, siguiente_id, FormPaciente, FormVersion};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::Paciente;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

fn formulario_desde_paciente(paciente: &Paciente) -> FormPaciente {
    FormPaciente {
        id: paciente.id().to_string(),
        identificador_clinica: paciente.identificador_clinica().to_string(),
        nombre_completo: paciente.nombre_completo().to_string(),
        _csrf: String::new(),
        version: huella_paciente(paciente),
    }
}

fn render_formulario(
    estado: &AppState,
    sesion: &SesionActual,
    formulario: &FormPaciente,
    es_edicion: bool,
    error: Option<String>,
    estado_http: StatusCode,
) -> Response {
    render::renderizar_estado(
        estado,
        "paciente_form.html",
        json!({
            "titulo": if es_edicion { "Editar paciente" } else { "Nuevo paciente" },
            "nav": "pacientes",
            "usuario": sesion.usuario,
            "csrf": sesion.csrf,
            "flash": estado.tomar_flash(&sesion.token),
            "form": formulario,
            "es_edicion": es_edicion,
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
        let repositorio = LaboratorioRepositoryImpl::new();
        let pacientes = repositorio.obtener_pacientes()?;
        Ok(pacientes
            .iter()
            .map(|paciente| {
                json!({
                    "id": paciente.id(),
                    "identificador_clinica": paciente.identificador_clinica(),
                    "nombre_completo": paciente.nombre_completo(),
                    "huella": huella_paciente(paciente),
                })
            })
            .collect())
    })
    .await;

    match resultado {
        Ok(pacientes) => render::renderizar(
            &estado,
            "pacientes_lista.html",
            json!({
                "titulo": "Pacientes",
                "nav": "pacientes",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "pacientes": pacientes,
            }),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar los pacientes",
            &mensaje_error(&error),
        ),
    }
}

pub async fn nuevo(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<i32, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let pacientes = repositorio.obtener_pacientes()?;
        Ok(siguiente_id(pacientes.iter().map(|paciente| paciente.id())))
    })
    .await;

    match resultado {
        Ok(id) => {
            let formulario = FormPaciente {
                id: id.to_string(),
                ..FormPaciente::default()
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
    Form(formulario): Form<FormPaciente>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let datos = formulario.clone();
    let resultado = bloqueante(move || -> Result<(), PersistenciaError> {
        let id = parsear_i32(&datos.id, "El ID del paciente debe ser un número entero.")?;
        let paciente = Paciente::new(
            id,
            &datos.identificador_clinica,
            &datos.nombre_completo,
        )?;
        LaboratorioRepositoryImpl::new().insertar_paciente(&paciente)?;
        Ok(())
    })
    .await;

    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "exito",
            "Paciente creado correctamente.",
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
    let resultado = bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_paciente_por_id(id)
    })
    .await;

    match resultado {
        Ok(Some(paciente)) => {
            let formulario = formulario_desde_paciente(&paciente);
            render_formulario(&estado, &sesion, &formulario, true, None, StatusCode::OK)
        }
        Ok(None) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Paciente no encontrado",
            "No existe un paciente con el identificador indicado.",
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar el paciente",
            &mensaje_error(&error),
        ),
    }
}

pub async fn actualizar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormPaciente>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual = match bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_paciente_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al consultar el paciente",
                &mensaje_error(&error),
            )
        }
    };
    let Some(paciente) = actual else {
        return render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Paciente no encontrado",
            "El paciente que desea actualizar ya no existe.",
        );
    };

    if formulario.version != huella_paciente(&paciente) {
        let actualizado = formulario_desde_paciente(&paciente);
        return render_formulario(
            &estado,
            &sesion,
            &actualizado,
            true,
            Some(
                "El paciente fue modificado por otro usuario. Revise los datos actuales y vuelva a intentar."
                    .to_string(),
            ),
            StatusCode::CONFLICT,
        );
    }

    let datos = formulario.clone();
    let resultado = bloqueante(move || -> Result<(), PersistenciaError> {
        let paciente = Paciente::new(
            id,
            &datos.identificador_clinica,
            &datos.nombre_completo,
        )?;
        LaboratorioRepositoryImpl::new().actualizar_paciente(&paciente)?;
        Ok(())
    })
    .await;

    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "exito",
            "Paciente actualizado correctamente.",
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

    let actual = match bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_paciente_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return redirigir(
                &estado,
                &sesion,
                "/pacientes",
                "error",
                mensaje_error(&error),
            )
        }
    };
    let Some(paciente) = actual else {
        return redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "error",
            "El paciente ya no existe.",
        );
    };
    if formulario.version != huella_paciente(&paciente) {
        return redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "error",
            "El paciente fue modificado por otro usuario. Revise la lista antes de eliminarlo.",
        );
    }

    match bloqueante(move || {
        LaboratorioRepositoryImpl::new().eliminar_paciente(id)
    })
    .await
    {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "exito",
            "Paciente eliminado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            "/pacientes",
            "error",
            format!("No se pudo eliminar el paciente: {}", mensaje_error(&error)),
        ),
    }
}
