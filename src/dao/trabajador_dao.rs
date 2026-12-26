//! Interfaz DAO para trabajadores del laboratorio.

use crate::dao::persistencia_exception::PersistenciaError;
use crate::model::Trabajador;

/// Contrato de persistencia para trabajadores.
pub trait TrabajadorDao {
    /// Obtiene todos los trabajadores.
    fn obtener_todos(&self) -> Result<Vec<Trabajador>, PersistenciaError>;

    /// Obtiene un trabajador por su identificador.
    fn obtener_por_id(&self, id: i32) -> Result<Option<Trabajador>, PersistenciaError>;

    /// Inserta un trabajador.
    fn insertar(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError>;

    /// Actualiza un trabajador existente.
    fn actualizar(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError>;

    /// Elimina un trabajador por su identificador.
    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError>;
}
