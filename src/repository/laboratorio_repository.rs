//! Abstracción de acceso y gestión de datos del laboratorio dental.

use crate::dao::PersistenciaError;
use crate::model::constants::EstadoTrabajo;
use crate::model::{ClinicaDental, Dentista, Paciente, Trabajador, TrabajoDental};

/// Define las operaciones de acceso y gestión de datos del laboratorio dental.
///
/// Centraliza las operaciones CRUD de clínicas, dentistas, pacientes,
/// trabajadores, trabajos dentales y técnicos asignados.
pub trait LaboratorioRepository {
    // -------- CLÍNICA --------
    /// Obtiene todas las clínicas.
    fn obtener_clinicas(&self) -> Result<Vec<ClinicaDental>, PersistenciaError>;
    /// Obtiene una clínica por su identificador.
    fn obtener_clinica_por_id(&self, id: i32) -> Result<Option<ClinicaDental>, PersistenciaError>;
    /// Inserta una clínica.
    fn insertar_clinica(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError>;
    /// Actualiza una clínica.
    fn actualizar_clinica(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError>;
    /// Elimina una clínica.
    fn eliminar_clinica(&self, id: i32) -> Result<(), PersistenciaError>;

    // -------- DENTISTA --------
    /// Obtiene todos los dentistas.
    fn obtener_dentistas(&self) -> Result<Vec<Dentista>, PersistenciaError>;
    /// Obtiene los dentistas de una clínica.
    fn obtener_dentistas_por_clinica(
        &self,
        id_clinica: i32,
    ) -> Result<Vec<Dentista>, PersistenciaError>;
    /// Obtiene un dentista por su identificador.
    fn obtener_dentista_por_id(&self, id: i32) -> Result<Option<Dentista>, PersistenciaError>;
    /// Inserta un dentista asociado a una clínica.
    fn insertar_dentista(
        &self,
        dentista: &Dentista,
        id_clinica: i32,
    ) -> Result<(), PersistenciaError>;
    /// Actualiza un dentista.
    fn actualizar_dentista(&self, dentista: &Dentista) -> Result<(), PersistenciaError>;
    /// Elimina un dentista.
    fn eliminar_dentista(&self, id: i32) -> Result<(), PersistenciaError>;

    // -------- PACIENTE --------
    /// Obtiene todos los pacientes.
    fn obtener_pacientes(&self) -> Result<Vec<Paciente>, PersistenciaError>;
    /// Obtiene un paciente por su identificador.
    fn obtener_paciente_por_id(&self, id: i32) -> Result<Option<Paciente>, PersistenciaError>;
    /// Inserta un paciente.
    fn insertar_paciente(&self, paciente: &Paciente) -> Result<(), PersistenciaError>;
    /// Actualiza un paciente.
    fn actualizar_paciente(&self, paciente: &Paciente) -> Result<(), PersistenciaError>;
    /// Elimina un paciente.
    fn eliminar_paciente(&self, id: i32) -> Result<(), PersistenciaError>;

    // -------- TRABAJADOR --------
    /// Obtiene todos los trabajadores.
    fn obtener_trabajadores(&self) -> Result<Vec<Trabajador>, PersistenciaError>;
    /// Obtiene un trabajador por su identificador.
    fn obtener_trabajador_por_id(&self, id: i32) -> Result<Option<Trabajador>, PersistenciaError>;
    /// Inserta un trabajador.
    fn insertar_trabajador(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError>;
    /// Actualiza un trabajador.
    fn actualizar_trabajador(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError>;
    /// Elimina un trabajador.
    fn eliminar_trabajador(&self, id: i32) -> Result<(), PersistenciaError>;

    // -------- TRABAJO DENTAL --------
    /// Obtiene todos los trabajos dentales.
    fn obtener_trabajos(&self) -> Result<Vec<TrabajoDental>, PersistenciaError>;
    /// Obtiene un trabajo dental por su identificador.
    fn obtener_trabajo_por_id(&self, id: i32) -> Result<Option<TrabajoDental>, PersistenciaError>;
    /// Cuenta los trabajos activos (estado distinto de `ENTREGADO`).
    fn contar_trabajos_activos(&self) -> Result<i32, PersistenciaError>;
    /// Cuenta los trabajos activos de un tipo (`FIJA` o `REMOVIBLE`).
    fn contar_trabajos_activos_por_tipo(&self, tipo: &str) -> Result<i32, PersistenciaError>;
    /// Cuenta los trabajos activos de una clínica.
    fn contar_trabajos_activos_por_clinica(
        &self,
        clinica_id: i32,
    ) -> Result<i32, PersistenciaError>;
    /// Inserta un trabajo dental.
    fn insertar_trabajo(&self, trabajo: &mut TrabajoDental) -> Result<(), PersistenciaError>;
    /// Actualiza un trabajo dental.
    fn actualizar_trabajo(&self, trabajo: &TrabajoDental) -> Result<(), PersistenciaError>;
    /// Actualiza el estado de un trabajo dental.
    fn actualizar_estado_trabajo(
        &self,
        id: i32,
        estado: EstadoTrabajo,
    ) -> Result<(), PersistenciaError>;
    /// Elimina un trabajo dental.
    fn eliminar_trabajo(&self, id: i32) -> Result<(), PersistenciaError>;

    // -------- TÉCNICOS DE TRABAJOS --------
    /// Asigna un técnico a un trabajo.
    fn asignar_tecnico(&self, trabajo_id: i32, trabajador_id: i32)
        -> Result<(), PersistenciaError>;
    /// Reemplaza un técnico asignado por otro.
    fn reemplazar_tecnico(
        &self,
        trabajo_id: i32,
        tecnico_actual_id: i32,
        nuevo_tecnico_id: i32,
    ) -> Result<(), PersistenciaError>;
    /// Elimina un técnico asignado a un trabajo.
    fn eliminar_tecnico(&self, trabajo_id: i32, trabajador_id: i32)
        -> Result<(), PersistenciaError>;
}
