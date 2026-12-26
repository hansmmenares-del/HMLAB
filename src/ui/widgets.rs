//! Componentes visuales mínimos dibujados con macroquad.

use macroquad::prelude::*;
use macroquad::text::TextParams;

pub const FONDO: Color = Color::new(0.957, 0.965, 0.973, 1.0);
pub const BLANCO: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const BORDE: Color = Color::new(0.80, 0.84, 0.88, 1.0);
pub const TEXTO: Color = Color::new(0.125, 0.196, 0.278, 1.0);
pub const TEXTO_SUAVE: Color = Color::new(0.40, 0.46, 0.54, 1.0);
pub const AZUL: Color = Color::new(0.14, 0.36, 0.52, 1.0);
pub const ROJO: Color = Color::new(0.71, 0.14, 0.09, 1.0);
pub const VERDE: Color = Color::new(0.15, 0.45, 0.25, 1.0);
pub const SELECCION: Color = Color::new(0.86, 0.92, 0.98, 1.0);
pub const GRIS_CAMPO: Color = Color::new(0.90, 0.92, 0.94, 1.0);

pub fn texto(contenido: &str, x: f32, y: f32, tam: f32, color: Color, font: &Font) {
    draw_text_ex(
        contenido,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: tam as u16,
            font_scale: 1.0,
            font_scale_aspect: 1.0,
            color,
            rotation: 0.0,
        },
    );
}

pub fn ancho_texto(contenido: &str, tam: f32, font: &Font) -> f32 {
    measure_text(contenido, Some(font), tam as u16, 1.0).width
}

pub fn dentro(rect: Rect, punto: (f32, f32)) -> bool {
    punto.0 >= rect.x
        && punto.0 <= rect.x + rect.w
        && punto.1 >= rect.y
        && punto.1 <= rect.y + rect.h
}

pub fn recortar_texto(contenido: &str, ancho_max: f32, tam: f32, font: &Font) -> String {
    if ancho_texto(contenido, tam, font) <= ancho_max {
        return contenido.to_string();
    }
    let mut resultado = contenido.to_string();
    while !resultado.is_empty()
        && ancho_texto(&format!("{resultado}..."), tam, font) > ancho_max
    {
        resultado.pop();
    }
    format!("{resultado}...")
}

pub fn envolver_lineas(
    contenido: &str,
    ancho_max: f32,
    tam: f32,
    font: &Font,
) -> Vec<String> {
    let mut lineas = Vec::new();
    for parrafo in contenido.lines() {
        if parrafo.trim().is_empty() {
            lineas.push(String::new());
            continue;
        }
        let mut actual = String::new();
        for palabra in parrafo.split_whitespace() {
            let candidato = if actual.is_empty() {
                palabra.to_string()
            } else {
                format!("{actual} {palabra}")
            };
            if actual.is_empty() || ancho_texto(&candidato, tam, font) <= ancho_max {
                actual = candidato;
            } else {
                lineas.push(actual);
                actual = palabra.to_string();
            }
        }
        lineas.push(actual);
    }
    if lineas.is_empty() {
        lineas.push(String::new());
    }
    lineas
}

pub fn panel(rect: Rect) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, BLANCO);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDE);
}

pub fn modal(rect: Rect) {
    draw_rectangle(
        rect.x + 4.0,
        rect.y + 4.0,
        rect.w,
        rect.h,
        Color::new(0.0, 0.0, 0.0, 0.15),
    );
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, BLANCO);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, BORDE);
}

/// Botón principal con fondo de color. Devuelve `true` si se hizo clic.
pub fn boton(rect: Rect, etiqueta: &str, font: &Font, habilitado: bool, color: Color) -> bool {
    let mouse: (f32, f32) = mouse_position().into();
    let hover = habilitado && dentro(rect, mouse);
    let fondo = if !habilitado {
        Color::new(0.78, 0.80, 0.83, 1.0)
    } else if hover {
        Color::new(color.r * 0.85, color.g * 0.85, color.b * 0.85, 1.0)
    } else {
        color
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fondo);
    let tam = 15.0;
    let recortado = recortar_texto(etiqueta, rect.w - 12.0, tam, font);
    let ancho = ancho_texto(&recortado, tam, font);
    let color_texto = if habilitado {
        BLANCO
    } else {
        Color::new(0.45, 0.47, 0.50, 1.0)
    };
    texto(
        &recortado,
        rect.x + (rect.w - ancho) / 2.0,
        rect.y + rect.h * 0.68,
        tam,
        color_texto,
        font,
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}

/// Botón secundario blanco con borde. Devuelve `true` si se hizo clic.
pub fn boton_secundario(
    rect: Rect,
    etiqueta: &str,
    font: &Font,
    habilitado: bool,
) -> bool {
    let mouse: (f32, f32) = mouse_position().into();
    let hover = habilitado && dentro(rect, mouse);
    let fondo = if !habilitado {
        GRIS_CAMPO
    } else if hover {
        SELECCION
    } else {
        BLANCO
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fondo);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDE);
    let tam = 15.0;
    let recortado = recortar_texto(etiqueta, rect.w - 12.0, tam, font);
    let ancho = ancho_texto(&recortado, tam, font);
    let color_texto = if habilitado { TEXTO } else { TEXTO_SUAVE };
    texto(
        &recortado,
        rect.x + (rect.w - ancho) / 2.0,
        rect.y + rect.h * 0.68,
        tam,
        color_texto,
        font,
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}

/// Dibuja un campo de texto con etiqueta y procesa el teclado si está enfocado.
/// Devuelve `true` si el usuario hizo clic sobre el campo.
pub fn campo_texto(
    rect: Rect,
    etiqueta: &str,
    valor: &mut String,
    enfocado: bool,
    habilitado: bool,
    font: &Font,
) -> bool {
    texto(etiqueta, rect.x, rect.y - 6.0, 13.0, TEXTO_SUAVE, font);
    let mouse: (f32, f32) = mouse_position().into();
    let clic = habilitado
        && dentro(rect, mouse)
        && is_mouse_button_pressed(MouseButton::Left);

    if enfocado && habilitado {
        while let Some(caracter) = get_char_pressed() {
            if !caracter.is_control() {
                valor.push(caracter);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            valor.pop();
        }
    }

    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if habilitado { BLANCO } else { GRIS_CAMPO },
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if enfocado && habilitado { 2.0 } else { 1.0 },
        if enfocado && habilitado { AZUL } else { BORDE },
    );

    let tam = 15.0;
    let visible = recortar_texto(valor, rect.w - 16.0, tam, font);
    let color_texto = if habilitado { TEXTO } else { TEXTO_SUAVE };
    texto(
        &visible,
        rect.x + 8.0,
        rect.y + rect.h * 0.68,
        tam,
        color_texto,
        font,
    );
    if enfocado && habilitado {
        let x_cursor = rect.x + 8.0 + ancho_texto(&visible, tam, font) + 2.0;
        draw_line(
            x_cursor,
            rect.y + 6.0,
            x_cursor,
            rect.y + rect.h - 6.0,
            1.5,
            AZUL,
        );
    }
    clic
}
