//! Low-frequency oscillators: three to a tone, stepped by the slow clock.

use super::laws;

#[derive(Clone, Copy)]
pub struct Lfo {
    /// Runs down from 1 to 0.
    phase: f32,
    wait: f32,
    pub fade: f32,
    held: f32,
    /// -1 to 1 before the fade.
    pub raw: f32,
    /// With the fade, -0.5 to 0.5.
    pub out: f32,
}

impl Default for Lfo {
    fn default() -> Self {
        Self { phase: 1.0, wait: 0.0, fade: 1.0, held: 0.0, raw: 0.0, out: 0.0 }
    }
}

impl Lfo {
    /// A note begins after a silence.
    pub fn restart(&mut self, delay: u8, sync: bool) {
        if sync {
            self.phase = 1.0;
        }
        if delay > 0 {
            self.wait = laws::lfo_delay(delay);
            self.fade = 0.0;
        }
    }

    pub fn to_the_top(&mut self) {
        self.phase = 1.0;
    }

    pub fn tick(&mut self, wave: u8, rate: u8, delay: u8, dice: &mut u32) {
        let half = self.phase >= 0.5;
        self.phase -= laws::lfo_rate(rate);
        if self.phase < 0.0 {
            self.phase += 1.0;
        }
        let p = self.phase;
        self.raw = match wave {
            0 => 1.0 - 4.0 * (0.5 - (p - 0.5).abs()),
            1 => 2.0 * p - 1.0,
            2 => f32::from(p >= 0.5),
            _ => {
                if (p >= 0.5) != half {
                    *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    self.held = (*dice >> 16) as f32 / 32768.0 - 1.0;
                }
                self.held
            }
        };
        if self.wait > 0.0 {
            self.wait -= 1.0;
        } else if self.fade < 1.0 {
            self.fade = (self.fade + 1.0 / laws::lfo_fade(delay)).min(1.0);
        }
        self.out = self.raw * self.fade * 0.5;
    }
}
