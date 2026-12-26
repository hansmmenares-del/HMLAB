//! Persona que trabaja en el laboratorio y puede asumir funciones operativas.

use crate::model::constants::FuncionTrabajador;
use crate::model::interfaces::ResponsableTraslado;
use crate::model::validacion::texto_obligatorio;
use crate::model::ErrorDominio;

/// Persona que trabaja en el laboratorio y puede asumir funciones operativas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trabajador {
    id: i32,
    nombre_completo: String,
    funcion: FuncionTrabajador,
}

impl Trabajador {
    /// Crea un trabajador con identificador positivo, nombre y función.
    pub fn new(
        id: i32,
        nombre_completo: &str,
        funcion: FuncionTrabajador,
    ) -> Result<Self, ErrorDominio> {
        if id <= 0 {
            return Err(ErrorDominio::validacion(
                "El ID del trabajador debe ser mayor que cero.",
            ));
        }
        let nombre_completo =
            texto_obligatorio(nombre_completo, "El nombre del trabajador no puede estar vacío.")?;
        Ok(Self {
            id,
            nombre_completo,
            funcion,
        })
    }

    /// Identificador del trabajador.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Nombre completo del trabajador.
    pub fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }

    /// Función o cargo del trabajador.
    pub fn funcion(&self) -> FuncionTrabajador {
        self.funcion
    }

    /// Indica si el trabajador puede ser asignado como técnico de un trabajo.
    pub fn es_tecnico(&self) -> bool {
        self.funcion == FuncionTrabajador::TECNICO
    }

    /// Actualiza la función del trabajador.
    pub fn set_funcion(&mut self, funcion: FuncionTrabajador) {
        self.funcion = funcion;
    }

    /// Actualiza el nombre completo validando que no esté vacío.
    pub fn set_nombre_completo(&mut self, nombre_completo: &str) -> Result<(), ErrorDominio> {
        self.nombre_completo =
            texto_obligatorio(nombre_completo, "El nombre del trabajador no puede estar vacío.")?;
        Ok(())
    }
}

impl ResponsableTraslado for Trabajador {
    fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }
}
