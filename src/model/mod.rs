//! Capa de dominio del sistema del laboratorio dental.
//!
//! Conserva las entidades, enumeraciones, traits y reglas de negocio del
//! modelo Java original.

pub mod actividad_trabajo;
pub mod capacidad_laboratorio;
pub mod clinica_dental;
pub mod constants;
pub mod dentista;
pub mod error;
pub mod evento_trabajo;
pub mod interfaces;
pub mod paciente;
pub mod protesis_fija;
pub mod protesis_removible;
pub mod trabajador;
pub mod trabajo_dental;
pub mod transportista_externo;
pub(crate) mod validacion;

pub use capacidad_laboratorio::CapacidadLaboratorio;
pub use clinica_dental::ClinicaDental;
pub use dentista::Dentista;
pub use error::ErrorDominio;
pub use interfaces::{ResponsableRetiro, ResponsableTraslado};
pub use paciente::Paciente;
pub use protesis_fija::ProtesisFija;
pub use protesis_removible::ProtesisRemovible;
pub use trabajador::Trabajador;
#[cfg(test)]
pub use trabajo_dental::TrabajoBase;
pub use trabajo_dental::TrabajoDental;
pub use transportista_externo::TransportistaExterno;

#[cfg(test)]
mod tests;
