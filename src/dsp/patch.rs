//! A sound: 448 values in seven blocks of 64, the classic two-tone, four-partial layout of the technique, so that sound
//! banks in that layout can be read and written as they are.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

pub const SIZE: usize = 448;
pub const BLOCK: usize = 64;

/// Where each partial, each tone's common part and the patch part begin.
pub const PARTIAL: [[usize; 2]; 2] = [[0, 64], [192, 256]];
pub const COMMON: [usize; 2] = [128, 320];
pub const PATCH: usize = 384;

/// One value of a block: its place, its highest value and how to say it.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub at: usize,
    pub max: u8,
    pub name: &'static str,
    pub say: Say,
}

/// How a value is written on the panel.
#[derive(Clone, Copy, Debug)]
pub enum Say {
    /// As it is.
    Plain,
    /// Minus the middle.
    Signed(u8),
    /// One of these words.
    Words(&'static [&'static str]),
    /// A pitch counted from C1.
    Note,
    /// A split point counted from C2.
    Split,
    /// A key with a direction: below or above it.
    Bias,
    /// The wave memory's directory.
    Wave,
}

macro_rules! fields {
    ($(#[$doc:meta])* $module:ident, $list:ident, $len:expr; $($id:ident = $at:expr, $max:expr, $name:expr, $say:expr;)*) => {
        $(#[$doc])*
        pub mod $module { $(pub const $id: usize = $at;)* }
        pub const $list: [Field; $len] = [$(Field { at: $at, max: $max, name: $name, say: $say }),*];
    };
}

use Say::*;
pub const RATIOS: [&str; 17] = ["-1", "-1/2", "-1/4", "0", "1/8", "1/4", "3/8", "1/2", "5/8", "3/4", "7/8", "1", "5/4", "3/2", "2", "s1", "s2"];
pub const TVF_RATIOS: [&str; 15] = ["-1", "-1/2", "-1/4", "0", "1/8", "1/4", "3/8", "1/2", "5/8", "3/4", "7/8", "1", "5/4", "3/2", "2"];
const PLUS_MINUS: [&str; 3] = ["Off", "+", "-"];
const LFO_MODE: [&str; 4] = ["Off", "+", "-", "A&L"];
const BENDER: [&str; 3] = ["Off", "Keyf", "Norm"];
const WAVEFORM: [&str; 2] = ["Pulse", "Saw"];
const LFO_PICK: [&str; 6] = ["1 +", "1 -", "2 +", "2 -", "3 +", "3 -"];
const LFO_WAVE: [&str; 4] = ["Triangle", "Saw", "Square", "Random"];
const SYNC: [&str; 3] = ["Off", "On", "Key"];
const SYNC2: [&str; 2] = ["Off", "On"];
const END: [&str; 2] = ["0", "100"];
pub const STRUCTURES: [&str; 7] = ["S+S", "S+S ring", "P+S", "P+S ring", "S+P ring", "P+P", "P+P ring"];
pub const CHORUSES: [&str; 8] = ["Chorus 1", "Chorus 2", "Flanger 1", "Flanger 2", "Feedback", "Tremolo", "Chorus Trem", "Dimension"];
pub const KEY_MODES: [&str; 9] = ["Whole", "Dual", "Split", "Separate", "Whole Solo", "Dual Solo", "Split U-Solo", "Split L-Solo", "Separate Solo"];
pub const OUTPUTS: [&str; 4] = ["Stereo", "Sides, reverb both", "Sides, reverb upper", "Sides, reverb lower"];
const UL: [&str; 3] = ["Upper", "Lower", "Both"];
const CHASE: [&str; 3] = ["Once", "Lower repeats", "Ping-pong"];
const EQ_LOW: [&str; 16] = ["63", "75", "88", "105", "125", "150", "175", "210", "250", "300", "350", "420", "500", "600", "700", "840"];
const EQ_HIGH: [&str; 22] =
    ["250", "300", "350", "420", "500", "600", "700", "840", "1.0k", "1.2k", "1.4k", "1.7k", "2.0k", "2.4k", "2.8k", "3.4k", "4.0k", "4.8k", "5.7k", "6.7k", "8.0k", "9.5k"];
const EQ_Q: [&str; 9] = ["0.3", "0.5", "0.7", "1.0", "1.4", "2.0", "3.0", "4.2", "6.0"];

fields! {
    /// One partial: wave generator, filter, amplifier.
    p, PARTIAL_FIELDS, 54;
    COARSE = 0, 72, "Coarse", Note;
    FINE = 1, 100, "Fine", Signed(50);
    KEYFOLLOW = 2, 16, "Key follow", Words(&RATIOS);
    LFO_MODE_ = 3, 3, "LFO", Words(&LFO_MODE);
    PENV_MODE = 4, 2, "Pitch env", Words(&PLUS_MINUS);
    BEND_MODE = 5, 2, "Bender", Words(&BENDER);
    WAVE = 6, 1, "Wave", Words(&WAVEFORM);
    PCM = 7, 99, "PCM wave", Wave;
    PW = 8, 100, "Pulse width", Plain;
    PW_VELO = 9, 14, "PW velocity", Signed(7);
    PW_LFO = 10, 5, "PW LFO", Words(&LFO_PICK);
    PW_DEPTH = 11, 100, "PW depth", Plain;
    PW_AFTER = 12, 14, "PW aftertouch", Signed(7);
    CUTOFF = 13, 100, "Cutoff", Plain;
    RESONANCE = 14, 30, "Resonance", Plain;
    TVF_KEYFOLLOW = 15, 14, "Key follow", Words(&TVF_RATIOS);
    TVF_BIAS_POINT = 16, 127, "Bias point", Bias;
    TVF_BIAS = 17, 14, "Bias", Signed(7);
    TVF_DEPTH = 18, 100, "Env depth", Plain;
    TVF_VELO = 19, 100, "Env velocity", Plain;
    TVF_DEPTH_KEY = 20, 4, "Depth key", Plain;
    TVF_TIME_KEY = 21, 4, "Time key", Plain;
    TVF_T1 = 22, 100, "T1", Plain;
    TVF_T2 = 23, 100, "T2", Plain;
    TVF_T3 = 24, 100, "T3", Plain;
    TVF_T4 = 25, 100, "T4", Plain;
    TVF_T5 = 26, 100, "T5", Plain;
    TVF_L1 = 27, 100, "L1", Plain;
    TVF_L2 = 28, 100, "L2", Plain;
    TVF_L3 = 29, 100, "L3", Plain;
    TVF_SUS = 30, 100, "Sustain", Plain;
    TVF_END = 31, 1, "End", Words(&END);
    TVF_LFO = 32, 5, "LFO", Words(&LFO_PICK);
    TVF_LFO_DEPTH = 33, 100, "LFO depth", Plain;
    TVF_AFTER = 34, 14, "Aftertouch", Signed(7);
    LEVEL = 35, 100, "Level", Plain;
    TVA_VELO = 36, 100, "Velocity", Signed(50);
    TVA_BIAS_POINT = 37, 127, "Bias point", Bias;
    TVA_BIAS = 38, 12, "Bias", Signed(12);
    TVA_T1 = 39, 100, "T1", Plain;
    TVA_T2 = 40, 100, "T2", Plain;
    TVA_T3 = 41, 100, "T3", Plain;
    TVA_T4 = 42, 100, "T4", Plain;
    TVA_T5 = 43, 100, "T5", Plain;
    TVA_L1 = 44, 100, "L1", Plain;
    TVA_L2 = 45, 100, "L2", Plain;
    TVA_L3 = 46, 100, "L3", Plain;
    TVA_SUS = 47, 100, "Sustain", Plain;
    TVA_END = 48, 1, "End", Words(&END);
    TVA_VELO_TIME = 49, 4, "Velocity time", Plain;
    TVA_TIME_KEY = 50, 4, "Time key", Plain;
    TVA_LFO = 51, 5, "LFO", Words(&LFO_PICK);
    TVA_LFO_DEPTH = 52, 100, "LFO depth", Plain;
    TVA_AFTER = 53, 14, "Aftertouch", Signed(7);
}

fields! {
    /// What the two partials of a tone share. Values 0 to 9 are the tone's name.
    c, COMMON_FIELDS, 38;
    STRUCTURE = 10, 6, "Structure", Words(&STRUCTURES);
    PENV_VELO = 11, 2, "Velocity", Plain;
    PENV_TIME_KEY = 12, 4, "Time key", Plain;
    PENV_T1 = 13, 50, "T1", Plain;
    PENV_T2 = 14, 50, "T2", Plain;
    PENV_T3 = 15, 50, "T3", Plain;
    PENV_T4 = 16, 50, "T4", Plain;
    PENV_L0 = 17, 100, "L0", Signed(50);
    PENV_L1 = 18, 100, "L1", Signed(50);
    PENV_L2 = 19, 100, "L2", Signed(50);
    PENV_SUS = 20, 100, "Sustain", Signed(50);
    PENV_END = 21, 100, "End", Signed(50);
    VIBRATO = 22, 100, "Vibrato", Plain;
    VIB_LEVER = 23, 100, "By wheel", Plain;
    VIB_AFTER = 24, 100, "By pressure", Plain;
    LFO1_WAVE = 25, 3, "LFO 1", Words(&LFO_WAVE);
    LFO1_RATE = 26, 100, "Rate", Plain;
    LFO1_DELAY = 27, 100, "Delay", Plain;
    LFO1_SYNC = 28, 2, "Sync", Words(&SYNC);
    LFO2_WAVE = 29, 3, "LFO 2", Words(&LFO_WAVE);
    LFO2_RATE = 30, 100, "Rate", Plain;
    LFO2_DELAY = 31, 100, "Delay", Plain;
    LFO2_SYNC = 32, 1, "Sync", Words(&SYNC2);
    LFO3_WAVE = 33, 3, "LFO 3", Words(&LFO_WAVE);
    LFO3_RATE = 34, 100, "Rate", Plain;
    LFO3_DELAY = 35, 100, "Delay", Plain;
    LFO3_SYNC = 36, 1, "Sync", Words(&SYNC2);
    LOW_FREQ = 37, 15, "Low EQ", Words(&EQ_LOW);
    LOW_GAIN = 38, 24, "Low gain", Signed(12);
    HIGH_FREQ = 39, 21, "High EQ", Words(&EQ_HIGH);
    HIGH_Q = 40, 8, "High Q", Words(&EQ_Q);
    HIGH_GAIN = 41, 24, "High gain", Signed(12);
    CHORUS = 42, 7, "Chorus", Words(&CHORUSES);
    CHORUS_RATE = 43, 100, "Chorus rate", Plain;
    CHORUS_DEPTH = 44, 100, "Chorus depth", Plain;
    CHORUS_BALANCE = 45, 100, "Chorus mix", Plain;
    SOUNDING = 46, 3, "Partials", Plain;
    BALANCE = 47, 100, "Partial balance", Plain;
}

fields! {
    /// What the two tones share. Values 0 to 17 are the patch's name.
    t, PATCH_FIELDS, 19;
    KEY_MODE = 18, 8, "Key mode", Words(&KEY_MODES);
    SPLIT = 19, 60, "Split point", Split;
    PORTA_MODE = 20, 2, "Portamento", Words(&UL);
    HOLD_MODE = 21, 2, "Hold", Words(&UL);
    SHIFT_UPPER = 22, 48, "Upper shift", Signed(24);
    SHIFT_LOWER = 23, 48, "Lower shift", Signed(24);
    FINE_UPPER = 24, 100, "Upper fine", Signed(50);
    FINE_LOWER = 25, 100, "Lower fine", Signed(50);
    BEND_RANGE = 26, 12, "Bend range", Plain;
    AFTER_BEND = 27, 24, "Pressure bend", Signed(12);
    PORTA_TIME = 28, 100, "Porta time", Plain;
    OUTPUT = 29, 3, "Output", Words(&OUTPUTS);
    REVERB = 30, 31, "Reverb", Words(&crate::dsp::reverb::NAMES);
    REVERB_BALANCE = 31, 100, "Reverb balance", Plain;
    VOLUME = 32, 100, "Volume", Plain;
    BALANCE = 33, 100, "Tone balance", Plain;
    CHASE_MODE = 34, 2, "Chase", Words(&CHASE);
    CHASE_LEVEL = 35, 100, "Chase level", Plain;
    CHASE_TIME = 36, 100, "Chase time", Plain;
}

/// The highest value of every byte of a patch.
pub const MAX: [u8; SIZE] = limits();

const fn limits() -> [u8; SIZE] {
    let mut m = [0u8; SIZE];
    let mut half = 0;
    while half < 2 {
        let base = half * 192;
        let mut i = 0;
        while i < PARTIAL_FIELDS.len() {
            m[base + PARTIAL_FIELDS[i].at] = PARTIAL_FIELDS[i].max;
            m[base + BLOCK + PARTIAL_FIELDS[i].at] = PARTIAL_FIELDS[i].max;
            i += 1;
        }
        let mut i = 0;
        while i < 10 {
            m[base + 2 * BLOCK + i] = 63;
            i += 1;
        }
        let mut i = 0;
        while i < COMMON_FIELDS.len() {
            m[base + 2 * BLOCK + COMMON_FIELDS[i].at] = COMMON_FIELDS[i].max;
            i += 1;
        }
        half += 1;
    }
    let mut i = 0;
    while i < 18 {
        m[PATCH + i] = 63;
        i += 1;
    }
    let mut i = 0;
    while i < PATCH_FIELDS.len() {
        m[PATCH + PATCH_FIELDS[i].at] = PATCH_FIELDS[i].max;
        i += 1;
    }
    m
}

const LETTERS: &[u8; 64] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890-";

#[derive(Clone, PartialEq, Eq)]
pub struct Patch(pub [u8; SIZE]);

impl Default for Patch {
    fn default() -> Self {
        Patch::blank()
    }
}

impl Patch {
    /// A plain sawtooth on both tones, nothing moving.
    pub fn blank() -> Self {
        let mut b = [0u8; SIZE];
        for half in 0..2 {
            for part in 0..2 {
                let o = PARTIAL[half][part];
                for (at, v) in [
                    (p::COARSE, 36),
                    (p::FINE, 50),
                    (p::KEYFOLLOW, 11),
                    (p::BEND_MODE, 2),
                    (p::WAVE, 1),
                    (p::PW_VELO, 7),
                    (p::PW_AFTER, 7),
                    (p::CUTOFF, 70),
                    (p::TVF_KEYFOLLOW, 11),
                    (p::TVF_BIAS, 7),
                    (p::TVF_L1, 100),
                    (p::TVF_L2, 100),
                    (p::TVF_L3, 100),
                    (p::TVF_SUS, 100),
                    (p::TVF_AFTER, 7),
                    (p::LEVEL, 90),
                    (p::TVA_VELO, 60),
                    (p::TVA_BIAS, 12),
                    (p::TVA_T5, 25),
                    (p::TVA_L1, 100),
                    (p::TVA_L2, 100),
                    (p::TVA_L3, 100),
                    (p::TVA_SUS, 100),
                    (p::TVA_AFTER, 7),
                ] {
                    b[o + at] = v;
                }
            }
            let o = COMMON[half];
            for (at, v) in [
                (c::PENV_L0, 50),
                (c::PENV_L1, 50),
                (c::PENV_L2, 50),
                (c::PENV_SUS, 50),
                (c::PENV_END, 50),
                (c::VIB_LEVER, 30),
                (c::LFO1_RATE, 75),
                (c::LFO2_RATE, 60),
                (c::LFO3_RATE, 50),
                (c::LOW_FREQ, 8),
                (c::LOW_GAIN, 12),
                (c::HIGH_FREQ, 12),
                (c::HIGH_Q, 3),
                (c::HIGH_GAIN, 12),
                (c::CHORUS_RATE, 50),
                (c::CHORUS_DEPTH, 50),
                (c::SOUNDING, 3),
                (c::BALANCE, 50),
            ] {
                b[o + at] = v;
            }
        }
        for (at, v) in [
            (t::KEY_MODE, 1),
            (t::SPLIT, 24),
            (t::PORTA_MODE, 2),
            (t::HOLD_MODE, 2),
            (t::SHIFT_UPPER, 24),
            (t::SHIFT_LOWER, 24),
            (t::FINE_UPPER, 50),
            (t::FINE_LOWER, 50),
            (t::BEND_RANGE, 2),
            (t::AFTER_BEND, 12),
            (t::REVERB_BALANCE, 30),
            (t::VOLUME, 100),
            (t::BALANCE, 50),
        ] {
            b[PATCH + at] = v;
        }
        let mut s = Patch(b);
        s.set_name(PATCH, 18, "New Sound");
        s.set_name(COMMON[0], 10, "Upper");
        s.set_name(COMMON[1], 10, "Lower");
        s
    }

    /// Whatever arrives, every value ends up inside its range.
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        let b: &[u8; SIZE] = b.try_into().ok()?;
        let mut out = *b;
        for (v, m) in out.iter_mut().zip(MAX) {
            *v = (*v).min(m);
        }
        Some(Patch(out))
    }

    pub fn text(&self, at: usize, len: usize) -> String {
        self.0[at..at + len].iter().map(|&v| LETTERS[v as usize & 63] as char).collect::<String>().trim_end().to_string()
    }

    pub fn set_name(&mut self, at: usize, len: usize, name: &str) {
        let mut chars = name.bytes().map(|ch| LETTERS.iter().position(|&l| l == ch).unwrap_or(63) as u8);
        for v in &mut self.0[at..at + len] {
            *v = chars.next().unwrap_or(0);
        }
    }

    pub fn name(&self) -> String {
        self.text(PATCH, 18)
    }

    pub fn tone_name(&self, half: usize) -> String {
        self.text(COMMON[half], 10)
    }
}

/// The patch both the panel and the sound read: plain bytes behind atomics, with a counter that says it was replaced.
pub struct Shared {
    bytes: [AtomicU8; SIZE],
    replaced: AtomicU32,
    touched: AtomicU32,
}

impl Default for Shared {
    fn default() -> Self {
        let s = Self { bytes: std::array::from_fn(|_| AtomicU8::new(0)), replaced: AtomicU32::new(0), touched: AtomicU32::new(0) };
        s.replace(&Patch::blank());
        s
    }
}

impl Shared {
    pub fn get(&self, at: usize) -> u8 {
        self.bytes[at].load(Ordering::Relaxed)
    }

    /// One value from the panel. The notes that are sounding go on.
    pub fn set(&self, at: usize, v: u8) {
        self.bytes[at].store(v.min(MAX[at]), Ordering::Relaxed);
        self.touched.fetch_add(1, Ordering::Release);
    }

    /// Another sound altogether. The engine silences what is sounding.
    pub fn replace(&self, p: &Patch) {
        for (a, (&v, m)) in self.bytes.iter().zip(p.0.iter().zip(MAX)) {
            a.store(v.min(m), Ordering::Relaxed);
        }
        self.touched.fetch_add(1, Ordering::Release);
        self.replaced.fetch_add(1, Ordering::Release);
    }

    pub fn copy(&self) -> Patch {
        Patch(std::array::from_fn(|i| self.get(i)))
    }

    /// (how often it was replaced, how often anything changed)
    pub fn epochs(&self) -> (u32, u32) {
        (self.replaced.load(Ordering::Acquire), self.touched.load(Ordering::Acquire))
    }
}

/// The words for a value on the panel.
pub fn say(f: &Field, v: u8) -> String {
    const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    match f.say {
        Plain => v.to_string(),
        Signed(mid) => {
            let d = v as i32 - mid as i32;
            if d > 0 { format!("+{d}") } else { d.to_string() }
        }
        Words(w) => w.get(v as usize).copied().unwrap_or("?").to_string(),
        Note => format!("{}{}", KEYS[v as usize % 12], v / 12 + 1),
        Split => format!("{}{}", KEYS[v as usize % 12], v / 12 + 2),
        Bias => {
            let k = (v & 63) as usize + 9;
            format!("{}{}{}", if v & 64 == 0 { "<" } else { ">" }, KEYS[k % 12], k / 12 + 1)
        }
        Wave => format!("{} {}", v as u32 + 1, crate::dsp::waves::name(v)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_go_both_ways() {
        let mut p = Patch::blank();
        p.set_name(PATCH, 18, "Glass City 88");
        assert_eq!(p.name(), "Glass City 88");
        assert_eq!(p.tone_name(1), "Lower");
    }

    #[test]
    fn garbage_is_brought_into_range() {
        let p = Patch::from_bytes(&[255; SIZE]).unwrap();
        assert_eq!(p.0[t::KEY_MODE + PATCH], 8);
        assert!(p.0.iter().zip(MAX).all(|(v, m)| *v <= m));
        assert!(Patch::from_bytes(&[0; 12]).is_none());
        for (list, block) in [(&PARTIAL_FIELDS[..], 0), (&COMMON_FIELDS[..], 128), (&PATCH_FIELDS[..], PATCH)] {
            for f in list {
                for v in 0..=f.max {
                    assert_ne!(say(f, v), "?", "{} {v}", f.name);
                }
                assert_eq!(MAX[block + f.at], f.max);
            }
        }
    }
}
