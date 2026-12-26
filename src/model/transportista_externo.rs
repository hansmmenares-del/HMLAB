//! Persona externa contratada para transportar trabajos.

use crate::model::interfaces::ResponsableTraslado;
use crate::model::validacion::{texto_obligatorio, texto_opcional};
use crate::model::ErrorDominio;

/// Persona externa contratada para transportar trabajos, sin integración con plataformas.
///
/// No se representa como un trabajador del laboratorio: no tiene identificador
/// ni función interna, solo nombre y teléfono opcional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportistaExterno {
    nombre_completo: String,
    telefono: Option<String>,
}

impl TransportistaExterno {
    /// Crea un transportista externo con nombre obligatorio y teléfono opcional.
    pub fn new(nombre_completo: &str, telefono: Option<&str>) -> Result<Self, ErrorDominio> {
        let nombre_completo = texto_obligatorio(
            nombre_completo,
            "El nombre del transportista no puede estar vacío.",
        )?;
        Ok(Self {
            nombre_completo,
            telefono: texto_opcional(telefono),
        })
    }

    /// Nombre completo del transportista.
    pub fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }

    /// Teléfono del transportista, si existe.
    pub fn telefono(&self) -> Option<&str> {
        self.telefono.as_deref()
    }
}

impl ResponsableTraslado for TransportistaExterno {
    fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }
}
