//! Clínica que solicita trabajos al laboratorio dental.

use crate::model::constants::EstadoTrabajo;
use crate::model::dentista::Dentista;
use crate::model::trabajo_dental::TrabajoDental;
use crate::model::validacion::{texto_obligatorio, texto_opcional};
use crate::model::ErrorDominio;

/// Resumen de un trabajo registrado en una clínica.
///
/// Evita referencias circulares en Rust: la clínica conserva los datos
/// mínimos del trabajo necesarios para controlar su capacidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrabajoEnClinica {
    codigo: String,
    estado: EstadoTrabajo,
}

impl TrabajoEnClinica {
    /// Código único del trabajo.
    pub fn codigo(&self) -> &str {
        &self.codigo
    }

    /// Estado operacional del trabajo.
    pub fn estado(&self) -> EstadoTrabajo {
        self.estado
    }
}

/// Clínica que solicita trabajos al laboratorio dental.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClinicaDental {
    id: i32,
    razon_social: String,
    direccion: String,
    comuna: String,
    telefono: Option<String>,
    trabajos: Vec<TrabajoEnClinica>,
    dentistas: Vec<Dentista>,
}

impl ClinicaDental {
    /// Máximo de trabajos no entregados por clínica.
    pub const MAX_TRABAJOS_ACTIVOS: usize = 10;

    /// Crea una clínica con identificador positivo y datos obligatorios.
    pub fn new(
        id: i32,
        razon_social: &str,
        direccion: &str,
        comuna: &str,
        telefono: Option<&str>,
    ) -> Result<Self, ErrorDominio> {
        if id <= 0 {
            return Err(ErrorDominio::validacion(
                "El ID de la clínica debe ser mayor que cero.",
            ));
        }
        let razon_social =
            texto_obligatorio(razon_social, "La razón social no puede estar vacía.")?;
        let direccion = texto_obligatorio(direccion, "La dirección no puede estar vacía.")?;
        let telefono = texto_opcional(telefono);
        let comuna = texto_obligatorio(comuna, "La comuna no puede estar vacía.")?;
        Ok(Self {
            id,
            razon_social,
            direccion,
            comuna,
            telefono,
            trabajos: Vec::new(),
            dentistas: Vec::new(),
        })
    }

    /// Identificador de la clínica.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Razón social de la clínica.
    pub fn razon_social(&self) -> &str {
        &self.razon_social
    }

    /// Dirección de la clínica.
    pub fn direccion(&self) -> &str {
        &self.direccion
    }

    /// Comuna de la clínica.
    pub fn comuna(&self) -> &str {
        &self.comuna
    }

    /// Teléfono de la clínica, si existe.
    pub fn telefono(&self) -> Option<&str> {
        self.telefono.as_deref()
    }

    /// Dentistas asociados a la clínica.
    pub fn dentistas(&self) -> &[Dentista] {
        &self.dentistas
    }

    /// Trabajos registrados en la clínica.
    pub fn trabajos(&self) -> &[TrabajoEnClinica] {
        &self.trabajos
    }

    /// Actualiza la razón social validando que no esté vacía.
    pub fn set_razon_social(&mut self, valor: &str) -> Result<(), ErrorDominio> {
        self.razon_social = texto_obligatorio(valor, "La razón social no puede estar vacía.")?;
        Ok(())
    }

    /// Actualiza la dirección validando que no esté vacía.
    pub fn set_direccion(&mut self, valor: &str) -> Result<(), ErrorDominio> {
        self.direccion = texto_obligatorio(valor, "La dirección no puede estar vacía.")?;
        Ok(())
    }

    /// Actualiza el teléfono. Un texto vacío se guarda como `None`.
    pub fn set_telefono(&mut self, valor: Option<&str>) {
        self.telefono = texto_opcional(valor);
    }

    /// Actualiza la comuna validando que no esté vacía.
    pub fn set_comuna(&mut self, valor: &str) -> Result<(), ErrorDominio> {
        self.comuna = texto_obligatorio(valor, "La comuna no puede estar vacía.")?;
        Ok(())
    }

    /// Agrega un dentista a la clínica.
    ///
    /// Rechaza valores nulos (inexistentes en Rust) y dentistas con un ID ya registrado.
    pub fn agregar_dentista(&mut self, dentista: Dentista) -> Result<(), ErrorDominio> {
        if self.dentistas.iter().any(|d| d.id() == dentista.id()) {
            return Err(ErrorDominio::validacion(
                "La clínica ya tiene registrado ese dentista.",
            ));
        }
        self.dentistas.push(dentista);
        Ok(())
    }

    /// Registra un trabajo si la clínica no supera sus diez trabajos no entregados.
    pub fn registrar_trabajo(&mut self, trabajo: &TrabajoDental) -> Result<(), ErrorDominio> {
        if trabajo.clinica().id() != self.id {
            return Err(ErrorDominio::validacion(
                "El trabajo pertenece a otra clínica.",
            ));
        }
        if self.trabajos.iter().any(|t| t.codigo() == trabajo.codigo()) {
            return Err(ErrorDominio::validacion(
                "El trabajo ya está registrado en la clínica.",
            ));
        }
        let activos = self
            .trabajos
            .iter()
            .filter(|t| t.estado() != EstadoTrabajo::ENTREGADO)
            .count();
        if activos >= Self::MAX_TRABAJOS_ACTIVOS {
            return Err(ErrorDominio::estado_invalido(
                "La clínica alcanzó el máximo de 10 trabajos no entregados.",
            ));
        }
        self.trabajos.push(TrabajoEnClinica {
            codigo: trabajo.codigo().to_string(),
            estado: trabajo.estado(),
        });
        Ok(())
    }
}
