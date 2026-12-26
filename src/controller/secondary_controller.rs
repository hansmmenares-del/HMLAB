//! Controlador del formulario de creación y edición de trabajos dentales.

use chrono::{Local, NaiveDate, NaiveTime};
use rust_decimal::Decimal;

use crate::controller::{error_campos_numericos, error_validacion};
use crate::dao::PersistenciaError;
use crate::model::constants::{
    EstadoTrabajo, FuncionTrabajador, TipoEstructura, TipoMaterial,
};
use crate::model::{
    ClinicaDental, Dentista, Paciente, ProtesisFija, ProtesisRemovible, ResponsableRetiro,
    ResponsableTraslado, Trabajador, TrabajoDental, TransportistaExterno,
};
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

/// Datos del formulario de un trabajo dental.
///
/// Representa los campos de texto del formulario JavaFX (`secondary.fxml`)
/// sin depender de JavaFX. La conversión de textos a tipos se realiza al
/// registrar, conservando la validación del controlador original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatosFormularioTrabajo {
    /// Tipo de prótesis: `Prótesis fija` o `Prótesis removible`.
    pub tipo: Option<String>,
    /// Código del trabajo (`LAB-000001`).
    pub codigo: String,
    /// Fecha de retiro desde la clínica.
    pub fecha_retiro: Option<NaiveDate>,
    /// Hora de retiro con formato `HH:mm`. Vacío usa 09:00.
    pub hora_retiro: String,
    /// Descripción del trabajo.
    pub descripcion: String,
    /// Indicaciones especiales.
    pub indicaciones: String,
    /// ID del paciente.
    pub id_paciente: String,
    /// Identificador del paciente en la clínica.
    pub identificador_paciente: String,
    /// Nombre completo del paciente.
    pub nombre_paciente: String,
    /// ID de la clínica.
    pub id_clinica: String,
    /// Razón social de la clínica.
    pub nombre_clinica: String,
    /// Dirección de la clínica.
    pub direccion_clinica: String,
    /// Comuna de la clínica.
    pub comuna_clinica: String,
    /// ID del dentista.
    pub id_dentista: String,
    /// Nombre completo del dentista.
    pub nombre_dentista: String,
    /// Tipo de responsable del retiro: `TRABAJADOR` o `EXTERNO`.
    pub tipo_responsable: Option<String>,
    /// ID del trabajador responsable (solo tipo `TRABAJADOR`).
    pub id_trabajador: String,
    /// Nombre del responsable o del transportista externo.
    pub responsable: String,
    /// Teléfono del transportista externo (solo tipo `EXTERNO`).
    pub telefono_responsable: String,
    /// Material de la prótesis fija.
    pub material: Option<String>,
    /// Cantidad de unidades de la prótesis fija.
    pub cantidad_fija: String,
    /// Valor unitario de la prótesis fija.
    pub valor_fija: String,
    /// Estructura de la prótesis removible.
    pub estructura: Option<String>,
    /// Cantidad de piezas de la prótesis removible.
    pub cantidad_removible: String,
    /// Valor unitario de la prótesis removible.
    pub valor_removible: String,
    /// Estado operacional del trabajo.
    pub estado_trabajo: Option<EstadoTrabajo>,
}

impl DatosFormularioTrabajo {
    /// Crea un formulario con los valores iniciales del formulario JavaFX:
    /// fecha de hoy, hora 09:00 y estado `RETIRADO`.
    pub fn nuevo() -> Self {
        Self {
            tipo: None,
            codigo: String::new(),
            fecha_retiro: Some(Local::now().date_naive()),
            hora_retiro: "09:00".to_string(),
            descripcion: String::new(),
            indicaciones: String::new(),
            id_paciente: String::new(),
            identificador_paciente: String::new(),
            nombre_paciente: String::new(),
            id_clinica: String::new(),
            nombre_clinica: String::new(),
            direccion_clinica: String::new(),
            comuna_clinica: String::new(),
            id_dentista: String::new(),
            nombre_dentista: String::new(),
            tipo_responsable: None,
            id_trabajador: String::new(),
            responsable: String::new(),
            telefono_responsable: String::new(),
            material: None,
            cantidad_fija: String::new(),
            valor_fija: String::new(),
            estructura: None,
            cantidad_removible: String::new(),
            valor_removible: String::new(),
            estado_trabajo: Some(EstadoTrabajo::RETIRADO),
        }
    }
}

impl Default for DatosFormularioTrabajo {
    fn default() -> Self {
        Self::nuevo()
    }
}

/// Controlador del formulario de trabajo dental (nuevo o edición).
///
/// Traduce `SecondaryController.java`.
pub struct SecondaryController {
    repository: Box<dyn LaboratorioRepository>,
    trabajo_editar: Option<(i32, String)>,
    titulo: String,
    subtitulo: String,
    texto_boton_guardar: String,
    mensaje: String,
}

impl SecondaryController {
    /// Tipos de prótesis que ofrece el formulario.
    pub const TIPOS_PROTESIS: [&'static str; 2] = ["Prótesis fija", "Prótesis removible"];
    /// Tipos de responsable del retiro.
    pub const TIPOS_RESPONSABLE: [&'static str; 2] = ["TRABAJADOR", "EXTERNO"];

    /// Crea el controlador con el repositorio MariaDB por defecto.
    pub fn new() -> Self {
        Self::con_repositorio(Box::new(LaboratorioRepositoryImpl::new()))
    }

    /// Crea el controlador con un repositorio inyectado.
    pub fn con_repositorio(repository: Box<dyn LaboratorioRepository>) -> Self {
        Self {
            repository,
            trabajo_editar: None,
            titulo: "Nuevo trabajo dental".to_string(),
            subtitulo: String::new(),
            texto_boton_guardar: "Guardar".to_string(),
            mensaje: String::new(),
        }
    }

    /// Materiales disponibles para prótesis fija.
    pub fn materiales() -> Vec<&'static str> {
        TipoMaterial::TODOS.iter().map(|m| m.nombre()).collect()
    }

    /// Estructuras disponibles para prótesis removible.
    pub fn estructuras() -> Vec<&'static str> {
        TipoEstructura::TODAS.iter().map(|e| e.nombre()).collect()
    }

    /// Mensaje de estado o error del formulario.
    pub fn mensaje(&self) -> &str {
        &self.mensaje
    }

    /// Título del formulario.
    pub fn titulo(&self) -> &str {
        &self.titulo
    }

    /// Subtítulo del formulario (ID y código en edición).
    pub fn subtitulo(&self) -> &str {
        &self.subtitulo
    }

    /// Texto del botón principal (`Guardar` o `Actualizar`).
    pub fn texto_boton_guardar(&self) -> &str {
        &self.texto_boton_guardar
    }

    /// ID del trabajo en edición, si corresponde.
    pub fn trabajo_editar_id(&self) -> Option<i32> {
        self.trabajo_editar.as_ref().map(|(id, _)| *id)
    }

    /// Carga un trabajo existente en los datos del formulario para editarlo.
    ///
    /// Traduce `cargarTrabajo` de Java.
    pub fn cargar_trabajo(
        &mut self,
        trabajo: &TrabajoDental,
    ) -> Result<DatosFormularioTrabajo, PersistenciaError> {
        self.trabajo_editar = Some((trabajo.id(), trabajo.codigo().to_string()));
        self.titulo = "Editar trabajo dental".to_string();
        self.subtitulo = format!("ID BD: {} · {}", trabajo.id(), trabajo.codigo());
        self.texto_boton_guardar = "Actualizar".to_string();

        let mut datos = DatosFormularioTrabajo::nuevo();
        datos.codigo = trabajo.codigo().to_string();
        datos.estado_trabajo = Some(trabajo.estado());
        datos.fecha_retiro = Some(trabajo.fecha_retiro().date());
        datos.hora_retiro = trabajo.fecha_retiro().time().format("%H:%M").to_string();
        datos.descripcion = trabajo.descripcion().to_string();
        datos.indicaciones = trabajo
            .indicaciones_especiales()
            .unwrap_or_default()
            .to_string();

        datos.id_paciente = trabajo.paciente().id().to_string();
        datos.identificador_paciente = trabajo.paciente().identificador_clinica().to_string();
        datos.nombre_paciente = trabajo.paciente().nombre_completo().to_string();

        datos.id_clinica = trabajo.clinica().id().to_string();
        datos.nombre_clinica = trabajo.clinica().razon_social().to_string();
        datos.direccion_clinica = trabajo.clinica().direccion().to_string();
        datos.comuna_clinica = trabajo.clinica().comuna().to_string();

        datos.id_dentista = trabajo.dentista().id().to_string();
        datos.nombre_dentista = trabajo.dentista().nombre_completo().to_string();

        let responsable = trabajo.responsable_retiro();
        let tipo_responsable = if responsable.es_trabajador() {
            "TRABAJADOR"
        } else if responsable.es_externo() {
            "EXTERNO"
        } else {
            ""
        };
        datos.tipo_responsable = Some(tipo_responsable.to_string());
        datos.responsable = ResponsableTraslado::nombre_completo(responsable).to_string();
        match responsable {
            ResponsableRetiro::Trabajador(trabajador) => {
                datos.id_trabajador = trabajador.id().to_string();
            }
            ResponsableRetiro::Externo(externo) => {
                datos.telefono_responsable = externo.telefono().unwrap_or_default().to_string();
            }
        }

        if let Some(fija) = trabajo.como_fija() {
            datos.tipo = Some("Prótesis fija".to_string());
            datos.material = Some(fija.material().nombre().to_string());
            datos.cantidad_fija = fija.cantidad().to_string();
            datos.valor_fija = fija.valor_unitario().to_string();
        } else if let Some(removible) = trabajo.como_removible() {
            datos.tipo = Some("Prótesis removible".to_string());
            datos.estructura = Some(removible.estructura().nombre().to_string());
            datos.cantidad_removible = removible.cantidad().to_string();
            datos.valor_removible = removible.valor_unitario().to_string();
        }

        Ok(datos)
    }

    /// Registra o actualiza el trabajo dental (traduce `onRegistrar`).
    ///
    /// Coordina pacientes, clínicas, dentistas, responsable de retiro y el
    /// trabajo con su prótesis exclusivamente a través del repositorio.
    pub fn on_registrar(
        &mut self,
        datos: &DatosFormularioTrabajo,
    ) -> Result<(), PersistenciaError> {
        let trabajo_editar_id = self.trabajo_editar_id();
        match Self::registrar_en_repositorio(
            self.repository.as_ref(),
            trabajo_editar_id,
            datos,
        ) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.mensaje = error.to_string();
                Err(error)
            }
        }
    }

    fn registrar_en_repositorio(
        repository: &dyn LaboratorioRepository,
        trabajo_editar_id: Option<i32>,
        datos: &DatosFormularioTrabajo,
    ) -> Result<(), PersistenciaError> {
        let tipo = match datos.tipo.as_deref() {
            Some("Prótesis fija") => true,
            Some("Prótesis removible") => false,
            _ => return Err(error_validacion("Seleccione el tipo de prótesis.")),
        };

        let codigo = datos.codigo.trim().to_string();

        let fecha = datos
            .fecha_retiro
            .ok_or_else(|| error_validacion("Seleccione la fecha de retiro."))?;

        let hora_texto = datos.hora_retiro.trim();
        let hora = if hora_texto.is_empty() {
            NaiveTime::from_hms_opt(9, 0, 0)
                .ok_or_else(|| error_validacion("La hora debe tener formato HH:mm (ejemplo 09:30)."))?
        } else {
            NaiveTime::parse_from_str(hora_texto, "%H:%M").map_err(|_| {
                error_validacion("La hora debe tener formato HH:mm (ejemplo 09:30).")
            })?
        };
        let fecha_retiro = fecha.and_time(hora);

        let descripcion = datos.descripcion.trim().to_string();
        let indicaciones_texto = datos.indicaciones.trim();
        let indicaciones = if indicaciones_texto.is_empty() {
            None
        } else {
            Some(indicaciones_texto)
        };

        // -------- PACIENTE --------
        let id_paciente = parsear_i32(&datos.id_paciente)?;
        let paciente = Paciente::new(
            id_paciente,
            datos.identificador_paciente.trim(),
            datos.nombre_paciente.trim(),
        )?;
        if repository.obtener_paciente_por_id(id_paciente)?.is_none() {
            repository.insertar_paciente(&paciente)?;
        } else {
            repository.actualizar_paciente(&paciente)?;
        }

        // -------- CLÍNICA --------
        let id_clinica = parsear_i32(&datos.id_clinica)?;
        let nombre_clinica = datos.nombre_clinica.trim().to_string();
        let direccion_clinica = if datos.direccion_clinica.trim().is_empty() {
            "Sin dirección".to_string()
        } else {
            datos.direccion_clinica.trim().to_string()
        };
        let comuna_clinica = if datos.comuna_clinica.trim().is_empty() {
            "Sin comuna".to_string()
        } else {
            datos.comuna_clinica.trim().to_string()
        };
        let mut clinica = match repository.obtener_clinica_por_id(id_clinica)? {
            Some(mut clinica) => {
                clinica.set_razon_social(&nombre_clinica)?;
                clinica.set_direccion(&direccion_clinica)?;
                clinica.set_comuna(&comuna_clinica)?;
                repository.actualizar_clinica(&clinica)?;
                clinica
            }
            None => {
                let clinica = ClinicaDental::new(
                    id_clinica,
                    &nombre_clinica,
                    &direccion_clinica,
                    &comuna_clinica,
                    None,
                )?;
                repository.insertar_clinica(&clinica)?;
                clinica
            }
        };

        // -------- DENTISTA --------
        let id_dentista = parsear_i32(&datos.id_dentista)?;
        let nombre_dentista = datos.nombre_dentista.trim().to_string();
        let mut dentista = match repository.obtener_dentista_por_id(id_dentista)? {
            Some(mut dentista) => {
                dentista.set_nombre_completo(&nombre_dentista)?;
                repository.actualizar_dentista(&dentista)?;
                dentista
            }
            None => {
                let dentista = Dentista::new(id_dentista, &nombre_dentista, None)?;
                repository.insertar_dentista(&dentista, id_clinica)?;
                dentista
            }
        };

        if let Some(existente) = clinica
            .dentistas()
            .iter()
            .find(|d| d.id() == dentista.id())
        {
            dentista = existente.clone();
        } else {
            clinica.agregar_dentista(dentista.clone())?;
        }

        // -------- RESPONSABLE DEL RETIRO --------
        let responsable = match datos.tipo_responsable.as_deref() {
            Some("TRABAJADOR") => {
                let id_trabajador = parsear_i32(&datos.id_trabajador)?;
                let trabajador = match repository.obtener_trabajador_por_id(id_trabajador)? {
                    Some(trabajador) => trabajador,
                    None => {
                        let trabajador = Trabajador::new(
                            id_trabajador,
                            datos.responsable.trim(),
                            FuncionTrabajador::TRANSPORTE,
                        )?;
                        repository.insertar_trabajador(&trabajador)?;
                        trabajador
                    }
                };
                ResponsableRetiro::Trabajador(trabajador)
            }
            Some("EXTERNO") => {
                let telefono_texto = datos.telefono_responsable.trim();
                let telefono = if telefono_texto.is_empty() {
                    None
                } else {
                    Some(telefono_texto)
                };
                let externo = TransportistaExterno::new(datos.responsable.trim(), telefono)?;
                ResponsableRetiro::Externo(externo)
            }
            _ => return Err(error_validacion("Seleccione el tipo de responsable del retiro.")),
        };

        // -------- TRABAJO Y PRÓTESIS --------
        let mut trabajo = if tipo {
            let material_texto = datos
                .material
                .as_deref()
                .ok_or_else(|| error_validacion("Seleccione el material de fabricación."))?;
            let material = TipoMaterial::desde_texto(material_texto)?;
            let cantidad = parsear_i32(&datos.cantidad_fija)?;
            let valor_unitario = parsear_decimal(&datos.valor_fija)?;
            TrabajoDental::Fija(ProtesisFija::new(
                &codigo,
                paciente,
                clinica,
                dentista,
                &descripcion,
                indicaciones,
                fecha_retiro,
                responsable,
                material,
                cantidad,
                valor_unitario,
            )?)
        } else {
            let estructura_texto = datos
                .estructura
                .as_deref()
                .ok_or_else(|| error_validacion("Seleccione el tipo de estructura."))?;
            let estructura = TipoEstructura::desde_texto(estructura_texto)?;
            let cantidad = parsear_i32(&datos.cantidad_removible)?;
            let valor_unitario = parsear_decimal(&datos.valor_removible)?;
            TrabajoDental::Removible(ProtesisRemovible::new(
                &codigo,
                paciente,
                clinica,
                dentista,
                &descripcion,
                indicaciones,
                fecha_retiro,
                responsable,
                estructura,
                cantidad,
                valor_unitario,
            )?)
        };

        if let Some(estado) = datos.estado_trabajo {
            trabajo.set_estado(estado);
        }

        match trabajo_editar_id {
            Some(id) => {
                trabajo.set_id(id)?;
                repository.actualizar_trabajo(&trabajo)?;
            }
            None => {
                repository.insertar_trabajo(&mut trabajo)?;
            }
        }

        Ok(())
    }

    /// Limpia el formulario (traduce `onLimpiar`). En edición conserva el código.
    pub fn on_limpiar(&mut self) -> DatosFormularioTrabajo {
        let mut datos = DatosFormularioTrabajo::nuevo();
        if let Some((_, codigo)) = &self.trabajo_editar {
            datos.codigo = codigo.clone();
        }
        self.mensaje = "Formulario limpiado.".to_string();
        datos
    }

}

impl Default for SecondaryController {
    fn default() -> Self {
        Self::new()
    }
}

fn parsear_i32(texto: &str) -> Result<i32, PersistenciaError> {
    texto
        .trim()
        .parse::<i32>()
        .map_err(|_| error_campos_numericos())
}

fn parsear_decimal(texto: &str) -> Result<Decimal, PersistenciaError> {
    texto
        .trim()
        .parse::<Decimal>()
        .map_err(|_| error_campos_numericos())
}
