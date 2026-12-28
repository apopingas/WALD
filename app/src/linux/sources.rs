//! Stub de Linux para `sources.rs`. Se reemplazará por PipeWire / V4L2.
#![allow(dead_code)]

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub pid: u32,
    pub exe: String,
    pub title: String,
}

#[derive(Clone, Debug)]
pub struct CameraInfo {
    pub name: String,
    pub link: String,
}

pub fn exe_of_pid(pid: u32) -> Option<String> {
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    let name = comm.trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

pub fn list_windows() -> Vec<WindowInfo> {
    Vec::new()
}

pub fn list_cameras() -> Vec<CameraInfo> {
    Vec::new()
}
