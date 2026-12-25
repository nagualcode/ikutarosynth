//! Ikutaro Synth: a short true attack, a long imagined tail. The sound lives in [`dsp`], one file per stage; this file maps
//! parameters and MIDI.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod denormals;
pub mod dsp;
pub mod library;
pub mod params;
pub mod sysex;
pub mod ui;

use dsp::engine::Engine;
use params::{IkutaroParams, store_f32};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::bus::{BusLayout, ChannelConfig};
use truce_egui::EguiEditor;

#[derive(Default)]
pub struct IkutaroState {
    engine: Option<Engine>,
    rate: f64,
    /// How often the sound had been replaced, and touched, when the engine last looked.
    seen: (u32, u32),
    panic: u32,
    /// The portamento switch of a pedal board, on top of the knob.
    glide: bool,
    /// The volume controller as last sent. Some hosts open with every controller at zero: one that has said nothing else
    /// is one nobody has touched.
    expression: Option<f32>,
    volume: Option<f32>,
}

pub struct Ikutaro;

fn byte32(v: u32) -> f32 {
    (f64::from(v) / f64::from(u32::MAX) * 127.0) as f32
}

impl Ikutaro {
    fn event(state: &mut IkutaroState, params: &IkutaroParams, body: &EventBody) {
        let Some(e) = state.engine.as_mut() else { return };
        match *body {
            EventBody::NoteOn { note, velocity, channel, .. } => e.note_on(channel, note, velocity),
            EventBody::NoteOn2 { note, velocity, channel, .. } => e.note_on(channel, note, ((velocity >> 9) as u8).max(1)),
            EventBody::NoteOff { note, channel, .. } | EventBody::NoteOff2 { note, channel, .. } => e.note_off(channel, note),
            EventBody::PitchBend { value, channel, .. } => e.hands(channel, |h| h.bend = (f32::from(value) - 8192.0) / 8192.0),
            EventBody::PitchBend2 { value, channel, .. } => e.hands(channel, |h| h.bend = ((f64::from(value) - 2_147_483_648.0) / 2_147_483_648.0) as f32),
            EventBody::ChannelPressure { pressure, channel, .. } => e.hands(channel, |h| h.pressure = f32::from(pressure)),
            EventBody::ChannelPressure2 { pressure, channel, .. } => e.hands(channel, |h| h.pressure = byte32(pressure)),
            EventBody::ControlChange { cc, value, channel, .. } => Self::controller(state, channel, cc, f32::from(value)),
            EventBody::ControlChange2 { cc, value, channel, .. } => Self::controller(state, channel, cc, byte32(value)),
            EventBody::ProgramChange { program, .. } | EventBody::ProgramChange2 { program, .. } => {
                if let Some(s) = library::factory().get(program as usize & 127) {
                    params.sound.replace(&s.patch);
                    Self::look(state, params);
                }
            }
            _ => {}
        }
    }

    /// `v` from 0 to 127.
    fn controller(state: &mut IkutaroState, channel: u8, cc: u8, v: f32) {
        let Some(e) = state.engine.as_mut() else { return };
        match cc {
            1 => e.hands(channel, |h| h.lever = v),
            7 if v > 0.0 || state.volume.is_some() => state.volume = Some(v / 127.0),
            11 if v > 0.0 || state.expression.is_some() => state.expression = Some(v / 127.0),
            64 => e.pedal(v >= 64.0),
            65 => state.glide = v >= 64.0,
            120 => e.panic(),
            121 => {
                e.pedal(false);
                e.hands(channel, |h| *h = Default::default());
                (state.glide, state.expression, state.volume) = (false, None, None);
            }
            123 => e.all_notes_off(),
            _ => {}
        }
    }

    /// Whatever the panel, the host or a program change did to the sound.
    fn look(state: &mut IkutaroState, params: &IkutaroParams) {
        let Some(e) = state.engine.as_mut() else { return };
        let now = params.sound.epochs();
        if now.0 != state.seen.0 {
            e.replace(&params.sound.copy());
        } else if now.1 != state.seen.1 {
            e.edit(&params.sound.copy());
        }
        state.seen = now;
        let panic = params.ui.panic.load(Ordering::Relaxed);
        if panic != state.panic {
            state.panic = panic;
            e.panic();
        }
    }

    fn publish(state: &mut IkutaroState, params: &IkutaroParams) {
        let Some(e) = state.engine.as_mut() else { return };
        for i in 0..2 {
            params.ui.voices[i].store(e.sounding[i] as u32, Ordering::Relaxed);
            let was = params::load_f32(&params.ui.peak[i]);
            store_f32(&params.ui.peak[i], was.max(e.peak[i]));
            e.peak[i] = 0.0;
            for (a, v) in params.ui.lfo[3 * i..].iter().zip(e.lfos(i)) {
                store_f32(a, v);
            }
        }
    }
}

impl PluginLogic for Ikutaro {
    type Params = IkutaroParams;
    type DspState = IkutaroState;

    fn bus_layouts() -> Vec<BusLayout> {
        vec![BusLayout::new().with_output("Main", ChannelConfig::Stereo)]
    }

    fn reset(state: &mut Self::DspState, params: &Self::Params, config: &AudioConfig) {
        // read the factory's banks now: a program change must not have to
        library::factory();
        if state.engine.is_none() || (state.rate - config.sample_rate).abs() > 0.5 {
            state.engine = Some(Engine::new(config.sample_rate));
            state.rate = config.sample_rate;
        }
        let e = state.engine.as_mut().expect("engine");
        e.panic();
        e.settings = params.settings();
        e.replace(&params.sound.copy());
        state.seen = params.sound.epochs();
        state.panic = params.ui.panic.load(Ordering::Relaxed);
        (state.glide, state.expression, state.volume) = (false, None, None);
    }

    fn tail(state: &Self::DspState) -> u32 {
        (state.rate * 12.0) as u32
    }

    fn process(state: &mut Self::DspState, params: &Self::Params, buffer: &mut AudioBuffer, events: &EventList, _context: &mut ProcessContext) -> ProcessStatus {
        let _ftz = denormals::NoDenormals::new();
        let n = buffer.num_samples();
        if n == 0 || state.engine.is_none() {
            return ProcessStatus::Normal;
        }
        Self::look(state, params);
        let settings = params.settings();
        let outs = buffer.num_output_channels();
        let (mut ev, mut done) = (0, 0);
        const CHUNK: usize = 256;
        let (mut left, mut right) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        while done < n {
            while let Some(e) = events.get(ev).filter(|e| e.sample_offset as usize <= done) {
                Self::event(state, params, &e.body);
                ev += 1;
            }
            let next = events.get(ev).map_or(n, |e| (e.sample_offset as usize).min(n));
            let end = next.max(done + 1).min(done + CHUNK);
            let len = end - done;
            let mut s = settings;
            s.glide |= state.glide;
            // both pedals are volume knobs, square law
            let foot = state.expression.unwrap_or(1.0) * state.volume.unwrap_or(1.0);
            s.gain *= foot * foot;
            let engine = state.engine.as_mut().expect("engine");
            engine.settings = s;
            engine.render(&mut left[..len], &mut right[..len]);
            if outs >= 2 {
                buffer.output(0)[done..end].copy_from_slice(&left[..len]);
                buffer.output(1)[done..end].copy_from_slice(&right[..len]);
            } else if outs == 1 {
                for (o, (l, r)) in buffer.output(0)[done..end].iter_mut().zip(left[..len].iter().zip(&right[..len])) {
                    *o = 0.5 * (l + r);
                }
            }
            done = end;
        }
        while let Some(e) = events.get(ev) {
            Self::event(state, params, &e.body);
            ev += 1;
        }
        Self::publish(state, params);
        ProcessStatus::Normal
    }

    fn editor(params: Arc<Self::Params>) -> Box<dyn Editor> {
        EguiEditor::with_ui(params.clone(), (ui::WINDOW_W, ui::WINDOW_H), ui::Window::new(params))
            .with_visuals(ui::visuals())
            .resizable(true)
            .min_size((ui::MIN_W, ui::MIN_H))
            .max_size((ui::MAX_W, ui::MAX_H))
            .into_editor()
    }
}

truce::plugin! {
    logic: Ikutaro,
    params: IkutaroParams,
}

// Makes the allocation gate real under `--features rt-paranoid`; expands to nothing in shipped builds.
truce::enable_rt_paranoid!();

#[cfg(test)]
mod tests;
