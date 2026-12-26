//! Controladores de la aplicación del laboratorio dental.
//!
//! Adaptan las acciones de los controladores JavaFX originales a Rust. No
//! contienen SQL ni ventanas: coordinan el repositorio y mantienen el estado
//! de la vista (listas, filtros, selección y mensajes).

pub mod primary_controller;
pub mod secondary_controller;
pub mod terciary_controller;

pub use primary_controller::PrimaryController;
pub use secondary_controller::{DatosFormularioTrabajo, SecondaryController};
pub use terciary_controller::TerciaryController;

use crate::dao::PersistenciaError;
use crate::model::ErrorDominio;

/// Crea un error de validación de controlador.
pub(crate) fn error_validacion(mensaje: &str) -> PersistenciaError {
    PersistenciaError::Dominio(ErrorDominio::validacion(mensaje))
}

/// Error mostrado cuando un campo numérico no se puede interpretar.
pub(crate) fn error_campos_numericos() -> PersistenciaError {
    error_validacion("Verifique los campos numéricos (IDs, cantidad y valor unitario).")
}
