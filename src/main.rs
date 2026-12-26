//! Punto de entrada del servidor web local del laboratorio dental.
//!
//! La interfaz de escritorio anterior se conserva en `src/ui`, pero la
//! aplicación activa ahora se sirve por HTTP para equipos de la red local.

mod config;
mod controller;
mod dao;
mod model;
mod repository;
#[allow(dead_code)]
mod ui;
mod web;

use std::net::UdpSocket;
use std::sync::Arc;

async fn apagar() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminar = async {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut senal) => {
                senal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminar = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminar => {},
    }
}

/// Intenta descubrir la IP local de la red sin enviar tráfico.
fn ip_local() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

#[tokio::main]
async fn main() {
    let host = std::env::var("LABORATORIO_WEB_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let puerto: u16 = std::env::var("LABORATORIO_WEB_PORT")
        .ok()
        .and_then(|valor| valor.parse::<u16>().ok())
        .unwrap_or(8080);
    let direccion = format!("{host}:{puerto}");

    let escucha = match tokio::net::TcpListener::bind(&direccion).await {
        Ok(escucha) => escucha,
        Err(error) => {
            eprintln!("No se pudo iniciar el servidor en {direccion}: {error}");
            std::process::exit(1);
        }
    };

    let estado = Arc::new(web::AppState::nueva());
    println!("Servidor del Laboratorio Dental iniciado.");
    println!("  Local:  http://localhost:{puerto}");
    if host == "0.0.0.0" {
        if let Some(ip) = ip_local() {
            println!("  Red:    http://{ip}:{puerto}");
        }
    }
    println!("Presione Ctrl+C para detener el servidor.");

    if let Err(error) = axum::serve(escucha, web::construir_router(estado))
        .with_graceful_shutdown(apagar())
        .await
    {
        eprintln!("El servidor terminó con error: {error}");
        std::process::exit(1);
    }
    println!("Servidor detenido.");
}
