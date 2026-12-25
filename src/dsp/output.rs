//! From the 32 kHz the sound is made at to the host's rate, with the tone of the original's output stage: a little rise
//! towards 8 kHz, then a wall at 15.

use super::math::mla;
use super::partial::{BLOCK, Buf};
use super::voice::RATE;
use std::sync::{Arc, Mutex, Weak};

const TAPS: usize = 48;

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

/// One row of taps for every position a host sample may have between two samples of ours, the oldest sample's tap first.
type Rows = Vec<[f32; TAPS]>;

pub struct Output {
    /// Instances that run at the same rate read the same rows.
    rows: Arc<Rows>,
    /// Our samples per host sample, as a fraction of `rows.len()`.
    step: usize,
    place: usize,
    /// For rates that share no useful divisor with ours.
    drift: f64,
    drift_step: f64,
    /// The last block, behind what the filter still remembers of the ones before.
    line: [[f32; PAST + BLOCK]; 2],
    /// Where in there the newest sample stands that the next host sample needs.
    at: usize,
    block: f32,
    dc: [f32; 2],
}

/// The part of the line that is older than the last block.
const PAST: usize = TAPS - 1;

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn grow(rate: u32, phases: usize) -> Rows {
    let roof = rate as f32 * 0.5;
    let gain = |hz: f32| {
        let c = super::math::db(super::math::curve(&COLOUR, hz));
        // a host slower than us gets nothing it would fold back
        if roof < 16_000.0 { c * ((roof - hz) / (roof * 0.12)).clamp(0.0, 1.0) } else { c }
    };
    const STEP: f32 = 50.0;
    let spectrum: Vec<f64> = (0..=360).map(|i| f64::from(gain(i as f32 * STEP)) * if i == 0 || i == 360 { 0.5 } else { 1.0 }).collect();
    (0..phases)
        .map(|p| {
            let offset = p as f32 / phases as f32;
            let mut row = [0.0f32; TAPS];
            for (k, w) in row.iter_mut().rev().enumerate() {
                let t = (k as f32 - (TAPS as f32 / 2.0 - 1.0)) - 1.0 + offset;
                // a sum of cosines, each from the two before it
                let c = (std::f64::consts::TAU * f64::from(STEP) / f64::from(RATE) * f64::from(t)).cos();
                let (mut h, mut now, mut before) = (0.0f64, 1.0f64, c);
                for g in &spectrum {
                    h += g * now;
                    (now, before) = (2.0 * c * now - before, now);
                }
                let x = (t / (TAPS as f32 / 2.0)).clamp(-1.0, 1.0);
                let window = 0.42 + 0.5 * (std::f32::consts::PI * x).cos() + 0.08 * (2.0 * std::f32::consts::PI * x).cos();
                *w = (h * 2.0 * f64::from(STEP) / RATE as f64) as f32 * window;
            }
            let sum: f32 = row.iter().sum();
            row.map(|w| w / sum)
        })
        .collect()
}

/// The rows for a rate: the ones another instance is using, or new ones.
fn shared(rate: u32, phases: usize) -> Arc<Rows> {
    static IN_USE: Mutex<Vec<(u32, Weak<Rows>)>> = Mutex::new(Vec::new());
    let mut list = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    list.retain(|(_, rows)| rows.strong_count() > 0);
    if let Some(rows) = list.iter().find(|(r, _)| *r == rate).and_then(|(_, rows)| rows.upgrade()) {
        return rows;
    }
    let rows = Arc::new(grow(rate, phases));
    list.push((rate, Arc::downgrade(&rows)));
    rows
}

/// Both sides through one row.
#[inline(always)]
fn weigh(row: &[f32; TAPS], l: &[f32; TAPS], r: &[f32; TAPS]) -> (f32, f32) {
    const LANES: usize = 16;
    let (mut a, mut b) = ([0.0f32; LANES], [0.0f32; LANES]);
    for i in 0..TAPS / LANES {
        for j in 0..LANES {
            let k = i * LANES + j;
            a[j] = mla(row[k], l[k], a[j]);
            b[j] = mla(row[k], r[k], b[j]);
        }
    }
    // folded in halves: a sum one after the other would take longer than all of the above
    let fold = |a: [f32; LANES]| {
        let b: [f32; 8] = std::array::from_fn(|i| a[i] + a[i + 8]);
        let c: [f32; 4] = std::array::from_fn(|i| b[i] + b[i + 4]);
        (c[0] + c[2]) + (c[1] + c[3])
    };
    (fold(a), fold(b))
}

impl Output {
    /// Allocates; only for `reset`.
    pub fn new(host: f64) -> Self {
        let rate = (host.clamp(8_000.0, 768_000.0)).round() as u32;
        let g = gcd(rate, RATE as u32);
        let exact = rate / g <= 1024;
        let phases = if exact { (rate / g) as usize } else { 1024 };
        Self {
            rows: shared(rate, phases),
            step: if exact { (RATE as u32 / g) as usize } else { 0 },
            place: 0,
            drift: 0.0,
            drift_step: RATE as f64 / host.clamp(8_000.0, 768_000.0),
            line: [[0.0; PAST + BLOCK]; 2],
            at: PAST + BLOCK,
            block: 1.0 - (-std::f32::consts::TAU * 20.0 / RATE).exp(),
            dc: [0.0; 2],
        }
    }

    /// The table, for the record: it is there once for each rate, not for each instance.
    #[cfg(test)]
    pub fn heap(&self) -> usize {
        self.rows.len() * size_of::<[f32; TAPS]>()
    }

    pub fn clear(&mut self) {
        self.line = [[0.0; PAST + BLOCK]; 2];
        self.at = PAST + BLOCK;
        self.dc = [0.0; 2];
    }

    /// How many samples of the last block have gone out.
    pub fn gone(&self) -> usize {
        self.at - PAST
    }

    /// Another block. Only when the last one has gone.
    pub fn feed(&mut self, left: &Buf, right: &Buf) {
        debug_assert!(self.at >= PAST + BLOCK);
        self.at -= BLOCK;
        for ((line, new), dc) in self.line.iter_mut().zip([left, right]).zip(&mut self.dc) {
            line.copy_within(BLOCK.., 0);
            // what the output capacitors take away: everything below 20 Hz
            let mut d = *dc;
            for (o, v) in line[PAST..].iter_mut().zip(new) {
                d += (*v - d) * self.block;
                *o = *v - d;
            }
            *dc = d;
        }
    }

    /// Writes host samples for as long as the last block lasts, and says how many.
    pub fn pull(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        let mut n = 0;
        for (l, r) in left.iter_mut().zip(right) {
            if self.at >= PAST + BLOCK {
                break;
            }
            let row = &self.rows[if self.step > 0 { self.place } else { ((self.drift * 1024.0) as usize).min(1023) }];
            let from = self.at - PAST;
            let window = |i: usize| self.line[i][from..from + TAPS].try_into().expect("as long as the row");
            (*l, *r) = weigh(row, window(0), window(1));
            if self.step > 0 {
                self.place += self.step;
                while self.place >= self.rows.len() {
                    self.place -= self.rows.len();
                    self.at += 1;
                }
            } else {
                self.drift += self.drift_step;
                let whole = self.drift as usize;
                self.at += whole;
                self.drift -= whole as f64;
            }
            n += 1;
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Peak of a sine after the trip, in dB.
    fn through(host: f64, hz: f32) -> f32 {
        let mut o = Output::new(host);
        let mut n = 0u32;
        let frames = host as usize / 4;
        let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
        let mut k = 0;
        while k < frames {
            k += o.pull(&mut l[k..], &mut r[k..]);
            if k < frames {
                let x: Buf = std::array::from_fn(|i| (std::f32::consts::TAU * hz * (n + i as u32) as f32 / RATE).sin());
                n += BLOCK as u32;
                o.feed(&x, &x);
            }
        }
        assert!(l == r);
        20.0 * l[frames / 2..].iter().fold(0.0f32, |m, v| m.max(v.abs())).log10()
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
    fn instances_at_one_rate_share_their_table() {
        let (a, b, c) = (Output::new(45_056.0), Output::new(45_056.0), Output::new(50_000.0));
        assert!(Arc::ptr_eq(&a.rows, &b.rows) && !Arc::ptr_eq(&a.rows, &c.rows));
    }
}
