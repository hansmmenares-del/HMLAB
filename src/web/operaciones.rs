use super::{auth::SesionActual, bloqueante, perfiles::db, render, AppState};
use crate::dao::PersistenciaError as Error;
use axum::{
    extract::{Extension, Form, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use mysql::prelude::Queryable;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

const INFORME: &str = include_str!("informe.sql");
fn pagina(e: &AppState, s: &SesionActual, plantilla: &str, mut datos: Value) -> Response {
    datos["usuario"] = json!(s.usuario);
    datos["csrf"] = json!(s.csrf);
    render::renderizar(e, plantilla, datos)
}
fn fallo(_: Error) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "No se pudo consultar MariaDB. Revise los datos y la migración.",
    )
        .into_response()
}
fn filas(datos: Vec<String>) -> Result<Vec<Value>, Error> {
    datos
        .iter()
        .map(|v| serde_json::from_str(v).map_err(|_| Error::base_datos("JSON inválido")))
        .collect()
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Filtro {
    q: String,
    tabla: String,
    entidad: String,
}
pub async fn buscar(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Query(f): Query<Filtro>,
) -> Response {
    let q = f.q.trim().to_owned();
    let entidad = f.entidad.trim().to_owned();
    let resultado = bloqueante(move || {
        if q.is_empty() {
            return Ok(vec![]);
        }
        let id = q.parse::<i32>().unwrap_or(-1);
        let mut c = db()?;
        let sql = match entidad.as_str() {
            "Dentistas" => "SELECT JSON_OBJECT(
                'Entidad','Dentista','ID',d.id,'Dentista',d.nombre_completo,'Teléfono',d.telefono,
                'ID clínica',d.clinica_id,'Clínica',c.razon_social,'Dirección clínica',c.direccion,
                'Pacientes',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',p.id,'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica))
                    FROM paciente p JOIN trabajo_dental t ON t.paciente_id=p.id WHERE t.dentista_id=d.id),JSON_ARRAY()),
                'Trabajos',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',t.id,'Trabajo',t.codigo,'Estado',t.estado))
                    FROM trabajo_dental t WHERE t.dentista_id=d.id),JSON_ARRAY()))
                FROM dentista d JOIN clinica c ON c.id=d.clinica_id
                WHERE d.id=? OR LOCATE(?,d.nombre_completo)>0",
            "Pacientes" => "SELECT JSON_OBJECT(
                'Entidad','Paciente','ID',p.id,'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica,
                'Trabajos',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',t.id,'Trabajo',t.codigo,'Estado',t.estado,
                    'Dentista',d.nombre_completo,'ID dentista',d.id,'Clínica',c.razon_social,'ID clínica',c.id))
                    FROM trabajo_dental t JOIN dentista d ON d.id=t.dentista_id JOIN clinica c ON c.id=t.clinica_id
                    WHERE t.paciente_id=p.id),JSON_ARRAY()))
                FROM paciente p
                WHERE p.id=? OR p.identificador_clinica=? OR LOCATE(?,p.nombre_completo)>0",
            "Clínicas" => "SELECT JSON_OBJECT(
                'Entidad','Clínica','ID',c.id,'Clínica',c.razon_social,'Dirección',c.direccion,'Comuna',c.comuna,'Teléfono',c.telefono,
                'Dentistas',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',d.id,'Dentista',d.nombre_completo,'Teléfono',d.telefono))
                    FROM dentista d WHERE d.clinica_id=c.id),JSON_ARRAY()),
                'Pacientes',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',p.id,'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica))
                    FROM paciente p JOIN trabajo_dental t ON t.paciente_id=p.id WHERE t.clinica_id=c.id),JSON_ARRAY()),
                'Trabajos',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',t.id,'Trabajo',t.codigo,'Estado',t.estado))
                    FROM trabajo_dental t WHERE t.clinica_id=c.id),JSON_ARRAY()))
                FROM clinica c
                WHERE c.id=? OR LOCATE(?,c.razon_social)>0 OR LOCATE(?,c.comuna)>0",
            "Trabajadores" | "Técnicos" => "SELECT JSON_OBJECT(
                'Entidad','Técnico','ID',w.id,'Trabajador',w.nombre_completo,'Función',w.funcion,
                'Trabajos',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',t.id,'Trabajo',t.codigo,'Estado',t.estado,
                    'Paciente',p.nombre_completo,'Dentista',d.nombre_completo,'Clínica',c.razon_social))
                    FROM trabajo_tecnico tt JOIN trabajo_dental t ON t.id=tt.trabajo_id
                    JOIN paciente p ON p.id=t.paciente_id JOIN dentista d ON d.id=t.dentista_id JOIN clinica c ON c.id=t.clinica_id
                    WHERE tt.trabajador_id=w.id),JSON_ARRAY()))
                FROM trabajador w
                WHERE w.id=? OR LOCATE(?,w.nombre_completo)>0",
            "Trabajos" => "SELECT JSON_OBJECT(
                'Entidad','Trabajo','ID',t.id,'Trabajo',t.codigo,'Tipo',t.tipo,'Estado',t.estado,'Descripción',t.descripcion,
                'ID paciente',p.id,'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica,
                'ID dentista',d.id,'Dentista',d.nombre_completo,'ID clínica',c.id,'Clínica',c.razon_social,
                'Técnicos',COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('ID',w.id,'Trabajador',w.nombre_completo,'Función',w.funcion))
                    FROM trabajo_tecnico tt JOIN trabajador w ON w.id=tt.trabajador_id WHERE tt.trabajo_id=t.id),JSON_ARRAY()))
                FROM trabajo_dental t JOIN paciente p ON p.id=t.paciente_id
                JOIN dentista d ON d.id=t.dentista_id JOIN clinica c ON c.id=t.clinica_id
                WHERE t.id=? OR t.codigo=? OR LOCATE(?,p.nombre_completo)>0 OR LOCATE(?,d.nombre_completo)>0",
            _ => "SELECT JSON_OBJECT(
                'ID',t.id,'Trabajo',t.codigo,'Fecha',DATE_FORMAT(t.fecha_retiro,'%Y-%m-%d'),
                'Paciente',p.nombre_completo,'Ficha',p.identificador_clinica,'ID paciente',p.id,
                'Dentista',d.nombre_completo,'ID dentista',d.id,'Clínica',c.razon_social,'ID clínica',c.id,
                'Técnicos',COALESCE((SELECT GROUP_CONCAT(w.nombre_completo ORDER BY w.id SEPARATOR ', ')
                    FROM trabajo_tecnico tt JOIN trabajador w ON w.id=tt.trabajador_id WHERE tt.trabajo_id=t.id),''),
                'Estado',t.estado,'Descripción',t.descripcion)
                FROM trabajo_dental t JOIN paciente p ON p.id=t.paciente_id
                JOIN dentista d ON d.id=t.dentista_id JOIN clinica c ON c.id=t.clinica_id
                WHERE t.id=? OR p.id=? OR p.identificador_clinica=? OR t.codigo=? OR LOCATE(?,p.nombre_completo)>0",
        };
        let raw: Vec<String> = match entidad.as_str() {
            "Dentistas" => c.exec(sql, (id, &q))?,
            "Pacientes" => c.exec(sql, (id, &q, &q))?,
            "Clínicas" => c.exec(sql, (id, &q, &q))?,
            "Trabajadores" | "Técnicos" => c.exec(sql, (id, &q))?,
            "Trabajos" => c.exec(sql, (id, &q, &q, &q))?,
            _ => c.exec(sql, (id, id, &q, &q, &q))?,
        };
        filas(raw)
    })
    .await;
    match resultado {
        Ok(datos) => pagina(
            &e,
            &s,
            "buscar.html",
            json!({"titulo":"Buscar","q":f.q,"entidad":f.entidad,"datos":datos}),
        ),
        Err(err) => fallo(err),
    }
}

pub async fn acerca(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
) -> Response {
    let datos = bloqueante(|| {
        let mut c = db()?;
        Ok::<_, Error>(
            c.exec_first::<(String, String, String, String, String, String), _, _>(
                "SELECT nombre,propietario,correo_personal,correo_laboratorio,telefono,direccion
             FROM hm_laboratorio WHERE id=1",
                (),
            )?,
        )
    })
    .await;

    let (nombre, propietario, correo_personal, correo_laboratorio, telefono, direccion) =
        match datos {
            Ok(Some(datos)) => datos,
            Ok(None) => (
                "Laboratorio Dental HM".to_string(),
                "Hans Menares".to_string(),
                "Hansmenares@hotmail.com".to_string(),
                "Laboratoriohmdental@outlook.es".to_string(),
                "+56984202937".to_string(),
                "Presidente Jose Batlle y Ordoñez, 4502 of 203, Nuñoa".to_string(),
            ),
            Err(_) => (
                "Laboratorio Dental HM".to_string(),
                "Hans Menares".to_string(),
                "Hansmenares@hotmail.com".to_string(),
                "Laboratoriohmdental@outlook.es".to_string(),
                "+56984202937".to_string(),
                "Presidente Jose Batlle y Ordoñez, 4502 of 203, Nuñoa".to_string(),
            ),
        };

    pagina(
        &e,
        &s,
        "acerca.html",
        json!({
            "titulo": "Acerca del laboratorio",
            "nav": "acerca",
            "nombre": nombre,
            "propietario": propietario,
            "correo_personal": correo_personal,
            "correo_laboratorio": correo_laboratorio,
            "telefono": telefono,
            "direccion": direccion,
        }),
    )
}

#[derive(Deserialize)]
pub struct Texto {
    _csrf: String,
    descripcion: String,
    original: String,
}
pub async fn descripcion(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Path(id): Path<i32>,
    Form(f): Form<Texto>,
) -> Response {
    if !e.verificar_csrf(&s, &f._csrf) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let _lock = e.escritura.lock().await;
    if f.descripcion.trim().is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let r = bloqueante(move || {
        let mut c = db()?;
        c.exec_drop(
            "UPDATE trabajo_dental SET descripcion=? WHERE id=? AND BINARY REPLACE(descripcion,CHAR(13),'')=BINARY REPLACE(?,CHAR(13),'')",
            (f.descripcion.trim(), id, &f.original),
        )?;
        Ok(c.affected_rows() == 1
            || c.exec_first::<String, _, _>(
                "SELECT descripcion FROM trabajo_dental WHERE id=?",
                (id,),
            )?
            .as_deref()
                == Some(f.descripcion.trim()))
    })
    .await;
    match r {
        Ok(true) => Redirect::to(&format!("/trabajos/{id}")).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            "Otro usuario modificó el trabajo. Recargue la ficha.",
        )
            .into_response(),
        Err(err) => fallo(err),
    }
}

pub async fn consultas(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Query(f): Query<Filtro>,
) -> Response {
    let sql = match f.tabla.as_str() {
        "Pacientes" => {
            "SELECT JSON_OBJECT(
            'ID',id,'Paciente',nombre_completo,'Ficha',identificador_clinica) FROM paciente"
        }
        "Dentistas" => {
            "SELECT JSON_OBJECT(
            'ID',d.id,'Dentista',d.nombre_completo,'Teléfono',d.telefono,
            'Clínica',c.razon_social,
            'RUT',JSON_VALUE(receptor,'$.rut'),'Giro',JSON_VALUE(receptor,'$.giro'),
            'Correo',JSON_VALUE(receptor,'$.correo'))
            FROM dentista d JOIN clinica c ON c.id=d.clinica_id"
        }
        "Clínicas" => {
            "SELECT JSON_OBJECT(
            'ID',id,'Clínica',razon_social,'Dirección',direccion,
            'Comuna',comuna,'Teléfono',telefono) FROM clinica"
        }
        "Trabajadores" => {
            "SELECT JSON_OBJECT(
            'ID',id,'Trabajador',nombre_completo,'Función',funcion) FROM trabajador"
        }
        "Tarifas" => {
            "SELECT JSON_OBJECT(
            'ID',id,'Categoría',categoria,'Concepto',concepto,'Total',CAST(precio AS CHAR)) FROM hm_tarifa"
        }
        _ => INFORME,
    };
    match bloqueante(move || filas(db()?.query(sql)?)).await {
        Ok(mut datos) => {
            for v in &mut datos {
                if let Some(obj) = v.as_object_mut() {
                    obj.remove("Receptor");
                }
            }
            pagina(
                &e,
                &s,
                "consultas.html",
                json!({"titulo":"Consultas","tabla":f.tabla,"datos":datos}),
            )
        }
        Err(err) => fallo(err),
    }
}

pub async fn cuentas(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
) -> Response {
    let resultado = bloqueante(|| {
        let mut c = db()?;
        let historial: Vec<(u64, String, String, String)> = c.query(
            "SELECT id,CAST(fecha AS CHAR),autor,JSON_VALUE(detalle,'$.total')
        FROM hm_cuenta ORDER BY id DESC",
        )?;
        let tarifas: Vec<(i32, String, String)> = c.query(
            "SELECT id,concepto,CAST(precio AS CHAR)
        FROM hm_tarifa ORDER BY concepto",
        )?;
        Ok((historial, tarifas))
    })
    .await;
    match resultado {
        Ok((h, t)) => pagina(
            &e,
            &s,
            "cuentas.html",
            json!({"titulo":"Cuentas internas","historial":h,"tarifas":t}),
        ),
        Err(err) => fallo(err),
    }
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Factura {
    _csrf: String,
    ids: String,
    nota: String,
    extras: String,
    accion: String,
    id: i32,
    concepto: String,
    precio: String,
}
fn seleccion(ids: &str) -> Option<Vec<i32>> {
    if ids.trim().is_empty() {
        return Some(vec![]);
    }
    let mut lista = ids
        .split(',')
        .map(|v| v.trim().parse::<i32>())
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    lista.sort_unstable();
    lista.dedup();
    lista.iter().all(|v| *v > 0).then_some(lista)
}
pub async fn emitir(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Form(f): Form<Factura>,
) -> Response {
    if !e.verificar_csrf(&s, &f._csrf) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let _lock = e.escritura.lock().await;
    let r = bloqueante(move || {
        let mut c = db()?;
        if f.accion == "eliminar" {
            c.exec_drop("DELETE FROM hm_tarifa WHERE id=?", (f.id,))?;
            return Ok(Some(0));
        }
        if f.accion == "tarifa" {
            let Ok(precio) = f.precio.parse::<Decimal>() else {
                return Ok(None);
            };
            if precio.is_sign_negative() || precio.scale() > 2 || f.concepto.trim().is_empty() {
                return Ok(None);
            }
            if f.id == 0 {
                c.exec_drop(
                    "INSERT INTO hm_tarifa(concepto,precio) VALUES(?,?)",
                    (f.concepto, precio.to_string()),
                )?
            } else {
                c.exec_drop(
                    "UPDATE hm_tarifa SET concepto=?,precio=? WHERE id=?",
                    (f.concepto, precio.to_string(), f.id),
                )?
            }
            return Ok(Some(0));
        }
        let (Some(ids), Some(extras)) = (seleccion(&f.ids), seleccion(&f.extras)) else {
            return Ok(None);
        };
        if ids.is_empty() {
            return Ok(None);
        }
        let mut tx = c.start_transaction(Default::default())?;
        let mut lineas = vec![];
        let mut total = Decimal::ZERO;
        for id in ids {
            let Some(raw) =
                tx.exec_first::<String, _, _>(format!("{INFORME} WHERE t.id=?"), (id,))?
            else {
                return Ok(None);
            };
            let mut fila = filas(vec![raw])?.remove(0);
            let Some(importe) = fila["Total"]
                .as_str()
                .and_then(|s| s.parse::<Decimal>().ok())
            else {
                return Ok(None);
            };
            total += importe;
            fila["Total"] = json!(importe.to_string());
            lineas.push(fila)
        }
        for id in extras {
            let Some((nombre, precio)) = tx.exec_first::<(String, String), _, _>(
                "SELECT concepto,CAST(precio AS CHAR) FROM hm_tarifa WHERE id=?",
                (id,),
            )?
            else {
                return Ok(None);
            };
            total += precio
                .parse::<Decimal>()
                .map_err(|_| Error::base_datos("Precio inválido"))?;
            lineas.push(json!({"Descripción":nombre,"Total":precio}))
        }
        let detalle = json!({"lineas":lineas,"nota":f.nota,"total":total.to_string()});
        tx.exec_drop(
            "INSERT INTO hm_cuenta(autor,detalle) VALUES(?,?)",
            (s.usuario, detalle.to_string()),
        )?;
        let id = tx.last_insert_id();
        tx.commit()?;
        Ok(id)
    })
    .await;
    match r {
        Ok(Some(0)) => Redirect::to("/cuentas").into_response(),
        Ok(Some(id)) => Redirect::to(&format!("/cuentas/{id}")).into_response(),
        Ok(None) => (
            StatusCode::BAD_REQUEST,
            "Verifique los ID, conceptos e importes.",
        )
            .into_response(),
        Err(err) => fallo(err),
    }
}

pub async fn ver(
    State(e): State<Arc<AppState>>,
    Extension(s): Extension<SesionActual>,
    Path(id): Path<u64>,
) -> Response {
    match bloqueante(move || {
        db()?
            .exec_first::<(String, String, String), _, _>(
                "SELECT CAST(fecha AS CHAR),autor,detalle FROM hm_cuenta WHERE id=?",
                (id,),
            )
            .map_err(Error::from)
    })
    .await
    {
        Ok(Some((fecha, autor, raw))) => match serde_json::from_str::<Value>(&raw) {
            Ok(d) => pagina(
                &e,
                &s,
                "cuenta.html",
                json!({"titulo":"Cuenta interna","id":id,"fecha":fecha,"autor":autor,"d":d}),
            ),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => fallo(err),
    }
}
#[test]
fn seleccion_sin_duplicados() {
    assert_eq!(seleccion("3, 1,3"), Some(vec![1, 3]));
    assert_eq!(seleccion("1,-2"), None);
    assert_eq!(seleccion("1,abc"), None);
}
