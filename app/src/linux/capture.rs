//! Stub de Linux para `capture.rs`. Se reemplazará por PipeWire + xdg-desktop-portal.
#![allow(dead_code)]

use crate::scene::Scene;
use anyhow::Result;
use crossbeam_channel::Sender;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};
use std::sync::Mutex;

pub static FRAMES_SENT: AtomicU64 = AtomicU64::new(0);
pub static FRAMES_SKIPPED: AtomicU64 = AtomicU64::new(0);

pub struct Gpu {
    pub device: (),
    pub name: String,
}

pub struct MonitorInfo {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

pub fn primary_monitor() -> u32 {
    0
}

pub fn list_monitors() -> Vec<MonitorInfo> {
    Vec::new()
}

impl Gpu {
    pub fn new(_monitor: u32) -> Result<Self> {
        Ok(Self { device: (), name: "Linux (pendiente PipeWire/wgpu)".into() })
    }
}

pub struct Frame {
    pub ts: i64,
}

pub struct VideoSink {
    pub tx: Sender<Frame>,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

pub struct Shared {
    pub stop: AtomicBool,
    pub sink: Mutex<Option<VideoSink>>,
    pub vsink: Mutex<Option<VideoSink>>,
    pub csink: Mutex<Option<VideoSink>>,
    pub vcam: Mutex<Option<crate::camara::Shared>>,
    pub vcam_watched: AtomicBool,
    pub vertical: AtomicBool,
    pub vpreview: Mutex<Option<()>>,
    pub transition_ms: AtomicU32,
    pub cursor: AtomicBool,
    pub watching: AtomicBool,
    pub idle_fps: AtomicU32,
    pub frames: AtomicU64,
    pub drawn: AtomicU64,
    pub scene: Mutex<Scene>,
    pub preview: Mutex<Option<()>>,
    pub sizes: Mutex<HashMap<String, (u32, u32)>>,
    pub errors: Mutex<HashMap<String, String>>,
}

impl Shared {
    pub fn new(scene: Scene) -> Self {
        Self {
            stop: AtomicBool::new(false),
            sink: Mutex::new(None),
            vsink: Mutex::new(None),
            csink: Mutex::new(None),
            vcam: Mutex::new(None),
            vcam_watched: AtomicBool::new(false),
            vertical: AtomicBool::new(false),
            vpreview: Mutex::new(None),
            transition_ms: AtomicU32::new(0),
            cursor: AtomicBool::new(true),
            watching: AtomicBool::new(true),
            idle_fps: AtomicU32::new(30),
            frames: AtomicU64::new(0),
            drawn: AtomicU64::new(0),
            scene: Mutex::new(scene),
            preview: Mutex::new(None),
            sizes: Mutex::new(HashMap::new()),
            errors: Mutex::new(HashMap::new()),
        }
    }

    pub fn set_scene(&self, scene: &Scene) {
        *self.scene.lock().unwrap() = scene.clone();
    }
}

pub fn center_crop_9x16(w: u32, h: u32) -> [u32; 4] {
    let cw = (h * 9 / 16).min(w);
    [(w - cw) / 2, 0, cw, h]
}

pub fn run(_gpu: &Gpu, _shared: &Shared) -> Result<()> {
    Ok(())
}
