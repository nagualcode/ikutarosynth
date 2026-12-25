//! The instrument: keys to voices, voices to tones, tones through their equalizers and choruses into one space and out.

use super::chorus::Chorus;
use super::eq::Eq;
use super::laws;
use super::output::Output;
use super::partial::{BLOCK, Buf};
use super::patch::{COMMON, PARTIAL, PATCH, Patch, c, p, t};
use super::reverb::Reverb;
use super::voice::{Bias, Hands, Life, Movement, RATE, Tone, ToneBytes, Voice};

/// Notes that may sound, plus a few places where stolen ones die in peace.
pub const MAX_VOICES: usize = 64;
const POOL: usize = MAX_VOICES + 12;
/// The lower tone of a pair begins this much later: the original starts its voices one after the other.
const LOWER_LATE: usize = 96;
const TICK: f32 = laws::TICK * RATE;
/// After this long without a voice nothing is left in a tone's equalizer and chorus.
const TAIL: usize = 8_000;
/// Gains below this are none.
const NONE: f32 = 1e-6;

/// The knobs on top of the sound, as the host sees them.
#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub tune: f32,
    pub voices: usize,
    pub grain: bool,
    pub glide: bool,
    pub chase: bool,
    pub bias: Bias,
    pub balance: i32,
    pub partials: [i32; 2],
    pub chorus: i32,
    pub reverb: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { gain: 1.0, tune: 0.0, voices: 32, grain: true, glide: false, chase: false, bias: Bias::default(), balance: 0, partials: [0; 2], chorus: 0, reverb: 0 }
    }
}

/// Every gain between the partials and the output.
#[derive(Clone, Copy, Default)]
struct Mix {
    partial: [[f32; 2]; 2],
    /// Each tone's direct sound to the left and to the right.
    dry: [[f32; 2]; 2],
    chorus: [f32; 2],
    into_reverb: [f32; 2],
    reverb: [f32; 2],
    direct: f32,
    gain: f32,
}

impl Mix {
    const LEN: usize = 16;

    fn flat(&mut self) -> &mut [f32; Self::LEN] {
        const { assert!(size_of::<Mix>() == Mix::LEN * 4) };
        // sixteen floats in a row, whatever their names
        unsafe { &mut *(self as *mut Mix).cast() }
    }

    fn towards(&mut self, goal: &mut Mix, k: f32) {
        for (a, b) in self.flat().iter_mut().zip(goal.flat()) {
            *a += (*b - *a) * k;
        }
    }
}

struct Half {
    bytes: ToneBytes,
    tone: Tone,
    movement: Movement,
    hands: Hands,
    eq: Eq,
    chorus: Chorus,
    bus: [Buf; 2],
    /// Samples since the last voice, and whether the equalizer and the chorus have been put to rest since.
    idle: usize,
    resting: bool,
    /// The chorus alone, when it is turned all the way down.
    chorus_resting: bool,
}

impl Half {
    fn new(lower: bool) -> Self {
        Self {
            bytes: [0; 192],
            tone: Tone::default(),
            movement: Movement::default(),
            hands: Hands::default(),
            eq: Eq::default(),
            chorus: Chorus::new(lower),
            bus: [[0.0; BLOCK]; 2],
            idle: TAIL,
            resting: true,
            chorus_resting: true,
        }
    }
}

#[derive(Clone, Copy)]
struct Echo {
    left: f32,
    key: u8,
    velocity: u8,
    on: bool,
    half: usize,
    hops: u8,
}

pub struct Engine {
    patch: Patch,
    /// The next sound, waiting for the old one to be silent, and the keys that have already been pressed and let go for it:
    /// channel, key, velocity.
    waiting: Option<Patch>,
    early: Vec<(u8, u8, u8)>,
    fade: f32,
    pub settings: Settings,
    halves: [Half; 2],
    voices: Box<[Voice; POOL]>,
    order: u32,
    reverb: Reverb,
    reverb_resting: bool,
    output: Output,
    /// Blocks are asked for one by one, with nothing between a key and the next of them.
    measuring: bool,
    mix: Mix,
    goal: Mix,
    pedal: bool,
    echoes: Vec<Echo>,
    clock: f32,
    dice: u32,
    /// Samples since anything was heard.
    quiet: usize,
    asleep: bool,
    /// The loudest sample of the last block.
    now: f32,
    /// What the panel shows: voices per tone, and the loudest sample of each side since it last looked.
    pub sounding: [usize; 2],
    pub peak: [f32; 2],
    last_glide: [f32; 2],
}

impl Engine {
    /// Allocates; only for `reset`.
    pub fn new(host: f64) -> Self {
        let mut e = Self {
            patch: Patch::blank(),
            waiting: None,
            early: Vec::with_capacity(128),
            fade: 1.0,
            settings: Settings::default(),
            halves: [Half::new(false), Half::new(true)],
            voices: Box::new([Voice::default(); POOL]),
            order: 0,
            reverb: Reverb::default(),
            reverb_resting: false,
            output: Output::new(host),
            measuring: false,
            mix: Mix::default(),
            goal: Mix::default(),
            pedal: false,
            echoes: Vec::with_capacity(256),
            clock: 0.0,
            dice: 0x2025_1225,
            quiet: 0,
            asleep: false,
            now: 0.0,
            sounding: [0; 2],
            peak: [0.0; 2],
            last_glide: [0.0; 2],
        };
        e.load(&Patch::blank());
        e.mix = e.goal;
        e.asleep = true;
        e
    }

    /// Another sound. What is sounding fades out in three milliseconds first.
    pub fn replace(&mut self, patch: &Patch) {
        if self.asleep || self.voices.iter().all(|v| v.life == Life::Free) {
            self.load(patch);
        } else {
            self.waiting = Some(patch.clone());
        }
        self.early.clear();
        self.echoes.clear();
    }

    fn load(&mut self, patch: &Patch) {
        for v in self.voices.iter_mut() {
            *v = Voice::default();
        }
        self.edit(patch);
        for h in &mut self.halves {
            h.movement = Movement::default();
        }
        self.tick();
        for h in &mut self.halves {
            h.movement.settle();
        }
        if self.now < 1e-5 {
            self.reverb.jump(self.at(t::REVERB));
            self.mix = self.goal;
        }
        self.fade = 1.0;
    }

    /// A value or two changed on the panel; the notes go on.
    pub fn edit(&mut self, patch: &Patch) {
        self.patch.0 = patch.0;
        for i in 0..2 {
            // when one tone plays everything, both halves are that tone
            let from = if self.whole() { 0 } else { PARTIAL[i][0] };
            self.halves[i].bytes.copy_from_slice(&self.patch.0[from..from + 192]);
        }
    }

    fn at(&self, at: usize) -> u8 {
        self.patch.0[PATCH + at]
    }

    fn whole(&self) -> bool {
        matches!(self.patch.0[PATCH + t::KEY_MODE], 0 | 4)
    }

    // ------------------------------------------------------------------------------------------------ keys

    /// Which tones a key plays, and which of them play one note at a time.
    fn route(&self, channel: u8, key: u8) -> ([bool; 2], [bool; 2]) {
        let mode = self.at(t::KEY_MODE);
        let lower = (key as i32) < self.at(t::SPLIT) as i32 + 36;
        let sides = match mode {
            0 | 4 => [true, false],
            1 | 5 => [true, true],
            3 | 8 if channel == 1 => [true, false],
            _ => [!lower, lower],
        };
        let solo = match mode {
            4 | 5 => [true, true],
            6 | 8 => [true, false],
            7 => [false, true],
            _ => [false, false],
        };
        (sides, solo)
    }

    /// A key pressed while a block is going out sounds from the same place of the next one: always one millisecond late,
    /// whatever the size of the host's buffers.
    fn late(&self) -> usize {
        if self.measuring { 0 } else { self.output.gone() }
    }

    pub fn note_on(&mut self, channel: u8, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(channel, key);
        }
        if self.waiting.is_some() {
            if self.early.len() < self.early.capacity() {
                self.early.push((channel, key, velocity));
            }
            return;
        }
        self.wake();
        let mode = self.at(t::KEY_MODE);
        if self.settings.chase && mode < 2 {
            self.begin(0, key, velocity, false, self.late());
            self.chase(key, velocity, true, 1);
            return;
        }
        let (sides, solo) = self.route(channel, key);
        for half in 0..2 {
            if sides[half] {
                let late = self.late() + if sides == [true, true] && half == 1 { LOWER_LATE } else { 0 };
                self.begin(half, key, velocity, solo[half], late);
            }
        }
    }

    pub fn note_off(&mut self, channel: u8, key: u8) {
        if self.waiting.is_some() {
            if self.early.len() < self.early.capacity() && self.early.iter().any(|e| e.1 == key) {
                self.early.push((channel, key, 0));
            }
            return;
        }
        if self.settings.chase && self.at(t::KEY_MODE) < 2 {
            self.end(0, key);
            self.chase(key, 0, false, 1);
            return;
        }
        let (sides, _) = self.route(channel, key);
        for half in 0..2 {
            if sides[half] {
                self.end(half, key);
            }
        }
    }

    /// Queues the echo of a key.
    fn chase(&mut self, key: u8, velocity: u8, on: bool, hop: u8) {
        let velocity = if on { (velocity as u32 * self.at(t::CHASE_LEVEL) as u32 / 100) as u8 } else { 0 };
        if (on && velocity < 2) || self.echoes.len() + 1 >= self.echoes.capacity() {
            return;
        }
        let half = if self.whole() {
            0
        } else if self.at(t::CHASE_MODE) == 2 {
            (hop & 1) as usize
        } else {
            1
        };
        let left = (self.at(t::CHASE_TIME) as f32 + 1.0) * 0.01 * RATE;
        self.echoes.push(Echo { left, key, velocity, on, half, hops: hop });
    }

    fn play_echoes(&mut self) {
        let mut i = 0;
        while i < self.echoes.len() {
            self.echoes[i].left -= BLOCK as f32;
            if self.echoes[i].left > 0.0 {
                i += 1;
                continue;
            }
            let e = self.echoes.remove(i);
            if e.on {
                self.begin(e.half, e.key, e.velocity, false, 0);
            } else {
                self.end(e.half, e.key);
            }
            // a key-up follows its key-down for as long as that one was still heard
            if self.at(t::CHASE_MODE) > 0 && e.hops < 60 {
                self.chase(e.key, e.velocity, e.on, e.hops + 1);
            }
        }
    }

    fn begin(&mut self, half: usize, key: u8, velocity: u8, solo: bool, late: usize) {
        let held = self.voices.iter().any(|v| v.half == half && matches!(v.life, Life::Held | Life::Pedal));
        if solo {
            for v in self.voices.iter_mut().filter(|v| v.half == half && matches!(v.life, Life::Held | Life::Pedal)) {
                v.cut();
            }
        }
        // the oldest released voice gives way first, then the oldest of all
        let busy = self.voices.iter().filter(|v| v.life != Life::Free && !v.dying).count();
        if busy >= self.settings.voices.clamp(1, MAX_VOICES)
            && let Some(v) = self.voices.iter_mut().filter(|v| v.life != Life::Free && !v.dying).min_by_key(|v| (v.life != Life::Released, v.order))
        {
            v.cut();
        }
        let slot = match self.voices.iter().position(|v| v.life == Life::Free) {
            Some(i) => i,
            None => (0..POOL).min_by_key(|&i| (!self.voices[i].dying, self.voices[i].order)).unwrap_or(0),
        };
        self.order = self.order.wrapping_add(1).max(1);
        let h = &mut self.halves[half];
        let com = &h.bytes[128..];
        for (i, l) in h.movement.lfos.iter_mut().enumerate() {
            let (delay, sync) = (com[c::LFO1_DELAY + 4 * i], com[c::LFO1_SYNC + 4 * i]);
            if !held {
                l.restart(delay, sync > 0);
            } else if i == 0 && sync == 2 {
                l.to_the_top();
            }
        }
        let from = h.tone.glide.map(|_| self.last_glide[half]);
        let mut v = Voice::new(half, key, velocity, late, self.order);
        v.start(&h.bytes, &h.tone, &self.settings.bias, from);
        self.last_glide[half] = v.target();
        self.voices[slot] = v;
    }

    fn end(&mut self, half: usize, key: u8) {
        let pedal = self.pedal && self.reaches(t::HOLD_MODE, half);
        let bias = self.settings.bias;
        let bytes = &self.halves[half].bytes;
        if let Some(v) = self.voices.iter_mut().filter(|v| v.half == half && v.key == key && v.life == Life::Held).min_by_key(|v| v.order) {
            if pedal {
                v.life = Life::Pedal;
            } else {
                v.release(bytes, &bias);
            }
        }
    }

    /// Whether a pedal or switch set to "Upper", "Lower" or "Both" reaches this half.
    fn reaches(&self, which: usize, half: usize) -> bool {
        self.whole() || matches!((self.at(which), half), (2, _) | (0, 0) | (1, 1))
    }

    pub fn pedal(&mut self, down: bool) {
        self.pedal = down;
        if !down {
            let bias = self.settings.bias;
            for v in self.voices.iter_mut().filter(|v| v.life == Life::Pedal) {
                v.release(&self.halves[v.half].bytes, &bias);
            }
        }
    }

    /// Bender -1 to 1, lever and pressure 0 to 127. Channel 2 is the upper tone's alone in the separate modes.
    pub fn hands(&mut self, channel: u8, f: impl Fn(&mut Hands)) {
        let separate = matches!(self.at(t::KEY_MODE), 3 | 8) && channel == 1;
        for (i, h) in self.halves.iter_mut().enumerate() {
            if !separate || i == 0 {
                f(&mut h.hands);
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        self.pedal = false;
        self.early.clear();
        self.echoes.clear();
        let bias = self.settings.bias;
        for v in self.voices.iter_mut().filter(|v| matches!(v.life, Life::Held | Life::Pedal)) {
            v.release(&self.halves[v.half].bytes, &bias);
        }
    }

    /// Silence, now.
    pub fn panic(&mut self) {
        self.pedal = false;
        self.early.clear();
        self.echoes.clear();
        for v in self.voices.iter_mut() {
            *v = Voice::default();
        }
        for h in &mut self.halves {
            h.hands = Hands::default();
            h.eq.clear();
            h.chorus.clear();
        }
        self.reverb.clear();
        self.output.clear();
        self.sounding = [0; 2];
        self.now = 0.0;
        self.asleep = true;
        self.quiet = 0;
    }

    fn wake(&mut self) {
        if self.asleep {
            self.asleep = false;
            self.tick();
            for h in &mut self.halves {
                h.movement.settle();
            }
            self.mix = self.goal;
        }
        self.quiet = 0;
    }

    // ------------------------------------------------------------------------------------------------ sound

    /// The slow clock: everything that moves by itself, and everything the panel may have changed.
    fn tick(&mut self) {
        let s = self.settings;
        let glide_time = self.at(t::PORTA_TIME);
        for i in 0..2 {
            let glide = (s.glide && glide_time > 0 && self.reaches(t::PORTA_MODE, i)).then(|| laws::glide(glide_time));
            let upper = i == 0 || self.whole();
            let (fine, shift) = if upper { (self.at(t::FINE_UPPER), self.at(t::SHIFT_UPPER)) } else { (self.at(t::FINE_LOWER), self.at(t::SHIFT_LOWER)) };
            let (range, after) = (self.at(t::BEND_RANGE) as f32, self.at(t::AFTER_BEND) as f32 - 12.0);
            let h = &mut self.halves[i];
            h.tone.glide = glide;
            h.tone.fine = fine;
            h.tone.shift = shift as i32 - 24;
            h.tone.tune = s.tune * 4096.0 / 1200.0;
            h.tone.bend = (h.hands.bend * range * 256.0 + 2.0 * h.hands.pressure * after).clamp(-3072.0, 3071.0);
            h.movement.tick(&h.bytes, &h.hands, &s.bias, &mut self.dice, &mut h.tone);
            let com = &h.bytes[128..];
            h.eq.set([com[c::LOW_FREQ], com[c::LOW_GAIN], com[c::HIGH_FREQ], com[c::HIGH_Q], com[c::HIGH_GAIN]]);
            h.chorus.set([com[c::CHORUS], com[c::CHORUS_RATE], com[c::CHORUS_DEPTH]]);
        }
        for v in self.voices.iter_mut().filter(|v| v.life != Life::Free) {
            let h = &self.halves[v.half];
            v.tick(&h.bytes, &h.tone, &s.bias);
        }
        self.reverb.set(self.at(t::REVERB));
        self.goal = self.mixing();
    }

    fn mixing(&self) -> Mix {
        let s = &self.settings;
        let mut m = Mix::default();
        let nudge = |v: u8, by: i32| (v as i32 + by).clamp(0, 100) as u8;
        let whole = self.whole();
        let balance = nudge(self.at(t::BALANCE), s.balance) as f32;
        let mode = if whole { 0 } else { self.at(t::OUTPUT) };
        for i in 0..2 {
            let com = &self.halves[i].bytes[128..];
            let tone = if whole { 200.0 / 255.0 } else { (4.0 * if i == 0 { balance } else { 100.0 - balance } / 255.0).min(1.0) };
            let b = nudge(com[c::BALANCE], s.partials[if whole { 0 } else { i }]);
            for (j, v) in [100 - b, b].into_iter().enumerate() {
                let on = com[c::SOUNDING] >> j & 1 == 1;
                m.partial[i][j] = if on { 0.4 * laws::partial_mix(v) * tone } else { 0.0 };
            }
            let b = nudge(com[c::CHORUS_BALANCE], s.chorus);
            let dry = 1.325 * laws::chorus_mix(100 - b);
            m.chorus[i] = 1.4933 * laws::chorus_mix(b);
            // with the tones on their own sides, the upper one is on the right
            m.dry[i] = match (mode, i) {
                (0, _) => [dry, dry],
                (_, 0) => [0.0, 2.0 * dry],
                _ => [2.0 * dry, 0.0],
            };
        }
        let b = nudge(self.at(t::REVERB_BALANCE), s.reverb);
        let wet = 0.0265 * b as f32;
        (m.into_reverb, m.reverb) = match mode {
            0 | 1 => ([0.5, 0.5], [wet, wet]),
            2 => ([0.0, 1.0], [0.0, wet]),
            _ => ([1.0, 0.0], [wet, 0.0]),
        };
        m.direct = 2.65 * laws::dry_mix(b);
        m.gain = s.gain * self.at(t::VOLUME) as f32 / 100.0;
        m
    }

    /// The next millisecond, at our own rate.
    fn block(&mut self, left: &mut Buf, right: &mut Buf) {
        // 1 - exp(-32 / 160): the gains take five milliseconds
        const EASE: f32 = 0.181_269_25;
        self.clock -= BLOCK as f32;
        if self.clock <= 0.0 {
            self.clock += TICK;
            self.tick();
        }
        if !self.echoes.is_empty() {
            self.play_echoes();
        }
        self.mix.towards(&mut self.goal, EASE);
        let (m, s) = (self.mix, self.settings);
        self.sounding = [0; 2];
        for h in &mut self.halves {
            h.bus = [[0.0; BLOCK]; 2];
            h.movement.glide(&mut h.tone);
        }
        let mut played = [false; 2];
        for v in self.voices.iter_mut().filter(|v| v.life != Life::Free) {
            let h = &mut self.halves[v.half];
            played[v.half] = true;
            let need = m.partial[v.half].map(|g| g > 1e-5);
            v.render(&h.bytes, &h.tone, need, &mut h.bus, s.grain);
            if v.silent() {
                *v = Voice::default();
            } else {
                self.sounding[v.half] += 1;
            }
        }
        *left = [0.0; BLOCK];
        *right = [0.0; BLOCK];
        let split = !self.whole() && self.at(t::OUTPUT) > 0;
        for i in 0..2 {
            let h = &mut self.halves[i];
            h.idle = if played[i] { 0 } else { h.idle + BLOCK };
            if h.idle > TAIL {
                h.idle = TAIL;
                if !h.resting {
                    h.resting = true;
                    h.eq.clear();
                    h.chorus.clear();
                }
                h.chorus.rest();
                continue;
            }
            h.resting = false;
            let mut x = [0.0; BLOCK];
            let (g, dry) = (m.partial[i], m.dry[i]);
            for k in 0..BLOCK {
                x[k] = h.bus[0][k] * g[0] + h.bus[1][k] * g[1];
            }
            h.eq.run(&mut x);
            for k in 0..BLOCK {
                left[k] += x[k] * dry[0];
                right[k] += x[k] * dry[1];
            }
            if m.chorus[i].max(self.goal.chorus[i]) < NONE {
                // emptied once, so that turning it up does not wake an old sound
                if !h.chorus_resting {
                    h.chorus_resting = true;
                    h.chorus.clear();
                }
                h.chorus.rest();
            } else if split {
                h.chorus_resting = false;
                let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
                h.chorus.run(&x, m.chorus[i], &mut a, &mut b);
                let side: &mut Buf = if i == 0 { right } else { left };
                // both readings on the tone's own side; the tremolo keeps one
                let (ga, gb) = if h.bytes[128 + c::CHORUS] == 5 { if i == 0 { (0.0, 1.34) } else { (1.34, 0.0) } } else { (1.0, 1.0) };
                for k in 0..BLOCK {
                    side[k] += a[k] * ga + b[k] * gb;
                }
            } else {
                h.chorus_resting = false;
                h.chorus.run(&x, m.chorus[i], left, right);
            }
        }
        let mut into = [0.0; BLOCK];
        for k in 0..BLOCK {
            into[k] = left[k] * m.into_reverb[0] + right[k] * m.into_reverb[1];
        }
        let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
        let wet = |m: &Mix| m.reverb[0].max(m.reverb[1]);
        if wet(&m).max(wet(&self.goal)) < NONE {
            if !self.reverb_resting {
                self.reverb_resting = true;
                self.reverb.jump(self.patch.0[PATCH + t::REVERB]);
                self.reverb.clear();
            }
        } else {
            self.reverb_resting = false;
            self.reverb.run(&into, 1.0, &mut a, &mut b);
        }
        let mut fade = self.fade;
        let slope = if self.waiting.is_some() { -1.0 / 96.0 } else { 0.0 };
        let mut top = [0.0f32; 2];
        for k in 0..BLOCK {
            fade = (fade + slope).max(0.0);
            let g = m.gain * fade;
            left[k] = (left[k] * m.direct + a[k] * m.reverb[0]) * g;
            right[k] = (right[k] * m.direct + b[k] * m.reverb[1]) * g;
            top = [top[0].max(left[k].abs()), top[1].max(right[k].abs())];
        }
        self.fade = fade;
        if fade <= 0.0
            && let Some(p) = self.waiting.take()
        {
            self.load(&p);
            // (the list itself goes back where it was: nothing is allocated here)
            let mut early = std::mem::take(&mut self.early);
            for (channel, key, velocity) in early.drain(..) {
                self.note_on(channel, key, velocity);
            }
            self.early = early;
        }
        self.now = top[0].max(top[1]);
        self.peak = [self.peak[0].max(top[0]), self.peak[1].max(top[1])];
        // half a second below -120 dB with nobody playing
        if self.now > 1e-6 || self.sounding != [0; 2] || !self.echoes.is_empty() {
            self.quiet = 0;
        } else {
            self.quiet += BLOCK;
            self.asleep = self.quiet > 16_000;
        }
    }

    /// Any number of host samples.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.measuring = false;
        let mut k = 0;
        loop {
            k += self.output.pull(&mut left[k..], &mut right[k..]);
            if k >= left.len() {
                return;
            }
            if self.asleep {
                if self.waiting.is_none() {
                    self.output.clear();
                    left[k..].fill(0.0);
                    right[k..].fill(0.0);
                    return;
                }
                self.wake();
            }
            let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
            self.block(&mut a, &mut b);
            self.output.feed(&a, &b);
        }
    }

    /// Straight from the engine at 32 kHz, in whole blocks, for measuring.
    pub fn render_raw(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.measuring = true;
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            if self.asleep {
                self.wake();
            }
            let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]);
            self.block(&mut a, &mut b);
            l.copy_from_slice(&a[..l.len()]);
            r.copy_from_slice(&b[..r.len()]);
        }
    }

    /// Bytes on the heap, for the record.
    #[cfg(test)]
    pub fn heap(&self) -> usize {
        size_of_val(&*self.voices)
            + self.halves.iter().map(|h| h.chorus.heap()).sum::<usize>()
            + self.reverb.heap()
            + self.output.heap()
            + self.echoes.capacity() * size_of::<Echo>()
            + self.early.capacity() * size_of::<(u8, u8, u8)>()
    }

    pub fn is_asleep(&self) -> bool {
        self.asleep
    }

    /// The three LFOs of a tone, -0.5 to 0.5, for the panel.
    pub fn lfos(&self, half: usize) -> [f32; 3] {
        self.halves[half].movement.lfos.map(|l| l.out)
    }

    /// Whether any partial of the sound in force reads the wave memory.
    pub fn uses_memory(&self) -> bool {
        (0..2).any(|h| self.patch.0[COMMON[h] + c::STRUCTURE] > 1) && self.patch.0[p::PCM] < 100
    }
}
