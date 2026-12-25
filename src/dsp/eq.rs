//! A tone's equalizer: a low shelf and a peak. A boost also lowers the whole tone by half as many decibels, which is why
//! turning one up changes the colour more than the loudness.

use super::math::db;
use super::partial::Buf;
use super::voice::RATE;

pub const LOW_HZ: [f32; 16] = [63.0, 75.0, 88.0, 105.0, 125.0, 150.0, 175.0, 210.0, 250.0, 300.0, 350.0, 420.0, 500.0, 600.0, 700.0, 840.0];
pub const HIGH_HZ: [f32; 22] =
    [250.0, 300.0, 350.0, 420.0, 500.0, 600.0, 700.0, 840.0, 1000.0, 1200.0, 1400.0, 1700.0, 2000.0, 2400.0, 2800.0, 3400.0, 4000.0, 4800.0, 5700.0, 6700.0, 8000.0, 9500.0];
/// What the peak really measures; the panel's numbers are about twice as much.
const HIGH_Q: [f32; 9] = [0.19, 0.245, 0.35, 0.5, 0.75, 1.1, 1.6, 2.29, 3.1];

#[derive(Clone, Copy, Default)]
pub struct Eq {
    set: [u8; 5],
    ready: bool,
    low_gain: f32,
    low_g: f32,
    /// The shelf's filter does not quite reach zero in the treble, but a hair below it.
    low_leak: f32,
    low: f32,
    high_gain: f32,
    a: [f32; 3],
    s: [f32; 2],
    trim: f32,
}

impl Eq {
    /// Low frequency, low gain, high frequency, Q, high gain, as the sound stores them.
    pub fn set(&mut self, set: [u8; 5]) {
        if self.ready && set == self.set {
            return;
        }
        self.ready = true;
        self.set = set;
        let gain = |v: u8| v.min(24) as f32 - 12.0;
        let (lg, hg) = (gain(set[1]), gain(set[4]));
        self.trim = db(-0.5 * (lg.max(0.0) + hg.max(0.0)));
        self.low_gain = db(lg) - 1.0;
        self.high_gain = db(hg) - 1.0;
        let warp = |hz: f32| (std::f32::consts::PI * hz / RATE).tan();
        let low = LOW_HZ[set[0].min(15) as usize];
        let g = warp(low);
        self.low_g = g / (1.0 + g);
        self.low_leak = low * 8.2e-5;
        let g = warp(HIGH_HZ[set[2].min(21) as usize]);
        let k = 1.0 / HIGH_Q[set[3].min(8) as usize];
        let a1 = 1.0 / (1.0 + g * (g + k));
        // the last one is the band's own output, scaled to one at its centre
        self.a = [a1, g * a1, k];
    }

    pub fn is_flat(&self) -> bool {
        self.low_gain == 0.0 && self.high_gain == 0.0
    }

    pub fn run(&mut self, x: &mut Buf) {
        if self.is_flat() {
            return;
        }
        let [a1, a2, k] = self.a;
        let g = a2 / a1;
        for v in x {
            let d = (*v - self.low) * self.low_g;
            let lp = d + self.low;
            self.low = lp + d;
            let y = *v + self.low_gain * (lp + (lp - *v) * self.low_leak);
            // a state-variable filter, trapezoidal: only its band output is wanted
            let v3 = y - self.s[1];
            let bp = a1 * self.s[0] + a2 * v3;
            let lp2 = self.s[1] + g * bp;
            self.s = [2.0 * bp - self.s[0], 2.0 * lp2 - self.s[1]];
            *v = (y + self.high_gain * k * bp) * self.trim;
        }
    }

    pub fn clear(&mut self) {
        self.low = 0.0;
        self.s = [0.0; 2];
    }
}
