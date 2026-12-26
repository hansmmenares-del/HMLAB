//! Error de persistencia y de negocio de la capa DAO.

use std::fmt;

use crate::model::ErrorDominio;

/// Error producido por la capa de persistencia.
///
/// Traduce `PersistenciaException` de Java y separa los fallos de base de
/// datos de los errores de negocio o de registros no encontrados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistenciaError {
    /// Fallo de conexión, consulta o transacción en MariaDB.
    BaseDatos(String),
    /// El registro solicitado no existe o la asignación no fue encontrada.
    NoEncontrado(String),
    /// El dominio rechazó la operación (validación, estado o capacidad).
    Dominio(ErrorDominio),
}

impl PersistenciaError {
    /// Crea un error de base de datos.
    pub fn base_datos(mensaje: impl Into<String>) -> Self {
        Self::BaseDatos(mensaje.into())
    }

    /// Crea un error de registro no encontrado.
    pub fn no_encontrado(mensaje: impl Into<String>) -> Self {
        Self::NoEncontrado(mensaje.into())
    }

    /// Agrega un contexto a los errores de base de datos, sin alterar los de negocio.
    pub fn con_contexto(self, contexto: &str) -> Self {
        match self {
            Self::BaseDatos(mensaje) => Self::BaseDatos(format!("{contexto}: {mensaje}")),
            otro => otro,
        }
    }

    /// Mensaje del error.
    pub fn mensaje(&self) -> &str {
        match self {
            Self::BaseDatos(mensaje) | Self::NoEncontrado(mensaje) => mensaje,
            Self::Dominio(error) => error.mensaje(),
        }
    }
}

impl fmt::Display for PersistenciaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mensaje())
    }
}

impl std::error::Error for PersistenciaError {}

impl From<ErrorDominio> for PersistenciaError {
    fn from(error: ErrorDominio) -> Self {
        Self::Dominio(error)
    }
}

impl From<mysql::Error> for PersistenciaError {
    fn from(error: mysql::Error) -> Self {
        Self::BaseDatos(error.to_string())
    }
}
