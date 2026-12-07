//! JS-facing wrapper around `brailler_core::pipeline::Pipeline` (milestone 4).
//!
//! Build: wasm-pack build crates/wasm --target web --out-dir ../../web/src/pkg

use brailler_core::pipeline::Pipeline;
use brailler_core::Key;
use wasm_bindgen::prelude::*;

/// Key codes shared with JS: 1–6 = dots, 7 = space, 8 = backspace, 9 = line feed.
fn key_from_code(code: u8) -> Option<Key> {
    match code {
        1..=6 => Some(Key::Dot(code)),
        7 => Some(Key::Space),
        8 => Some(Key::Backspace),
        9 => Some(Key::LineFeed),
        _ => None,
    }
}

#[wasm_bindgen]
pub struct Simulator {
    pipeline: Pipeline,
}

#[wasm_bindgen]
impl Simulator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Simulator {
        Simulator {
            pipeline: Pipeline::new(),
        }
    }

    pub fn key_down(&mut self, code: u8, t_ms: f64) {
        self.set(code, true, t_ms);
    }

    pub fn key_up(&mut self, code: u8, t_ms: f64) {
        self.set(code, false, t_ms);
    }

    /// Advances to `t_ms`. Returns the number of events produced.
    /// TODO(milestone 4): return events to JS and expose the line text.
    pub fn advance_to(&mut self, t_ms: f64) -> u32 {
        let mut n = 0;
        self.pipeline.advance_to(t_ms as u64, |_| n += 1);
        n
    }
}

impl Simulator {
    fn set(&mut self, code: u8, pressed: bool, t_ms: f64) {
        if let Some(key) = key_from_code(code) {
            self.pipeline.advance_to(t_ms as u64, |_| {});
            self.pipeline.set_key(key, pressed);
        }
    }
}

impl Default for Simulator {
    fn default() -> Self {
        Self::new()
    }
}
