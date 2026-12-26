//! Implementación MariaDB de `TrabajadorDao`.

use mysql::prelude::Queryable;
use mysql::Conn;

use crate::config::{ConexionBD, ConfiguracionBd};
use crate::dao::persistencia_exception::PersistenciaError;
use crate::dao::TrabajadorDao;
use crate::model::constants::FuncionTrabajador;
use crate::model::Trabajador;

/// Implementación del DAO de trabajadores sobre MariaDB.
pub struct TrabajadorDaoImpl {
    configuracion: ConfiguracionBd,
}

impl TrabajadorDaoImpl {
    const SQL_OBTENER_TODOS: &'static str = "SELECT id, nombre_completo, funcion FROM trabajador";
    const SQL_OBTENER_POR_ID: &'static str =
        "SELECT id, nombre_completo, funcion FROM trabajador WHERE id = ?";
    const SQL_INSERTAR: &'static str =
        "INSERT INTO trabajador (id, nombre_completo, funcion) VALUES (?, ?, ?)";
    const SQL_ACTUALIZAR: &'static str =
        "UPDATE trabajador SET nombre_completo = ?, funcion = ? WHERE id = ?";
    const SQL_ELIMINAR: &'static str = "DELETE FROM trabajador WHERE id = ?";

    /// Crea el DAO con la configuración tomada del entorno.
    pub fn new() -> Self {
        Self {
            configuracion: ConfiguracionBd::desde_entorno(),
        }
    }

    fn conectar(&self) -> Result<Conn, PersistenciaError> {
        ConexionBD::conectar(&self.configuracion).map_err(PersistenciaError::from)
    }

    fn construir(fila: (i32, String, String)) -> Result<Trabajador, PersistenciaError> {
        let (id, nombre, funcion) = fila;
        let funcion = FuncionTrabajador::desde_texto(&funcion)?;
        Ok(Trabajador::new(id, &nombre, funcion)?)
    }
}

impl Default for TrabajadorDaoImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl TrabajadorDao for TrabajadorDaoImpl {
    fn obtener_todos(&self) -> Result<Vec<Trabajador>, PersistenciaError> {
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
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener los trabajadores"))
    }

    fn obtener_por_id(&self, id: i32) -> Result<Option<Trabajador>, PersistenciaError> {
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
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener el trabajador"))
    }

    fn insertar(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(
                    Self::SQL_INSERTAR,
                    (
                        trabajador.id(),
                        trabajador.nombre_completo(),
                        trabajador.funcion().nombre(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al insertar el trabajador"))
    }

    fn actualizar(&self, trabajador: &Trabajador) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(
                    Self::SQL_ACTUALIZAR,
                    (
                        trabajador.nombre_completo(),
                        trabajador.funcion().nombre(),
                        trabajador.id(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al actualizar el trabajador")
        })
    }

    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(Self::SQL_ELIMINAR, (id,))
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al eliminar el trabajador"))
    }
}
