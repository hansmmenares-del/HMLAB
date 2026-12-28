//! CRUD HTTP de dentistas.

use std::sync::Arc;

use axum::extract::{Extension, Form, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{json, Value};

use super::auth::SesionActual;
use super::concurrency::huella_dentista;
use super::forms::{parsear_i32, siguiente_id, valor_opcional, FormDentista, FormVersion};
use super::{bloqueante, csrf_invalido, mensaje_error, redirigir, render, AppState};
use crate::dao::PersistenciaError;
use crate::model::Dentista;
use crate::repository::{LaboratorioRepository, LaboratorioRepositoryImpl};

fn formulario_desde_dentista(dentista: &Dentista, clinica: Option<(i32, String)>) -> FormDentista {
    FormDentista {
        rut: dentista.receptor.rut.clone(),
        razon: dentista.receptor.razon.clone(),
        giro: dentista.receptor.giro.clone(),
        direccion: dentista.receptor.direccion.clone(),
        comuna: dentista.receptor.comuna.clone(),
        ciudad: dentista.receptor.ciudad.clone(),
        correo: dentista.receptor.correo.clone(),

        id: dentista.id().to_string(),
        clinica_id: clinica
            .as_ref()
            .map(|(id, _)| id.to_string())
            .unwrap_or_default(),
        clinica_nombre: clinica.map(|(_, nombre)| nombre).unwrap_or_default(),
        nombre_completo: dentista.nombre_completo().to_string(),
        telefono: dentista.telefono().unwrap_or("").to_string(),
        _csrf: String::new(),
        version: huella_dentista(dentista),
    }
}

fn render_formulario(
    estado: &AppState,
    sesion: &SesionActual,
    formulario: &FormDentista,
    es_edicion: bool,
    clinicas: &[Value],
    error: Option<String>,
    estado_http: StatusCode,
) -> Response {
    render::renderizar_estado(
        estado,
        "dentista_form.html",
        json!({
            "titulo": if es_edicion { "Editar dentista" } else { "Nuevo dentista" },
            "nav": "dentistas",
            "usuario": sesion.usuario,
            "csrf": sesion.csrf,
            "flash": estado.tomar_flash(&sesion.token),
            "form": formulario,
            "es_edicion": es_edicion,
            "clinicas": clinicas,
            "error": error,
        }),
        estado_http,
    )
}

async fn cargar_clinicas() -> Result<Vec<Value>, PersistenciaError> {
    bloqueante(|| -> Result<Vec<Value>, PersistenciaError> {
        let clinicas = LaboratorioRepositoryImpl::new().obtener_clinicas()?;
        Ok(clinicas
            .iter()
            .map(|clinica| {
                json!({
                    "id": clinica.id().to_string(),
                    "razon_social": clinica.razon_social(),
                })
            })
            .collect())
    })
    .await
}

fn buscar_clinica_de_dentista(
    clinicas: &[crate::model::ClinicaDental],
    dentista_id: i32,
) -> Option<(i32, String)> {
    clinicas.iter().find_map(|clinica| {
        if clinica
            .dentistas()
            .iter()
            .any(|dentista| dentista.id() == dentista_id)
        {
            Some((clinica.id(), clinica.razon_social().to_string()))
        } else {
            None
        }
    })
}

pub async fn listar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<Vec<Value>, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let clinicas = repositorio.obtener_clinicas()?;
        let mut filas = Vec::new();
        for clinica in &clinicas {
            let dentistas = repositorio.obtener_dentistas_por_clinica(clinica.id())?;
            for dentista in &dentistas {
                filas.push(json!({
                    "id": dentista.id(),
                    "nombre_completo": dentista.nombre_completo(),
                    "telefono": dentista.telefono().unwrap_or(""),
                    "clinica_id": clinica.id(),
                    "clinica_nombre": clinica.razon_social(),
                    "huella": huella_dentista(dentista),
                }));
            }
        }
        Ok(filas)
    })
    .await;

    match resultado {
        Ok(dentistas) => render::renderizar(
            &estado,
            "dentistas_lista.html",
            json!({
                "titulo": "Dentistas",
                "nav": "dentistas",
                "usuario": sesion.usuario,
                "csrf": sesion.csrf,
                "flash": estado.tomar_flash(&sesion.token),
                "dentistas": dentistas,
            }),
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar los dentistas",
            &mensaje_error(&error),
        ),
    }
}

pub async fn nuevo(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| -> Result<i32, PersistenciaError> {
        let repositorio = LaboratorioRepositoryImpl::new();
        let dentistas = repositorio.obtener_dentistas()?;
        Ok(siguiente_id(dentistas.iter().map(|dentista| dentista.id())))
    })
    .await;

    let id = match resultado {
        Ok(id) => id,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al preparar el formulario",
                &mensaje_error(&error),
            )
        }
    };
    let clinicas = match cargar_clinicas().await {
        Ok(clinicas) => clinicas,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al cargar las clínicas",
                &mensaje_error(&error),
            )
        }
    };

    let formulario = FormDentista {
        id: id.to_string(),
        ..FormDentista::default()
    };
    render_formulario(
        &estado,
        &sesion,
        &formulario,
        false,
        &clinicas,
        None,
        StatusCode::OK,
    )
}

pub async fn crear(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Form(formulario): Form<FormDentista>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let datos = formulario.clone();
    let resultado = bloqueante(move || -> Result<(), PersistenciaError> {
        let id = parsear_i32(&datos.id, "El ID del dentista debe ser un número entero.")?;
        let clinica_id = parsear_i32(
            &datos.clinica_id,
            "Seleccione una clínica válida para el dentista.",
        )?;
        let mut dentista =
            Dentista::new(id, &datos.nombre_completo, valor_opcional(&datos.telefono))?;
        let repositorio = LaboratorioRepositoryImpl::new();
        if repositorio.obtener_clinica_por_id(clinica_id)?.is_none() {
            return Err(PersistenciaError::no_encontrado(
                "No se encontró la clínica seleccionada.",
            ));
        }
        dentista.receptor = receptor(&datos)?;
        repositorio.insertar_dentista(&dentista, clinica_id)?;
        Ok(())
    })
    .await;

    match resultado {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "exito",
            "Dentista creado correctamente.",
        ),
        Err(error) => {
            let clinicas = cargar_clinicas().await.unwrap_or_default();
            render_formulario(
                &estado,
                &sesion,
                &formulario,
                false,
                &clinicas,
                Some(mensaje_error(&error)),
                StatusCode::OK,
            )
        }
    }
}

pub async fn editar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
) -> Response {
    let resultado = bloqueante(
        move || -> Result<Option<(Dentista, Option<(i32, String)>)>, PersistenciaError> {
            let repositorio = LaboratorioRepositoryImpl::new();
            let Some(dentista) = repositorio.obtener_dentista_por_id(id)? else {
                return Ok(None);
            };
            let clinicas = repositorio.obtener_clinicas()?;
            let clinica = buscar_clinica_de_dentista(&clinicas, id);
            Ok(Some((dentista, clinica)))
        },
    )
    .await;

    match resultado {
        Ok(Some((dentista, clinica))) => {
            let formulario = formulario_desde_dentista(&dentista, clinica);
            render_formulario(
                &estado,
                &sesion,
                &formulario,
                true,
                &[],
                None,
                StatusCode::OK,
            )
        }
        Ok(None) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Dentista no encontrado",
            "No existe un dentista con el identificador indicado.",
        ),
        Err(error) => render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error al cargar el dentista",
            &mensaje_error(&error),
        ),
    }
}

pub async fn actualizar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormDentista>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual = match bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_dentista_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return render::pagina_error(
                &estado,
                Some(&sesion.usuario),
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error al consultar el dentista",
                &mensaje_error(&error),
            )
        }
    };
    let Some(mut dentista) = actual else {
        return render::pagina_error(
            &estado,
            Some(&sesion.usuario),
            StatusCode::NOT_FOUND,
            "Dentista no encontrado",
            "El dentista que desea actualizar ya no existe.",
        );
    };

    if formulario.version != huella_dentista(&dentista) {
        let mut actualizado = formulario_desde_dentista(&dentista, None);
        actualizado.clinica_nombre = formulario.clinica_nombre.clone();
        return render_formulario(
            &estado,
            &sesion,
            &actualizado,
            true,
            &[],
            Some(
                "El dentista fue modificado por otro usuario. Revise los datos actuales y vuelva a intentar."
                    .to_string(),
            ),
            StatusCode::CONFLICT,
        );
    }

    if let Err(error) = dentista.set_nombre_completo(&formulario.nombre_completo) {
        return render_formulario(
            &estado,
            &sesion,
            &formulario,
            true,
            &[],
            Some(error.mensaje().to_string()),
            StatusCode::OK,
        );
    }
    dentista.receptor = match receptor(&formulario) {
        Ok(r) => r,
        Err(error) => {
            return render_formulario(
                &estado,
                &sesion,
                &formulario,
                true,
                &[],
                Some(error.mensaje().to_string()),
                StatusCode::BAD_REQUEST,
            )
        }
    };
    dentista.set_telefono(valor_opcional(&formulario.telefono));

    match bloqueante(move || LaboratorioRepositoryImpl::new().actualizar_dentista(&dentista)).await
    {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "exito",
            "Dentista actualizado correctamente.",
        ),
        Err(error) => render_formulario(
            &estado,
            &sesion,
            &formulario,
            true,
            &[],
            Some(mensaje_error(&error)),
            StatusCode::OK,
        ),
    }
}

pub async fn eliminar(
    State(estado): State<Arc<AppState>>,
    Extension(sesion): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(formulario): Form<FormVersion>,
) -> Response {
    if !estado.verificar_csrf(&sesion, &formulario._csrf) {
        return csrf_invalido(&estado, Some(&sesion.usuario));
    }
    let _escritura = estado.escritura.lock().await;

    let actual = match bloqueante(move || {
        LaboratorioRepositoryImpl::new().obtener_dentista_por_id(id)
    })
    .await
    {
        Ok(actual) => actual,
        Err(error) => {
            return redirigir(
                &estado,
                &sesion,
                "/dentistas",
                "error",
                mensaje_error(&error),
            )
        }
    };
    let Some(dentista) = actual else {
        return redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "error",
            "El dentista ya no existe.",
        );
    };
    if formulario.version != huella_dentista(&dentista) {
        return redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "error",
            "El dentista fue modificado por otro usuario. Revise la lista antes de eliminarlo.",
        );
    }

    match bloqueante(move || LaboratorioRepositoryImpl::new().eliminar_dentista(id)).await {
        Ok(()) => redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "exito",
            "Dentista eliminado correctamente.",
        ),
        Err(error) => redirigir(
            &estado,
            &sesion,
            "/dentistas",
            "error",
            format!("No se pudo eliminar el dentista: {}", mensaje_error(&error)),
        ),
    }
}

fn receptor(f: &FormDentista) -> Result<crate::model::dentista::Receptor, PersistenciaError> {
    let rut = f.rut.trim().replace('.', "").to_uppercase();
    let valido = f
        .correo
        .trim()
        .split_once('@')
        .is_some_and(|(user, domain)| {
            !user.is_empty() && domain.contains('.') && !domain.contains('@')
        });
    if !crate::model::dentista::rut_valido(&rut)
        || !valido
        || f.correo.trim().contains(char::is_whitespace)
        || [
            &f.rut,
            &f.razon,
            &f.giro,
            &f.direccion,
            &f.comuna,
            &f.ciudad,
            &f.correo,
        ]
        .iter()
        .any(|v| v.trim().is_empty() || v.len() > 255)
    {
        return Err(crate::model::ErrorDominio::validacion(
            "Complete los datos fiscales y verifique el RUT con dígito verificador.",
        )
        .into());
    }
    Ok(crate::model::dentista::Receptor {
        rut,
        razon: f.razon.trim().to_owned(),
        giro: f.giro.trim().to_owned(),
        direccion: f.direccion.trim().to_owned(),
        comuna: f.comuna.trim().to_owned(),
        ciudad: f.ciudad.trim().to_owned(),
        correo: f.correo.trim().to_owned(),
    })
}
