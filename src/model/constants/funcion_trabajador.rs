//! Función o cargo que puede desempeñar un trabajador del laboratorio.

use std::fmt;
use std::str::FromStr;

use crate::model::ErrorDominio;

/// Cargo de un trabajador del laboratorio.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FuncionTrabajador {
    /// Técnico encargado de la elaboración de trabajos.
    TECNICO,
    /// Secretaría del laboratorio.
    SECRETARIA,
    /// Administración del laboratorio.
    ADMINISTRACION,
    /// Responsable de transporte del laboratorio.
    TRANSPORTE,
    /// Otra función.
    OTRO,
}

impl FuncionTrabajador {
    /// Todas las funciones admitidas.
    pub const TODAS: [FuncionTrabajador; 5] = [
        FuncionTrabajador::TECNICO,
        FuncionTrabajador::SECRETARIA,
        FuncionTrabajador::ADMINISTRACION,
        FuncionTrabajador::TRANSPORTE,
        FuncionTrabajador::OTRO,
    ];

    /// Nombre exacto de la función tal como se persiste en la base de datos.
    pub fn nombre(self) -> &'static str {
        match self {
            FuncionTrabajador::TECNICO => "TECNICO",
            FuncionTrabajador::SECRETARIA => "SECRETARIA",
            FuncionTrabajador::ADMINISTRACION => "ADMINISTRACION",
            FuncionTrabajador::TRANSPORTE => "TRANSPORTE",
            FuncionTrabajador::OTRO => "OTRO",
        }
    }

    /// Convierte un texto en una función de trabajador.
    pub fn desde_texto(valor: &str) -> Result<Self, ErrorDominio> {
        match valor.trim() {
            "TECNICO" => Ok(FuncionTrabajador::TECNICO),
            "SECRETARIA" => Ok(FuncionTrabajador::SECRETARIA),
            "ADMINISTRACION" => Ok(FuncionTrabajador::ADMINISTRACION),
            "TRANSPORTE" => Ok(FuncionTrabajador::TRANSPORTE),
            "OTRO" => Ok(FuncionTrabajador::OTRO),
            otro => Err(ErrorDominio::validacion(format!(
                "Función de trabajador desconocida: {otro}."
            ))),
        }
    }
}

impl fmt::Display for FuncionTrabajador {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nombre())
    }
}

impl FromStr for FuncionTrabajador {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::desde_texto(s)
    }
}
