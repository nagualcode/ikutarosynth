//! Paint: black, one blue in many weights, white lines, and the three shapes everything is built from.

use egui::epaint::Mesh;
use egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// A subset of Outfit (assets/font/Outfit-OFL.txt).
const LIGHT: &[u8] = include_bytes!("../../assets/font/Outfit-Light.ttf");
const MEDIUM: &[u8] = include_bytes!("../../assets/font/Outfit-Medium.ttf");
const FACES: [(&str, &[u8]); 2] = [("ikutaro-light", LIGHT), ("ikutaro-medium", MEDIUM)];

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub const BLACK: Color32 = rgb(0x000000);
pub const CARD: Color32 = rgb(0x0E0E11);
pub const CARD_HOT: Color32 = rgb(0x15151B);
pub const RAISED: Color32 = rgb(0x1D1E26);
pub const LINE: Color32 = rgb(0x2A2C37);
pub const INK: Color32 = rgb(0xF5F7FC);
pub const DIM: Color32 = rgb(0x9298A8);
pub const FAINT: Color32 = rgb(0x4A4E5C);
pub const NAVY: Color32 = rgb(0x0B1450);
pub const DEEP: Color32 = rgb(0x1B34C4);
pub const BLUE: Color32 = rgb(0x3B6EF5);
pub const SKY: Color32 = rgb(0x4A9BFF);
pub const ICE: Color32 = rgb(0xDDE6FF);
/// The only warm colour: something wants to be noticed.
pub const SIGNAL: Color32 = rgb(0xFF5A3C);

/// The blue of a pill, from its dark end to its bright one.
pub const PILL: [(f32, Color32); 4] = [(0.0, DEEP), (0.42, BLUE), (0.72, SKY), (1.0, ICE)];

/// Sizes every drawing needs.
#[derive(Clone, Copy)]
pub struct Look {
    pub safe: Rect,
    /// 1 as drawn.
    pub s: f32,
    /// The lettering is loaded.
    pub letters: bool,
}

impl Look {
    fn font(&self, face: usize, size: f32) -> FontId {
        let size = (size * self.s).max(11.5);
        if self.letters { FontId::new(size, FontFamily::Name(FACES[face].0.into())) } else { FontId::proportional(0.92 * size) }
    }
    pub fn light(&self, size: f32) -> FontId {
        self.font(0, size)
    }
    pub fn medium(&self, size: f32) -> FontId {
        self.font(1, size)
    }
}

/// Loads the lettering once; it is there from the next pass on.
pub fn load_letters(ctx: &egui::Context) -> bool {
    let family = FontFamily::Name(FACES[0].0.into());
    if ctx.fonts(|f| f.definitions().families.contains_key(&family)) {
        return true;
    }
    let id = egui::Id::new("ikutaro-font");
    if !ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        let mut defs = ctx.fonts(|f| f.definitions().clone());
        for (name, data) in FACES {
            defs.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(data)));
            // whatever the subset lacks comes from the standard faces
            let mut chain = vec![name.to_owned()];
            chain.extend(defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
            defs.families.insert(FontFamily::Name(name.into()), chain);
        }
        ctx.set_fonts(defs);
        ctx.data_mut(|d| d.insert_temp(id, true));
        ctx.request_discard("lettering");
    }
    false
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| lerp(f32::from(x), f32::from(y), t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn fade(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    let m = |v: u8| (f32::from(v) * a).round() as u8;
    Color32::from_rgba_premultiplied(m(c.r()), m(c.g()), m(c.b()), m(c.a()))
}

/// A colour at `t` between the stops of a gradient.
pub fn along(stops: &[(f32, Color32)], t: f32) -> Color32 {
    let mut last = stops[0];
    for &s in stops {
        if t <= s.0 {
            return if s.0 <= last.0 { s.1 } else { mix(last.1, s.1, (t - last.0) / (s.0 - last.0)) };
        }
        last = s;
    }
    last.1
}

/// Text no wider than `room` (cut with an ellipsis), kept inside the window. Returns its rectangle.
pub fn text(pt: &Painter, k: Look, at: Pos2, align: Align2, s: &str, font: FontId, col: Color32, room: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(s.to_owned(), font, col);
    job.wrap.max_width = room.max(8.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let g = pt.layout_job(job);
    let mut r = align.anchor_size(at, g.size());
    let safe = k.safe.shrink(2.0);
    r = r.translate(vec2((safe.left() - r.left()).max(0.0) + (safe.right() - r.right()).min(0.0), 0.0));
    pt.galley(r.min, g, col);
    r
}

pub fn width_of(pt: &Painter, s: &str, font: FontId) -> f32 {
    pt.layout_no_wrap(s.to_owned(), font, Color32::WHITE).size().x
}

/// The same lettering, smaller if the words would not fit otherwise.
pub fn fit(pt: &Painter, s: &str, font: FontId, room: f32) -> FontId {
    let w = width_of(pt, s, font.clone());
    if w <= room { font } else { FontId { size: (font.size * room / w).floor().max(10.5), ..font } }
}

pub fn line(pt: &Painter, pts: Vec<Pos2>, w: f32, col: Color32) {
    pt.add(Shape::line(pts, Stroke::new(w, col)));
}

/// `n` + 1 points of a curve given over 0..1.
pub fn curve(n: usize, f: impl Fn(f32) -> Pos2) -> Vec<Pos2> {
    (0..=n).map(|i| f(i as f32 / n as f32)).collect()
}

/// A line whose colour runs along it.
pub fn glowing_line(pt: &Painter, pts: &[Pos2], w: f32, stops: &[(f32, Color32)]) {
    let n = pts.len().max(2) - 1;
    let mut m = Mesh::default();
    let edge = |i: usize| {
        let a = pts[i.saturating_sub(1)];
        let b = pts[(i + 1).min(n)];
        (b - a).normalized().rot90()
    };
    for (i, p) in pts.iter().enumerate() {
        let (d, c) = (edge(i), along(stops, i as f32 / n as f32));
        for (r, a) in [(-0.5 * w - 0.8, 0.0), (-0.5 * w, 1.0), (0.5 * w, 1.0), (0.5 * w + 0.8, 0.0)] {
            m.colored_vertex(*p + d * r, fade(c, a));
        }
        if i > 0 {
            let o = 4 * i as u32;
            for j in 0..3 {
                m.add_triangle(o + j - 4, o + j - 3, o + j);
                m.add_triangle(o + j - 3, o + j, o + j + 1);
            }
        }
    }
    pt.add(Shape::mesh(m));
}

/// A lying pill filled from left to right.
pub fn pill(pt: &Painter, r: Rect, stops: &[(f32, Color32)], alpha: f32) {
    if r.width() < 1.0 || r.height() < 1.0 {
        return;
    }
    let rad = 0.5 * r.height().min(r.width());
    let (cy, half) = (r.center().y, 0.5 * r.height());
    // places along it, and the direction the edge looks in there
    const ROUND: usize = 14;
    let mut at = Vec::with_capacity(64);
    for i in 0..=ROUND {
        let a = 0.5 * PI * i as f32 / ROUND as f32;
        at.push((rad * (1.0 - a.cos()), vec2(-a.cos(), a.sin())));
    }
    let straight = r.width() - 2.0 * rad;
    for i in 1..16 {
        at.push((rad + straight * i as f32 / 16.0, vec2(0.0, 1.0)));
    }
    for i in 0..=ROUND {
        let a = 0.5 * PI * i as f32 / ROUND as f32;
        at.push((rad + straight + rad * a.sin(), vec2(a.sin(), a.cos())));
    }
    let mut m = Mesh::default();
    for (i, (x, n)) in at.iter().enumerate() {
        let h = half * n.y;
        let c = fade(along(stops, x / r.width()), alpha);
        let px = r.left() + x;
        for (up, out, a) in [(-1.0, 0.5, 0.0), (-1.0, -0.5, 1.0), (1.0, -0.5, 1.0), (1.0, 0.5, 0.0)] {
            m.colored_vertex(pos2(px + n.x * out, cy + up * (h + n.y * out)), fade(c, a));
        }
        if i > 0 {
            let o = 4 * i as u32;
            for j in 0..3 {
                m.add_triangle(o + j - 4, o + j - 3, o + j);
                m.add_triangle(o + j - 3, o + j, o + j + 1);
            }
        }
    }
    pt.add(Shape::mesh(m));
}

/// Into how many straight pieces a part of a circle has to be cut for nobody to see them.
fn pieces(r: f32, turns: f32) -> usize {
    (8.0 * r.max(1.0).sqrt() * turns).ceil().clamp(8.0, 200.0) as usize
}

/// Rings of colour around a point: (radius, colour), from the inside out. Between two of them the colour runs.
/// `arc` is the part of the circle that is drawn, in turns from the right, clockwise.
pub fn rings(pt: &Painter, c: Pos2, stops: &[(f32, Color32)], arc: (f32, f32)) {
    let n = pieces(stops.iter().fold(0.0, |m, s| s.0.max(m)), arc.1 - arc.0);
    let mut m = Mesh::default();
    let w = stops.len() as u32;
    m.reserve_vertices((n + 1) * stops.len());
    m.reserve_triangles(2 * n * (stops.len() - 1));
    for i in 0..=n {
        let a = TAU * lerp(arc.0, arc.1, i as f32 / n as f32);
        let d = vec2(a.cos(), a.sin());
        for (r, col) in stops {
            m.colored_vertex(c + d * *r, *col);
        }
        if i > 0 {
            let o = i as u32 * w;
            for j in 0..w - 1 {
                m.add_triangle(o + j - w, o + j - w + 1, o + j);
                m.add_triangle(o + j - w + 1, o + j, o + j + 1);
            }
        }
    }
    pt.add(Shape::mesh(m));
}

/// A luminous rim: blue inside, and at the very edge the light comes apart.
pub fn rim(pt: &Painter, c: Pos2, r: f32, glow: f32, arc: (f32, f32)) {
    let g = glow.clamp(0.0, 1.0);
    if g < 0.012 {
        return;
    }
    let t = (0.05 * r).clamp(1.0, 7.0);
    let none = Color32::TRANSPARENT;
    rings(
        pt,
        c,
        &[
            ((r - 9.0 * t).max(0.0), none),
            ((r - 4.0 * t).max(0.0), fade(DEEP, 0.34 * g)),
            ((r - 1.5 * t).max(0.0), fade(BLUE, 0.75 * g)),
            ((r - 0.5 * t).max(0.0), fade(ICE, g)),
            (r, fade(rgb(0xBFEFFF), 0.8 * g)),
            (r + 0.45 * t, fade(rgb(0xFFD9A0), 0.42 * g)),
            (r + 0.9 * t, fade(rgb(0xFF7AA8), 0.26 * g)),
            (r + 1.7 * t, none),
        ],
        arc,
    );
}

/// The three shapes, and what is left when nothing sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Circle,
    Square,
    Triangle,
}

fn corners(form: Form, c: Pos2, r: f32, turn: f32) -> Vec<Pos2> {
    let (n, first) = match form {
        Form::Circle => (pieces(r, 1.0), 0.0),
        Form::Square => (4, 0.125),
        Form::Triangle => (3, -0.25),
    };
    // equal weight to the eye rather than equal radius
    let r = match form {
        Form::Circle => r,
        Form::Square => 1.18 * r,
        Form::Triangle => 1.28 * r,
    };
    (0..n).map(|i| c + Vec2::angled(TAU * (first + turn + i as f32 / n as f32)) * r).collect()
}

/// A flat shape with the light on one side of it.
pub fn form(pt: &Painter, form: Form, c: Pos2, r: f32, turn: f32, light: Vec2, stops: &[(f32, Color32)], alpha: f32) {
    if r < 0.6 || alpha < 0.01 {
        return;
    }
    let p = corners(form, c, r, turn);
    let reach = p.iter().map(|q| (*q - c).length()).fold(1.0, f32::max);
    // the distance from the centre to a side: what one pixel of soft edge is measured by
    let side = reach * (PI / p.len() as f32).cos();
    let shade = |q: Pos2, a: f32| fade(along(stops, 0.5 + 0.5 * (q - c).dot(light) / reach), a * alpha);
    let steps = if form == Form::Circle { 1 } else { (0.3 * r).clamp(3.0, 12.0) as usize };
    let mut outline = Vec::with_capacity(p.len() * steps);
    for i in 0..p.len() {
        for j in 0..steps {
            outline.push(p[i] + (p[(i + 1) % p.len()] - p[i]) * (j as f32 / steps as f32));
        }
    }
    // rows from the centre outwards, so that the gradient has room to bend; the last one is the soft edge
    let edge = 1.0 - 0.5 / side;
    let rows = [0.2 * edge, 0.4 * edge, 0.6 * edge, 0.8 * edge, edge, 1.0 + 0.5 / side];
    let mut m = Mesh::default();
    let n = outline.len() as u32;
    m.reserve_vertices(1 + rows.len() * outline.len());
    m.reserve_triangles((2 * rows.len() - 1) * outline.len());
    m.colored_vertex(c, shade(c, 1.0));
    for (i, row) in rows.iter().enumerate() {
        for q in &outline {
            let v = c + (*q - c) * *row;
            m.colored_vertex(v, shade(v, if i + 1 == rows.len() { 0.0 } else { 1.0 }));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(0, 1 + i, 1 + j);
        for row in 0..rows.len() as u32 - 1 {
            let (a, b) = (1 + row * n, 1 + (row + 1) * n);
            m.add_triangle(a + i, b + i, b + j);
            m.add_triangle(a + i, b + j, a + j);
        }
    }
    pt.add(Shape::mesh(m));
}

/// What was painted up to the edge of a plate gets the plate's round corners.
pub fn round_off(pt: &Painter, r: Rect, rad: f32) {
    const N: usize = 10;
    let mut m = Mesh::default();
    for (corner, sx, sy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.right_bottom(), -1.0, -1.0), (r.left_bottom(), 1.0, -1.0)] {
        let o = m.vertices.len() as u32;
        m.colored_vertex(corner - vec2(sx, sy) * 1.5, BLACK);
        for i in 0..=N {
            let a = 0.5 * PI * i as f32 / N as f32;
            let d = vec2(1.0 - a.sin(), 1.0 - a.cos()) * rad;
            m.colored_vertex(corner + vec2(sx * d.x, sy * d.y), BLACK);
            if i > 0 {
                m.add_triangle(o, o + i as u32, o + i as u32 + 1);
            }
        }
    }
    pt.add(Shape::mesh(m));
}

pub fn form_line(pt: &Painter, form: Form, c: Pos2, r: f32, turn: f32, w: f32, col: Color32) {
    pt.add(Shape::closed_line(corners(form, c, r, turn), Stroke::new(w, col)));
}

/// A star with four points: it turns up where something has just been chosen.
pub fn sparkle(pt: &Painter, c: Pos2, r: f32, col: Color32) {
    let mut p = Vec::new();
    for q in 0..4 {
        let a = 0.25 * TAU * q as f32;
        let (tip, next) = (Vec2::angled(a) * r, Vec2::angled(a + 0.25 * TAU) * r);
        for i in 0..8 {
            let t = i as f32 / 8.0;
            // an arc that leans towards the centre
            let v = tip * (1.0 - t).powi(3) + next * t.powi(3);
            p.push(c + v * 1.0);
        }
    }
    let mut m = Mesh::default();
    m.colored_vertex(c, col);
    for q in &p {
        m.colored_vertex(*q, col);
    }
    for i in 0..p.len() as u32 {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % p.len() as u32);
    }
    pt.add(Shape::mesh(m));
}

/// The white dot one takes hold of.
pub fn dot(pt: &Painter, c: Pos2, r: f32, hot: bool) {
    if hot {
        rings(pt, c, &[(r, fade(SKY, 0.5)), (2.6 * r, Color32::TRANSPARENT)], (0.0, 1.0));
    }
    pt.circle_filled(c, r, INK);
}

/// A grid so faint that only its order is seen.
pub fn grid(pt: &Painter, r: Rect, step: f32) {
    let col = fade(LINE, 0.55);
    let n = (r.width() / step).round().max(1.0);
    for i in 0..=n as usize {
        let x = lerp(r.left(), r.right(), i as f32 / n);
        pt.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(1.0_f32, col));
    }
    let n = (r.height() / step).round().max(1.0);
    for i in 0..=n as usize {
        let y = lerp(r.top(), r.bottom(), i as f32 / n);
        pt.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0_f32, col));
    }
}

pub fn chevron(pt: &Painter, c: Pos2, dir: f32, r: f32, w: f32, col: Color32) {
    line(pt, vec![c + vec2(-0.5 * dir * r, -r), c + vec2(0.5 * dir * r, 0.0), c + vec2(-0.5 * dir * r, r)], w, col);
}
