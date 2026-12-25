//! Offline ears.
//!
//! `ikutaro-render play <out.wav> <sound> [chord|scale|low|melody|ballad] [seconds] [rate]`: a phrase as a host would hear
//! it. `<sound>` is the name of a factory sound or a `.syx` file.
//!
//! `ikutaro-render raw <sound.syx> <events> <seconds> <out.f32>`: the engine alone at 32 kHz, stereo floats. An event is a
//! line: seconds, then MIDI bytes in hex. `TUNE` in the environment is a tuning in cents.

use ikutaro_synth::dsp::engine::Engine;
use ikutaro_synth::dsp::patch::Patch;
use ikutaro_synth::{library, sysex};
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

/// A small phrase: seconds, key, velocity, how long it is held.
fn phrase(name: &str) -> Vec<(f64, u8, u8, f64)> {
    let chord = |t: f64, keys: &[u8], v: u8, long: f64| keys.iter().enumerate().map(|(i, k)| (t + 0.012 * i as f64, *k, v, long)).collect::<Vec<_>>();
    match name {
        "scale" => [48u8, 50, 52, 53, 55, 57, 59, 60, 62, 64, 65, 67, 69, 71, 72].iter().enumerate().map(|(i, k)| (0.28 * i as f64, *k, 60 + 4 * i as u8, 0.24)).collect(),
        "low" => [36u8, 36, 43, 34, 41, 36].iter().enumerate().map(|(i, k)| (0.5 * i as f64, *k, 100, 0.42)).collect(),
        "melody" => {
            [(0.0, 67u8, 0.5), (0.5, 72, 0.25), (0.75, 74, 0.25), (1.0, 76, 1.0), (2.0, 74, 0.5), (2.5, 72, 0.5), (3.0, 69, 1.4)].map(|(t, k, d)| (t, k, 96, 0.92 * d)).to_vec()
        }
        "ballad" => [
            chord(0.0, &[36, 55, 60, 62, 64, 71], 84, 2.3),
            chord(2.4, &[41, 57, 60, 64, 67], 78, 2.3),
            chord(4.8, &[45, 55, 60, 64, 71], 84, 2.3),
            chord(7.2, &[43, 53, 57, 60, 62], 92, 3.0),
        ]
        .concat(),
        _ => chord(0.0, &[48, 55, 60, 64, 67], 96, 2.5),
    }
}

fn wav(path: &str, rate: u32, l: &[f32], r: &[f32]) {
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).expect("output"));
    let bytes = 6 * l.len() as u32;
    let mut head = Vec::new();
    head.extend(b"RIFF");
    head.extend((36 + bytes).to_le_bytes());
    head.extend(b"WAVEfmt ");
    head.extend(16u32.to_le_bytes());
    // whole numbers, two sides, 24 bits
    for v in [1u16, 2] {
        head.extend(v.to_le_bytes());
    }
    head.extend(rate.to_le_bytes());
    head.extend((rate * 6).to_le_bytes());
    for v in [6u16, 24] {
        head.extend(v.to_le_bytes());
    }
    head.extend(b"data");
    head.extend(bytes.to_le_bytes());
    out.write_all(&head).unwrap();
    for v in l.iter().zip(r).flat_map(|(a, b)| [a, b]) {
        out.write_all(&((v.clamp(-1.0, 1.0) * 8_388_607.0) as i32).to_le_bytes()[..3]).unwrap();
    }
}

fn find(sound: &str) -> Patch {
    if std::path::Path::new(sound).is_file() {
        return sysex::read(&std::fs::read(sound).expect("sound")).into_iter().next().expect("a sound");
    }
    match library::factory().iter().find(|e| e.name.eq_ignore_ascii_case(sound)) {
        Some(e) => e.patch.clone(),
        None => {
            for e in library::factory() {
                eprintln!("{:14} {}", e.kind, e.name);
            }
            std::process::exit(1);
        }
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
        ["play", out, sound, ref more @ ..] => {
            let rate: u32 = more.get(2).map_or(48_000, |r| r.parse().expect("rate"));
            let mut list: Vec<(f64, u8, u8)> = Vec::new();
            for (t, key, velocity, long) in phrase(more.first().unwrap_or(&"chord")) {
                list.extend([(t, key, velocity), (t + long, key, 0)]);
            }
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
            let end = list.last().map_or(0.0, |e| e.0);
            let n = (more.get(1).map_or(end + 4.0, |s| s.parse().expect("seconds")) * f64::from(rate)) as usize;
            let mut e = Engine::new(f64::from(rate));
            e.replace(&find(sound));
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            let mut at = 0;
            for (t, key, velocity) in list {
                let to = ((t * f64::from(rate)) as usize).clamp(at, n);
                e.render(&mut l[at..to], &mut r[at..to]);
                at = to;
                e.note_on(0, key, velocity);
            }
            e.render(&mut l[at..], &mut r[at..]);
            wav(out, rate, &l, &r);
        }
        _ => eprintln!("see the top of src/bin/render.rs"),
    }
}
