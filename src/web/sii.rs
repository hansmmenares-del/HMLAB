//! Transporte de sobres previamente firmados. La aceptación se consulta en el SII.
use super::{auth::SesionActual, AppState};
use crate::model::dentista::rut_valido;
use axum::{
    body::Bytes,
    extract::{Extension, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use reqwest::multipart::{Form, Part};
use std::{env, sync::Arc, time::Duration};

fn destino(ambiente: &str) -> Option<&'static str> {
    match ambiente {
        "certificacion" => Some("https://maullin.sii.cl/cgi_dte/UPL/DTEUpload"),
        "produccion" => Some("https://palena.sii.cl/cgi_dte/UPL/DTEUpload"),
        _ => None,
    }
}

fn datos(rut: &str) -> Option<(String, String)> {
    if !rut_valido(rut) {
        return None;
    }
    let (n, dv) = rut.split_once('-')?;
    Some((n.to_owned(), dv.to_owned()))
}

pub async fn enviar(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    headers: HeaderMap,
    xml: Bytes,
) -> Response {
    let header = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
    if s.rol != "admin" || !e.verificar_csrf(&s, header("x-csrf-token")) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let ambiente = env::var("SII_AMBIENTE").unwrap_or_default();
    let token = env::var("SII_TOKEN").unwrap_or_default();
    let (Some(url), Some((sender, dv)), Some((company, dvc))) = (
        destino(&ambiente),
        datos(&env::var("SII_RUT_ENVIA").unwrap_or_default()),
        datos(&env::var("SII_RUT_EMISOR").unwrap_or_default()),
    ) else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "Configure ambiente y RUT del SII.",
        )
            .into_response();
    };
    if header("x-ambiente") != ambiente
        || token.is_empty()
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.=".contains(&b))
    {
        return (
            StatusCode::BAD_REQUEST,
            "Revise el ambiente y token vigente.",
        )
            .into_response();
    }
    let contenido = String::from_utf8_lossy(&xml);
    if !contenido.contains("<EnvioDTE")
        || !contenido.contains("SignatureValue")
        || !contenido.contains("<SetDTE")
    {
        return (StatusCode::BAD_REQUEST, "Seleccione un EnvioDTE firmado.").into_response();
    }
    let Ok(archivo) = Part::bytes(xml.to_vec())
        .file_name("envio.xml")
        .mime_str("text/xml")
    else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let form = Form::new()
        .text("rutSender", sender)
        .text("dvSender", dv)
        .text("rutCompany", company)
        .text("dvCompany", dvc)
        .part("archivo", archivo);
    let Ok(client) = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(45))
        .user_agent("HMLAB/1.0")
        .build()
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let respuesta = client
        .post(url)
        .header("Cookie", format!("TOKEN={token}"))
        .multipart(form)
        .send()
        .await;
    if let Ok(r) = respuesta {
        let status = r.status();
        if let Ok(msg) = r.text().await {
            return (if status.is_success(){StatusCode::OK}else{StatusCode::BAD_GATEWAY},format!("SII HTTP {status}. Revise STATUS y TRACKID. Confirme la aceptación en el SII.\n{msg}")).into_response();
        }
    }
    (
        StatusCode::BAD_GATEWAY,
        "Sin confirmación. Verifique el estado en el SII antes de reintentar.",
    )
        .into_response()
}

#[test]
fn solo_destinos_explicitos() {
    assert!(destino("").is_none());
    assert!(destino("https://example.com").is_none());
    assert!(destino("certificacion")
        .unwrap()
        .starts_with("https://maullin.sii.cl/"));
    assert_eq!(datos("12345678-5"), Some(("12345678".into(), "5".into())));
}
