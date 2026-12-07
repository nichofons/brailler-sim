//! Ties the stages together on simulated time (milestones 4–7).

use crate::chord::{ChordDetector, ChordEvent};
use crate::condition::{ConditionConfig, Conditioner};
use crate::sensor::{HallSensor, SensorConfig};
use crate::Key;

/// A trace event from any stage, for the UI and the replay tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Edge { t_ms: u64, key: Key, pressed: bool },
    Chord { t_ms: u64, event: ChordEvent },
}

#[derive(Debug, Default)]
pub struct Pipeline {
    pub sensor_cfg: SensorConfig,
    pub condition_cfg: ConditionConfig,
    t_ms: u64,
    finger: [bool; Key::COUNT],
    sensors: [HallSensor; Key::COUNT],
    conditioners: [Conditioner; Key::COUNT],
    chords: ChordDetector,
}

impl Pipeline {
    pub fn new() -> Self {
        Self::default()
    }

    /// Current simulated time in ms.
    pub fn now_ms(&self) -> u64 {
        self.t_ms
    }

    /// The finger presses or lifts `key` (takes effect at the next tick).
    pub fn set_key(&mut self, key: Key, pressed: bool) {
        self.finger[key.channel()] = pressed;
    }

    /// Advance to `t_ms`, one sample per ms, calling `emit` for each event.
    pub fn advance_to(&mut self, t_ms: u64, mut emit: impl FnMut(Event)) {
        while self.t_ms < t_ms {
            self.t_ms += 1;
            // TODO(milestone 7): sensor -> conditioner -> chord detector.
            // Until then, `finger` is used as the clean key state.
            let _ = (
                &self.finger,
                &mut self.sensors,
                &mut self.conditioners,
                &mut self.chords,
            );
            let _ = &mut emit;
        }
    }
}
