//! Stub de Linux para `gfx.rs`. Se reemplazará por `wgpu` / Vulkan en la etapa 3.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub warmth: f32,
    pub gamma: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub chroma: [f32; 2],
    pub similarity: f32,
    pub smoothness: f32,
    pub spill: f32,
}
