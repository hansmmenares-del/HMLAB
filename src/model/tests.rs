//! Pruebas unitarias del dominio del laboratorio dental.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

use crate::model::actividad_trabajo::ActividadTrabajo;
use crate::model::constants::{
    EstadoTrabajo, FuncionTrabajador, TipoEstructura, TipoMaterial, TipoProceso,
};
use crate::model::evento_trabajo::EventoTrabajo;
use crate::model::*;

fn fecha(anio: i32, mes: u32, dia: u32, hora: u32, minuto: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(anio, mes, dia)
        .and_then(|d| d.and_hms_opt(hora, minuto, 0))
        .expect("fecha válida de prueba")
}

fn dentista(id: i32) -> Dentista {
    Dentista::new(id, "Dra. Prueba", Some("+56 9 0000 0000")).expect("dentista válido")
}

fn clinica_con_dentista(id: i32) -> ClinicaDental {
    let mut clinica =
        ClinicaDental::new(id, "Clínica Prueba", "Calle 1", "Santiago", Some("2222"))
            .expect("clínica válida");
    clinica
        .agregar_dentista(dentista(id))
        .expect("dentista asociado");
    clinica
}

fn paciente(id: i32) -> Paciente {
    Paciente::new(id, &format!("PAC-{id}"), "Paciente Prueba").expect("paciente válido")
}

fn responsable_trabajador() -> ResponsableRetiro {
    ResponsableRetiro::Trabajador(
        Trabajador::new(1, "Juan Pérez", FuncionTrabajador::TRANSPORTE).expect("trabajador"),
    )
}

fn responsable_externo() -> ResponsableRetiro {
    ResponsableRetiro::Externo(
        TransportistaExterno::new("Servicio externo", Some("+56 9 8765 4321"))
            .expect("transportista"),
    )
}

fn trabajador_tecnico(id: i32) -> Trabajador {
    Trabajador::new(id, &format!("Técnico {id}"), FuncionTrabajador::TECNICO)
        .expect("técnico válido")
}

fn crear_fija(codigo: &str, clinica_id: i32, cantidad: i32, valor: Decimal) -> TrabajoDental {
    TrabajoDental::Fija(
        ProtesisFija::new(
            codigo,
            paciente(1),
            clinica_con_dentista(clinica_id),
            dentista(clinica_id),
            "Corona dental",
            Some("Indicación"),
            fecha(2026, 12, 1, 9, 0),
            responsable_trabajador(),
            TipoMaterial::ZIRCONIA,
            cantidad,
            valor,
        )
        .expect("prótesis fija válida"),
    )
}

fn crear_removible(codigo: &str, clinica_id: i32, cantidad: i32, valor: Decimal) -> TrabajoDental {
    TrabajoDental::Removible(
        ProtesisRemovible::new(
            codigo,
            paciente(1),
            clinica_con_dentista(clinica_id),
            dentista(clinica_id),
            "Prótesis removible",
            None,
            fecha(2026, 12, 1, 9, 0),
            responsable_trabajador(),
            TipoEstructura::ACRILICA,
            cantidad,
            valor,
        )
        .expect("prótesis removible válida"),
    )
}

// ---------------------------------------------------------------------------
// Precios
// ---------------------------------------------------------------------------

#[test]
fn calcula_precio_protesis_fija() {
    let zirconia = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    assert_eq!(zirconia.calcular_precio(), Decimal::new(115_000, 0));

    let catorce = crear_fija("LAB-000002", 1, 14, Decimal::new(95_000, 0));
    assert_eq!(catorce.calcular_precio(), Decimal::new(1_360_000, 0));
}

#[test]
fn calcula_precio_protesis_fija_con_decimales() {
    let trabajo = crear_fija("LAB-000003", 1, 2, Decimal::new(8_500_050, 2));
    assert_eq!(trabajo.calcular_precio(), Decimal::new(20_000_100, 2));
    assert_eq!(trabajo.calcular_precio().to_string(), "200001.00");
}

#[test]
fn calcula_precio_protesis_removible() {
    let acrilica = crear_removible("LAB-000004", 1, 3, Decimal::new(25_000, 0));
    assert_eq!(acrilica.calcular_precio(), Decimal::new(110_000, 0));

    let metalica = crear_removible("LAB-000005", 1, 14, Decimal::new(75_000, 0));
    assert_eq!(metalica.calcular_precio(), Decimal::new(1_085_000, 0));
}

// ---------------------------------------------------------------------------
// Cantidades y valores inválidos
// ---------------------------------------------------------------------------

#[test]
fn rechaza_cantidades_invalidas_en_protesis_fija() {
    for cantidad in [-1, 0, 15, 100] {
        let resultado = ProtesisFija::new(
            "LAB-000001",
            paciente(1),
            clinica_con_dentista(1),
            dentista(1),
            "Corona",
            None,
            fecha(2026, 12, 1, 9, 0),
            responsable_trabajador(),
            TipoMaterial::METAL_PORCELANA,
            cantidad,
            Decimal::new(65_000, 0),
        );
        assert!(resultado.is_err(), "cantidad {cantidad} debe ser rechazada");
    }
}

#[test]
fn rechaza_cantidades_invalidas_en_protesis_removible() {
    for cantidad in [-5, 0, 15, 20] {
        let resultado = ProtesisRemovible::new(
            "LAB-000001",
            paciente(1),
            clinica_con_dentista(1),
            dentista(1),
            "Removible",
            None,
            fecha(2026, 12, 1, 9, 0),
            responsable_trabajador(),
            TipoEstructura::METALICA,
            cantidad,
            Decimal::new(75_000, 0),
        );
        assert!(resultado.is_err(), "cantidad {cantidad} debe ser rechazada");
    }
}

#[test]
fn rechaza_valores_unitarios_negativos() {
    let fija = ProtesisFija::new(
        "LAB-000001",
        paciente(1),
        clinica_con_dentista(1),
        dentista(1),
        "Corona",
        None,
        fecha(2026, 12, 1, 9, 0),
        responsable_trabajador(),
        TipoMaterial::ZIRCONIA,
        1,
        Decimal::new(-1, 0),
    );
    assert!(fija.is_err());

    let removible = ProtesisRemovible::new(
        "LAB-000002",
        paciente(1),
        clinica_con_dentista(1),
        dentista(1),
        "Removible",
        None,
        fecha(2026, 12, 1, 9, 0),
        responsable_trabajador(),
        TipoEstructura::ACRILICA,
        1,
        Decimal::new(-100, 2),
    );
    assert!(removible.is_err());
}

#[test]
fn acepta_valor_unitario_cero() {
    let fija = crear_fija("LAB-000001", 1, 2, Decimal::ZERO);
    assert_eq!(fija.calcular_precio(), Decimal::new(30_000, 0));
    let removible = crear_removible("LAB-000002", 1, 2, Decimal::ZERO);
    assert_eq!(removible.calcular_precio(), Decimal::new(35_000, 0));
}

// ---------------------------------------------------------------------------
// Validaciones de campos obligatorios
// ---------------------------------------------------------------------------

#[test]
fn valida_codigo_de_trabajo() {
    for codigo in ["", "LAB-1", "LAB-0000001", "ABC-000001", "LAB-00A001", "LAB-00001"] {
        let resultado = ProtesisFija::new(
            codigo,
            paciente(1),
            clinica_con_dentista(1),
            dentista(1),
            "Corona",
            None,
            fecha(2026, 12, 1, 9, 0),
            responsable_trabajador(),
            TipoMaterial::ZIRCONIA,
            1,
            Decimal::new(85_000, 0),
        );
        assert!(resultado.is_err(), "código inválido aceptado: {codigo}");
    }
}

#[test]
fn valida_descripcion_obligatoria() {
    let resultado = TrabajoBase::new(
        "LAB-000001",
        paciente(1),
        clinica_con_dentista(1),
        dentista(1),
        "   ",
        None,
        fecha(2026, 12, 1, 9, 0),
        responsable_trabajador(),
    );
    assert!(resultado.is_err());
}

#[test]
fn valida_entidades_relacionadas() {
    // Paciente: ID negativo y textos vacíos.
    assert!(Paciente::new(-1, "PAC-1", "Nombre").is_err());
    assert!(Paciente::new(1, "PAC-1", "  ").is_err());
    assert!(Paciente::new(1, "", "Nombre").is_err());
    // El paciente admite ID cero, como en Java.
    assert!(Paciente::new(0, "PAC-1", "Nombre").is_ok());

    // Dentista: ID no positivo y nombre vacío.
    assert!(Dentista::new(0, "Nombre", None).is_err());
    assert!(Dentista::new(-2, "Nombre", None).is_err());
    assert!(Dentista::new(1, " ", None).is_err());

    // Clínica: ID no positivo y campos obligatorios.
    assert!(ClinicaDental::new(0, "Razón", "Dir", "Comuna", None).is_err());
    assert!(ClinicaDental::new(1, " ", "Dir", "Comuna", None).is_err());
    assert!(ClinicaDental::new(1, "Razón", "  ", "Comuna", None).is_err());
    assert!(ClinicaDental::new(1, "Razón", "Dir", "", None).is_err());

    // Trabajador: ID no positivo y nombre vacío.
    assert!(Trabajador::new(0, "Nombre", FuncionTrabajador::TECNICO).is_err());
    assert!(Trabajador::new(1, "", FuncionTrabajador::TECNICO).is_err());

    // Evento y actividad: descripciones obligatorias.
    assert!(EventoTrabajo::new(" ", fecha(2026, 12, 1, 9, 0)).is_err());
    assert!(ActividadTrabajo::new(
        TipoProceso::HORNO,
        " ",
        fecha(2026, 12, 1, 9, 0),
        None
    )
    .is_err());
}

#[test]
fn exige_dentista_asociado_a_la_clinica() {
    let resultado = ProtesisFija::new(
        "LAB-000001",
        paciente(1),
        clinica_con_dentista(1),
        dentista(99),
        "Corona",
        None,
        fecha(2026, 12, 1, 9, 0),
        responsable_trabajador(),
        TipoMaterial::ZIRCONIA,
        1,
        Decimal::new(85_000, 0),
    );
    assert!(resultado.is_err());
}

#[test]
fn normaliza_indicaciones_y_telefonos_vacios() {
    let fija = ProtesisFija::new(
        "LAB-000001",
        paciente(1),
        clinica_con_dentista(1),
        dentista(1),
        "Corona",
        Some("   "),
        fecha(2026, 12, 1, 9, 0),
        responsable_trabajador(),
        TipoMaterial::ZIRCONIA,
        1,
        Decimal::new(85_000, 0),
    )
    .expect("trabajo válido");
    assert_eq!(fija.indicaciones_especiales(), None);

    let externo = TransportistaExterno::new("Externo", Some("  ")).expect("externo válido");
    assert_eq!(externo.telefono(), None);
    assert!(TransportistaExterno::new(" ", None).is_err());

    let mut clinica = clinica_con_dentista(1);
    clinica.set_telefono(Some("  "));
    assert_eq!(clinica.telefono(), None);
    assert!(clinica.set_razon_social(" ").is_err());
}

#[test]
fn valida_actividad_y_su_finalizacion() {
    let inicio = fecha(2026, 12, 1, 10, 0);
    let mut actividad = ActividadTrabajo::new(
        TipoProceso::HORNO,
        "Cocción",
        inicio,
        Some(responsable_trabajador().como_trabajador().cloned().expect("trabajador")),
    )
    .expect("actividad válida");

    assert!(!actividad.esta_finalizada());
    assert!(actividad.finalizar(fecha(2026, 12, 1, 9, 59)).is_err());
    assert!(actividad.finalizar(inicio).is_ok());
    assert!(actividad.esta_finalizada());
    assert!(actividad.finalizar(fecha(2026, 12, 1, 11, 0)).is_err());
    assert!(actividad.set_descripcion(" ").is_err());
}

// ---------------------------------------------------------------------------
// Estados
// ---------------------------------------------------------------------------

#[test]
fn secuencia_de_estados_es_exacta() {
    let esperada = [
        "RETIRADO",
        "RECIBIDO",
        "REGISTRADO",
        "EN_PROCESO",
        "TERMINADO",
        "EN_SECRETARIA",
        "EN_DESPACHO",
        "ENTREGADO",
    ];
    let actual: Vec<&str> = EstadoTrabajo::TODOS.iter().map(|e| e.nombre()).collect();
    assert_eq!(actual, esperada);

    for (indice, estado) in EstadoTrabajo::TODOS.iter().enumerate() {
        let siguiente = estado.siguiente();
        if indice + 1 < EstadoTrabajo::TODOS.len() {
            assert_eq!(siguiente, Some(EstadoTrabajo::TODOS[indice + 1]));
        } else {
            assert_eq!(siguiente, None);
            assert!(estado.es_final());
        }
        assert_eq!(EstadoTrabajo::desde_texto(estado.nombre()).unwrap(), *estado);
    }
    assert!(EstadoTrabajo::desde_texto("DESCONOCIDO").is_err());
}

#[test]
fn trabajo_nuevo_inicia_retirado_con_evento_inicial() {
    let trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    assert_eq!(trabajo.estado(), EstadoTrabajo::RETIRADO);
    assert_eq!(trabajo.historial().len(), 1);
    assert_eq!(
        trabajo.historial()[0].descripcion(),
        "Trabajo retirado desde la clínica."
    );
    assert_eq!(trabajo.historial()[0].fecha(), fecha(2026, 12, 1, 9, 0));
}

#[test]
fn avanza_por_toda_la_secuencia_de_estados() {
    let mut trabajo = crear_fija("LAB-000001", 1, 2, Decimal::new(85_000, 0));
    let tecnico = trabajador_tecnico(10);
    trabajo.agregar_tecnico(&tecnico).unwrap();

    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::RECIBIDO);
    assert_eq!(trabajo.fecha_recepcion(), Some(fecha(2026, 12, 1, 10, 0)));

    trabajo
        .avanzar_estado(EstadoTrabajo::REGISTRADO, fecha(2026, 12, 1, 10, 30), None)
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::REGISTRADO);

    trabajo
        .avanzar_estado(EstadoTrabajo::EN_PROCESO, fecha(2026, 12, 1, 11, 0), None)
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_PROCESO);

    // Actividad agregada y finalizada durante el proceso.
    let mut actividad = ActividadTrabajo::new(
        TipoProceso::VACIADO,
        "Vaciado de modelos",
        fecha(2026, 12, 1, 11, 5),
        Some(tecnico.clone()),
    )
    .unwrap();
    actividad.finalizar(fecha(2026, 12, 1, 12, 0)).unwrap();
    trabajo.agregar_actividad(actividad).unwrap();

    trabajo
        .avanzar_estado(EstadoTrabajo::TERMINADO, fecha(2026, 12, 1, 12, 30), None)
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::TERMINADO);
    assert_eq!(trabajo.fecha_termino(), Some(fecha(2026, 12, 1, 12, 30)));

    trabajo
        .avanzar_estado(EstadoTrabajo::EN_SECRETARIA, fecha(2026, 12, 1, 13, 0), None)
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_SECRETARIA);

    let despacho = responsable_trabajador();
    trabajo
        .avanzar_estado(
            EstadoTrabajo::EN_DESPACHO,
            fecha(2026, 12, 1, 13, 30),
            Some(&despacho),
        )
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_DESPACHO);
    assert_eq!(trabajo.fecha_despacho(), Some(fecha(2026, 12, 1, 13, 30)));

    let entrega = responsable_externo();
    trabajo
        .avanzar_estado(
            EstadoTrabajo::ENTREGADO,
            fecha(2026, 12, 1, 15, 0),
            Some(&entrega),
        )
        .unwrap();
    assert_eq!(trabajo.estado(), EstadoTrabajo::ENTREGADO);
    assert_eq!(trabajo.fecha_entrega(), Some(fecha(2026, 12, 1, 15, 0)));
    // 1 evento inicial + 7 transiciones de estado.
    assert_eq!(trabajo.historial().len(), 8);
}

#[test]
fn rechaza_transiciones_no_consecutivas_y_retrocesos() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    let resultado = trabajo.avanzar_estado(
        EstadoTrabajo::REGISTRADO,
        fecha(2026, 12, 1, 10, 0),
        None,
    );
    assert!(resultado.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::RETIRADO);

    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    let retroceso = trabajo.avanzar_estado(
        EstadoTrabajo::RETIRADO,
        fecha(2026, 12, 1, 10, 10),
        None,
    );
    assert!(retroceso.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::RECIBIDO);
}

#[test]
fn estado_entregado_es_final() {
    let mut trabajo = crear_removible("LAB-000001", 1, 1, Decimal::new(25_000, 0));
    trabajo.set_estado(EstadoTrabajo::ENTREGADO);
    assert!(trabajo.estado().es_final());
    assert_eq!(trabajo.estado().siguiente(), None);
    let resultado = trabajo.avanzar_estado(
        EstadoTrabajo::ENTREGADO,
        fecha(2026, 12, 2, 10, 0),
        Some(&responsable_externo()),
    );
    assert!(resultado.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::ENTREGADO);
}

#[test]
fn exige_fecha_no_anterior_al_ultimo_evento() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    let resultado = trabajo.avanzar_estado(
        EstadoTrabajo::RECIBIDO,
        fecha(2026, 12, 1, 8, 59),
        None,
    );
    assert!(resultado.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::RETIRADO);
}

#[test]
fn en_proceso_exige_al_menos_un_tecnico() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::REGISTRADO, fecha(2026, 12, 1, 10, 5), None)
        .unwrap();
    let resultado = trabajo.avanzar_estado(
        EstadoTrabajo::EN_PROCESO,
        fecha(2026, 12, 1, 10, 10),
        None,
    );
    assert!(resultado.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::REGISTRADO);
}

#[test]
fn terminado_exige_actividades_finalizadas() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    trabajo.agregar_tecnico(&trabajador_tecnico(1)).unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::REGISTRADO, fecha(2026, 12, 1, 10, 5), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::EN_PROCESO, fecha(2026, 12, 1, 10, 10), None)
        .unwrap();
    let actividad = ActividadTrabajo::new(
        TipoProceso::IMPRESION_3D,
        "Impresión",
        fecha(2026, 12, 1, 10, 15),
        None,
    )
    .unwrap();
    trabajo.agregar_actividad(actividad).unwrap();

    let resultado = trabajo.avanzar_estado(
        EstadoTrabajo::TERMINADO,
        fecha(2026, 12, 1, 11, 0),
        None,
    );
    assert!(resultado.is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_PROCESO);
}

#[test]
fn actividades_solo_se_agregan_en_proceso() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    let actividad = ActividadTrabajo::new(
        TipoProceso::TERMINACION,
        "Terminación",
        fecha(2026, 12, 1, 10, 0),
        None,
    )
    .unwrap();
    assert!(trabajo.agregar_actividad(actividad).is_err());
}

#[test]
fn despacho_y_entrega_exigen_responsable() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    trabajo.agregar_tecnico(&trabajador_tecnico(1)).unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::REGISTRADO, fecha(2026, 12, 1, 10, 5), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::EN_PROCESO, fecha(2026, 12, 1, 10, 10), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::TERMINADO, fecha(2026, 12, 1, 11, 0), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::EN_SECRETARIA, fecha(2026, 12, 1, 11, 5), None)
        .unwrap();

    assert!(trabajo
        .avanzar_estado(EstadoTrabajo::EN_DESPACHO, fecha(2026, 12, 1, 11, 10), None)
        .is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_SECRETARIA);

    let responsable = responsable_externo();
    trabajo
        .avanzar_estado(
            EstadoTrabajo::EN_DESPACHO,
            fecha(2026, 12, 1, 11, 10),
            Some(&responsable),
        )
        .unwrap();
    assert!(trabajo
        .avanzar_estado(EstadoTrabajo::ENTREGADO, fecha(2026, 12, 1, 12, 0), None)
        .is_err());
    assert_eq!(trabajo.estado(), EstadoTrabajo::EN_DESPACHO);
}

// ---------------------------------------------------------------------------
// Técnicos
// ---------------------------------------------------------------------------

#[test]
fn permite_maximo_tres_tecnicos() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    for id in 1..=3 {
        trabajo.agregar_tecnico(&trabajador_tecnico(id)).unwrap();
    }
    assert_eq!(trabajo.tecnicos().len(), TrabajoBase::MAX_TECNICOS);
    assert_eq!(trabajo.tecnicos().len(), 3);

    let cuarto = trabajo.agregar_tecnico(&trabajador_tecnico(4));
    assert!(cuarto.is_err());
    assert_eq!(trabajo.tecnicos().len(), 3);
}

#[test]
fn rechaza_tecnicos_invalidos_o_duplicados() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    let tecnico = trabajador_tecnico(1);
    trabajo.agregar_tecnico(&tecnico).unwrap();
    assert!(trabajo.agregar_tecnico(&tecnico).is_err());

    let secretaria =
        Trabajador::new(2, "Ana Torres", FuncionTrabajador::SECRETARIA).unwrap();
    assert!(trabajo.agregar_tecnico(&secretaria).is_err());

    let transporte =
        Trabajador::new(3, "Juan Pérez", FuncionTrabajador::TRANSPORTE).unwrap();
    assert!(trabajo.agregar_tecnico(&transporte).is_err());

    // Quitar un técnico no asignado falla.
    assert!(trabajo.quitar_tecnico(&trabajador_tecnico(99)).is_err());
    // Quitar un técnico asignado funciona antes de iniciar el proceso.
    trabajo.quitar_tecnico(&tecnico).unwrap();
    assert!(trabajo.tecnicos().is_empty());
}

#[test]
fn no_permite_modificar_tecnicos_despues_de_iniciar_proceso() {
    let mut trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    let tecnico = trabajador_tecnico(1);
    trabajo.agregar_tecnico(&tecnico).unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::RECIBIDO, fecha(2026, 12, 1, 10, 0), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::REGISTRADO, fecha(2026, 12, 1, 10, 5), None)
        .unwrap();
    trabajo
        .avanzar_estado(EstadoTrabajo::EN_PROCESO, fecha(2026, 12, 1, 10, 10), None)
        .unwrap();

    assert!(trabajo.agregar_tecnico(&trabajador_tecnico(2)).is_err());
    assert!(trabajo.quitar_tecnico(&tecnico).is_err());
}

// ---------------------------------------------------------------------------
// Responsable del retiro / transporte
// ---------------------------------------------------------------------------

#[test]
fn distingue_trabajador_de_transportista_externo() {
    let trabajador = responsable_trabajador();
    assert!(trabajador.es_trabajador());
    assert!(!trabajador.es_externo());
    assert_eq!(trabajador.como_trabajador().unwrap().id(), 1);
    assert!(trabajador.como_externo().is_none());

    let externo = responsable_externo();
    assert!(externo.es_externo());
    assert!(!externo.es_trabajador());
    assert!(externo.como_trabajador().is_none());
    assert_eq!(externo.nombre_completo(), "Servicio externo");
    assert_eq!(externo.como_externo().unwrap().telefono(), Some("+56 9 8765 4321"));

    // El responsable externo no necesita identificador ni función de trabajador.
    assert!(TransportistaExterno::new("", Some("123")).is_err());
}

#[test]
fn trabajo_requiere_responsable_valido_de_retiro() {
    let trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    assert!(trabajo.responsable_retiro().es_trabajador());

    let con_externo = ProtesisRemovible::new(
        "LAB-000002",
        paciente(1),
        clinica_con_dentista(1),
        dentista(1),
        "Removible",
        None,
        fecha(2026, 12, 1, 9, 0),
        responsable_externo(),
        TipoEstructura::ACRILICA,
        1,
        Decimal::new(25_000, 0),
    )
    .expect("trabajo con externo válido");
    assert!(con_externo.responsable_retiro().es_externo());
}

// ---------------------------------------------------------------------------
// Capacidad
// ---------------------------------------------------------------------------

#[test]
fn controla_capacidad_por_clinica() {
    let mut capacidad = CapacidadLaboratorio::new();
    for numero in 1..=10 {
        let codigo = format!("LAB-{numero:06}");
        capacidad
            .registrar_trabajo(crear_fija(&codigo, 1, 1, Decimal::new(85_000, 0)))
            .expect("cupo disponible en la clínica");
    }
    assert_eq!(capacidad.contar_activos_por_clinica(1), 10);

    let rechazado = capacidad.registrar_trabajo(crear_fija(
        "LAB-000011",
        1,
        1,
        Decimal::new(85_000, 0),
    ));
    assert!(rechazado.is_err());

    // Otra clínica sí tiene cupo.
    capacidad
        .registrar_trabajo(crear_fija(
            "LAB-000012",
            2,
            1,
            Decimal::new(85_000, 0),
        ))
        .expect("otra clínica tiene cupo");

    // Un trabajo entregado deja de contar para la clínica.
    capacidad
        .obtener_trabajo_mut("LAB-000001")
        .unwrap()
        .set_estado(EstadoTrabajo::ENTREGADO);
    assert_eq!(capacidad.contar_activos_por_clinica(1), 9);
    capacidad
        .registrar_trabajo(crear_fija(
            "LAB-000013",
            1,
            1,
            Decimal::new(85_000, 0),
        ))
        .expect("la clínica liberó un cupo");
}

#[test]
fn controla_capacidad_total_del_laboratorio() {
    let mut capacidad = CapacidadLaboratorio::new();
    // 30 prótesis fijas en clínicas 1..3 (10 por clínica).
    for numero in 1..=30 {
        let clinica_id = ((numero - 1) / 10) + 1;
        let codigo = format!("LAB-{numero:06}");
        capacidad
            .registrar_trabajo(crear_fija(&codigo, clinica_id, 1, Decimal::new(85_000, 0)))
            .expect("cupo fijo disponible");
    }
    // 20 prótesis removibles en clínicas 4 y 5 (10 por clínica).
    for numero in 31..=50 {
        let clinica_id = ((numero - 31) / 10) + 4;
        let codigo = format!("LAB-{numero:06}");
        capacidad
            .registrar_trabajo(crear_removible(
                &codigo,
                clinica_id,
                1,
                Decimal::new(25_000, 0),
            ))
            .expect("cupo removible disponible");
    }
    assert_eq!(capacidad.contar_activos(), 50);
    assert_eq!(capacidad.contar_activos_por_tipo("FIJA").unwrap(), 30);
    assert_eq!(
        capacidad.contar_activos_por_tipo("REMOVIBLE").unwrap(),
        20
    );

    let rechazado = capacidad.registrar_trabajo(crear_fija(
        "LAB-000051",
        6,
        1,
        Decimal::new(85_000, 0),
    ));
    assert!(rechazado.is_err());

    // Al entregar un trabajo se libera capacidad total.
    capacidad
        .obtener_trabajo_mut("LAB-000001")
        .unwrap()
        .set_estado(EstadoTrabajo::ENTREGADO);
    assert_eq!(capacidad.contar_activos(), 49);
    capacidad
        .registrar_trabajo(crear_fija("LAB-000051", 6, 1, Decimal::new(85_000, 0)))
        .expect("hay un cupo libre");
}

#[test]
fn controla_capacidad_de_protesis_fijas() {
    let mut capacidad = CapacidadLaboratorio::new();
    for numero in 1..=30 {
        let clinica_id = ((numero - 1) / 10) + 1;
        let codigo = format!("LAB-{numero:06}");
        capacidad
            .registrar_trabajo(crear_fija(&codigo, clinica_id, 1, Decimal::new(85_000, 0)))
            .expect("cupo fijo disponible");
    }
    assert_eq!(capacidad.contar_activos_por_tipo("FIJA").unwrap(), 30);

    let rechazado = capacidad.registrar_trabajo(crear_fija(
        "LAB-000031",
        4,
        1,
        Decimal::new(85_000, 0),
    ));
    assert!(rechazado.is_err());

    // El tipo removible todavía tiene cupo.
    capacidad
        .registrar_trabajo(crear_removible(
            "LAB-000032",
            4,
            1,
            Decimal::new(25_000, 0),
        ))
        .expect("cupo removible disponible");
}

#[test]
fn controla_capacidad_de_protesis_removibles() {
    let mut capacidad = CapacidadLaboratorio::new();
    for numero in 1..=20 {
        let clinica_id = ((numero - 1) / 10) + 1;
        let codigo = format!("LAB-{numero:06}");
        capacidad
            .registrar_trabajo(crear_removible(
                &codigo,
                clinica_id,
                1,
                Decimal::new(25_000, 0),
            ))
            .expect("cupo removible disponible");
    }
    assert_eq!(
        capacidad.contar_activos_por_tipo("REMOVIBLE").unwrap(),
        20
    );

    let rechazado = capacidad.registrar_trabajo(crear_removible(
        "LAB-000021",
        3,
        1,
        Decimal::new(25_000, 0),
    ));
    assert!(rechazado.is_err());

    // El tipo fija todavía tiene cupo.
    capacidad
        .registrar_trabajo(crear_fija("LAB-000022", 3, 1, Decimal::new(85_000, 0)))
        .expect("cupo fijo disponible");
}

#[test]
fn rechaza_trabajo_duplicado_en_capacidad() {
    let mut capacidad = CapacidadLaboratorio::new();
    capacidad
        .registrar_trabajo(crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0)))
        .unwrap();
    let duplicado = capacidad.registrar_trabajo(crear_fija(
        "LAB-000001",
        2,
        1,
        Decimal::new(85_000, 0),
    ));
    assert!(duplicado.is_err());
}

#[test]
fn clinica_controla_sus_propios_trabajos() {
    let mut clinica = clinica_con_dentista(1);
    let trabajo = crear_fija("LAB-000001", 1, 1, Decimal::new(85_000, 0));
    clinica.registrar_trabajo(&trabajo).unwrap();
    assert!(clinica.registrar_trabajo(&trabajo).is_err());

    let ajeno = crear_fija("LAB-000002", 2, 1, Decimal::new(85_000, 0));
    assert!(clinica.registrar_trabajo(&ajeno).is_err());
    assert!(clinica.agregar_dentista(dentista(1)).is_err());
}
