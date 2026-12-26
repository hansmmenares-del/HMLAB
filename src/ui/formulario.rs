//! Ventana modal del formulario de creación y edición de trabajos.

use chrono::NaiveDate;
use macroquad::prelude::*;

use crate::controller::{DatosFormularioTrabajo, SecondaryController};
use crate::model::constants::{EstadoTrabajo, TipoEstructura, TipoMaterial};
use crate::ui::widgets::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Campo {
    Codigo,
    Fecha,
    Hora,
    Descripcion,
    Indicaciones,
    IdPaciente,
    IdentPaciente,
    NombrePaciente,
    IdClinica,
    NombreClinica,
    DireccionClinica,
    ComunaClinica,
    IdDentista,
    NombreDentista,
    IdTrabajador,
    Responsable,
    Telefono,
    Cantidad,
    Valor,
}

impl Campo {
    const ORDEN: [Campo; 19] = [
        Campo::Codigo,
        Campo::Fecha,
        Campo::Hora,
        Campo::Descripcion,
        Campo::Indicaciones,
        Campo::IdPaciente,
        Campo::IdentPaciente,
        Campo::NombrePaciente,
        Campo::IdClinica,
        Campo::NombreClinica,
        Campo::DireccionClinica,
        Campo::ComunaClinica,
        Campo::IdDentista,
        Campo::NombreDentista,
        Campo::IdTrabajador,
        Campo::Responsable,
        Campo::Telefono,
        Campo::Cantidad,
        Campo::Valor,
    ];

    fn siguiente(self) -> Campo {
        let indice = Self::ORDEN.iter().position(|c| *c == self).unwrap_or(0);
        Self::ORDEN[(indice + 1) % Self::ORDEN.len()]
    }
}

pub enum AccionFormulario {
    Ninguna,
    Cancelar,
    Limpiar,
    Guardar,
}

pub struct FormularioUi {
    pub controller: SecondaryController,
    pub datos: DatosFormularioTrabajo,
    pub fecha_texto: String,
    pub foco: Option<Campo>,
    pub error_local: Option<String>,
}

impl FormularioUi {
    pub fn nuevo() -> Self {
        let controller = SecondaryController::new();
        let datos = DatosFormularioTrabajo::nuevo();
        let fecha_texto = datos
            .fecha_retiro
            .map(|fecha| fecha.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        Self {
            controller,
            datos,
            fecha_texto,
            foco: None,
            error_local: None,
        }
    }

    pub fn desde_trabajo(controller: SecondaryController, datos: DatosFormularioTrabajo) -> Self {
        let fecha_texto = datos
            .fecha_retiro
            .map(|fecha| fecha.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        Self {
            controller,
            datos,
            fecha_texto,
            foco: None,
            error_local: None,
        }
    }

    pub fn limpiar(&mut self) {
        self.datos = self.controller.on_limpiar();
        self.fecha_texto = self
            .datos
            .fecha_retiro
            .map(|fecha| fecha.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        self.foco = None;
        self.error_local = None;
    }

    /// Interpreta la fecha de texto antes de guardar. Devuelve `true` si es válida.
    pub fn preparar_guardado(&mut self) -> bool {
        match NaiveDate::parse_from_str(self.fecha_texto.trim(), "%Y-%m-%d") {
            Ok(fecha) => {
                self.datos.fecha_retiro = Some(fecha);
                self.error_local = None;
                true
            }
            Err(_) => {
                self.error_local =
                    Some("Fecha invalida. Use el formato AAAA-MM-DD.".to_string());
                false
            }
        }
    }

    pub fn mensaje(&self) -> String {
        if let Some(error) = &self.error_local {
            error.clone()
        } else {
            self.controller.mensaje().to_string()
        }
    }
}

fn si_tipo(datos: &DatosFormularioTrabajo, valor: &str) -> bool {
    datos.tipo.as_deref() == Some(valor)
}

fn ciclar_material(actual: Option<&str>) -> String {
    let materiales = TipoMaterial::TODOS;
    match actual
        .and_then(|texto| materiales.iter().position(|m| m.nombre() == texto))
    {
        Some(indice) => materiales[(indice + 1) % materiales.len()].nombre().to_string(),
        None => materiales[0].nombre().to_string(),
    }
}

fn ciclar_estructura(actual: Option<&str>) -> String {
    let estructuras = TipoEstructura::TODAS;
    match actual
        .and_then(|texto| estructuras.iter().position(|e| e.nombre() == texto))
    {
        Some(indice) => estructuras[(indice + 1) % estructuras.len()].nombre().to_string(),
        None => estructuras[0].nombre().to_string(),
    }
}

fn ciclar_estado(actual: Option<EstadoTrabajo>) -> EstadoTrabajo {
    let estados = EstadoTrabajo::TODOS;
    match actual.and_then(|estado| estados.iter().position(|e| *e == estado)) {
        Some(indice) => estados[(indice + 1) % estados.len()],
        None => estados[0],
    }
}

pub fn dibujar(formulario: &mut FormularioUi, font: &Font) -> AccionFormulario {
    let rect_modal = Rect::new(30.0, 20.0, 1120.0, 720.0);
    modal(rect_modal);

    let titulo = formulario.controller.titulo().to_string();
    let subtitulo = formulario.controller.subtitulo().to_string();
    texto(&titulo, 55.0, 56.0, 24.0, TEXTO, font);
    if !subtitulo.is_empty() {
        let ancho = ancho_texto(&subtitulo, 15.0, font);
        texto(&subtitulo, 1100.0 - ancho, 54.0, 15.0, TEXTO_SUAVE, font);
    }

    let col1 = 55.0;
    let col2 = 320.0;
    let col3 = 585.0;
    let col4 = 850.0;
    let ancho_campo = 245.0;
    let ancho_doble = 510.0;
    let alto_campo = 30.0;
    let y1 = 105.0;
    let y2 = 169.0;
    let y3 = 233.0;
    let y4 = 297.0;
    let y5 = 361.0;
    let y6 = 425.0;
    let y7 = 489.0;

    let mut foco = formulario.foco;
    let mut clic_en_otro_campo = false;
    let es_edicion = formulario.controller.trabajo_editar_id().is_some();

    // -------- Fila 1: código, fecha, hora, estado --------
    if campo_texto(
        Rect::new(col1, y1, ancho_campo, alto_campo),
        "Codigo (LAB-000001)",
        &mut formulario.datos.codigo,
        foco == Some(Campo::Codigo),
        !es_edicion,
        font,
    ) {
        foco = Some(Campo::Codigo);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col2, y1, ancho_campo, alto_campo),
        "Fecha retiro (AAAA-MM-DD)",
        &mut formulario.fecha_texto,
        foco == Some(Campo::Fecha),
        true,
        font,
    ) {
        foco = Some(Campo::Fecha);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col3, y1, ancho_campo, alto_campo),
        "Hora (HH:MM)",
        &mut formulario.datos.hora_retiro,
        foco == Some(Campo::Hora),
        true,
        font,
    ) {
        foco = Some(Campo::Hora);
        clic_en_otro_campo = true;
    }
    let rect_estado = Rect::new(col4, y1, ancho_campo, alto_campo);
    texto("Estado (clic para cambiar)", rect_estado.x, rect_estado.y - 6.0, 13.0, TEXTO_SUAVE, font);
    let etiqueta_estado = formulario
        .datos
        .estado_trabajo
        .map(|estado| format!("Estado: {}", estado.nombre()))
        .unwrap_or_else(|| "Estado: (elegir)".to_string());
    if boton_secundario(rect_estado, &etiqueta_estado, font, true) {
        formulario.datos.estado_trabajo =
            Some(ciclar_estado(formulario.datos.estado_trabajo));
        clic_en_otro_campo = true;
    }

    // -------- Fila 2: descripción e indicaciones --------
    if campo_texto(
        Rect::new(col1, y2, ancho_doble, alto_campo),
        "Descripcion *",
        &mut formulario.datos.descripcion,
        foco == Some(Campo::Descripcion),
        true,
        font,
    ) {
        foco = Some(Campo::Descripcion);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col3, y2, ancho_doble, alto_campo),
        "Indicaciones especiales",
        &mut formulario.datos.indicaciones,
        foco == Some(Campo::Indicaciones),
        true,
        font,
    ) {
        foco = Some(Campo::Indicaciones);
        clic_en_otro_campo = true;
    }

    // -------- Fila 3: paciente --------
    if campo_texto(
        Rect::new(col1, y3, ancho_campo, alto_campo),
        "ID paciente *",
        &mut formulario.datos.id_paciente,
        foco == Some(Campo::IdPaciente),
        true,
        font,
    ) {
        foco = Some(Campo::IdPaciente);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col2, y3, ancho_campo, alto_campo),
        "Identificador clinica paciente *",
        &mut formulario.datos.identificador_paciente,
        foco == Some(Campo::IdentPaciente),
        true,
        font,
    ) {
        foco = Some(Campo::IdentPaciente);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col3, y3, ancho_doble, alto_campo),
        "Nombre paciente *",
        &mut formulario.datos.nombre_paciente,
        foco == Some(Campo::NombrePaciente),
        true,
        font,
    ) {
        foco = Some(Campo::NombrePaciente);
        clic_en_otro_campo = true;
    }

    // -------- Fila 4: clínica --------
    if campo_texto(
        Rect::new(col1, y4, ancho_campo, alto_campo),
        "ID clinica *",
        &mut formulario.datos.id_clinica,
        foco == Some(Campo::IdClinica),
        true,
        font,
    ) {
        foco = Some(Campo::IdClinica);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col2, y4, ancho_campo, alto_campo),
        "Razon social clinica *",
        &mut formulario.datos.nombre_clinica,
        foco == Some(Campo::NombreClinica),
        true,
        font,
    ) {
        foco = Some(Campo::NombreClinica);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col3, y4, ancho_campo, alto_campo),
        "Direccion clinica",
        &mut formulario.datos.direccion_clinica,
        foco == Some(Campo::DireccionClinica),
        true,
        font,
    ) {
        foco = Some(Campo::DireccionClinica);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col4, y4, ancho_campo, alto_campo),
        "Comuna clinica",
        &mut formulario.datos.comuna_clinica,
        foco == Some(Campo::ComunaClinica),
        true,
        font,
    ) {
        foco = Some(Campo::ComunaClinica);
        clic_en_otro_campo = true;
    }

    // -------- Fila 5: dentista y responsable --------
    if campo_texto(
        Rect::new(col1, y5, ancho_campo, alto_campo),
        "ID dentista *",
        &mut formulario.datos.id_dentista,
        foco == Some(Campo::IdDentista),
        true,
        font,
    ) {
        foco = Some(Campo::IdDentista);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col2, y5, ancho_campo, alto_campo),
        "Nombre dentista *",
        &mut formulario.datos.nombre_dentista,
        foco == Some(Campo::NombreDentista),
        true,
        font,
    ) {
        foco = Some(Campo::NombreDentista);
        clic_en_otro_campo = true;
    }
    let rect_tipo_responsable = Rect::new(col3, y5, ancho_campo, alto_campo);
    texto(
        "Responsable retiro (clic para cambiar)",
        rect_tipo_responsable.x,
        rect_tipo_responsable.y - 6.0,
        13.0,
        TEXTO_SUAVE,
        font,
    );
    let etiqueta_responsable = formulario
        .datos
        .tipo_responsable
        .as_deref()
        .map(|tipo| format!("Tipo: {tipo}"))
        .unwrap_or_else(|| "Tipo: (elegir)".to_string());
    if boton_secundario(rect_tipo_responsable, &etiqueta_responsable, font, true) {
        formulario.datos.tipo_responsable = match formulario.datos.tipo_responsable.as_deref() {
            Some("TRABAJADOR") => Some("EXTERNO".to_string()),
            _ => Some("TRABAJADOR".to_string()),
        };
        clic_en_otro_campo = true;
    }

    let es_trabajador = formulario.datos.tipo_responsable.as_deref() == Some("TRABAJADOR");
    let es_externo = formulario.datos.tipo_responsable.as_deref() == Some("EXTERNO");
    if campo_texto(
        Rect::new(col4, y5, ancho_campo, alto_campo),
        "ID trabajador (si TRABAJADOR)",
        &mut formulario.datos.id_trabajador,
        foco == Some(Campo::IdTrabajador),
        es_trabajador,
        font,
    ) {
        foco = Some(Campo::IdTrabajador);
        clic_en_otro_campo = true;
    }

    // -------- Fila 6: responsable, teléfono, tipo de prótesis, material/estructura --------
    if campo_texto(
        Rect::new(col1, y6, ancho_campo, alto_campo),
        "Nombre responsable / externo *",
        &mut formulario.datos.responsable,
        foco == Some(Campo::Responsable),
        true,
        font,
    ) {
        foco = Some(Campo::Responsable);
        clic_en_otro_campo = true;
    }
    if campo_texto(
        Rect::new(col2, y6, ancho_campo, alto_campo),
        "Telefono externo (si EXTERNO)",
        &mut formulario.datos.telefono_responsable,
        foco == Some(Campo::Telefono),
        es_externo,
        font,
    ) {
        foco = Some(Campo::Telefono);
        clic_en_otro_campo = true;
    }

    let rect_tipo_protesis = Rect::new(col3, y6, ancho_campo, alto_campo);
    texto(
        "Tipo protesis (clic para cambiar)",
        rect_tipo_protesis.x,
        rect_tipo_protesis.y - 6.0,
        13.0,
        TEXTO_SUAVE,
        font,
    );
    let etiqueta_tipo = match formulario.datos.tipo.as_deref() {
        Some("Prótesis fija") => "Tipo: Protesis fija",
        Some("Prótesis removible") => "Tipo: Protesis removible",
        _ => "Tipo: (elegir)",
    };
    if boton_secundario(rect_tipo_protesis, etiqueta_tipo, font, true) {
        formulario.datos.tipo = match formulario.datos.tipo.as_deref() {
            Some("Prótesis fija") => Some("Prótesis removible".to_string()),
            Some("Prótesis removible") => Some("Prótesis fija".to_string()),
            _ => Some("Prótesis fija".to_string()),
        };
        clic_en_otro_campo = true;
    }

    let es_fija = si_tipo(&formulario.datos, "Prótesis fija");
    let es_removible = si_tipo(&formulario.datos, "Prótesis removible");

    let rect_detalle = Rect::new(col4, y6, ancho_campo, alto_campo);
    texto(
        if es_removible {
            "Estructura (clic para cambiar)"
        } else {
            "Material (clic para cambiar)"
        },
        rect_detalle.x,
        rect_detalle.y - 6.0,
        13.0,
        TEXTO_SUAVE,
        font,
    );
    let etiqueta_detalle = if es_removible {
        formulario
            .datos
            .estructura
            .as_deref()
            .map(|valor| format!("Estructura: {valor}"))
            .unwrap_or_else(|| "Estructura: (elegir)".to_string())
    } else {
        formulario
            .datos
            .material
            .as_deref()
            .map(|valor| format!("Material: {valor}"))
            .unwrap_or_else(|| "Material: (elegir)".to_string())
    };
    if boton_secundario(rect_detalle, &etiqueta_detalle, font, es_fija || es_removible) {
        if es_removible {
            formulario.datos.estructura =
                Some(ciclar_estructura(formulario.datos.estructura.as_deref()));
        } else {
            formulario.datos.material =
                Some(ciclar_material(formulario.datos.material.as_deref()));
        }
        clic_en_otro_campo = true;
    }

    // -------- Fila 7: cantidad y valor unitario --------
    let cantidad_ref = if es_removible {
        &mut formulario.datos.cantidad_removible
    } else {
        &mut formulario.datos.cantidad_fija
    };
    if campo_texto(
        Rect::new(col1, y7, ancho_campo, alto_campo),
        "Cantidad (1 a 14) *",
        cantidad_ref,
        foco == Some(Campo::Cantidad),
        es_fija || es_removible,
        font,
    ) {
        foco = Some(Campo::Cantidad);
        clic_en_otro_campo = true;
    }
    let valor_ref = if es_removible {
        &mut formulario.datos.valor_removible
    } else {
        &mut formulario.datos.valor_fija
    };
    if campo_texto(
        Rect::new(col2, y7, ancho_campo, alto_campo),
        "Valor unitario *",
        valor_ref,
        foco == Some(Campo::Valor),
        es_fija || es_removible,
        font,
    ) {
        foco = Some(Campo::Valor);
        clic_en_otro_campo = true;
    }

    texto(
        "Elija primero el tipo de protesis. La fecha usa AAAA-MM-DD.",
        col3,
        y7 + 12.0,
        13.0,
        TEXTO_SUAVE,
        font,
    );
    texto(
        "La hora usa HH:MM. Estado se cambia con el boton.",
        col3,
        y7 + 32.0,
        13.0,
        TEXTO_SUAVE,
        font,
    );

    // Navegación con teclado (Tab) y cierre con Escape.
    if is_key_pressed(KeyCode::Escape) {
        return AccionFormulario::Cancelar;
    }
    if is_key_pressed(KeyCode::Tab) {
        foco = Some(match foco {
            Some(campo) => campo.siguiente(),
            None => Campo::ORDEN[0],
        });
        clic_en_otro_campo = true;
    }
    if let Some(campo_foco) = foco {
        if matches!(campo_foco, Campo::Telefono) && !es_externo {
            foco = Some(Campo::Responsable);
        }
        if matches!(campo_foco, Campo::IdTrabajador) && !es_trabajador {
            foco = Some(Campo::Responsable);
        }
    }
    if clic_en_otro_campo {
        formulario.error_local = None;
    }
    formulario.foco = foco;

    // Mensaje de error o estado.
    let mensaje = formulario.mensaje();
    if !mensaje.is_empty() {
        let recortado = recortar_texto(&mensaje, 1040.0, 15.0, font);
        let color_mensaje = if mensaje == "Formulario limpiado." {
            TEXTO_SUAVE
        } else {
            ROJO
        };
        texto(&recortado, 55.0, 590.0, 15.0, color_mensaje, font);
    }

    let mut accion = AccionFormulario::Ninguna;
    let rect_guardar = Rect::new(55.0, 640.0, 190.0, 40.0);
    let etiqueta_guardar = formulario.controller.texto_boton_guardar().to_string();
    if boton(rect_guardar, &etiqueta_guardar, font, true, AZUL) {
        accion = AccionFormulario::Guardar;
    }
    if boton_secundario(Rect::new(260.0, 640.0, 150.0, 40.0), "Limpiar", font, true) {
        accion = AccionFormulario::Limpiar;
    }
    if boton_secundario(Rect::new(425.0, 640.0, 150.0, 40.0), "Cancelar", font, true) {
        accion = AccionFormulario::Cancelar;
    }

    accion
}
