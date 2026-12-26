//! Controlador de asignación de técnicos a trabajos dentales.

use crate::dao::PersistenciaError;
use crate::model::{Trabajador, TrabajoBase, TrabajoDental};
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

/// Controlador de la gestión de técnicos por trabajo.
///
/// Traduce `TerciaryController.java`.
pub struct TerciaryController {
    repository: Box<dyn LaboratorioRepository>,
    trabajos: Vec<TrabajoDental>,
    tecnicos: Vec<Trabajador>,
    trabajo_seleccionado: Option<i32>,
    mensaje: String,
}

impl TerciaryController {
    /// Crea el controlador con el repositorio MariaDB por defecto.
    pub fn new() -> Self {
        Self::con_repositorio(Box::new(LaboratorioRepositoryImpl::new()))
    }

    /// Crea el controlador con un repositorio inyectado.
    pub fn con_repositorio(repository: Box<dyn LaboratorioRepository>) -> Self {
        Self {
            repository,
            trabajos: Vec::new(),
            tecnicos: Vec::new(),
            trabajo_seleccionado: None,
            mensaje: String::new(),
        }
    }

    /// Carga trabajos y técnicos desde el repositorio.
    ///
    /// Traduce `initialize` / `cargarDatos` de Java. Ante un error, guarda el
    /// mensaje y lo devuelve.
    pub fn inicializar(&mut self) -> Result<(), PersistenciaError> {
        self.cargar_datos()
    }

    /// Carga trabajos y técnicos disponibles (solo función `TECNICO`).
    pub fn cargar_datos(&mut self) -> Result<(), PersistenciaError> {
        match self.cargar_datos_interno() {
            Ok(()) => {
                self.mensaje = "Datos cargados correctamente.".to_string();
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("Error al cargar los datos: {error}");
                Err(error)
            }
        }
    }

    fn cargar_datos_interno(&mut self) -> Result<(), PersistenciaError> {
        let trabajos = self.repository.obtener_trabajos()?;
        let trabajadores = self.repository.obtener_trabajadores()?;
        self.tecnicos = trabajadores
            .into_iter()
            .filter(Trabajador::es_tecnico)
            .collect();
        self.trabajos = trabajos;
        if let Some(id) = self.trabajo_seleccionado {
            if !self.trabajos.iter().any(|t| t.id() == id) {
                self.trabajo_seleccionado = None;
            }
        }
        Ok(())
    }

    /// Técnicos disponibles para asignar (función `TECNICO`).
    pub fn tecnicos_disponibles(&self) -> &[Trabajador] {
        &self.tecnicos
    }

    /// Trabajo seleccionado actualmente.
    pub fn trabajo_seleccionado(&self) -> Option<&TrabajoDental> {
        let id = self.trabajo_seleccionado?;
        self.trabajos.iter().find(|t| t.id() == id)
    }

    /// Técnicos asignados al trabajo seleccionado.
    pub fn tecnicos_asignados(&self) -> Vec<Trabajador> {
        self.trabajo_seleccionado()
            .map(|trabajo| trabajo.tecnicos().to_vec())
            .unwrap_or_default()
    }

    /// Texto de cantidad de técnicos asignados: `Técnicos asignados: n / 3`.
    pub fn etiqueta_cantidad(&self) -> String {
        let cantidad = self
            .trabajo_seleccionado()
            .map(|trabajo| trabajo.tecnicos().len())
            .unwrap_or(0);
        format!(
            "Técnicos asignados: {} / {}",
            cantidad,
            TrabajoBase::MAX_TECNICOS
        )
    }

    /// Mensaje de estado o error.
    pub fn mensaje(&self) -> &str {
        &self.mensaje
    }

    /// Selecciona un trabajo de la lista y carga sus técnicos asignados.
    ///
    /// Traduce el listener de selección de la tabla de trabajos.
    pub fn seleccionar_trabajo(&mut self, trabajo_id: Option<i32>) {
        self.trabajo_seleccionado = trabajo_id.filter(|id| self.trabajos.iter().any(|t| t.id() == *id));
    }

    /// Asigna un técnico a un trabajo (traduce `onAgregarTecnico`).
    pub fn on_agregar_tecnico(
        &mut self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        let trabajo_valido = self.trabajos.iter().any(|t| t.id() == trabajo_id);
        let tecnico_valido = self.tecnicos.iter().any(|t| t.id() == trabajador_id);
        if !trabajo_valido || !tecnico_valido {
            self.mensaje = "Seleccione un trabajo y un técnico.".to_string();
            return Ok(());
        }

        let resultado = (|| {
            self.repository.asignar_tecnico(trabajo_id, trabajador_id)?;
            self.recargar_trabajo(trabajo_id)
        })();

        match resultado {
            Ok(()) => {
                self.mensaje = "Técnico asignado correctamente.".to_string();
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("No se pudo asignar el técnico: {error}");
                Err(error)
            }
        }
    }

    /// Reemplaza un técnico asignado por otro (traduce `onReemplazarTecnico`).
    pub fn on_reemplazar_tecnico(
        &mut self,
        trabajo_id: i32,
        tecnico_actual_id: i32,
        nuevo_tecnico_id: i32,
    ) -> Result<(), PersistenciaError> {
        let trabajo = self.trabajos.iter().find(|t| t.id() == trabajo_id);
        let actual_asignado = trabajo
            .map(|t| t.tecnicos().iter().any(|tec| tec.id() == tecnico_actual_id))
            .unwrap_or(false);
        let nuevo_valido = self.tecnicos.iter().any(|t| t.id() == nuevo_tecnico_id);
        if !actual_asignado || !nuevo_valido {
            self.mensaje =
                "Seleccione el trabajo, el técnico asignado y el reemplazo.".to_string();
            return Ok(());
        }

        let resultado = (|| {
            self.repository.reemplazar_tecnico(
                trabajo_id,
                tecnico_actual_id,
                nuevo_tecnico_id,
            )?;
            self.recargar_trabajo(trabajo_id)
        })();

        match resultado {
            Ok(()) => {
                self.mensaje = "Técnico reemplazado correctamente.".to_string();
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("No se pudo reemplazar el técnico: {error}");
                Err(error)
            }
        }
    }

    /// Elimina un técnico asignado a un trabajo (traduce `onEliminarTecnico`).
    pub fn on_eliminar_tecnico(
        &mut self,
        trabajo_id: i32,
        trabajador_id: i32,
    ) -> Result<(), PersistenciaError> {
        let trabajo = self.trabajos.iter().find(|t| t.id() == trabajo_id);
        let tecnico_asignado = trabajo
            .map(|t| t.tecnicos().iter().any(|tec| tec.id() == trabajador_id))
            .unwrap_or(false);
        if !tecnico_asignado {
            self.mensaje = "Seleccione un trabajo y un técnico asignado.".to_string();
            return Ok(());
        }

        let resultado = (|| {
            self.repository.eliminar_tecnico(trabajo_id, trabajador_id)?;
            self.recargar_trabajo(trabajo_id)
        })();

        match resultado {
            Ok(()) => {
                self.mensaje = "Técnico eliminado correctamente.".to_string();
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("No se pudo eliminar el técnico: {error}");
                Err(error)
            }
        }
    }

    /// Recarga la lista de trabajos y vuelve a seleccionar el trabajo indicado.
    pub fn recargar_trabajo(&mut self, trabajo_id: i32) -> Result<(), PersistenciaError> {
        let trabajos = self.repository.obtener_trabajos()?;
        self.trabajos = trabajos;
        self.trabajo_seleccionado = if self.trabajos.iter().any(|t| t.id() == trabajo_id) {
            Some(trabajo_id)
        } else {
            None
        };
        Ok(())
    }

}

impl Default for TerciaryController {
    fn default() -> Self {
        Self::new()
    }
}
