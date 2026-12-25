//! Offline ears.
//!
//! `ikutaro-render raw <sound.syx> <events> <seconds> <out.f32>`: the engine alone at 32 kHz, stereo floats. An event is a
//! line: seconds, then MIDI bytes in hex. `TUNE` in the environment is a tuning in cents.

use ikutaro_synth::dsp::engine::Engine;
use ikutaro_synth::sysex;
use std::io::Write;

fn events(path: &str) -> Vec<(f64, Vec<u8>)> {
    let text = std::fs::read_to_string(path).expect("events");
    text.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            Some((w.next()?.parse().ok()?, w.map(|b| u8::from_str_radix(b, 16).expect("hex")).collect()))
        })
        .collect()
}

fn play(e: &mut Engine, m: &[u8]) {
    let ch = m[0] & 15;
    match m[0] & 0xf0 {
        0x90 => e.note_on(ch, m[1], m[2]),
        0x80 => e.note_off(ch, m[1]),
        0xb0 if m[1] == 1 => e.hands(ch, |h| h.lever = m[2] as f32),
        0xb0 if m[1] == 64 => e.pedal(m[2] >= 64),
        0xd0 => e.hands(ch, |h| h.pressure = m[1] as f32),
        0xe0 => e.hands(ch, |h| h.bend = ((m[2] as i32) << 7 | m[1] as i32) as f32 / 8192.0 - 1.0),
        _ => {}
    }
}

fn save(path: &str, l: &[f32], r: &[f32]) {
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).expect("output"));
    for (a, b) in l.iter().zip(r) {
        out.write_all(&a.to_le_bytes()).unwrap();
        out.write_all(&b.to_le_bytes()).unwrap();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
    match a[..] {
        ["raw", sound, list, seconds, out] => {
            let patch = sysex::read(&std::fs::read(sound).expect("sound")).into_iter().next().expect("a sound");
            let mut e = Engine::new(48_000.0);
            e.settings.tune = std::env::var("TUNE").ok().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            e.replace(&patch);
            let n = (seconds.parse::<f64>().expect("seconds") * 32_000.0) as usize;
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            let mut at = 0;
            for (t, m) in events(list) {
                let to = ((t * 32_000.0) as usize).clamp(at, n);
                e.render_raw(&mut l[at..to], &mut r[at..to]);
                at = to;
                play(&mut e, &m);
            }
            e.render_raw(&mut l[at..], &mut r[at..]);
            save(out, &l, &r);
        }
        _ => eprintln!("see the top of src/bin/render.rs"),
    }
}
