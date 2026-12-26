//! Gestión de cupos de trabajos del laboratorio dental.

use crate::model::clinica_dental::ClinicaDental;
use crate::model::constants::EstadoTrabajo;
use crate::model::trabajo_dental::TrabajoDental;
use crate::model::ErrorDominio;

/// Gestiona los cupos de trabajos activos del laboratorio.
///
/// Límites:
/// - 50 trabajos activos en total.
/// - 30 trabajos activos de prótesis fija.
/// - 20 trabajos activos de prótesis removible.
/// - 10 trabajos activos por clínica.
///
/// Un trabajo está activo mientras su estado sea distinto de `ENTREGADO`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapacidadLaboratorio {
    trabajos: Vec<TrabajoDental>,
}

impl CapacidadLaboratorio {
    /// Máximo de trabajos activos en el laboratorio.
    pub const MAX_TRABAJOS_ACTIVOS: usize = 50;
    /// Máximo de prótesis fijas activas.
    pub const MAX_PROTESIS_FIJA: usize = 30;
    /// Máximo de prótesis removibles activas.
    pub const MAX_PROTESIS_REMOVIBLE: usize = 20;

    /// Crea un registro de capacidad vacío.
    pub fn new() -> Self {
        Self {
            trabajos: Vec::new(),
        }
    }

    /// Registra un trabajo verificando duplicados y todos los límites de capacidad.
    ///
    /// Controla la capacidad total, la capacidad por tipo de prótesis y la
    /// capacidad de la clínica asociada. Los trabajos entregados no cuentan
    /// como activos.
    pub fn registrar_trabajo(&mut self, trabajo: TrabajoDental) -> Result<(), ErrorDominio> {
        if self
            .trabajos
            .iter()
            .any(|t| t.codigo() == trabajo.codigo())
        {
            return Err(ErrorDominio::validacion(
                "El trabajo ya está registrado en el laboratorio.",
            ));
        }

        if self.contar_activos() >= Self::MAX_TRABAJOS_ACTIVOS {
            return Err(ErrorDominio::capacidad(
                "El laboratorio alcanzó su capacidad máxima de 50 trabajos.",
            ));
        }

        if trabajo.es_fija() {
            let activos_fija = self.contar_activos_por_tipo("FIJA")?;
            if activos_fija >= Self::MAX_PROTESIS_FIJA {
                return Err(ErrorDominio::capacidad(
                    "Se alcanzó la capacidad de 30 trabajos de prótesis fija.",
                ));
            }
        }
        if trabajo.es_removible() {
            let activos_removible = self.contar_activos_por_tipo("REMOVIBLE")?;
            if activos_removible >= Self::MAX_PROTESIS_REMOVIBLE {
                return Err(ErrorDominio::capacidad(
                    "Se alcanzó la capacidad de 20 trabajos de prótesis removible.",
                ));
            }
        }

        if self.contar_activos_por_clinica(trabajo.clinica().id())
            >= ClinicaDental::MAX_TRABAJOS_ACTIVOS
        {
            return Err(ErrorDominio::capacidad(
                "La clínica alcanzó el máximo de 10 trabajos no entregados.",
            ));
        }

        self.trabajos.push(trabajo);
        Ok(())
    }

    /// Cuenta los trabajos registrados de un tipo que aún no han sido entregados.
    ///
    /// `tipo` acepta `"FIJA"` o `"REMOVIBLE"`.
    pub fn contar_activos_por_tipo(&self, tipo: &str) -> Result<usize, ErrorDominio> {
        let contador = self
            .trabajos
            .iter()
            .filter(|t| t.estado() != EstadoTrabajo::ENTREGADO && t.tipo_codigo() == tipo)
            .count();
        match tipo {
            "FIJA" | "REMOVIBLE" => Ok(contador),
            otro => Err(ErrorDominio::validacion(format!(
                "Tipo de trabajo desconocido: {otro}."
            ))),
        }
    }

    /// Cuenta los trabajos activos asociados a una clínica.
    pub fn contar_activos_por_clinica(&self, clinica_id: i32) -> usize {
        self.trabajos
            .iter()
            .filter(|t| {
                t.estado() != EstadoTrabajo::ENTREGADO && t.clinica().id() == clinica_id
            })
            .count()
    }

    /// Cuenta todos los trabajos registrados que aún no han sido entregados.
    pub fn contar_activos(&self) -> usize {
        self.trabajos
            .iter()
            .filter(|t| t.estado() != EstadoTrabajo::ENTREGADO)
            .count()
    }

    /// Lista de trabajos registrados, en modo solo lectura.
    pub fn trabajos(&self) -> &[TrabajoDental] {
        &self.trabajos
    }

    /// Busca un trabajo registrado por su código. Se usa en pruebas para
    /// simular cambios de estado dentro del registro de capacidad.
    #[cfg(test)]
    pub fn obtener_trabajo_mut(&mut self, codigo: &str) -> Option<&mut TrabajoDental> {
        self.trabajos.iter_mut().find(|t| t.codigo() == codigo)
    }
}
