//! CRUD HTTP de trabajos dentales (prótesis fijas y removibles).

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::concurrency::huella_trabajo;
use super::forms::{
    opciones_formulario_trabajo, sugerencias_formulario, trabajo_detalle, trabajo_resumen,
    FormTrabajo, FormVersion,
};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::controller::{DatosFormularioTrabajo, PrimaryController, SecondaryController};
use crate::dao::PersistenciaError;
use crate::model::constants::EstadoTrabajo;
use crate::model::{ErrorDominio, TrabajoDental};
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FiltrosTrabajo {
    pub q: String,
    pub estado: String,
    pub tipo: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct TipoQuery {
    pub tipo: String,
}

enum ResultadoCreacion {
    Creado,
    Rechazado(PersistenciaError),
}

enum ResultadoEdicion {
    Actualizado,
    NoEncontrado,
    Conflicto(TrabajoDental),
    Rechazado(PersistenciaError),
}

enum ResultadoEstado {
    Actualizado(String),
    NoEncontrado,
    Conflicto,
}

enum ResultadoEliminacion {
    Eliminado(String),
    NoEncontrado,
    Conflicto,
    Error(PersistenciaError),
}

fn sugerencias_vacias() -> Value {
    json!({
        "pacientes": [],
        "clinicas": [],
        "dentistas": [],
        "trabajadores": [],
    })
}

async fn cargar_sugerencias() -> Result<Value, PersistenciaError> {
    bloqueante(|| {
        let repositorio = LaboratorioRepositoryImpl::new();
        sugerencias_formulario(&repositorio)
    })
    .await
}

fn render_formulario(
    estado: &AppState,
    sesion: &SesionActual,
    formulario: &FormTrabajo,
    es_edicion: bool,
    trabajo_id: Option<i32>,
    sugerencias: Value,
    error: Option<String>,
    estado_http: StatusCode,
) -> Response {
    render::renderizar_estado(
        estado,
        "trabajo_form.html",
        json!({
            "titulo": if es_edicion { "Editar trabajo dental" } else { "Nuevo trabajo dental" },
            "nav": "trabajos",
            "usuario": sesion.usuario,
            "csrf": sesion.csrf,
            "flash": estado.tomar_flash(&sesion.token),
            "form": formulario,
            "es_edicion": es_edicion,
            "trabajo_id": trabajo_id,
            "opciones": opciones_formulario_trabajo(),
            "sugerencias": sugerencias,
            "error": error,
        }),
        estado_http,
    )
}

pub async fn listar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Query(filtros): Query<FiltrosTrabajo>,
) -> Response {
    let texto = filtros.q.trim().to_string();
    let estado_filtro = filtros.estado.trim().to_string();
    let tipo_filtro = filtros.tipo.trim().to_uppercase();

    let texto_plantilla = texto.clone();
    let estado_plantilla = estado_filtro.clone();
    let tipo_plantilla = if tipo_filtro == "FIJA" || tipo_filtro == "REMOVIBLE" {
        tipo_filtro.clone()
    } else {
        String::new()
    };

    let resultado = bloqueante(
        move || -> Result<(Vec<Value>, String, usize, usize), PersistenciaError> {
            let repositorio = LaboratorioRepositoryImpl::new();
            let mut controlador = PrimaryController::new();
            controlador.inicializar()?;
            let capacidad = controlador.etiqueta_capacidad();
            let activos_fija = repositorio.contar_trabajos_activos_por_tipo("FIJA")? as usize;
            let activos_removible =
                repositorio.contar_trabajos_activos_por_tipo("REMOVIBLE")? as usize;

            controlador.establecer_busqueda(&texto);
            let estado = if estado_filtro.is_empty() {
                None
            } else {
                EstadoTrabajo::desde_texto(&estado_filtro).ok()
            };
            controlador.establecer_filtro_estado(estado);

            let trabajos: Vec<Value> = controlador
                .trabajos_filtrados()
                .into_iter()
                .filter(|trabajo| tipo_filtro.is_empty() || trabajo.tipo_codigo() == tipo_filtro)
                .map(trabajo_resumen)
                .collect();

            Ok((trabajos, capacidad, activos_fija, activos_removible))
        },
    )
    .await;

    match resultado {
        Ok((trabajos, capacidad, activos_fija, activos_removible)) => {
            let total = trabajos.len();
            render::renderizar(
                &estado,
                "trabajos_lista.html",
                json!({
                    "titulo": "Trabajos dentales",
                    "nav": "trabajos",
                    "usuario": sesion.usuario,
                    "csrf": sesion.csrf,
                    "flash": estado.tomar_flash(&sesion.token),
                    "trabajos": trabajos,
                    "total": total,
                    "q": texto_plantilla,
                    "estado_actual": estado_plantilla,
                    "tipo_actual": tipo_plantilla,
                    "estados": EstadoTrabajo::TODOS.iter().map(|e| e.nombre()).collect::<Vec<_>>(),
                    "capacidad": capacidad,
                    "activos_fija": activos_fija,
                    "activos_removible": activos_removible,
                }),
            )
        }
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar los trabajos",
            &mensaje_error(&error),
        ),
    }
}

pub async fn nuevo(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Query(tipo): Query<TipoQuery>,
) -> Response {
    let mut formulario = FormTrabajo::desde_datos(&DatosFormularioTrabajo::nuevo());
    let secuencia = bloqueante(|| {
        let repositorio = LaboratorioRepositoryImpl::new();
        let trabajos = repositorio.obtener_trabajos()?;
        let siguiente = trabajos
            .iter()
            .filter_map(|trabajo| {
                trabajo
                    .codigo()
                    .strip_prefix("LAB-")
                    .and_then(|numero| numero.parse::<i32>().ok())
            })
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let pacientes = repositorio.obtener_pacientes()?;
        let clinicas = repositorio.obtener_clinicas()?;
        let trabajadores = repositorio.obtener_trabajadores()?;
        let siguiente_paciente = pacientes.iter().map(|v| v.id()).max().unwrap_or(0) + 1;
        let siguiente_clinica = clinicas.iter().map(|v| v.id()).max().unwrap_or(0) + 1;
        let siguiente_dentista = clinicas
            .iter()
            .flat_map(|c| c.dentistas().iter())
            .map(|d| d.id())
            .max()
            .unwrap_or(0)
            + 1;
        let siguiente_trabajador = trabajadores.iter().map(|v| v.id()).max().unwrap_or(0) + 1;
        Ok::<_, PersistenciaError>((
            format!("LAB-{siguiente:06}"),
            siguiente_paciente,
            siguiente_clinica,
            siguiente_dentista,
            siguiente_trabajador,
        ))
    })
    .await;
    if let Ok((codigo, paciente, clinica, dentista, trabajador)) = secuencia {
        formulario.codigo = codigo;
        formulario.id_paciente = paciente.to_string();
        formulario.id_clinica = clinica.to_string();
        formulario.id_dentista = dentista.to_string();
        formulario.id_trabajador = trabajador.to_string();
    }
    match tipo.tipo.trim().to_uppercase().as_str() {
        "FIJA" => formulario.tipo = "Prótesis fija".to_string(),
        "REMOVIBLE" => formulario.tipo = "Prótesis removible".to_string(),
        _ => {}
    }

    let sugerencias = match cargar_sugerencias().await {
        Ok(sugerencias) => sugerencias,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al preparar el formulario",
                &mensaje_error(&error),
            )
        }
    };
    render_formulario(
        &estado,
        &sesion,
        &formulario,
        false,
        None,
        sugerencias,
        None,
        StatusCode::OK,
    )
}

pub async fn crear(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Form(formulario): Form<FormTrabajo>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }

    let datos = match formulario.a_datos() {
        Ok(datos) => datos,
        Err(error) => {
            let sugerencias = cargar_sugerencias()
                .await
                .unwrap_or_else(|_| sugerencias_vacias());
            return render_formulario(
                &estado,
                &sesion,
                &formulario,
                false,
                None,
                sugerencias,
                Some(mensaje_error(&error)),
                StatusCode::OK,
            );
        }
    };
    let codigo = datos.codigo.trim().to_string();

    let _escritura = estado.escritura.lock().await;
    let resultado = bloqueante(move || -> Result<ResultadoCreacion, PersistenciaError> {
        let mut controlador = SecondaryController::new();
        match controlador.on_registrar(&datos) {
            Ok(()) => Ok(ResultadoCreacion::Creado),
            Err(error) => Ok(ResultadoCreacion::Rechazado(error)),
        }
    })
    .await;

    match resultado {
        Ok(ResultadoCreacion::Creado) => redirigir(
            &estado,
            &sesion,
            "/trabajos",
            "exito",
            format!("Trabajo {codigo} creado correctamente."),
        ),
        Ok(ResultadoCreacion::Rechazado(error)) => {
            drop(_escritura);
            let sugerencias = cargar_sugerencias()
                .await
                .unwrap_or_else(|_| sugerencias_vacias());
            render_formulario(
                &estado,
                &sesion,
                &formulario,
                false,
                None,
                sugerencias,
                Some(mensaje_error(&error)),
                StatusCode::OK,
            )
        }
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al crear el trabajo",
            &mensaje_error(&error),
        ),
    }
}

pub async fn editar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
) -> Response {
    let resultado = bloqueante(move || {
        let actual = LaboratorioRepositoryImpl::new().obtener_trabajo_por_id(id)?;
        Ok::<_, PersistenciaError>(actual.map(|trabajo| {
            let huella = huella_trabajo(&trabajo);
            (trabajo, huella)
        }))
    })
    .await;

    let (trabajo, huella) = match resultado {
        Ok(Some(datos)) => datos,
        Ok(None) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::NOT_FOUND,
                "Trabajo no encontrado",
                "No existe un trabajo dental con el identificador indicado.",
            )
        }
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al cargar el trabajo",
                &mensaje_error(&error),
            )
        }
    };

    let datos_formulario = {
        let mut controlador = SecondaryController::new();
        controlador.cargar_trabajo(&trabajo)
    };
    let datos = match datos_formulario {
        Ok(datos) => datos,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al preparar el formulario",
                &mensaje_error(&error),
            )
        }
    };
    let mut formulario = FormTrabajo::desde_datos(&datos);
    formulario.version = huella;
    let sugerencias = match cargar_sugerencias().await {
        Ok(sugerencias) => sugerencias,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al preparar el formulario",
                &mensaje_error(&error),
            )
        }
    };
    render_formulario(
        &estado,
        &sesion,
        &formulario,
        true,
        Some(id),
        sugerencias,
        None,
        StatusCode::OK,
    )
}

pub async fn actualizar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormTrabajo>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }

    let datos = match formulario.a_datos() {
        Ok(datos) => datos,
        Err(error) => {
            let sugerencias = cargar_sugerencias()
                .await
                .unwrap_or_else(|_| sugerencias_vacias());
            return render_formulario(
                &estado,
                &sesion,
                &formulario,
                true,
                Some(id),
                sugerencias,
                Some(mensaje_error(&error)),
                StatusCode::OK,
            );
        }
    };
    let version_esperada = formulario.version.clone();

    let _escritura = estado.escritura.lock().await;
    let resultado = bloqueante(move || -> Result<ResultadoEdicion, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let Some(actual) = repositorio.obtener_trabajo_por_id(id)? else {
            return Ok(ResultadoEdicion::NoEncontrado);
        };
        if version_esperada != huella_trabajo(&actual) {
            return Ok(ResultadoEdicion::Conflicto(actual));
        }
        let mut controlador = SecondaryController::new();
        controlador.cargar_trabajo(&actual)?;
        match controlador.on_registrar(&datos) {
            Ok(()) => Ok(ResultadoEdicion::Actualizado),
            Err(error) => Ok(ResultadoEdicion::Rechazado(error)),
        }
    })
    .await;

    match resultado {
        Ok(ResultadoEdicion::Actualizado) => redirigir(
            &estado,
            &sesion,
            &format!("/trabajos/{id}"),
            "exito",
            "Trabajo actualizado correctamente.",
        ),
        Ok(ResultadoEdicion::NoEncontrado) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Trabajo no encontrado",
            "El trabajo que desea actualizar ya no existe.",
        ),
        Ok(ResultadoEdicion::Conflicto(actual)) => {
            let datos_actuales = {
                let mut controlador = SecondaryController::new();
                controlador.cargar_trabajo(&actual)
            };
            let mut actualizado = match datos_actuales {
                Ok(datos) => FormTrabajo::desde_datos(&datos),
                Err(error) => {
                    return render::pagina_error(
                        &estado,
                        Some(&sesion.usuario),
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Error al preparar el formulario",
                        &mensaje_error(&error),
                    )
                }
            };
            actualizado.version = huella_trabajo(&actual);
            let sugerencias = cargar_sugerencias()
                .await
                .unwrap_or_else(|_| sugerencias_vacias());
            render_formulario(
                &estado,
                &sesion,
                &actualizado,
                true,
                Some(id),
                sugerencias,
                Some(
                    "El trabajo fue modificado por otro usuario. Revise los datos actuales y vuelva a intentar."
                        .to_string(),
                ),
                StatusCode::CONFLICT,
            )
        }
        Ok(ResultadoEdicion::Rechazado(error)) => {
            let sugerencias = cargar_sugerencias()
                .await
                .unwrap_or_else(|_| sugerencias_vacias());
            render_formulario(
                &estado,
                &sesion,
                &formulario,
                true,
                Some(id),
                sugerencias,
                Some(mensaje_error(&error)),
                StatusCode::OK,
            )
        }
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al actualizar el trabajo",
            &mensaje_error(&error),
        ),
    }
}

pub async fn detalle(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
) -> Response {
    let resultado =
        bloqueante(move || LaboratorioRepositoryImpl::new().obtener_trabajo_por_id(id)).await;

    match resultado {
        Ok(Some(trabajo)) => render::renderizar(
            &estado,
            "trabajo_detalle.html",
            json!({
                "titulo": format!("Trabajo {}", trabajo.codigo()),
                "nav": "trabajos",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "trabajo": trabajo_detalle(&trabajo),
            }),
        ),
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
            "Error al cargar el trabajo",
            &mensaje_error(&error),
        ),
    }
}

pub async fn avanzar_estado(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormVersion>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let version = formulario.version.clone();

    let _escritura = estado.escritura.lock().await;
    let resultado = bloqueante(move || -> Result<ResultadoEstado, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let Some(actual) = repositorio.obtener_trabajo_por_id(id)? else {
            return Ok(ResultadoEstado::NoEncontrado);
        };
        if version != huella_trabajo(&actual) {
            return Ok(ResultadoEstado::Conflicto);
        }
        if actual.estado().siguiente().is_none() {
            return Err(ErrorDominio::estado_invalido(format!(
                "El trabajo {} ya se encuentra en estado ENTREGADO.",
                actual.codigo()
            ))
            .into());
        }

        let mut controlador = PrimaryController::new();
        controlador.inicializar()?;
        controlador.seleccionar(Some(id));
        match controlador.on_avanzar_estado() {
            Ok(()) => Ok(ResultadoEstado::Actualizado(
                controlador.mensaje().to_string(),
            )),
            Err(error) => Err(error),
        }
    })
    .await;

    let destino = format!("/trabajos/{id}");
    match resultado {
        Ok(ResultadoEstado::Actualizado(mensaje)) => {
            redirigir(&estado, &sesion, &destino, "exito", mensaje)
        }
        Ok(ResultadoEstado::NoEncontrado) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Trabajo no encontrado",
            "El trabajo seleccionado ya no existe.",
        ),
        Ok(ResultadoEstado::Conflicto) => redirigir(
            &estado,
            &sesion,
            &destino,
            "error",
            "El trabajo fue modificado por otro usuario. Revise el estado actual antes de avanzar.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            &destino,
            "error",
            format!("No se pudo avanzar el estado: {}", mensaje_error(&error)),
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
    let version = formulario.version.clone();

    let _escritura = estado.escritura.lock().await;
    let resultado = bloqueante(move || -> Result<ResultadoEliminacion, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let Some(actual) = repositorio.obtener_trabajo_por_id(id)? else {
            return Ok(ResultadoEliminacion::NoEncontrado);
        };
        if version != huella_trabajo(&actual) {
            return Ok(ResultadoEliminacion::Conflicto);
        }
        let codigo = actual.codigo().to_string();
        match repositorio.eliminar_trabajo(id) {
            Ok(()) => Ok(ResultadoEliminacion::Eliminado(codigo)),
            Err(error) => Ok(ResultadoEliminacion::Error(error)),
        }
    })
    .await;

    match resultado {
        Ok(ResultadoEliminacion::Eliminado(codigo)) => redirigir(
            &estado,
            &sesion,
            "/trabajos",
            "exito",
            format!("Trabajo {codigo} eliminado correctamente."),
        ),
        Ok(ResultadoEliminacion::NoEncontrado) => redirigir(
            &estado,
            &sesion,
            "/trabajos",
            "error",
            "El trabajo ya no existe.",
        ),
        Ok(ResultadoEliminacion::Conflicto) => redirigir(
            &estado,
            &sesion,
            "/trabajos",
            "error",
            "El trabajo fue modificado por otro usuario. Revise la lista antes de eliminarlo.",
        ),
        Ok(ResultadoEliminacion::Error(error)) => redirigir(
            &estado,
            &sesion,
            "/trabajos",
            "error",
            format!("No se pudo eliminar el trabajo: {}", mensaje_error(&error)),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al eliminar el trabajo",
            &mensaje_error(&error),
        ),
    }
}
