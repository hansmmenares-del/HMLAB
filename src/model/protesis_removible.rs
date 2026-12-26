//! Trabajo de prótesis removible.

use std::ops::{Deref, DerefMut};

use chrono::NaiveDateTime;
use rust_decimal::Decimal;

use crate::model::clinica_dental::ClinicaDental;
use crate::model::constants::{EstadoTrabajo, TipoEstructura};
use crate::model::dentista::Dentista;
use crate::model::interfaces::ResponsableRetiro;
use crate::model::paciente::Paciente;
use crate::model::trabajo_dental::TrabajoBase;
use crate::model::validacion::validar_valor_unitario;
use crate::model::ErrorDominio;

/// Trabajo de prótesis removible: $35.000 más piezas por valor unitario de la estructura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtesisRemovible {
    base: TrabajoBase,
    cantidad_piezas: i32,
    estructura: TipoEstructura,
    valor_unitario: Decimal,
}

impl ProtesisRemovible {
    /// Nombre del tipo de trabajo.
    pub const TIPO: &'static str = "Prótesis removible";

    /// Crea un trabajo de prótesis removible validando todos sus datos.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        codigo: &str,
        paciente: Paciente,
        clinica: ClinicaDental,
        dentista: Dentista,
        descripcion: &str,
        indicaciones_especiales: Option<&str>,
        fecha_retiro: NaiveDateTime,
        responsable_retiro: ResponsableRetiro,
        estructura: TipoEstructura,
        cantidad_piezas: i32,
        valor_unitario: Decimal,
    ) -> Result<Self, ErrorDominio> {
        let base = TrabajoBase::new(
            codigo,
            paciente,
            clinica,
            dentista,
            descripcion,
            indicaciones_especiales,
            fecha_retiro,
            responsable_retiro,
        )?;

        if !(1..=14).contains(&cantidad_piezas) {
            return Err(ErrorDominio::validacion(
                "La cantidad de piezas debe estar entre 1 y 14.",
            ));
        }
        validar_valor_unitario(valor_unitario)?;

        Ok(Self {
            base,
            cantidad_piezas,
            estructura,
            valor_unitario,
        })
    }

    /// Parte común del trabajo.
    pub fn base(&self) -> &TrabajoBase {
        &self.base
    }

    /// Parte común del trabajo, mutable.
    pub fn base_mut(&mut self) -> &mut TrabajoBase {
        &mut self.base
    }

    /// Tipo de estructura de la prótesis.
    pub fn estructura(&self) -> TipoEstructura {
        self.estructura
    }

    /// Cantidad de piezas dentales de la prótesis.
    pub fn cantidad_piezas(&self) -> i32 {
        self.cantidad_piezas
    }

    /// Valor unitario de la estructura.
    pub fn valor_unitario(&self) -> Decimal {
        self.valor_unitario
    }

    /// Cantidad total de piezas (alias de `cantidad_piezas`).
    pub fn cantidad(&self) -> i32 {
        self.cantidad_piezas
    }

    /// Nombre del tipo de trabajo.
    pub fn tipo(&self) -> &'static str {
        Self::TIPO
    }

    /// Precio total: $35.000 + (cantidad de piezas × valor unitario).
    pub fn calcular_precio(&self) -> Decimal {
        let precio_base = Decimal::new(35_000, 0);
        precio_base + self.valor_unitario * Decimal::from(self.cantidad_piezas)
    }

    /// Estado operacional actual.
    pub fn estado(&self) -> EstadoTrabajo {
        self.base.estado()
    }
}

impl Deref for ProtesisRemovible {
    type Target = TrabajoBase;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for ProtesisRemovible {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

