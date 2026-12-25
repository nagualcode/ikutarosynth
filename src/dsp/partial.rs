//! One partial of sound: either a pulse or a sawtooth whose edges are pieces of a sine, or a wave read from memory.
//!
//! The synthesized wave is not filtered; it is drawn already filtered. One period has two flat stretches joined by
//! quarter sines, and the cutoff says how short those quarters are: `k` quarter sines would fit in the period. At `k` = 4
//! nothing but the quarters is left and the wave is a sine. Resonance is a decaying sine that starts at each edge, at the
//! frequency of the edge itself. A sawtooth is the pulse multiplied by the cosine of its own phase. All of it is a closed
//! formula of the phase, so every sample can be computed on its own, several at a time.
//!
//! Everything the formula takes as a power of two (level, cutoff, width) moves in a straight line before it becomes one. A
//! straight line in the exponent is a constant ratio from one sample to the next, so the power is worked out at the two
//! ends of a block only, and in between it is multiplied.

use super::math::{exp2, exp2_rough, int, least, mla, most, odd, sin_quarter};

/// The stretch computed in one go: a millisecond.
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
/// Below this level nothing is left of a wave once it has been cut down to those steps, however hard it rings.
pub const FAINT: f32 = 24.0;

/// `from`, and then each number the one before it times `ratio`.
#[inline(always)]
fn geometric(from: f32, ratio: f32) -> Buf {
    const LANES: usize = 8;
    let mut lane = [from; LANES];
    for i in 1..LANES {
        lane[i] = lane[i - 1] * ratio;
    }
    let far = {
        let two = ratio * ratio;
        let four = two * two;
        four * four
    };
    let mut out = [0.0; BLOCK];
    for piece in out.as_chunks_mut::<LANES>().0 {
        for (o, l) in piece.iter_mut().zip(&mut lane) {
            *o = *l;
            *l *= far;
        }
    }
    out
}

/// Fills `out` with the wave. The lines of `s` run over the first `n` samples and go on as they were after that.
///
/// In two passes, because everything at once needs more numbers in hand than a processor has registers. Decisions that
/// hold for the whole block are taken outside of the loops, so that the loops themselves have none.
#[inline(never)]
pub fn wave(out: &mut Buf, s: &Shape, n: usize, grain: bool) {
    let mut at = Place { quarters: [0.0; BLOCK], left: [0.0; BLOCK], fall: [0.0; BLOCK], gain: [0.0; BLOCK] };
    let (low, high) = (s.cutoff.from.min(s.cutoff.to), s.cutoff.from.max(s.cutoff.to));
    match (s.saw, low >= 0.0 && high < 6.999) {
        (true, true) => at.walk::<true, true>(s, n),
        (true, false) => at.walk::<true, false>(s, n),
        (false, true) => at.walk::<false, true>(s, n),
        (false, false) => at.walk::<false, false>(s, n),
    }
    match (low >= 1.0, grain) {
        (true, true) => at.draw::<true, true>(out, s, n),
        (true, false) => at.draw::<true, false>(out, s, n),
        (false, true) => at.draw::<false, true>(out, s, n),
        (false, false) => at.draw::<false, false>(out, s, n),
    }
}

/// Where every sample of a block stands between two edges.
struct Place {
    /// Quarter sines since the last edge, and to the next one but no more than one.
    quarters: Buf,
    left: Buf,
    /// How far a ring has died away since, as a power of two.
    fall: Buf,
    /// The level, with the sign of the stretch, and for a saw with the cosine of the phase.
    gain: Buf,
}

impl Place {
    #[inline(always)]
    fn walk<const SAW: bool, const INSIDE: bool>(&mut self, s: &Shape, n: usize) {
        let per = 1.0 / n.max(1) as f32;
        let along = |l: Line, scale: f32, less: f32| geometric(exp2(l.from * scale - less), if l.from == l.to { 1.0 } else { exp2((l.to - l.from) * per * scale) });
        let positive = |l: Line| Line { from: l.from.max(0.0), to: l.to.max(0.0) };
        let levels = along(positive(s.level), 1.0 / 16.0, 16.0);
        let quarters = along(s.cutoff, 1.0, -2.0);
        let widths = along(positive(s.width), -1.0, 1.0);
        // the first stretch is never shorter than its two quarters
        let shortest = along(s.cutoff, -1.0, 1.0);
        let decay = s.resonance.decay;
        let Self { quarters: us, left: vs, fall: falls, gain: gains } = self;
        for i in 0..BLOCK {
            let (k, g) = if INSIDE {
                (quarters[i], levels[i])
            } else {
                // below its own pitch a sine can only get quieter: 12 dB per octave
                let under = least(quarters[i] * 0.25, 1.0);
                (least(most(quarters[i], 4.0), 511.6), levels[i] * (under * under))
            };
            let d = least(most(widths[i], shortest[i]), 0.5);
            let th = mla(s.step, RAMP[i], s.phase);
            let th = th - int(th) as f32;
            // which of the two stretches: where it began, where it ends, its sign
            let second = th >= d;
            let (a, b) = if second { (d, 1.0) } else { (0.0, d) };
            let g = if second { -g } else { g };
            let u = (th - a) * k;
            us[i] = u;
            vs[i] = least((b - th) * k, 1.0);
            falls[i] = u * if second { decay[1] } else { decay[0] };
            gains[i] = if SAW { g * odd((th - 0.5).abs() - 0.25) } else { g };
        }
    }

    #[inline(always)]
    fn draw<const OPEN: bool, const GRAINY: bool>(&self, out: &mut Buf, s: &Shape, n: usize) {
        let gain = s.resonance.gain;
        let (cut, slope) = (s.cutoff.from, (s.cutoff.to - s.cutoff.from) / n.max(1) as f32);
        for i in 0..BLOCK {
            let (u, v) = (self.quarters[i], self.left[i]);
            let edge = sin_quarter(least(u, v));
            // the ring that the last edge has set off, held back where the next one begins
            let w = mla(u, 0.25, 0.25);
            let r = odd(0.25 - (w - int(w) as f32 - 0.5).abs());
            let r = if u < 1.0 { r * r } else { r };
            let hush = sin_quarter(v);
            // a sine has no edges, and nothing to ring
            let strong = if OPEN { gain } else { gain * sin_quarter(least(most(mla(slope, RAMP[i], cut), 0.0), 1.0)) };
            let y = mla(strong * r * (hush * hush), exp2_rough(most(self.fall[i], -40.0)), edge) * self.gain[i];
            out[i] = if GRAINY { int(y * GRAIN) as f32 / GRAIN } else { y };
        }
    }
}

/// A reader of the wave memory.
#[derive(Clone, Copy, Default)]
pub struct Reader {
    /// 32.32 fixed point, in words from the start of the wave.
    at: u64,
}

impl Reader {
    /// Moves on by `n` samples without reading any.
    pub fn skip(&mut self, n: usize, w: super::waves::Wave, step: f32) -> bool {
        let step = (step as f64 * 4_294_967_296.0) as u64;
        let last = self.at.wrapping_add(step.wrapping_mul(n.saturating_sub(1) as u64)) >> 32;
        let at = self.at.wrapping_add(step.wrapping_mul(n as u64));
        self.at = if w.looped { at & (((w.len as u64) << 32) - 1) } else { at.min((w.len as u64 + 1) << 32) };
        w.looped || last < w.len as u64
    }

    /// Reads samples `pace` words apart, `n` of which count. Returns false once a wave that is not looped has ended.
    #[inline(never)]
    pub fn read(&mut self, out: &mut Buf, n: usize, mem: &[i16; super::waves::WORDS], w: super::waves::Wave, pace: f32, level: Line, grain: bool) -> bool {
        let step = (pace as f64 * 4_294_967_296.0) as u64;
        let mask = w.len - 1;
        let (mut here, mut next, mut part) = ([0.0f32; BLOCK], [0.0f32; BLOCK], [0.0f32; BLOCK]);
        // the original knows 128 places between two words
        let place = |at: u64| ((at >> 32) as u32, ((at >> 25) & 127) as f32);
        let mut at = self.at;
        let last = at.wrapping_add(step.wrapping_mul(BLOCK as u64)) >> 32;
        if w.looped || last + 1 < w.len as u64 {
            for i in 0..BLOCK {
                let (j, f) = place(at);
                here[i] = mem[(w.start + (j & mask)) as usize] as f32;
                next[i] = mem[(w.start + ((j + 1) & mask)) as usize] as f32;
                part[i] = f;
                at = at.wrapping_add(step);
            }
        } else {
            // the wave ends in this block: zeros from there on
            let word = |j: u32| if j < w.len { mem[(w.start + j) as usize] as f32 } else { 0.0 };
            for i in 0..BLOCK {
                let (j, f) = place(at);
                (here[i], next[i], part[i]) = (word(j), if j < w.len { word(j + 1) } else { 0.0 }, f);
                at = at.wrapping_add(step);
            }
        }
        let alive = self.skip(n, w, pace);
        // Within a millisecond the level's curve is a constant ratio per sample.
        let slope = (level.to - level.from) / (16.0 * n.max(1) as f32);
        let g = geometric(exp2(level.from / 16.0 - 16.0), if slope == 0.0 { 1.0 } else { exp2(slope) });
        if grain {
            for i in 0..BLOCK {
                let y = mla(next[i] - here[i], part[i] / 128.0, here[i]) * (GRAIN / 32768.0) * g[i];
                out[i] = int(y) as f32 / GRAIN;
            }
        } else {
            for i in 0..BLOCK {
                out[i] = mla(next[i] - here[i], part[i] / 128.0, here[i]) / 32768.0 * g[i];
            }
        }
        alive
    }
}

#[cfg(test)]
mod tests {
    use super::super::math::{cos_turn, fract, sin_turn};
    use super::*;

    fn shape(saw: bool, cutoff: f32, width: f32, r: u8) -> Shape {
        Shape { phase: 0.0, step: 1.0 / 32.0, level: Line::flat(256.0), cutoff: Line::flat(cutoff), width: Line::flat(width), resonance: Resonance::new(r), saw }
    }

    /// The same wave the long way round: every power and every sine worked out for every sample.
    fn plain(out: &mut Buf, s: &Shape, n: usize) {
        let at = |l: Line, t: usize| l.from + (l.to - l.from) * t as f32 / n as f32;
        let Resonance { gain, decay } = s.resonance;
        for (t, o) in out.iter_mut().enumerate() {
            let th = fract(s.phase + s.step * t as f32);
            let cut = at(s.cutoff, t);
            let x = cut.clamp(0.0, 6.999);
            let k = 4.0 * x.exp2();
            let d = 0.5 * (-at(s.width, t).clamp(0.0, x)).exp2();
            let (a, b, sign, fall) = if th >= d { (d, 1.0, -1.0, decay[1]) } else { (0.0, d, 1.0, decay[0]) };
            let u = (th - a) * k;
            let v = ((b - th) * k).min(1.0);
            let r = sin_turn(u * 0.25);
            let r = if u < 1.0 { r * r } else { r };
            let hush = (v * std::f32::consts::FRAC_PI_2).sin();
            let ring = gain * (x.min(1.0) * std::f32::consts::FRAC_PI_2).sin() * r * hush * hush * (u * fall).max(-40.0).exp2();
            let y = sign * ((u.min(v) * std::f32::consts::FRAC_PI_2).sin() + ring) * if s.saw { cos_turn(th) } else { 1.0 };
            *o = y * ((at(s.level, t) / 16.0 - 16.0).max(-16.0) + 2.0 * cut.min(0.0)).exp2();
        }
    }

    /// The short way agrees with the long one to more than the original's own word length, whatever moves and however fast.
    #[test]
    fn the_short_way_round_is_the_same_wave() {
        let mut seed = 77u32;
        let mut dice = |a: f32, b: f32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            a + (b - a) * (seed >> 8) as f32 / 16_777_216.0
        };
        let (mut error, mut size) = (0.0f64, 0.0f64);
        for round in 0..4000 {
            let still = round % 3 == 0;
            let mut line = |a: f32, b: f32, reach: f32| {
                let from = dice(a, b);
                Line { from, to: if still { from } else { (from + dice(-reach, reach)).clamp(a, b) } }
            };
            // half an octave of level, a third of an octave of cutoff in a millisecond
            let (level, cutoff, width) = (line(120.0, 256.0, 8.0), line(-1.0, 6.9, 0.3), line(0.0, 3.0, 0.1));
            let s = Shape { phase: dice(0.0, 1.0), step: dice(0.0005, 0.2), level, cutoff, width, resonance: Resonance::new(dice(0.0, 30.99) as u8), saw: round % 2 == 0 };
            let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
            wave(&mut a, &s, BLOCK, false);
            plain(&mut b, &s, BLOCK);
            for (a, b) in a.iter().zip(&b) {
                error += f64::from(a - b).powi(2);
                size += f64::from(*b).powi(2);
            }
        }
        let null = 10.0 * (error / size).log10();
        assert!(null < -70.0, "the two differ by {null:.1} dB");
    }

    #[test]
    fn a_closed_filter_leaves_a_sine() {
        let mut b = [0.0; BLOCK];
        wave(&mut b, &shape(false, 0.0, 3.0, 0), BLOCK, false);
        for (i, v) in b.iter().enumerate() {
            let s = (std::f32::consts::TAU * i as f32 / 32.0).sin();
            assert!((v - s).abs() < 1e-3, "{i}: {v} against {s}");
        }
    }

    #[test]
    fn an_open_one_leaves_a_pulse_of_the_asked_width() {
        let mut b = [0.0; BLOCK];
        wave(&mut b, &shape(false, 6.0, 1.0, 0), BLOCK, false);
        let high = b.iter().filter(|v| **v > 0.9).count();
        assert!((7..=8).contains(&high), "a quarter of the period, not {high}/32");
    }

    #[test]
    fn a_wave_read_in_pieces_is_the_whole_wave() {
        let mem = super::super::waves::words();
        for n in [5u8, 60, 98] {
            let w = super::super::waves::wave(n);
            let (mut a, mut b) = (Reader::default(), Reader::default());
            let level = Line::flat(256.0);
            for round in 0..400 {
                let mut whole = [0.0; BLOCK];
                let x = a.read(&mut whole, BLOCK, mem, w, 0.73, level, false);
                let mut parts = [0.0; BLOCK];
                let mut y = true;
                let mut at = 0;
                for len in [7, 20, 5] {
                    let mut piece = [0.0; BLOCK];
                    y = b.read(&mut piece, len, mem, w, 0.73, level, false);
                    parts[at..at + len].copy_from_slice(&piece[..len]);
                    at += len;
                }
                assert!(whole == parts && x == y, "wave {n}, block {round}");
            }
        }
    }
}
