//! Interfaz DAO para trabajos dentales, detalles de prótesis y técnicos.

use crate::dao::persistencia_exception::PersistenciaError;
use crate::model::constants::EstadoTrabajo;
use crate::model::TrabajoDental;

/// Contrato de persistencia para trabajos dentales.
pub trait TrabajoDentalDao {
    /// Obtiene todos los trabajos dentales con sus prótesis, técnicos y relaciones.
    fn obtener_todos(&self) -> Result<Vec<TrabajoDental>, PersistenciaError>;

    /// Obtiene un trabajo dental por su identificador.
    fn obtener_por_id(&self, id: i32) -> Result<Option<TrabajoDental>, PersistenciaError>;

    /// Inserta un trabajo y su detalle de prótesis en una transacción.
    ///
    /// Valida las capacidades del laboratorio y de la clínica, y actualiza el ID
    /// generado en el trabajo recibido.
    fn insertar(&self, trabajo: &mut TrabajoDental) -> Result<(), PersistenciaError>;

    /// Actualiza un trabajo y reemplaza su detalle de prótesis en una transacción.
    fn actualizar(&self, trabajo: &TrabajoDental) -> Result<(), PersistenciaError>;

    /// Actualiza solo el estado de un trabajo.
    fn actualizar_estado(&self, id: i32, estado: EstadoTrabajo) -> Result<(), PersistenciaError>;

    /// Elimina un trabajo y sus prótesis asociadas en una transacción.
    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError>;

    /// Cuenta los trabajos cuyo estado es distinto de `ENTREGADO`.
    fn contar_activos(&self) -> Result<i32, PersistenciaError>;

    /// Cuenta los trabajos activos de un tipo (`FIJA` o `REMOVIBLE`).
    fn contar_activos_por_tipo(&self, tipo: &str) -> Result<i32, PersistenciaError>;

    /// Cuenta los trabajos activos de una clínica.
    fn contar_activos_por_clinica(&self, clinica_id: i32) -> Result<i32, PersistenciaError>;

    /// Asigna un técnico a un trabajo.
    fn insertar_tecnico(&self, trabajo_id: i32, trabajador_id: i32)
        -> Result<(), PersistenciaError>;

    /// Reemplaza un técnico asignado por otro.
    fn actualizar_tecnico(
        &self,
        trabajo_id: i32,
        tecnico_actual_id: i32,
        nuevo_tecnico_id: i32,
    ) -> Result<(), PersistenciaError>;

    /// Elimina la asignación de un técnico a un trabajo.
    fn eliminar_tecnico(&self, trabajo_id: i32, trabajador_id: i32)
        -> Result<(), PersistenciaError>;
}
