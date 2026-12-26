//! Materiales admitidos para la fabricación de prótesis fija.

use std::fmt;
use std::str::FromStr;

use crate::model::ErrorDominio;

/// Tipo de material de una prótesis fija.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TipoMaterial {
    /// Zirconia.
    ZIRCONIA,
    /// Disilicato de litio.
    DISILICATO_DE_LITIO,
    /// Metal porcelana.
    METAL_PORCELANA,
}

impl TipoMaterial {
    /// Todos los materiales admitidos.
    pub const TODOS: [TipoMaterial; 3] = [
        TipoMaterial::ZIRCONIA,
        TipoMaterial::DISILICATO_DE_LITIO,
        TipoMaterial::METAL_PORCELANA,
    ];

    /// Nombre exacto del material tal como se persiste en la base de datos.
    pub fn nombre(self) -> &'static str {
        match self {
            TipoMaterial::ZIRCONIA => "ZIRCONIA",
            TipoMaterial::DISILICATO_DE_LITIO => "DISILICATO_DE_LITIO",
            TipoMaterial::METAL_PORCELANA => "METAL_PORCELANA",
        }
    }

    /// Convierte un texto en un material.
    pub fn desde_texto(valor: &str) -> Result<Self, ErrorDominio> {
        match valor.trim() {
            "ZIRCONIA" => Ok(TipoMaterial::ZIRCONIA),
            "DISILICATO_DE_LITIO" => Ok(TipoMaterial::DISILICATO_DE_LITIO),
            "METAL_PORCELANA" => Ok(TipoMaterial::METAL_PORCELANA),
            otro => Err(ErrorDominio::validacion(format!(
                "Material desconocido: {otro}."
            ))),
        }
    }
}

impl fmt::Display for TipoMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nombre())
    }
}

impl FromStr for TipoMaterial {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::desde_texto(s)
    }
}
