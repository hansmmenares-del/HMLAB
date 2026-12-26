//! Implementación MariaDB de `PacienteDao`.

use mysql::prelude::Queryable;
use mysql::Conn;

use crate::config::{ConexionBD, ConfiguracionBd};
use crate::dao::persistencia_exception::PersistenciaError;
use crate::dao::PacienteDao;
use crate::model::Paciente;

/// Implementación del DAO de pacientes sobre MariaDB.
pub struct PacienteDaoImpl {
    configuracion: ConfiguracionBd,
}

impl PacienteDaoImpl {
    const SQL_OBTENER_TODOS: &'static str =
        "SELECT id, identificador_clinica, nombre_completo FROM paciente";
    const SQL_OBTENER_POR_ID: &'static str =
        "SELECT id, identificador_clinica, nombre_completo FROM paciente WHERE id = ?";
    const SQL_INSERTAR: &'static str =
        "INSERT INTO paciente (id, identificador_clinica, nombre_completo) VALUES (?, ?, ?)";
    const SQL_ACTUALIZAR: &'static str =
        "UPDATE paciente SET identificador_clinica = ?, nombre_completo = ? WHERE id = ?";
    const SQL_ELIMINAR: &'static str = "DELETE FROM paciente WHERE id = ?";

    /// Crea el DAO con la configuración tomada del entorno.
    pub fn new() -> Self {
        Self {
            configuracion: ConfiguracionBd::desde_entorno(),
        }
    }

    fn conectar(&self) -> Result<Conn, PersistenciaError> {
        ConexionBD::conectar(&self.configuracion).map_err(PersistenciaError::from)
    }

    fn construir(fila: (i32, String, String)) -> Result<Paciente, PersistenciaError> {
        let (id, identificador_clinica, nombre_completo) = fila;
        Ok(Paciente::new(id, &identificador_clinica, &nombre_completo)?)
    }
}

impl Default for PacienteDaoImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl PacienteDao for PacienteDaoImpl {
    fn obtener_todos(&self) -> Result<Vec<Paciente>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let filas = conexion
                .query::<(i32, String, String), _>(Self::SQL_OBTENER_TODOS)
                .map_err(PersistenciaError::from)?;
            filas
                .into_iter()
                .map(Self::construir)
                .collect::<Result<Vec<_>, PersistenciaError>>()
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener los pacientes"))
    }

    fn obtener_por_id(&self, id: i32) -> Result<Option<Paciente>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let fila = conexion
                .exec_first::<(i32, String, String), _, _>(Self::SQL_OBTENER_POR_ID, (id,))
                .map_err(PersistenciaError::from)?;
            match fila {
                Some(fila) => Ok(Some(Self::construir(fila)?)),
                None => Ok(None),
            }
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener el paciente"))
    }

    fn insertar(&self, paciente: &Paciente) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(
                    Self::SQL_INSERTAR,
                    (
                        paciente.id(),
                        paciente.identificador_clinica(),
                        paciente.nombre_completo(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al insertar el paciente"))
    }

    fn actualizar(&self, paciente: &Paciente) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(
                    Self::SQL_ACTUALIZAR,
                    (
                        paciente.identificador_clinica(),
                        paciente.nombre_completo(),
                        paciente.id(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al actualizar el paciente"))
    }

    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(Self::SQL_ELIMINAR, (id,))
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al eliminar el paciente"))
    }
}
