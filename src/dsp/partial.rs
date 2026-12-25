//! One partial of sound: either a pulse or a sawtooth whose edges are pieces of a sine, or a wave read from memory.
//!
//! The synthesized wave is not filtered; it is drawn already filtered. One period has two flat stretches joined by
//! quarter sines, and the cutoff says how short those quarters are: `k` quarter sines would fit in the period. At `k` = 4
//! nothing but the quarters is left and the wave is a sine. Resonance is a decaying sine that starts at each edge, at the
//! frequency of the edge itself. A sawtooth is the pulse multiplied by the cosine of its own phase. All of it is a closed
//! formula of the phase, so every sample can be computed on its own, several at a time.

use super::math::{cos_turn, exp2, fract, sin_quarter, sin_turn};

/// The longest stretch computed in one go: a millisecond.
pub const BLOCK: usize = 32;
pub type Buf = [f32; BLOCK];

static RAMP: Buf = {
    let mut r = [0.0; BLOCK];
    let mut i = 0;
    while i < BLOCK {
        r[i] = i as f32;
        i += 1;
    }
    r
};

/// From a value at the start of the block to another at its end.
#[derive(Clone, Copy, Default, Debug)]
pub struct Line {
    pub from: f32,
    pub to: f32,
}

impl Line {
    pub fn flat(v: f32) -> Self {
        Self { from: v, to: v }
    }
}

/// The resonance of one partial, worked out from its 0-30 value.
#[derive(Clone, Copy, Default)]
pub struct Resonance {
    gain: f32,
    decay: [f32; 2],
}

impl Resonance {
    pub fn new(r: u8) -> Self {
        const LOSS: [f32; 8] = [127.0, 64.0, 48.0, 32.0, 20.0, 12.0, 8.0, 4.0];
        let r = r.min(30) + 1;
        let loss = LOSS[(r >> 2) as usize];
        Self { gain: 2.0 * exp2(r as f32 * 0.25 - 8.0), decay: [-loss / 64.0, -(loss + 1.0) / 64.0] }
    }
}

pub struct Shape {
    /// Phase at the first sample and its step, in periods of the pulse.
    pub phase: f32,
    pub step: f32,
    /// Level in steps of 1/16 octave; 256 is full scale.
    pub level: Line,
    /// Cutoff in octaves above the partial's own pitch.
    pub cutoff: Line,
    /// Octaves by which the high part of the pulse is narrower than half a period.
    pub width: Line,
    pub resonance: Resonance,
    pub saw: bool,
}

/// The smallest step of the original converters, relative to full scale.
pub const GRAIN: f32 = 8192.0;

/// Fills `out` (up to `BLOCK` samples) with the wave.
#[inline(never)]
pub fn wave(out: &mut [f32], s: &Shape, grain: bool) {
    // Two decisions are taken outside the loop, so that the loop itself has none.
    match (s.saw, grain) {
        (true, true) => draw::<true, true>(out, s),
        (true, false) => draw::<true, false>(out, s),
        (false, true) => draw::<false, true>(out, s),
        (false, false) => draw::<false, false>(out, s),
    }
}

#[inline(always)]
fn draw<const SAW: bool, const GRAINY: bool>(out: &mut [f32], s: &Shape) {
    let n = out.len().min(BLOCK);
    let per = 1.0 / n.max(1) as f32;
    let slope = |l: Line| (l.to - l.from) * per;
    let (dl, dc, dw) = (slope(s.level) / 16.0, slope(s.cutoff), slope(s.width));
    let l0 = s.level.from / 16.0 - 16.0;
    let Resonance { gain, decay } = s.resonance;
    for (o, &t) in out[..n].iter_mut().zip(&RAMP[..n]) {
        let th = fract(s.phase + s.step * t);
        let cut = s.cutoff.from + dc * t;
        let x = cut.clamp(0.0, 6.999);
        let k = 4.0 * exp2(x);
        let d = 0.5 * exp2(-(s.width.from + dw * t).clamp(0.0, x));
        // which of the two stretches: where it began, where it ends, its sign
        let second = th >= d;
        let (a, b, sign, fall) = if second { (d, 1.0, -1.0, decay[1]) } else { (0.0, d, 1.0, decay[0]) };
        let u = (th - a) * k;
        let v = ((b - th) * k).min(1.0);
        let edge = sin_quarter(u.min(v));
        // the ring that the edge at `a` sets off, held back where the next edge begins
        let r = sin_turn(u * 0.25);
        let r = if u < 1.0 { r * r } else { r };
        let hush = sin_quarter(v);
        let ring = gain * sin_quarter(x.min(1.0)) * r * hush * hush * exp2((u * fall).max(-40.0));
        let mut y = sign * (edge + ring);
        if SAW {
            y *= cos_turn(th);
        }
        // below its own pitch a sine can only get quieter: 12 dB per octave
        y *= exp2((l0 + dl * t).max(-16.0) + 2.0 * cut.min(0.0));
        if GRAINY {
            y = ((y * GRAIN) as i32) as f32 / GRAIN;
        }
        *o = y;
    }
}

/// A reader of the wave memory.
#[derive(Clone, Copy, Default)]
pub struct Reader {
    /// 32.32 fixed point, in words from the start of the wave.
    at: u64,
}

impl Reader {
    /// Reads `out.len()` samples `step` words apart. Returns false once a wave that is not looped has ended.
    #[inline(never)]
    pub fn read(&mut self, out: &mut [f32], mem: &[i16; super::waves::WORDS], w: super::waves::Wave, step: f32, level: Line, grain: bool) -> bool {
        let step = (step as f64 * 4_294_967_296.0) as u64;
        let mask = w.len - 1;
        let n = out.len();
        let (mut g, end) = (exp2(level.from / 16.0 - 16.0), exp2(level.to / 16.0 - 16.0));
        // Within a millisecond the level's curve is a constant ratio per sample.
        let ratio = if g > 0.0 && n > 0 { ((level.to - level.from) / (16.0 * n as f32)).exp2() } else { 1.0 };
        let mut at = self.at;
        let mut alive = true;
        for o in out.iter_mut() {
            let i = (at >> 32) as u32;
            let y = if !w.looped && i >= w.len {
                alive = false;
                0.0
            } else {
                let here = mem[(w.start + (i & mask)) as usize] as f32;
                let next = if !w.looped && i + 1 >= w.len { 0.0 } else { mem[(w.start + ((i + 1) & mask)) as usize] as f32 };
                // the original knows 128 places between two words
                let f = ((at >> 25) & 127) as f32 / 128.0;
                (here + (next - here) * f) / 32768.0 * g
            };
            *o = if grain { ((y * GRAIN) as i32) as f32 / GRAIN } else { y };
            at = at.wrapping_add(step);
            g *= ratio;
        }
        debug_assert!(!alive || (g - end).abs() <= end * 0.01 + 1e-6);
        self.at = if w.looped { at & (((w.len as u64) << 32) - 1) } else { at.min((w.len as u64 + 1) << 32) };
        alive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(saw: bool, cutoff: f32, width: f32, r: u8) -> Shape {
        Shape { phase: 0.0, step: 1.0 / 32.0, level: Line::flat(256.0), cutoff: Line::flat(cutoff), width: Line::flat(width), resonance: Resonance::new(r), saw }
    }

    #[test]
    fn a_closed_filter_leaves_a_sine() {
        let mut b = [0.0; BLOCK];
        wave(&mut b, &shape(false, 0.0, 3.0, 0), false);
        for (i, v) in b.iter().enumerate() {
            let s = (std::f32::consts::TAU * i as f32 / 32.0).sin();
            assert!((v - s).abs() < 1e-3, "{i}: {v} against {s}");
        }
    }

    #[test]
    fn an_open_one_leaves_a_pulse_of_the_asked_width() {
        let mut b = [0.0; BLOCK];
        wave(&mut b, &shape(false, 6.0, 1.0, 0), false);
        let high = b.iter().filter(|v| **v > 0.9).count();
        assert!((7..=8).contains(&high), "a quarter of the period, not {high}/32");
    }

    #[test]
    fn a_short_block_continues_where_the_last_one_stopped() {
        let (mut whole, mut parts) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut s = shape(true, 3.0, 0.5, 20);
        s.step = 0.0217;
        wave(&mut whole, &s, false);
        for (i, piece) in parts.chunks_mut(7).enumerate() {
            s.phase = fract(0.0217 * 7.0 * i as f32);
            wave(piece, &s, false);
        }
        for (a, b) in whole.iter().zip(&parts) {
            assert!((a - b).abs() < 2e-3);
        }
    }
}
