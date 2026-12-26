//! Controlador principal de listado, filtros y acciones sobre trabajos dentales.

use crate::controller::SecondaryController;
use crate::dao::PersistenciaError;
use crate::model::constants::EstadoTrabajo;
use crate::model::TrabajoDental;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

/// Controlador principal de trabajos dentales.
///
/// Traduce `PrimaryController.java`: carga los trabajos, aplica búsqueda y
/// filtro por estado, y coordina ver, editar, avanzar estado, eliminar y
/// gestionar técnicos a través del repositorio.
pub struct PrimaryController {
    repository: Box<dyn LaboratorioRepository>,
    trabajos: Vec<TrabajoDental>,
    busqueda: String,
    filtro_estado: Option<EstadoTrabajo>,
    seleccionado: Option<i32>,
    total_visibles: usize,
    capacidad_activa: i32,
    mensaje: String,
}

impl PrimaryController {
    /// Crea el controlador con el repositorio MariaDB por defecto.
    pub fn new() -> Self {
        Self::con_repositorio(Box::new(LaboratorioRepositoryImpl::new()))
    }

    /// Crea el controlador con un repositorio inyectado.
    pub fn con_repositorio(repository: Box<dyn LaboratorioRepository>) -> Self {
        Self {
            repository,
            trabajos: Vec::new(),
            busqueda: String::new(),
            filtro_estado: None,
            seleccionado: None,
            total_visibles: 0,
            capacidad_activa: 0,
            mensaje: String::new(),
        }
    }

    /// Inicializa el controlador cargando los datos desde el repositorio.
    pub fn inicializar(&mut self) -> Result<(), PersistenciaError> {
        self.recargar()
    }

    /// Mensaje de estado o error del controlador.
    pub fn mensaje(&self) -> &str {
        &self.mensaje
    }

    /// Lista maestra de trabajos cargados.
    pub fn trabajos(&self) -> &[TrabajoDental] {
        &self.trabajos
    }

    /// Cantidad de trabajos activos en el laboratorio.
    pub fn capacidad_activa(&self) -> i32 {
        self.capacidad_activa
    }

    /// Capacidad máxima de trabajos activos del laboratorio.
    pub fn capacidad_maxima(&self) -> usize {
        crate::model::CapacidadLaboratorio::MAX_TRABAJOS_ACTIVOS
    }

    /// Texto de capacidad activa: `n / 50`.
    pub fn etiqueta_capacidad(&self) -> String {
        format!(
            "{} / {}",
            self.capacidad_activa,
            self.capacidad_maxima()
        )
    }

    /// Texto con la cantidad de trabajos visibles según los filtros.
    pub fn total_visibles(&self) -> usize {
        self.total_visibles
    }

    /// Filtro de estado actual (`None` equivale a "Todos los estados").
    pub fn filtro_estado(&self) -> Option<EstadoTrabajo> {
        self.filtro_estado
    }

    /// Trabajo seleccionado actualmente.
    pub fn seleccionado(&self) -> Option<&TrabajoDental> {
        let id = self.seleccionado?;
        self.trabajos.iter().find(|t| t.id() == id)
    }

    /// ID del trabajo seleccionado.
    pub fn seleccionado_id(&self) -> Option<i32> {
        self.seleccionado
    }

    /// Selecciona un trabajo por ID (o limpia la selección con `None`).
    pub fn seleccionar(&mut self, id: Option<i32>) {
        self.seleccionado = id.filter(|id| self.trabajos.iter().any(|t| t.id() == *id));
    }

    /// Recarga los trabajos desde la base de datos (traduce `onRecargar`).
    pub fn recargar(&mut self) -> Result<(), PersistenciaError> {
        match self.cargar_desde_bd() {
            Ok(()) => Ok(()),
            Err(error) => {
                self.mensaje = format!("Error de conexión/consulta MariaDB: {error}");
                Err(error)
            }
        }
    }

    fn cargar_desde_bd(&mut self) -> Result<(), PersistenciaError> {
        let trabajos = self.repository.obtener_trabajos()?;
        let activos = self.repository.contar_trabajos_activos()?;
        self.trabajos = trabajos;
        self.seleccionado = None;
        self.capacidad_activa = activos;
        self.aplicar_filtros();
        self.mensaje = format!(
            "Datos cargados desde MariaDB ({} registros).",
            self.trabajos.len()
        );
        Ok(())
    }

    /// Limpia la búsqueda y el filtro de estado (traduce `onLimpiarFiltros`).
    pub fn limpiar_filtros(&mut self) {
        self.busqueda.clear();
        self.filtro_estado = None;
        self.aplicar_filtros();
        self.mensaje = "Filtros restablecidos.".to_string();
    }

    /// Cambia el texto de búsqueda y reaplica los filtros.
    pub fn establecer_busqueda(&mut self, texto: &str) {
        self.busqueda = texto.to_string();
        self.aplicar_filtros();
    }

    /// Cambia el filtro de estado y reaplica los filtros.
    pub fn establecer_filtro_estado(&mut self, estado: Option<EstadoTrabajo>) {
        self.filtro_estado = estado;
        self.aplicar_filtros();
    }

    fn coincide(&self, trabajo: &TrabajoDental) -> bool {
        let texto = self.busqueda.trim().to_lowercase();
        let coincide_texto = texto.is_empty()
            || trabajo.codigo().to_lowercase().contains(&texto)
            || trabajo
                .paciente()
                .nombre_completo()
                .to_lowercase()
                .contains(&texto)
            || trabajo
                .clinica()
                .razon_social()
                .to_lowercase()
                .contains(&texto);
        let coincide_estado = self
            .filtro_estado
            .map(|estado| trabajo.estado() == estado)
            .unwrap_or(true);
        coincide_texto && coincide_estado
    }

    /// Aplica la búsqueda y el filtro de estado, actualizando el contador.
    pub fn aplicar_filtros(&mut self) {
        self.total_visibles = self.trabajos.iter().filter(|t| self.coincide(t)).count();
    }

    /// Trabajos que cumplen los filtros actuales.
    pub fn trabajos_filtrados(&self) -> Vec<&TrabajoDental> {
        self.trabajos
            .iter()
            .filter(|trabajo| self.coincide(trabajo))
            .collect()
    }

    /// Avanza al siguiente estado el trabajo seleccionado (traduce `onAvanzarEstado`).
    pub fn on_avanzar_estado(&mut self) -> Result<(), PersistenciaError> {
        let Some(seleccion) = self.seleccionado().cloned() else {
            self.mensaje = "Seleccione un trabajo para avanzar su estado.".to_string();
            return Ok(());
        };
        let Some(siguiente) = seleccion.estado().siguiente() else {
            self.mensaje = format!(
                "El trabajo {} ya se encuentra en estado ENTREGADO.",
                seleccion.codigo()
            );
            return Ok(());
        };
        match self.repository.actualizar_estado_trabajo(seleccion.id(), siguiente) {
            Ok(()) => {
                self.recargar()?;
                self.mensaje = format!(
                    "Trabajo {} actualizado a estado {}.",
                    seleccion.codigo(),
                    siguiente.nombre()
                );
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("Error al actualizar estado: {error}");
                Err(error)
            }
        }
    }

    /// Obtiene la información detallada del trabajo seleccionado (traduce `onVerSeleccion`).
    ///
    /// Devuelve el texto detallado listo para mostrar, o `None` si no hay selección
    /// o el trabajo no existe.
    pub fn on_ver_seleccion(&mut self) -> Result<Option<String>, PersistenciaError> {
        let Some(id) = self.seleccionado_id() else {
            self.mensaje = "Seleccione un trabajo de la tabla.".to_string();
            return Ok(None);
        };
        match self.repository.obtener_trabajo_por_id(id) {
            Ok(Some(trabajo)) => {
                let informacion = formatear_detalle_trabajo(&trabajo);
                self.mensaje = format!("Información consultada: {}", trabajo.codigo());
                Ok(Some(informacion))
            }
            Ok(None) => {
                self.mensaje = "No se encontró el trabajo seleccionado.".to_string();
                Ok(None)
            }
            Err(error) => {
                self.mensaje = format!("Error al consultar el trabajo: {error}");
                Err(error)
            }
        }
    }

    /// Elimina el trabajo seleccionado (traduce `onEliminarSeleccion`).
    pub fn on_eliminar_seleccion(&mut self) -> Result<(), PersistenciaError> {
        let Some(seleccion) = self.seleccionado().cloned() else {
            self.mensaje = "Seleccione un trabajo para eliminar.".to_string();
            return Ok(());
        };
        match self.repository.eliminar_trabajo(seleccion.id()) {
            Ok(()) => {
                self.recargar()?;
                self.mensaje = format!(
                    "Trabajo {} eliminado de MariaDB.",
                    seleccion.codigo()
                );
                Ok(())
            }
            Err(error) => {
                self.mensaje = format!("Error al eliminar en MariaDB: {error}");
                Err(error)
            }
        }
    }

    /// Abre el formulario de edición del trabajo seleccionado (traduce `onEditarSeleccion`).
    pub fn on_editar_seleccion(&mut self) -> Result<Option<SecondaryController>, PersistenciaError> {
        let Some(trabajo) = self.seleccionado().cloned() else {
            self.mensaje = "Seleccione un trabajo de la tabla para editar.".to_string();
            return Ok(None);
        };
        let mut controlador = SecondaryController::new();
        match controlador.cargar_trabajo(&trabajo) {
            Ok(_datos) => Ok(Some(controlador)),
            Err(error) => {
                self.mensaje = error.to_string();
                Err(error)
            }
        }
    }

}

impl Default for PrimaryController {
    fn default() -> Self {
        Self::new()
    }
}

/// Formatea la información detallada de un trabajo, como en `onVerSeleccion`.
pub fn formatear_detalle_trabajo(trabajo: &TrabajoDental) -> String {
    let mut informacion = String::new();

    informacion.push_str("DATOS GENERALES\n\n");
    informacion.push_str(&format!("ID: {}\n", trabajo.id()));
    informacion.push_str(&format!("Código: {}\n", trabajo.codigo()));
    informacion.push_str(&format!("Tipo: {}\n", trabajo.tipo()));
    informacion.push_str(&format!("Estado: {}\n", trabajo.estado()));
    informacion.push_str(&format!("Descripción: {}\n", trabajo.descripcion()));
    informacion.push_str(&format!(
        "Indicaciones especiales: {}\n",
        trabajo
            .indicaciones_especiales()
            .unwrap_or("Sin indicaciones")
    ));
    informacion.push_str(&format!(
        "Fecha de retiro: {}\n\n",
        trabajo.fecha_retiro().format("%d-%m-%Y %H:%M")
    ));

    informacion.push_str("DATOS DEL PACIENTE\n\n");
    informacion.push_str(&format!("ID: {}\n", trabajo.paciente().id()));
    informacion.push_str(&format!(
        "Identificador clínica: {}\n",
        trabajo.paciente().identificador_clinica()
    ));
    informacion.push_str(&format!(
        "Nombre: {}\n\n",
        trabajo.paciente().nombre_completo()
    ));

    informacion.push_str("DATOS DE LA CLÍNICA\n\n");
    informacion.push_str(&format!("ID: {}\n", trabajo.clinica().id()));
    informacion.push_str(&format!(
        "Razón social: {}\n",
        trabajo.clinica().razon_social()
    ));
    informacion.push_str(&format!("Dirección: {}\n", trabajo.clinica().direccion()));
    informacion.push_str(&format!("Comuna: {}\n\n", trabajo.clinica().comuna()));

    informacion.push_str("DATOS DEL DENTISTA\n\n");
    informacion.push_str(&format!("ID: {}\n", trabajo.dentista().id()));
    informacion.push_str(&format!(
        "Nombre: {}\n\n",
        trabajo.dentista().nombre_completo()
    ));

    informacion.push_str("RESPONSABLE DEL RETIRO\n\n");
    if let Some(trabajador) = trabajo.responsable_retiro().como_trabajador() {
        informacion.push_str("Tipo: TRABAJADOR\n");
        informacion.push_str(&format!("ID: {}\n", trabajador.id()));
        informacion.push_str(&format!("Nombre: {}\n", trabajador.nombre_completo()));
    } else if let Some(externo) = trabajo.responsable_retiro().como_externo() {
        informacion.push_str("Tipo: EXTERNO\n");
        informacion.push_str(&format!("Nombre: {}\n", externo.nombre_completo()));
        informacion.push_str(&format!(
            "Teléfono: {}\n",
            externo.telefono().unwrap_or("")
        ));
    }

    informacion.push_str("\nDATOS DE LA PRÓTESIS\n\n");
    if let Some(fija) = trabajo.como_fija() {
        informacion.push_str(&format!("Material: {}\n", fija.material()));
        informacion.push_str(&format!("Cantidad de unidades: {}\n", fija.cantidad()));
        informacion.push_str(&format!("Valor unitario: ${}\n", fija.valor_unitario()));
    } else if let Some(removible) = trabajo.como_removible() {
        informacion.push_str(&format!("Estructura: {}\n", removible.estructura()));
        informacion.push_str(&format!("Cantidad de piezas: {}\n", removible.cantidad()));
        informacion.push_str(&format!(
            "Valor unitario: ${}\n",
            removible.valor_unitario()
        ));
    }

    informacion.push_str("\nPRECIO TOTAL\n\n");
    informacion.push_str(&format!("${}", trabajo.calcular_precio()));

    informacion
}

