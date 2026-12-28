//! Implementación MariaDB de `DentistaDao`.

use mysql::prelude::Queryable;
use mysql::Conn;

use crate::config::{ConexionBD, ConfiguracionBd};
use crate::dao::persistencia_exception::PersistenciaError;
use crate::dao::DentistaDao;
use crate::model::Dentista;

/// Implementación del DAO de dentistas sobre MariaDB.
pub struct DentistaDaoImpl {
    configuracion: ConfiguracionBd,
}

impl DentistaDaoImpl {
    const SQL_OBTENER_TODOS: &'static str =
        "SELECT id, nombre_completo, telefono,receptor FROM dentista";
    const SQL_OBTENER_POR_CLINICA: &'static str =
        "SELECT id, nombre_completo, telefono,receptor FROM dentista WHERE clinica_id = ?";
    const SQL_OBTENER_POR_ID: &'static str =
        "SELECT id, nombre_completo, telefono,receptor FROM dentista WHERE id = ?";
    const SQL_INSERTAR: &'static str =
        "INSERT INTO dentista (id, clinica_id, nombre_completo, telefono,receptor) VALUES (?, ?, ?, ?, ?)";
    const SQL_ACTUALIZAR: &'static str =
        "UPDATE dentista SET nombre_completo = ?, telefono = ?,receptor=? WHERE id = ?";
    const SQL_ELIMINAR: &'static str = "DELETE FROM dentista WHERE id = ?";

    /// Crea el DAO con la configuración tomada del entorno.
    pub fn new() -> Self {
        Self {
            configuracion: ConfiguracionBd::desde_entorno(),
        }
    }

    fn conectar(&self) -> Result<Conn, PersistenciaError> {
        ConexionBD::conectar(&self.configuracion).map_err(PersistenciaError::from)
    }

    fn construir(
        fila: (i32, String, Option<String>, Option<String>),
    ) -> Result<Dentista, PersistenciaError> {
        let (id, nombre, telefono, json) = fila;
        let mut d = Dentista::new(id, &nombre, telefono.as_deref())?;
        if let Some(raw) = json {
            d.receptor = serde_json::from_str(&raw)
                .map_err(|_| PersistenciaError::base_datos("Receptor inválido"))?;
        }
        Ok(d)
    }
}

impl Default for DentistaDaoImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl DentistaDao for DentistaDaoImpl {
    fn obtener_todos(&self) -> Result<Vec<Dentista>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let filas = conexion
                .query::<(i32, String, Option<String>, Option<String>), _>(Self::SQL_OBTENER_TODOS)
                .map_err(PersistenciaError::from)?;
            filas
                .into_iter()
                .map(Self::construir)
                .collect::<Result<Vec<_>, PersistenciaError>>()
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener los dentistas"))
    }

    fn obtener_por_clinica(&self, id_clinica: i32) -> Result<Vec<Dentista>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let filas = conexion
                .exec::<(i32, String, Option<String>, Option<String>), _, _>(
                    Self::SQL_OBTENER_POR_CLINICA,
                    (id_clinica,),
                )
                .map_err(PersistenciaError::from)?;
            filas
                .into_iter()
                .map(Self::construir)
                .collect::<Result<Vec<_>, PersistenciaError>>()
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener los dentistas"))
    }

    fn obtener_por_id(&self, id: i32) -> Result<Option<Dentista>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let fila = conexion
                .exec_first::<(i32, String, Option<String>, Option<String>), _, _>(
                    Self::SQL_OBTENER_POR_ID,
                    (id,),
                )
                .map_err(PersistenciaError::from)?;
            match fila {
                Some(fila) => Ok(Some(Self::construir(fila)?)),
                None => Ok(None),
            }
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener el dentista"))
    }

    fn insertar(&self, dentista: &Dentista, id_clinica: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let telefono: Option<String> = dentista.telefono().map(str::to_string);
            conexion
                .exec_drop(
                    Self::SQL_INSERTAR,
                    (
                        dentista.id(),
                        id_clinica,
                        dentista.nombre_completo(),
                        telefono,
                        serde_json::json!(dentista.receptor).to_string(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al insertar el dentista"))
    }

    fn actualizar(&self, dentista: &Dentista) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let telefono: Option<String> = dentista.telefono().map(str::to_string);
            conexion
                .exec_drop(
                    Self::SQL_ACTUALIZAR,
                    (
                        dentista.nombre_completo(),
                        telefono,
                        serde_json::json!(dentista.receptor).to_string(),
                        dentista.id(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al actualizar el dentista"))
    }

    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(Self::SQL_ELIMINAR, (id,))
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al eliminar el dentista"))
    }
}
