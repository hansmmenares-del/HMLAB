//! Actividad o proceso realizado durante la elaboración de un trabajo dental.

use chrono::NaiveDateTime;

use crate::model::constants::TipoProceso;
use crate::model::trabajador::Trabajador;
use crate::model::validacion::texto_obligatorio;
use crate::model::ErrorDominio;

/// Representa una actividad o proceso realizado durante la elaboración
/// de un trabajo dental.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActividadTrabajo {
    fecha_inicio: NaiveDateTime,
    tipo_proceso: TipoProceso,
    fecha_termino: Option<NaiveDateTime>,
    responsable: Option<Trabajador>,
    descripcion: String,
}

impl ActividadTrabajo {
    /// Crea una actividad con su tipo de proceso, descripción, fecha de inicio y responsable.
    ///
    /// La base de datos aún no tiene una tabla de actividades; esta lógica de
    /// dominio se conserva y se valida mediante pruebas unitarias.
    #[allow(dead_code)]
    pub fn new(
        tipo_proceso: TipoProceso,
        descripcion: &str,
        fecha_inicio: NaiveDateTime,
        responsable: Option<Trabajador>,
    ) -> Result<Self, ErrorDominio> {
        let descripcion = texto_obligatorio(
            descripcion,
            "La descripción de la actividad no puede estar vacía.",
        )?;
        Ok(Self {
            fecha_inicio,
            tipo_proceso,
            fecha_termino: None,
            responsable,
            descripcion,
        })
    }

    /// Fecha y hora de término, si la actividad fue finalizada.
    pub fn fecha_termino(&self) -> Option<NaiveDateTime> {
        self.fecha_termino
    }

    /// Fecha y hora de inicio.
    pub fn fecha_inicio(&self) -> NaiveDateTime {
        self.fecha_inicio
    }

    /// Tipo de proceso de la actividad.
    pub fn tipo_proceso(&self) -> TipoProceso {
        self.tipo_proceso
    }

    /// Trabajador responsable de la actividad, si fue asignado.
    pub fn responsable(&self) -> Option<&Trabajador> {
        self.responsable.as_ref()
    }

    /// Descripción de la actividad.
    pub fn descripcion(&self) -> &str {
        &self.descripcion
    }

    /// Indica si la actividad ya tiene fecha de término.
    pub fn esta_finalizada(&self) -> bool {
        self.fecha_termino.is_some()
    }

    /// Actualiza la descripción validando que no esté vacía.
    #[allow(dead_code)]
    pub fn set_descripcion(&mut self, descripcion: &str) -> Result<(), ErrorDominio> {
        self.descripcion = texto_obligatorio(
            descripcion,
            "La descripción de la actividad no puede estar vacía.",
        )?;
        Ok(())
    }

    /// Finaliza la actividad registrando su fecha de término.
    #[allow(dead_code)]
    pub fn finalizar(&mut self, fecha_termino: NaiveDateTime) -> Result<(), ErrorDominio> {
        if fecha_termino < self.fecha_inicio {
            return Err(ErrorDominio::validacion(
                "El término no puede ser anterior al inicio.",
            ));
        }
        if self.fecha_termino.is_some() {
            return Err(ErrorDominio::estado_invalido(
                "La actividad ya fue finalizada.",
            ));
        }
        self.fecha_termino = Some(fecha_termino);
        Ok(())
    }
}
