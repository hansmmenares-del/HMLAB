//! Interfaz gráfica mínima con macroquad para gestionar trabajos dentales.

mod formulario;
mod tecnicos;
mod widgets;

use macroquad::prelude::*;

use crate::controller::PrimaryController;
use crate::model::constants::EstadoTrabajo;
use crate::ui::formulario::{AccionFormulario, FormularioUi};
use crate::ui::tecnicos::{AccionTecnicos, ModalTecnicos};
use crate::ui::widgets::*;

enum Modo {
    Lista,
    Formulario(Box<FormularioUi>),
    Tecnicos(Box<ModalTecnicos>),
    Info { codigo: String, texto: String },
    ConfirmarEliminar { id: i32, codigo: String },
}

struct App {
    primary: PrimaryController,
    modo: Modo,
    busqueda_ui: String,
    foco_busqueda: bool,
    scroll: usize,
    mensaje_ui: String,
}

pub async fn run() {
    let font = cargar_fuente().await;
    let mut app = App::new();
    loop {
        app.actualizar(&font);
        next_frame().await;
    }
}

async fn cargar_fuente() -> Font {
    for ruta in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ] {
        if std::path::Path::new(ruta).is_file() {
            if let Ok(fuente) = load_ttf_font(ruta).await {
                return fuente;
            }
        }
    }
    Font::default()
}

impl App {
    fn new() -> Self {
        let mut primary = PrimaryController::new();
        let _ = primary.inicializar();
        Self {
            primary,
            modo: Modo::Lista,
            busqueda_ui: String::new(),
            foco_busqueda: false,
            scroll: 0,
            mensaje_ui: String::new(),
        }
    }

    fn actualizar(&mut self, font: &Font) {
        let hay_modal = !matches!(self.modo, Modo::Lista);
        self.dibujar_base(font, !hay_modal);

        let modo = std::mem::replace(&mut self.modo, Modo::Lista);
        match modo {
            Modo::Lista => {}
            Modo::Formulario(mut form) => match formulario::dibujar(&mut form, font) {
                AccionFormulario::Ninguna => {
                    self.modo = Modo::Formulario(form);
                }
                AccionFormulario::Limpiar => {
                    form.limpiar();
                    self.modo = Modo::Formulario(form);
                }
                AccionFormulario::Cancelar => {}
                AccionFormulario::Guardar => {
                    if !form.preparar_guardado() {
                        self.modo = Modo::Formulario(form);
                    } else {
                        let id_edicion = form.controller.trabajo_editar_id();
                        match form.controller.on_registrar(&form.datos) {
                            Ok(()) => {
                                let _ = self.primary.recargar();
                                if let Some(id) = id_edicion {
                                    self.primary.seleccionar(Some(id));
                                }
                                self.mensaje_ui =
                                    "Trabajo guardado correctamente.".to_string();
                            }
                            Err(_) => {
                                self.modo = Modo::Formulario(form);
                            }
                        }
                    }
                }
            },
            Modo::Tecnicos(mut tecnicos) => match tecnicos::dibujar(&mut tecnicos, font) {
                AccionTecnicos::Ninguna => {
                    self.modo = Modo::Tecnicos(tecnicos);
                }
                AccionTecnicos::Cerrar => {
                    let trabajo_id = tecnicos.trabajo_id;
                    let _ = self.primary.recargar();
                    self.primary.seleccionar(Some(trabajo_id));
                }
            },
            Modo::Info { codigo, texto } => {
                if !dibujar_info(&codigo, &texto, font) {
                    self.modo = Modo::Info { codigo, texto };
                }
            }
            Modo::ConfirmarEliminar { id, codigo } => {
                match dibujar_confirmacion(&codigo, font) {
                    None => {
                        self.modo = Modo::ConfirmarEliminar { id, codigo };
                    }
                    Some(false) => {}
                    Some(true) => {
                        self.mensaje_ui.clear();
                        self.primary.seleccionar(Some(id));
                        let _ = self.primary.on_eliminar_seleccion();
                    }
                }
            }
        }
    }

    fn dibujar_base(&mut self, font: &Font, interactivo: bool) {
        clear_background(FONDO);

        let filtro_estado = self.primary.filtro_estado();
        let seleccionado = self.primary.seleccionado().cloned();
        let seleccionado_id = self.primary.seleccionado_id();
        let capacidad_activa = self.primary.capacidad_activa();
        let capacidad_maxima = self.primary.capacidad_maxima();
        let total_visibles = self.primary.total_visibles();
        let total_registros = self.primary.trabajos().len();
        let mensaje_controlador = self.primary.mensaje().to_string();
        let filas: Vec<(i32, String, String, String, String, String, String)> = self
            .primary
            .trabajos_filtrados()
            .into_iter()
            .map(|trabajo| {
                (
                    trabajo.id(),
                    trabajo.codigo().to_string(),
                    trabajo.paciente().nombre_completo().to_string(),
                    trabajo.clinica().razon_social().to_string(),
                    trabajo.tipo().to_string(),
                    trabajo.estado().nombre().to_string(),
                    format!("${}", trabajo.calcular_precio()),
                )
            })
            .collect();

        // -------- Encabezado --------
        texto("Laboratorio Dental", 20.0, 38.0, 26.0, TEXTO, font);
        texto(
            "Gestion de trabajos - MariaDB",
            258.0,
            37.0,
            14.0,
            TEXTO_SUAVE,
            font,
        );

        // -------- Controles superiores --------
        let rect_busqueda = Rect::new(20.0, 64.0, 290.0, 32.0);
        let clic_busqueda = campo_texto(
            rect_busqueda,
            "Buscar (codigo, paciente o clinica)",
            &mut self.busqueda_ui,
            self.foco_busqueda && interactivo,
            true,
            font,
        );
        if interactivo {
            if clic_busqueda {
                self.foco_busqueda = true;
            }
            if self.foco_busqueda
                && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape))
            {
                self.foco_busqueda = false;
            }
            self.primary.establecer_busqueda(&self.busqueda_ui);
        }

        let clic_limpiar = boton_secundario(
            Rect::new(320.0, 64.0, 130.0, 32.0),
            "Limpiar filtros",
            font,
            true,
        ) && interactivo;

        let etiqueta_estado = match filtro_estado {
            Some(estado) => format!("Estado: {}", estado.nombre()),
            None => "Estado: Todos".to_string(),
        };
        let clic_estado = boton_secundario(
            Rect::new(460.0, 64.0, 180.0, 32.0),
            &etiqueta_estado,
            font,
            true,
        ) && interactivo;

        let clic_recargar = boton_secundario(
            Rect::new(650.0, 64.0, 100.0, 32.0),
            "Recargar",
            font,
            true,
        ) && interactivo;

        let clic_nuevo = boton(
            Rect::new(760.0, 64.0, 140.0, 32.0),
            "Nuevo trabajo",
            font,
            true,
            AZUL,
        ) && interactivo;

        let etiqueta_capacidad = format!("Activos: {} / {}", capacidad_activa, capacidad_maxima);
        let ancho_capacidad = ancho_texto(&etiqueta_capacidad, 15.0, font);
        texto(
            &etiqueta_capacidad,
            1160.0 - ancho_capacidad,
            86.0,
            15.0,
            TEXTO,
            font,
        );

        if interactivo {
            if clic_limpiar {
                self.busqueda_ui.clear();
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                self.primary.limpiar_filtros();
                self.scroll = 0;
            }
            if clic_estado {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                let siguiente = match filtro_estado {
                    None => Some(EstadoTrabajo::TODOS[0]),
                    Some(actual) => {
                        match EstadoTrabajo::TODOS.iter().position(|e| *e == actual) {
                            Some(indice) if indice + 1 < EstadoTrabajo::TODOS.len() => {
                                Some(EstadoTrabajo::TODOS[indice + 1])
                            }
                            _ => None,
                        }
                    }
                };
                self.primary.establecer_filtro_estado(siguiente);
                self.scroll = 0;
            }
            if clic_recargar {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                let _ = self.primary.recargar();
                self.scroll = 0;
            }
            if clic_nuevo {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                self.modo = Modo::Formulario(Box::new(FormularioUi::nuevo()));
            }
        }

        // -------- Tabla de trabajos --------
        let rect_tabla = Rect::new(20.0, 112.0, 740.0, 560.0);
        panel(rect_tabla);

        let columnas = [
            ("Codigo", 0.0, 78.0),
            ("Paciente", 82.0, 152.0),
            ("Clinica", 236.0, 152.0),
            ("Tipo", 390.0, 108.0),
            ("Estado", 500.0, 102.0),
            ("Precio", 604.0, 108.0),
        ];
        for (titulo, offset, _) in columnas {
            texto(titulo, 28.0 + offset, 133.0, 14.0, TEXTO_SUAVE, font);
        }
        draw_line(20.0, 142.0, 760.0, 142.0, 1.0, BORDE);

        let max_filas = 15usize;
        let max_scroll = filas.len().saturating_sub(max_filas);
        if interactivo {
            let mouse: (f32, f32) = mouse_position().into();
            if dentro(rect_tabla, mouse) {
                let (_, rueda) = mouse_wheel();
                if rueda > 0.0 {
                    self.scroll = self.scroll.saturating_sub(1);
                } else if rueda < 0.0 {
                    self.scroll = self.scroll.saturating_add(1);
                }
            }
        }
        if self.scroll > max_scroll {
            self.scroll = max_scroll;
        }

        let mouse: (f32, f32) = mouse_position().into();
        let clic_izquierdo = is_mouse_button_pressed(MouseButton::Left);
        for (indice_fila, fila) in filas
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(max_filas)
        {
            let posicion = indice_fila - self.scroll;
            let y = 146.0 + posicion as f32 * 32.0;
            let rect_fila = Rect::new(22.0, y, 736.0, 32.0);
            let es_seleccionada = seleccionado_id == Some(fila.0);
            if es_seleccionada {
                draw_rectangle(rect_fila.x, rect_fila.y, rect_fila.w, rect_fila.h, SELECCION);
            } else if interactivo && dentro(rect_fila, mouse) {
                draw_rectangle(
                    rect_fila.x,
                    rect_fila.y,
                    rect_fila.w,
                    rect_fila.h,
                    Color::new(0.93, 0.95, 0.97, 1.0),
                );
            }
            let valores = [
                fila.1.as_str(),
                fila.2.as_str(),
                fila.3.as_str(),
                fila.4.as_str(),
                fila.5.as_str(),
                fila.6.as_str(),
            ];
            for (indice_columna, (_, offset, ancho)) in columnas.iter().enumerate() {
                let recortado = recortar_texto(valores[indice_columna], *ancho - 6.0, 14.0, font);
                texto(&recortado, 28.0 + offset, y + 21.0, 14.0, TEXTO, font);
            }
            if interactivo && dentro(rect_fila, mouse) && clic_izquierdo {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                self.primary.seleccionar(Some(fila.0));
            }
        }
        if filas.is_empty() {
            let mensaje_vacio = if total_registros == 0 {
                "No hay trabajos registrados en la base de datos."
            } else {
                "No hay trabajos que coincidan con los filtros."
            };
            texto(mensaje_vacio, 40.0, 190.0, 15.0, TEXTO_SUAVE, font);
        }

        // -------- Panel de trabajo seleccionado --------
        let rect_detalle = Rect::new(775.0, 112.0, 385.0, 560.0);
        panel(rect_detalle);

        if let Some(trabajo) = &seleccionado {
            texto("Trabajo seleccionado", 790.0, 136.0, 16.0, TEXTO_SUAVE, font);
            let mut y = 166.0;
            let linea = |etiqueta: &str, valor: &str, y: &mut f32| {
                let contenido = recortar_texto(
                    &format!("{etiqueta}: {valor}"),
                    355.0,
                    15.0,
                    font,
                );
                texto(&contenido, 790.0, *y, 15.0, TEXTO, font);
                *y += 23.0;
            };
            linea("Codigo", trabajo.codigo(), &mut y);
            linea("Tipo", trabajo.tipo(), &mut y);
            linea("Estado", trabajo.estado().nombre(), &mut y);
            linea("Paciente", trabajo.paciente().nombre_completo(), &mut y);
            linea("Clinica", trabajo.clinica().razon_social(), &mut y);
            linea("Dentista", trabajo.dentista().nombre_completo(), &mut y);
            linea(
                "Retiro",
                &trabajo.fecha_retiro().format("%d-%m-%Y %H:%M").to_string(),
                &mut y,
            );
            linea("Responsable", trabajo.responsable_retiro().nombre_completo(), &mut y);
            linea("Precio", &format!("${}", trabajo.calcular_precio()), &mut y);
            linea(
                "Tecnicos",
                &format!("{} / {}", trabajo.tecnicos().len(), crate::model::TrabajoBase::MAX_TECNICOS),
                &mut y,
            );
            if let Some(fija) = trabajo.como_fija() {
                linea(
                    "Material",
                    &format!(
                        "{} | {} unid. | unitario ${}",
                        fija.material().nombre(),
                        fija.cantidad(),
                        fija.valor_unitario()
                    ),
                    &mut y,
                );
            } else if let Some(removible) = trabajo.como_removible() {
                linea(
                    "Estructura",
                    &format!(
                        "{} | {} piezas | unitario ${}",
                        removible.estructura().nombre(),
                        removible.cantidad(),
                        removible.valor_unitario()
                    ),
                    &mut y,
                );
            }
        } else {
            texto("Trabajo seleccionado", 790.0, 136.0, 16.0, TEXTO_SUAVE, font);
            texto(
                "Seleccione un trabajo de la lista.",
                790.0,
                170.0,
                15.0,
                TEXTO_SUAVE,
                font,
            );
        }

        let hay_seleccion = seleccionado.is_some();
        let clic_ver = boton_secundario(
            Rect::new(790.0, 430.0, 170.0, 34.0),
            "Ver informacion",
            font,
            hay_seleccion,
        ) && interactivo;
        let clic_editar = boton_secundario(
            Rect::new(975.0, 430.0, 170.0, 34.0),
            "Editar",
            font,
            hay_seleccion,
        ) && interactivo;
        let clic_avanzar = boton(
            Rect::new(790.0, 474.0, 170.0, 34.0),
            "Avanzar estado",
            font,
            hay_seleccion,
            AZUL,
        ) && interactivo;
        let clic_eliminar = boton(
            Rect::new(975.0, 474.0, 170.0, 34.0),
            "Eliminar",
            font,
            hay_seleccion,
            ROJO,
        ) && interactivo;
        let clic_tecnicos = boton_secundario(
            Rect::new(790.0, 518.0, 355.0, 34.0),
            "Gestionar tecnicos",
            font,
            hay_seleccion,
        ) && interactivo;

        if interactivo {
            if clic_ver {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                let codigo = seleccionado
                    .as_ref()
                    .map(|t| t.codigo().to_string())
                    .unwrap_or_default();
                match self.primary.on_ver_seleccion() {
                    Ok(Some(texto_info)) => {
                        self.modo = Modo::Info {
                            codigo,
                            texto: texto_info,
                        };
                    }
                    _ => {}
                }
            }
            if clic_editar {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                if let Some(trabajo) = seleccionado.clone() {
                    match self.primary.on_editar_seleccion() {
                        Ok(Some(mut controller)) => {
                            if let Ok(datos) = controller.cargar_trabajo(&trabajo) {
                                self.modo = Modo::Formulario(Box::new(
                                    FormularioUi::desde_trabajo(controller, datos),
                                ));
                            }
                        }
                        _ => {}
                    }
                }
            }
            if clic_avanzar {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                let _ = self.primary.on_avanzar_estado();
            }
            if clic_eliminar {
                self.foco_busqueda = false;
                if let Some(trabajo) = &seleccionado {
                    self.modo = Modo::ConfirmarEliminar {
                        id: trabajo.id(),
                        codigo: trabajo.codigo().to_string(),
                    };
                }
            }
            if clic_tecnicos {
                self.foco_busqueda = false;
                self.mensaje_ui.clear();
                if let Some(trabajo) = &seleccionado {
                    self.modo = Modo::Tecnicos(Box::new(ModalTecnicos::nuevo(trabajo.id())));
                }
            }
        }

        // -------- Barra de estado --------
        draw_rectangle(0.0, 690.0, screen_width(), 70.0, BLANCO);
        draw_line(0.0, 690.0, screen_width(), 690.0, 1.0, BORDE);

        let mensaje = if self.mensaje_ui.is_empty() {
            mensaje_controlador.as_str()
        } else {
            self.mensaje_ui.as_str()
        };
        let mensaje_recortado = recortar_texto(mensaje, 850.0, 15.0, font);
        texto(&mensaje_recortado, 20.0, 720.0, 15.0, TEXTO, font);

        let resumen = format!("Visibles: {} / {}", total_visibles, total_registros);
        let ancho_resumen = ancho_texto(&resumen, 14.0, font);
        texto(
            &resumen,
            1160.0 - ancho_resumen,
            720.0,
            14.0,
            TEXTO_SUAVE,
            font,
        );
    }
}

fn dibujar_info(codigo: &str, texto_info: &str, font: &Font) -> bool {
    let rect_modal = Rect::new(180.0, 20.0, 820.0, 710.0);
    modal(rect_modal);
    texto(
        &format!("Informacion del trabajo {codigo}"),
        205.0,
        54.0,
        22.0,
        TEXTO,
        font,
    );

    let lineas = envolver_lineas(texto_info, 365.0, 13.0, font);
    let mitad = (lineas.len() + 1) / 2;
    for (indice, linea) in lineas.iter().enumerate() {
        let (x, fila) = if lineas.len() <= 28 || indice < mitad {
            (205.0, indice)
        } else {
            (585.0, indice - mitad)
        };
        if fila >= 31 {
            break;
        }
        let y = 88.0 + fila as f32 * 18.0;
        texto(linea, x, y, 13.0, TEXTO, font);
    }

    boton_secundario(Rect::new(870.0, 680.0, 110.0, 34.0), "Cerrar", font, true)
        || is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::Enter)
}

fn dibujar_confirmacion(codigo: &str, font: &Font) -> Option<bool> {
    let rect_modal = Rect::new(380.0, 280.0, 420.0, 180.0);
    modal(rect_modal);
    texto("Eliminar trabajo", 405.0, 322.0, 22.0, TEXTO, font);
    texto(
        &format!("Desea eliminar el trabajo {codigo}?"),
        405.0,
        362.0,
        15.0,
        TEXTO,
        font,
    );
    if boton(
        Rect::new(405.0, 400.0, 170.0, 38.0),
        "Eliminar",
        font,
        true,
        ROJO,
    ) {
        return Some(true);
    }
    if boton_secundario(
        Rect::new(595.0, 400.0, 170.0, 38.0),
        "Cancelar",
        font,
        true,
    ) {
        return Some(false);
    }
    if is_key_pressed(KeyCode::Escape) {
        return Some(false);
    }
    None
}
