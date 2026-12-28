//! Stub de Linux para `media.rs`. Se reemplazará por FFmpeg / GStreamer.
#![allow(dead_code)]

use crate::scene::TextStyle;
use std::time::Duration;

pub fn text_now(st: &TextStyle, _elapsed: Duration) -> String {
    st.text.clone()
}

pub fn render_text(_st: &TextStyle, _text: &str, _measure: &str) -> (Vec<u8>, u32, u32) {
    (Vec::new(), 1, 1)
}

pub fn gif_size(_path: &str) -> Option<(u32, u32)> {
    None
}
pub fn is_animated_gif(_path: &str) -> bool {
    false
}
pub fn has_sound(_path: &str) -> bool {
    false
}
