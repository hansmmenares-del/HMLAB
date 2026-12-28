//! Registro de trabajos del laboratorio dental.

use crate::model::constants::EstadoTrabajo;
use crate::model::trabajo_dental::TrabajoDental;
use crate::model::ErrorDominio;

/// Un trabajo está activo mientras su estado sea distinto de `ENTREGADO`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapacidadLaboratorio {
    trabajos: Vec<TrabajoDental>,
    codigos: std::collections::HashSet<String>,
}

impl CapacidadLaboratorio {
    /// Crea un registro de capacidad vacío.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn registrar_trabajo(&mut self, trabajo: TrabajoDental) -> Result<(), ErrorDominio> {
        if !self.codigos.insert(trabajo.codigo().to_string()) {
            return Err(ErrorDominio::validacion(
                "El trabajo ya está registrado en el laboratorio.",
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
            .filter(|t| {
                t.estado() != EstadoTrabajo::ENTREGADO
                    && match tipo {
                        "FIJA" => t.es_fija(),
                        "REMOVIBLE" => t.es_removible(),
                        _ => false,
                    }
            })
            .count();
        match tipo {
            "FIJA" | "REMOVIBLE" => Ok(contador),
            otro => Err(ErrorDominio::validacion(format!(
                "Tipo de trabajo desconocido: {otro}."
            ))),
        }
    }

    /// Cuenta los trabajos activos asociados a una clínica.
    #[cfg(test)]
    pub fn contar_activos_por_clinica(&self, clinica_id: i32) -> usize {
        self.trabajos
            .iter()
            .filter(|t| t.estado() != EstadoTrabajo::ENTREGADO && t.clinica().id() == clinica_id)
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
}
