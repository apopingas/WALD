//! Stub de Linux para `encoder.rs`. Se reemplazará por VA-API / NVENC / CPU.
#![allow(dead_code)]

use crate::capture::{Frame, Gpu};
use crate::output::Hub;
use anyhow::{bail, Result};
use crossbeam_channel::Receiver;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

pub static FRAMES_ENCODED: AtomicU64 = AtomicU64::new(0);
pub static VIDEO_BYTES: AtomicU64 = AtomicU64::new(0);
pub const SOFT_NAME: &str = "Procesador";

pub struct VideoEncoder {
    pub primary: bool,
    pub name: String,
}

impl VideoEncoder {
    pub fn new(_gpu: &Gpu, _w: u32, _h: u32, _fps: u32, _kbps: u32, _quality: u32, _key_fast: bool) -> Result<Self> {
        bail!("{}", crate::i18n::tr("encoder de video aún no disponible en Linux (pendiente VA-API/NVENC/x264)"))
    }

    pub fn run(&mut self, _rx: Receiver<Frame>, _hub: Arc<Hub>) -> Result<()> {
        Ok(())
    }
}
