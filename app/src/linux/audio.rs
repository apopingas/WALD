//! Stub de Linux para `audio.rs`. Se reemplazará por PipeWire.
#![allow(dead_code)]

use crate::output::Hub;
use crate::scene::AudioSource;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

pub fn apps_with_audio() -> Vec<String> {
    Vec::new()
}

#[derive(Clone, Debug)]
pub struct MicDevice {
    pub id: String,
    pub name: String,
}

pub fn is_capture_card(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("capture") || n.contains("hdmi") || n.contains("cam link") || n.contains("elgato")
}

pub fn microphones() -> Vec<MicDevice> {
    Vec::new()
}

pub struct Tracks {
    pub start_ms: Arc<AtomicU64>,
}

impl Tracks {
    pub fn new(_base: String) -> Self {
        Self { start_ms: Arc::new(AtomicU64::new(0)) }
    }
}

pub struct Shared {
    pub stop: AtomicBool,
    pub hubs: Mutex<Vec<Arc<Hub>>>,
    pub sources: Mutex<Arc<Vec<AudioSource>>>,
    pub levels: Mutex<HashMap<u64, f32>>,
    pub errors: Mutex<HashMap<u64, String>>,
    pub tracks: Mutex<Option<Arc<Tracks>>>,
    pub listening: AtomicBool,
}

impl Shared {
    pub fn new(sources: Vec<AudioSource>) -> Self {
        Self {
            stop: AtomicBool::new(false),
            hubs: Mutex::new(Vec::new()),
            sources: Mutex::new(Arc::new(sources)),
            levels: Mutex::new(HashMap::new()),
            errors: Mutex::new(HashMap::new()),
            tracks: Mutex::new(None),
            listening: AtomicBool::new(true),
        }
    }

    pub fn level(&self, id: u64) -> f32 {
        self.levels.lock().unwrap().get(&id).copied().unwrap_or(-100.0)
    }
}

pub fn run(_shared: Arc<Shared>) -> Result<()> {
    Ok(())
}
