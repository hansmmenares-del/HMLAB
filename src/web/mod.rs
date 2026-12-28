//! Servidor HTTP local del laboratorio dental.
//!
//! Reutiliza el modelo, los DAO, el repositorio y los controladores existentes.
//! Los manejadores HTTP solo orquestan esas capas, validan sesión/CSRF y
//! renderizan las plantillas HTML.

mod auth;
mod clinicas;
mod concurrency;
mod dashboard;
mod dentistas;
mod forms;
mod operaciones;
mod pacientes;
mod perfiles;
mod render;
mod sii;
mod tecnicos;
mod trabajadores;
mod trabajos;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use minijinja::Environment;

use crate::dao::PersistenciaError;

/// Estado compartido por todas las peticiones HTTP.
pub struct AppState {
    accesos: tokio::sync::Mutex<()>,
    pub entorno: Environment<'static>,
    pub sesiones: Mutex<HashMap<String, auth::Sesion>>,
    pub credenciales: auth::Credenciales,
    /// Serializa las escrituras para evitar carreras entre clientes.
    pub escritura: tokio::sync::Mutex<()>,
}

impl AppState {
    pub fn nueva() -> Self {
        Self {
            accesos: tokio::sync::Mutex::new(()),
            entorno: render::crear_entorno(),
            sesiones: Mutex::new(HashMap::new()),
            credenciales: auth::Credenciales::desde_entorno(),
            escritura: tokio::sync::Mutex::new(()),
        }
    }

    /// Crea una sesión nueva y devuelve (token de sesión, token CSRF).
    pub fn crear_sesion(&self, usuario: &str, rol: String) -> (String, String) {
        let token = auth::aleatorio_hex(32);
        let csrf = auth::aleatorio_hex(32);
        let mut sesiones = self.bloquear_sesiones();
        auth::purgar_expiradas(&mut sesiones);
        sesiones.insert(
            token.clone(),
            auth::Sesion {
                rol,
                usuario: usuario.to_string(),
                csrf: csrf.clone(),
                expira: Instant::now() + Duration::from_secs(auth::DURACION_SESION_SEGUNDOS),
                flash: None,
            },
        );
        (token, csrf)
    }

    /// Busca una sesión válida y no expirada.
    pub fn buscar_sesion(&self, token: &str) -> Option<auth::SesionActual> {
        if !auth::formato_token_valido(token) {
            return None;
        }
        let mut sesiones = self.bloquear_sesiones();
        if let Some(sesion) = sesiones.get(token) {
            if sesion.expira > Instant::now() {
                return Some(auth::SesionActual {
                    rol: sesion.rol.clone(),
                    token: token.to_string(),
                    usuario: sesion.usuario.clone(),
                    csrf: sesion.csrf.clone(),
                });
            }
        }
        sesiones.remove(token);
        None
    }

    pub fn cerrar_sesion(&self, token: &str) {
        self.bloquear_sesiones().remove(token);
    }

    pub fn verificar_csrf(&self, sesion: &auth::SesionActual, token: &str) -> bool {
        auth::comparacion_constante(sesion.csrf.as_bytes(), token.as_bytes())
    }

    pub fn poner_flash(&self, token: &str, tipo: &str, texto: impl Into<String>) {
        let mut sesiones = self.bloquear_sesiones();
        if let Some(sesion) = sesiones.get_mut(token) {
            sesion.flash = Some(auth::Flash {
                tipo: tipo.to_string(),
                texto: texto.into(),
            });
        }
    }

    pub fn tomar_flash(&self, token: &str) -> Option<auth::Flash> {
        let mut sesiones = self.bloquear_sesiones();
        sesiones
            .get_mut(token)
            .and_then(|sesion| sesion.flash.take())
    }

    fn bloquear_sesiones(&self) -> std::sync::MutexGuard<'_, HashMap<String, auth::Sesion>> {
        self.sesiones
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }
}

/// Ejecuta una operación de base de datos síncrona fuera del hilo de Tokio.
pub async fn bloqueante<F, T>(f: F) -> Result<T, PersistenciaError>
where
    F: FnOnce() -> Result<T, PersistenciaError> + Send + 'static,
    T: Send + 'static,
{
    match tokio::task::spawn_blocking(f).await {
        Ok(resultado) => resultado,
        Err(error) => Err(PersistenciaError::base_datos(format!(
            "No se pudo completar la operación de base de datos: {error}"
        ))),
    }
}

/// Convierte un error de persistencia en un mensaje legible para el usuario.
pub fn mensaje_error(error: &PersistenciaError) -> String {
    match error {
        PersistenciaError::Dominio(error) => error.mensaje().to_string(),
        PersistenciaError::NoEncontrado(mensaje) => mensaje.clone(),
        PersistenciaError::BaseDatos(mensaje) => {
            let minusculas = mensaje.to_lowercase();
            if minusculas.contains("duplicate entry") {
                "Ya existe un registro con ese código, ID o identificador único.".to_string()
            } else if minusculas.contains("foreign key constraint") {
                "No se puede completar la operación: el registro tiene relaciones activas o la referencia no existe.".to_string()
            } else if minusculas.contains("data too long") {
                "Un texto supera el largo máximo permitido por la base de datos.".to_string()
            } else if minusculas.contains("cannot be null")
                || minusculas.contains("doesn't have a default value")
            {
                "Falta un dato obligatorio para guardar el registro.".to_string()
            } else {
                format!("Error de base de datos: {mensaje}")
            }
        }
    }
}

/// Guarda un mensaje flash en la sesión y redirige a otra página.
pub fn redirigir(
    estado: &AppState,
    sesion: &auth::SesionActual,
    destino: &str,
    tipo: &str,
    mensaje: impl Into<String>,
) -> Response {
    estado.poner_flash(&sesion.token, tipo, mensaje);
    axum::response::Redirect::to(destino).into_response()
}

pub fn csrf_invalido(estado: &AppState, usuario: Option<&str>) -> Response {
    render::pagina_error(
        estado,
        usuario,
        axum::http::StatusCode::FORBIDDEN,
        "Solicitud inválida",
        "El token de seguridad no es válido o expiró. Recargue la página e intente de nuevo.",
    )
}

pub fn construir_router(estado: Arc<AppState>) -> Router {
    let protegidas = Router::new()
        .route("/perfiles", get(perfiles::ver).post(perfiles::guardar))
        .route("/sii", post(sii::enviar))
        .route("/buscar", get(operaciones::buscar))
        .route("/acerca", get(operaciones::acerca))
        .route("/trabajos/{id}/descripcion", post(operaciones::descripcion))
        .route("/consultas", get(operaciones::consultas))
        .route(
            "/cuentas",
            get(operaciones::cuentas).post(operaciones::emitir),
        )
        .route("/cuentas/{id}", get(operaciones::ver))
        .route("/", get(dashboard::index))
        .route("/logout", post(auth::cerrar_sesion))
        .route("/trabajos", get(trabajos::listar).post(trabajos::crear))
        .route("/trabajos/nuevo", get(trabajos::nuevo))
        .route(
            "/trabajos/{id}",
            get(trabajos::detalle).post(trabajos::actualizar),
        )
        .route("/trabajos/{id}/editar", get(trabajos::editar))
        .route("/trabajos/{id}/estado", post(trabajos::avanzar_estado))
        .route("/trabajos/{id}/eliminar", post(trabajos::eliminar))
        .route("/trabajos/{id}/tecnicos", get(tecnicos::ver))
        .route("/trabajos/{id}/tecnicos/agregar", post(tecnicos::agregar))
        .route(
            "/trabajos/{id}/tecnicos/reemplazar",
            post(tecnicos::reemplazar),
        )
        .route("/trabajos/{id}/tecnicos/eliminar", post(tecnicos::eliminar))
        .route("/clinicas", get(clinicas::listar).post(clinicas::crear))
        .route("/clinicas/nueva", get(clinicas::nueva))
        .route("/clinicas/{id}", post(clinicas::actualizar))
        .route("/clinicas/{id}/editar", get(clinicas::editar))
        .route("/clinicas/{id}/eliminar", post(clinicas::eliminar))
        .route("/dentistas", get(dentistas::listar).post(dentistas::crear))
        .route("/dentistas/nuevo", get(dentistas::nuevo))
        .route("/dentistas/{id}", post(dentistas::actualizar))
        .route("/dentistas/{id}/editar", get(dentistas::editar))
        .route("/dentistas/{id}/eliminar", post(dentistas::eliminar))
        .route("/pacientes", get(pacientes::listar).post(pacientes::crear))
        .route("/pacientes/nuevo", get(pacientes::nuevo))
        .route("/pacientes/{id}", post(pacientes::actualizar))
        .route("/pacientes/{id}/editar", get(pacientes::editar))
        .route("/pacientes/{id}/eliminar", post(pacientes::eliminar))
        .route(
            "/trabajadores",
            get(trabajadores::listar).post(trabajadores::crear),
        )
        .route("/trabajadores/nuevo", get(trabajadores::nuevo))
        .route("/trabajadores/{id}", post(trabajadores::actualizar))
        .route("/trabajadores/{id}/editar", get(trabajadores::editar))
        .route("/trabajadores/{id}/eliminar", post(trabajadores::eliminar))
        .route_layer(middleware::from_fn_with_state(
            estado.clone(),
            auth::requerir_sesion,
        ));

    Router::new()
        .route(
            "/login",
            get(auth::mostrar_login).post(auth::iniciar_sesion),
        )
        .route("/static/app.css", get(render::css))
        .route("/static/app.js", get(render::js))
        .merge(protegidas)
        .fallback(render::no_encontrado)
        .with_state(estado)
}
