//! Reloj común para video y audio, en unidades de 100 ns (las de Media Foundation y WASAPI).

use std::sync::OnceLock;

#[cfg(windows)]
mod imp {
    use super::OnceLock;
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

    struct Base {
        freq: i64,
        start_qpc: i64,
    }

    static BASE: OnceLock<Base> = OnceLock::new();

    fn qpc() -> i64 {
        let mut v = 0i64;
        unsafe { QueryPerformanceCounter(&mut v).expect("QueryPerformanceCounter") };
        v
    }

    pub fn init() {
        BASE.get_or_init(|| {
            let mut freq = 0i64;
            unsafe { QueryPerformanceFrequency(&mut freq).expect("QueryPerformanceFrequency") };
            Base { freq, start_qpc: qpc() }
        });
    }

    fn base() -> &'static Base {
        BASE.get().expect("clock::init() no fue llamado")
    }

    fn to_hns(ticks: i64, freq: i64) -> i64 {
        (ticks as i128 * 10_000_000 / freq as i128) as i64
    }

    pub fn now_hns() -> i64 {
        let b = base();
        to_hns(qpc() - b.start_qpc, b.freq)
    }

    pub fn rel_from_qpc_hns(qpc_hns: u64) -> i64 {
        let b = base();
        qpc_hns as i64 - to_hns(b.start_qpc, b.freq)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::OnceLock;
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();

    pub fn init() {
        START.get_or_init(Instant::now);
    }

    pub fn now_hns() -> i64 {
        let s = START.get().expect("clock::init() no fue llamado");
        (s.elapsed().as_nanos() / 100) as i64
    }

    pub fn rel_from_qpc_hns(qpc_hns: u64) -> i64 {
        qpc_hns as i64
    }
}

pub fn init() {
    imp::init();
}

/// Tiempo desde el inicio del programa, en 100 ns.
pub fn now_hns() -> i64 {
    imp::now_hns()
}

/// Convierte una posición QPC ya expresada en 100 ns (como la que da WASAPI)
/// a tiempo relativo al inicio del programa.
pub fn rel_from_qpc_hns(qpc_hns: u64) -> i64 {
    imp::rel_from_qpc_hns(qpc_hns)
}
