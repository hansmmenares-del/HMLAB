//! Estructuras admitidas para prótesis removible.

use std::fmt;
use std::str::FromStr;

use crate::model::ErrorDominio;

/// Tipo de estructura de una prótesis removible.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TipoEstructura {
    /// Estructura acrílica.
    ACRILICA,
    /// Estructura metálica.
    METALICA,
}

impl TipoEstructura {
    /// Todas las estructuras admitidas.
    pub const TODAS: [TipoEstructura; 2] = [TipoEstructura::ACRILICA, TipoEstructura::METALICA];

    /// Nombre exacto de la estructura tal como se persiste en la base de datos.
    pub fn nombre(self) -> &'static str {
        match self {
            TipoEstructura::ACRILICA => "ACRILICA",
            TipoEstructura::METALICA => "METALICA",
        }
    }

    /// Convierte un texto en una estructura.
    pub fn desde_texto(valor: &str) -> Result<Self, ErrorDominio> {
        match valor.trim() {
            "ACRILICA" => Ok(TipoEstructura::ACRILICA),
            "METALICA" => Ok(TipoEstructura::METALICA),
            otro => Err(ErrorDominio::validacion(format!(
                "Estructura desconocida: {otro}."
            ))),
        }
    }
}

impl fmt::Display for TipoEstructura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nombre())
    }
}

impl FromStr for TipoEstructura {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::desde_texto(s)
    }
}
