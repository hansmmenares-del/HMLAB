//! Configuración y conexión a la base de datos MariaDB `laboratorio_dental`.

use std::env;

use mysql::{Conn, OptsBuilder};

/// Parámetros de conexión a MariaDB.
///
/// Los valores se leen de variables de entorno. Si no existen, se usan los
/// valores de la aplicación Java original (localhost:3306, root sin clave,
/// base `laboratorio_dental`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguracionBd {
    /// Anfitrión del servidor MariaDB.
    pub host: String,
    /// Puerto TCP del servidor.
    pub puerto: u16,
    /// Usuario de la base de datos.
    pub usuario: String,
    /// Clave del usuario.
    pub clave: String,
    /// Nombre de la base de datos. Por defecto `laboratorio_dental`.
    pub base_datos: String,
}

impl ConfiguracionBd {
    /// Nombre de la base de datos que usa la aplicación.
    pub const BASE_DATOS_POR_DEFECTO: &'static str = "laboratorio_dental";

    /// Construye la configuración leyendo las variables de entorno
    /// `LABORATORIO_DB_HOST`, `LABORATORIO_DB_PORT`, `LABORATORIO_DB_USER`,
    /// `LABORATORIO_DB_PASSWORD` y `LABORATORIO_DB_NAME`.
    pub fn desde_entorno() -> Self {
        let host = env::var("LABORATORIO_DB_HOST").unwrap_or_else(|_| "localhost".to_string());
        let puerto = env::var("LABORATORIO_DB_PORT")
            .ok()
            .and_then(|valor| valor.parse::<u16>().ok())
            .unwrap_or(3306);
        let usuario = env::var("LABORATORIO_DB_USER").unwrap_or_else(|_| "root".to_string());
        let clave = env::var("LABORATORIO_DB_PASSWORD").unwrap_or_default();
        let base_datos = env::var("LABORATORIO_DB_NAME")
            .unwrap_or_else(|_| Self::BASE_DATOS_POR_DEFECTO.to_string());
        Self {
            host,
            puerto,
            usuario,
            clave,
            base_datos,
        }
    }
}

impl Default for ConfiguracionBd {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            puerto: 3306,
            usuario: "root".to_string(),
            clave: String::new(),
            base_datos: Self::BASE_DATOS_POR_DEFECTO.to_string(),
        }
    }
}

/// Punto centralizado para abrir conexiones a MariaDB.
///
/// Equivalent a `ConexionBD.getConnection()` en Java: cada operación abre una
/// conexión nueva y la cierra al finalizar.
pub struct ConexionBD;

impl ConexionBD {
    /// Abre una conexión con una configuración explícita.
    pub fn conectar(configuracion: &ConfiguracionBd) -> Result<Conn, mysql::Error> {
        let opciones = OptsBuilder::new()
            .ip_or_hostname(Some(configuracion.host.clone()))
            .tcp_port(configuracion.puerto)
            .user(Some(configuracion.usuario.clone()))
            .pass(Some(configuracion.clave.clone()))
            .db_name(Some(configuracion.base_datos.clone()));
        Conn::new(opciones)
    }
}
