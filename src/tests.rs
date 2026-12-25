use super::*;
use crate::dsp::engine::Settings;
use crate::dsp::patch::{COMMON, PARTIAL, PATCH, Patch, c, p, t};
use crate::params::IkutaroParamsParamId as P;
use std::time::Duration;
use truce_test::{InputSource, assert_no_audio_alloc, assertions, driver};

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

fn sound(name: &str) -> &'static Patch {
    &library::factory().iter().find(|e| e.name == name).unwrap_or_else(|| panic!("no sound {name}")).patch
}

/// One steady drawn wave, no space and no chorus.
fn plain() -> Patch {
    let mut b = Patch::blank();
    for half in 0..2 {
        let q = PARTIAL[half][0];
        b.0[q + p::WAVE] = 0;
        b.0[q + p::TVA_T5] = 0;
        b.0[q + p::CUTOFF] = 70;
        b.0[q + p::LEVEL] = 100;
        for l in [p::TVA_L1, p::TVA_L2, p::TVA_L3, p::TVA_SUS] {
            b.0[q + l] = 100;
        }
        let m = COMMON[half];
        b.0[m + c::SOUNDING] = 1;
        b.0[m + c::BALANCE] = 0;
        b.0[m + c::CHORUS_BALANCE] = 0;
    }
    b.0[PATCH + t::KEY_MODE] = 0;
    b.0[PATCH + t::REVERB_BALANCE] = 0;
    b
}

fn with(fs: f64, patch: &Patch) -> Engine {
    let mut e = Engine::new(fs);
    e.replace(patch);
    e
}

fn render(e: &mut Engine, fs: f64, seconds: f64) -> [Vec<f32>; 2] {
    let n = (fs * seconds) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.render(l, r);
    }
    [l, r]
}

/// Amplitude and phase of `f` in the first `n` samples of `x`.
fn probe(x: &[f32], fs: f64, f: f64, n: usize) -> (f64, f64) {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (k, v) in x[..n].iter().enumerate() {
        let w = 0.5 - 0.5 * (std::f64::consts::TAU * k as f64 / n as f64).cos();
        let a = std::f64::consts::TAU * f * k as f64 / fs;
        re += w * f64::from(*v) * a.cos();
        im -= w * f64::from(*v) * a.sin();
    }
    (re, im)
}

/// Frequency near `guess`.
fn pitch(x: &[f32], fs: f64, guess: f64) -> f64 {
    let n = 32_768.min(x.len() - 1024);
    let size = |f: f64| {
        let (r, i) = probe(x, fs, f, n);
        r * r + i * i
    };
    let mut f = (0..121).map(|i| guess * (0.985 + 0.000_25 * f64::from(i))).max_by(|a, b| size(*a).total_cmp(&size(*b))).unwrap();
    for _ in 0..2 {
        const H: usize = 480;
        let (a, b) = (probe(x, fs, f, n), probe(&x[H..], fs, f, n));
        let d = (b.1.atan2(b.0) - a.1.atan2(a.0)) - std::f64::consts::TAU * f * H as f64 / fs;
        let d = d - std::f64::consts::TAU * (d / std::f64::consts::TAU).round();
        f += d * fs / (std::f64::consts::TAU * H as f64);
    }
    f
}

fn hertz(key: f64) -> f64 {
    440.0 * 2f64.powf((key - 69.0) / 12.0)
}

fn cents(f: f64, key: f64) -> f64 {
    1200.0 * (f / hertz(key)).log2()
}

#[test]
fn info_and_buses_are_valid() {
    truce_test::assert_valid_info::<Plugin>();
    truce_test::assert_bus_config_instrument::<Plugin>();
    truce_test::assert_no_duplicate_param_ids::<Plugin>();
    truce_test::assert_param_defaults_match::<Plugin>();
    truce_test::assert_param_normalized_clamped::<Plugin>();
    truce_test::assert_param_normalized_roundtrip::<Plugin>();
    truce_test::assert_au_type_codes_ascii::<Plugin>();
    truce_test::assert_fourcc_roundtrip::<Plugin>();
}

#[test]
fn state_round_trips_and_survives_garbage() {
    truce_test::assert_state_round_trip::<Plugin>();
    truce_test::assert_corrupt_state_no_crash::<Plugin>();
    truce_test::assert_empty_state_no_crash::<Plugin>();
}

/// The sound itself travels with the project, not only the knobs.
#[test]
fn the_sound_is_part_of_the_project() {
    use truce_core::custom_state::{PersistField, StateCursor};
    let a = IkutaroParams::new();
    let mine = {
        let mut b = sound("Yellow Cloud Ahs").clone();
        b.0[COMMON[0] + c::VIBRATO] ^= 5;
        b
    };
    a.sound.replace(&mine);
    let mut buf = Vec::new();
    a.sound.persist_write(&mut buf);
    let b = IkutaroParams::new();
    let before = b.sound.epochs();
    b.sound.persist_read(&mut StateCursor::new(&buf));
    assert!(b.sound.copy() == mine && b.sound.epochs().0 != before.0);
    // half a sound is no sound
    b.sound.persist_read(&mut StateCursor::new(&buf[..100]));
    assert!(b.sound.copy() == mine);
}

#[test]
fn a_fresh_instance_is_the_first_sound() {
    assert!(IkutaroParams::new().sound.copy() == library::factory()[0].patch);
}

#[test]
fn untouched_it_is_quiet() {
    let r = driver!(Plugin).sample_rate(48_000.0).channels(2).block_size(256).duration(Duration::from_millis(500)).input(InputSource::Silence).run();
    assertions::assert_no_nans(&r);
    assert!(r.output.iter().flatten().all(|v| *v == 0.0), "something sounds in an empty room");
}

#[test]
fn a_key_sounds_and_fades() {
    let r = driver!(Plugin)
        .sample_rate(44_100.0)
        .channels(2)
        .block_size(128)
        .duration(Duration::from_millis(9000))
        .script(|s| {
            s.wait_ms(100);
            s.note_on(64, 0.8);
            s.wait_ms(1200);
            s.note_off(64);
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 44_100;
    let on = db(rms(&r.output[0][sr / 5..sr]));
    let late = db(rms(&r.output[0][sr * 17 / 2..sr * 9]));
    assert!(on > -36.0, "too quiet: {on:.1} dBFS");
    assert!(late < on - 50.0, "it does not end: {on:.1} -> {late:.1}");
}

/// Tuned to 440, at every rate a host may have.
#[test]
fn keys_are_in_tune() {
    let b = plain();
    for fs in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 192_000.0] {
        for key in [45u8, 57, 69, 81] {
            let mut e = with(fs, &b);
            e.note_on(0, key, 100);
            let x = render(&mut e, fs, 1.0);
            let f = pitch(&x[0][(fs * 0.12) as usize..], fs, hertz(f64::from(key)));
            assert!(cents(f, f64::from(key)).abs() < 2.0, "key {key} at {fs}: {:+.2} cents", cents(f, f64::from(key)));
        }
    }
}

/// Every pitched factory sound plays the key that is pressed.
#[test]
fn the_tuning_knob_and_the_bender_move_the_pitch() {
    let (fs, mut b) = (48_000.0, plain());
    b.0[PARTIAL[0][0] + p::BEND_MODE] = 1;
    b.0[PATCH + t::BEND_RANGE] = 2;
    let run = |tune: f32, bend: f32| {
        let mut e = with(fs, &b);
        e.settings = Settings { tune, ..e.settings };
        e.hands(0, |h| h.bend = bend);
        e.note_on(0, 69, 100);
        cents(pitch(&render(&mut e, fs, 1.0)[0][5760..], fs, 440.0 * 2f64.powf(f64::from(tune) / 1200.0 + f64::from(bend) / 6.0)), 69.0)
    };
    for (tune, bend) in [(0.0, 0.0), (20.0, 0.0), (-35.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.0, 0.5)] {
        let want = f64::from(tune) + 200.0 * f64::from(bend);
        assert!((run(tune, bend) - want).abs() < 3.0, "tune {tune} bend {bend}: {:+.1} cents", run(tune, bend));
    }
}

#[test]
fn a_harder_hand_is_louder() {
    let fs = 48_000.0;
    for name in ["Glass Kingdom", "Machine Rain Dance", "Father Piano", "Sail Away Pizz"] {
        let run = |v: u8| {
            let mut e = with(fs, sound(name));
            e.note_on(0, 60, v);
            db(rms(&render(&mut e, fs, 0.6)[0]))
        };
        assert!(run(120) > run(40) + 2.0, "{name}: {:.1} -> {:.1}", run(40), run(120));
    }
}

/// The hold pedal keeps a released key, and lets go of it.
#[test]
fn the_pedal_holds() {
    let fs = 48_000.0;
    let mut e = with(fs, &plain());
    e.pedal(true);
    e.note_on(0, 60, 100);
    render(&mut e, fs, 0.2);
    e.note_off(0, 60);
    render(&mut e, fs, 0.6);
    let held = rms(&render(&mut e, fs, 0.2)[0]);
    e.pedal(false);
    render(&mut e, fs, 0.4);
    let gone = rms(&render(&mut e, fs, 0.1)[0]);
    assert!(held > 1e-2 && gone < 1e-3 * held, "{held} -> {gone}");
}

/// Over MIDI: volume and expression, and hosts that open with zeros.
#[test]
fn controllers_reach_the_instrument() {
    let level = |cc: u8, v: &'static [f32]| {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .block_size(64)
            .duration(Duration::from_millis(900))
            .script(move |s| {
                for v in v {
                    s.cc(cc, *v);
                }
                s.note_on(64, 0.8);
            })
            .run();
        assertions::assert_no_nans(&r);
        db(rms(&r.output[0][12_000..40_000]))
    };
    for cc in [7, 11] {
        let open = level(cc, &[1.0]);
        let half = level(cc, &[0.5]);
        assert!((10.0..14.0).contains(&(open - half)), "controller {cc} half way: {:.1} dB", half - open);
        assert!((level(cc, &[0.0]) - open).abs() < 0.5);
        assert!(level(cc, &[1.0, 0.0]) < open - 60.0);
    }
}

/// A program change is another factory sound, and the panel hears of it.
#[test]
fn a_program_change_is_another_sound() {
    let mut state = IkutaroState { engine: Some(Engine::new(48_000.0)), ..Default::default() };
    let params = IkutaroParams::new();
    let before = params.sound.epochs();
    Ikutaro::event(&mut state, &params, &EventBody::ProgramChange { group: 0, channel: 0, program: 17 });
    assert!(params.sound.copy() == library::factory()[17].patch);
    assert_ne!(params.sound.epochs().0, before.0);
    assert_eq!(state.seen, params.sound.epochs());
}

/// The first note after a program change comes while the last sound is still on its way out. It is not lost.
#[test]
fn a_key_right_after_a_program_change_is_heard() {
    let fs = 48_000.0;
    let mut e = with(fs, sound("Two Hearts Pad"));
    for n in [48u8, 55, 64] {
        e.note_on(0, n, 100);
    }
    render(&mut e, fs, 0.5);
    e.replace(sound("Father Piano"));
    e.note_on(0, 72, 100);
    e.note_on(0, 76, 100);
    e.note_off(0, 76);
    render(&mut e, fs, 0.02);
    assert_eq!(e.sounding, [2, 2], "the keys pressed for the new sound");
    let x = render(&mut e, fs, 0.3);
    assert!(rms(&x[0]) > 0.005);
    e.note_off(0, 72);
    render(&mut e, fs, 3.0);
    assert_eq!(e.sounding, [0, 0], "a key hangs");
}

/// The second partial of a ring pair is multiplied by the first: sum and difference of the two pitches, neither pitch itself.
#[test]
fn a_ring_pair_gives_sums_and_differences() {
    let fs = 48_000.0;
    let mut b = plain();
    b.0[COMMON[0] + c::STRUCTURE] = 1;
    b.0[COMMON[0] + c::SOUNDING] = 3;
    b.0[COMMON[0] + c::BALANCE] = 100;
    let (one, two) = (PARTIAL[0][0], PARTIAL[0][1]);
    let copy: Vec<u8> = b.0[one..one + 54].to_vec();
    b.0[two..two + 54].copy_from_slice(&copy);
    // two sines, a fifth and a bit apart
    b.0[one + p::CUTOFF] = 37;
    b.0[two + p::CUTOFF] = 37;
    b.0[two + p::COARSE] = 43;
    let mut e = with(fs, &b);
    e.settings.grain = false;
    e.note_on(0, 69, 127);
    let x = render(&mut e, fs, 1.2);
    let size = |f: f64| {
        let (r, i) = probe(&x[0][9600..], fs, f, 32_768);
        20.0 * ((r * r + i * i).sqrt() / 8192.0).log10()
    };
    let (f1, f2) = (hertz(69.0), hertz(76.0));
    assert!(size(f2 + f1) > -60.0 && (size(f2 + f1) - size(f2 - f1)).abs() < 3.0, "sum {:.1} dB, difference {:.1} dB", size(f2 + f1), size(f2 - f1));
    assert!(size(f1).max(size(f2)) < size(f2 + f1) - 30.0, "the pitches themselves come through: {:.1} and {:.1} dB", size(f1), size(f2));
}

#[test]
fn panic_silences_everything_at_once() {
    let r = driver!(Plugin)
        .sample_rate(48_000.0)
        .channels(2)
        .block_size(64)
        .duration(Duration::from_millis(1600))
        .script(|s| {
            s.set_param(P::Reverb, 50.0);
            s.cc(64, 1.0);
            for n in [48, 55, 60, 64, 67] {
                s.note_on(n, 1.0);
            }
            s.wait_ms(1000);
            s.cc(120, 0.0);
            s.wait_ms(580);
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 48_000;
    let before = rms(&r.output[0][sr * 8 / 10..sr]);
    let after = r.output[0][sr + sr / 50..sr + sr / 4].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(before > 0.005, "nothing sounding before the panic");
    assert!(after == 0.0, "still sounding after it: {after}");
}

#[test]
fn process_is_allocation_free() {
    assert!(truce_core::rt::is_active(), "run with --features rt-paranoid");
    truce_core::rt::set_check_dealloc(true);
    assert_no_audio_alloc(|| {
        driver!(Plugin)
            .duration(Duration::from_millis(900))
            .script(|s| {
                s.cc(64, 1.0);
                for n in [48, 55, 60, 64] {
                    s.note_on(n, 0.9);
                }
                s.set_param(P::Cutoff, 20.0);
                s.set_param(P::Chase, 1.0);
                s.set_param(P::Glide, 1.0);
                s.set_param(P::Voices, 2.0);
                s.set_param(P::Reverb, 30.0);
                s.set_param(P::Chorus, -30.0);
                s.set_param(P::Tune, 12.0);
                s.wait_ms(60);
                for n in 30..100 {
                    s.note_on(n, 0.7);
                }
                s.cc(1, 1.0);
                s.cc(65, 1.0);
                s.pitch_bend(0.7);
                s.wait_ms(60);
                for program in [5u8, 40, 90, 127] {
                    s.raw(EventBody::ProgramChange { group: 0, channel: 0, program });
                    for n in 36..60 {
                        s.note_on(n, 1.0);
                    }
                    s.wait_ms(90);
                }
                s.cc(64, 0.0);
                s.wait_ms(100);
                s.cc(123, 0.0);
                s.wait_ms(60);
                s.cc(120, 0.0);
                s.wait_ms(40);
            })
            .run()
    });
    truce_core::rt::set_check_dealloc(false);
}

/// The gate above is only worth something if it can fail.
#[test]
fn the_rt_checker_catches_an_allocation() {
    assert!(truce_core::rt::is_active(), "run with --features rt-paranoid");
    truce_test::assert_audio_alloc(|| {
        let _rt = truce_core::rt::RtSection::enter();
        std::hint::black_box(vec![0u8; 64]);
    });
}

/// Hosts may ask for any rate.
#[test]
fn any_rate_plays() {
    for fs in [8_000.0, 11_025.0, 22_050.0, 32_000.0, 44_099.5, 176_400.0, 384_000.0] {
        let mut e = with(fs, sound("Glass Kingdom"));
        e.note_on(0, 60, 100);
        let x = render(&mut e, fs, 0.5);
        assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() < 2.0), "{fs}");
        assert!(rms(&x[0]) > 0.005, "{fs}: silent");
    }
}

/// Bytes nobody would have written: the engine plays them all and stays within reason.
#[test]
fn any_bytes_are_a_sound() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut byte = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 24) as u8
    };
    for round in 0..160 {
        let raw: Vec<u8> = (0..448).map(|_| byte() & 127).collect();
        let b = Patch::from_bytes(&raw).expect("448 bytes");
        let mut e = with(48_000.0, &b);
        e.settings.voices = 64;
        for i in 0..8 {
            e.hands(0, |h| (h.bend, h.lever, h.pressure) = (1.0 - 0.25 * i as f32, 127.0, 127.0));
            e.note_on(0, byte() & 127, (byte() & 127).max(1));
            let x = render(&mut e, 48_000.0, 0.05);
            let peak = x.iter().flatten().fold(0.0f32, |m, v| if v.is_finite() { m.max(v.abs()) } else { f32::INFINITY });
            assert!(peak < 8.0, "round {round}: {peak}");
        }
    }
}

#[test]
fn extreme_settings_stay_finite_and_bounded() {
    for (hi, program) in [(true, 0u8), (true, 5), (true, 70), (false, 40), (false, 100)] {
        for fs in [22_050.0, 48_000.0, 192_000.0] {
            let r = driver!(Plugin)
                .sample_rate(fs)
                .channels(2)
                .duration(Duration::from_millis(900))
                .script(move |s| {
                    for i in &IkutaroParams::new().param_infos() {
                        s.set_param(i.id, i.range.denormalize(if hi { 1.0 } else { 0.0 }));
                    }
                    s.set_param(P::Volume, 0.0);
                    s.raw(EventBody::ProgramChange { group: 0, channel: 0, program });
                    s.cc(64, 1.0);
                    s.cc(1, 1.0);
                    for n in (0..128u8).step_by(3) {
                        s.note_on(n, 1.0);
                        s.wait_ms(4);
                    }
                    s.pitch_bend(1.0);
                    for n in (1..128u8).step_by(3) {
                        s.note_on(n, 1.0);
                    }
                    s.wait_ms(400);
                    s.pitch_bend(-1.0);
                })
                .run();
            assertions::assert_no_nans(&r);
            assertions::assert_peak_below(&r, 4.0);
        }
    }
}

/// A chord on every factory sound: heard, not too loud, and never louder than the converter.
#[test]
fn every_sound_sounds() {
    for e in library::factory() {
        let mut en = with(48_000.0, &e.patch);
        for n in [48u8, 60, 64, 67, 72] {
            en.note_on(0, n, 90);
        }
        let x = render(&mut en, 48_000.0, 6.0);
        let peak = x.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        // the loudest half second
        let level = x[0].chunks(24_000).zip(x[1].chunks(24_000)).map(|(l, r)| db((0.5 * (rms(l).powi(2) + rms(r).powi(2))).sqrt())).fold(-99.0, f32::max);
        assert!((-30.0..-4.0).contains(&level), "{}: {level:.1} dBFS", e.name);
        assert!(peak < 1.6, "{}: peak {peak}", e.name);
    }
}

/// The output does not depend on how the host slices time.
#[test]
fn block_size_does_not_matter() {
    let run = |sizes: &'static [usize]| {
        let mut e = with(48_000.0, sound("Glass Kingdom"));
        for n in [48u8, 60, 64, 67] {
            e.note_on(0, n, 100);
        }
        let mut out = Vec::new();
        let mut k = 0;
        while out.len() < 48_000 {
            let n = sizes[k % sizes.len()].min(48_000 - out.len());
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            e.render(&mut l, &mut r);
            out.extend_from_slice(&l);
            k += 1;
        }
        out
    };
    let a = run(&[512]);
    for sizes in [&[64usize][..], &[2048], &[32], &[1, 7, 64, 333, 1024, 3]] {
        let b = run(sizes);
        let off = a.iter().zip(&b).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
        assert!(off < 1e-5, "blocks of {sizes:?} differ by {off}");
    }
}

/// With nothing ringing the engine stops and gives exact zeros; a key wakes it at once.
#[test]
fn silence_costs_nothing_and_a_key_wakes_it() {
    let fs = 48_000.0;
    let mut e = with(fs, sound("Glass Kingdom"));
    assert!(e.is_asleep(), "awake before anything was played");
    e.note_on(0, 64, 90);
    render(&mut e, fs, 0.5);
    assert!(!e.is_asleep(), "asleep under a held key");
    e.note_off(0, 64);
    render(&mut e, fs, 25.0);
    assert!(e.is_asleep(), "still at work long after the release");
    assert!(render(&mut e, fs, 0.01).iter().flatten().all(|v| *v == 0.0));
    e.note_on(0, 67, 90);
    let peak = render(&mut e, fs, 0.3)[0].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak > 0.01, "no sound after waking: {peak}");
}

/// More keys than there are voices: the oldest leave, and nobody hears a click.
#[test]
fn a_full_house_does_not_click() {
    let fs = 48_000.0;
    let mut b = plain();
    b.0[PARTIAL[0][0] + p::CUTOFF] = 40;
    b.0[PARTIAL[0][0] + p::TVA_T1] = 30;
    b.0[PARTIAL[0][0] + p::TVA_L1] = 100;
    let mut e = with(fs, &b);
    e.settings.voices = 16;
    let mut out = Vec::new();
    for i in 0..300u32 {
        e.note_on(0, 48 + (i * 7 % 36) as u8, 60);
        out.extend(render(&mut e, fs, 0.015)[0].iter());
    }
    // third differences: the notes hardly show in them, a corner does
    let corner = |x: &[f32]| x.windows(4).fold(0.0f32, |m, w| m.max((w[3] - w[0] - 3.0 * (w[2] - w[1])).abs()));
    let n = (0.015 * fs) as usize;
    let (free, full) = (corner(&out[2 * n..15 * n]), corner(&out[60 * n..]));
    assert!(full < 2.5 * free, "corners of {full} against {free}");
}

/// Knobs turned while a chord sounds do not leave marks.
#[test]
fn knobs_turn_without_clicks() {
    let fs = 48_000.0;
    let mut e = with(fs, sound("Two Hearts Pad"));
    for n in [48u8, 55, 64] {
        e.note_on(0, n, 90);
    }
    render(&mut e, fs, 2.5);
    let still = render(&mut e, fs, 1.0)[0].clone();
    let corner = |x: &[f32]| x.windows(4).fold(0.0f32, |m, w| m.max((w[3] - w[0] - 3.0 * (w[2] - w[1])).abs()));
    let mut out = Vec::new();
    for i in 0..100 {
        let v = i % 21 - 10;
        e.settings.balance = v;
        e.settings.chorus = -v;
        e.settings.reverb = v;
        e.settings.partials = [v, -v];
        out.extend(render(&mut e, fs, 0.01)[0].iter());
    }
    assert!(corner(&out) < 3.0 * corner(&still).max(2e-4), "corners of {} against {}", corner(&out), corner(&still));
}

fn shoot(path: &str, editor: ui::Window, params: &Arc<IkutaroParams>, w: u32, h: u32, scale: f64) {
    let mut e = EguiEditor::with_ui(params.clone(), (ui::WINDOW_W, ui::WINDOW_H), editor)
        .with_visuals(ui::visuals())
        .resizable(true)
        .min_size((ui::MIN_W, ui::MIN_H))
        .max_size((ui::MAX_W, ui::MAX_H))
        .into_editor();
    e.set_scale_factor(scale);
    assert!(e.set_size(w, h) || (w, h) == (ui::WINDOW_W, ui::WINDOW_H), "{w}x{h} refused");
    let (px, pw, ph) = e.screenshot(params.clone()).expect("the panel can be painted without a window");
    truce_test::save_png(std::path::Path::new(path), &px, pw, ph);
}

/// What a player sees with a chord held.
fn pose(params: &IkutaroParams, name: &str, loud: f32) {
    params.sound.replace(sound(name));
    for (i, v) in [0.12, -0.31, 0.22, 0.05, 0.4, -0.2].into_iter().enumerate() {
        store_f32(&params.ui.lfo[i], v * loud.min(1.0));
    }
    let n = if loud > 0.0 { 5 } else { 0 };
    params.ui.voices[0].store(n, Ordering::Relaxed);
    params.ui.voices[1].store(n, Ordering::Relaxed);
    store_f32(&params.ui.peak[0], 0.42 * loud);
    store_f32(&params.ui.peak[1], 0.35 * loud);
}

/// Pictures of the panel. `cargo test --release --lib screenshots -- --ignored`
#[test]
#[ignore = "writes PNGs for a visual check"]
fn screenshots() {
    let out = std::env::var("SHOTS").unwrap_or_else(|_| "renders/shots".into());
    std::fs::create_dir_all(&out).unwrap();
    let params = Arc::new(IkutaroParams::new());
    let (w, h) = (ui::WINDOW_W, ui::WINDOW_H);
    let window = |f: &dyn Fn(&mut ui::Desk)| ui::Window::posed(params.clone(), f);
    let sizes = [("small", ui::MIN_W, ui::MIN_H), ("tall", 700, 1100), ("panel", 1500, 420), ("square", 900, 900), ("hd", 1920, 1080)];
    pose(&params, "Glass Kingdom", 1.0);
    shoot(&format!("{out}/play.png"), window(&|_| {}), &params, w, h, 2.0);
    pose(&params, "Mirror Glance", 0.0);
    for (id, v) in [
        (P::Cutoff, 18.0),
        (P::Resonance, 12.0),
        (P::Attack, 22.0),
        (P::Release, -14.0),
        (P::Vibrato, 16.0),
        (P::Speed, 14.0),
        (P::Chorus, 24.0),
        (P::Reverb, 20.0),
        (P::Upper, 20.0),
        (P::Balance, 16.0),
    ] {
        params.set_plain(id.into(), v);
    }
    shoot(&format!("{out}/play-turned.png"), window(&|_| {}), &params, w, h, 1.0);
    for (name, w, h) in sizes {
        pose(&params, "Machine Rain Dance", 1.0);
        shoot(&format!("{out}/play-{name}.png"), window(&|_| {}), &params, w, h, 1.0);
        shoot(&format!("{out}/edit-{name}.png"), window(&|d| (d.page, d.focus) = (ui::Page::Edit, 0)), &params, w, h, 1.0);
        shoot(&format!("{out}/shelves-{name}.png"), window(&|d| d.browsing = true), &params, w, h, 1.0);
    }
    pose(&params, "Glass Kingdom", 1.0);
    for focus in 0..7 {
        shoot(&format!("{out}/edit-{focus}.png"), window(&|d| (d.page, d.focus) = (ui::Page::Edit, focus)), &params, w, h, 1.0);
    }
    shoot(&format!("{out}/edit.png"), window(&|d| (d.page, d.focus) = (ui::Page::Edit, 0)), &params, w, h, 2.0);
    shoot(&format!("{out}/shelves.png"), window(&|d| d.browsing = true), &params, w, h, 2.0);
    shoot(&format!("{out}/naming.png"), window(&|d| d.naming = Some("Mine".into())), &params, w, h, 1.0);
}

/// How fast it is, in percent of one core of the machine this runs on.
/// `cargo test --release --lib cost_of -- --ignored --nocapture --test-threads 1`
#[test]
#[ignore = "a measurement"]
fn cost_of_playing() {
    let _ftz = denormals::NoDenormals::new();
    let fs = 48_000.0;
    let best = |e: &mut Engine| {
        let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
        let mut best = f64::MAX;
        for _ in 0..80 {
            if e.is_asleep() {
                break;
            }
            let t0 = std::time::Instant::now();
            for _ in 0..30 {
                e.render(&mut l, &mut r);
                std::hint::black_box((&l, &r));
            }
            if !e.is_asleep() {
                best = best.min(t0.elapsed().as_secs_f64() / 0.08);
            }
        }
        100.0 * best
    };
    // two tones of drawn waves, two tones of remembered ones, and the most there can be
    for (name, keys, voices) in
        [("Glass Kingdom", 0, 32), ("Glass Kingdom", 8, 32), ("Opening Credits", 8, 32), ("Cathedral Dust", 8, 32), ("Machine Rain Dance", 8, 32), ("Two Hearts Pad", 32, 64)]
    {
        let mut e = with(fs, sound(name));
        e.settings.voices = voices;
        e.pedal(true);
        for i in 0..keys {
            e.note_on(0, 36 + i * 2, 100);
        }
        if keys == 0 {
            // the last of a chord: only the space is still at work
            e.note_on(0, 60, 100);
            render(&mut e, fs, 0.1);
            e.pedal(false);
            e.note_off(0, 60);
            while e.sounding != [0, 0] {
                render(&mut e, fs, 0.05);
            }
        } else {
            render(&mut e, fs, 0.2);
        }
        println!("{name}, {} voices: {:.2} % of one core", e.sounding[0] + e.sounding[1], best(&mut e));
    }
    println!("an engine: {} kB", (size_of::<Engine>() + heap_of(&with(fs, sound("Glass Kingdom")))) / 1024);
}

/// What an engine keeps on the heap.
fn heap_of(e: &Engine) -> usize {
    e.heap()
}

/// The same for the parts that cost what they cost however many keys are down.
#[test]
#[ignore = "a measurement"]
fn cost_of_the_parts() {
    use crate::dsp::{chorus::Chorus, eq::Eq, output::Output, partial::BLOCK, reverb::Reverb};
    let _ftz = denormals::NoDenormals::new();
    let time = |what: &str, f: &mut dyn FnMut()| {
        let mut best = f64::MAX;
        for _ in 0..60 {
            let t0 = std::time::Instant::now();
            // a tenth of a second
            for _ in 0..100 {
                f();
            }
            best = best.min(t0.elapsed().as_secs_f64() / 0.1);
        }
        println!("{what}: {:.3} % of one core", 100.0 * best);
    };
    let mut x = [0.0f32; BLOCK];
    for (i, v) in x.iter_mut().enumerate() {
        *v = 0.1 * (i as f32 * 0.7).sin();
    }
    for kind in [0u8, 5, 11, 14, 27] {
        let mut r = Reverb::default();
        r.jump(kind);
        time(&format!("space {}", kind + 1), &mut || {
            let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
            r.run(&x, 1.0, &mut a, &mut b);
            std::hint::black_box((a, b));
        });
    }
    for kind in [0u8, 1, 7] {
        let mut c = Chorus::new(false);
        c.set([kind, 50, 50]);
        time(&format!("chorus {}", kind + 1), &mut || {
            let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
            c.run(&x, 0.5, &mut a, &mut b);
            std::hint::black_box((a, b));
        });
    }
    for fs in [44_100.0, 48_000.0, 88_200.0] {
        let t0 = std::time::Instant::now();
        let a = Engine::new(fs);
        let first = t0.elapsed();
        let t0 = std::time::Instant::now();
        let b = Engine::new(fs);
        println!("a new engine at {fs}: {:.2} ms, the next one {:.2} ms", 1e3 * first.as_secs_f64(), 1e3 * t0.elapsed().as_secs_f64());
        std::hint::black_box((a, b));
    }
    let mut e = Eq::default();
    e.set([5, 15, 16, 1, 15]);
    time("equalizer", &mut || {
        let mut y = x;
        e.run(&mut y);
        std::hint::black_box(y);
    });
    for fs in [44_100.0, 48_000.0, 96_000.0] {
        let mut o = Output::new(fs);
        time(&format!("output at {fs}"), &mut || {
            let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
            while o.pull(&mut l, &mut r) > 0 {
                std::hint::black_box((&l, &r));
            }
            o.feed(&x, &x);
        });
    }
}
