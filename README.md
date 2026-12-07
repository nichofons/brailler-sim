# brailler-sim

Type braille on a virtual six-key brailler and watch simulated Hall effect sensor
signals turn into chords, braille cells and text. Rust compiled to WebAssembly.

The sensing model is based on a real assistive device: magnets under a brailler's
keys, read by Hall effect sensors, so the sensing is contactless and the keys feel
unchanged. This simulator uses a generic, plausible sensor model. It is not that
device's firmware.

## Pipeline

```text
keyboard -> key travel -> magnet field -> Hall sensor + noise -> 10-bit ADC @ 1 kHz
   -> low-pass filter -> Schmitt trigger (hysteresis) -> debounce -> clean key edges
   -> chord detector -> braille cell (6-bit) -> cell buffer (backspace / line feed)
   -> Grade 1 translator -> text
```

## Layout

| Path | What |
|---|---|
| `crates/core` | `no_std` simulation core: `sensor`, `condition`, `chord`, `cell`, `translate`, `pipeline` |
| `crates/core/examples/replay.rs` | Replays a key-event script and prints the trace |
| `crates/core/tests` | Golden tests and replay fixtures |
| `crates/wasm` | `wasm-bindgen` wrapper exposing a `Simulator` class |
| `web` | Demo UI (vanilla TypeScript + Vite); `src/demo.ts` exports `mount()` |
| `.github/workflows` | CI, GitHub Pages deploy, release zip on tag |

## Key map

| Key | Brailler key |
|---|---|
| `F` `D` `S` | dots 1 2 3 |
| `J` `K` `L` | dots 4 5 6 |
| `Space` | space |
| `Backspace` | backspace |
| `Enter` | line feed |

Some keyboards can't register six keys at once. The demo will also have on-screen keys.

## Build

Needs Rust (stable, via [rustup](https://rustup.rs)), `wasm-pack`, and Node.js 20+.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

cargo test --workspace
cargo run -p brailler-core --example replay --features std -- crates/core/tests/fixtures/hello.txt

cd web
npm install
npm run wasm     # builds crates/wasm into web/src/pkg
npm run dev
```

## Roadmap

| # | Milestone |
|---|---|
| 0 | Repo, toolchain, workspace, CI |
| 1 | `Cell` + Unicode + Grade 1 letters |
| 2 | Number and capital indicators, punctuation, line edit buffer |
| 3 | Chord detector on ideal key edges |
| 4 | wasm wrapper + minimal web demo, Pages deploy |
| 5 | Release zip for embedding |
| 6 | Sensor model: travel, field, ADC, seeded noise, drift |
| 7 | Conditioning: filter, Schmitt trigger, debounce |
| 8 | Oscilloscope view, controls, accessibility pass, v1.0 |
| later | Grade 2 subset; fault injection |

## License

MIT. See [LICENSE](LICENSE).
