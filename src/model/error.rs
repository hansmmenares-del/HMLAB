//! Errores del dominio del laboratorio dental.

use std::fmt;

/// Error de negocio producido por las reglas de validación del dominio.
///
/// Reemplaza a `IllegalArgumentException` (validación) e
/// `IllegalStateException` (estado/capacidad) del modelo Java.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDominio {
    /// Un dato obligatorio o un valor entregado no cumple el formato esperado.
    Validacion(String),
    /// La operación no es válida en el estado actual de la entidad.
    EstadoInvalido(String),
    /// Se superó un límite de capacidad del laboratorio o de una clínica.
    Capacidad(String),
}

impl ErrorDominio {
    /// Crea un error de validación.
    pub fn validacion(mensaje: impl Into<String>) -> Self {
        Self::Validacion(mensaje.into())
    }

    /// Crea un error de estado inválido.
    pub fn estado_invalido(mensaje: impl Into<String>) -> Self {
        Self::EstadoInvalido(mensaje.into())
    }

    /// Crea un error de capacidad.
    pub fn capacidad(mensaje: impl Into<String>) -> Self {
        Self::Capacidad(mensaje.into())
    }

    /// Obtiene el mensaje del error.
    pub fn mensaje(&self) -> &str {
        match self {
            Self::Validacion(mensaje)
            | Self::EstadoInvalido(mensaje)
            | Self::Capacidad(mensaje) => mensaje,
        }
    }
}

impl fmt::Display for ErrorDominio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mensaje())
    }
}

impl std::error::Error for ErrorDominio {}
