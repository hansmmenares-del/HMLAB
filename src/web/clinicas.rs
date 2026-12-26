//! CRUD HTTP de clínicas dentales.

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::concurrency::huella_clinica;
use super::forms::{parsear_i32, siguiente_id, valor_opcional, FormClinica, FormVersion};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::constants::EstadoTrabajo;
use crate::model::ClinicaDental;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

fn formulario_desde_clinica(clinica: &ClinicaDental) -> FormClinica {
    FormClinica {
        id: clinica.id().to_string(),
        razon_social: clinica.razon_social().to_string(),
        direccion: clinica.direccion().to_string(),
        comuna: clinica.comuna().to_string(),
        telefono: clinica.telefono().unwrap_or("").to_string(),
        _csrf: String::new(),
        version: huella_clinica(clinica),
    }
}

fn render_formulario(
    estado: &AppState,
    sesion: &SesionActual,
    formulario: &FormClinica,
    es_edicion: bool,
    error: Option<String>,
    estado_http: StatusCode,
) -> Response {
    render::renderizar_estado(
        estado,
        "clinica_form.html",
        json!({
            "titulo": if es_edicion { "Editar clínica" } else { "Nueva clínica" },
            "nav": "clinicas",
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
        let clinicas = repositorio.obtener_clinicas()?;
        let trabajos = repositorio.obtener_trabajos()?;
        let mut filas = Vec::with_capacity(clinicas.len());
        for mut clinica in clinicas {
            let clinica_id = clinica.id();
            for trabajo in trabajos
                .iter()
                .filter(|trabajo| trabajo.clinica().id() == clinica_id)
            {
                clinica.registrar_trabajo(trabajo)?;
            }
            let activos = repositorio.contar_trabajos_activos_por_clinica(clinica.id())?;
            let codigos_activos: Vec<&str> = clinica
                .trabajos()
                .iter()
                .filter(|trabajo| trabajo.estado() != EstadoTrabajo::ENTREGADO)
                .map(|trabajo| trabajo.codigo())
                .collect();
            filas.push(json!({
                "id": clinica.id(),
                "razon_social": clinica.razon_social(),
                "direccion": clinica.direccion(),
                "comuna": clinica.comuna(),
                "telefono": clinica.telefono().unwrap_or(""),
                "dentistas": clinica.dentistas().len(),
                "activos": activos,
                "max_activos": ClinicaDental::MAX_TRABAJOS_ACTIVOS,
                "codigos_activos": codigos_activos,
                "huella": huella_clinica(&clinica),
            }));
        }
        Ok(filas)
    })
    .await;

    match resultado {
        Ok(clinicas) => render::renderizar(
            &estado,
            "clinicas_lista.html",
            json!({
                "titulo": "Clínicas",
                "nav": "clinicas",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "clinicas": clinicas,
            }),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar las clínicas",
            &mensaje_error(&error),
        ),
    }
}

pub async fn nueva(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<i32, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let clinicas = repositorio.obtener_clinicas()?;
        Ok(siguiente_id(clinicas.iter().map(|clinica| clinica.id())))
    })
    .await;

    match resultado {
        Ok(id) => {
            let formulario = FormClinica {
                id: id.to_string(),
                ..FormClinica::default()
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
    Form(formulario): Form<FormClinica>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let datos = formulario.clone();
    let resultado = bloqueante(move || -> Result<(), PersistenciaError> {
        let id = parsear_i32(&datos.id, "El ID de la clínica debe ser un número entero.")?;
        let clinica = ClinicaDental::new(
            id,
            &datos.razon_social,
            &datos.direccion,
            &datos.comuna,
            valor_opcional(&datos.telefono),
        )?;
        let repositorio = LaboratorioRepositoryImpl::new();
        repositorio.insertar_clinica(&clinica)?;
        Ok(())
    })
    .await;

    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "exito",
            "Clínica creada correctamente.",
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
    let resultado = bloqueante(move || -> Result<Option<ClinicaDental>, PersistenciaError> {
        LaboratorioRepositoryImpl::new().obtener_clinica_por_id(id)
    })
    .await;

    match resultado {
        Ok(Some(clinica)) => {
            let formulario = formulario_desde_clinica(&clinica);
            render_formulario(&estado, &sesion, &formulario, true, None, StatusCode::OK)
        }
        Ok(None) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Clínica no encontrada",
            "No existe una clínica con el identificador indicado.",
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar la clínica",
            &mensaje_error(&error),
        ),
    }
}

pub async fn actualizar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormClinica>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual = match bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_clinica_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al consultar la clínica",
                &mensaje_error(&error),
            )
        }
    };
    let Some(mut clinica) = actual else {
        return render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Clínica no encontrada",
            "La clínica que desea actualizar ya no existe.",
        );
    };

    if formulario.version != huella_clinica(&clinica) {
        let actualizado = formulario_desde_clinica(&clinica);
        return render_formulario(
            &estado,
            &sesion,
            &actualizado,
            true,
            Some(
                "La clínica fue modificada por otro usuario. Revise los datos actuales y vuelva a intentar."
                    .to_string(),
            ),
            StatusCode::CONFLICT,
        );
    }

    if let Err(error) = clinica
        .set_razon_social(&formulario.razon_social)
        .and_then(|_| clinica.set_direccion(&formulario.direccion))
        .and_then(|_| clinica.set_comuna(&formulario.comuna))
    {
        return render_formulario(
            &estado,
            &sesion,
            &formulario,
            true,
            Some(error.mensaje().to_string()),
            StatusCode::OK,
        );
    }
    clinica.set_telefono(valor_opcional(&formulario.telefono));

    match bloqueante(move || {
        LaboratorioRepositoryImpl::new().actualizar_clinica(&clinica)
    })
    .await
    {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "exito",
            "Clínica actualizada correctamente.",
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
        LaboratorioRepositoryImpl::new().obtener_clinica_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return redirigir(
                &estado,
                &sesion,
                "/clinicas",
                "error",
                mensaje_error(&error),
            )
        }
    };
    let Some(clinica) = actual else {
        return redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "error",
            "La clínica ya no existe.",
        );
    };
    if formulario.version != huella_clinica(&clinica) {
        return redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "error",
            "La clínica fue modificada por otro usuario. Revise la lista antes de eliminarla.",
        );
    }

    match bloqueante(move || {
        LaboratorioRepositoryImpl::new().eliminar_clinica(id)
    })
    .await
    {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "exito",
            "Clínica eliminada correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            "/clinicas",
            "error",
            format!("No se pudo eliminar la clínica: {}", mensaje_error(&error)),
        ),
    }
}

