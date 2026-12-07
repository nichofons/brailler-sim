//! Physical model: key travel, magnet field, Hall sensor, ADC (milestone 6).

/// Sensor model parameters. Generic, plausible values, not the original device's.
#[derive(Clone, Copy, Debug)]
pub struct SensorConfig {
    /// Sample rate in Hz.
    pub sample_rate_hz: u32,
    /// Time constant of key travel, in ms.
    pub travel_ms: f32,
    /// Standard deviation of the Gaussian noise, in ADC counts.
    pub noise_counts: f32,
    /// Slow drift amplitude, in ADC counts.
    pub drift_counts: f32,
    /// ADC resolution in bits.
    pub adc_bits: u8,
    /// PRNG seed, so runs are reproducible.
    pub seed: u64,
}

impl Default for SensorConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 1000,
            travel_ms: 15.0,
            noise_counts: 4.0,
            drift_counts: 0.0,
            adc_bits: 10,
            seed: 0x5EED,
        }
    }
}

/// One key's simulated Hall sensor.
#[derive(Debug, Default)]
pub struct HallSensor {
    /// Magnet position, 0.0 = rest, 1.0 = fully pressed.
    position: f32,
}

impl HallSensor {
    /// Advance one sample. `pressed` is the finger's target state.
    /// Returns the raw ADC reading.
    pub fn sample(&mut self, _pressed: bool, _cfg: &SensorConfig) -> u16 {
        // TODO(milestone 6): first-order travel, ~1/d^3 field,
        // V = Vq + k*B + noise + drift, quantise to adc_bits.
        let _ = self.position;
        0
    }
}
