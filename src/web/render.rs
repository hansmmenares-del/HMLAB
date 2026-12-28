//! Carga de plantillas Minijinja y respuestas HTML comunes.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use minijinja::Environment;
use serde_json::{json, Value};

use super::AppState;

const PLANTILLAS: &[(&str, &str)] = &[
    (
        "perfiles.html",
        include_str!("../../templates/perfiles.html"),
    ),
    ("buscar.html", include_str!("../../templates/buscar.html")),
    (
        "consultas.html",
        include_str!("../../templates/consultas.html"),
    ),
    ("cuentas.html", include_str!("../../templates/cuentas.html")),
    ("cuenta.html", include_str!("../../templates/cuenta.html")),
    ("base.html", include_str!("../../templates/base.html")),
    ("acerca.html", include_str!("../../templates/acerca.html")),
    ("login.html", include_str!("../../templates/login.html")),
    ("error.html", include_str!("../../templates/error.html")),
    (
        "dashboard.html",
        include_str!("../../templates/dashboard.html"),
    ),
    (
        "trabajos_lista.html",
        include_str!("../../templates/trabajos_lista.html"),
    ),
    (
        "trabajo_detalle.html",
        include_str!("../../templates/trabajo_detalle.html"),
    ),
    (
        "trabajo_form.html",
        include_str!("../../templates/trabajo_form.html"),
    ),
    (
        "tecnicos.html",
        include_str!("../../templates/tecnicos.html"),
    ),
    (
        "clinicas_lista.html",
        include_str!("../../templates/clinicas_lista.html"),
    ),
    (
        "clinica_form.html",
        include_str!("../../templates/clinica_form.html"),
    ),
    (
        "dentistas_lista.html",
        include_str!("../../templates/dentistas_lista.html"),
    ),
    (
        "dentista_form.html",
        include_str!("../../templates/dentista_form.html"),
    ),
    (
        "pacientes_lista.html",
        include_str!("../../templates/pacientes_lista.html"),
    ),
    (
        "paciente_form.html",
        include_str!("../../templates/paciente_form.html"),
    ),
    (
        "trabajadores_lista.html",
        include_str!("../../templates/trabajadores_lista.html"),
    ),
    (
        "trabajador_form.html",
        include_str!("../../templates/trabajador_form.html"),
    ),
];

pub fn crear_entorno() -> Environment<'static> {
    let mut entorno = Environment::new();
    for (nombre, contenido) in PLANTILLAS {
        entorno
            .add_template(nombre, contenido)
            .expect("No se pudo registrar una plantilla HTML.");
    }
    entorno
}

pub fn renderizar(estado: &AppState, plantilla: &str, contexto: Value) -> Response {
    renderizar_estado(estado, plantilla, contexto, StatusCode::OK)
}

pub fn renderizar_estado(
    estado: &AppState,
    plantilla: &str,
    contexto: Value,
    estado_http: StatusCode,
) -> Response {
    let mut contexto = contexto;
    if let Some(csrf) = contexto["csrf"].as_str() {
        let rol = estado
            .bloquear_sesiones()
            .values()
            .find(|s| s.csrf == csrf)
            .map(|s| s.rol.clone());
        contexto["rol"] = json!(rol);
    }
    match estado
        .entorno
        .get_template(plantilla)
        .and_then(|plantilla| plantilla.render(contexto))
    {
        Ok(html) => (estado_http, axum::response::Html(html)).into_response(),
        Err(error) => {
            eprintln!("Error al renderizar la plantilla {plantilla}: {error}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error interno al generar la página.",
            )
                .into_response()
        }
    }
}

pub fn pagina_error(
    estado: &AppState,
    usuario: Option<&str>,
    estado_http: StatusCode,
    titulo: &str,
    mensaje: &str,
) -> Response {
    let (volver, volver_texto) = if usuario.is_some() {
        ("/", "Volver al inicio")
    } else {
        ("/login", "Ir a iniciar sesión")
    };
    renderizar_estado(
        estado,
        "error.html",
        json!({
            "titulo": titulo,
            "mensaje": mensaje,
            "volver": volver,
            "volver_texto": volver_texto,
        }),
        estado_http,
    )
}

pub async fn css() -> Response {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/app.css"),
    )
        .into_response()
}

pub async fn js() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        include_str!("../../static/app.js"),
    )
        .into_response()
}

pub async fn no_encontrado(State(estado): State<Arc<AppState>>) -> Response {
    pagina_error(
        &estado,
        None,
        StatusCode::NOT_FOUND,
        "Página no encontrada",
        "La dirección solicitada no existe en el sistema.",
    )
}
