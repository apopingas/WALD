//! Stub de Linux para `alerts.rs`.
#![allow(dead_code)]

use crate::i18n::tr;
use std::sync::atomic::AtomicBool;

pub const GIF_H: u32 = 300;
pub const CARD_W: u32 = 900;
pub const CARD_H: u32 = 200;

pub static SHOWING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Follow,
    Sub,
    Gift,
    Host,
    Kicks,
    Reward,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Follow, Kind::Sub, Kind::Gift, Kind::Host, Kind::Kicks, Kind::Reward];

    pub fn index(self) -> usize {
        Kind::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Follow => tr("Seguidores"),
            Kind::Sub => tr("Suscripciones"),
            Kind::Gift => tr("Subs de regalo"),
            Kind::Host => tr("Hosts"),
            Kind::Kicks => tr("Kicks"),
            Kind::Reward => tr("Recompensas"),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Kind::Follow => tr("NUEVO SEGUIDOR"),
            Kind::Sub => tr("NUEVA SUSCRIPCIÓN"),
            Kind::Gift => tr("SUBS DE REGALO"),
            Kind::Host => tr("TE HOSTEARON"),
            Kind::Kicks => tr("KICKS"),
            Kind::Reward => tr("RECOMPENSA"),
        }
    }

    pub fn color(self) -> [u8; 3] {
        match self {
            Kind::Follow => [83, 252, 24],
            Kind::Sub => [255, 196, 40],
            Kind::Gift => [255, 110, 180],
            Kind::Host => [120, 170, 255],
            Kind::Kicks => [83, 252, 24],
            Kind::Reward => [190, 140, 255],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Alert {
    pub kind: Kind,
    pub user: String,
    pub detail: String,
}

pub fn push(_a: Alert) {}
pub fn drain_feed() -> Vec<Alert> {
    Vec::new()
}
pub fn test() {}
pub fn test_kind(_kind: Kind) {}
pub fn from_kick(_event: &str, _d: &serde_json::Value) -> Option<Alert> {
    None
}
pub fn play_sound(_path: &str, _volume: u8) {}
pub fn stop_sound() {}
