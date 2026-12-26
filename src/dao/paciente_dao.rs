//! Interfaz DAO para pacientes.

use crate::dao::persistencia_exception::PersistenciaError;
use crate::model::Paciente;

/// Contrato de persistencia para pacientes.
pub trait PacienteDao {
    /// Obtiene todos los pacientes.
    fn obtener_todos(&self) -> Result<Vec<Paciente>, PersistenciaError>;

    /// Obtiene un paciente por su identificador.
    fn obtener_por_id(&self, id: i32) -> Result<Option<Paciente>, PersistenciaError>;

    /// Inserta un paciente.
    fn insertar(&self, paciente: &Paciente) -> Result<(), PersistenciaError>;

    /// Actualiza un paciente existente.
    fn actualizar(&self, paciente: &Paciente) -> Result<(), PersistenciaError>;

    /// Elimina un paciente por su identificador.
    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError>;
}
