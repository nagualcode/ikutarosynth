//! The panel.
//!
//! Black, rounded plates, one blue. A partial is a shape: a circle when it is remembered, a square when it is a pulse, a
//! triangle when it is a saw. The first page is for playing: the four shapes as one composition and six plates around it.
//! The second has every value there is.
//!
//! - [`paint`]: colours, lettering, light;
//! - [`hold`]: knobs, values, chips;
//! - [`play`], [`edit`]: the two pages;
//! - [`browse`]: the header and the shelves of sounds;
//! - [`clock`]: when to paint, and when not to.

pub mod browse;
pub mod clock;
pub mod edit;
pub mod hold;
pub mod paint;
pub mod play;

use crate::dsp::patch::{PATCH, Patch};
use crate::library::{self, Entry};
use crate::params::{IkutaroParams, IkutaroParamsParamId as P, load_f32, store_f32};
use egui::{Rect, Ui, pos2};
use paint::{Look, load_letters};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce_core::editor::PluginContext;
use truce_egui::EditorUi;

pub const WINDOW_W: u32 = 1120;
pub const WINDOW_H: u32 = 650;
pub const MIN_W: u32 = if cfg!(target_os = "ios") { 320 } else { 560 };
pub const MIN_H: u32 = if cfg!(target_os = "ios") { 320 } else { 380 };
pub const MAX_W: u32 = 2800;
pub const MAX_H: u32 = 1900;

type Ctx = PluginContext<IkutaroParams>;

pub fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = paint::BLACK;
    v.window_fill = paint::CARD;
    v.selection.bg_fill = paint::DEEP;
    v.extreme_bg_color = paint::BLACK;
    v
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Play,
    Edit,
}

/// What lies on the panel's desk: the sound as it is now, and where the hand was last.
pub struct Desk {
    pub patch: Patch,
    /// The sound as it came: what a double click goes back to.
    pub home: Patch,
    pub page: Page,
    /// 0 to 5: a partial or tone, 6: the patch.
    pub focus: usize,
    pub browsing: bool,
    /// The name being written, when a sound is about to be kept.
    pub naming: Option<String>,
    pub fresh_name: bool,
    pub yours: Vec<Entry>,
    /// From the player's shelf or not, and its place there.
    pub current: Option<(bool, usize)>,
    pub spark: f32,
    /// One for each tone, when a key goes down.
    pub flash: [f32; 2],
    /// How often the sound had been replaced when the desk last looked, and by whom.
    seen: u32,
    changes: Vec<(usize, u8)>,
    /// How loud the two tones are, for the eye.
    pub level: [f32; 2],
    pub meter: [f32; 2],
    pub voices: [u32; 2],
    /// The knobs that change the picture of a wave.
    pub cutoff: i32,
    pub resonance: i32,
    pub folder: Option<std::path::PathBuf>,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            patch: Patch::blank(),
            home: Patch::blank(),
            page: Page::Play,
            focus: 0,
            browsing: false,
            naming: None,
            fresh_name: true,
            yours: Vec::new(),
            current: None,
            spark: 0.0,
            flash: [0.0; 2],
            seen: u32::MAX,
            changes: Vec::new(),
            level: [0.0; 2],
            meter: [0.0; 2],
            voices: [0; 2],
            cutoff: 0,
            resonance: 0,
            folder: library::folder(),
        }
    }
}

impl Desk {
    /// One value, changed by hand. It reaches the engine at the end of the frame.
    pub fn set(&mut self, at: usize, v: u8) {
        self.patch.0[at] = v;
        self.changes.push((at, v));
    }

    pub fn changed(&self) -> bool {
        self.patch != self.home
    }

    /// Reads what has changed since the last frame.
    fn look(&mut self, ctx: &Ctx, dt: f32) {
        use truce_core::editor::PluginContextReadF32;
        let params = ctx.params();
        let (replaced, _) = params.sound.epochs();
        self.patch = params.sound.copy();
        if replaced != self.seen {
            // a project was opened, or a program change came in
            self.seen = replaced;
            self.home = self.patch.clone();
            self.current = library::factory().iter().position(|e| e.patch == self.home).map(|i| (false, i));
        }
        let ui = &params.ui;
        for i in 0..2 {
            let now = ui.voices[i].load(Ordering::Relaxed);
            self.flash[i] = if now > self.voices[i] { 1.0 } else { (self.flash[i] - 2.6 * dt).max(0.0) };
            self.voices[i] = now;
        }
        for i in 0..2 {
            let peak = load_f32(&ui.peak[i]);
            store_f32(&ui.peak[i], 0.0);
            self.meter[i] = peak.max(self.meter[i] * (-6.0 * dt).exp());
            if self.meter[i] < 1e-5 {
                self.meter[i] = 0.0;
            }
        }
        let loud = ((20.0 * self.meter[0].max(self.meter[1]).max(1e-5).log10() + 48.0) / 48.0).clamp(0.0, 1.0);
        for i in 0..2 {
            let goal = if self.voices[i] > 0 { 0.35 + 0.65 * loud } else { 0.0 };
            let fast = if goal > self.level[i] { 18.0 } else { 5.0 };
            self.level[i] += (goal - self.level[i]) * (1.0 - (-fast * dt).exp());
            if self.level[i] < 0.004 {
                self.level[i] = 0.0;
            }
        }
        self.spark = (self.spark - 0.8 * dt).max(0.0);
        self.cutoff = ctx.get_param_plain(P::Cutoff).round() as i32;
        self.resonance = ctx.get_param_plain(P::Resonance).round() as i32;
    }

    fn put(&mut self, ctx: &Ctx) {
        for (at, v) in self.changes.drain(..) {
            ctx.params().sound.set(at, v);
        }
    }

    pub fn moving(&self) -> bool {
        self.level.iter().chain(&self.meter).chain(&self.flash).any(|v| *v > 0.0) || self.spark > 0.0
    }

    fn entry(&self, (mine, i): (bool, usize)) -> Option<&Entry> {
        if mine { self.yours.get(i) } else { library::factory().get(i) }
    }

    pub fn kind(&self) -> String {
        self.current.and_then(|c| self.entry(c)).map_or_else(|| "Unlisted".into(), |e| e.kind.clone())
    }

    pub fn hint(&self) -> String {
        self.current.and_then(|c| self.entry(c)).map_or_else(String::new, |e| if e.kind == "Yours" { format!("From your bank “{}”", e.hint) } else { e.hint.clone() })
    }

    /// Another sound. The knobs on top of the last one go back to the middle.
    pub fn choose(&mut self, ctx: &Ctx, mine: bool, i: usize) {
        let Some(e) = self.entry((mine, i)) else { return };
        let p = e.patch.clone();
        ctx.params().sound.replace(&p);
        self.seen = ctx.params().sound.epochs().0;
        (self.patch, self.home, self.current) = (p.clone(), p, Some((mine, i)));
        self.changes.clear();
        use truce_core::editor::PluginContextReadF32;
        for id in [P::Balance, P::Upper, P::Lower, P::Cutoff, P::Resonance, P::Attack, P::Release, P::Vibrato, P::Speed, P::Chorus, P::Reverb] {
            let home = hold::default_norm(ctx, id);
            if (f64::from(ctx.get_param(id)) - home).abs() > 1e-4 {
                ctx.automate(id, home);
            }
        }
    }

    /// One step along the shelf the sound came from.
    pub fn walk(&mut self, ctx: &Ctx, by: i32) {
        let (mine, i) = self.current.unwrap_or((false, if by > 0 { usize::MAX } else { 0 }));
        let n = if mine { self.yours.len() } else { library::factory().len() };
        if n > 0 {
            let i = (i as i64 + i64::from(by)).rem_euclid(n as i64) as usize;
            self.choose(ctx, mine && !self.yours.is_empty(), i);
        }
    }

    pub fn look_at_folder(&mut self) {
        let name = self.current.filter(|c| c.0).and_then(|c| self.entry(c)).map(|e| (e.name.clone(), e.hint.clone()));
        self.yours = self.folder.as_deref().map(library::yours).unwrap_or_default();
        if let Some((name, bank)) = name {
            self.current = self.yours.iter().position(|e| e.name == name && e.hint == bank).map(|i| (true, i));
        }
    }

    /// Writes the sound under the name in the header.
    pub fn keep(&mut self, ctx: &Ctx) {
        let Some(name) = self.naming.take() else { return };
        self.fresh_name = true;
        let mut p = self.patch.clone();
        p.set_name(PATCH, 18, if name.trim().is_empty() { "Unnamed" } else { name.trim() });
        let Some(folder) = self.folder.clone() else { return };
        if library::save(&folder, &p).is_err() {
            return;
        }
        for i in 0..18 {
            ctx.params().sound.set(PATCH + i, p.0[PATCH + i]);
        }
        self.patch = p.clone();
        self.home = p.clone();
        self.look_at_folder();
        self.current = self.yours.iter().position(|e| e.patch == p).map(|i| (true, i));
        self.spark = 1.0;
    }

    /// One frame. Returns whether anything in it moves by itself.
    pub fn paint(&mut self, ui: &mut Ui, ctx: &Ctx) -> bool {
        let win = ui.max_rect();
        let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.1);
        self.look(ctx, dt);
        let wide = win.width() / win.height().max(1.0);
        let s = if wide > 1.0 { (win.width() / WINDOW_W as f32).min(win.height() / WINDOW_H as f32) } else { (win.width() / 600.0).min(win.height() / 940.0) };
        let k = Look { safe: win, s: s.clamp(0.66, 2.3), letters: load_letters(ui.ctx()) };
        ui.painter().rect_filled(win, 0.0, paint::BLACK);
        let edge = 12.0 * k.s;
        let r = win.shrink(edge);
        let head = (40.0 * k.s).max(34.0);
        let body = Rect::from_min_max(pos2(r.left(), r.top() + head + edge), r.max);
        if self.browsing {
            browse::shelves(ui, ctx, k, self, body);
        } else {
            match self.page {
                Page::Play => play::page(ui, ctx, k, self, body),
                Page::Edit => edit::page(ui, ctx, k, self, body),
            }
        }
        browse::header(ui, ctx, k, self, Rect::from_min_size(r.min, egui::vec2(r.width(), head)));
        self.put(ctx);
        self.moving()
    }
}

/// The panel as the framework keeps it: from one opening of the window to the next.
pub struct Window {
    params: Arc<IkutaroParams>,
    clock: clock::Clock,
    open: bool,
    desk: Desk,
}

impl Window {
    pub fn new(params: Arc<IkutaroParams>) -> Self {
        Self { params, clock: clock::Clock::default(), open: false, desk: Desk::default() }
    }

    /// A window with something already done in it, for the pictures.
    #[cfg(test)]
    pub(crate) fn posed(params: Arc<IkutaroParams>, f: &dyn Fn(&mut Desk)) -> Self {
        let mut w = Self::new(params);
        f(&mut w.desk);
        w
    }
}

impl EditorUi<IkutaroParams> for Window {
    fn opened(&mut self, _: &Ctx) {
        // another window: the clock of the last one is of no use to it
        self.clock.stop();
        self.open = true;
        self.desk.look_at_folder();
    }

    fn ui(&mut self, ui: &mut Ui, ctx: &Ctx) {
        let moves = self.desk.paint(ui, ctx);
        // (pictures are taken without a window)
        if self.open {
            self.clock.painted(ui.ctx(), &self.params, moves);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
