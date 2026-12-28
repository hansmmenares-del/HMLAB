//! Asignación, reemplazo y eliminación de técnicos de un trabajo dental.

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::forms::{
    parsear_i32, tecnico_json, trabajo_detalle, FormAccionTecnico, FormReemplazarTecnico,
};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::{Trabajador, TrabajoDental};
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

pub async fn ver(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
) -> Response {
    let resultado = bloqueante(
        move || -> Result<Option<(TrabajoDental, Vec<Trabajador>)>, PersistenciaError> {
            let repositorio = LaboratorioRepositoryImpl::new();
            let Some(trabajo) = repositorio.obtener_trabajo_por_id(id)? else {
                return Ok(None);
            };
            let trabajadores = repositorio.obtener_trabajadores()?;
            Ok(Some((trabajo, trabajadores)))
        },
    )
    .await;

    match resultado {
        Ok(Some((trabajo, trabajadores))) => {
            let asignados: Vec<Value> = trabajo.tecnicos().iter().map(tecnico_json).collect();
            let disponibles: Vec<Value> = trabajadores
                .iter()
                .filter(|trabajador| trabajador.es_tecnico())
                .map(|trabajador| {
                    json!({
                        "id": trabajador.id(),
                        "nombre": trabajador.nombre_completo(),
                        "asignado": trabajo.tecnicos().iter().any(|asignado| asignado.id() == trabajador.id()),
                    })
                })
                .collect();

            render::renderizar(
                &estado,
                "tecnicos.html",
                json!({
                    "titulo": format!("Técnicos del trabajo {}", trabajo.codigo()),
                    "nav": "trabajos",
                    "usuario": sesion.usuario,
                    "csrf": sesion.csrf,
                    "flash": estado.tomar_flash(&sesion.token),
                    "trabajo": trabajo_detalle(&trabajo),
                    "asignados": asignados,
                    "disponibles": disponibles,
                }),
            )
        }
        Ok(None) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Trabajo no encontrado",
            "No existe un trabajo dental con el identificador indicado.",
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar los técnicos",
            &mensaje_error(&error),
        ),
    }
}

pub async fn agregar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormAccionTecnico>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let destino = format!("/trabajos/{id}/tecnicos");
    let trabajador_id = match parsear_i32(
        &formulario.trabajador_id,
        "Seleccione un técnico válido para asignar.",
    ) {
        Ok(valor) => valor,
        Err(error) => return redirigir(&estado, &sesion, &destino, "error", mensaje_error(&error)),
    };

    let _escritura = estado.escritura.lock().await;
    let resultado =
        bloqueante(move || LaboratorioRepositoryImpl::new().asignar_tecnico(id, trabajador_id))
            .await;
    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            &destino,
            "exito",
            "Técnico asignado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            &destino,
            "error",
            format!("No se pudo asignar el técnico: {}", mensaje_error(&error)),
        ),
    }
}

pub async fn reemplazar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormReemplazarTecnico>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let destino = format!("/trabajos/{id}/tecnicos");
    let actual_id = match parsear_i32(
        &formulario.tecnico_actual_id,
        "Seleccione el técnico asignado que desea reemplazar.",
    ) {
        Ok(valor) => valor,
        Err(error) => return redirigir(&estado, &sesion, &destino, "error", mensaje_error(&error)),
    };
    let nuevo_id = match parsear_i32(&formulario.nuevo_tecnico_id, "Seleccione el nuevo técnico.")
    {
        Ok(valor) => valor,
        Err(error) => return redirigir(&estado, &sesion, &destino, "error", mensaje_error(&error)),
    };

    let _escritura = estado.escritura.lock().await;
    let resultado = bloqueante(move || {
        LaboratorioRepositoryImpl::new().reemplazar_tecnico(id, actual_id, nuevo_id)
    })
    .await;
    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            &destino,
            "exito",
            "Técnico reemplazado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            &destino,
            "error",
            format!(
                "No se pudo reemplazar el técnico: {}",
                mensaje_error(&error)
            ),
        ),
    }
}

pub async fn eliminar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormAccionTecnico>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let destino = format!("/trabajos/{id}/tecnicos");
    let trabajador_id = match parsear_i32(
        &formulario.trabajador_id,
        "Seleccione un técnico asignado para eliminar.",
    ) {
        Ok(valor) => valor,
        Err(error) => return redirigir(&estado, &sesion, &destino, "error", mensaje_error(&error)),
    };

    let _escritura = estado.escritura.lock().await;
    let resultado =
        bloqueante(move || LaboratorioRepositoryImpl::new().eliminar_tecnico(id, trabajador_id))
            .await;
    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            &destino,
            "exito",
            "Técnico eliminado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            &destino,
            "error",
            format!("No se pudo eliminar el técnico: {}", mensaje_error(&error)),
        ),
    }
}
