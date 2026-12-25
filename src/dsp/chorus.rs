//! A tone's chorus: two delay lines, each read in two places that swing in mirror image, one place for each side. The
//! second line is fed by the first (directly, through its readings, or both) and may feed it back.

use super::math::int;
use super::partial::BLOCK;
use super::voice::RATE;

/// One delay line of a chorus type: two delays in samples, the output gain, two swings (Hz, ms) and a tremolo (Hz, depth).
struct Line {
    delay: [f32; 2],
    gain: [f32; 2],
    swing: [(f32, f32); 2],
    tremolo: (f32, f32),
}

struct Kind {
    near: Line,
    far: Line,
    /// How much of the near line's two readings, and of its input, goes into the far line.
    chain: [f32; 2],
    direct: f32,
    /// How much of the far line's two readings comes back to the start.
    feedback: [f32; 2],
}

const STILL: (f32, f32) = (0.0, 0.0);
const ONE: [f32; 2] = [0.744, -0.75];
const HALF: [f32; 2] = [0.498, -0.504];
const MOST: [f32; 2] = [0.621, -0.627];
const NONE: [f32; 2] = [0.0, 0.0];

const KINDS: [Kind; 8] = [
    // Chorus 1: a quarter-tone shimmer, the far line wandering slowly over more than four milliseconds
    Kind {
        near: Line { delay: [496.0, 496.0], gain: HALF, swing: [(1.37, 0.0625), (0.49, 0.125)], tremolo: STILL },
        far: Line { delay: [496.0, 496.0], gain: MOST, swing: [(0.98, 0.25), (0.39, 2.3)], tremolo: STILL },
        chain: [-0.5, -0.5],
        direct: 0.0,
        feedback: [-0.031, -0.031],
    },
    // Chorus 2: quicker, wider, no two readings alike
    Kind {
        near: Line { delay: [880.0, 928.0], gain: HALF, swing: [(2.64, 0.69), (1.76, 0.19)], tremolo: STILL },
        far: Line { delay: [912.0, 624.0], gain: HALF, swing: [(1.86, 0.31), (2.93, 0.125)], tremolo: (3.32, 0.047) },
        chain: [0.5, 0.0],
        direct: 0.5,
        feedback: [0.031, 0.031],
    },
    // Flanger 1
    Kind {
        near: Line { delay: [64.0, 64.0], gain: MOST, swing: [(0.59, 0.31), (0.39, 1.31)], tremolo: STILL },
        far: Line { delay: [112.0, 80.0], gain: HALF, swing: [(0.39, 0.56), (0.49, 1.44)], tremolo: STILL },
        chain: NONE,
        direct: 1.0,
        feedback: [0.5, 0.0],
    },
    // Flanger 2
    Kind {
        near: Line { delay: [80.0, 80.0], gain: NONE, swing: [(1.17, 0.625), (0.59, 1.06)], tremolo: STILL },
        far: Line { delay: [112.0, 80.0], gain: ONE, swing: [(1.66, 0.5), (0.88, 1.375)], tremolo: STILL },
        chain: [0.5, 0.5],
        direct: 0.5,
        feedback: [0.375, 0.0],
    },
    // Feedback chorus
    Kind {
        near: Line { delay: [304.0, 304.0], gain: ONE, swing: [(2.44, 0.19), (1.37, 0.125)], tremolo: STILL },
        far: Line { delay: [336.0, 336.0], gain: NONE, swing: [STILL, STILL], tremolo: STILL },
        chain: NONE,
        direct: 1.0,
        feedback: [-0.0625, -0.0625],
    },
    // Tremolo: the two sides breathe apart
    Kind {
        near: Line { delay: [16.0, 16.0], gain: ONE, swing: [STILL, STILL], tremolo: (2.83, 0.797) },
        far: Line { delay: [16.0, 16.0], gain: NONE, swing: [STILL, STILL], tremolo: STILL },
        chain: NONE,
        direct: 1.0,
        feedback: [0.0625, 0.0],
    },
    // Chorus and tremolo
    Kind {
        near: Line { delay: [496.0, 496.0], gain: ONE, swing: [(1.37, 0.25), (0.49, 0.375)], tremolo: (2.93, 0.797) },
        far: Line { delay: [16.0, 16.0], gain: [0.246, -0.252], swing: [STILL, STILL], tremolo: STILL },
        chain: NONE,
        direct: 1.0,
        feedback: [-0.031, -0.031],
    },
    // Dimension: hardly moving, only wide
    Kind {
        near: Line { delay: [112.0, 112.0], gain: ONE, swing: [(0.39, 0.25), (0.29, 0.31)], tremolo: STILL },
        far: Line { delay: [16.0, 16.0], gain: NONE, swing: [STILL, STILL], tremolo: STILL },
        chain: NONE,
        direct: 1.0,
        feedback: [0.031, 0.031],
    },
];

const SIZE: usize = 2048;

#[derive(Clone, Copy, Default)]
struct Swing {
    phase: f32,
    step: f32,
    reach: f32,
}

impl Swing {
    /// A triangle; `len` samples later.
    fn next(&mut self, len: f32) -> f32 {
        self.phase += self.step * len;
        self.phase -= self.phase.floor();
        self.reach * (4.0 * (self.phase - 0.5).abs() - 1.0)
    }
}

pub struct Chorus {
    set: [u8; 3],
    lines: Box<[[f32; SIZE]; 2]>,
    at: usize,
    swings: [[Swing; 2]; 2],
    tremolo: [[Swing; 2]; 2],
    /// Where the four readings stood at the end of the last block, and the tremolo's gains.
    delay: [[f32; 2]; 2],
    gain: [[f32; 2]; 2],
    /// The chip hands its result back a sample late, or two for the upper tone. With the direct sound beside it, that is a colour.
    late: [f32; 2],
    /// The lower tone's sides are swapped.
    mirrored: bool,
}

impl Chorus {
    pub fn new(mirrored: bool) -> Self {
        let mut s = Self {
            set: [255; 3],
            lines: Box::new([[0.0; SIZE]; 2]),
            at: 0,
            swings: Default::default(),
            tremolo: Default::default(),
            delay: [[16.0; 2]; 2],
            gain: [[0.0; 2]; 2],
            late: [0.0; 2],
            mirrored,
        };
        s.swings[1][0].phase = 0.31;
        s.swings[0][1].phase = 0.62;
        s.swings[1][1].phase = if mirrored { 0.17 } else { 0.55 };
        for t in &mut s.tremolo {
            t[1].phase = 0.395; // the right side lags
        }
        s.set([0, 50, 50]);
        s
    }

    /// Type, rate and depth. 50 leaves the type as it was designed.
    pub fn set(&mut self, set: [u8; 3]) {
        if set == self.set {
            return;
        }
        let fresh = set[0] != self.set[0];
        self.set = set;
        let kind = &KINDS[set[0].min(7) as usize];
        let hz = |f: f32| if f == 0.0 { 0.0 } else { (f + (set[1] as f32 - 50.0) * 0.0977).clamp(0.0977, 19.5) / RATE };
        let more = set[2] as f32 - 50.0;
        for (i, line) in [&kind.near, &kind.far].into_iter().enumerate() {
            for (s, &(f, ms)) in self.swings[i].iter_mut().zip(&line.swing) {
                s.step = hz(f);
                s.reach = if ms == 0.0 { 0.0 } else { (ms * 32.0 + more * 2.0).clamp(0.0, 254.0) };
            }
            for t in &mut self.tremolo[i] {
                t.step = hz(line.tremolo.0);
                t.reach = if line.tremolo.1 == 0.0 { 0.0 } else { (line.tremolo.1 + more / 128.0).clamp(0.0, 0.992) };
            }
            if fresh {
                self.delay[i] = line.delay;
                self.gain[i] = [1.0; 2];
            }
        }
        if fresh {
            self.lines.iter_mut().for_each(|l| l.fill(0.0));
        }
    }

    #[cfg(test)]
    pub fn heap(&self) -> usize {
        size_of_val(&*self.lines)
    }

    pub fn clear(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill(0.0));
    }

    /// A block goes by with nothing to do: the swings go on all the same.
    pub fn rest(&mut self) {
        for s in self.swings.iter_mut().chain(&mut self.tremolo).flatten() {
            s.next(BLOCK as f32);
        }
    }

    /// Adds the chorus of `x` to the two sides.
    pub fn run(&mut self, x: &[f32], level: f32, left: &mut [f32], right: &mut [f32]) {
        let n = x.len();
        if n == 0 {
            return;
        }
        let kind = &KINDS[self.set[0].min(7) as usize];
        let per = 1.0 / n as f32;
        let (delay, gain) = (self.delay, self.gain);
        let (mut slide, mut swell) = ([[0.0f32; 2]; 2], [[0.0f32; 2]; 2]);
        for (i, line) in [&kind.near, &kind.far].into_iter().enumerate() {
            let m = self.swings[i][0].next(n as f32) + self.swings[i][1].next(n as f32);
            for side in 0..2 {
                // the two readings swing in opposite directions
                let to = (line.delay[side] + if side == 0 { -m } else { m }).clamp(1.0, (SIZE - 3) as f32);
                slide[i][side] = (to - delay[i][side]) * per;
                self.delay[i][side] = to;
                let t = self.tremolo[i][side].next(n as f32);
                let r = self.tremolo[i][side].reach;
                let to = 1.0 - 0.5 * (r + t);
                swell[i][side] = (to - gain[i][side]) * per;
                self.gain[i][side] = to;
            }
        }
        // the four readings side by side: near left and right, far left and right
        let row = |v: [[f32; 2]; 2]| [v[0][0], v[0][1], v[1][0], v[1][1]];
        let (mut delay, slide, mut gain, swell) = (row(delay), row(slide), row(gain), row(swell));
        let weight = [kind.near.gain[0], kind.near.gain[1], kind.far.gain[0], kind.far.gain[1]].map(|g| g * level);
        let [near, far] = &mut *self.lines;
        let mut at = self.at;
        let mut late = self.late;
        let lag = usize::from(!self.mirrored);
        let (first, second) = if self.mirrored { (left, right) } else { (right, left) };
        for ((&v, a), b) in x.iter().zip(first).zip(second) {
            let (mut whole, mut heard) = ([0i32; 4], [0.0f32; 4]);
            for j in 0..4 {
                delay[j] += slide[j];
                gain[j] += swell[j];
                whole[j] = int(delay[j]);
            }
            // no delay is shorter than a sample, so all of them can be read before anything is written
            for j in 0..4 {
                let line = if j < 2 { &near } else { &far };
                let place = at.wrapping_sub(whole[j] as usize);
                let (new, old) = (line[place & (SIZE - 1)], line[place.wrapping_sub(1) & (SIZE - 1)]);
                heard[j] = new + (old - new) * (delay[j] - whole[j] as f32);
            }
            let fed = late[lag] + kind.feedback[0] * heard[2] + kind.feedback[1] * heard[3];
            late = [v, late[0]];
            near[at] = fed;
            far[at] = kind.chain[0] * heard[0] + kind.chain[1] * heard[1] + kind.direct * fed;
            *a += weight[0] * gain[0] * heard[0] + weight[2] * gain[2] * heard[2];
            *b += weight[1] * gain[1] * heard[1] + weight[3] * gain[3] * heard[3];
            at = (at + 1) & (SIZE - 1);
        }
        self.at = at;
        self.late = late;
    }
}
