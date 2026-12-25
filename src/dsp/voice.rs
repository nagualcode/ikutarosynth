//! A voice plays one tone for one key: two partials with their envelopes, the pitch envelope and the glide.
//!
//! The arithmetic of the envelopes is done in whole numbers on purpose. Rounding there is audible: it decides how fast two
//! partials beat and how soft a soft note is.

use super::laws;
use super::lfo::Lfo;
use super::partial::{self, BLOCK, Buf, Line, Reader, Resonance, Shape};
use super::patch::{c, p};
use super::waves::{self, Wave};

pub const RATE: f32 = 32_000.0;

/// The panel's knobs that sit on top of whatever sound is loaded.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Bias {
    pub cutoff: i32,
    pub resonance: i32,
    pub attack: i32,
    pub release: i32,
    pub vibrato: i32,
    pub speed: i32,
}

/// What a tone's modulation is doing to one of its two partials in this block.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub width: Line,
    pub cutoff: Line,
    pub level: Line,
}

/// What a tone's voices share while they sound.
#[derive(Clone, Copy, Default)]
pub struct Tone {
    pub motion: [Motion; 2],
    /// Vibrato in 1/4096 octave: with the delay and depth, and by the controllers alone.
    pub vibrato: f32,
    pub vibrato_by_hand: f32,
    /// Bender and pressure in 1/256 semitone.
    pub bend: f32,
    /// The tone's fine tuning, and the key shift.
    pub fine: u8,
    pub shift: i32,
    /// 1/4096 octave, from the panel.
    pub tune: f32,
    /// Semitones per second; none without portamento.
    pub glide: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Life {
    #[default]
    Free,
    Held,
    /// The key is up but the pedal is down.
    Pedal,
    Released,
}

/// A straight line in level steps, one of five stretches.
#[derive(Clone, Copy, Default)]
struct Ramp {
    level: f32,
    target: f32,
    /// Steps per sample. Infinite: at once.
    rate: f32,
    stretch: u8,
}

const HOLD: u8 = 4;
const RELEASE: u8 = 5;

impl Ramp {
    /// Moves on by `n` samples, through as many corners as fit.
    fn run(&mut self, n: usize, next: impl Fn(u8) -> (i32, i32)) -> Line {
        let from = self.level;
        let mut left = n as f32;
        while self.stretch != HOLD {
            let d = self.target - self.level;
            let reach = self.rate * left;
            if d.abs() > reach {
                self.level += reach.copysign(d);
                break;
            }
            left = (left - d.abs() / self.rate).max(1e-3);
            self.level = self.target;
            if self.stretch >= 3 {
                self.stretch = HOLD;
                self.rate = 0.0;
            } else {
                self.stretch += 1;
                let (target, x) = next(self.stretch);
                self.go(target, x);
            }
        }
        Line { from, to: self.level }
    }

    fn go(&mut self, target: i32, x: i32) {
        self.target = target.clamp(0, 255) as f32;
        self.rate = laws::ramp(128 - x.clamp(1, 127)) / RATE;
    }
}

#[derive(Clone, Copy, Default)]
struct Partial {
    /// A wave from memory instead of a drawn one.
    pcm: Option<Wave>,
    ring: bool,
    reader: Reader,
    phase: f32,
    step: f32,
    amp: Ramp,
    filter: Ramp,
    amp_base: i32,
    amp_key: i32,
    filter_scale: i32,
    filter_key: i32,
    width: f32,
    cutoff: f32,
    resonance: Resonance,
    /// The last sample, for the ring modulator's one-sample delay.
    last: f32,
    ended: bool,
}

#[derive(Clone, Copy, Default)]
struct PitchEnvelope {
    value: i32,
    target: i32,
    step: i32,
    stretch: u8,
    running: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Voice {
    pub life: Life,
    pub key: u8,
    pub velocity: u8,
    pub half: usize,
    /// Samples of silence before it begins.
    pub wait: usize,
    pub order: u32,
    /// Cut short: on its way out to make room.
    pub dying: bool,
    semis: i32,
    /// 1/256 semitone from C4.
    glide: f32,
    pitch: PitchEnvelope,
    partials: [Partial; 2],
}

/// The bytes of one tone: partial 1, partial 2, common.
pub type ToneBytes = [u8; 192];

fn part(b: &ToneBytes, i: usize) -> &[u8] {
    &b[i * 64..i * 64 + 64]
}

fn shift_right(v: i32, by: i32) -> i32 {
    v >> by.clamp(0, 31)
}

impl Voice {
    /// The key after the shift, in semitones from C4 and kept inside eight octaves.
    fn place(key: u8, shift: i32) -> i32 {
        let mut k = key as i32 - 60 + shift;
        while k > 48 {
            k -= 12;
        }
        while k < -48 {
            k += 12;
        }
        k
    }

    pub fn new(half: usize, key: u8, velocity: u8, wait: usize, order: u32) -> Self {
        Self { life: Life::Held, key, velocity, half, wait, order, ..Default::default() }
    }

    /// `from`: where the glide begins, in 1/256 semitone from C4.
    pub fn start(&mut self, b: &ToneBytes, tone: &Tone, bias: &Bias, from: Option<f32>) {
        self.semis = Self::place(self.key, tone.shift);
        self.glide = from.unwrap_or(self.target());
        let v = self.velocity as i32;
        let com = &b[128..];
        self.pitch = PitchEnvelope { value: laws::pitch_level(com[c::PENV_L0]) * self.pitch_factor(com), stretch: 0, running: false, ..Default::default() };
        let structure = com[c::STRUCTURE].min(6);
        // structure: which partials read the memory, and whether the second is multiplied by the first
        const FROM_MEMORY: [[bool; 2]; 7] = [[false, false], [false, false], [true, false], [true, false], [false, true], [true, true], [true, true]];
        const RING: [bool; 7] = [false, true, false, true, true, false, true];
        for i in 0..2 {
            let q = part(b, i);
            let pcm = FROM_MEMORY[structure as usize][i].then(|| waves::wave(q[p::PCM]));
            let mut n = Partial { pcm, ring: i == 1 && RING[structure as usize], ..Default::default() };
            self.start_filter(&mut n, q, v, bias);
            self.start_amp(&mut n, q, v, bias);
            self.partials[i] = n;
        }
        self.tune(b, tone);
        for i in 0..2 {
            self.edit(b, i, bias);
        }
    }

    /// Where the glide goes, in 1/256 semitone from C4.
    pub fn target(&self) -> f32 {
        (self.semis * 256) as f32
    }

    fn start_filter(&self, n: &mut Partial, q: &[u8], v: i32, bias: &Bias) {
        let vr = q[p::TVF_VELO] as i32;
        let key = match q[p::TVF_DEPTH_KEY] {
            0 => 0,
            d => shift_right(self.semis, 4 - d as i32),
        };
        let f = (109 - vr + ((vr * v * 4) >> 8) - key).clamp(0, 255);
        n.filter_scale = ((q[p::TVF_DEPTH] as i32 * f) >> 6).min(255);
        n.filter_key = match q[p::TVF_TIME_KEY] {
            0 => 0,
            t => shift_right(self.semis, 5 - t as i32),
        };
        let target = (n.filter_scale * q[p::TVF_L1] as i32) >> 8;
        let t1 = nudge(q[p::TVF_T1], bias.attack);
        n.filter.go(target, laws::span(target) + t1 - n.filter_key);
        if t1 == 0 {
            n.filter.rate = f32::INFINITY;
        }
    }

    fn start_amp(&self, n: &mut Partial, q: &[u8], v: i32, bias: &Bias) {
        let vr = q[p::TVA_VELO] as i32 - 50;
        let resonance = if n.pcm.is_some() { 0 } else { q[p::RESONANCE] as i32 / 2 };
        let level = (q[p::LEVEL] as i32 + 31 - (vr.abs() + vr.abs() / 2) - resonance).max(0);
        let by_velocity = if vr >= 0 { (4 * vr * v) >> 8 } else { (4 * -vr * (128 - v)) >> 8 };
        let loss = laws::level_bias(q[p::TVA_BIAS]) * beyond(q[p::TVA_BIAS_POINT], self.semis);
        n.amp_base = if loss >= 0x1000 { 0 } else { (level + by_velocity - (loss >> 5)).max(0) };
        let key = match q[p::TVA_TIME_KEY] {
            0 => 0,
            t => shift_right(self.semis, 4 - t as i32),
        };
        n.amp_key = key;
        let l1 = q[p::TVA_L1] as i32;
        let t1 = nudge(q[p::TVA_T1], bias.attack);
        let by_velocity = shift_right(v - 64, 6 - q[p::TVA_VELO_TIME] as i32);
        n.amp.level = if n.pcm.is_some() { 0.0 } else { 96.0 };
        // the fourth setting follows the key on the later stretches only
        let by_key = if q[p::TVA_TIME_KEY] == 4 { 4 } else { key };
        n.amp.go(n.amp_base + l1, t1 - by_velocity - by_key + laws::span(l1));
        if t1 == 0 || l1 == 0 {
            n.amp.rate = f32::INFINITY;
        }
    }

    /// Pulse width, cutoff and resonance: worked out again on every tick, so that the panel is heard at once.
    fn edit(&mut self, b: &ToneBytes, i: usize, bias: &Bias) {
        let q = part(b, i);
        let n = &mut self.partials[i];
        if n.pcm.is_some() {
            return;
        }
        let width = laws::byte(q[p::PW]) + (self.velocity as i32 - 64) * (q[p::PW_VELO] as i32 - 7);
        n.width = width.clamp(0, 255) as f32;
        let hi = |k: u8| {
            let v = laws::keyfollow(k);
            (v.abs() >> 8) * v.signum()
        };
        let d = hi(q[p::TVF_KEYFOLLOW]) - hi(q[p::KEYFOLLOW]);
        let cutoff = 128 * (q[p::CUTOFF] as i32 + 27) + laws::cutoff_bias(q[p::TVF_BIAS]) * beyond(q[p::TVF_BIAS_POINT], self.semis) + self.semis * d;
        let steps = (cutoff.clamp(0, 0x3fc0) >> 6) + 2 * bias.cutoff;
        // never above what the sampling rate can carry
        let roof = 0x158 - (((n.step.max(1e-6).log2() + 16.0) * 16.0) as i32);
        n.cutoff = steps.min(roof) as f32;
        n.resonance = Resonance::new((q[p::RESONANCE] as i32 + bias.resonance).clamp(0, 30) as u8);
    }

    fn pitch_factor(&self, com: &[u8]) -> i32 {
        let v = self.velocity as i32;
        match com[c::PENV_VELO] {
            0 => 65,
            1 => (v + 65) >> 1,
            _ => v + 2,
        }
    }

    /// The step of both partials from everything that bends the pitch.
    fn tune(&mut self, b: &ToneBytes, tone: &Tone) {
        for i in 0..2 {
            let q = part(b, i);
            let static_ = 256 * q[p::COARSE] as i32 + laws::byte(q[p::FINE]) - 0x2480 + laws::byte(tone.fine) - 0x80;
            let to_octaves = |v: i32| ((((v.unsigned_abs() as i64 * 0x5555) >> 16).min(0x1fff) << 2) as i32) * v.signum();
            let mut up = to_octaves(static_) as f32;
            let env = (self.pitch.value >> 2) as f32;
            up += match q[p::PENV_MODE] {
                1 => env,
                2 => -env,
                _ => 0.0,
            };
            up += match q[p::LFO_MODE_] {
                1 => tone.vibrato,
                2 => -tone.vibrato,
                3 => tone.vibrato_by_hand,
                _ => 0.0,
            };
            let kf = laws::keyfollow(q[p::KEYFOLLOW]) as f32 / 16384.0;
            up += match q[p::BEND_MODE] {
                1 => tone.bend * kf,
                2 => tone.bend * (4.0 / 3.0),
                _ => 0.0,
            };
            // C4 is 4196 + 170 of 4096 steps to the octave above the tenth part of a kilohertz and a bit
            let pitch = ((self.glide * kf).trunc() + 4366.0 + up + tone.tune).clamp(-32768.0, 26624.0);
            let n = &mut self.partials[i];
            let pitch = pitch.round() as i32;
            // the memory is read four octaves down, in words of 256 steps
            n.step = if n.pcm.is_some() { laws::phase_step(pitch - 0x4000) / 256.0 } else { laws::phase_step(pitch) / 524_288.0 };
        }
    }

    /// The slow clock: pitch envelope, glide, pitch, and what the panel may have changed.
    pub fn tick(&mut self, b: &ToneBytes, tone: &Tone, bias: &Bias) {
        if let Some(rate) = tone.glide {
            let target = self.target();
            let reach = rate * 256.0 * laws::TICK;
            let d = target - self.glide;
            self.glide = if d.abs() <= reach { target } else { self.glide + reach.copysign(d) };
        } else {
            self.glide = self.target();
        }
        self.bend_envelope(&b[128..]);
        self.tune(b, tone);
        for i in 0..2 {
            self.edit(b, i, bias);
        }
    }

    fn bend_envelope(&mut self, com: &[u8]) {
        let f = self.pitch_factor(com);
        let e = &mut self.pitch;
        if e.stretch > 3 {
            return;
        }
        if !e.running {
            let (time, level) = [(c::PENV_T1, c::PENV_L1), (c::PENV_T2, c::PENV_L2), (c::PENV_T3, c::PENV_SUS), (c::PENV_T4, c::PENV_END)][e.stretch as usize];
            e.target = laws::pitch_level(com[level]) * f;
            let key = match com[c::PENV_TIME_KEY] {
                0 => 0,
                t => shift_right(-self.semis, 5 - t as i32),
            };
            let t = (com[time] as i32 + key).clamp(0, 50);
            let d = e.target - e.value;
            e.step = if t == 0 { d } else { d.signum() * (d.abs() / laws::pitch_time(t) as i32 + 1) };
            e.running = true;
        }
        e.value += e.step;
        if e.step == 0 || (e.target - e.value).signum() != e.step.signum() {
            e.value = e.target;
            e.running = false;
            e.stretch += 1;
            if e.stretch == 3 {
                e.stretch = 9; // the sustain level: wait for the key
            }
        }
    }

    pub fn release(&mut self, b: &ToneBytes, bias: &Bias) {
        self.life = Life::Released;
        self.pitch.stretch = 3;
        self.pitch.running = false;
        for i in 0..2 {
            let q = part(b, i);
            let n = &mut self.partials[i];
            let long = |t: i32| t + (t >> 2);
            let t = long((nudge(q[p::TVF_T5], bias.release) - n.filter_key).max(0));
            n.filter.stretch = RELEASE;
            n.filter.go(if q[p::TVF_END] == 1 { (n.filter_scale * 100) >> 8 } else { 0 }, t);
            let t = long((nudge(q[p::TVA_T5], bias.release) - n.amp_key).max(0));
            n.amp.stretch = RELEASE;
            let stays = q[p::TVA_END] == 1 && n.pcm.is_none_or(|w| w.looped);
            n.amp.go(if stays { n.amp_base + 100 } else { 0 }, t);
        }
    }

    /// Down in a few milliseconds, whatever the envelopes say.
    pub fn cut(&mut self) {
        self.life = Life::Released;
        self.dying = true;
        for n in &mut self.partials {
            n.amp.stretch = RELEASE;
            n.amp.go(0, 1);
        }
    }

    /// Nothing left to hear.
    pub fn silent(&self) -> bool {
        self.wait == 0 && self.partials.iter().all(|n| n.ended || (n.amp.level <= 0.0 && n.amp.target <= 0.0 && n.amp.stretch >= HOLD))
    }

    /// Adds a block of each partial to the tone's two buses.
    pub fn render(&mut self, b: &ToneBytes, tone: &Tone, need: [bool; 2], bus: &mut [Buf; 2], grain: bool) {
        let skip = self.wait.min(BLOCK);
        self.wait -= skip;
        let n = BLOCK - skip;
        if n == 0 {
            return;
        }
        let ring = self.partials[1].ring;
        let mut one = [0.0; BLOCK];
        let mut two = [0.0; BLOCK];
        let mem = waves::words();
        for i in 0..2 {
            let q = part(b, i);
            // with ring modulation both partials move as the first one does
            let m = &tone.motion[if ring { 0 } else { i }];
            let x = &mut self.partials[i];
            let base = x.amp_base;
            let key = x.amp_key;
            let amp = x.amp.run(n, |s| {
                let (t, from, to) = stretch(q, s, p::TVA_T1, p::TVA_L1);
                (if s == 3 && to == 0 { 0 } else { base + to }, segment((to - from).abs(), t, key))
            });
            let wanted = need[i] || (i == 0 && ring);
            // the second partial of a ring pair knows neither tremolo nor the ten steps the others rest at
            let level = if ring && i == 1 { Line::flat(0.0) } else { m.level };
            let out = if i == 0 { &mut one } else { &mut two };
            // what the steps of the original would leave nothing of does not have to be worked out
            let faint = if grain { partial::FAINT } else { 0.0 };
            if let Some(w) = x.pcm {
                if x.ended || (amp.from <= 0.0 && amp.to <= 0.0) {
                    continue;
                }
                if !wanted || amp.from.max(amp.to) <= faint {
                    x.ended = !x.reader.skip(n, w, x.step);
                    continue;
                }
                x.ended = !x.reader.read(out, n, mem, w, x.step, amp, grain);
            } else {
                let scale = x.filter_scale;
                let key = x.filter_key;
                let filter = x.filter.run(n, |s| {
                    let (t, from, to) = stretch(q, s, p::TVF_T1, p::TVF_L1);
                    ((scale * to) >> 8, segment((scale * (to - from).abs()) >> 8, t, key))
                });
                let phase = x.phase;
                let end = phase as f64 + x.step as f64 * n as f64;
                x.phase = (end - end.floor()) as f32;
                if !wanted || (amp.from + level.from).max(amp.to + level.to) <= faint {
                    continue;
                }
                let on_top = |l: Line, by: Line, scale: f32, less: f32| Line { from: (l.from + by.from - less) * scale, to: (l.to + by.to - less) * scale };
                let shape = Shape {
                    phase,
                    step: x.step,
                    level: on_top(amp, level, 1.0, 0.0),
                    cutoff: on_top(filter, m.cutoff, 1.0 / 16.0, 128.0 - x.cutoff),
                    width: on_top(Line::flat(x.width), m.width, 1.0 / 64.0, 0.0),
                    resonance: x.resonance,
                    saw: q[p::WAVE] == 1,
                };
                partial::wave(out, &shape, n, grain);
            }
        }
        if ring {
            let mut last = self.partials[0].last;
            for (y, x) in two[..n].iter_mut().zip(&one[..n]) {
                // what is louder than full scale comes back from the other side
                let v = *y - 2.0 * (*y * 0.5 + 0.5).floor();
                *y = if grain {
                    // multiplied in two halves, each of them cut off below
                    let high = (v * 64.0).floor() / 64.0;
                    ((last * high * partial::GRAIN).floor() + (last * (v - high) * partial::GRAIN).floor()) / partial::GRAIN
                } else {
                    v * last
                };
                last = *x;
            }
            self.partials[0].last = last;
        }
        for (bus, y) in bus.iter_mut().zip([&one, &two]) {
            for (o, v) in bus[skip..].iter_mut().zip(y) {
                *o += *v;
            }
        }
    }
}

/// A time of the sound with a knob on top of it.
fn nudge(t: u8, by: i32) -> i32 {
    (t as i32 + by).clamp(0, 100)
}

/// Semitones past a bias point, on the side the point looks at.
fn beyond(point: u8, semis: i32) -> i32 {
    let at = (point & 63) as i32 - 27;
    if point & 64 == 0 { at - semis } else { semis - at }.max(0)
}

/// Time, first and last level of stretch 1, 2 or 3 of an envelope whose times and levels sit in a row.
fn stretch(q: &[u8], s: u8, t1: usize, l1: usize) -> (i32, i32, i32) {
    let s = s.clamp(1, 3) as usize;
    (q[t1 + s] as i32, q[l1 + s - 1] as i32, q[l1 + s] as i32)
}

fn segment(distance: i32, time: i32, key: i32) -> i32 {
    let t = (time - key).max(1);
    laws::span(distance) + (t + (t >> 2)).min(127)
}

/// Everything about a tone that moves by itself or by hand: LFOs, bender, pressure.
#[derive(Clone, Copy, Default)]
pub struct Movement {
    pub lfos: [Lfo; 3],
    now: [[f32; 3]; 2],
    goal: [[f32; 3]; 2],
}

/// The hands of the player, 0 to 127 and -1 to 1.
#[derive(Clone, Copy, Default)]
pub struct Hands {
    pub bend: f32,
    pub lever: f32,
    pub pressure: f32,
}

impl Movement {
    pub fn tick(&mut self, b: &ToneBytes, hands: &Hands, bias: &Bias, dice: &mut u32, tone: &mut Tone) {
        let com = &b[128..];
        for (i, l) in self.lfos.iter_mut().enumerate() {
            let at = c::LFO1_WAVE + 4 * i;
            l.tick(com[at], (com[at + 1] as i32 + bias.speed).clamp(0, 100) as u8, com[at + 2], dice);
        }
        let l1 = &self.lfos[0];
        let by_hand = 65 * ((laws::vibrato(com[c::VIB_LEVER]) * hands.lever as i32) >> 8) + 65 * ((laws::vibrato(com[c::VIB_AFTER]) * hands.pressure as i32) >> 8);
        let depth = (com[c::VIBRATO] as i32 + bias.vibrato).clamp(0, 100) as u8;
        let own = 65 * ((laws::vibrato(depth) * (l1.fade * 255.0) as i32) >> 9);
        tone.vibrato = l1.raw * 0.5 * (own + by_hand).min(4095) as f32;
        tone.vibrato_by_hand = l1.raw * 0.5 * by_hand.min(4095) as f32;
        for i in 0..2 {
            let q = part(b, i);
            let pick = |v: u8| {
                let o = self.lfos[(v as usize / 2).min(2)].out;
                if v & 1 == 1 { -o } else { o }
            };
            let touch = |v: u8| {
                let r = v as i32 - 7;
                (((r.abs() + r.abs() / 2) * r.signum()) as f32) * hands.pressure
            };
            let width = (0.5 + pick(q[p::PW_LFO])) * q[p::PW_DEPTH] as f32 * 1.255 + touch(q[p::PW_AFTER]) / 8.0;
            let cutoff = pick(q[p::TVF_LFO]) * q[p::TVF_LFO_DEPTH] as f32 * 0.5 + touch(q[p::TVF_AFTER]) / 16.0;
            let r = q[p::TVA_AFTER] as i32 - 7;
            let a = if r >= 0 { 127.0 - hands.pressure } else { hands.pressure };
            let level = -10.0 - (0.5 - pick(q[p::TVA_LFO])) * q[p::TVA_LFO_DEPTH] as f32 * 0.5 - (4 * r * r) as f32 * a / 256.0;
            self.goal[i] = [width, cutoff, level];
        }
    }

    /// A new sound: no memory of where the last one was.
    pub fn settle(&mut self) {
        self.now = self.goal;
    }

    /// The hardware rounds these corners with a time constant of two milliseconds.
    pub fn glide(&mut self, tone: &mut Tone) {
        // 1 - exp(-32 / 64)
        let k = 0.393_469_34;
        for i in 0..2 {
            let mut l = [Line::default(); 3];
            for (j, l) in l.iter_mut().enumerate() {
                let from = self.now[i][j];
                let to = from + (self.goal[i][j] - from) * k;
                self.now[i][j] = to;
                *l = Line { from, to };
            }
            tone.motion[i] = Motion { width: l[0], cutoff: l[1], level: l[2] };
        }
    }
}
