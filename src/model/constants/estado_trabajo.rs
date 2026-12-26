//! Estado operacional de un trabajo dental.

use std::fmt;
use std::str::FromStr;

use crate::model::ErrorDominio;

/// Estados operacionales permitidos para un trabajo dental, en su orden de avance.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EstadoTrabajo {
    /// El trabajo fue recogido desde la clínica.
    RETIRADO,
    /// El trabajo ingresó físicamente al laboratorio.
    RECIBIDO,
    /// Secretaría ingresó los antecedentes del trabajo.
    REGISTRADO,
    /// El trabajo se encuentra en elaboración por los técnicos.
    EN_PROCESO,
    /// Los técnicos terminaron las tareas.
    TERMINADO,
    /// El trabajo fue devuelto al área administrativa.
    EN_SECRETARIA,
    /// El trabajo fue entregado a la persona encargada del despacho.
    EN_DESPACHO,
    /// El trabajo llegó a la clínica dental. Estado final.
    ENTREGADO,
}

impl EstadoTrabajo {
    /// Todos los estados en el orden de la secuencia operacional.
    pub const TODOS: [EstadoTrabajo; 8] = [
        EstadoTrabajo::RETIRADO,
        EstadoTrabajo::RECIBIDO,
        EstadoTrabajo::REGISTRADO,
        EstadoTrabajo::EN_PROCESO,
        EstadoTrabajo::TERMINADO,
        EstadoTrabajo::EN_SECRETARIA,
        EstadoTrabajo::EN_DESPACHO,
        EstadoTrabajo::ENTREGADO,
    ];

    /// Devuelve el estado siguiente a la secuencia.
    ///
    /// Devuelve `None` cuando el estado actual es `ENTREGADO` (estado final).
    pub fn siguiente(self) -> Option<EstadoTrabajo> {
        match self {
            EstadoTrabajo::RETIRADO => Some(EstadoTrabajo::RECIBIDO),
            EstadoTrabajo::RECIBIDO => Some(EstadoTrabajo::REGISTRADO),
            EstadoTrabajo::REGISTRADO => Some(EstadoTrabajo::EN_PROCESO),
            EstadoTrabajo::EN_PROCESO => Some(EstadoTrabajo::TERMINADO),
            EstadoTrabajo::TERMINADO => Some(EstadoTrabajo::EN_SECRETARIA),
            EstadoTrabajo::EN_SECRETARIA => Some(EstadoTrabajo::EN_DESPACHO),
            EstadoTrabajo::EN_DESPACHO => Some(EstadoTrabajo::ENTREGADO),
            EstadoTrabajo::ENTREGADO => None,
        }
    }

    /// Posición del estado dentro de la secuencia (equivale a `ordinal()` en Java).
    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// Indica si el estado es el estado final `ENTREGADO`.
    pub fn es_final(self) -> bool {
        self == EstadoTrabajo::ENTREGADO
    }

    /// Nombre exacto del estado tal como se persiste en la base de datos.
    pub fn nombre(self) -> &'static str {
        match self {
            EstadoTrabajo::RETIRADO => "RETIRADO",
            EstadoTrabajo::RECIBIDO => "RECIBIDO",
            EstadoTrabajo::REGISTRADO => "REGISTRADO",
            EstadoTrabajo::EN_PROCESO => "EN_PROCESO",
            EstadoTrabajo::TERMINADO => "TERMINADO",
            EstadoTrabajo::EN_SECRETARIA => "EN_SECRETARIA",
            EstadoTrabajo::EN_DESPACHO => "EN_DESPACHO",
            EstadoTrabajo::ENTREGADO => "ENTREGADO",
        }
    }

    /// Convierte un texto en un estado, sin distinguir espacios externos.
    pub fn desde_texto(valor: &str) -> Result<Self, ErrorDominio> {
        match valor.trim() {
            "RETIRADO" => Ok(EstadoTrabajo::RETIRADO),
            "RECIBIDO" => Ok(EstadoTrabajo::RECIBIDO),
            "REGISTRADO" => Ok(EstadoTrabajo::REGISTRADO),
            "EN_PROCESO" => Ok(EstadoTrabajo::EN_PROCESO),
            "TERMINADO" => Ok(EstadoTrabajo::TERMINADO),
            "EN_SECRETARIA" => Ok(EstadoTrabajo::EN_SECRETARIA),
            "EN_DESPACHO" => Ok(EstadoTrabajo::EN_DESPACHO),
            "ENTREGADO" => Ok(EstadoTrabajo::ENTREGADO),
            otro => Err(ErrorDominio::validacion(format!(
                "Estado de trabajo desconocido: {otro}."
            ))),
        }
    }
}

impl fmt::Display for EstadoTrabajo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nombre())
    }
}

impl FromStr for EstadoTrabajo {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::desde_texto(s)
    }
}
