//! Huellas de estado para detectar cambios concurrentes (bloqueo optimista).
//!
//! Cuando un usuario abre un formulario de edición, se guarda una huella de los
//! valores actuales. Al guardar, la huella se recalcula bajo el bloqueo de
//! escritura del servidor. Si no coincide, otro usuario cambió el registro y la
//! actualización se rechaza en lugar de sobrescribirla en silencio.

use crate::model::{
    ClinicaDental, Dentista, Paciente, ResponsableRetiro, Trabajador, TrabajoDental,
};

fn fnv1a(texto: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in texto.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn huella(partes: &[String]) -> String {
    let mut texto = String::new();
    for parte in partes {
        texto.push_str(&parte.len().to_string());
        texto.push(':');
        texto.push_str(parte);
        texto.push('|');
    }
    format!("{:016x}", fnv1a(&texto))
}

pub fn huella_clinica(clinica: &ClinicaDental) -> String {
    huella(&[
        format!("id={}", clinica.id()),
        format!("razon_social={}", clinica.razon_social()),
        format!("direccion={}", clinica.direccion()),
        format!("comuna={}", clinica.comuna()),
        format!("telefono={}", clinica.telefono().unwrap_or("")),
    ])
}

pub fn huella_dentista(dentista: &Dentista) -> String {
    huella(&[
        format!("id={}", dentista.id()),
        format!("{:?}", dentista.receptor),
        format!("nombre={}", dentista.nombre_completo()),
        format!("telefono={}", dentista.telefono().unwrap_or("")),
    ])
}

pub fn huella_paciente(paciente: &Paciente) -> String {
    huella(&[
        format!("id={}", paciente.id()),
        format!("identificador={}", paciente.identificador_clinica()),
        format!("nombre={}", paciente.nombre_completo()),
    ])
}

pub fn huella_trabajador(trabajador: &Trabajador) -> String {
    huella(&[
        format!("id={}", trabajador.id()),
        format!("nombre={}", trabajador.nombre_completo()),
        format!("funcion={}", trabajador.funcion().nombre()),
    ])
}

pub fn huella_trabajo(trabajo: &TrabajoDental) -> String {
    let mut partes = vec![
        format!("id={}", trabajo.id()),
        format!("codigo={}", trabajo.codigo()),
        format!("descripcion={}", trabajo.descripcion()),
        format!(
            "indicaciones={}",
            trabajo.indicaciones_especiales().unwrap_or("")
        ),
        format!("fecha_retiro={:?}", trabajo.fecha_retiro()),
        format!("tipo={}", trabajo.tipo_codigo()),
        format!("estado={}", trabajo.estado().nombre()),
        format!("cantidad={}", trabajo.cantidad()),
        format!("valor_unitario={}", trabajo.valor_unitario()),
        format!(
            "paciente={}:{}:{}",
            trabajo.paciente().id(),
            trabajo.paciente().identificador_clinica(),
            trabajo.paciente().nombre_completo()
        ),
        format!(
            "clinica={}:{}:{}:{}:{}",
            trabajo.clinica().id(),
            trabajo.clinica().razon_social(),
            trabajo.clinica().direccion(),
            trabajo.clinica().comuna(),
            trabajo.clinica().telefono().unwrap_or("")
        ),
        format!(
            "dentista={}:{}:{}",
            trabajo.dentista().id(),
            trabajo.dentista().nombre_completo(),
            trabajo.dentista().telefono().unwrap_or("")
        ),
    ];

    if let Some(fija) = trabajo.como_fija() {
        partes.push(format!("material={}", fija.material().nombre()));
    } else if let Some(removible) = trabajo.como_removible() {
        partes.push(format!("estructura={}", removible.estructura().nombre()));
    }

    match trabajo.responsable_retiro() {
        ResponsableRetiro::Trabajador(trabajador) => partes.push(format!(
            "responsable=trabajador:{}:{}:{}",
            trabajador.id(),
            trabajador.nombre_completo(),
            trabajador.funcion().nombre()
        )),
        ResponsableRetiro::Externo(externo) => partes.push(format!(
            "responsable=externo:{}:{}",
            externo.nombre_completo(),
            externo.telefono().unwrap_or("")
        )),
    }

    let mut tecnicos: Vec<String> = trabajo
        .tecnicos()
        .iter()
        .map(|tecnico| format!("{}:{}", tecnico.id(), tecnico.nombre_completo()))
        .collect();
    tecnicos.sort();
    partes.push(format!("tecnicos={}", tecnicos.join(",")));

    huella(&partes)
}
