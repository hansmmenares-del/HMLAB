//! Registro inmutable de un acontecimiento en el historial de un trabajo.

use chrono::NaiveDateTime;

use crate::model::validacion::texto_obligatorio;
use crate::model::ErrorDominio;

/// Registro inmutable de un acontecimiento en el historial de un trabajo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventoTrabajo {
    descripcion: String,
    fecha: NaiveDateTime,
}

impl EventoTrabajo {
    /// Crea un evento validando que la descripción no esté vacía.
    pub fn new(descripcion: &str, fecha: NaiveDateTime) -> Result<Self, ErrorDominio> {
        let descripcion = texto_obligatorio(
            descripcion,
            "La descripción del evento no puede estar vacía.",
        )?;
        Ok(Self { descripcion, fecha })
    }

    /// Descripción del acontecimiento.
    pub fn descripcion(&self) -> &str {
        &self.descripcion
    }

    /// Fecha y hora del acontecimiento.
    pub fn fecha(&self) -> NaiveDateTime {
        self.fecha
    }
}
