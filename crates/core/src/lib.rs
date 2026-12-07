//! Simulated brailler transcription pipeline.
//!
//! ```text
//! key travel -> magnet field -> Hall sensor + noise -> ADC @ 1 kHz
//!   -> filter -> Schmitt trigger -> debounce -> key edges
//!   -> chord detector -> braille cell -> edit buffer -> Grade 1 text
//! ```
//!
//! The core is `no_std` and tick-driven, written the way microcontroller
//! firmware would be. Translation needs the `alloc` feature.

#![cfg_attr(not(test), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod cell;
pub mod chord;
pub mod condition;
pub mod pipeline;
pub mod sensor;
#[cfg(feature = "alloc")]
pub mod translate;

pub use cell::Cell;

/// A physical key on the brailler.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// Dot keys 1–6.
    Dot(u8),
    Space,
    Backspace,
    LineFeed,
}

impl Key {
    /// Number of sensed keys (six dots plus space, backspace, line feed).
    pub const COUNT: usize = 9;

    /// Channel index of this key's sensor, `0..Key::COUNT`.
    pub fn channel(self) -> usize {
        match self {
            Key::Dot(n) => (n as usize).saturating_sub(1).min(5),
            Key::Space => 6,
            Key::Backspace => 7,
            Key::LineFeed => 8,
        }
    }
}
