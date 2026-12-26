//! Panel principal con resumen de datos y accesos a las secciones CRUD.

use std::sync::Arc;

use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::{bloqueante, mensaje_error, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::CapacidadLaboratorio;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

pub async fn index(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<Value, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let trabajos = repositorio.obtener_trabajos()?;
        let clinicas = repositorio.obtener_clinicas()?;
        let dentistas = repositorio.obtener_dentistas()?;
        let pacientes = repositorio.obtener_pacientes()?;
        let trabajadores = repositorio.obtener_trabajadores()?;

        let mut capacidad = CapacidadLaboratorio::new();
        for trabajo in &trabajos {
            capacidad.registrar_trabajo(trabajo.clone())?;
        }
        let activos = capacidad.contar_activos();
        let activos_fija = capacidad.contar_activos_por_tipo("FIJA")?;
        let activos_removible = capacidad.contar_activos_por_tipo("REMOVIBLE")?;
        let tecnicos = trabajadores
            .iter()
            .filter(|trabajador| trabajador.es_tecnico())
            .count();

        Ok(json!({
            "total_trabajos": capacidad.trabajos().len(),
            "activos": activos,
            "max_activos": CapacidadLaboratorio::MAX_TRABAJOS_ACTIVOS,
            "activos_fija": activos_fija,
            "max_fija": CapacidadLaboratorio::MAX_PROTESIS_FIJA,
            "activos_removible": activos_removible,
            "max_removible": CapacidadLaboratorio::MAX_PROTESIS_REMOVIBLE,
            "clinicas": clinicas.len(),
            "dentistas": dentistas.len(),
            "pacientes": pacientes.len(),
            "trabajadores": trabajadores.len(),
            "tecnicos": tecnicos,
        }))
    })
    .await;

    match resultado {
        Ok(stats) => render::renderizar(
            &estado,
            "dashboard.html",
            json!({
                "titulo": "Panel principal",
                "nav": "inicio",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "stats": stats,
            }),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar el panel",
            &mensaje_error(&error),
        ),
    }
}
