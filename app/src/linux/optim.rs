//! Stub de Linux para `optim.rs`.
#![allow(dead_code)]

use anyhow::{bail, Result};

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Good,
    Improve,
    Info,
}

#[derive(Clone, Debug)]
pub struct Check {
    pub id: &'static str,
    pub title: String,
    pub detail: String,
    pub state: State,
    pub action: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Heavy {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub ram_mb: f32,
    pub has_window: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub checks: Vec<Check>,
    pub heavy: Vec<Heavy>,
}

pub fn can_undo() -> bool {
    false
}
pub fn refresh_hz() -> Option<u32> {
    None
}
pub fn analyze() -> Report {
    Report::default()
}
pub fn apply(_id: &str) -> Result<String> {
    bail!("la optimización automática del sistema solo está disponible en Windows")
}
pub fn optimize_all() -> (Vec<String>, Vec<String>, Report) {
    (Vec::new(), Vec::new(), Report::default())
}
pub fn undo_all() -> Result<String> {
    bail!("no hay cambios para deshacer en Linux")
}
pub fn is_protected(_name: &str) -> bool {
    true
}
pub fn close_program(_name: &str) -> Result<usize> {
    bail!("cerrar programas desde WALD aún no está disponible en Linux")
}
