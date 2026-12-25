//! From the 32 kHz the sound is made at to the host's rate, with the tone of the original's output stage: a little rise
//! towards 8 kHz, then a wall at 15.

use super::voice::RATE;

const TAPS: usize = 48;
const RING: usize = 128;

/// Hz and dB, read off a unit's output.
const COLOUR: [(f32, f32); 19] = [
    (0.0, 0.0),
    (1000.0, 0.0),
    (3000.0, 0.42),
    (6000.0, 1.21),
    (8000.0, 1.45),
    (10000.0, 1.35),
    (11000.0, 1.15),
    (12000.0, 0.65),
    (13000.0, -0.14),
    (14000.0, -1.0),
    (14500.0, -1.67),
    (15000.0, -4.7),
    (15400.0, -9.07),
    (15600.0, -11.93),
    (15900.0, -15.24),
    (16300.0, -24.0),
    (16800.0, -40.0),
    (17400.0, -70.0),
    (18000.0, -100.0),
];

pub struct Output {
    /// One row of taps per position between two samples of ours.
    rows: Vec<[f32; TAPS]>,
    /// Our samples per host sample, as a fraction of `rows.len()`.
    step: usize,
    place: usize,
    /// For rates that share no useful divisor with ours.
    drift: f64,
    drift_step: f64,
    left: [f32; RING * 2],
    right: [f32; RING * 2],
    head: usize,
    /// Samples of ours that still have to come in before the next host sample.
    due: usize,
    block: f32,
    dc: [[f32; 2]; 2],
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl Output {
    /// Allocates; only for `reset`.
    pub fn new(host: f64) -> Self {
        let rate = (host.clamp(8_000.0, 768_000.0)).round() as u32;
        let g = gcd(rate, RATE as u32);
        let exact = rate / g <= 1024;
        let phases = if exact { (rate / g) as usize } else { 1024 };
        let step = if exact { (RATE as u32 / g) as usize } else { 0 };
        let roof = rate as f32 * 0.5;
        let gain = |hz: f32| {
            let c = super::math::db(super::math::curve(&COLOUR, hz));
            // a host slower than us gets nothing it would fold back
            if roof < 16_000.0 { c * ((roof - hz) / (roof * 0.12)).clamp(0.0, 1.0) } else { c }
        };
        let spectrum: Vec<(f32, f32)> = (0..=360).map(|i| (i as f32 * 50.0, gain(i as f32 * 50.0))).collect();
        let rows = (0..phases)
            .map(|p| {
                let offset = p as f32 / phases as f32;
                let mut row = [0.0f32; TAPS];
                for (k, w) in row.iter_mut().enumerate() {
                    // the newest sample is tap 0
                    let t = (k as f32 - (TAPS as f32 / 2.0 - 1.0)) - 1.0 + offset;
                    let mut h = 0.0f64;
                    for (i, &(hz, g)) in spectrum.iter().enumerate() {
                        let edge = if i == 0 || i == 360 { 0.5 } else { 1.0 };
                        h += edge * g as f64 * (std::f64::consts::TAU * hz as f64 / RATE as f64 * t as f64).cos();
                    }
                    let x = (t / (TAPS as f32 / 2.0)).clamp(-1.0, 1.0);
                    let window = 0.42 + 0.5 * (std::f32::consts::PI * x).cos() + 0.08 * (2.0 * std::f32::consts::PI * x).cos();
                    *w = (h * 2.0 * 50.0 / RATE as f64) as f32 * window;
                }
                let sum: f32 = row.iter().sum();
                row.map(|w| w / sum)
            })
            .collect();
        Self {
            rows,
            step,
            place: 0,
            drift: 0.0,
            drift_step: RATE as f64 / host,
            left: [0.0; RING * 2],
            right: [0.0; RING * 2],
            head: 0,
            due: 1,
            block: 1.0 - (-std::f32::consts::TAU * 20.0 / RATE).exp(),
            dc: [[0.0; 2]; 2],
        }
    }

    pub fn clear(&mut self) {
        self.left.fill(0.0);
        self.right.fill(0.0);
        self.dc = [[0.0; 2]; 2];
    }

    /// How many of our samples the next host sample needs.
    pub fn due(&self) -> usize {
        self.due
    }

    /// Of `frames` host samples, how many of ours in total.
    pub fn wants(&self, frames: usize) -> usize {
        if frames == 0 {
            return 0;
        }
        if self.step > 0 { self.due + (self.place + self.step * (frames - 1)) / self.rows.len() } else { self.due + (self.drift + self.drift_step * (frames - 1) as f64) as usize }
    }

    pub fn push(&mut self, l: f32, r: f32) {
        // what the output capacitors take away: everything below 20 Hz
        let mut v = [l, r];
        for (v, s) in v.iter_mut().zip(&mut self.dc) {
            s[0] += (*v - s[0]) * self.block;
            *v -= s[0];
        }
        self.head = (self.head + RING - 1) % RING;
        // written twice, so that a reading is always one straight piece
        self.left[self.head] = v[0];
        self.left[self.head + RING] = v[0];
        self.right[self.head] = v[1];
        self.right[self.head + RING] = v[1];
        self.due = self.due.saturating_sub(1);
    }

    /// The next host sample. Only when nothing is due.
    pub fn pull(&mut self) -> (f32, f32) {
        debug_assert_eq!(self.due, 0);
        let row = if self.step > 0 { &self.rows[self.place] } else { &self.rows[((self.drift * 1024.0) as usize).min(1023)] };
        let l: &[f32; TAPS] = self.left[self.head..self.head + TAPS].try_into().unwrap();
        let r: &[f32; TAPS] = self.right[self.head..self.head + TAPS].try_into().unwrap();
        let mut sum = [[0.0f32; 8]; 2];
        for i in 0..TAPS / 8 {
            for j in 0..8 {
                let k = i * 8 + j;
                sum[0][j] += row[k] * l[k];
                sum[1][j] += row[k] * r[k];
            }
        }
        if self.step > 0 {
            self.place += self.step;
            self.due = self.place / self.rows.len();
            self.place %= self.rows.len();
        } else {
            self.drift += self.drift_step;
            self.due = self.drift as usize;
            self.drift -= self.due as f64;
        }
        (sum[0].iter().sum(), sum[1].iter().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Peak of a sine after the trip, in dB.
    fn through(host: f64, hz: f32) -> f32 {
        let mut o = Output::new(host);
        let mut n = 0u32;
        let mut peak = 0.0f32;
        for i in 0..host as usize / 4 {
            while o.due() > 0 {
                let v = (std::f32::consts::TAU * hz * n as f32 / RATE).sin();
                o.push(v, v);
                n += 1;
            }
            let (l, r) = o.pull();
            assert_eq!(l, r);
            if i > host as usize / 8 {
                peak = peak.max(l.abs());
            }
        }
        20.0 * peak.log10()
    }

    #[test]
    fn the_colour_is_the_measured_one_at_every_rate() {
        for host in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 192_000.0, 47_123.0] {
            for (hz, want) in [(200.0, 0.0), (1000.0, 0.0), (3010.0, 0.42), (7990.0, 1.45), (10_990.0, 1.15)] {
                let got = through(host, hz);
                assert!((got - want).abs() < 0.35, "{hz} Hz at {host}: {got} dB, not {want}");
            }
        }
    }

    #[test]
    fn it_asks_for_exactly_what_it_uses() {
        for host in [44_100.0, 48_000.0, 96_000.0, 31_999.0] {
            let mut o = Output::new(host);
            for frames in [1, 7, 64, 511] {
                let wants = o.wants(frames);
                let mut n = 0;
                for _ in 0..frames {
                    while o.due() > 0 {
                        o.push(0.0, 0.0);
                        n += 1;
                    }
                    o.pull();
                }
                assert_eq!(n, wants, "{host} Hz, {frames} frames");
            }
        }
    }
}
