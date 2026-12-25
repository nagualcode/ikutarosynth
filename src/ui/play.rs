//! The page one plays with: the four partials as a composition of shapes, and six plates around it.

use super::hold::{card, chip, drag, is_on};
use super::paint::*;
use super::{Ctx, Desk, Page};
use crate::dsp::laws;
use crate::dsp::partial::{self, BLOCK, Line, Resonance, Shape as Wave};
use crate::dsp::patch::{COMMON, PARTIAL, PATCH, Patch, c, p, t};
use crate::dsp::waves;
use crate::params::IkutaroParamsParamId as P;
use crate::params::load_f32;
use egui::{Align2, Color32, CursorIcon, Painter, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use truce_core::editor::PluginContextReadF32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Stage,
    Filter,
    Envelope,
    Motion,
    Chorus,
    Reverb,
    Output,
}

const PLATES: [Cell; 6] = [Cell::Filter, Cell::Envelope, Cell::Motion, Cell::Chorus, Cell::Reverb, Cell::Output];

/// Where everything goes in a window of any size.
pub fn plan(r: Rect, gap: f32) -> Vec<(Cell, Rect)> {
    let tall = r.height() > 1.05 * r.width();
    let (stage, rest) = if tall {
        let h = (0.42 * r.height()).min(r.width());
        (Rect::from_min_size(r.min, vec2(r.width(), h)), Rect::from_min_max(pos2(r.left(), r.top() + h + gap), r.max))
    } else {
        // the composition is about as wide as it is high
        let w = (0.86 * r.height()).clamp(0.3 * r.width(), 0.42 * r.width());
        (Rect::from_min_size(r.min, vec2(w, r.height())), Rect::from_min_max(pos2(r.left() + w + gap, r.top()), r.max))
    };
    let size = |cols: usize| {
        let rows = PLATES.len().div_ceil(cols);
        vec2((rest.width() - gap * (cols - 1) as f32) / cols as f32, (rest.height() - gap * (rows - 1) as f32) / rows as f32)
    };
    // as many columns as make the plates neither tall nor wide
    let odd = |cols: usize| (size(cols).x / size(cols).y / 1.05).ln().abs();
    let cols = [1, 2, 3, 6].into_iter().min_by(|a, b| odd(*a).total_cmp(&odd(*b))).unwrap_or(3);
    let size = size(cols);
    let mut out = vec![(Cell::Stage, stage)];
    for (i, cell) in PLATES.into_iter().enumerate() {
        let at = rest.min + vec2((i % cols) as f32 * (size.x + gap), (i / cols) as f32 * (size.y + gap));
        out.push((cell, Rect::from_min_size(at, size)));
    }
    out
}

/// What a partial is made of, as one of the three shapes.
pub fn form_of(b: &Patch, half: usize, i: usize) -> Form {
    if from_memory(b, half, i) {
        Form::Circle
    } else if b.0[PARTIAL[half][i] + p::WAVE] == 1 {
        Form::Triangle
    } else {
        Form::Square
    }
}

pub fn from_memory(b: &Patch, half: usize, i: usize) -> bool {
    let s = b.0[COMMON[half] + c::STRUCTURE];
    if i == 0 { matches!(s, 2 | 3 | 5 | 6) } else { matches!(s, 4..=6) }
}

pub fn has_ring(b: &Patch, half: usize) -> bool {
    matches!(b.0[COMMON[half] + c::STRUCTURE], 1 | 3 | 4 | 6)
}

pub fn wave_name(b: &Patch, half: usize, i: usize) -> &'static str {
    match form_of(b, half, i) {
        Form::Circle => waves::name(b.0[PARTIAL[half][i] + p::PCM]),
        Form::Square => "Pulse",
        Form::Triangle => "Saw",
    }
}

const LIGHTS: [[[(f32, Color32); 3]; 2]; 2] =
    [[[(0.0, NAVY), (0.55, DEEP), (1.0, BLUE)], [(0.0, BLUE), (0.55, SKY), (1.0, ICE)]], [[(0.0, NAVY), (0.5, BLUE), (1.0, SKY)], [(0.0, DEEP), (0.4, SKY), (1.0, INK)]]];

/// The colours of a partial's shape.
pub fn light_of(half: usize, i: usize) -> &'static [(f32, Color32); 3] {
    &LIGHTS[half][i]
}

/// One look at the wave of a partial.
pub enum Portrait {
    /// -1 to 1, along a stretch of it.
    Line(Vec<f32>),
    /// How loud a remembered sound is as it goes by, 0 to 1.
    Bars(&'static [f32; BARS]),
}

pub const BARS: usize = 23;

/// The bars of all the waves that end by themselves.
fn bars(n: u8) -> &'static [f32; BARS] {
    static ALL: OnceLock<Vec<[f32; BARS]>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        (0..128u8)
            .map(|n| {
                let w = waves::wave(n);
                let mem = &waves::words()[w.start as usize..(w.start + w.len) as usize];
                // the beginning is looked at more closely than the end
                let place = |i: usize| ((i as f32 / BARS as f32).powf(1.6) * mem.len() as f32) as usize;
                let mut b = [0.0f32; BARS];
                for (i, b) in b.iter_mut().enumerate() {
                    *b = mem[place(i)..place(i + 1).max(place(i) + 1).min(mem.len())].iter().map(|v| f32::from(v.unsigned_abs())).fold(0.0, f32::max);
                }
                let top = b.iter().copied().fold(1.0, f32::max);
                b.map(|v| (v / top).sqrt())
            })
            .collect()
    });
    &all[n as usize & 127]
}

pub fn portrait(b: &Patch, half: usize, i: usize, cutoff: i32, resonance: i32, periods: usize) -> Portrait {
    let q = &b.0[PARTIAL[half][i]..PARTIAL[half][i] + 64];
    let n = if periods > 2 { 12 * BLOCK } else { 4 * BLOCK };
    if from_memory(b, half, i) {
        let w = waves::wave(q[p::PCM]);
        if !w.looped || w.len > 4096 {
            return Portrait::Bars(bars(q[p::PCM]));
        }
        let mem = &waves::words()[w.start as usize..(w.start + w.len) as usize];
        // the waves of one note repeat every 256 words; a hand would not draw every ripple of them
        let show = (128 * periods).min(mem.len());
        let wide = show / 48;
        let y: Vec<f32> = (0..n)
            .map(|k| {
                let at = k * show / n;
                (0..=wide).map(|i| f32::from(mem[(at + mem.len() + i - wide / 2) % mem.len()])).sum()
            })
            .collect();
        let top = y.iter().fold(1.0f32, |m, v| m.max(v.abs()));
        return Portrait::Line(y.into_iter().map(|v| v / top).collect());
    }
    let x = (((q[p::CUTOFF] as i32 + 27 + cutoff) * 2 - 128) as f32 / 16.0 + laws::byte(q[p::TVF_DEPTH]) as f32 / 200.0).clamp(0.0, 5.5);
    let mut out = Vec::with_capacity(n);
    for k in 0..n / BLOCK {
        let shape = Wave {
            phase: (k * BLOCK * periods) as f32 / n as f32 % 1.0,
            step: periods as f32 / n as f32,
            level: Line::flat(256.0),
            cutoff: Line::flat(x),
            width: Line::flat(laws::byte(q[p::PW]) as f32 / 64.0),
            resonance: Resonance::new((q[p::RESONANCE] as i32 + resonance).clamp(0, 30) as u8),
            saw: q[p::WAVE] == 1,
        };
        let mut y = [0.0; BLOCK];
        partial::wave(&mut y, &shape, BLOCK, false);
        out.extend(y);
    }
    let top = out.iter().fold(0.8f32, |m, v| m.max(v.abs()));
    out.iter_mut().for_each(|v| *v /= top);
    Portrait::Line(out)
}

/// Writes a portrait into a box.
pub fn write(pt: &Painter, look: &Portrait, r: Rect, w: f32, ink: impl Fn(f32) -> Color32) {
    match look {
        Portrait::Line(y) => {
            let n = y.len() - 1;
            let pts: Vec<Pos2> = y.iter().enumerate().map(|(k, v)| pos2(lerp(r.left(), r.right(), k as f32 / n as f32), r.center().y - 0.5 * v * r.height())).collect();
            let stops: Vec<(f32, Color32)> = (0..=4).map(|i| (i as f32 / 4.0, ink(i as f32 / 4.0))).collect();
            glowing_line(pt, &pts, w, &stops);
        }
        Portrait::Bars(b) => {
            // in little room several bars are one
            let few = (3.2 * BARS as f32 / r.width().max(1.0)).ceil().max(1.0) as usize;
            let n = BARS.div_ceil(few);
            let step = r.width() / n as f32;
            let wide = (0.5 * step).max(1.0);
            for (i, b) in b.chunks(few).enumerate() {
                let c = pos2(r.left() + (i as f32 + 0.5) * step, r.center().y);
                let h = (0.5 * b[0] * r.height()).max(0.5 * wide);
                pt.rect_filled(Rect::from_center_size(c, vec2(wide, 2.0 * h)), 0.5 * wide, ink(i as f32 / n as f32));
            }
        }
    }
}

/// A partial's shape with its wave written across it.
pub fn figure(ui: &Ui, desk: &Desk, half: usize, i: usize, at: Pos2, r: f32, turn: f32, glow: f32, alpha: f32) {
    let pt = ui.painter();
    let b = &desk.patch;
    let f = form_of(b, half, i);
    if glow > 0.01 && alpha > 0.5 {
        rim(pt, at, 1.42 * r, glow, (0.0, 1.0));
    }
    form(pt, f, at, r, turn, Vec2::angled(TAU * (0.62 + 0.08 * i as f32)), light_of(half, i), alpha);
    let look = portrait(b, half, i, desk.cutoff, desk.resonance, if r < 26.0 { 1 } else { 2 });
    // a triangle is widest at its foot
    let (c, size) = match f {
        Form::Circle => (at, vec2(1.36, 0.72)),
        Form::Square => (at, vec2(1.2, 0.72)),
        Form::Triangle => (at + vec2(0.0, 0.3 * r), vec2(0.94, 0.42)),
    };
    let light = light_of(half, i)[1].1 == SKY;
    let ink = fade(if light && f != Form::Square { NAVY } else { INK }, 0.92 * alpha);
    write(pt, &look, Rect::from_center_size(c, size * r), (0.022 * r).clamp(1.0, 2.4), |_| ink);
}

/// How loud a partial is meant to be, 0 to 1.
fn weight(b: &Patch, half: usize, i: usize, balance: i32, tones: i32) -> f32 {
    let com = &b.0[COMMON[half]..COMMON[half] + 64];
    if com[c::SOUNDING] >> i & 1 == 0 {
        return 0.0;
    }
    let m = (com[c::BALANCE] as i32 + balance).clamp(0, 100) as u8;
    let side = laws::partial_mix(if i == 1 { m } else { 100 - m });
    let whole = matches!(b.0[PATCH + t::KEY_MODE], 0 | 4);
    let tb = (b.0[PATCH + t::BALANCE] as i32 + tones).clamp(0, 100) as f32;
    let tone = if whole { if half == 0 { 0.8 } else { 0.0 } } else { (4.0 * if half == 0 { tb } else { 100.0 - tb } / 255.0).min(1.0) };
    side * tone * (b.0[PARTIAL[half][i] + p::LEVEL] as f32 / 100.0).powf(1.5)
}

fn plain(ctx: &Ctx, id: P) -> i32 {
    ctx.get_param_plain(id).round() as i32
}

pub fn page(ui: &Ui, ctx: &Ctx, k: Look, desk: &mut Desk, body: Rect) {
    for (cell, r) in plan(body, 10.0 * k.s) {
        match cell {
            Cell::Stage => stage(ui, ctx, k, desk, r),
            Cell::Filter => filter(ui, ctx, k, r),
            Cell::Envelope => envelope(ui, ctx, k, r),
            Cell::Motion => motion(ui, ctx, k, r),
            Cell::Chorus => chorus(ui, ctx, k, desk, r),
            Cell::Reverb => reverb(ui, ctx, k, desk, r),
            Cell::Output => output(ui, ctx, k, desk, r),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ stage

/// Where the shapes of a tone stand, and the size of the largest.
fn places(area: Rect, half: usize, whole: bool) -> ([Pos2; 2], f32) {
    if whole {
        let at = |x: f32, y: f32| area.min + vec2(x * area.width(), y * area.height());
        return ([at(0.35, 0.36), at(0.65, 0.66)], (0.24 * area.width()).min(0.25 * area.height()));
    }
    let w = 0.5 * area.width();
    let lean = if half == 0 { 1.0 } else { -1.0 };
    let x = area.left() + (half as f32 + 0.5) * w;
    ([pos2(x - 0.08 * lean * w, area.top() + 0.3 * area.height()), pos2(x + 0.06 * lean * w, area.top() + 0.71 * area.height())], (0.4 * w).min(0.2 * area.height()))
}

fn stage(ui: &Ui, ctx: &Ctx, k: Look, desk: &mut Desk, r: Rect) {
    let b = desk.patch.clone();
    let whole = matches!(b.0[PATCH + t::KEY_MODE], 0 | 4);
    let mode = crate::dsp::patch::KEY_MODES[b.0[PATCH + t::KEY_MODE] as usize % 9];
    let inner = card(ui, k, r, "Composition", mode, false);
    let pt = ui.painter();
    let foot = 40.0 * k.s;
    let field = Rect::from_min_max(inner.min, pos2(inner.right(), inner.bottom() - foot));
    let side = 24.0 * k.s;
    let area = Rect::from_min_max(pos2(field.left() + side, field.top()), pos2(field.right() - if whole { 0.0 } else { side }, field.bottom()));
    grid(pt, area, 36.0 * k.s);
    let tones = plain(ctx, P::Balance);
    let halves = if whole { 1 } else { 2 };
    let share = area.width() / halves as f32;
    let mut figures = Vec::new();
    for half in 0..halves {
        let bal = -plain(ctx, if half == 0 { P::Upper } else { P::Lower });
        let (at, base) = places(area, half, whole);
        for i in 0..2 {
            let g = weight(&b, half, i, bal, tones);
            // a silent partial is still there to be taken hold of
            figures.push((half, i, at[i], g, base * (0.36 + 0.7 * g.powf(0.7))));
        }
    }
    // the loudest lies on top
    let mut order: Vec<usize> = (0..figures.len()).collect();
    order.sort_by(|a, b| figures[*a].3.total_cmp(&figures[*b].3));
    for n in order {
        let (half, i, at, g, radius) = figures[n];
        let loud = desk.level[half];
        let lfo = load_f32(&ctx.params().ui.lfo[3 * half + 1 + i]);
        let turn = 0.05 * lfo * loud + 0.02 * (half as f32 - 0.5);
        if i == 1 && has_ring(&b, half) {
            // multiplied by the first one: a ring around it
            for (q, a) in [(1.17, 0.9), (1.27, 0.45)] {
                form_line(pt, Form::Circle, at, q * radius, 0.0, 1.4, fade(ICE, a));
            }
        }
        figure(ui, desk, half, i, at, radius, turn, loud * g, if g > 0.0 { 0.96 } else { 0.25 });
        if i == 0 && desk.flash[half] > 0.0 {
            // a key has just gone down
            let q = desk.flash[half];
            sparkle(pt, at + Vec2::angled(-0.7) * 0.98 * radius, 0.42 * radius * q.sqrt(), fade(INK, q.min(0.5) * 2.0));
        }
        let resp = ui.interact(Rect::from_center_size(at, Vec2::splat(1.7 * radius)), ui.id().with(("figure", half, i)), Sense::click());
        let name = wave_name(&b, half, i);
        // names stand outside: above the upper shapes, below the lower ones
        let (y, al) = if i == 0 { (at.y - 1.3 * radius - 5.0 * k.s, Align2::CENTER_BOTTOM) } else { (at.y + 1.3 * radius + 5.0 * k.s, Align2::CENTER_TOP) };
        let room = 0.92 * share;
        text(
            pt,
            k,
            pos2(at.x, y.clamp(field.top() + 15.0 * k.s, field.bottom() - 15.0 * k.s)),
            al,
            name,
            fit(pt, name, k.light(13.0), room),
            if resp.hovered() { INK } else { DIM },
            room,
        );
        if resp.hovered() {
            form_line(pt, form_of(&b, half, i), at, radius + 4.0 * k.s, turn, 1.4, ICE);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            desk.focus = half * 3 + i;
            desk.page = Page::Edit;
        }
    }
    // the frame around them: how much of the upper, how much of the lower shape
    for half in 0..halves {
        let id = if half == 0 { P::Upper } else { P::Lower };
        let x = if half == 0 { field.left() + 0.28 * side } else { field.right() - 0.28 * side };
        let (top, low) = (pos2(x, lerp(field.top(), field.bottom(), 0.1)), pos2(x, lerp(field.top(), field.bottom(), 0.9)));
        let u = ctx.get_param(id);
        let resp = ui.interact(Rect::from_center_size(top.lerp(low, 0.5), vec2(side.max(22.0), low.y - top.y + 16.0)), ui.id().with(("partials", half)), Sense::click_and_drag());
        glowing_line(pt, &curve(24, |q| low.lerp(top, q)), 2.0, &[(0.0, LINE), (u, SKY), (1.0, LINE)]);
        drag(ui, ctx, &resp, None, Some(id), vec2(1.0, low.y - top.y));
        dot(pt, low.lerp(top, u), 5.5 * k.s, resp.hovered() || resp.dragged());
    }
    // and how much of each tone
    let y = inner.bottom() - 0.4 * foot;
    if whole {
        text(pt, k, pos2(area.center().x, y), Align2::CENTER_CENTER, &b.tone_name(0), k.medium(15.0), INK, inner.width());
        return;
    }
    let side = (0.27 * inner.width()).min(130.0 * k.s);
    for (half, x, al) in [(0, inner.left() + 2.0, Align2::LEFT_CENTER), (1, inner.right() - 2.0, Align2::RIGHT_CENTER)] {
        let name = b.tone_name(half);
        text(pt, k, pos2(x, y), al, &name, fit(pt, &name, k.medium(15.0), side), INK, side);
    }
    let (a, z) = (pos2(inner.left() + side + 6.0, y), pos2(inner.right() - side - 6.0, y));
    let resp = ui.interact(Rect::from_min_max(pos2(a.x - 8.0, y - 0.4 * foot), pos2(z.x + 8.0, y + 0.4 * foot)), ui.id().with("tones"), Sense::click_and_drag());
    // the hand goes towards the tone it wants more of
    let u = 1.0 - ctx.get_param(P::Balance);
    glowing_line(pt, &curve(24, |q| a.lerp(z, q)), 2.0, &[(0.0, LINE), (u, SKY), (1.0, LINE)]);
    drag(ui, ctx, &resp, Some(P::Balance), None, vec2(-(z.x - a.x), 1.0));
    dot(pt, a.lerp(z, u), 5.5 * k.s, resp.hovered() || resp.dragged());
}

// ------------------------------------------------------------------------------------------------------------------ plates

/// "+12", or nothing in the middle.
fn off_centre(ctx: &Ctx, id: P) -> String {
    let v = plain(ctx, id);
    if v == 0 { "0".into() } else { format!("{v:+}") }
}

fn plate(ui: &Ui, ctx: &Ctx, k: Look, r: Rect, name: &str, x: Option<P>, y: Option<P>, value: &str, full: Vec2) -> (Rect, bool) {
    let resp = ui.interact(r, ui.id().with(("plate", name)), Sense::click_and_drag());
    drag(ui, ctx, &resp, x, y, full);
    let hot = resp.hovered() || resp.dragged();
    (card(ui, k, r, name, value, hot), hot)
}

fn filter(ui: &Ui, ctx: &Ctx, k: Look, r: Rect) {
    let value = format!("{}  ·  {}", off_centre(ctx, P::Cutoff), off_centre(ctx, P::Resonance));
    let (f, hot) = plate(ui, ctx, k, r, "Filter", Some(P::Resonance), Some(P::Cutoff), &value, vec2(1.2 * r.width(), 1.2 * r.height()));
    let (cut, res) = (ctx.get_param(P::Cutoff), ctx.get_param(P::Resonance));
    let pt = ui.painter_at(r);
    // a planet that rises with the cutoff and burns with the resonance
    let rad = (0.95 * f.height()).max(0.62 * f.width());
    let top = lerp(r.bottom() - 0.1 * f.height(), f.top() + 0.12 * f.height(), cut);
    let c = pos2(f.center().x, top + rad);
    let arc = (0.5, 1.0);
    rings(&pt, c, &[(0.0, fade(NAVY, 0.9)), (0.7 * rad, fade(DEEP, 0.5)), (rad, fade(BLUE, 0.2))], arc);
    for i in 1..=5 {
        let q = 1.0 - 0.13 * i as f32;
        rim(&pt, c, q * rad, (0.1 + 0.5 * res) * q * q * q, arc);
    }
    rim(&pt, c, rad, 0.5 + 0.5 * res, arc);
    let a = -0.5 * PI + (0.42 * f.width() / rad).min(0.9).asin() * (2.0 * res - 1.0);
    dot(&pt, c + Vec2::angled(a) * rad, 5.5 * k.s, hot);
    round_off(&pt, r, 18.0 * k.s);
}

fn envelope(ui: &Ui, ctx: &Ctx, k: Look, r: Rect) {
    let value = format!("{}  ·  {}", off_centre(ctx, P::Attack), off_centre(ctx, P::Release));
    let hot_card = ui.rect_contains_pointer(r);
    let f = card(ui, k, r, if r.width() > 170.0 * k.s { "Attack  ·  Release" } else { "Envelope" }, &value, hot_card);
    let pt = ui.painter_at(r.shrink(1.0));
    let f = f.shrink2(vec2(2.0, 4.0 * k.s));
    grid(&pt, f, 22.0 * k.s);
    let shape = |a: f32, z: f32| {
        let (top, fall) = (lerp(0.06, 0.46, a), lerp(0.08, 0.44, z));
        curve(72, move |u| {
            let s = |v: f32| 0.5 - 0.5 * (PI * v.clamp(0.0, 1.0)).cos();
            let y = if u < 0.55 { s(u / top) } else { 1.0 - s((u - 0.55) / fall) };
            pos2(lerp(f.left(), f.right(), u), lerp(f.bottom() - 3.0, f.top() + 5.0, y))
        })
    };
    let (a, z) = (ctx.get_param(P::Attack), ctx.get_param(P::Release));
    // the family it belongs to
    for i in 0..6 {
        let q = i as f32 / 5.0;
        line(&pt, shape(q, q), 1.0, fade(BLUE, 0.22));
    }
    glowing_line(&pt, &shape(a, z), 2.2 * k.s.max(0.8), &[(0.0, DEEP), (0.35, SKY), (0.55, ICE), (1.0, DEEP)]);
    let ends = [
        (P::Attack, pos2(lerp(f.left(), f.right(), lerp(0.06, 0.46, a)), f.top() + 5.0)),
        (P::Release, pos2(lerp(f.left(), f.right(), 0.55 + lerp(0.08, 0.44, z)), f.bottom() - 3.0)),
    ];
    let mid = f.center().x + 0.03 * f.width();
    for (i, (id, at)) in ends.into_iter().enumerate() {
        let side = if i == 0 { Rect::from_min_max(r.min, pos2(mid, r.bottom())) } else { Rect::from_min_max(pos2(mid, r.top()), r.max) };
        let resp = ui.interact(side, ui.id().with(("ends", i)), Sense::click_and_drag());
        drag(ui, ctx, &resp, Some(id), None, vec2(0.7 * r.width(), 1.0));
        dot(&pt, at, 5.5 * k.s, resp.hovered() || resp.dragged());
    }
}

fn motion(ui: &Ui, ctx: &Ctx, k: Look, r: Rect) {
    let value = format!("{}  ·  {}", off_centre(ctx, P::Vibrato), off_centre(ctx, P::Speed));
    let name = if r.width() > 170.0 * k.s { "Vibrato  ·  Speed" } else { "Vibrato" };
    let (f, hot) = plate(ui, ctx, k, r, name, Some(P::Speed), Some(P::Vibrato), &value, vec2(1.2 * r.width(), 1.2 * r.height()));
    let (deep, fast) = (ctx.get_param(P::Vibrato), ctx.get_param(P::Speed));
    let pt = ui.painter_at(r.shrink(1.0));
    let turns = lerp(1.0, 6.0, fast * fast);
    let tall = 0.44 * f.height() * lerp(0.08, 1.0, deep);
    let at = |u: f32, lag: f32| pos2(lerp(f.left(), f.right(), u), f.center().y - tall * (TAU * (turns * (u - 0.5) + 0.25) + lag).cos() * (PI * u).sin().powf(0.4));
    for i in 1..=4 {
        line(&pt, curve(96, |u| at(u, 0.34 * i as f32)), 1.0, fade(BLUE, 0.34 - 0.07 * i as f32));
    }
    glowing_line(&pt, &curve(110, |u| at(u, 0.0)), 2.2 * k.s.max(0.8), &[(0.0, DEEP), (0.5, ICE), (1.0, DEEP)]);
    dot(&pt, at(0.5, 0.0), 5.5 * k.s, hot);
}

fn chorus(ui: &Ui, ctx: &Ctx, k: Look, desk: &Desk, r: Rect) {
    let kind = crate::dsp::patch::CHORUSES[desk.patch.0[COMMON[0] + c::CHORUS] as usize % 8];
    let value = format!("{kind}  {}", off_centre(ctx, P::Chorus));
    let (f, hot) = plate(ui, ctx, k, r, "Chorus", Some(P::Chorus), None, &value, vec2(1.1 * r.width(), 1.0));
    let v = ctx.get_param(P::Chorus);
    let own = desk.patch.0[COMMON[0] + c::CHORUS_BALANCE] as f32 / 100.0;
    let much = (own + v - 0.5).clamp(0.0, 1.0);
    let pt = ui.painter_at(r.shrink(1.0));
    let rad = (0.4 * f.height()).min(0.29 * f.width());
    let apart = 0.95 * rad * much;
    let cc = f.center();
    // one voice becomes several
    for i in (1..=3).rev() {
        let d = apart * i as f32 / 3.0 * 1.5;
        for s in [-1.0f32, 1.0] {
            form_line(&pt, Form::Circle, cc + vec2(s * d, 0.0), rad, 0.0, 1.2, fade(SKY, 0.75 - 0.18 * i as f32));
        }
    }
    form(&pt, Form::Circle, cc - vec2(0.5 * apart, 0.0), 0.94 * rad, 0.0, vec2(-1.0, -0.3), &[(0.0, NAVY), (0.6, BLUE), (1.0, SKY)], 0.85);
    form(&pt, Form::Circle, cc + vec2(0.5 * apart, 0.0), 0.94 * rad, 0.0, vec2(1.0, 0.3), &[(0.0, DEEP), (0.6, SKY), (1.0, ICE)], 0.55);
    rail(&pt, k, f, v, hot);
}

/// The line under a plate with one value.
fn rail(pt: &egui::Painter, k: Look, f: Rect, v: f32, hot: bool) {
    let y = f.bottom() - 1.0;
    let (a, z) = (pos2(f.left(), y), pos2(f.right(), y));
    pt.line_segment([a, z], egui::Stroke::new(1.5_f32, LINE));
    let (mid, at) = (a.lerp(z, 0.5), a.lerp(z, v));
    if (v - 0.5).abs() > 0.004 {
        pt.line_segment([mid, at], egui::Stroke::new(2.0_f32, SKY));
    }
    dot(pt, at, 4.5 * k.s, hot);
}

fn reverb(ui: &Ui, ctx: &Ctx, k: Look, desk: &Desk, r: Rect) {
    let kind = crate::dsp::reverb::NAMES[desk.patch.0[PATCH + t::REVERB] as usize % 32];
    let value = format!("{kind}  {}", off_centre(ctx, P::Reverb));
    let (f, hot) = plate(ui, ctx, k, r, "Reverb", Some(P::Reverb), None, &value, vec2(1.1 * r.width(), 1.0));
    let v = ctx.get_param(P::Reverb);
    let own = desk.patch.0[PATCH + t::REVERB_BALANCE] as f32 / 100.0;
    let much = (own + v - 0.5).clamp(0.0, 1.0);
    let pt = ui.painter_at(r);
    let cc = f.center() - vec2(0.0, 2.0 * k.s);
    let most = (0.62 * f.height()).max(0.3 * f.width());
    let loud = desk.level[0].max(desk.level[1]);
    for i in 0..5 {
        let q = i as f32 / 4.0;
        rim(&pt, cc, most * lerp(0.2, 1.0, q), much * (1.0 - 0.72 * q) * (0.75 + 0.25 * loud), (0.0, 1.0));
    }
    form(&pt, Form::Circle, cc, 0.13 * most, 0.0, vec2(-0.7, -0.7), &[(0.0, BLUE), (1.0, INK)], 1.0);
    round_off(&pt, r, 18.0 * k.s);
    rail(&pt, k, f, v, hot);
}

fn output(ui: &Ui, ctx: &Ctx, k: Look, desk: &mut Desk, r: Rect) {
    let voices = desk.voices[0] + desk.voices[1];
    let said = if voices > 0 { format!("{voices} voices") } else { String::new() };
    let f = card(ui, k, r, "Output", &said, false);
    let pt = ui.painter();
    let gap = 5.0 * k.s;
    // two rows of small things at the bottom, the volume takes what is left
    let ch = (0.15 * f.height()).clamp(16.0, 27.0 * k.s);
    let meters = 16.0 * k.s;
    let v = Rect::from_min_max(f.min, pos2(f.right(), f.bottom() - 2.0 * ch - 2.0 * gap - meters));
    let v = v.with_max_y(v.bottom().min(v.top() + 0.5 * v.width()));
    let resp = ui.interact(v, ui.id().with("volume"), Sense::click_and_drag());
    drag(ui, ctx, &resp, Some(P::Volume), None, vec2(v.width(), 1.0));
    let u = ctx.get_param(P::Volume);
    pt.rect_filled(v, 0.5 * v.height(), RAISED);
    // as full as it is loud
    pill(pt, Rect::from_min_max(v.min, pos2(lerp(v.left() + v.height(), v.right(), u), v.bottom())), &PILL, if resp.hovered() || resp.dragged() { 1.0 } else { 0.92 });
    let label = ctx.format_param(P::Volume);
    let size = (0.36 * v.height() / k.s).clamp(13.0, 24.0);
    let room = v.width() - 0.7 * v.height();
    text(pt, k, v.left_center() + vec2(0.36 * v.height(), 0.0), Align2::LEFT_CENTER, &label, fit(pt, &label, k.medium(size), room), INK, room);
    // two hair lines for what comes out
    let foot = f.bottom() - 2.0 * ch - gap;
    let y = lerp(v.bottom(), foot, 0.5);
    for (i, peak) in desk.meter.iter().enumerate() {
        let q = ((20.0 * peak.max(1e-5).log10() + 54.0) / 60.0).clamp(0.0, 1.0);
        let yy = y + (i as f32 - 0.5) * 5.0 * k.s;
        let (a, z) = (pos2(f.left() + 4.0, yy), pos2(f.right() - 4.0, yy));
        pt.line_segment([a, z], egui::Stroke::new(2.0_f32, LINE));
        if q > 0.0 {
            glowing_line(pt, &curve(20, |w| a.lerp(z, w * q)), 2.0, &[(0.0, DEEP), (0.8, SKY), (1.0, if *peak > 1.0 { SIGNAL } else { ICE })]);
        }
    }
    let w = (f.width() - 2.0 * gap) / 3.0;
    for (i, (name, id, hint)) in [
        ("Porta", P::Glide, "Portamento: one pitch slides to the next"),
        ("Chase", P::Chase, "The other tone answers"),
        ("Grain", P::Grain, "The word length of the time: a breath of noise around quiet notes"),
    ]
    .into_iter()
    .enumerate()
    {
        let b = Rect::from_min_size(pos2(f.left() + i as f32 * (w + gap), foot), vec2(w, ch));
        if chip(ui, k, b, name, is_on(ctx, id), ("switch", i)).on_hover_text(hint).clicked() {
            ctx.automate(id, if is_on(ctx, id) { 0.0 } else { 1.0 });
        }
    }
    let y = foot + ch + gap;
    let now = (ctx.get_param(P::Voices) * 2.0).round() as usize;
    let seg = Rect::from_min_size(pos2(f.left(), y), vec2(2.0 * w + gap, ch));
    pt.rect_filled(seg, 0.5 * ch, RAISED);
    let vw = seg.width() / 3.0;
    for (i, name) in ["16", "32", "64"].into_iter().enumerate() {
        let b = Rect::from_min_size(seg.min + vec2(i as f32 * vw, 0.0), vec2(vw, ch));
        if chip(ui, k, b, name, now == i, ("voices", i)).on_hover_text("Voices").clicked() {
            ctx.automate(P::Voices, i as f64 / 2.0);
        }
    }
    let tune = Rect::from_min_max(pos2(seg.right() + gap, y), pos2(f.right(), y + ch));
    let resp = ui.interact(tune, ui.id().with("tune"), Sense::click_and_drag());
    drag(ui, ctx, &resp, Some(P::Tune), None, vec2(220.0 * k.s, 1.0));
    let cents = ctx.format_param(P::Tune);
    let hot = resp.hovered() || resp.dragged();
    let pt = ui.painter();
    pt.rect_filled(tune, 0.5 * ch, if hot { LINE } else { RAISED });
    let room = tune.width() - 6.0;
    text(pt, k, tune.center(), Align2::CENTER_CENTER, &cents, fit(pt, &cents, k.medium(13.0), room), if hot { INK } else { DIM }, room);
    resp.on_hover_text("Tuning");
}
