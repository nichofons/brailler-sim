//! Replays a key-event script and prints the pipeline trace.
//!
//! cargo run -p brailler-core --example replay --features std -- crates/core/tests/fixtures/hello.txt

use brailler_core::pipeline::Pipeline;
use brailler_core::Key;
use std::{env, fs, process};

fn parse_key(s: &str) -> Option<Key> {
    match s {
        "space" => Some(Key::Space),
        "backspace" => Some(Key::Backspace),
        "linefeed" => Some(Key::LineFeed),
        _ => s
            .strip_prefix("dot")?
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=6).contains(n))
            .map(Key::Dot),
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: replay <script.txt>");
        process::exit(2);
    });
    let script = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        process::exit(1);
    });

    let mut sim = Pipeline::new();
    let mut last = 0;
    for (n, line) in script.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let parsed = match parts.as_slice() {
            [t, dir, key] => t.parse::<u64>().ok().zip(parse_key(key)).zip(match *dir {
                "down" => Some(true),
                "up" => Some(false),
                _ => None,
            }),
            _ => None,
        };
        let Some(((t, key), pressed)) = parsed else {
            eprintln!("{path}:{}: can't parse {line:?}", n + 1);
            process::exit(1);
        };
        sim.advance_to(t, |e| println!("{e:?}"));
        sim.set_key(key, pressed);
        last = t;
    }
    // Let the last release settle.
    sim.advance_to(last + 100, |e| println!("{e:?}"));
}
