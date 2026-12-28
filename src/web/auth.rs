//! Autenticación por sesión en el servidor, cookies HttpOnly y protección CSRF.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{Extension, Form, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{render, AppState};

pub const COOKIE_SESION: &str = "lab_session";
pub const DURACION_SESION_SEGUNDOS: u64 = 8 * 60 * 60;

/// Sesión guardada en memoria del servidor.
pub struct Sesion {
    pub usuario: String,
    pub rol: String,
    pub csrf: String,
    pub expira: Instant,
    pub flash: Option<Flash>,
}

#[derive(Clone, Serialize)]
pub struct Flash {
    pub tipo: String,
    pub texto: String,
}

/// Datos de la sesión que los manejadores reciben en las extensiones.
#[derive(Clone)]
pub struct SesionActual {
    pub token: String,
    pub usuario: String,
    pub rol: String,
    pub csrf: String,
}

/// Credenciales del administrador. La clave se guarda solo como hash Argon2.
pub struct Credenciales {
    pub(super) usuario: String,
    hash: String,
}

impl Credenciales {
    /// Lee `LABORATORIO_ADMIN_USER` y `LABORATORIO_ADMIN_PASSWORD`.
    /// La cuenta de recuperación requiere una contraseña explícita.
    pub fn desde_entorno() -> Self {
        let usuario = std::env::var("LABORATORIO_ADMIN_USER")
            .ok()
            .filter(|valor| !valor.trim().is_empty())
            .unwrap_or_else(|| "admin".to_string());
        let clave = std::env::var("LABORATORIO_ADMIN_PASSWORD")
            .ok()
            .filter(|valor| !valor.is_empty())
            .expect("Defina LABORATORIO_ADMIN_PASSWORD antes de iniciar el servidor.");
        let sal = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(clave.as_bytes(), &sal)
            .expect("No se pudo calcular el hash Argon2 de la clave de administrador.")
            .to_string();
        Self { usuario, hash }
    }

    pub fn verificar(&self, usuario: &str, clave: &str) -> bool {
        if !comparacion_constante(self.usuario.as_bytes(), usuario.as_bytes()) {
            return false;
        }
        match PasswordHash::new(&self.hash) {
            Ok(hash) => Argon2::default()
                .verify_password(clave.as_bytes(), &hash)
                .is_ok(),
            Err(_) => false,
        }
    }
}

pub fn comparacion_constante(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diferencia = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diferencia |= x ^ y;
    }
    diferencia == 0
}

pub fn aleatorio_hex(cantidad_bytes: usize) -> String {
    let mut bytes = vec![0u8; cantidad_bytes];
    let mut rng = OsRng;
    rng.fill_bytes(&mut bytes);
    let mut texto = String::with_capacity(cantidad_bytes * 2);
    for byte in bytes {
        texto.push_str(&format!("{byte:02x}"));
    }
    texto
}

pub fn formato_token_valido(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn purgar_expiradas(sesiones: &mut HashMap<String, Sesion>) {
    let ahora = Instant::now();
    sesiones.retain(|_, sesion| sesion.expira > ahora);
}

pub fn extraer_cookie(headers: &HeaderMap, nombre: &str) -> Option<String> {
    for valor in headers.get_all(header::COOKIE) {
        let Ok(texto) = valor.to_str() else { continue };
        for parte in texto.split(';') {
            let parte = parte.trim();
            if let Some((clave, valor)) = parte.split_once('=') {
                if clave.trim() == nombre {
                    return Some(valor.trim().to_string());
                }
            }
        }
    }
    None
}

pub fn cookie_sesion(token: &str) -> String {
    format!(
        "{COOKIE_SESION}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={DURACION_SESION_SEGUNDOS}"
    )
}

pub fn cookie_sesion_vacia() -> String {
    format!("{COOKIE_SESION}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FormLogin {
    pub usuario: String,
    pub clave: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FormSoloCsrf {
    pub _csrf: String,
}

pub async fn mostrar_login(State(estado): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Some(token) = extraer_cookie(&headers, COOKIE_SESION) {
        if estado.buscar_sesion(&token).is_some() {
            return Redirect::to("/").into_response();
        }
    }
    render::renderizar(
        &estado,
        "login.html",
        json!({ "error": null, "usuario": "" }),
    )
}

pub async fn iniciar_sesion(
    State(estado): State<Arc<AppState>>,
    headers: HeaderMap,
    Form(formulario): Form<FormLogin>,
) -> Response {
    if let Some(token) = extraer_cookie(&headers, COOKIE_SESION) {
        if estado.buscar_sesion(&token).is_some() {
            return Redirect::to("/").into_response();
        }
    }

    let usuario = formulario.usuario.trim();
    if usuario.is_empty() || formulario.clave.is_empty() {
        return render::renderizar_estado(
            &estado,
            "login.html",
            json!({
                "error": "Ingrese usuario y contraseña.",
                "usuario": formulario.usuario
            }),
            StatusCode::BAD_REQUEST,
        );
    }

    let _lock = estado.accesos.lock().await;
    let rol = if usuario == estado.credenciales.usuario {
        estado
            .credenciales
            .verificar(usuario, &formulario.clave)
            .then(|| "admin".to_owned())
    } else {
        super::perfiles::autenticar(usuario.to_owned(), formulario.clave).await
    };
    let Some(rol) = rol else {
        drop(_lock);
        // Pequeña espera para reducir intentos automatizados de clave.
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        return render::renderizar_estado(
            &estado,
            "login.html",
            json!({
                "error": "Usuario o contraseña incorrectos.",
                "usuario": formulario.usuario
            }),
            StatusCode::UNAUTHORIZED,
        );
    };

    if let Some(token_anterior) = extraer_cookie(&headers, COOKIE_SESION) {
        estado.cerrar_sesion(&token_anterior);
    }
    let (token, _csrf) = estado.crear_sesion(usuario, rol);
    let mut respuesta = Redirect::to("/").into_response();
    if let Ok(valor) = HeaderValue::from_str(&cookie_sesion(&token)) {
        respuesta.headers_mut().insert(header::SET_COOKIE, valor);
    }
    respuesta
}

pub async fn cerrar_sesion(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Form(formulario): Form<FormSoloCsrf>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return super::csrf_invalido(&estado, Some(&sesion.usuario));
    }
    estado.cerrar_sesion(&sesion.token);
    let mut respuesta = Redirect::to("/login").into_response();
    if let Ok(valor) = HeaderValue::from_str(&cookie_sesion_vacia()) {
        respuesta.headers_mut().insert(header::SET_COOKIE, valor);
    }
    respuesta
}

/// Middleware que exige una sesión válida para todas las rutas protegidas.
pub async fn requerir_sesion(
    State(estado): State<Arc<AppState>>,
    mut peticion: Request,
    next: Next,
) -> Response {
    if let Some(token) = extraer_cookie(peticion.headers(), COOKIE_SESION) {
        if let Some(sesion) = estado.buscar_sesion(&token) {
            let ruta = peticion
                .extensions()
                .get::<axum::extract::MatchedPath>()
                .map(|r| r.as_str())
                .unwrap_or("");
            if !super::perfiles::permitido(&sesion.rol, peticion.method().as_str(), ruta) {
                return StatusCode::FORBIDDEN.into_response();
            }
            if sesion.rol == "tecnico" && ruta == "/" {
                return Redirect::to("/buscar").into_response();
            }
            peticion.extensions_mut().insert(sesion);
            let mut respuesta = next.run(peticion).await;
            respuesta
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            return respuesta;
        }
    }
    Redirect::to("/login").into_response()
}
