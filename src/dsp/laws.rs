//! What a panel value means. The numbers come from the technique's own arithmetic; here they are said in the units a
//! musician or an engineer would use, and worked out on the spot.

use super::math::curve;

/// The machine's clock for everything that moves slowly: 10.24 ms.
pub const TICK: f32 = 0.01024;

/// A 0-100 value on the 0-255 scale the arithmetic uses.
pub fn byte(v: u8) -> i32 {
    ((v as i32 * 256 + 50) / 100).min(255)
}

/// How long a ramp over `d` level steps takes, in eighths of an octave of time: twice the distance, eight less.
pub fn span(d: i32) -> i32 {
    if d <= 0 { 1 } else { (8.0 * (103.0 / d as f32).log2()).floor() as i32 }
}

/// Level steps per second of a ramp of the given speed (1 to 127). Eight more double it.
pub fn ramp(speed: i32) -> f32 {
    2f32.powf(speed as f32 / 8.0) / 1.024
}

/// Key follow in units of pitch (4096 to the octave) per 1/256 semitone, times 2^14.
pub fn keyfollow(i: u8) -> i32 {
    const RATIO: [f32; 17] = [-1.0, -0.5, -0.25, 0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0, 1.25, 1.5, 2.0, 1.000_87, 1.004_21];
    (RATIO[i.min(16) as usize] * 21845.3).round() as i32
}

/// Filter bias: sixteenths of an octave of cutoff per semitone, times 128 (a full octave per octave at the end of the scale).
pub fn cutoff_bias(level: u8) -> i32 {
    const OCTAVES: [f32; 8] = [0.0, 0.065, 0.123, 0.2, 0.316, 0.498, 0.703, 0.996];
    let d = level as i32 - 7;
    (OCTAVES[d.unsigned_abs().min(7) as usize] * 128.0 * 16.0 / 12.0).round() as i32 * d.signum()
}

/// Amplifier bias: level steps lost per semitone, times 32. From 36 dB per octave down to nothing.
pub fn level_bias(level: u8) -> i32 {
    const DB_PER_OCTAVE: [f32; 13] = [36.0, 26.4, 19.35, 14.1, 10.45, 7.62, 5.65, 4.1, 2.96, 2.12, 1.41, 0.71, 0.0];
    (DB_PER_OCTAVE[level.min(12) as usize] / 12.0 / 0.376_287 * 32.0).round() as i32
}

/// Pitch envelope time in ticks.
pub fn pitch_time(t: i32) -> f32 {
    const EARLY: [(f32, f32); 4] = [(1.0, 1.0), (7.0, 7.0), (15.0, 23.0), (16.0, 26.0)];
    const LATE: [(f32, f32); 6] = [(16.0, 4.7), (22.0, 5.62), (30.0, 6.87), (38.0, 8.15), (44.0, 9.055), (50.0, 9.995)]; // log2
    let t = t as f32;
    if t <= 16.0 { curve(&EARLY, t).round() } else { 2f32.powf(curve(&LATE, t)).round() }
}

/// Pitch envelope level: 252 is an octave at a velocity factor of 65.
pub fn pitch_level(v: u8) -> i32 {
    const L: [(f32, f32); 9] = [(0.0, 0.0), (5.0, 5.0), (13.0, 21.0), (20.0, 42.0), (24.0, 58.0), (28.0, 78.0), (33.0, 105.0), (42.0, 168.0), (50.0, 252.0)];
    let d = v as i32 - 50;
    curve(&L, d.abs() as f32).round() as i32 * d.signum()
}

/// Vibrato depth, 0 to 127: gentle for the first half.
pub fn vibrato(v: u8) -> i32 {
    const D: [(f32, f32); 7] = [(0.0, 0.0), (40.0, 25.0), (50.0, 32.0), (60.0, 47.0), (70.0, 60.0), (86.0, 82.0), (100.0, 127.0)];
    curve(&D, v as f32).round() as i32
}

/// Portamento: semitones per second.
pub fn glide(time: u8) -> f32 {
    const R: [(f32, f32); 10] = [(1.0, 255.0), (16.0, 240.0), (31.0, 210.0), (43.0, 162.0), (50.0, 108.0), (58.0, 57.0), (66.0, 31.0), (75.0, 22.0), (88.0, 11.0), (99.0, 1.0)];
    curve(&R, time as f32) * 4.0 / 256.0 / TICK
}

/// LFO: periods per tick. Ten more double the rate; the slowest takes 42 s.
pub fn lfo_rate(v: u8) -> f32 {
    2f32.powf(v as f32 / 10.0) / 4096.0
}

/// LFO delay before the fade, in ticks.
pub fn lfo_delay(v: u8) -> f32 {
    if v == 0 { 0.0 } else { 0.246 / lfo_rate(100 - v.min(100)) }
}

/// LFO fade-in, in ticks: twice as long every eight steps.
pub fn lfo_fade(v: u8) -> f32 {
    const T: [f32; 13] = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 85.0, 128.0, 128.0, 255.0, 255.0, 255.0];
    T[(v as usize / 8).min(12)]
}

/// The two sides of a partial balance: 0.8 each in the middle.
pub fn partial_mix(v: u8) -> f32 {
    let v = v as f32;
    if v <= 50.0 { v * 0.016 } else { 0.8 + (v - 50.0) * 0.004 }
}

/// The two sides of a chorus balance: 0.75 each in the middle.
pub fn chorus_mix(v: u8) -> f32 {
    let v = v as f32;
    if v <= 50.0 { v * 0.015 } else { 0.75 + (v - 50.0) * 0.005 }
}

/// The direct sound under a reverb balance: whole up to the middle, then down to nothing.
pub fn dry_mix(v: u8) -> f32 {
    ((100.0 - v as f32) / 50.0).clamp(0.0, 1.0)
}

/// What a pitch (4096 to the octave) adds to the phase every sample, in steps of 1/2^19 of a period.
///
/// Whole steps, and found the way the original finds them, in twelve bits: two partials a cent apart beat at the rate this
/// rounding leaves them, so the rounding is part of the sound.
pub fn phase_step(pitch: i32) -> f32 {
    let v = (pitch + 32768).clamp(0, 0xefff);
    let octave = v >> 12;
    let place = ((v >> 3) & 511) as f32;
    let at = |p: f32| 4096.0 * (p / 512.0).exp2();
    let base = at(place).round() as i32;
    let rise = ((at(place + 1.0) - at(place)).round() as i32 * (v & 7)) >> 3;
    (((base + rise) << octave) >> 9) as f32
}
