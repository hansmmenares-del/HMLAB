//! Procesos de fabricación identificados en la propuesta de negocio.

use std::fmt;
use std::str::FromStr;

use crate::model::ErrorDominio;

/// Tipo de proceso realizado durante la elaboración de un trabajo dental.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TipoProceso {
    /// Vaciado de piezas.
    VACIADO,
    /// Utilización de horno.
    HORNO,
    /// Impresión 3D.
    IMPRESION_3D,
    /// Terminación de piezas.
    TERMINACION,
}

impl TipoProceso {
    /// Nombre exacto del proceso.
    pub fn nombre(self) -> &'static str {
        match self {
            TipoProceso::VACIADO => "VACIADO",
            TipoProceso::HORNO => "HORNO",
            TipoProceso::IMPRESION_3D => "IMPRESION_3D",
            TipoProceso::TERMINACION => "TERMINACION",
        }
    }

    /// Convierte un texto en un tipo de proceso.
    pub fn desde_texto(valor: &str) -> Result<Self, ErrorDominio> {
        match valor.trim() {
            "VACIADO" => Ok(TipoProceso::VACIADO),
            "HORNO" => Ok(TipoProceso::HORNO),
            "IMPRESION_3D" => Ok(TipoProceso::IMPRESION_3D),
            "TERMINACION" => Ok(TipoProceso::TERMINACION),
            otro => Err(ErrorDominio::validacion(format!(
                "Tipo de proceso desconocido: {otro}."
            ))),
        }
    }
}

impl fmt::Display for TipoProceso {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nombre())
    }
}

impl FromStr for TipoProceso {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::desde_texto(s)
    }
}
