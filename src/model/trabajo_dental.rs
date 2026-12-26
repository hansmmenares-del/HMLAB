//! Datos y comportamiento común de todos los trabajos dentales.

use chrono::NaiveDateTime;

use crate::model::actividad_trabajo::ActividadTrabajo;
use crate::model::clinica_dental::ClinicaDental;
use crate::model::constants::{EstadoTrabajo, FuncionTrabajador};
use crate::model::dentista::Dentista;
use crate::model::evento_trabajo::EventoTrabajo;
use crate::model::interfaces::ResponsableRetiro;
use crate::model::paciente::Paciente;
use crate::model::protesis_fija::ProtesisFija;
use crate::model::protesis_removible::ProtesisRemovible;
use crate::model::trabajador::Trabajador;
use crate::model::validacion::{es_codigo_lab_valido, texto_obligatorio, texto_opcional};
use crate::model::ErrorDominio;

/// Datos y comportamiento común de un trabajo dental.
///
/// Reemplaza a la clase abstracta `TrabajoDental` de Java. Los tipos concretos
/// `ProtesisFija` y `ProtesisRemovible` lo componen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrabajoBase {
    id: i32,
    descripcion: String,
    indicaciones_especiales: Option<String>,
    codigo: String,
    paciente: Paciente,
    dentista: Dentista,
    clinica: ClinicaDental,
    fecha_retiro: NaiveDateTime,
    responsable_retiro: ResponsableRetiro,
    fecha_termino: Option<NaiveDateTime>,
    fecha_entrega: Option<NaiveDateTime>,
    fecha_despacho: Option<NaiveDateTime>,
    fecha_recepcion: Option<NaiveDateTime>,
    estado: EstadoTrabajo,
    tecnicos: Vec<Trabajador>,
    historial: Vec<EventoTrabajo>,
    actividades: Vec<ActividadTrabajo>,
}

impl TrabajoBase {
    /// Máximo de técnicos asignables a un trabajo.
    pub const MAX_TECNICOS: usize = 3;

    /// Crea la parte común de un trabajo dental.
    ///
    /// Valida el código, la asociación clínica-dentista, la descripción y el
    /// retiro, y deja el trabajo en estado `RETIRADO`.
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
    ) -> Result<Self, ErrorDominio> {
        if !es_codigo_lab_valido(codigo) {
            return Err(ErrorDominio::validacion(
                "El código debe tener el formato LAB-000001.",
            ));
        }
        if !clinica.dentistas().iter().any(|d| d.id() == dentista.id()) {
            return Err(ErrorDominio::validacion(
                "El dentista debe estar asociado a la clínica del trabajo.",
            ));
        }
        let descripcion = texto_obligatorio(descripcion, "La descripción no puede estar vacía.")?;
        let indicaciones_especiales = texto_opcional(indicaciones_especiales);
        let mut base = Self {
            id: 0,
            descripcion,
            indicaciones_especiales,
            codigo: codigo.trim().to_string(),
            paciente,
            dentista,
            clinica,
            fecha_retiro,
            responsable_retiro,
            fecha_termino: None,
            fecha_entrega: None,
            fecha_despacho: None,
            fecha_recepcion: None,
            estado: EstadoTrabajo::RETIRADO,
            tecnicos: Vec::new(),
            historial: Vec::new(),
            actividades: Vec::new(),
        };
        base.registrar_evento("Trabajo retirado desde la clínica.", fecha_retiro)?;
        Ok(base)
    }

    /// Identificador del trabajo en la base de datos (0 antes de insertar).
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Código único del trabajo con formato `LAB-000001`.
    pub fn codigo(&self) -> &str {
        &self.codigo
    }

    /// Paciente del trabajo.
    pub fn paciente(&self) -> &Paciente {
        &self.paciente
    }

    /// Dentista asociado al trabajo.
    pub fn dentista(&self) -> &Dentista {
        &self.dentista
    }

    /// Clínica solicitante del trabajo.
    pub fn clinica(&self) -> &ClinicaDental {
        &self.clinica
    }

    /// Descripción del trabajo.
    pub fn descripcion(&self) -> &str {
        &self.descripcion
    }

    /// Indicaciones especiales, si existen.
    pub fn indicaciones_especiales(&self) -> Option<&str> {
        self.indicaciones_especiales.as_deref()
    }

    /// Fecha y hora de retiro desde la clínica.
    pub fn fecha_retiro(&self) -> NaiveDateTime {
        self.fecha_retiro
    }

    /// Responsable del retiro (trabajador o transportista externo).
    pub fn responsable_retiro(&self) -> &ResponsableRetiro {
        &self.responsable_retiro
    }

    /// Estado operacional actual.
    pub fn estado(&self) -> EstadoTrabajo {
        self.estado
    }

    /// Fecha y hora de término, si corresponde.
    pub fn fecha_termino(&self) -> Option<NaiveDateTime> {
        self.fecha_termino
    }

    /// Fecha y hora de entrega, si corresponde.
    pub fn fecha_entrega(&self) -> Option<NaiveDateTime> {
        self.fecha_entrega
    }

    /// Fecha y hora de despacho, si corresponde.
    pub fn fecha_despacho(&self) -> Option<NaiveDateTime> {
        self.fecha_despacho
    }

    /// Fecha y hora de recepción en el laboratorio, si corresponde.
    pub fn fecha_recepcion(&self) -> Option<NaiveDateTime> {
        self.fecha_recepcion
    }

    /// Técnicos asignados al trabajo.
    pub fn tecnicos(&self) -> &[Trabajador] {
        &self.tecnicos
    }

    /// Historial cronológico de eventos del trabajo.
    pub fn historial(&self) -> &[EventoTrabajo] {
        &self.historial
    }

    /// Actividades registradas durante el proceso.
    pub fn actividades(&self) -> &[ActividadTrabajo] {
        &self.actividades
    }

    /// Asigna el identificador de base de datos. Rechaza valores negativos.
    pub fn set_id(&mut self, id: i32) -> Result<(), ErrorDominio> {
        if id < 0 {
            return Err(ErrorDominio::validacion("El ID no puede ser negativo."));
        }
        self.id = id;
        Ok(())
    }

    /// Cambia el estado del trabajo.
    ///
    /// Corresponde a `setEstado` de Java: permite asignar cualquier estado
    /// válido no nulo. El avance secuencial se controla con `avanzar_estado`.
    pub fn set_estado(&mut self, estado: EstadoTrabajo) {
        self.estado = estado;
    }

    /// Agrega un técnico al trabajo.
    ///
    /// - Solo antes de iniciar el proceso (estado hasta `REGISTRADO`).
    /// - Solo trabajadores con función `TECNICO`.
    /// - Sin duplicados y con un máximo de tres técnicos.
    pub fn agregar_tecnico(&mut self, tecnico: &Trabajador) -> Result<(), ErrorDominio> {
        if self.estado.ordinal() > EstadoTrabajo::REGISTRADO.ordinal() {
            return Err(ErrorDominio::estado_invalido(
                "Los técnicos deben asignarse antes de iniciar el proceso.",
            ));
        }
        if tecnico.funcion() != FuncionTrabajador::TECNICO {
            return Err(ErrorDominio::validacion(
                "Solo se pueden asignar trabajadores con función de técnico.",
            ));
        }
        if self.tecnicos.iter().any(|t| t.id() == tecnico.id()) {
            return Err(ErrorDominio::validacion(
                "El técnico ya está asignado a este trabajo.",
            ));
        }
        if self.tecnicos.len() >= Self::MAX_TECNICOS {
            return Err(ErrorDominio::estado_invalido(
                "Un trabajo no puede tener más de tres técnicos.",
            ));
        }
        self.tecnicos.push(tecnico.clone());
        Ok(())
    }

    /// Quita un técnico del trabajo.
    ///
    /// Solo se permite antes de iniciar el proceso (estado hasta `REGISTRADO`).
    pub fn quitar_tecnico(&mut self, tecnico: &Trabajador) -> Result<(), ErrorDominio> {
        if self.estado.ordinal() > EstadoTrabajo::REGISTRADO.ordinal() {
            return Err(ErrorDominio::estado_invalido(
                "Los técnicos solo pueden modificarse antes de iniciar el proceso.",
            ));
        }
        if let Some(posicion) = self.tecnicos.iter().position(|t| t.id() == tecnico.id()) {
            self.tecnicos.remove(posicion);
            return Ok(());
        }
        Err(ErrorDominio::validacion(
            "El técnico no está asignado a este trabajo.",
        ))
    }

    /// Agrega una actividad al trabajo.
    ///
    /// Solo se permite mientras el trabajo está en estado `EN_PROCESO`.
    #[allow(dead_code)]
    pub fn agregar_actividad(&mut self, actividad: ActividadTrabajo) -> Result<(), ErrorDominio> {
        if self.estado != EstadoTrabajo::EN_PROCESO {
            return Err(ErrorDominio::estado_invalido(
                "Las actividades solo pueden agregarse mientras el trabajo está en proceso.",
            ));
        }
        self.actividades.push(actividad);
        Ok(())
    }

    /// Avanza el trabajo al siguiente estado de la secuencia.
    ///
    /// - La transición debe ser exactamente al estado siguiente.
    /// - La fecha no puede ser anterior al último evento registrado.
    /// - `EN_PROCESO` exige al menos un técnico.
    /// - `TERMINADO` exige todas las actividades finalizadas.
    /// - `EN_DESPACHO` y `ENTREGADO` exigen responsable de traslado.
    /// - Registra un evento en el historial.
    pub fn avanzar_estado(
        &mut self,
        nuevo_estado: EstadoTrabajo,
        fecha: NaiveDateTime,
        responsable_traslado: Option<&ResponsableRetiro>,
    ) -> Result<(), ErrorDominio> {
        if Some(nuevo_estado) != self.estado.siguiente() {
            return Err(ErrorDominio::estado_invalido(
                "La transición solicitada no corresponde al siguiente estado.",
            ));
        }

        let fecha_anterior = self.obtener_ultima_fecha().unwrap_or(self.fecha_retiro);
        if fecha < fecha_anterior {
            return Err(ErrorDominio::validacion(
                "La fecha no puede ser anterior al último evento registrado.",
            ));
        }

        match nuevo_estado {
            EstadoTrabajo::RECIBIDO => {
                self.fecha_recepcion = Some(fecha);
            }
            EstadoTrabajo::EN_PROCESO => {
                if self.tecnicos.is_empty() {
                    return Err(ErrorDominio::estado_invalido(
                        "Debe asignarse al menos un técnico antes de iniciar.",
                    ));
                }
            }
            EstadoTrabajo::TERMINADO => {
                if self.actividades.iter().any(|a| !a.esta_finalizada()) {
                    return Err(ErrorDominio::estado_invalido(
                        "No pueden quedar actividades sin finalizar.",
                    ));
                }
                self.fecha_termino = Some(fecha);
            }
            EstadoTrabajo::EN_DESPACHO => {
                if responsable_traslado.is_none() {
                    return Err(ErrorDominio::validacion(
                        "Debe indicarse quién despacha el trabajo.",
                    ));
                }
                self.fecha_despacho = Some(fecha);
            }
            EstadoTrabajo::ENTREGADO => {
                if responsable_traslado.is_none() {
                    return Err(ErrorDominio::validacion(
                        "Debe indicarse quién entrega el trabajo.",
                    ));
                }
                self.fecha_entrega = Some(fecha);
            }
            _ => {}
        }

        self.estado = nuevo_estado;
        self.registrar_evento(&format!("Estado actualizado a {nuevo_estado}."), fecha)?;
        Ok(())
    }

    /// Fecha del último evento registrado en el historial.
    pub fn obtener_ultima_fecha(&self) -> Option<NaiveDateTime> {
        self.historial.last().map(EventoTrabajo::fecha)
    }

    /// Registra un evento cronológico en el historial.
    pub fn registrar_evento(
        &mut self,
        descripcion: &str,
        fecha: NaiveDateTime,
    ) -> Result<(), ErrorDominio> {
        let evento = EventoTrabajo::new(descripcion, fecha)?;
        self.historial.push(evento);
        Ok(())
    }
}

/// Trabajo dental concreto del laboratorio.
///
/// Traduce la jerarquía Java `TrabajoDental` / `ProtesisFija` / `ProtesisRemovible`
/// a una enumeración con dos variantes tipadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrabajoDental {
    /// Prótesis fija.
    Fija(ProtesisFija),
    /// Prótesis removible.
    Removible(ProtesisRemovible),
}

impl TrabajoDental {
    /// Devuelve la parte común del trabajo.
    pub fn base(&self) -> &TrabajoBase {
        match self {
            Self::Fija(fija) => fija.base(),
            Self::Removible(removible) => removible.base(),
        }
    }

    /// Devuelve la parte común del trabajo de forma mutable.
    pub fn base_mut(&mut self) -> &mut TrabajoBase {
        match self {
            Self::Fija(fija) => fija.base_mut(),
            Self::Removible(removible) => removible.base_mut(),
        }
    }

    /// Devuelve la prótesis fija si corresponde.
    pub fn como_fija(&self) -> Option<&ProtesisFija> {
        match self {
            Self::Fija(fija) => Some(fija),
            Self::Removible(_) => None,
        }
    }

    /// Devuelve la prótesis removible si corresponde.
    pub fn como_removible(&self) -> Option<&ProtesisRemovible> {
        match self {
            Self::Removible(removible) => Some(removible),
            Self::Fija(_) => None,
        }
    }

    /// Indica si el trabajo es una prótesis fija.
    pub fn es_fija(&self) -> bool {
        matches!(self, Self::Fija(_))
    }

    /// Indica si el trabajo es una prótesis removible.
    pub fn es_removible(&self) -> bool {
        matches!(self, Self::Removible(_))
    }

    /// Nombre del tipo de trabajo mostrado al usuario.
    pub fn tipo(&self) -> &'static str {
        match self {
            Self::Fija(fija) => fija.tipo(),
            Self::Removible(removible) => removible.tipo(),
        }
    }

    /// Código de tipo usado en la base de datos (`FIJA` o `REMOVIBLE`).
    pub fn tipo_codigo(&self) -> &'static str {
        match self {
            Self::Fija(_) => "FIJA",
            Self::Removible(_) => "REMOVIBLE",
        }
    }

    /// Cantidad de unidades o piezas según el tipo de prótesis.
    pub fn cantidad(&self) -> i32 {
        match self {
            Self::Fija(fija) => fija.cantidad(),
            Self::Removible(removible) => removible.cantidad(),
        }
    }

    /// Valor unitario del material o de la estructura.
    pub fn valor_unitario(&self) -> rust_decimal::Decimal {
        match self {
            Self::Fija(fija) => fija.valor_unitario(),
            Self::Removible(removible) => removible.valor_unitario(),
        }
    }

    /// Calcula el precio total del trabajo según su tipo de prótesis.
    pub fn calcular_precio(&self) -> rust_decimal::Decimal {
        match self {
            Self::Fija(fija) => fija.calcular_precio(),
            Self::Removible(removible) => removible.calcular_precio(),
        }
    }

    /// Identificador del trabajo en la base de datos.
    pub fn id(&self) -> i32 {
        self.base().id()
    }

    /// Código único del trabajo.
    pub fn codigo(&self) -> &str {
        self.base().codigo()
    }

    /// Paciente del trabajo.
    pub fn paciente(&self) -> &Paciente {
        self.base().paciente()
    }

    /// Dentista del trabajo.
    pub fn dentista(&self) -> &Dentista {
        self.base().dentista()
    }

    /// Clínica solicitante del trabajo.
    pub fn clinica(&self) -> &ClinicaDental {
        self.base().clinica()
    }

    /// Descripción del trabajo.
    pub fn descripcion(&self) -> &str {
        self.base().descripcion()
    }

    /// Indicaciones especiales, si existen.
    pub fn indicaciones_especiales(&self) -> Option<&str> {
        self.base().indicaciones_especiales()
    }

    /// Fecha y hora de retiro.
    pub fn fecha_retiro(&self) -> NaiveDateTime {
        self.base().fecha_retiro()
    }

    /// Responsable del retiro.
    pub fn responsable_retiro(&self) -> &ResponsableRetiro {
        self.base().responsable_retiro()
    }

    /// Estado operacional actual.
    pub fn estado(&self) -> EstadoTrabajo {
        self.base().estado()
    }

    /// Fecha de término, si corresponde.
    pub fn fecha_termino(&self) -> Option<NaiveDateTime> {
        self.base().fecha_termino()
    }

    /// Fecha de entrega, si corresponde.
    pub fn fecha_entrega(&self) -> Option<NaiveDateTime> {
        self.base().fecha_entrega()
    }

    /// Fecha de despacho, si corresponde.
    pub fn fecha_despacho(&self) -> Option<NaiveDateTime> {
        self.base().fecha_despacho()
    }

    /// Fecha de recepción, si corresponde.
    pub fn fecha_recepcion(&self) -> Option<NaiveDateTime> {
        self.base().fecha_recepcion()
    }

    /// Técnicos asignados.
    pub fn tecnicos(&self) -> &[Trabajador] {
        self.base().tecnicos()
    }

    /// Historial de eventos.
    pub fn historial(&self) -> &[EventoTrabajo] {
        self.base().historial()
    }

    /// Actividades registradas.
    pub fn actividades(&self) -> &[ActividadTrabajo] {
        self.base().actividades()
    }

    /// Asigna el identificador de base de datos.
    pub fn set_id(&mut self, id: i32) -> Result<(), ErrorDominio> {
        self.base_mut().set_id(id)
    }

    /// Cambia el estado del trabajo.
    pub fn set_estado(&mut self, estado: EstadoTrabajo) {
        self.base_mut().set_estado(estado);
    }

    /// Agrega un técnico al trabajo.
    pub fn agregar_tecnico(&mut self, tecnico: &Trabajador) -> Result<(), ErrorDominio> {
        self.base_mut().agregar_tecnico(tecnico)
    }

    /// Quita un técnico del trabajo.
    pub fn quitar_tecnico(&mut self, tecnico: &Trabajador) -> Result<(), ErrorDominio> {
        self.base_mut().quitar_tecnico(tecnico)
    }

    /// Agrega una actividad al trabajo.
    #[allow(dead_code)]
    pub fn agregar_actividad(&mut self, actividad: ActividadTrabajo) -> Result<(), ErrorDominio> {
        self.base_mut().agregar_actividad(actividad)
    }

    /// Avanza el trabajo al siguiente estado de la secuencia.
    pub fn avanzar_estado(
        &mut self,
        nuevo_estado: EstadoTrabajo,
        fecha: NaiveDateTime,
        responsable_traslado: Option<&ResponsableRetiro>,
    ) -> Result<(), ErrorDominio> {
        self.base_mut()
            .avanzar_estado(nuevo_estado, fecha, responsable_traslado)
    }
}

impl From<ProtesisFija> for TrabajoDental {
    fn from(trabajo: ProtesisFija) -> Self {
        Self::Fija(trabajo)
    }
}

impl From<ProtesisRemovible> for TrabajoDental {
    fn from(trabajo: ProtesisRemovible) -> Self {
        Self::Removible(trabajo)
    }
}
