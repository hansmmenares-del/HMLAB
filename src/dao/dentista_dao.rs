//! Interfaz DAO para dentistas.

use crate::dao::persistencia_exception::PersistenciaError;
use crate::model::Dentista;

/// Contrato de persistencia para dentistas.
pub trait DentistaDao {
    /// Obtiene todos los dentistas.
    fn obtener_todos(&self) -> Result<Vec<Dentista>, PersistenciaError>;

    /// Obtiene los dentistas de una clínica.
    fn obtener_por_clinica(&self, id_clinica: i32) -> Result<Vec<Dentista>, PersistenciaError>;

    /// Obtiene un dentista por su identificador.
    fn obtener_por_id(&self, id: i32) -> Result<Option<Dentista>, PersistenciaError>;

    /// Inserta un dentista asociado a una clínica.
    fn insertar(&self, dentista: &Dentista, id_clinica: i32) -> Result<(), PersistenciaError>;

    /// Actualiza un dentista existente.
    fn actualizar(&self, dentista: &Dentista) -> Result<(), PersistenciaError>;

    /// Elimina un dentista por su identificador.
    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError>;
}
