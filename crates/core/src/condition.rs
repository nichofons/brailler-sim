//! Signal conditioning: EMA filter, Schmitt trigger, debounce (milestone 7).

#[derive(Clone, Copy, Debug)]
pub struct ConditionConfig {
    pub filter: bool,
    /// EMA smoothing factor, 0..1.
    pub ema_alpha: f32,
    pub hysteresis: bool,
    /// Press threshold, in ADC counts.
    pub press_threshold: u16,
    /// Release threshold, in ADC counts (below press when hysteresis is on).
    pub release_threshold: u16,
    /// Matching samples in a row needed to accept a change; 0 disables.
    pub debounce_samples: u8,
}

impl Default for ConditionConfig {
    fn default() -> Self {
        Self {
            filter: true,
            ema_alpha: 0.3,
            hysteresis: true,
            press_threshold: 700,
            release_threshold: 600,
            debounce_samples: 5,
        }
    }
}

/// Conditions one channel's raw samples into a clean on/off state.
#[derive(Debug, Default)]
pub struct Conditioner {
    filtered: f32,
    state: bool,
    run: u8,
}

impl Conditioner {
    /// Feed one raw sample. Returns `Some(pressed)` on a clean edge.
    pub fn push(&mut self, _raw: u16, _cfg: &ConditionConfig) -> Option<bool> {
        // TODO(milestone 7)
        let _ = (self.filtered, self.state, self.run);
        None
    }
}
