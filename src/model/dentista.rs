//! Profesional dental asociado a una clínica.

use crate::model::validacion::{texto_obligatorio, texto_opcional};
use crate::model::ErrorDominio;

/// Profesional dental asociado a una clínica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dentista {
    pub receptor: Receptor,
    id: i32,
    nombre_completo: String,
    telefono: Option<String>,
}

impl Dentista {
    /// Crea un dentista con identificador positivo y nombre obligatorio.
    pub fn new(
        id: i32,
        nombre_completo: &str,
        telefono: Option<&str>,
    ) -> Result<Self, ErrorDominio> {
        if id <= 0 {
            return Err(ErrorDominio::validacion(
                "El ID del dentista debe ser mayor que cero.",
            ));
        }
        let nombre_completo = texto_obligatorio(
            nombre_completo,
            "El nombre del dentista no puede estar vacío.",
        )?;
        Ok(Self {
            receptor: Receptor::default(),
            id,
            nombre_completo,
            telefono: texto_opcional(telefono),
        })
    }

    /// Identificador del dentista.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Nombre completo del dentista.
    pub fn nombre_completo(&self) -> &str {
        &self.nombre_completo
    }

    /// Teléfono del dentista, si existe.
    pub fn telefono(&self) -> Option<&str> {
        self.telefono.as_deref()
    }

    /// Actualiza el nombre completo validando que no esté vacío.
    pub fn set_nombre_completo(&mut self, nombre_completo: &str) -> Result<(), ErrorDominio> {
        self.nombre_completo = texto_obligatorio(
            nombre_completo,
            "El nombre del dentista no puede estar vacío.",
        )?;
        Ok(())
    }

    /// Actualiza el teléfono. Un texto vacío se guarda como `None`.
    pub fn set_telefono(&mut self, telefono: Option<&str>) {
        self.telefono = texto_opcional(telefono);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Receptor {
    pub rut: String,
    pub razon: String,
    pub giro: String,
    pub direccion: String,
    pub comuna: String,
    pub ciudad: String,
    pub correo: String,
}

pub fn rut_valido(rut: &str) -> bool {
    let Some((numero, dv)) = rut.split_once('-') else {
        return false;
    };
    if !(1..=8).contains(&numero.len())
        || numero.starts_with('0')
        || !numero.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let suma: u32 = numero
        .bytes()
        .rev()
        .zip((2..=7).cycle())
        .map(|(b, p)| u32::from(b - b'0') * p)
        .sum();
    let esperado = match 11 - suma % 11 {
        11 => '0',
        10 => 'K',
        v => char::from_digit(v, 10).unwrap(),
    };
    dv == esperado.to_string()
}
#[test]
fn valida_rut() {
    assert!(rut_valido("12345678-5"));
    assert!(!rut_valido("12345678-6"));
    assert!(!rut_valido("0-0"));
}
