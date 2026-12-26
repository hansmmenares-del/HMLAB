//! Responsables del retiro, despacho o entrega de trabajos.

use crate::model::transportista_externo::TransportistaExterno;
use crate::model::trabajador::Trabajador;

/// Identifica a una persona que puede realizar el retiro o entrega de trabajos.
///
/// Lo implementan los trabajadores del laboratorio y los transportistas externos.
pub trait ResponsableTraslado {
    /// Nombre completo del responsable.
    fn nombre_completo(&self) -> &str;
}

/// Responsable concreto del retiro de un trabajo dental.
///
/// Mantiene separados a los trabajadores del laboratorio y a los
/// transportistas externos, tal como en el modelo Java.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponsableRetiro {
    /// Trabajador registrado en el laboratorio.
    Trabajador(Trabajador),
    /// Persona externa contratada para el transporte.
    Externo(TransportistaExterno),
}

impl ResponsableRetiro {
    /// Nombre completo del responsable.
    pub fn nombre_completo(&self) -> &str {
        match self {
            Self::Trabajador(trabajador) => trabajador.nombre_completo(),
            Self::Externo(externo) => externo.nombre_completo(),
        }
    }

    /// Devuelve el trabajador cuando el responsable es del laboratorio.
    pub fn como_trabajador(&self) -> Option<&Trabajador> {
        match self {
            Self::Trabajador(trabajador) => Some(trabajador),
            Self::Externo(_) => None,
        }
    }

    /// Devuelve el transportista externo cuando el responsable no es del laboratorio.
    pub fn como_externo(&self) -> Option<&TransportistaExterno> {
        match self {
            Self::Externo(externo) => Some(externo),
            Self::Trabajador(_) => None,
        }
    }

    /// Indica si el responsable es un trabajador del laboratorio.
    pub fn es_trabajador(&self) -> bool {
        matches!(self, Self::Trabajador(_))
    }

    /// Indica si el responsable es un transportista externo.
    pub fn es_externo(&self) -> bool {
        matches!(self, Self::Externo(_))
    }
}

impl ResponsableTraslado for ResponsableRetiro {
    fn nombre_completo(&self) -> &str {
        ResponsableRetiro::nombre_completo(self)
    }
}

impl From<Trabajador> for ResponsableRetiro {
    fn from(trabajador: Trabajador) -> Self {
        Self::Trabajador(trabajador)
    }
}

impl From<TransportistaExterno> for ResponsableRetiro {
    fn from(externo: TransportistaExterno) -> Self {
        Self::Externo(externo)
    }
}
