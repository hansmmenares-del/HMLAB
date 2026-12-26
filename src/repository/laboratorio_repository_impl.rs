//! Implementación del repositorio que coordina los DAO de MariaDB.

use crate::dao::{
    ClinicaDao, ClinicaDaoImpl, DentistaDao, DentistaDaoImpl, PacienteDao, PacienteDaoImpl,
    PersistenciaError, TrabajadorDao, TrabajadorDaoImpl, TrabajoDentalDao, TrabajoDentalDaoImpl,
};
use crate::model::constants::EstadoTrabajo;
use crate::model::{ClinicaDental, Dentista, ErrorDominio, Paciente, Trabajador, TrabajoDental};
use crate::repository::LaboratorioRepository;

/// Implementación del repositorio del laboratorio dental.
///
/// Coordina las operaciones de clínicas, dentistas, pacientes, trabajadores,
/// trabajos dentales y técnicos usando exclusivamente la capa DAO.
pub struct LaboratorioRepositoryImpl {
    clinica_dao: Box<dyn ClinicaDao>,
    dentista_dao: Box<dyn DentistaDao>,
    paciente_dao: Box<dyn PacienteDao>,
    trabajador_dao: Box<dyn TrabajadorDao>,
    trabajo_dental_dao: Box<dyn TrabajoDentalDao>,
}

impl LaboratorioRepositoryImpl {
    /// Crea el repositorio con los DAO MariaDB por defecto.
    pub fn new() -> Self {
        Self {
            clinica_dao: Box::new(ClinicaDaoImpl::new()),
            dentista_dao: Box::new(DentistaDaoImpl::new()),
            paciente_dao: Box::new(PacienteDaoImpl::new()),
            trabajador_dao: Box::new(TrabajadorDaoImpl::new()),
            trabajo_dental_dao: Box::new(TrabajoDentalDaoImpl::new()),
        }
    }

    fn buscar_tecnico(
        trabajo: &TrabajoDental,
        trabajador_id: i32,
    ) -> Result<Trabajador, PersistenciaError> {
        trabajo
            .tecnicos()
            .iter()
            .find(|tecnico| tecnico.id() == trabajador_id)
            .cloned()
            .ok_or_else(|| {
                PersistenciaError::no_encontrado("El técnico no está asignado a este trabajo.")
            })
    }
}

impl Default for LaboratorioRepositoryImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl LaboratorioRepository for LaboratorioRepositoryImpl {
    // -------- CLÍNICA --------

    fn obtener_clinicas(&self) -> Result<Vec<ClinicaDental>, PersistenciaError> {
        self.clinica_dao.obtener_todos()
    }

    fn obtener_clinica_por_id(&self, id: i32) -> Result<Option<ClinicaDental>, PersistenciaError> {
        self.clinica_dao.obtener_por_id(id)
    }

    fn insertar_clinica(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError> {
        self.clinica_dao.insertar(clinica)
    }

    fn actualizar_clinica(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError> {
        self.clinica_dao.actualizar(clinica)
    }

    fn eliminar_clinica(&self, id: i32) -> Result<(), PersistenciaError> {
        self.clinica_dao.eliminar(id)
    }

    // -------- DENTISTA --------

    fn obtener_dentistas(&self) -> Result<Vec<Dentista>, PersistenciaError> {
        self.dentista_dao.obtener_todos()
    }

    fn obtener_dentistas_por_clinica(
        &self,
        id_clinica: i32,
    ) -> Result<Vec<Dentista>, PersistenciaError> {
        self.dentista_dao.obtener_por_clinica(id_clinica)
    }

    fn obtener_dentista_por_id(&self, id: i32) -> Result<Option<Dentista>, PersistenciaError> {
        self.dentista_dao.obtener_por_id(id)
    }

    fn insertar_dentista(
        &self,
        dentista: &Dentista,
        id_clinica: i32,
    ) -> Result<(), PersistenciaError> {
        self.dentista_dao.insertar(dentista, id_clinica)
    }

    fn actualizar_dentista(&self, dentista: &Dentista) -> Result<(), PersistenciaError> {
        self.dentista_dao.actualizar(dentista)
    }

    fn eliminar_dentista(&self, id: i32) -> Result<(), PersistenciaError> {
        self.dentista_dao.eliminar(id)
    }

    // -------- PACIENTE --------

    fn obtener_pacientes(&self) -> Result<Vec<Paciente>, PersistenciaError> {
        self.paciente_dao.obtener_todos()
    }

    fn obtener_paciente_por_id(&self, id: i32) -> Result<Option<Paciente>, PersistenciaError> {
        self.paciente_dao.obtener_por_id(id)
    }

    fn insertar_paciente(&self, paciente: &Paciente) -> Result<(), PersistenciaError> {
        self.paciente_dao.insertar(paciente)
    }

    fn actualizar_paciente(&self, paciente: &Paciente) -> Result<(), PersistenciaError> {
        self.paciente_dao.actualizar(paciente)
    }

    fn eliminar_paciente(&self, id: i32) -> Result<(), PersistenciaError> {
        self.paciente_dao.eliminar(id)
    }

    // -------- TRABAJADOR --------

    fn obtener_trabajadores(&self) -> Result<Vec<Trabajador>, PersistenciaError> {
        self.trabajador_dao.obtener_todos()
    }

    fn obtener_trabajador_por_id(&self, id: i32) -> Result<Option<Trabajador>, PersistenciaError> {
        self.trabajador_dao.obtener_por_id(id)
    }

    fn insertar_trabajador(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError> {
        self.trabajador_dao.insertar(trabajador)
    }

    fn actualizar_trabajador(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError> {
        self.trabajador_dao.actualizar(trabajador)
    }

    fn eliminar_trabajador(&self, id: i32) -> Result<(), PersistenciaError> {
        self.trabajador_dao.eliminar(id)
    }

    // -------- TRABAJO DENTAL --------

    fn obtener_trabajos(&self) -> Result<Vec<TrabajoDental>, PersistenciaError> {
        self.trabajo_dental_dao.obtener_todos()
    }

    fn obtener_trabajo_por_id(&self, id: i32) -> Result<Option<TrabajoDental>, PersistenciaError> {
        self.trabajo_dental_dao.obtener_por_id(id)
    }

    fn contar_trabajos_activos(&self) -> Result<i32, PersistenciaError> {
        self.trabajo_dental_dao.contar_activos()
    }

    fn contar_trabajos_activos_por_tipo(&self, tipo: &str) -> Result<i32, PersistenciaError> {
        self.trabajo_dental_dao.contar_activos_por_tipo(tipo)
    }

    fn contar_trabajos_activos_por_clinica(
        &self,
        clinica_id: i32,
    ) -> Result<i32, PersistenciaError> {
        self.trabajo_dental_dao.contar_activos_por_clinica(clinica_id)
    }

    fn insertar_trabajo(&self, trabajo: &mut TrabajoDental) -> Result<(), PersistenciaError> {
        self.trabajo_dental_dao.insertar(trabajo)
    }

    fn actualizar_trabajo(&self, trabajo: &TrabajoDental) -> Result<(), PersistenciaError> {
        self.trabajo_dental_dao.actualizar(trabajo)
    }

    fn actualizar_estado_trabajo(
        &self,
        id: i32,
        estado: EstadoTrabajo,
    ) -> Result<(), PersistenciaError> {
        let mut trabajo = self
            .trabajo_dental_dao
            .obtener_por_id(id)?
            .ok_or_else(|| {
                PersistenciaError::no_encontrado("No se encontró el trabajo seleccionado.")
            })?;

        if trabajo.estado().es_final() {
            return Err(ErrorDominio::estado_invalido(format!(
                "El trabajo {} ya se encuentra en estado ENTREGADO.",
                trabajo.codigo()
            ))
            .into());
        }

        let fecha = chrono::Local::now().naive_local();
        let responsable = trabajo.responsable_retiro().clone();
        trabajo.avanzar_estado(estado, fecha, Some(&responsable))?;

        self.trabajo_dental_dao.actualizar_estado(id, estado)
    }

    fn eliminar_trabajo(&self, id: i32) -> Result<(), PersistenciaError> {
        self.trabajo_dental_dao.eliminar(id)
    }

    // -------- TÉCNICOS DE TRABAJOS --------

    fn asignar_tecnico(
        &self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        let trabajo = self.trabajo_dental_dao.obtener_por_id(trabajo_id)?;
        let tecnico = self.trabajador_dao.obtener_por_id(trabajador_id)?;
        let (Some(mut trabajo), Some(tecnico)) = (trabajo, tecnico) else {
            return Err(PersistenciaError::no_encontrado(
                "No se encontró el trabajo o el trabajador seleccionado.",
            ));
        };
        trabajo.agregar_tecnico(&tecnico)?;
        self.trabajo_dental_dao
            .insertar_tecnico(trabajo_id, trabajador_id)
    }

    fn reemplazar_tecnico(
        &self,
        trabajo_id: i32,
        tecnico_actual_id: i32,
        nuevo_tecnico_id: i32,
    ) -> Result<(), PersistenciaError> {
        if tecnico_actual_id == nuevo_tecnico_id {
            return Err(ErrorDominio::validacion("Debe seleccionar un técnico diferente.").into());
        }
        let trabajo = self.trabajo_dental_dao.obtener_por_id(trabajo_id)?;
        let nuevo_tecnico = self.trabajador_dao.obtener_por_id(nuevo_tecnico_id)?;
        let (Some(mut trabajo), Some(nuevo_tecnico)) = (trabajo, nuevo_tecnico) else {
            return Err(PersistenciaError::no_encontrado(
                "No se encontró el trabajo o el trabajador seleccionado.",
            ));
        };
        let tecnico_actual = Self::buscar_tecnico(&trabajo, tecnico_actual_id)?;
        trabajo.quitar_tecnico(&tecnico_actual)?;
        trabajo.agregar_tecnico(&nuevo_tecnico)?;
        self.trabajo_dental_dao
            .actualizar_tecnico(trabajo_id, tecnico_actual_id, nuevo_tecnico_id)
    }

    fn eliminar_tecnico(
        &self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        let trabajo = self.trabajo_dental_dao.obtener_por_id(trabajo_id)?;
        let mut trabajo = trabajo.ok_or_else(|| {
            PersistenciaError::no_encontrado("No se encontró el trabajo seleccionado.")
        })?;
        let tecnico = Self::buscar_tecnico(&trabajo, trabajador_id)?;
        trabajo.quitar_tecnico(&tecnico)?;
        self.trabajo_dental_dao
            .eliminar_tecnico(trabajo_id, trabajador_id)
    }
}
