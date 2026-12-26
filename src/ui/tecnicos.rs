//! Ventana modal para asignar, reemplazar y quitar técnicos de un trabajo.

use macroquad::prelude::*;

use crate::controller::TerciaryController;
use crate::ui::widgets::*;

pub enum AccionTecnicos {
    Ninguna,
    Cerrar,
}

pub struct ModalTecnicos {
    pub controller: TerciaryController,
    pub trabajo_id: i32,
    pub asignado_sel: Option<i32>,
    pub disponible_sel: Option<i32>,
}

impl ModalTecnicos {
    pub fn nuevo(trabajo_id: i32) -> Self {
        let mut controller = TerciaryController::new();
        let _ = controller.inicializar();
        controller.seleccionar_trabajo(Some(trabajo_id));
        Self {
            controller,
            trabajo_id,
            asignado_sel: None,
            disponible_sel: None,
        }
    }
}

fn dibujar_lista(
    rect: Rect,
    titulo: &str,
    items: &[(i32, String)],
    seleccionado: Option<i32>,
    font: &Font,
) -> Option<i32> {
    texto(titulo, rect.x, rect.y - 8.0, 14.0, TEXTO_SUAVE, font);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, BLANCO);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDE);
    let mut clic = None;
    if items.is_empty() {
        texto("(ninguno)", rect.x + 8.0, rect.y + 22.0, 14.0, TEXTO_SUAVE, font);
        return None;
    }
    let mouse: (f32, f32) = mouse_position().into();
    for (indice, (id, etiqueta)) in items.iter().enumerate() {
        let y = rect.y + 4.0 + indice as f32 * 28.0;
        if y + 28.0 > rect.y + rect.h {
            break;
        }
        let fila = Rect::new(rect.x + 2.0, y, rect.w - 4.0, 28.0);
        if seleccionado == Some(*id) {
            draw_rectangle(fila.x, fila.y, fila.w, fila.h, SELECCION);
        }
        let recortado = recortar_texto(etiqueta, fila.w - 12.0, 14.0, font);
        texto(&recortado, fila.x + 6.0, fila.y + 19.0, 14.0, TEXTO, font);
        if dentro(fila, mouse) && is_mouse_button_pressed(MouseButton::Left) {
            clic = Some(*id);
        }
    }
    clic
}

pub fn dibujar(modal_tecnicos: &mut ModalTecnicos, font: &Font) -> AccionTecnicos {
    let rect_modal = Rect::new(190.0, 90.0, 800.0, 580.0);
    modal(rect_modal);

    let codigo = modal_tecnicos
        .controller
        .trabajo_seleccionado()
        .map(|trabajo| trabajo.codigo().to_string())
        .unwrap_or_else(|| "(sin trabajo)".to_string());
    texto("Gestion de tecnicos", 210.0, 128.0, 22.0, TEXTO, font);
    texto(
        &format!("Trabajo: {codigo}"),
        210.0,
        152.0,
        15.0,
        TEXTO_SUAVE,
        font,
    );
    let etiqueta_cantidad = modal_tecnicos.controller.etiqueta_cantidad();
    let ancho_cantidad = ancho_texto(&etiqueta_cantidad, 15.0, font);
    texto(
        &etiqueta_cantidad,
        970.0 - ancho_cantidad,
        152.0,
        15.0,
        TEXTO_SUAVE,
        font,
    );

    let asignados: Vec<(i32, String)> = modal_tecnicos
        .controller
        .tecnicos_asignados()
        .iter()
        .map(|t| (t.id(), format!("ID {} - {}", t.id(), t.nombre_completo())))
        .collect();
    let disponibles: Vec<(i32, String)> = modal_tecnicos
        .controller
        .tecnicos_disponibles()
        .iter()
        .map(|t| (t.id(), format!("ID {} - {}", t.id(), t.nombre_completo())))
        .collect();

    let rect_asignados = Rect::new(210.0, 185.0, 250.0, 370.0);
    let rect_disponibles = Rect::new(480.0, 185.0, 250.0, 370.0);
    if let Some(id) = dibujar_lista(
        rect_asignados,
        "Tecnicos asignados",
        &asignados,
        modal_tecnicos.asignado_sel,
        font,
    ) {
        modal_tecnicos.asignado_sel = Some(id);
    }
    if let Some(id) = dibujar_lista(
        rect_disponibles,
        "Tecnicos disponibles (TECNICO)",
        &disponibles,
        modal_tecnicos.disponible_sel,
        font,
    ) {
        modal_tecnicos.disponible_sel = Some(id);
    }

    // Limpiar selecciones que ya no existen.
    if let Some(id) = modal_tecnicos.asignado_sel {
        if !asignados.iter().any(|(tecnico_id, _)| *tecnico_id == id) {
            modal_tecnicos.asignado_sel = None;
        }
    }
    if let Some(id) = modal_tecnicos.disponible_sel {
        if !disponibles.iter().any(|(tecnico_id, _)| *tecnico_id == id) {
            modal_tecnicos.disponible_sel = None;
        }
    }

    let x_botones = 750.0;
    let ancho_boton = 220.0;
    let alto_boton = 36.0;

    let puede_agregar = modal_tecnicos.disponible_sel.is_some();
    if boton(
        Rect::new(x_botones, 185.0, ancho_boton, alto_boton),
        "Agregar seleccionado",
        font,
        puede_agregar,
        AZUL,
    ) {
        if let Some(tecnico_id) = modal_tecnicos.disponible_sel {
            let trabajo_id = modal_tecnicos.trabajo_id;
            let _ = modal_tecnicos
                .controller
                .on_agregar_tecnico(trabajo_id, tecnico_id);
            modal_tecnicos.asignado_sel = None;
        }
    }

    let puede_reemplazar = modal_tecnicos.asignado_sel.is_some()
        && modal_tecnicos.disponible_sel.is_some();
    if boton(
        Rect::new(x_botones, 231.0, ancho_boton, alto_boton),
        "Reemplazar asignado",
        font,
        puede_reemplazar,
        AZUL,
    ) {
        if let (Some(actual), Some(nuevo)) = (
            modal_tecnicos.asignado_sel,
            modal_tecnicos.disponible_sel,
        ) {
            let trabajo_id = modal_tecnicos.trabajo_id;
            let _ = modal_tecnicos.controller.on_reemplazar_tecnico(
                trabajo_id, actual, nuevo,
            );
            modal_tecnicos.asignado_sel = None;
        }
    }

    let puede_quitar = modal_tecnicos.asignado_sel.is_some();
    if boton(
        Rect::new(x_botones, 277.0, ancho_boton, alto_boton),
        "Quitar asignado",
        font,
        puede_quitar,
        ROJO,
    ) {
        if let Some(tecnico_id) = modal_tecnicos.asignado_sel {
            let trabajo_id = modal_tecnicos.trabajo_id;
            let _ = modal_tecnicos
                .controller
                .on_eliminar_tecnico(trabajo_id, tecnico_id);
            modal_tecnicos.asignado_sel = None;
        }
    }

    let mensaje = modal_tecnicos.controller.mensaje().to_string();
    if !mensaje.is_empty() {
        let recortado = recortar_texto(&mensaje, 700.0, 15.0, font);
        texto(&recortado, 210.0, 590.0, 15.0, TEXTO, font);
    }

    if boton_secundario(
        Rect::new(x_botones, 610.0, ancho_boton, alto_boton),
        "Cerrar",
        font,
        true,
    ) || is_key_pressed(KeyCode::Escape)
    {
        return AccionTecnicos::Cerrar;
    }

    AccionTecnicos::Ninguna
}
