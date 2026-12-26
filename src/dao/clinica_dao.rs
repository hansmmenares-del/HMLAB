//! Interfaz DAO para clínicas dentales.

use crate::dao::persistencia_exception::PersistenciaError;
use crate::model::ClinicaDental;

/// Contrato de persistencia para clínicas.
pub trait ClinicaDao {
    /// Obtiene todas las clínicas con sus dentistas.
    fn obtener_todos(&self) -> Result<Vec<ClinicaDental>, PersistenciaError>;

    /// Obtiene una clínica por su identificador.
    fn obtener_por_id(&self, id: i32) -> Result<Option<ClinicaDental>, PersistenciaError>;

    /// Inserta una clínica.
    fn insertar(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError>;

    /// Actualiza una clínica existente.
    fn actualizar(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError>;

    /// Elimina una clínica por su identificador.
    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError>;
}
