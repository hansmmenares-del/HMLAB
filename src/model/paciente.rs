//! Paciente identificado tanto por la clínica como por el laboratorio.

use crate::model::validacion::texto_obligatorio;
use crate::model::ErrorDominio;

/// Paciente identificado tanto por la clínica como por el laboratorio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paciente {
    id: i32,
    nombre_completo: String,
    identificador_clinica: String,
}

impl Paciente {
    /// Crea un paciente validando su identificador y sus textos obligatorios.
    ///
    /// El identificador del laboratorio admite cero; un valor negativo es inválido.
    pub fn new(
        id: i32,
        identificador_clinica: &str,
        nombre_completo: &str,
    ) -> Result<Self, ErrorDominio> {
        if id < 0 {
            return Err(ErrorDominio::validacion(
                "El ID del paciente no puede ser negativo.",
            ));
        }
        let nombre_completo =
            texto_obligatorio(nombre_completo, "El nombre del paciente no puede estar vacío.")?;
        let identificador_clinica = texto_obligatorio(
            identificador_clinica,
            "El identificador de la clínica no puede estar vacío.",
        )?;
        Ok(Self {
            id,
            nombre_completo,
            identificador_clinica,
        })
    }

    /// Identificador interno del paciente en el laboratorio.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Nombre completo del paciente.
    pub fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }

    /// Identificador del paciente en la clínica dental.
    pub fn identificador_clinica(&self) -> &str {
        &self.identificador_clinica
    }
}
