//! Implementación MariaDB de `TrabajoDentalDao`.

use mysql::prelude::Queryable;
use mysql::{Conn, Params, Row, TxOpts, Value};

use crate::config::{ConexionBD, ConfiguracionBd};
use crate::dao::persistencia_exception::PersistenciaError;
use crate::dao::sql_util::{
    columna_fecha_sql, columna_i32, columna_option_i32, columna_option_string, columna_string,
    formatear_fecha_sql, parsear_decimal_sql,
};
use crate::dao::TrabajoDentalDao;
use crate::model::constants::{EstadoTrabajo, FuncionTrabajador, TipoEstructura, TipoMaterial};
use crate::model::{
    CapacidadLaboratorio, ClinicaDental, Dentista, ErrorDominio, Paciente, ProtesisFija,
    ProtesisRemovible, ResponsableRetiro, Trabajador, TrabajoBase, TrabajoDental,
    TransportistaExterno,
};

/// Implementación del DAO de trabajos dentales sobre MariaDB.
pub struct TrabajoDentalDaoImpl {
    configuracion: ConfiguracionBd,
}

impl TrabajoDentalDaoImpl {
    const SQL_OBTENER_TODOS: &'static str = "SELECT id, codigo, paciente_id, clinica_id, \
        dentista_id, descripcion, indicaciones_especiales, fecha_retiro, \
        responsable_retiro_tipo, responsable_retiro_trabajador_id, \
        responsable_retiro_nombre, responsable_retiro_telefono, tipo, estado \
        FROM trabajo_dental ORDER BY id DESC";
    const SQL_OBTENER_POR_ID: &'static str = "SELECT id, codigo, paciente_id, clinica_id, \
        dentista_id, descripcion, indicaciones_especiales, fecha_retiro, \
        responsable_retiro_tipo, responsable_retiro_trabajador_id, \
        responsable_retiro_nombre, responsable_retiro_telefono, tipo, estado \
        FROM trabajo_dental WHERE id = ?";
    const SQL_INSERTAR: &'static str = "INSERT INTO trabajo_dental \
        (codigo, paciente_id, clinica_id, dentista_id, descripcion, \
        indicaciones_especiales, fecha_retiro, responsable_retiro_tipo, \
        responsable_retiro_trabajador_id, responsable_retiro_nombre, \
        responsable_retiro_telefono, tipo, estado) \
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
    const SQL_ACTUALIZAR: &'static str = "UPDATE trabajo_dental SET paciente_id = ?, \
        clinica_id = ?, dentista_id = ?, descripcion = ?, indicaciones_especiales = ?, \
        fecha_retiro = ?, responsable_retiro_tipo = ?, \
        responsable_retiro_trabajador_id = ?, responsable_retiro_nombre = ?, \
        responsable_retiro_telefono = ?, tipo = ?, estado = ? WHERE id = ?";
    const SQL_ACTUALIZAR_ESTADO: &'static str =
        "UPDATE trabajo_dental SET estado = ? WHERE id = ?";
    const SQL_ELIMINAR: &'static str = "DELETE FROM trabajo_dental WHERE id = ?";
    const SQL_CONTAR_ACTIVOS: &'static str =
        "SELECT COUNT(*) FROM trabajo_dental WHERE estado <> 'ENTREGADO'";
    const SQL_CONTAR_ACTIVOS_TIPO: &'static str =
        "SELECT COUNT(*) FROM trabajo_dental WHERE estado <> 'ENTREGADO' AND tipo = ?";
    const SQL_CONTAR_ACTIVOS_CLINICA: &'static str =
        "SELECT COUNT(*) FROM trabajo_dental WHERE estado <> 'ENTREGADO' AND clinica_id = ?";
    const SQL_INSERTAR_PROTESIS_FIJA: &'static str =
        "INSERT INTO protesis_fija (trabajo_id, material, cantidad_unidades, valor_unitario) \
        VALUES (?, ?, ?, ?)";
    const SQL_INSERTAR_PROTESIS_REMOVIBLE: &'static str =
        "INSERT INTO protesis_removible (trabajo_id, estructura, cantidad_piezas, valor_unitario) \
        VALUES (?, ?, ?, ?)";
    const SQL_ELIMINAR_PROTESIS_FIJA: &'static str =
        "DELETE FROM protesis_fija WHERE trabajo_id = ?";
    const SQL_ELIMINAR_PROTESIS_REMOVIBLE: &'static str =
        "DELETE FROM protesis_removible WHERE trabajo_id = ?";
    const SQL_OBTENER_DETALLE_PROTESIS_FIJA: &'static str =
        "SELECT material, cantidad_unidades, valor_unitario \
        FROM protesis_fija WHERE trabajo_id = ?";
    const SQL_OBTENER_DETALLE_PROTESIS_REMOVIBLE: &'static str =
        "SELECT estructura, cantidad_piezas, valor_unitario \
        FROM protesis_removible WHERE trabajo_id = ?";
    const SQL_OBTENER_PACIENTE: &'static str =
        "SELECT id, identificador_clinica, nombre_completo FROM paciente WHERE id = ?";
    const SQL_OBTENER_CLINICA: &'static str =
        "SELECT id, razon_social, direccion, comuna, telefono FROM clinica WHERE id = ?";
    const SQL_OBTENER_DENTISTAS_CLINICA: &'static str =
        "SELECT id, nombre_completo, telefono FROM dentista WHERE clinica_id = ?";
    const SQL_OBTENER_DENTISTA: &'static str =
        "SELECT id, nombre_completo, telefono FROM dentista WHERE id = ?";
    const SQL_OBTENER_TRABAJADOR: &'static str =
        "SELECT id, nombre_completo, funcion FROM trabajador WHERE id = ?";
    const SQL_OBTENER_TECNICOS_TRABAJO: &'static str =
        "SELECT t.id, t.nombre_completo, t.funcion FROM trabajador t \
        INNER JOIN trabajo_tecnico tt ON t.id = tt.trabajador_id WHERE tt.trabajo_id = ?";
    const SQL_INSERTAR_TECNICO: &'static str =
        "INSERT INTO trabajo_tecnico (trabajo_id, trabajador_id) VALUES (?, ?)";
    const SQL_ACTUALIZAR_TECNICO: &'static str =
        "UPDATE trabajo_tecnico SET trabajador_id = ? WHERE trabajo_id = ? AND trabajador_id = ?";
    const SQL_ELIMINAR_TECNICO: &'static str =
        "DELETE FROM trabajo_tecnico WHERE trabajo_id = ? AND trabajador_id = ?";
    const SQL_BLOQUEAR_TRABAJO: &'static str =
        "SELECT estado FROM trabajo_dental WHERE id = ? FOR UPDATE";
    const SQL_CONTAR_ASIGNACION: &'static str =
        "SELECT COUNT(*) FROM trabajo_tecnico WHERE trabajo_id = ? AND trabajador_id = ?";
    const SQL_CONTAR_TECNICOS_TRABAJO: &'static str =
        "SELECT COUNT(*) FROM trabajo_tecnico WHERE trabajo_id = ?";
    const SQL_OBTENER_FUNCION_TRABAJADOR: &'static str =
        "SELECT funcion FROM trabajador WHERE id = ?";

    /// Bloqueo consultivo que serializa las validaciones de capacidad.
    const BLOQUEO_CAPACIDAD: &'static str = "laboratorio_dental_capacidad";
    const ESPERA_BLOQUEO_SEGUNDOS: u32 = 10;

    /// Crea el DAO con la configuración tomada del entorno.
    pub fn new() -> Self {
        Self {
            configuracion: ConfiguracionBd::desde_entorno(),
        }
    }

    fn conectar(&self) -> Result<Conn, PersistenciaError> {
        ConexionBD::conectar(&self.configuracion).map_err(PersistenciaError::from)
    }

    fn obtener_paciente(conexion: &mut Conn, id: i32) -> Result<Paciente, PersistenciaError> {
        let fila = conexion
            .exec_first::<(i32, String, String), _, _>(Self::SQL_OBTENER_PACIENTE, (id,))?
            .ok_or_else(|| {
                PersistenciaError::base_datos(format!("No se encontró el paciente con ID {id}."))
            })?;
        let (id, identificador_clinica, nombre_completo) = fila;
        Ok(Paciente::new(id, &identificador_clinica, &nombre_completo)?)
    }

    fn obtener_clinica(conexion: &mut Conn, id: i32) -> Result<ClinicaDental, PersistenciaError> {
        let fila = conexion
            .exec_first::<(i32, String, String, String, Option<String>), _, _>(
                Self::SQL_OBTENER_CLINICA,
                (id,),
            )?
            .ok_or_else(|| {
                PersistenciaError::base_datos(format!("No se encontró la clínica con ID {id}."))
            })?;
        let (id, razon_social, direccion, comuna, telefono) = fila;
        let mut clinica =
            ClinicaDental::new(id, &razon_social, &direccion, &comuna, telefono.as_deref())?;

        let dentistas = conexion.exec::<(i32, String, Option<String>), _, _>(
            Self::SQL_OBTENER_DENTISTAS_CLINICA,
            (id,),
        )?;
        for (id_dentista, nombre, telefono) in dentistas {
            let dentista = Dentista::new(id_dentista, &nombre, telefono.as_deref())?;
            clinica.agregar_dentista(dentista)?;
        }
        Ok(clinica)
    }

    fn obtener_dentista(conexion: &mut Conn, id: i32) -> Result<Dentista, PersistenciaError> {
        let fila = conexion
            .exec_first::<(i32, String, Option<String>), _, _>(Self::SQL_OBTENER_DENTISTA, (id,))?
            .ok_or_else(|| {
                PersistenciaError::base_datos(format!("No se encontró el dentista con ID {id}."))
            })?;
        let (id, nombre, telefono) = fila;
        Ok(Dentista::new(id, &nombre, telefono.as_deref())?)
    }

    fn obtener_trabajador(conexion: &mut Conn, id: i32) -> Result<Trabajador, PersistenciaError> {
        let fila = conexion
            .exec_first::<(i32, String, String), _, _>(Self::SQL_OBTENER_TRABAJADOR, (id,))?
            .ok_or_else(|| {
                PersistenciaError::base_datos(format!(
                    "No se encontró el trabajador responsable con ID {id}."
                ))
            })?;
        let (id, nombre, funcion) = fila;
        let funcion = FuncionTrabajador::desde_texto(&funcion)?;
        Ok(Trabajador::new(id, &nombre, funcion)?)
    }

    fn obtener_responsable(
        conexion: &mut Conn,
        fila: &Row,
    ) -> Result<ResponsableRetiro, PersistenciaError> {
        let tipo = columna_string(fila, "responsable_retiro_tipo")?;
        match tipo.as_str() {
            "TRABAJADOR" => {
                let id = columna_option_i32(fila, "responsable_retiro_trabajador_id")?
                    .ok_or_else(|| {
                        PersistenciaError::base_datos(
                            "Falta el trabajador responsable del retiro.",
                        )
                    })?;
                Ok(ResponsableRetiro::Trabajador(Self::obtener_trabajador(
                    conexion, id,
                )?))
            }
            "EXTERNO" => {
                let nombre =
                    columna_option_string(fila, "responsable_retiro_nombre")?.unwrap_or_default();
                let telefono = columna_option_string(fila, "responsable_retiro_telefono")?;
                let externo = TransportistaExterno::new(&nombre, telefono.as_deref())?;
                Ok(ResponsableRetiro::Externo(externo))
            }
            otro => Err(PersistenciaError::base_datos(format!(
                "Tipo de responsable de retiro desconocido: {otro}."
            ))),
        }
    }

    fn cargar_tecnicos(
        conexion: &mut Conn,
        trabajo: &mut TrabajoDental,
    ) -> Result<(), PersistenciaError> {
        let filas = conexion.exec::<(i32, String, String), _, _>(
            Self::SQL_OBTENER_TECNICOS_TRABAJO,
            (trabajo.id(),),
        )?;
        for (id, nombre, funcion) in filas {
            let funcion = FuncionTrabajador::desde_texto(&funcion)?;
            let tecnico = Trabajador::new(id, &nombre, funcion)?;
            trabajo.agregar_tecnico(&tecnico)?;
        }
        Ok(())
    }

    fn construir_trabajo(
        conexion: &mut Conn,
        fila: &Row,
    ) -> Result<TrabajoDental, PersistenciaError> {
        let id = columna_i32(fila, "id")?;
        let codigo = columna_string(fila, "codigo")?;
        let paciente_id = columna_i32(fila, "paciente_id")?;
        let clinica_id = columna_i32(fila, "clinica_id")?;
        let dentista_id = columna_i32(fila, "dentista_id")?;
        let descripcion = columna_string(fila, "descripcion")?;
        let indicaciones = columna_option_string(fila, "indicaciones_especiales")?;
        let fecha_retiro = columna_fecha_sql(fila, "fecha_retiro")?;
        let tipo = columna_string(fila, "tipo")?;
        let estado = columna_option_string(fila, "estado")?;

        let paciente = Self::obtener_paciente(conexion, paciente_id)?;
        let mut clinica = Self::obtener_clinica(conexion, clinica_id)?;
        let dentista = match clinica
            .dentistas()
            .iter()
            .find(|dentista| dentista.id() == dentista_id)
        {
            Some(dentista) => dentista.clone(),
            None => {
                let dentista = Self::obtener_dentista(conexion, dentista_id)?;
                clinica.agregar_dentista(dentista.clone())?;
                dentista
            }
        };
        let responsable = Self::obtener_responsable(conexion, fila)?;

        let mut trabajo = match tipo.as_str() {
            "FIJA" => {
                let detalle = conexion
                    .exec_first::<(String, i32, String), _, _>(
                        Self::SQL_OBTENER_DETALLE_PROTESIS_FIJA,
                        (id,),
                    )?
                    .ok_or_else(|| {
                        PersistenciaError::base_datos(
                            "No se encontraron los datos de la prótesis.",
                        )
                    })?;
                let (material, cantidad, valor) = detalle;
                let material = TipoMaterial::desde_texto(&material)?;
                let valor_unitario = parsear_decimal_sql(&valor)?;
                TrabajoDental::Fija(ProtesisFija::new(
                    &codigo,
                    paciente,
                    clinica,
                    dentista,
                    &descripcion,
                    indicaciones.as_deref(),
                    fecha_retiro,
                    responsable,
                    material,
                    cantidad,
                    valor_unitario,
                )?)
            }
            "REMOVIBLE" => {
                let detalle = conexion
                    .exec_first::<(String, i32, String), _, _>(
                        Self::SQL_OBTENER_DETALLE_PROTESIS_REMOVIBLE,
                        (id,),
                    )?
                    .ok_or_else(|| {
                        PersistenciaError::base_datos(
                            "No se encontraron los datos de la prótesis.",
                        )
                    })?;
                let (estructura, cantidad, valor) = detalle;
                let estructura = TipoEstructura::desde_texto(&estructura)?;
                let valor_unitario = parsear_decimal_sql(&valor)?;
                TrabajoDental::Removible(ProtesisRemovible::new(
                    &codigo,
                    paciente,
                    clinica,
                    dentista,
                    &descripcion,
                    indicaciones.as_deref(),
                    fecha_retiro,
                    responsable,
                    estructura,
                    cantidad,
                    valor_unitario,
                )?)
            }
            otro => {
                return Err(PersistenciaError::base_datos(format!(
                    "Tipo de trabajo dental desconocido: {otro}."
                )));
            }
        };

        trabajo.set_id(id)?;
        Self::cargar_tecnicos(conexion, &mut trabajo)?;
        if let Some(estado) = estado {
            if !estado.trim().is_empty() {
                trabajo.set_estado(EstadoTrabajo::desde_texto(&estado)?);
            }
        }
        Ok(trabajo)
    }

    /// Construye, en el orden de la sentencia SQL, los valores comunes de un trabajo:
    /// paciente, clínica, dentista, descripción, indicaciones, fecha de retiro,
    /// responsable de retiro, tipo y estado.
    fn valores_datos_comunes(trabajo: &TrabajoDental) -> Vec<Value> {
        let (responsable_tipo, trabajador_id, responsable_nombre, responsable_telefono) =
            match trabajo.responsable_retiro() {
                ResponsableRetiro::Trabajador(trabajador) => (
                    "TRABAJADOR".to_string(),
                    Some(trabajador.id()),
                    None,
                    None,
                ),
                ResponsableRetiro::Externo(externo) => (
                    "EXTERNO".to_string(),
                    None,
                    Some(externo.nombre_completo().to_string()),
                    externo.telefono().map(str::to_string),
                ),
            };

        vec![
            Value::from(trabajo.paciente().id()),
            Value::from(trabajo.clinica().id()),
            Value::from(trabajo.dentista().id()),
            Value::from(trabajo.descripcion().to_string()),
            Value::from(trabajo.indicaciones_especiales().map(str::to_string)),
            Value::from(formatear_fecha_sql(trabajo.fecha_retiro())),
            Value::from(responsable_tipo),
            Value::from(trabajador_id),
            Value::from(responsable_nombre),
            Value::from(responsable_telefono),
            Value::from(trabajo.tipo_codigo().to_string()),
            Value::from(trabajo.estado().nombre().to_string()),
        ]
    }
}

impl Default for TrabajoDentalDaoImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl TrabajoDentalDao for TrabajoDentalDaoImpl {
    fn obtener_todos(&self) -> Result<Vec<TrabajoDental>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let filas = conexion
                .query::<Row, _>(Self::SQL_OBTENER_TODOS)
                .map_err(PersistenciaError::from)?;
            let mut trabajos = Vec::with_capacity(filas.len());
            for fila in &filas {
                trabajos.push(Self::construir_trabajo(&mut conexion, fila)?);
            }
            Ok(trabajos)
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al obtener los trabajos dentales")
        })
    }

    fn obtener_por_id(&self, id: i32) -> Result<Option<TrabajoDental>, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let fila = conexion
                .exec_first::<Row, _, _>(Self::SQL_OBTENER_POR_ID, (id,))
                .map_err(PersistenciaError::from)?;
            match fila {
                Some(fila) => Ok(Some(Self::construir_trabajo(&mut conexion, &fila)?)),
                None => Ok(None),
            }
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al obtener el trabajo dental")
        })
    }

    fn insertar(&self, trabajo: &mut TrabajoDental) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;

            // Bloqueo consultivo para evitar sobreasignación por operaciones concurrentes.
            let bloqueo: Option<i32> = tx.exec_first(
                "SELECT GET_LOCK(?, ?)",
                (Self::BLOQUEO_CAPACIDAD, Self::ESPERA_BLOQUEO_SEGUNDOS),
            )?;
            if bloqueo != Some(1) {
                return Err(PersistenciaError::base_datos(
                    "No se pudo obtener el bloqueo de capacidad del laboratorio.",
                ));
            }

            if trabajo.estado() != EstadoTrabajo::ENTREGADO {
                let activos: Option<i64> = tx.query_first(Self::SQL_CONTAR_ACTIVOS)?;
                if activos.unwrap_or(0) as usize >= CapacidadLaboratorio::MAX_TRABAJOS_ACTIVOS {
                    return Err(ErrorDominio::capacidad(
                        "El laboratorio alcanzó su capacidad máxima de 50 trabajos activos.",
                    )
                    .into());
                }

                if trabajo.es_fija() {
                    let activos_fija: Option<i64> =
                        tx.exec_first(Self::SQL_CONTAR_ACTIVOS_TIPO, ("FIJA",))?;
                    if activos_fija.unwrap_or(0) as usize
                        >= CapacidadLaboratorio::MAX_PROTESIS_FIJA
                    {
                        return Err(ErrorDominio::capacidad(
                            "Se alcanzó la capacidad máxima de 30 prótesis fijas activas.",
                        )
                        .into());
                    }
                }

                if trabajo.es_removible() {
                    let activos_removible: Option<i64> =
                        tx.exec_first(Self::SQL_CONTAR_ACTIVOS_TIPO, ("REMOVIBLE",))?;
                    if activos_removible.unwrap_or(0) as usize
                        >= CapacidadLaboratorio::MAX_PROTESIS_REMOVIBLE
                    {
                        return Err(ErrorDominio::capacidad(
                            "Se alcanzó la capacidad máxima de 20 prótesis removibles activas.",
                        )
                        .into());
                    }
                }

                let activos_clinica: Option<i64> = tx.exec_first(
                    Self::SQL_CONTAR_ACTIVOS_CLINICA,
                    (trabajo.clinica().id(),),
                )?;
                if activos_clinica.unwrap_or(0) as usize >= ClinicaDental::MAX_TRABAJOS_ACTIVOS {
                    return Err(ErrorDominio::capacidad(
                        "La clínica alcanzó el máximo de 10 trabajos no entregados.",
                    )
                    .into());
                }
            }

            let mut valores = Vec::with_capacity(13);
            valores.push(Value::from(trabajo.codigo().to_string()));
            valores.extend(Self::valores_datos_comunes(trabajo));
            tx.exec_drop(Self::SQL_INSERTAR, Params::Positional(valores))?;

            let nuevo_id: Option<u64> = tx.query_first("SELECT LAST_INSERT_ID()")?;
            let nuevo_id = nuevo_id.ok_or_else(|| {
                PersistenciaError::base_datos(
                    "No se pudo obtener el identificador del trabajo insertado.",
                )
            })? as i32;
            trabajo.set_id(nuevo_id)?;

            let id = trabajo.id();
            match trabajo {
                TrabajoDental::Fija(fija) => {
                    tx.exec_drop(
                        Self::SQL_INSERTAR_PROTESIS_FIJA,
                        (
                            id,
                            fija.material().nombre(),
                            fija.cantidad(),
                            fija.valor_unitario().to_string(),
                        ),
                    )?;
                }
                TrabajoDental::Removible(removible) => {
                    tx.exec_drop(
                        Self::SQL_INSERTAR_PROTESIS_REMOVIBLE,
                        (
                            id,
                            removible.estructura().nombre(),
                            removible.cantidad(),
                            removible.valor_unitario().to_string(),
                        ),
                    )?;
                }
            }

            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al insertar el trabajo dental")
        })
        // La conexión se cierra al salir de la función y MariaDB libera el
        // bloqueo consultivo automáticamente.
    }

    fn actualizar(&self, trabajo: &TrabajoDental) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;

            let mut valores = Self::valores_datos_comunes(trabajo);
            valores.push(Value::from(trabajo.id()));
            tx.exec_drop(Self::SQL_ACTUALIZAR, Params::Positional(valores))?;

            tx.exec_drop(Self::SQL_ELIMINAR_PROTESIS_FIJA, (trabajo.id(),))?;
            tx.exec_drop(Self::SQL_ELIMINAR_PROTESIS_REMOVIBLE, (trabajo.id(),))?;

            let id = trabajo.id();
            match trabajo {
                TrabajoDental::Fija(fija) => {
                    tx.exec_drop(
                        Self::SQL_INSERTAR_PROTESIS_FIJA,
                        (
                            id,
                            fija.material().nombre(),
                            fija.cantidad(),
                            fija.valor_unitario().to_string(),
                        ),
                    )?;
                }
                TrabajoDental::Removible(removible) => {
                    tx.exec_drop(
                        Self::SQL_INSERTAR_PROTESIS_REMOVIBLE,
                        (
                            id,
                            removible.estructura().nombre(),
                            removible.cantidad(),
                            removible.valor_unitario().to_string(),
                        ),
                    )?;
                }
            }

            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al actualizar el trabajo dental")
        })
    }

    fn actualizar_estado(&self, id: i32, estado: EstadoTrabajo) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            conexion
                .exec_drop(Self::SQL_ACTUALIZAR_ESTADO, (estado.nombre(), id))
                .map_err(PersistenciaError::from)?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| error.con_contexto("Error al actualizar el estado"))
    }

    fn eliminar(&self, id: i32) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;
            tx.exec_drop(Self::SQL_ELIMINAR_PROTESIS_FIJA, (id,))?;
            tx.exec_drop(Self::SQL_ELIMINAR_PROTESIS_REMOVIBLE, (id,))?;
            tx.exec_drop(Self::SQL_ELIMINAR, (id,))?;
            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al eliminar el trabajo dental")
        })
    }

    fn contar_activos(&self) -> Result<i32, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let total: Option<i64> = conexion
                .query_first(Self::SQL_CONTAR_ACTIVOS)
                .map_err(PersistenciaError::from)?;
            Ok(total.unwrap_or(0) as i32)
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al contar trabajos activos")
        })
    }

    fn contar_activos_por_tipo(&self, tipo: &str) -> Result<i32, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let total: Option<i64> = conexion
                .exec_first(Self::SQL_CONTAR_ACTIVOS_TIPO, (tipo,))
                .map_err(PersistenciaError::from)?;
            Ok(total.unwrap_or(0) as i32)
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al contar trabajos activos por tipo")
        })
    }

    fn contar_activos_por_clinica(&self, clinica_id: i32) -> Result<i32, PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let total: Option<i64> = conexion
                .exec_first(Self::SQL_CONTAR_ACTIVOS_CLINICA, (clinica_id,))
                .map_err(PersistenciaError::from)?;
            Ok(total.unwrap_or(0) as i32)
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al contar trabajos activos por clínica")
        })
    }

    fn insertar_tecnico(
        &self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;

            let estado_fila: Option<(String,)> =
                tx.exec_first(Self::SQL_BLOQUEAR_TRABAJO, (trabajo_id,))?;
            let estado_txt = estado_fila
                .ok_or_else(|| PersistenciaError::no_encontrado("No se encontró el trabajo seleccionado."))?
                .0;
            let estado = EstadoTrabajo::desde_texto(&estado_txt)?;
            if estado.ordinal() > EstadoTrabajo::REGISTRADO.ordinal() {
                return Err(ErrorDominio::estado_invalido(
                    "Los técnicos deben asignarse antes de iniciar el proceso.",
                )
                .into());
            }

            let funcion_fila: Option<(String,)> =
                tx.exec_first(Self::SQL_OBTENER_FUNCION_TRABAJADOR, (trabajador_id,))?;
            let funcion = funcion_fila
                .ok_or_else(|| {
                    PersistenciaError::no_encontrado(
                        "No se encontró el trabajo o el trabajador seleccionado.",
                    )
                })?
                .0;
            if funcion != FuncionTrabajador::TECNICO.nombre() {
                return Err(ErrorDominio::validacion(
                    "Solo se pueden asignar trabajadores con función de técnico.",
                )
                .into());
            }

            let existente: Option<i64> = tx.exec_first(
                Self::SQL_CONTAR_ASIGNACION,
                (trabajo_id, trabajador_id),
            )?;
            if existente.unwrap_or(0) > 0 {
                return Err(ErrorDominio::validacion(
                    "El técnico ya está asignado a este trabajo.",
                )
                .into());
            }

            let cantidad: Option<i64> = tx.exec_first(
                Self::SQL_CONTAR_TECNICOS_TRABAJO,
                (trabajo_id,),
            )?;
            if cantidad.unwrap_or(0) as usize >= TrabajoBase::MAX_TECNICOS {
                return Err(ErrorDominio::estado_invalido(
                    "Un trabajo no puede tener más de tres técnicos.",
                )
                .into());
            }

            tx.exec_drop(Self::SQL_INSERTAR_TECNICO, (trabajo_id, trabajador_id))?;
            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al asignar el técnico")
        })
    }

    fn actualizar_tecnico(
        &self,
        trabajo_id: i32,
        tecnico_actual_id: i32,
        nuevo_tecnico_id: i32,
    ) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;

            let estado_fila: Option<(String,)> =
                tx.exec_first(Self::SQL_BLOQUEAR_TRABAJO, (trabajo_id,))?;
            let estado_txt = estado_fila
                .ok_or_else(|| PersistenciaError::no_encontrado("No se encontró el trabajo seleccionado."))?
                .0;
            let estado = EstadoTrabajo::desde_texto(&estado_txt)?;
            if estado.ordinal() > EstadoTrabajo::REGISTRADO.ordinal() {
                return Err(ErrorDominio::estado_invalido(
                    "Los técnicos solo pueden modificarse antes de iniciar el proceso.",
                )
                .into());
            }

            let asignacion_actual: Option<i64> = tx.exec_first(
                Self::SQL_CONTAR_ASIGNACION,
                (trabajo_id, tecnico_actual_id),
            )?;
            if asignacion_actual.unwrap_or(0) == 0 {
                return Err(PersistenciaError::no_encontrado(
                    "No se encontró la asignación que se desea modificar.",
                ));
            }

            let funcion_fila: Option<(String,)> =
                tx.exec_first(Self::SQL_OBTENER_FUNCION_TRABAJADOR, (nuevo_tecnico_id,))?;
            let funcion = funcion_fila
                .ok_or_else(|| {
                    PersistenciaError::no_encontrado(
                        "No se encontró el trabajo o el trabajador seleccionado.",
                    )
                })?
                .0;
            if funcion != FuncionTrabajador::TECNICO.nombre() {
                return Err(ErrorDominio::validacion(
                    "Solo se pueden asignar trabajadores con función de técnico.",
                )
                .into());
            }

            let duplicado: Option<i64> = tx.exec_first(
                Self::SQL_CONTAR_ASIGNACION,
                (trabajo_id, nuevo_tecnico_id),
            )?;
            if duplicado.unwrap_or(0) > 0 {
                return Err(ErrorDominio::validacion(
                    "El técnico ya está asignado a este trabajo.",
                )
                .into());
            }

            tx.exec_drop(
                Self::SQL_ACTUALIZAR_TECNICO,
                (nuevo_tecnico_id, trabajo_id, tecnico_actual_id),
            )?;
            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al modificar el técnico")
        })
    }

    fn eliminar_tecnico(
        &self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        (|| {
            let mut conexion = self.conectar()?;
            let mut tx = conexion.start_transaction(TxOpts::default())?;

            let estado_fila: Option<(String,)> =
                tx.exec_first(Self::SQL_BLOQUEAR_TRABAJO, (trabajo_id,))?;
            let estado_txt = estado_fila
                .ok_or_else(|| PersistenciaError::no_encontrado("No se encontró el trabajo seleccionado."))?
                .0;
            let estado = EstadoTrabajo::desde_texto(&estado_txt)?;
            if estado.ordinal() > EstadoTrabajo::REGISTRADO.ordinal() {
                return Err(ErrorDominio::estado_invalido(
                    "Los técnicos solo pueden modificarse antes de iniciar el proceso.",
                )
                .into());
            }

            let asignacion: Option<i64> = tx.exec_first(
                Self::SQL_CONTAR_ASIGNACION,
                (trabajo_id, trabajador_id),
            )?;
            if asignacion.unwrap_or(0) == 0 {
                return Err(PersistenciaError::no_encontrado(
                    "No se encontró la asignación que se desea eliminar.",
                ));
            }

            tx.exec_drop(Self::SQL_ELIMINAR_TECNICO, (trabajo_id, trabajador_id))?;
            tx.commit()?;
            Ok(())
        })()
        .map_err(|error: PersistenciaError| {
            error.con_contexto("Error al eliminar el técnico")
        })
    }
}

