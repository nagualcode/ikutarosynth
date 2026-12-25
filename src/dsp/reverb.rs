//! Thirty-two spaces.
//!
//! A room is four diffusers and six damped combs, with nine early reflections taken before them. What makes each room is
//! not a list of numbers but a few laws: the combs' lengths grow by a constant ratio, their gains follow from one decay
//! time, their losses from one absorption per second, and the early reflections keep their pattern while the room stretches it.

use super::voice::RATE;

pub const NAMES: [&str; 32] = [
    "Small Hall",
    "Medium Hall",
    "Large Hall",
    "Chapel",
    "Box",
    "Small Metal Room",
    "Small Room",
    "Medium Room",
    "Med. Large Room",
    "Large Room",
    "Single Delay 112",
    "Cross Delay 180",
    "Cross Delay 225",
    "Cross Delay 149-297",
    "Short Gate",
    "Long Gate",
    "Bright Hall",
    "Large Cave",
    "Steel Pan",
    "Delay 248",
    "Delay 338",
    "Cross Delay 157",
    "Cross Delay 252",
    "Cross Delay 137-274",
    "Gate Reverb",
    "Reverse Gate 360",
    "Reverse Gate 480",
    "Slap Back 115",
    "Slap Back 130",
    "Slap Back 150",
    "Twisted Space",
    "Space",
];

#[derive(Clone, Copy)]
struct Room {
    /// Seconds to fall by 60 dB, and the treble lost on the way (per thousand samples).
    decay: f32,
    dull: f32,
    /// The shortest comb in samples, and how much longer each next one is.
    comb: f32,
    ratio: f32,
    /// Samples before the first diffuser, its and the others' lengths, their coefficient.
    before: f32,
    diffuse: [f32; 4],
    g: f32,
    /// The first reflection in samples, and how much each later one keeps of the one before.
    early: f32,
    keep: f32,
    /// How bright the room is spoken to.
    air: f32,
    late: f32,
    /// Everything comes this many samples later: the far wall of a slap back.
    lead: f32,
}

#[derive(Clone, Copy)]
enum Space {
    Room(Room),
    /// Right after `first` ms, left `second` ms later at `across`, and back again at `back`.
    Echo {
        first: f32,
        second: f32,
        across: f32,
        back: f32,
    },
    /// Ten reflections of a diffused sound, all there is: length in ms, slope of their gains in dB from first to last, diffusers' reach.
    Gate {
        ms: f32,
        slope: f32,
        reach: f32,
    },
}

const fn room(decay: f32, dull: f32, comb: f32, ratio: f32, before: f32, diffuse: [f32; 4], g: f32, early: f32, keep: f32, air: f32, late: f32) -> Space {
    Space::Room(Room { decay, dull, comb, ratio, before, diffuse, g, early, keep, air, late, lead: 0.0 })
}

const fn slap_back(lead: f32) -> Space {
    let diffuse = [769.0, 541.0, 263.0, 89.0];
    Space::Room(Room { decay: 2.4, dull: 0.05, comb: 1181.0, ratio: 1.119, before: 60.0, diffuse, g: 0.67, early: 40.0, keep: 0.8, air: 0.35, late: 0.25, lead })
}

const SPACES: [Space; 32] = [
    room(2.1, 0.031, 773.0, 1.147, 350.0, [695.0, 471.0, 311.0, 95.0], 0.683, 402.0, 0.951, 0.5, 0.247),
    room(3.1, 0.068, 1117.0, 1.147, 735.0, [995.0, 713.0, 205.0, 77.0], 0.684, 268.0, 0.987, 0.2, 0.243),
    room(3.65, 0.074, 1503.0, 1.147, 415.0, [1001.0, 633.0, 161.0, 49.0], 0.676, 167.0, 1.0, 0.38, 0.26),
    room(7.0, 0.021, 1384.0, 1.085, 1151.0, [727.0, 723.0, 277.0, 89.0], 0.744, 335.0, 0.999, 0.36, 0.182),
    room(0.39, 0.027, 1346.0, 1.0907, 1.0, [29.0, 17.0, 11.0, 5.0], 0.357, 100.0, 0.93, 0.0, 0.426),
    room(0.73, 0.187, 96.0, 1.091, 159.0, [29.0, 17.0, 11.0, 5.0], 0.626, 536.0, 0.792, 0.42, 0.149),
    room(0.93, 0.39, 555.0, 1.0908, 223.0, [199.0, 151.0, 83.0, 41.0], 0.592, 939.0, 0.724, 0.3, 0.294),
    room(1.16, 0.135, 932.0, 1.0978, 319.0, [313.0, 223.0, 127.0, 53.0], 0.607, 436.0, 0.895, 0.4, 0.315),
    room(2.07, 0.225, 1335.0, 1.0977, 255.0, [553.0, 312.0, 137.0, 43.0], 0.599, 335.0, 0.962, 0.35, 0.3),
    room(2.07, 0.038, 1346.0, 1.0906, 639.0, [695.0, 471.0, 311.0, 95.0], 0.665, 201.0, 0.983, 0.2, 0.301),
    Space::Echo { first: 112.6, second: 1.1, across: 1.0, back: 0.03 },
    Space::Echo { first: 180.1, second: 180.0, across: 0.3, back: 0.3 },
    Space::Echo { first: 225.2, second: 224.9, across: 0.36, back: 0.36 },
    Space::Echo { first: 148.7, second: 296.9, across: 0.75, back: 0.26 },
    Space::Gate { ms: 145.0, slope: 0.0, reach: 1.0 },
    Space::Gate { ms: 380.0, slope: -2.0, reach: 2.08 },
    // from here on the rooms are ours: only their kind was known
    room(3.3, 0.008, 1291.0, 1.131, 480.0, [829.0, 577.0, 233.0, 83.0], 0.66, 211.0, 0.98, 0.62, 0.24),
    room(9.5, 0.12, 1787.0, 1.109, 1900.0, [1213.0, 823.0, 401.0, 137.0], 0.72, 619.0, 0.97, 0.1, 0.2),
    room(0.85, 0.6, 21.0, 1.094, 90.0, [13.0, 11.0, 7.0, 5.0], 0.5, 260.0, 0.6, 0.2, 0.11),
    Space::Echo { first: 248.0, second: 1.3, across: 1.0, back: 0.32 },
    Space::Echo { first: 338.0, second: 1.3, across: 1.0, back: 0.32 },
    Space::Echo { first: 157.0, second: 157.0, across: 0.42, back: 0.42 },
    Space::Echo { first: 252.0, second: 252.0, across: 0.4, back: 0.4 },
    Space::Echo { first: 137.0, second: 274.0, across: 0.72, back: 0.3 },
    Space::Gate { ms: 260.0, slope: -4.0, reach: 1.5 },
    Space::Gate { ms: 300.0, slope: 22.0, reach: 1.6 },
    Space::Gate { ms: 400.0, slope: 24.0, reach: 2.1 },
    slap_back(3680.0),
    slap_back(4160.0),
    slap_back(4800.0),
    room(34.0, 0.004, 1999.0, 1.0006, 900.0, [1123.0, 787.0, 379.0, 131.0], 0.7, 900.0, 0.8, 0.3, 0.085),
    room(16.0, 0.045, 2011.0, 1.103, 2400.0, [1429.0, 907.0, 443.0, 157.0], 0.74, 800.0, 0.97, 0.3, 0.17),
];

/// How loud a space still is between `from` and `to` seconds after a click, 0 to 1. For the eye.
pub fn trace(kind: u8, from: f32, to: f32) -> f32 {
    match SPACES[kind as usize % 32] {
        Space::Room(r) => {
            let t = from - r.lead / RATE;
            if to <= r.lead / RATE { 0.0 } else { 10f32.powf(-1.5 * t.max(0.0) / r.decay) }
        }
        Space::Echo { first, second, across, back } => {
            let (mut t, mut g, mut top) = (first / 1000.0, 1.0f32, 0.0f32);
            while t < to && g > 0.01 {
                for (t, g) in [(t, g), (t + second / 1000.0, g * across)] {
                    if (from..to).contains(&t) {
                        top = top.max(g.sqrt());
                    }
                }
                t += (first + if second > 5.0 { second } else { 0.0 }) / 1000.0;
                g *= back;
            }
            top
        }
        Space::Gate { ms, slope, .. } => {
            if from * 1000.0 > ms {
                0.0
            } else {
                10f32.powf(slope.abs().min(24.0) * if slope > 0.0 { from * 1000.0 / ms - 1.0 } else { -from * 1000.0 / ms } / 40.0)
            }
        }
    }
}

/// The early reflections: when (of the first one's time), how loud, and on which side.
const REFLECTIONS: [(f32, f32, usize); 9] =
    [(1.0, 0.104, 0), (1.0, 0.103, 1), (1.129, 0.144, 0), (1.893, 0.14, 1), (2.683, -0.139, 0), (2.9, 0.054, 1), (3.94, -0.108, 0), (5.027, -0.132, 1), (5.381, -0.13, 0)];

/// A gate's ten reflections: when (of the last one's time) and how much of each reaches the two sides.
const VOLLEY: [(f32, f32, f32); 10] = [
    (0.139, 0.7, 0.7),
    (0.234, 0.92, 0.24),
    (0.317, 0.1, 0.96),
    (0.438, -0.95, 0.1),
    (0.535, -0.32, -0.88),
    (0.616, 0.94, 0.09),
    (0.714, 0.23, 0.91),
    (0.82, 0.9, -0.21),
    (0.902, 0.09, 0.91),
    (1.0, 0.65, 0.65),
];

const SIZE: usize = 1 << 15;
const MASK: usize = SIZE - 1;

/// The lines of the room in force, as places in one shared memory that everything moves through together.
#[derive(Clone, Copy, Default)]
struct Plan {
    early: [(usize, f32); 9],
    before: usize,
    diffuse: [(usize, usize); 4],
    comb: [(usize, usize); 6],
    loss: [f32; 6],
    fall: [f32; 6],
    volley: [(usize, f32, f32); 10],
    pre: (usize, usize),
}

pub struct Reverb {
    mem: Box<[f32; SIZE]>,
    at: usize,
    kind: u8,
    next: u8,
    plan: Plan,
    /// The gain while the space is being changed.
    fade: f32,
    input: f32,
    dull: [f32; 6],
}

fn samples(ms: f32) -> usize {
    (ms * RATE / 1000.0).round() as usize
}

impl Default for Reverb {
    fn default() -> Self {
        let mut s = Self { mem: Box::new([0.0; SIZE]), at: 0, kind: 0, next: 0, plan: Plan::default(), fade: 1.0, input: 0.0, dull: [0.0; 6] };
        s.load(0);
        s
    }
}

impl Reverb {
    /// Asks for another space. The old one fades out first.
    pub fn set(&mut self, kind: u8) {
        self.next = kind.min(31);
    }

    /// Another space at once. Only when the old one is silent.
    pub fn jump(&mut self, kind: u8) {
        if kind != self.kind || self.next != self.kind {
            self.load(kind.min(31));
        }
        self.fade = 1.0;
    }

    fn load(&mut self, kind: u8) {
        self.kind = kind;
        self.next = kind;
        self.clear();
        let mut p = Plan::default();
        // lines are laid out one after another, a little apart
        let mut free = 0;
        let mut take = |len: usize| {
            let at = free;
            free += len + 2;
            assert!(free <= SIZE, "space {kind} does not fit");
            at
        };
        match SPACES[kind as usize] {
            Space::Room(r) => {
                p.before = (r.lead + r.before) as usize;
                let mut longest = p.before;
                for (i, (e, &(t, g, _))) in p.early.iter_mut().zip(&REFLECTIONS).enumerate() {
                    *e = ((r.lead + r.early * t).round() as usize, g * r.keep.powi(i as i32 + 1));
                    longest = longest.max(e.0);
                }
                take(longest);
                for (d, len) in p.diffuse.iter_mut().zip(r.diffuse) {
                    *d = (take(len as usize), len as usize);
                }
                for i in 0..6 {
                    let len = ((r.comb * r.ratio.powi(i as i32)).round() as usize) | 1;
                    p.comb[i] = (take(len), len);
                    p.fall[i] = 10f32.powf(-3.0 * len as f32 / RATE / r.decay);
                    p.loss[i] = 1.0 - (-r.dull * len as f32 / 1000.0).exp();
                }
            }
            Space::Echo { first, second, .. } => {
                p.comb[0] = (take(samples(first)), samples(first));
                p.comb[1] = (take(samples(second)), samples(second));
            }
            Space::Gate { ms, slope, reach } => {
                let pre = (73.0 * reach) as usize;
                p.pre = (take(pre), pre);
                for (d, len) in p.diffuse.iter_mut().zip([370.0, 246.0, 164.0, 109.0]) {
                    let len = (len * reach) as usize | 1;
                    *d = (take(len), len);
                }
                for (v, &(t, l, r)) in p.volley.iter_mut().zip(&VOLLEY) {
                    // a rising gate starts from nearly nothing
                    let g = super::math::db(if slope > 0.0 { slope * (t - 1.0) } else { slope * t });
                    *v = (samples(ms * t), l * g, r * g);
                }
                p.comb[0] = (take(samples(ms)), samples(ms));
            }
        }
        self.plan = p;
    }

    #[cfg(test)]
    pub fn heap(&self) -> usize {
        size_of_val(&*self.mem)
    }

    pub fn clear(&mut self) {
        self.mem.fill(0.0);
        self.input = 0.0;
        self.dull = [0.0; 6];
    }

    /// Adds the space around `x` to the two sides.
    pub fn run(&mut self, x: &[f32], level: f32, left: &mut [f32], right: &mut [f32]) {
        if self.next != self.kind {
            self.fade -= x.len() as f32 / 640.0;
            if self.fade <= 0.0 {
                self.fade = 0.0;
                self.load(self.next);
            }
        } else if self.fade < 1.0 {
            self.fade = (self.fade + x.len() as f32 / 640.0).min(1.0);
        }
        let level = level * self.fade;
        match SPACES[self.kind as usize] {
            Space::Room(r) => self.room(&r, x, level, left, right),
            Space::Echo { across, back, .. } => self.echo(across, back, x, level, left, right),
            Space::Gate { .. } => self.gate(x, level, left, right),
        }
    }

    fn room(&mut self, r: &Room, x: &[f32], level: f32, left: &mut [f32], right: &mut [f32]) {
        let p = self.plan;
        let m = &mut *self.mem;
        let mut at = self.at;
        for ((&v, l), rt) in x.iter().zip(left).zip(right) {
            // the memory moves; a line's newest word is at its place plus `at`, older ones behind it
            self.input = v - r.air * self.input;
            m[at & MASK] = self.input;
            let mut side = [0.0f32; 2];
            for (&(d, g), e) in p.early.iter().zip(&REFLECTIONS) {
                side[e.2] += g * m[at.wrapping_sub(d) & MASK];
            }
            let mut s = m[at.wrapping_sub(p.before) & MASK];
            for &(place, len) in &p.diffuse {
                let w = at.wrapping_add(SIZE - place);
                let old = m[w.wrapping_sub(len) & MASK];
                let new = s - r.g * old;
                m[w & MASK] = new;
                s = old + r.g * new;
            }
            s *= r.late;
            for i in 0..6 {
                let (place, len) = p.comb[i];
                let w = at.wrapping_add(SIZE - place);
                let end = m[w.wrapping_sub(len) & MASK];
                let mid = m[w.wrapping_sub(len / 2) & MASK];
                self.dull[i] = end + (self.dull[i] - end) * p.loss[i];
                m[w & MASK] = s - p.fall[i] * self.dull[i];
                side[i & 1] += end + mid;
            }
            *l += level * side[0];
            *rt += level * side[1];
            at = at.wrapping_add(1);
        }
        self.at = at;
    }

    fn echo(&mut self, across: f32, back: f32, x: &[f32], level: f32, left: &mut [f32], right: &mut [f32]) {
        let [(a, la), (b, lb), ..] = self.plan.comb;
        let m = &mut *self.mem;
        let mut at = self.at;
        for ((&v, l), r) in x.iter().zip(left).zip(right) {
            let (wa, wb) = (at.wrapping_add(SIZE - a), at.wrapping_add(SIZE - b));
            let right_now = m[wa.wrapping_sub(la) & MASK];
            m[wb & MASK] = right_now * across;
            let left_now = m[wb.wrapping_sub(lb) & MASK];
            m[wa & MASK] = v + left_now * back;
            *l += level * left_now;
            *r += level * right_now;
            at = at.wrapping_add(1);
        }
        self.at = at;
    }

    fn gate(&mut self, x: &[f32], level: f32, left: &mut [f32], right: &mut [f32]) {
        const G: f32 = 0.625;
        let p = self.plan;
        let m = &mut *self.mem;
        let mut at = self.at;
        for ((&v, l), r) in x.iter().zip(left).zip(right) {
            let mut s = v;
            for &(place, len) in std::iter::once(&p.pre).chain(&p.diffuse) {
                let w = at.wrapping_add(SIZE - place);
                let old = m[w.wrapping_sub(len) & MASK];
                let new = s - G * old;
                m[w & MASK] = new;
                s = old + G * new;
            }
            let w = at.wrapping_add(SIZE - p.comb[0].0);
            m[w & MASK] = s;
            let mut side = [0.0f32; 2];
            for &(d, gl, gr) in &p.volley {
                let e = m[w.wrapping_sub(d) & MASK];
                side[0] += gl * e;
                side[1] += gr * e;
            }
            *l += level * side[0];
            *r += level * side[1];
            at = at.wrapping_add(1);
        }
        self.at = at;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_space_fits_and_dies_away() {
        for kind in 0..32 {
            let mut r = Reverb::default();
            r.load(kind);
            let mut x = vec![0.0f32; 32_000 * 3];
            x[0] = 1.0;
            let (mut a, mut b) = (vec![0.0f32; x.len()], vec![0.0f32; x.len()]);
            r.run(&x, 1.0, &mut a, &mut b);
            let e = |v: &[f32]| v.iter().map(|s| s * s).sum::<f32>();
            assert!(e(&a) > 0.05 && e(&b) > 0.05, "{} is silent on a side", NAMES[kind as usize]);
            assert!(a.iter().chain(&b).all(|v| v.abs() < 1.2), "{} is too loud", NAMES[kind as usize]);
            let (early, late) = (e(&a[..32_000]), e(&a[64_000..]));
            assert!(late < early, "{} grows", NAMES[kind as usize]);
        }
    }
}
