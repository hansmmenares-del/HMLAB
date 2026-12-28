//! Validaciones y normalizaciones compartidas por las entidades del dominio.

use rust_decimal::Decimal;

use crate::model::ErrorDominio;

/// Exige un texto no vacío y lo devuelve recortado.
pub(crate) fn texto_obligatorio(valor: &str, mensaje_vacio: &str) -> Result<String, ErrorDominio> {
    let limpio = valor.trim();
    if limpio.is_empty() {
        return Err(ErrorDominio::validacion(mensaje_vacio));
    }
    Ok(limpio.to_string())
}

/// Normaliza un texto opcional: vacío o solo espacios se transforma en `None`.
pub(crate) fn texto_opcional(valor: Option<&str>) -> Option<String> {
    valor
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
        .map(str::to_string)
}

/// Valida el formato del código de trabajo: `LAB-` seguido de al menos seis dígitos.
pub(crate) fn es_codigo_lab_valido(codigo: &str) -> bool {
    let limpio = codigo.trim();
    let bytes = limpio.as_bytes();
    bytes.len() >= 10
        && limpio.starts_with("LAB-")
        && bytes[4..].iter().all(u8::is_ascii_digit)
}

/// Valida que un valor unitario monetario sea mayor o igual a cero.
pub(crate) fn validar_valor_unitario(valor: Decimal) -> Result<(), ErrorDominio> {
    if valor < Decimal::ZERO {
        return Err(ErrorDominio::validacion(
            "El valor unitario debe ser mayor o igual a cero.",
        ));
    }
    Ok(())
}
