//! Utilidades internas para mapear valores entre MariaDB y el dominio.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use mysql::{Row, Value};
use rust_decimal::Decimal;

use crate::dao::persistencia_exception::PersistenciaError;

const FORMATO_FECHA_SQL: &str = "%Y-%m-%d %H:%M:%S%.f";
const FORMATO_FECHA_SQL_SIN_FRACCIONES: &str = "%Y-%m-%d %H:%M:%S";

/// Formatea una fecha como texto compatible con columnas DATETIME de MariaDB.
pub(crate) fn formatear_fecha_sql(fecha: NaiveDateTime) -> String {
    fecha.format(FORMATO_FECHA_SQL).to_string()
}

/// Parsea una fecha DATETIME devuelta por MariaDB como texto.
pub(crate) fn parsear_fecha_sql(texto: &str) -> Result<NaiveDateTime, PersistenciaError> {
    NaiveDateTime::parse_from_str(texto, FORMATO_FECHA_SQL)
        .or_else(|_| NaiveDateTime::parse_from_str(texto, FORMATO_FECHA_SQL_SIN_FRACCIONES))
        .map_err(|error| {
            PersistenciaError::base_datos(format!(
                "No se pudo interpretar la fecha '{texto}': {error}"
            ))
        })
}

/// Lee una columna DATETIME, ya venga como texto (protocolo de texto) o
/// como valor `Date` tipado (protocolo binario de consultas preparadas).
pub(crate) fn columna_fecha_sql(
    fila: &Row,
    columna: &str,
) -> Result<NaiveDateTime, PersistenciaError> {
    let valor = fila.get::<Value, _>(columna).ok_or_else(|| {
        PersistenciaError::base_datos(format!("No se pudo leer la columna '{columna}'."))
    })?;
    match valor {
        Value::Bytes(bytes) => {
            let texto = String::from_utf8(bytes).map_err(|error| {
                PersistenciaError::base_datos(format!(
                    "No se pudo interpretar la fecha de la columna '{columna}': {error}"
                ))
            })?;
            parsear_fecha_sql(&texto)
        }
        Value::Date(anio, mes, dia, hora, minuto, segundo, micros) => {
            let fecha = NaiveDate::from_ymd_opt(anio as i32, mes as u32, dia as u32)
                .ok_or_else(|| {
                    PersistenciaError::base_datos(format!(
                        "Fecha inválida en la columna '{columna}'."
                    ))
                })?;
            let tiempo = NaiveTime::from_hms_micro_opt(
                hora as u32,
                minuto as u32,
                segundo as u32,
                micros,
            )
            .ok_or_else(|| {
                PersistenciaError::base_datos(format!(
                    "Hora inválida en la columna '{columna}'."
                ))
            })?;
            Ok(NaiveDateTime::new(fecha, tiempo))
        }
        otro => Err(PersistenciaError::base_datos(format!(
            "No se pudo interpretar la fecha de la columna '{columna}': {otro:?}."
        ))),
    }
}

/// Parsea un valor DECIMAL devuelto por MariaDB como texto.
pub(crate) fn parsear_decimal_sql(texto: &str) -> Result<Decimal, PersistenciaError> {
    texto.trim().parse::<Decimal>().map_err(|error| {
        PersistenciaError::base_datos(format!(
            "No se pudo interpretar el valor decimal '{texto}': {error}"
        ))
    })
}

/// Lee una columna entera no nula de una fila.
pub(crate) fn columna_i32(fila: &Row, columna: &str) -> Result<i32, PersistenciaError> {
    fila.get::<i32, _>(columna).ok_or_else(|| {
        PersistenciaError::base_datos(format!("No se pudo leer la columna '{columna}'."))
    })
}

/// Lee una columna entera nullable de una fila.
pub(crate) fn columna_option_i32(
    fila: &Row,
    columna: &str,
) -> Result<Option<i32>, PersistenciaError> {
    fila.get::<Option<i32>, _>(columna).ok_or_else(|| {
        PersistenciaError::base_datos(format!("No se pudo leer la columna '{columna}'."))
    })
}

/// Lee una columna de texto no nula de una fila.
pub(crate) fn columna_string(fila: &Row, columna: &str) -> Result<String, PersistenciaError> {
    fila.get::<String, _>(columna).ok_or_else(|| {
        PersistenciaError::base_datos(format!("No se pudo leer la columna '{columna}'."))
    })
}

/// Lee una columna de texto nullable de una fila.
pub(crate) fn columna_option_string(
    fila: &Row,
    columna: &str,
) -> Result<Option<String>, PersistenciaError> {
    fila.get::<Option<String>, _>(columna).ok_or_else(|| {
        PersistenciaError::base_datos(format!("No se pudo leer la columna '{columna}'."))
    })
}
