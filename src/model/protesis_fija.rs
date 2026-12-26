//! Trabajo de prótesis fija.

use std::ops::{Deref, DerefMut};

use chrono::NaiveDateTime;
use rust_decimal::Decimal;

use crate::model::clinica_dental::ClinicaDental;
use crate::model::constants::{EstadoTrabajo, TipoMaterial};
use crate::model::dentista::Dentista;
use crate::model::interfaces::ResponsableRetiro;
use crate::model::paciente::Paciente;
use crate::model::trabajo_dental::TrabajoBase;
use crate::model::validacion::validar_valor_unitario;
use crate::model::ErrorDominio;

/// Trabajo de prótesis fija: $30.000 más unidades por valor unitario del material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtesisFija {
    base: TrabajoBase,
    cantidad_unidades: i32,
    material: TipoMaterial,
    valor_unitario: Decimal,
}

impl ProtesisFija {
    /// Nombre del tipo de trabajo.
    pub const TIPO: &'static str = "Prótesis fija";

    /// Crea un trabajo de prótesis fija validando todos sus datos.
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
        material: TipoMaterial,
        cantidad_unidades: i32,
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

        if !(1..=14).contains(&cantidad_unidades) {
            return Err(ErrorDominio::validacion(
                "La cantidad de unidades debe estar entre 1 y 14.",
            ));
        }
        validar_valor_unitario(valor_unitario)?;

        Ok(Self {
            base,
            cantidad_unidades,
            material,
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

    /// Material de fabricación.
    pub fn material(&self) -> TipoMaterial {
        self.material
    }

    /// Cantidad de unidades de la prótesis.
    pub fn cantidad_unidades(&self) -> i32 {
        self.cantidad_unidades
    }

    /// Valor unitario del material.
    pub fn valor_unitario(&self) -> Decimal {
        self.valor_unitario
    }

    /// Cantidad total de unidades (alias de `cantidad_unidades`).
    pub fn cantidad(&self) -> i32 {
        self.cantidad_unidades
    }

    /// Nombre del tipo de trabajo.
    pub fn tipo(&self) -> &'static str {
        Self::TIPO
    }

    /// Precio total: $30.000 + (cantidad de unidades × valor unitario).
    pub fn calcular_precio(&self) -> Decimal {
        let precio_base = Decimal::new(30_000, 0);
        precio_base + self.valor_unitario * Decimal::from(self.cantidad_unidades)
    }

    /// Estado operacional actual.
    pub fn estado(&self) -> EstadoTrabajo {
        self.base.estado()
    }
}

impl Deref for ProtesisFija {
    type Target = TrabajoBase;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for ProtesisFija {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

