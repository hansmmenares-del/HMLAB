use super::{auth::SesionActual, bloqueante, render, AppState};
use crate::{
    config::{ConexionBD, ConfiguracionBd},
    dao::PersistenciaError,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{Extension, Form, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use mysql::prelude::Queryable;
use rand::rngs::OsRng;
use serde_json::json;
use std::sync::Arc;

pub fn db() -> Result<mysql::Conn, PersistenciaError> {
    Ok(ConexionBD::conectar(&ConfiguracionBd::desde_entorno())?)
}

pub fn permitido(rol: &str, metodo: &str, ruta: &str) -> bool {
    match rol {
        "admin" => true,
        "secretaria" => matches!(
            ruta.split('/').nth(1),
            Some(
                "" | "buscar"
                    | "logout"
                    | "trabajos"
                    | "clinicas"
                    | "dentistas"
                    | "trabajadores"
                    | "pacientes"
                    | "consultas"
                    | "cuentas"
            )
        ),
        "tecnico" => matches!(
            (metodo, ruta),
            ("GET", "/" | "/buscar" | "/trabajos/{id}")
                | ("POST", "/logout" | "/trabajos/{id}/descripcion")
        ),
        _ => false,
    }
}

pub async fn autenticar(nombre: String, clave: String) -> Option<String> {
    bloqueante(move || {
        let fila: Option<(String, String)> = db()?.exec_first(
            "SELECT permiso,clave FROM hm_usuario u
        JOIN hm_perfil p ON u.perfil=p.nombre
        WHERE usuario=?",
            (nombre,),
        )?;
        Ok(fila.and_then(|(rol, hash)| {
            let hash = PasswordHash::new(&hash).ok()?;
            Argon2::default()
                .verify_password(clave.as_bytes(), &hash)
                .ok()
                .map(|_| rol)
        }))
    })
    .await
    .ok()
    .flatten()
}

pub async fn ver(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
) -> Response {
    let datos = bloqueante(|| {
        let mut conn = db()?;
        let perfiles: Vec<(String, String)> =
            conn.query("SELECT nombre,permiso FROM hm_perfil ORDER BY nombre")?;
        let usuarios: Vec<(String, String)> =
            conn.query("SELECT usuario,perfil FROM hm_usuario ORDER BY usuario")?;
        Ok((perfiles, usuarios))
    })
    .await;
    match datos {
        Ok((p, u)) => render::renderizar(
            &e,
            "perfiles.html",
            json!({"titulo":"Accesos","usuario":s.usuario,"csrf":s.csrf,"perfiles":p,"usuarios":u,"flash":e.tomar_flash(&s.token)}),
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Revise MariaDB y la migración 001.",
        )
            .into_response(),
    }
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct Cambio {
    _csrf: String,
    accion: String,
    nombre: String,
    anterior: String,
    perfil: String,
    clave: String,
}

pub async fn guardar(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Form(f): Form<Cambio>,
) -> Response {
    if !e.verificar_csrf(&s, &f._csrf) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let nombre = f.nombre.trim().to_string();
    if nombre.is_empty()
        || nombre.chars().count() > 64
        || nombre.chars().any(char::is_control)
        || nombre == e.credenciales.usuario
        || f.anterior == e.credenciales.usuario
    {
        return (StatusCode::BAD_REQUEST, "Nombre inválido o reservado.").into_response();
    }
    let _lock = e.accesos.lock().await;
    if e.buscar_sesion(&s.token).is_none() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let r = bloqueante(move || {
        let mut c = db()?;
        match f.accion.as_str() {
            "alta_perfil" | "editar_perfil"
                if matches!(f.perfil.as_str(), "tecnico" | "secretaria" | "admin") =>
            {
                if f.accion == "alta_perfil" {
                    c.exec_drop("INSERT INTO hm_perfil VALUES (?,?)", (nombre, f.perfil))?
                } else {
                    c.exec_drop(
                        "UPDATE hm_perfil SET nombre=?, permiso=? WHERE nombre=?",
                        (nombre, f.perfil, f.anterior),
                    )?
                }
            }
            "borrar_perfil" => c.exec_drop("DELETE FROM hm_perfil WHERE nombre=?", (nombre,))?,
            "borrar" => c.exec_drop("DELETE FROM hm_usuario WHERE usuario=?", (nombre,))?,
            "editar" if f.clave.is_empty() => c.exec_drop(
                "UPDATE hm_usuario SET usuario=?,perfil=? WHERE usuario=?",
                (nombre, f.perfil, f.anterior),
            )?,
            "alta" | "editar" if f.clave.chars().count() >= 12 => {
                let hash = Argon2::default()
                    .hash_password(f.clave.as_bytes(), &SaltString::generate(&mut OsRng))
                    .map_err(|_| PersistenciaError::base_datos("Argon2"))?
                    .to_string();
                if f.accion == "alta" {
                    c.exec_drop(
                        "INSERT INTO hm_usuario VALUES (?,?,?)",
                        (nombre, f.perfil, hash),
                    )?
                } else {
                    c.exec_drop(
                        "UPDATE hm_usuario SET usuario=?,perfil=?,clave=? WHERE usuario=?",
                        (nombre, f.perfil, hash, f.anterior),
                    )?
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    })
    .await;
    if !matches!(r, Ok(true)) {
        return (
            StatusCode::BAD_REQUEST,
            "Revise duplicados, perfiles en uso y clave de 12 caracteres como mínimo.",
        )
            .into_response();
    }
    // Una modificación de perfil puede afectar a varias cuentas.
    e.bloquear_sesiones()
        .retain(|_, v| v.usuario == e.credenciales.usuario);
    Redirect::to("/perfiles").into_response()
}

#[test]
fn permisos() {
    assert!(permitido("tecnico", "POST", "/trabajos/{id}/descripcion"));
    for ruta in [
        "/trabajos/{id}",
        "/perfiles",
        "/trabajos/{id}/eliminar",
        "/cuentas",
        "/sii",
    ] {
        assert!(!permitido("tecnico", "POST", ruta));
    }
    assert!(!permitido("secretaria", "POST", "/perfiles"));
    assert!(permitido("secretaria", "POST", "/dentistas"));
    assert!(permitido("admin", "POST", "/perfiles"));
    assert!(!permitido("", "GET", "/"));
}
