//! Formularios HTTP y vistas JSON que consumen las plantillas.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::concurrency::huella_trabajo;
use crate::controller::{DatosFormularioTrabajo, SecondaryController};
use crate::dao::PersistenciaError;
use crate::model::constants::{EstadoTrabajo, FuncionTrabajador};
use crate::model::{ErrorDominio, ResponsableRetiro, Trabajador, TrabajoDental};
use crate::repository::LaboratorioRepository;

pub fn error_validacion(mensaje: impl Into<String>) -> PersistenciaError {
    PersistenciaError::Dominio(ErrorDominio::validacion(mensaje))
}

pub fn parsear_i32(texto: &str, mensaje: &str) -> Result<i32, PersistenciaError> {
    texto
        .trim()
        .parse::<i32>()
        .map_err(|_| error_validacion(mensaje))
}

pub fn valor_opcional(texto: &str) -> Option<&str> {
    let limpio = texto.trim();
    if limpio.is_empty() {
        None
    } else {
        Some(limpio)
    }
}

pub fn opcion_texto(texto: &str) -> Option<String> {
    valor_opcional(texto).map(str::to_string)
}

pub fn siguiente_id<I: IntoIterator<Item = i32>>(ids: I) -> i32 {
    ids.into_iter().max().unwrap_or(0).saturating_add(1)
}

// ---------------------------------------------------------------------------
// Formularios
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FormTrabajo {
    pub tipo: String,
    pub codigo: String,
    pub fecha_retiro: String,
    pub hora_retiro: String,
    pub descripcion: String,
    pub indicaciones: String,
    pub id_paciente: String,
    pub identificador_paciente: String,
    pub nombre_paciente: String,
    pub id_clinica: String,
    pub nombre_clinica: String,
    pub direccion_clinica: String,
    pub comuna_clinica: String,
    pub id_dentista: String,
    pub nombre_dentista: String,
    pub tipo_responsable: String,
    pub id_trabajador: String,
    pub responsable: String,
    pub telefono_responsable: String,
    pub material: String,
    pub cantidad_fija: String,
    pub valor_fija: String,
    pub estructura: String,
    pub cantidad_removible: String,
    pub valor_removible: String,
    pub estado_trabajo: String,
    pub _csrf: String,
    pub version: String,
}

impl FormTrabajo {
    pub fn desde_datos(datos: &DatosFormularioTrabajo) -> Self {
        Self {
            tipo: datos.tipo.clone().unwrap_or_default(),
            codigo: datos.codigo.clone(),
            fecha_retiro: datos
                .fecha_retiro
                .map(|fecha| fecha.format("%Y-%m-%d").to_string())
                .unwrap_or_default(),
            hora_retiro: datos.hora_retiro.clone(),
            descripcion: datos.descripcion.clone(),
            indicaciones: datos.indicaciones.clone(),
            id_paciente: datos.id_paciente.clone(),
            identificador_paciente: datos.identificador_paciente.clone(),
            nombre_paciente: datos.nombre_paciente.clone(),
            id_clinica: datos.id_clinica.clone(),
            nombre_clinica: datos.nombre_clinica.clone(),
            direccion_clinica: datos.direccion_clinica.clone(),
            comuna_clinica: datos.comuna_clinica.clone(),
            id_dentista: datos.id_dentista.clone(),
            nombre_dentista: datos.nombre_dentista.clone(),
            tipo_responsable: datos.tipo_responsable.clone().unwrap_or_default(),
            id_trabajador: datos.id_trabajador.clone(),
            responsable: datos.responsable.clone(),
            telefono_responsable: datos.telefono_responsable.clone(),
            material: datos.material.clone().unwrap_or_default(),
            cantidad_fija: datos.cantidad_fija.clone(),
            valor_fija: datos.valor_fija.clone(),
            estructura: datos.estructura.clone().unwrap_or_default(),
            cantidad_removible: datos.cantidad_removible.clone(),
            valor_removible: datos.valor_removible.clone(),
            estado_trabajo: datos
                .estado_trabajo
                .map(|estado| estado.nombre().to_string())
                .unwrap_or_else(|| EstadoTrabajo::RETIRADO.nombre().to_string()),
            _csrf: String::new(),
            version: String::new(),
        }
    }

    pub fn a_datos(&self) -> Result<DatosFormularioTrabajo, PersistenciaError> {
        let fecha_retiro = if self.fecha_retiro.trim().is_empty() {
            None
        } else {
            Some(
                NaiveDate::parse_from_str(self.fecha_retiro.trim(), "%Y-%m-%d").map_err(|_| {
                    error_validacion("La fecha de retiro debe tener formato AAAA-MM-DD.")
                })?,
            )
        };
        let estado_trabajo = if self.estado_trabajo.trim().is_empty() {
            None
        } else {
            Some(EstadoTrabajo::desde_texto(self.estado_trabajo.trim())?)
        };
        Ok(DatosFormularioTrabajo {
            tipo: opcion_texto(&self.tipo),
            codigo: self.codigo.clone(),
            fecha_retiro,
            hora_retiro: self.hora_retiro.clone(),
            descripcion: self.descripcion.clone(),
            indicaciones: self.indicaciones.clone(),
            id_paciente: self.id_paciente.clone(),
            identificador_paciente: self.identificador_paciente.clone(),
            nombre_paciente: self.nombre_paciente.clone(),
            id_clinica: self.id_clinica.clone(),
            nombre_clinica: self.nombre_clinica.clone(),
            direccion_clinica: self.direccion_clinica.clone(),
            comuna_clinica: self.comuna_clinica.clone(),
            id_dentista: self.id_dentista.clone(),
            nombre_dentista: self.nombre_dentista.clone(),
            tipo_responsable: opcion_texto(&self.tipo_responsable),
            id_trabajador: self.id_trabajador.clone(),
            responsable: self.responsable.clone(),
            telefono_responsable: self.telefono_responsable.clone(),
            material: opcion_texto(&self.material),
            cantidad_fija: self.cantidad_fija.clone(),
            valor_fija: self.valor_fija.clone(),
            estructura: opcion_texto(&self.estructura),
            cantidad_removible: self.cantidad_removible.clone(),
            valor_removible: self.valor_removible.clone(),
            estado_trabajo,
        })
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FormClinica {
    pub id: String,
    pub razon_social: String,
    pub direccion: String,
    pub comuna: String,
    pub telefono: String,
    pub _csrf: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FormDentista {
    pub rut: String,
    pub razon: String,
    pub giro: String,
    pub direccion: String,
    pub comuna: String,
    pub ciudad: String,
    pub correo: String,

    pub id: String,
    pub clinica_id: String,
    pub clinica_nombre: String,
    pub nombre_completo: String,
    pub telefono: String,
    pub _csrf: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FormPaciente {
    pub id: String,
    pub identificador_clinica: String,
    pub nombre_completo: String,
    pub _csrf: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FormTrabajador {
    pub id: String,
    pub nombre_completo: String,
    pub funcion: String,
    pub _csrf: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FormVersion {
    pub _csrf: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FormAccionTecnico {
    pub _csrf: String,
    pub trabajador_id: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FormReemplazarTecnico {
    pub _csrf: String,
    pub tecnico_actual_id: String,
    pub nuevo_tecnico_id: String,
}

// ---------------------------------------------------------------------------
// Vistas para plantillas
// ---------------------------------------------------------------------------

pub fn tecnico_json(trabajador: &Trabajador) -> Value {
    json!({
        "id": trabajador.id(),
        "nombre": trabajador.nombre_completo(),
        "funcion": trabajador.funcion().nombre(),
    })
}

pub fn trabajo_resumen(trabajo: &TrabajoDental) -> Value {
    json!({
        "id": trabajo.id(),
        "codigo": trabajo.codigo(),
        "tipo": trabajo.tipo(),
        "tipo_codigo": trabajo.tipo_codigo(),
        "estado": trabajo.estado().nombre(),
        "paciente": trabajo.paciente().nombre_completo(),
        "clinica": trabajo.clinica().razon_social(),
        "dentista": trabajo.dentista().nombre_completo(),
        "fecha_retiro": trabajo.fecha_retiro().format("%Y-%m-%d %H:%M").to_string(),
        "precio": format!("${}", trabajo.calcular_precio()),
        "huella": huella_trabajo(trabajo),
    })
}

pub fn trabajo_detalle(trabajo: &TrabajoDental) -> Value {
    let responsable = match trabajo.responsable_retiro() {
        ResponsableRetiro::Trabajador(trabajador) => json!({
            "tipo": "TRABAJADOR",
            "id_trabajador": trabajador.id(),
            "nombre": trabajador.nombre_completo(),
            "telefono": "",
        }),
        ResponsableRetiro::Externo(externo) => json!({
            "tipo": "EXTERNO",
            "id_trabajador": null,
            "nombre": externo.nombre_completo(),
            "telefono": externo.telefono().unwrap_or(""),
        }),
    };

    let protesis = if let Some(fija) = trabajo.como_fija() {
        json!({
            "tipo_codigo": "FIJA",
            "material": fija.material().nombre(),
            "estructura": null,
            "cantidad": fija.cantidad_unidades(),
            "valor_unitario": fija.valor_unitario().to_string(),
            "estado": fija.estado().nombre(),
        })
    } else if let Some(removible) = trabajo.como_removible() {
        json!({
            "tipo_codigo": "REMOVIBLE",
            "material": null,
            "estructura": removible.estructura().nombre(),
            "cantidad": removible.cantidad_piezas(),
            "valor_unitario": removible.valor_unitario().to_string(),
            "estado": removible.estado().nombre(),
        })
    } else {
        json!({})
    };

    let historial: Vec<Value> = trabajo
        .historial()
        .iter()
        .map(|evento| {
            json!({
                "descripcion": evento.descripcion(),
                "fecha": evento.fecha().format("%Y-%m-%d %H:%M").to_string(),
            })
        })
        .collect();
    let actividades: Vec<Value> = trabajo
        .actividades()
        .iter()
        .map(|actividad| {
            json!({
                "tipo_proceso": actividad.tipo_proceso().nombre(),
                "descripcion": actividad.descripcion(),
                "fecha_inicio": actividad.fecha_inicio().format("%Y-%m-%d %H:%M").to_string(),
                "fecha_termino": actividad
                    .fecha_termino()
                    .map(|fecha| fecha.format("%Y-%m-%d %H:%M").to_string()),
                "responsable": actividad.responsable().map(|r| r.nombre_completo()),
                "finalizada": actividad.esta_finalizada(),
            })
        })
        .collect();

    let tecnicos: Vec<Value> = trabajo.tecnicos().iter().map(tecnico_json).collect();
    json!({
        "id": trabajo.id(),
        "codigo": trabajo.codigo(),
        "tipo": trabajo.tipo(),
        "tipo_codigo": trabajo.tipo_codigo(),
        "estado": trabajo.estado().nombre(),
        "siguiente": trabajo.estado().siguiente().map(|estado| estado.nombre()),
        "descripcion": trabajo.descripcion(),
        "indicaciones": trabajo.indicaciones_especiales().unwrap_or(""),
        "fecha_retiro": trabajo.fecha_retiro().format("%Y-%m-%d %H:%M").to_string(),
        "fecha_recepcion": trabajo.fecha_recepcion().map(|fecha| fecha.format("%Y-%m-%d %H:%M").to_string()),
        "fecha_termino": trabajo.fecha_termino().map(|fecha| fecha.format("%Y-%m-%d %H:%M").to_string()),
        "fecha_despacho": trabajo.fecha_despacho().map(|fecha| fecha.format("%Y-%m-%d %H:%M").to_string()),
        "fecha_entrega": trabajo.fecha_entrega().map(|fecha| fecha.format("%Y-%m-%d %H:%M").to_string()),
        "historial": historial,
        "actividades": actividades,
        "precio": format!("${}", trabajo.calcular_precio()),
        "paciente": {
            "id": trabajo.paciente().id(),
            "identificador": trabajo.paciente().identificador_clinica(),
            "nombre": trabajo.paciente().nombre_completo(),
        },
        "clinica": {
            "id": trabajo.clinica().id(),
            "razon_social": trabajo.clinica().razon_social(),
            "direccion": trabajo.clinica().direccion(),
            "comuna": trabajo.clinica().comuna(),
            "telefono": trabajo.clinica().telefono().unwrap_or(""),
        },
        "dentista": {
            "id": trabajo.dentista().id(),
            "nombre": trabajo.dentista().nombre_completo(),
            "telefono": trabajo.dentista().telefono().unwrap_or(""),
        },
        "responsable": responsable,
        "protesis": protesis,
        "tecnicos": tecnicos,
        "tecnicos_editables": trabajo.estado().ordinal() <= EstadoTrabajo::REGISTRADO.ordinal(),
        "huella": huella_trabajo(trabajo),
    })
}

pub fn opciones_formulario_trabajo() -> Value {
    json!({
        "tipos": SecondaryController::TIPOS_PROTESIS,
        "tipos_responsable": SecondaryController::TIPOS_RESPONSABLE,
        "materiales": SecondaryController::materiales(),
        "estructuras": SecondaryController::estructuras(),
        "estados": EstadoTrabajo::TODOS.iter().map(|e| e.nombre()).collect::<Vec<_>>(),
        "funciones": FuncionTrabajador::TODAS.iter().map(|f| f.nombre()).collect::<Vec<_>>(),
    })
}

/// Listas de IDs existentes para los campos `datalist` del formulario de trabajo.
pub fn sugerencias_formulario(
    repositorio: &dyn LaboratorioRepository,
) -> Result<Value, PersistenciaError> {
    let pacientes = repositorio.obtener_pacientes()?;
    let clinicas = repositorio.obtener_clinicas()?;
    let trabajadores = repositorio.obtener_trabajadores()?;

    let pacientes_json: Vec<Value> = pacientes
        .iter()
        .map(|paciente| {
            json!({
                "id": paciente.id(),
                "identificador": paciente.identificador_clinica(),
                "nombre": paciente.nombre_completo(),
            })
        })
        .collect();

    let mut clinicas_json = Vec::new();
    let mut dentistas_json = Vec::new();
    for clinica in &clinicas {
        clinicas_json.push(json!({
            "id": clinica.id(),
            "razon_social": clinica.razon_social(),
        }));
        for dentista in clinica.dentistas() {
            dentistas_json.push(json!({
                "id": dentista.id(),
                "nombre": dentista.nombre_completo(),
                "clinica_id": clinica.id(),
                "clinica_nombre": clinica.razon_social(),
            }));
        }
    }

    let trabajadores_json: Vec<Value> = trabajadores.iter().map(tecnico_json).collect();

    Ok(json!({
        "pacientes": pacientes_json,
        "clinicas": clinicas_json,
        "dentistas": dentistas_json,
        "trabajadores": trabajadores_json,
    }))
}
