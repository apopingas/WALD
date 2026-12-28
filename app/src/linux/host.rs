//! Ventana nativa de Linux que dibuja la interfaz de `egui` con `eframe` (OpenGL / `glow`).
//! Mantiene el mismo `trait App` y `HostInfo` que el backend de Windows (`src/host.rs`) para no
//! tocar la interfaz ni afectar el rendimiento en Windows.
#![allow(dead_code)]

use anyhow::Result;
use egui::{Key, Modifiers, ViewportBuilder, ViewportCommand};
use std::time::Duration;

/// Lo que la interfaz tiene que implementar (mismo contrato que en Windows).
pub trait App {
    fn ui(&mut self, ctx: &egui::Context, host: &mut HostInfo);
    /// La ventana se está cerrando: devolver false para cancelar.
    fn on_close(&mut self) -> bool;
    /// Se apaga la PC o se cierra la sesión: guardar lo que falte, sin preguntar nada.
    fn on_end_session(&mut self) {}
    /// La ventana no se ve: tareas de fondo sin armar ni dibujar la interfaz.
    fn idle(&mut self, _ctx: &egui::Context, _host: &mut HostInfo) {}
    /// Cambia cuando la vista previa tiene algo nuevo.
    fn canvas_version(&self) -> u64 {
        0
    }
}

/// Datos de la ventana que la interfaz puede usar.
pub struct HostInfo {
    pub hwnd: (),
    pub preview: Option<((), u32, u32)>,
    pub vpreview: Option<()>,
    pub close: bool,
    /// Cada cuántos ms se redibuja sin que haya movimiento del usuario.
    pub frame_ms: u64,
    /// Color de fondo (premultiplicado).
    pub clear: [f32; 4],
    pub glass: bool,
    pub hidden: bool,
    pub hotkeys: Vec<i32>,
}

pub fn clipboard_get() -> Option<String> {
    None
}

pub fn clipboard_set(_text: &str) {}

pub fn pick_image(_owner: ()) -> Option<String> {
    None
}

pub fn pick_file(_owner: (), _kind: &str, _patterns: &str) -> Option<String> {
    None
}

pub fn pick_folder(_owner: (), _start: &str) -> Option<String> {
    None
}

pub fn pick_save(_owner: (), _kind: &str, _patterns: &str, _suggested: &str) -> Option<String> {
    None
}

pub fn register_hotkey(_hwnd: (), _id: i32, _combo: &str) -> bool {
    false
}

pub fn combo_text(m: Modifiers, key: Key) -> Option<String> {
    let mut parts = Vec::new();
    if m.ctrl {
        parts.push("Ctrl");
    }
    if m.alt {
        parts.push("Alt");
    }
    if m.shift {
        parts.push("Shift");
    }
    let k = match key {
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        _ => return None,
    };
    parts.push(k);
    Some(parts.join("+"))
}

pub fn set_preview(_info: &mut HostInfo, _srv: Option<()>, _w: u32, _h: u32) {}

struct Wrapper<A: App> {
    app: A,
    host: HostInfo,
    allow_close: bool,
}

impl<A: App> eframe::App for Wrapper<A> {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.host.clear
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.app.on_close() {
                self.allow_close = true;
            } else {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
        }
        self.app.ui(ctx, &mut self.host);
        if self.host.close {
            self.allow_close = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let ms = self.host.frame_ms.max(16);
        ctx.request_repaint_after(Duration::from_millis(ms));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.on_end_session();
    }
}

pub fn run<A: App + 'static>(
    title: &str,
    _device: &(),
    clear: [f32; 4],
    make: impl FnOnce(()) -> A,
    style: impl FnOnce(&egui::Context),
) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    let app = make(());
    let host = HostInfo {
        hwnd: (),
        preview: None,
        vpreview: None,
        close: false,
        frame_ms: 33,
        clear,
        glass: false,
        hidden: false,
        hotkeys: Vec::new(),
    };
    let mut style = Some(style);
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            if let Some(f) = style.take() {
                f(&cc.egui_ctx);
            }
            Ok(Box::new(Wrapper { app, host, allow_close: false }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("no se pudo abrir la ventana de Linux: {e}"))
}
