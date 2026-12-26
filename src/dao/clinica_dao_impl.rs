//! Implementación MariaDB de `ClinicaDao`.

use mysql::prelude::Queryable;
use mysql::Conn;

use crate::config::{ConexionBD, ConfiguracionBd};
use crate::dao::persistencia_exception::PersistenciaError;
use crate::dao::ClinicaDao;
use crate::model::{ClinicaDental, Dentista};

/// Implementación del DAO de clínicas sobre MariaDB.
pub struct ClinicaDaoImpl {
    configuracion: ConfiguracionBd,
}

impl ClinicaDaoImpl {
    const SQL_OBTENER_TODOS: &'static str =
        "SELECT id, razon_social, direccion, comuna, telefono FROM clinica";
    const SQL_OBTENER_POR_ID: &'static str =
        "SELECT id, razon_social, direccion, comuna, telefono FROM clinica WHERE id = ?";
    const SQL_OBTENER_DENTISTAS: &'static str =
        "SELECT id, nombre_completo, telefono FROM dentista WHERE clinica_id = ?";
    const SQL_INSERTAR: &'static str =
        "INSERT INTO clinica (id, razon_social, direccion, comuna, telefono) VALUES (?, ?, ?, ?, ?)";
    const SQL_ACTUALIZAR: &'static str =
        "UPDATE clinica SET razon_social = ?, direccion = ?, comuna = ?, telefono = ? WHERE id = ?";
    const SQL_ELIMINAR: &'static str = "DELETE FROM clinica WHERE id = ?";

    /// Crea el DAO con la configuración tomada del entorno.
    pub fn new() -> Self {
        Self {
            configuracion: ConfiguracionBd::desde_entorno(),
        }
    }

    fn conectar(&self) -> Result<Conn, PersistenciaError> {
        ConexionBD::conectar(&self.configuracion).map_err(PersistenciaError::from)
    }

    fn cargar_dentistas(
        conexion: &mut Conn,
        clinica: &mut ClinicaDental,
    ) -> Result<(), PersistenciaError> {
        let filas = conexion
            .exec::<(i32, String, Option<String>), _, _>(
                Self::SQL_OBTENER_DENTISTAS,
                (clinica.id(),),
            )
            .map_err(PersistenciaError::from)?;
        for (id, nombre, telefono) in filas {
            let dentista = Dentista::new(id, &nombre, telefono.as_deref())?;
            clinica.agregar_dentista(dentista)?;
        }
        Ok(())
    }

    fn construir_clinica(
        conexion: &mut Conn,
        fila: (i32, String, String, String, Option<String>),
    ) -> Result<ClinicaDental, PersistenciaError> {
        let (id, razon_social, direccion, comuna, telefono) = fila;
        let mut clinica =
            ClinicaDental::new(id, &razon_social, &direccion, &comuna, telefono.as_deref())?;
        Self::cargar_dentistas(conexion, &mut clinica)?;
        Ok(clinica)
    }
}

impl Default for ClinicaDaoImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ClinicaDao for ClinicaDaoImpl {
    fn obtener_todos(&self) -> Result<Vec<ClinicaDental>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let filas = conexion
                .query::<(i32, String, String, String, Option<String>), _>(Self::SQL_OBTENER_TODOS)
                .map_err(PersistenciaError::from)?;
            let mut clinicas = Vec::with_capacity(filas.len());
            for fila in filas {
                clinicas.push(Self::construir_clinica(&mut conexion, fila)?);
            }
            Ok(clinicas)
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener las clínicas"))
    }

    fn obtener_por_id(&self, id: i32) -> Result<Option<ClinicaDental>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let fila = conexion
                .exec_first::<(i32, String, String, String, Option<String>), _, _>(
                    Self::SQL_OBTENER_POR_ID,
                    (id,),
                )
                .map_err(PersistenciaError::from)?;
            match fila {
                Some(fila) => Ok(Some(Self::construir_clinica(&mut conexion, fila)?)),
                None => Ok(None),
            }
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al obtener la clínica"))
    }

    fn insertar(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let telefono: Option<String> = clinica.telefono().map(str::to_string);
            conexion
                .exec_drop(
                    Self::SQL_INSERTAR,
                    (
                        clinica.id(),
                        clinica.razon_social(),
                        clinica.direccion(),
                        clinica.comuna(),
                        telefono,
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al insertar la clínica"))
    }

    fn actualizar(&self, clinica: &ClinicaDental) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let telefono: Option<String> = clinica.telefono().map(str::to_string);
            conexion
                .exec_drop(
                    Self::SQL_ACTUALIZAR,
                    (
                        clinica.razon_social(),
                        clinica.direccion(),
                        clinica.comuna(),
                        telefono,
                        clinica.id(),
                    ),
                )
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al actualizar la clínica"))
    }

    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(Self::SQL_ELIMINAR, (id,))
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al eliminar la clínica"))
    }
}
