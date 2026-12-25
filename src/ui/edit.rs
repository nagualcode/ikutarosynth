//! The page with everything on it: every value of every partial, of the two tones and of the patch.

use super::hold::{card, value};
use super::paint::*;
use super::play::{figure, from_memory, has_ring, portrait, wave_name, write};
use super::{Ctx, Desk};
use crate::dsp::patch::{COMMON, COMMON_FIELDS, Field, PARTIAL, PARTIAL_FIELDS, PATCH, PATCH_FIELDS, c, p, t};
use crate::params::load_f32;
use egui::{Align2, Color32, CursorIcon, Rect, Sense, Ui, Vec2, pos2, vec2};

/// Something on a plate.
enum Item {
    Value(usize),
    /// An envelope: times, levels, and whether it swings both ways.
    Curve {
        times: &'static [usize],
        levels: &'static [usize],
        both: bool,
        start: Option<usize>,
    },
    /// Something to look at.
    Sight(Sight),
    /// The next value begins a row.
    Row,
}
use Item::{Curve, Row, Sight as See, Value};

#[derive(Clone, Copy)]
enum Sight {
    Wave,
    Structure,
    Lfos(&'static [usize]),
    Keys,
    Space,
    Hands,
}

struct Plate {
    name: &'static str,
    items: &'static [Item],
}

const TVF_ENV: Item =
    Curve { times: &[p::TVF_T1, p::TVF_T2, p::TVF_T3, p::TVF_T4, p::TVF_T5], levels: &[p::TVF_L1, p::TVF_L2, p::TVF_L3, p::TVF_SUS, p::TVF_END], both: false, start: None };
const TVA_ENV: Item =
    Curve { times: &[p::TVA_T1, p::TVA_T2, p::TVA_T3, p::TVA_T4, p::TVA_T5], levels: &[p::TVA_L1, p::TVA_L2, p::TVA_L3, p::TVA_SUS, p::TVA_END], both: false, start: None };
const PITCH_ENV: Item =
    Curve { times: &[c::PENV_T1, c::PENV_T2, c::PENV_T3, c::PENV_T4], levels: &[c::PENV_L1, c::PENV_L2, c::PENV_SUS, c::PENV_END], both: true, start: Some(c::PENV_L0) };

const DRAWN: Plate = Plate {
    name: "Wave",
    items: &[
        Value(p::WAVE),
        Value(p::COARSE),
        Value(p::FINE),
        Value(p::KEYFOLLOW),
        Value(p::PW),
        Value(p::PW_VELO),
        Value(p::PW_LFO),
        Value(p::PW_DEPTH),
        Value(p::PW_AFTER),
        Value(p::LFO_MODE_),
        Value(p::PENV_MODE),
        Value(p::BEND_MODE),
        See(Sight::Wave),
    ],
};
const REMEMBERED: Plate = Plate {
    name: "Wave",
    items: &[Value(p::PCM), Value(p::COARSE), Value(p::FINE), Value(p::KEYFOLLOW), Value(p::LFO_MODE_), Value(p::PENV_MODE), Value(p::BEND_MODE), See(Sight::Wave)],
};
const FILTER: Plate = Plate {
    name: "Filter",
    items: &[
        Value(p::CUTOFF),
        Value(p::RESONANCE),
        Value(p::TVF_KEYFOLLOW),
        Value(p::TVF_DEPTH),
        Value(p::TVF_VELO),
        Value(p::TVF_LFO),
        Value(p::TVF_LFO_DEPTH),
        Value(p::TVF_AFTER),
        Value(p::TVF_BIAS_POINT),
        Value(p::TVF_BIAS),
        Value(p::TVF_DEPTH_KEY),
        Value(p::TVF_TIME_KEY),
        TVF_ENV,
    ],
};
const AMPLIFIER: Plate = Plate {
    name: "Amplifier",
    items: &[
        Value(p::LEVEL),
        Value(p::TVA_VELO),
        Value(p::TVA_VELO_TIME),
        Value(p::TVA_TIME_KEY),
        Value(p::TVA_LFO),
        Value(p::TVA_LFO_DEPTH),
        Value(p::TVA_AFTER),
        Value(p::TVA_BIAS_POINT),
        Value(p::TVA_BIAS),
        TVA_ENV,
    ],
};
const TONE: [Plate; 4] = [
    Plate {
        name: "Structure",
        items: &[
            Value(c::STRUCTURE),
            Value(c::BALANCE),
            Row,
            Value(c::CHORUS),
            Value(c::CHORUS_RATE),
            Value(c::CHORUS_DEPTH),
            Value(c::CHORUS_BALANCE),
            Row,
            Value(c::LOW_FREQ),
            Value(c::LOW_GAIN),
            Value(c::HIGH_FREQ),
            Value(c::HIGH_Q),
            Value(c::HIGH_GAIN),
            See(Sight::Structure),
        ],
    },
    Plate {
        name: "LFO 1  ·  Vibrato",
        items: &[
            Value(c::LFO1_WAVE),
            Value(c::LFO1_RATE),
            Value(c::LFO1_DELAY),
            Value(c::LFO1_SYNC),
            Value(c::VIBRATO),
            Value(c::VIB_LEVER),
            Value(c::VIB_AFTER),
            See(Sight::Lfos(&[0])),
        ],
    },
    Plate {
        name: "LFO 2  ·  LFO 3",
        items: &[
            Value(c::LFO2_WAVE),
            Value(c::LFO2_RATE),
            Value(c::LFO2_DELAY),
            Value(c::LFO2_SYNC),
            Row,
            Value(c::LFO3_WAVE),
            Value(c::LFO3_RATE),
            Value(c::LFO3_DELAY),
            Value(c::LFO3_SYNC),
            See(Sight::Lfos(&[1, 2])),
        ],
    },
    Plate { name: "Pitch envelope", items: &[Value(c::PENV_VELO), Value(c::PENV_TIME_KEY), PITCH_ENV] },
];
const PATCH_PLATES: [Plate; 3] = [
    Plate {
        name: "Keys",
        items: &[
            Value(t::KEY_MODE),
            Value(t::SPLIT),
            Value(t::BALANCE),
            Value(t::SHIFT_UPPER),
            Value(t::SHIFT_LOWER),
            Value(t::FINE_UPPER),
            Value(t::FINE_LOWER),
            Value(t::HOLD_MODE),
            See(Sight::Keys),
        ],
    },
    Plate { name: "Space", items: &[Value(t::REVERB), Value(t::REVERB_BALANCE), Value(t::OUTPUT), Value(t::VOLUME), See(Sight::Space)] },
    Plate {
        name: "Hands",
        items: &[
            Value(t::BEND_RANGE),
            Value(t::AFTER_BEND),
            Value(t::PORTA_TIME),
            Value(t::PORTA_MODE),
            Value(t::CHASE_MODE),
            Value(t::CHASE_LEVEL),
            Value(t::CHASE_TIME),
            See(Sight::Hands),
        ],
    },
];

fn field(list: &'static [Field], at: usize) -> &'static Field {
    list.iter().find(|f| f.at == at).expect("every value has a name")
}

/// Points between one row of values and the next.
fn row(k: Look) -> f32 {
    (50.0 * k.s).max(40.0)
}

fn head(k: Look) -> f32 {
    44.0 * k.s
}

fn across(w: f32, k: Look) -> usize {
    ((w - 20.0 * k.s) / (94.0 * k.s).max(76.0)).floor().clamp(2.0, 6.0) as usize
}

impl Plate {
    /// The rows its values take.
    fn rows(&self, across: usize) -> usize {
        let mut n = 0usize;
        for i in self.items {
            match i {
                Value(_) => n += 1,
                Row => n = n.next_multiple_of(across),
                _ => {}
            }
        }
        n.div_ceil(across)
    }

    /// How high it has to be, and how high it would like to be.
    fn heights(&self, w: f32, k: Look) -> (f32, f32) {
        let values = head(k) + self.rows(across(w, k)) as f32 * row(k) + 10.0 * k.s;
        let (least, best) = match self.items.last() {
            Some(Curve { .. }) => ((118.0 * k.s).max(96.0), 0.62 * w),
            Some(See(_)) => ((64.0 * k.s).max(48.0), 0.5 * w),
            _ => (0.0, 0.0),
        };
        (values + least, values + best.max(least))
    }
}

/// Which column each plate goes to, how far down, and how high it is.
fn arrange(plates: &[&Plate], r: Rect, gap: f32, k: Look) -> Vec<Rect> {
    let least = (222.0 * k.s).max(196.0);
    let most = ((r.width() + gap) / (least + gap)).floor().clamp(1.0, plates.len() as f32) as usize;
    let mut out = Vec::new();
    for cols in 1..=most {
        let w = (r.width() - gap * (cols - 1) as f32) / cols as f32;
        // each plate goes to the shortest column so far
        let mut tall = vec![0.0f32; cols];
        let mut place = Vec::new();
        for pl in plates {
            let i = (0..cols).min_by(|a, b| tall[*a].total_cmp(&tall[*b])).unwrap_or(0);
            place.push(i);
            tall[i] += pl.heights(w, k).0 + gap;
        }
        let fits = tall.iter().all(|t| t - gap <= r.height());
        if !fits && cols < most {
            continue;
        }
        // what a column has left goes to its pictures
        let mut y = vec![0.0f32; cols];
        for (n, pl) in plates.iter().enumerate() {
            let i = place[n];
            let others = place.iter().filter(|c| **c == i).count() as f32;
            let left = (r.height() - (tall[i] - gap)).max(0.0) / others;
            let h = pl.heights(w, k).0 + left;
            out.push(Rect::from_min_size(pos2(i as f32 * (w + gap), y[i]), vec2(w, h)));
            y[i] += h + gap;
        }
        break;
    }
    out
}

/// The seven things one can look at: two partials and their tone, twice, and the patch.
pub fn page(ui: &mut Ui, ctx: &Ctx, k: Look, desk: &mut Desk, body: Rect) {
    let gap = 10.0 * k.s;
    let bar = (62.0 * k.s).max(46.0);
    selector(ui, k, desk, Rect::from_min_size(body.min, vec2(body.width(), bar)));
    let r = Rect::from_min_max(pos2(body.left(), body.top() + bar + gap), body.max);
    let (half, i) = (desk.focus / 3, desk.focus % 3);
    let (plates, list, base): (Vec<&Plate>, &'static [Field], usize) = match desk.focus {
        6 => (PATCH_PLATES.iter().collect(), &PATCH_FIELDS, PATCH),
        _ if i == 2 => (TONE.iter().collect(), &COMMON_FIELDS, COMMON[half]),
        _ if from_memory(&desk.patch, half, i) => (vec![&REMEMBERED, &AMPLIFIER], &PARTIAL_FIELDS, PARTIAL[half][i]),
        _ => (vec![&DRAWN, &FILTER, &AMPLIFIER], &PARTIAL_FIELDS, PARTIAL[half][i]),
    };
    let places = arrange(&plates, r, gap, k);
    let content = places.iter().map(|p| p.bottom()).fold(0.0, f32::max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        ui.set_clip_rect(r);
        egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("edit", desk.focus)).show(ui, |ui| {
            let (space, _) = ui.allocate_exact_size(vec2(r.width(), content.max(r.height() - 1.0)), Sense::hover());
            let k = Look { safe: space.expand(4000.0), ..k };
            for (pl, at) in plates.iter().zip(&places) {
                plate(ui, ctx, k, desk, at.translate(space.min.to_vec2()), pl, list, base);
            }
        });
    });
}

fn plate(ui: &Ui, ctx: &Ctx, k: Look, desk: &mut Desk, r: Rect, pl: &Plate, list: &'static [Field], base: usize) {
    let hot = ui.rect_contains_pointer(r);
    let inner = card(ui, k, r, pl.name, "", hot);
    let inner = Rect::from_min_max(pos2(inner.left() - 6.0 * k.s, r.top() + head(k) - 8.0 * k.s), inner.max + vec2(6.0 * k.s, 0.0));
    let across = across(r.width(), k);
    let w = inner.width() / across as f32;
    let row = row(k);
    let rest = Rect::from_min_max(pos2(inner.left() + 7.0 * k.s, inner.top() + pl.rows(across) as f32 * row + 10.0 * k.s), pos2(inner.right() - 7.0 * k.s, inner.bottom()));
    let mut n = 0;
    for item in pl.items {
        match item {
            Value(at) => {
                let f = field(list, *at);
                let b = Rect::from_min_size(inner.min + vec2((n % across) as f32 * w, (n / across) as f32 * row), vec2(w, row)).shrink(1.0);
                let place = base + at;
                if let Some(v) = value(ui, k, b, f, desk.patch.0[place], desk.home.0[place], ("value", place)) {
                    desk.set(place, v);
                }
                n += 1;
            }
            Curve { times, levels, both, start } => curve_editor(ui, k, desk, rest, list, base, times, levels, *both, *start),
            See(what) => sight(ui, ctx, k, desk, rest, *what),
            Row => n = n.next_multiple_of(across),
        }
    }
}

/// The pictures under the values: what they make, not another place to turn them.
fn sight(ui: &Ui, ctx: &Ctx, k: Look, desk: &Desk, r: Rect, what: Sight) {
    if r.height() < 24.0 || r.width() < 24.0 {
        return;
    }
    let pt = ui.painter();
    let (half, i) = ((desk.focus / 3).min(1), desk.focus % 3);
    let b = &desk.patch;
    // no picture is higher than it is wide
    let f = Rect::from_center_size(r.center(), vec2(r.width(), r.height().min(0.8 * r.width())));
    let ink = |t: f32| if t < 0.5 { mix(DEEP, SKY, 2.0 * t) } else { mix(SKY, ICE, 2.0 * t - 1.0) };
    let wide = 2.0 * k.s.max(0.8);
    match what {
        Sight::Wave => {
            grid(pt, f, 24.0 * k.s);
            pt.line_segment([f.left_center(), f.right_center()], egui::Stroke::new(1.0_f32, FAINT));
            write(pt, &portrait(b, half, i, desk.cutoff, desk.resonance, 3), f.shrink2(vec2(2.0, 0.1 * f.height())), wide, ink);
        }
        Sight::Structure => {
            let g = &b.0[COMMON[half]..COMMON[half] + 64];
            let share = f32::from(g[c::BALANCE].min(100)) / 100.0;
            let rad = (0.36 * f.height()).min(0.17 * f.width());
            let at = [f.center() - vec2(0.27 * f.width(), 0.0), f.center() + vec2(0.27 * f.width(), 0.0)];
            line(pt, vec![at[0], at[1]], 1.4, fade(INK, 0.5));
            if has_ring(b, half) {
                for (q, a) in [(1.2, 0.9), (1.34, 0.45)] {
                    form_line(pt, Form::Circle, at[1], q * rad, 0.0, 1.4, fade(ICE, a));
                }
            }
            for i in 0..2 {
                let on = g[c::SOUNDING] >> i & 1 == 1;
                let size = rad * (0.66 + 0.34 * if i == 0 { 1.0 - share } else { share });
                figure(ui, desk, half, i, at[i], size, 0.0, 0.0, if on { 1.0 } else { 0.25 });
            }
            let (a, z) = (at[0] + vec2(1.35 * rad, 0.0), at[1] - vec2(1.35 * rad, 0.0));
            dot(pt, a.lerp(z, 1.0 - share), 4.0 * k.s, false);
        }
        Sight::Lfos(which) => {
            let g = &b.0[COMMON[half]..COMMON[half] + 64];
            let gap = 8.0 * k.s;
            let h = (f.height() - gap * (which.len() - 1) as f32) / which.len() as f32;
            for (n, l) in which.iter().enumerate() {
                let f = Rect::from_min_size(f.min + vec2(0.0, n as f32 * (h + gap)), vec2(f.width(), h));
                grid(pt, f, 24.0 * k.s);
                let at = c::LFO1_WAVE + 4 * l;
                let (wave, rate, delay) = (g[at], g[at + 1], g[at + 2]);
                let turns = lerp(1.0, 14.0, (f32::from(rate) / 100.0).powi(2));
                // what the delay holds back
                let from = 0.6 * f32::from(delay) / 100.0;
                let y = |u: f32| {
                    let p = 1.0 - (u * turns).fract();
                    let v = match wave {
                        0 => 1.0 - 4.0 * (0.5 - (p - 0.5).abs()),
                        1 => 2.0 * p - 1.0,
                        2 => 2.0 * f32::from(u8::from(p >= 0.5)) - 1.0,
                        _ => {
                            let n = (2.0 * u * turns) as u32;
                            (n.wrapping_mul(2_654_435_761).rotate_left(11).wrapping_mul(1_664_525) >> 16) as f32 / 32768.0 - 1.0
                        }
                    };
                    v * ((u - from) / (0.5 * from + 1e-3)).clamp(0.0, 1.0)
                };
                let pts = curve(260, |u| pos2(lerp(f.left() + 2.0, f.right() - 2.0, u), f.center().y - 0.42 * f.height() * y(u)));
                glowing_line(pt, &pts, wide, &[(0.0, DEEP), (0.5, SKY), (1.0, ICE)]);
                // where it is now
                let now = 2.0 * load_f32(&ctx.params().ui.lfo[3 * half + l]);
                if desk.level[half] > 0.0 {
                    dot(pt, pos2(f.right() - 2.0, f.center().y - 0.42 * f.height() * now), 4.6 * k.s, false);
                }
            }
        }
        Sight::Keys => {
            let g = &b.0[PATCH..];
            let split = f32::from(g[t::SPLIT]) / 60.0;
            let (h, gap) = ((0.24 * f.height()).min(44.0 * k.s), 7.0 * k.s);
            let cy = f.center().y;
            let bar = |y: f32, a: f32, z: f32, light: &[(f32, Color32)]| {
                pill(pt, Rect::from_min_max(pos2(lerp(f.left(), f.right(), a), y), pos2(lerp(f.left(), f.right(), z), y + h)), light, 1.0)
            };
            let up: &[(f32, Color32)] = &[(0.0, DEEP), (0.6, SKY), (1.0, ICE)];
            let low: &[(f32, Color32)] = &[(0.0, NAVY), (0.6, DEEP), (1.0, BLUE)];
            let y = [cy - h - 0.5 * gap, cy + 0.5 * gap];
            match g[t::KEY_MODE] {
                0 | 4 => bar(cy - 0.5 * h, 0.0, 1.0, up),
                2 | 6 | 7 => {
                    bar(y[0], split + 0.012, 1.0, up);
                    bar(y[1], 0.0, split - 0.012, low);
                    let x = lerp(f.left(), f.right(), split);
                    line(pt, vec![pos2(x, y[0] - gap), pos2(x, y[1] + h + gap)], 1.4, fade(INK, 0.5));
                    dot(pt, pos2(x, cy), 4.6 * k.s, false);
                }
                _ => {
                    bar(y[0], 0.0, 1.0, up);
                    bar(y[1], 0.0, 1.0, low);
                }
            }
            // the Cs
            for o in 0..=5 {
                pt.circle_filled(pos2(lerp(f.left(), f.right(), o as f32 / 5.0), y[1] + h + 2.0 * gap), 1.6 * k.s, DIM);
            }
        }
        Sight::Space => {
            // what is left of a clap, for three seconds
            let g = &b.0[PATCH..];
            grid(pt, f, 24.0 * k.s);
            const N: usize = 40;
            let much = 0.35 + 0.65 * f32::from(g[t::REVERB_BALANCE]) / 100.0;
            let when = |i: usize| 3.0 * (i as f32 / N as f32).powf(1.7);
            let step = f.width() / N as f32;
            for i in 0..N {
                let v = crate::dsp::reverb::trace(g[t::REVERB], when(i), when(i + 1)) * much;
                let h = (0.46 * v * f.height()).max(0.25 * step);
                let c = pos2(f.left() + (i as f32 + 0.5) * step, f.center().y);
                pt.rect_filled(Rect::from_center_size(c, vec2(0.5 * step, 2.0 * h)), 0.25 * step, ink(1.0 - i as f32 / N as f32));
            }
        }
        Sight::Hands => {
            // a line for every semitone the bender reaches
            let reach = i32::from(b.0[PATCH + t::BEND_RANGE]);
            let foot = pos2(f.center().x, f.bottom() - 6.0);
            let long = (f.height() - 14.0).min(0.5 * f.width() / 1.3f32.sin());
            for n in -12..=12i32 {
                let d = Vec2::angled(-std::f32::consts::FRAC_PI_2 + 1.3 * n as f32 / 12.0);
                let inside = n.abs() <= reach;
                line(pt, vec![foot + d * 0.16 * long, foot + d * long], if inside { wide } else { 1.0 }, if inside { ink(1.0 - n.abs() as f32 / 13.0) } else { LINE });
            }
            dot(pt, foot + vec2(0.0, -long), 4.6 * k.s, false);
        }
    }
}

/// An envelope one can take by its corners: sideways for the time, up and down for the level.
fn curve_editor(ui: &Ui, k: Look, desk: &mut Desk, r: Rect, list: &'static [Field], base: usize, times: &[usize], levels: &[usize], both: bool, start: Option<usize>) {
    let said = (20.0 * k.s).max(16.0);
    let f = Rect::from_min_max(r.min + vec2(4.0, 4.0), pos2(r.right() - 4.0, r.bottom() - said));
    let pt = ui.painter();
    grid(pt, f, 24.0 * k.s);
    let max = |at: usize| f32::from(field(list, at).max.max(1));
    let y_of = |v: f32| lerp(f.bottom() - 3.0, f.top() + 5.0, v);
    let n = times.len();
    // the sustain has a stretch of its own before the last corner
    let slot = f.width() / (n as f32 + 0.7);
    let level = |desk: &Desk, at: usize| f32::from(desk.patch.0[base + at]) / max(at);
    let mut x = f.left();
    let from = start.map_or(if both { 0.5 } else { 0.0 }, |at| level(desk, at));
    let mut pts = vec![pos2(x, y_of(from))];
    let mut corners = Vec::new();
    if let Some(at) = start {
        corners.push((None, Some(at), pts[0]));
    }
    for i in 0..n {
        if i == n - 1 {
            x += 0.7 * slot;
            pts.push(pos2(x, pts.last().map_or(0.0, |q| q.y)));
        }
        let u = f32::from(desk.patch.0[base + times[i]]) / max(times[i]);
        // even no time at all is wide enough to be taken hold of
        x += slot * lerp(0.17, 1.0, u);
        let q = pos2(x, y_of(level(desk, levels[i])));
        pts.push(q);
        corners.push((Some(times[i]), Some(levels[i]), q));
    }
    if both {
        pt.line_segment([pos2(f.left(), y_of(0.5)), pos2(f.right(), y_of(0.5))], egui::Stroke::new(1.0_f32, FAINT));
    }
    let len = pts.len();
    // light below the line
    let mut m = egui::epaint::Mesh::default();
    let floor = if both { y_of(0.5) } else { f.bottom() - 2.0 };
    for (i, q) in pts.iter().enumerate() {
        m.colored_vertex(*q, fade(BLUE, 0.30));
        m.colored_vertex(pos2(q.x, floor), fade(DEEP, 0.02));
        if i > 0 {
            let o = 2 * i as u32;
            m.add_triangle(o - 2, o - 1, o);
            m.add_triangle(o - 1, o, o + 1);
        }
    }
    pt.add(egui::Shape::mesh(m));
    let mut fine = Vec::new();
    for w in pts.windows(2) {
        for j in 0..8 {
            fine.push(w[0].lerp(w[1], j as f32 / 8.0));
        }
    }
    fine.push(pts[len - 1]);
    glowing_line(pt, &fine, 2.0 * k.s.max(0.8), &[(0.0, DEEP), (0.25, SKY), (0.6, ICE), (1.0, BLUE)]);
    let mut words = String::new();
    for (i, (time, lev, q)) in corners.iter().enumerate() {
        let resp = ui.interact(Rect::from_center_size(*q, Vec2::splat((22.0 * k.s).max(20.0))), ui.id().with(("corner", base, times[0], i)), Sense::click_and_drag());
        let hot = resp.hovered() || resp.dragged();
        dot(pt, *q, 4.6 * k.s, hot);
        let keep = resp.id.with("raw");
        if resp.drag_started() {
            let raw = [time, lev].map(|at| at.map_or(0.0, |at| f32::from(desk.patch.0[base + at])));
            ui.ctx().data_mut(|d| d.insert_temp(keep, raw));
        }
        if resp.dragged() {
            let slow = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
            let d =
                if resp.drag_started() { ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map_or(Vec2::ZERO, |(a, b)| b - a) } else { resp.drag_delta() } * slow;
            let mut raw: [f32; 2] = ui.ctx().data(|m| m.get_temp(keep)).unwrap_or_default();
            if let Some(at) = time {
                raw[0] = (raw[0] + d.x / slot * max(*at)).clamp(0.0, max(*at));
                desk.set(base + at, raw[0].round() as u8);
            }
            if let Some(at) = lev {
                // an end that is only up or down does not have to be carried all the way
                let travel = if max(*at) < 2.0 { 30.0 } else { f.height() };
                raw[1] = (raw[1] - d.y / travel * max(*at)).clamp(0.0, max(*at));
                desk.set(base + at, raw[1].round() as u8);
            }
            ui.ctx().data_mut(|m| m.insert_temp(keep, raw));
        }
        if resp.double_clicked() {
            for at in [time, lev].into_iter().flatten() {
                desk.set(base + at, desk.home.0[base + at]);
            }
        }
        if hot {
            ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
            words = [time, lev]
                .into_iter()
                .flatten()
                .map(|at| format!("{} {}", field(list, *at).name, crate::dsp::patch::say(field(list, *at), desk.patch.0[base + at])))
                .collect::<Vec<_>>()
                .join("    ");
        }
    }
    if words.is_empty() {
        // how long each stretch takes, under the middle of it
        let mut from = pts[0].x;
        let mut free = f.left() - 9.0;
        for (time, _, q) in corners.iter().filter(|c| c.0.is_some()) {
            let said = time.map_or(0, |at| desk.patch.0[base + at]).to_string();
            let x = (0.5 * (from + q.x)).max(free + 11.0 * k.s);
            text(pt, k, pos2(x, r.bottom()), Align2::CENTER_BOTTOM, &said, k.light(12.0), DIM, 40.0);
            (from, free) = (q.x, x + 9.0 * k.s);
        }
    } else {
        text(pt, k, pos2(f.left(), r.bottom()), Align2::LEFT_BOTTOM, &words, fit(pt, &words, k.light(12.0), f.width()), INK, f.width());
    }
}

fn selector(ui: &Ui, k: Look, desk: &mut Desk, r: Rect) {
    let gap = 6.0 * k.s;
    // the figures are a little narrower than the words
    let unit = (r.width() - 6.0 * gap) / 7.0;
    for n in 0..7 {
        let b = Rect::from_min_size(pos2(r.left() + n as f32 * (unit + gap), r.top()), vec2(unit, r.height()));
        let resp = ui.interact(b, ui.id().with(("focus", n)), Sense::click());
        let on = desk.focus == n;
        let pt = ui.painter();
        pt.rect_filled(
            b,
            16.0 * k.s,
            if on {
                RAISED
            } else if resp.hovered() {
                CARD_HOT
            } else {
                CARD
            },
        );
        if on {
            pt.rect_stroke(b, 16.0 * k.s, egui::Stroke::new(1.4_f32, BLUE), egui::StrokeKind::Inside);
        }
        let (half, i) = (n / 3, n % 3);
        let col = if on || resp.hovered() { INK } else { DIM };
        // no room for words beside the shape
        let narrow = unit < (124.0 * k.s).max(84.0);
        if n < 6 && i < 2 {
            let silent = desk.patch.0[COMMON[half] + c::SOUNDING] >> i & 1 == 0;
            let rad = 0.27 * r.height();
            let at = if narrow { b.center() } else { pos2(b.left() + 1.5 * rad + 6.0 * k.s, b.center().y) };
            figure(ui, desk, half, i, at, rad, 0.0, 0.0, if silent { 0.3 } else { 1.0 });
            if !narrow {
                let x = at.x + 1.5 * rad + 6.0 * k.s;
                let room = b.right() - x - 6.0;
                let pt = ui.painter();
                let who = format!("{} {}", if half == 0 { "Upper" } else { "Lower" }, i + 1);
                text(pt, k, pos2(x, b.center().y - 1.0), Align2::LEFT_BOTTOM, &who, fit(pt, &who, k.light(12.0), room), DIM, room);
                let name = wave_name(&desk.patch, half, i);
                text(pt, k, pos2(x, b.center().y + 1.0), Align2::LEFT_TOP, name, fit(pt, name, k.medium(14.0), room), col, room);
            }
            // a small lamp: whether it is heard
            let lamp = Rect::from_center_size(b.right_top() + vec2(-11.0 * k.s, 11.0 * k.s), Vec2::splat(18.0));
            let tap = ui.interact(lamp, ui.id().with(("lamp", n)), Sense::click());
            let pt = ui.painter();
            if silent {
                pt.circle_stroke(lamp.center(), 3.2 * k.s, egui::Stroke::new(1.2_f32, FAINT));
            } else {
                pt.circle_filled(lamp.center(), 3.2 * k.s, SKY);
            }
            if tap.on_hover_text("Heard or not").clicked() {
                let place = COMMON[half] + c::SOUNDING;
                desk.set(place, desk.patch.0[place] ^ (1 << i));
                continue;
            }
        } else {
            let (small, name) = match n {
                6 => ("Patch".to_string(), desk.patch.name()),
                _ => (if half == 0 { "Upper tone" } else { "Lower tone" }.to_string(), desk.patch.tone_name(half)),
            };
            let room = unit - 10.0 * k.s;
            let pt = ui.painter();
            text(pt, k, pos2(b.center().x, b.center().y - 1.0), Align2::CENTER_BOTTOM, &small, fit(pt, &small, k.light(12.0), room), DIM, room);
            text(pt, k, pos2(b.center().x, b.center().y + 1.0), Align2::CENTER_TOP, &name, fit(pt, &name, k.medium(14.0), room), col, room);
        }
        if resp.clicked() {
            desk.focus = n;
        }
    }
}
