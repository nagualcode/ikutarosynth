//! The knobs the host sees, the sound the project keeps, and the lock-free channel from the audio thread to the panel.

use crate::dsp::engine::Settings;
use crate::dsp::math::db;
use crate::dsp::patch::{Patch, SIZE, Shared};
use crate::dsp::voice::Bias;
use std::ops::Deref;
use std::sync::atomic::{AtomicU32, Ordering};
use truce::prelude::*;
use truce_core::custom_state::{PersistField, StateCursor};

/// How many tones may sound at once.
#[derive(ParamEnum)]
pub enum VoicesP {
    #[name = "16"]
    Sixteen,
    #[name = "32"]
    ThirtyTwo,
    #[name = "64"]
    SixtyFour,
}

/// The sound in force: 448 bytes, saved with the project.
pub struct Sound(Shared);

impl Default for Sound {
    /// A new instance is the first sound of the factory.
    fn default() -> Self {
        let s = Shared::default();
        if let Some(e) = crate::library::factory().first() {
            s.replace(&e.patch);
        }
        Self(s)
    }
}

impl Deref for Sound {
    type Target = Shared;
    fn deref(&self) -> &Shared {
        &self.0
    }
}

impl PersistField for Sound {
    fn persist_write(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.0.copy().0);
    }

    fn persist_read(&self, cursor: &mut StateCursor) {
        if let Some(p) = cursor.read_bytes(SIZE).and_then(Patch::from_bytes) {
            self.0.replace(&p);
        }
    }
}

#[derive(Params)]
pub struct IkutaroParams {
    #[param(name = "Volume", group = "Output", range = "linear(-36, 12)", default = 0.0, unit = "dB")]
    pub volume: FloatParam,
    #[param(name = "Tune", group = "Output", range = "linear(-50, 50)", default = 0.0, format = "fmt_ct")]
    pub tune: FloatParam,

    /// Between the two tones: right for the upper one.
    #[param(name = "Tone Balance", short_name = "Tones", group = "Balance", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub balance: IntParam,
    #[param(name = "Upper Partials", short_name = "Upper", group = "Balance", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub upper: IntParam,
    #[param(name = "Lower Partials", short_name = "Lower", group = "Balance", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub lower: IntParam,

    #[param(name = "Cutoff", group = "Shape", range = "discrete(-40, 40)", default = 0, format = "fmt_both")]
    pub cutoff: IntParam,
    #[param(name = "Resonance", group = "Shape", range = "discrete(-30, 30)", default = 0, format = "fmt_both")]
    pub resonance: IntParam,
    #[param(name = "Attack", group = "Shape", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub attack: IntParam,
    #[param(name = "Release", group = "Shape", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub release: IntParam,
    #[param(name = "Vibrato", group = "Shape", range = "discrete(-40, 40)", default = 0, format = "fmt_both")]
    pub vibrato: IntParam,
    #[param(name = "Speed", group = "Shape", range = "discrete(-40, 40)", default = 0, format = "fmt_both")]
    pub speed: IntParam,

    #[param(name = "Chorus", group = "Space", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub chorus: IntParam,
    #[param(name = "Reverb", group = "Space", range = "discrete(-50, 50)", default = 0, format = "fmt_both")]
    pub reverb: IntParam,

    #[param(name = "Portamento", short_name = "Porta", group = "Play", default = false)]
    pub glide: BoolParam,
    /// The keys answered again by the other tone.
    #[param(name = "Chase", group = "Play", default = false)]
    pub chase: BoolParam,
    #[param(name = "Voices", group = "Play", default = 1)]
    pub voices: EnumParam<VoicesP>,
    /// The original's word length: a breath of noise around quiet notes.
    #[param(name = "Grain", group = "Play", default = true)]
    pub grain: BoolParam,

    #[persist = "sound"]
    pub sound: Sound,
    #[skip]
    pub ui: UiShared,
}

impl IkutaroParams {
    pub fn fmt_both(&self, v: f64) -> String {
        if v.abs() < 0.5 { "0".into() } else { format!("{v:+.0}") }
    }
    pub fn fmt_ct(&self, v: f64) -> String {
        if v.abs() < 0.05 { "0 ct".into() } else { format!("{v:+.1} ct") }
    }

    pub fn settings(&self) -> Settings {
        Settings {
            gain: db(self.volume.value()),
            tune: self.tune.value(),
            voices: 16 << self.voices.value().to_index().min(2),
            grain: self.grain.value(),
            glide: self.glide.value(),
            chase: self.chase.value(),
            bias: Bias {
                cutoff: self.cutoff.value() as i32,
                resonance: self.resonance.value() as i32,
                attack: self.attack.value() as i32,
                release: self.release.value() as i32,
                vibrato: self.vibrato.value() as i32,
                speed: self.speed.value() as i32,
            },
            balance: self.balance.value() as i32,
            // to the right for the first partial, as the hand expects from the panel
            partials: [-(self.upper.value() as i32), -(self.lower.value() as i32)],
            chorus: self.chorus.value() as i32,
            reverb: self.reverb.value() as i32,
        }
    }
}

/// Audio thread to panel, lock-free.
#[derive(Default)]
pub struct UiShared {
    /// Voices of the upper and of the lower tone.
    pub voices: [AtomicU32; 2],
    /// The loudest sample of each side since the panel last looked.
    pub peak: [AtomicU32; 2],
    /// The six LFOs, -0.5 to 0.5.
    pub lfo: [AtomicU32; 6],
    /// Bumped by the panel: silence.
    pub panic: AtomicU32,
}

#[inline]
pub fn store_f32(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}

#[inline]
pub fn load_f32(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}
