//! The panel as a hand meets it: pointer events in, knobs and values out.

use super::play::{Cell, plan};
use super::*;
use crate::dsp::patch::{COMMON, COMMON_FIELDS, PARTIAL, PARTIAL_FIELDS, PATCH_FIELDS, c, p};
use egui::{Pos2, vec2};
use std::collections::BTreeSet;
use std::sync::Mutex;
use truce::prelude::*;
use truce_core::editor::PluginContextReadF32;

const SIZE: (f32, f32) = (WINDOW_W as f32, WINDOW_H as f32);
const SIZES: [(f32, f32); 17] = [
    SIZE,
    (560.0, 380.0),
    (600.0, 1000.0),
    (900.0, 900.0),
    (1400.0, 420.0),
    (820.0, 1180.0),
    (1180.0, 820.0),
    (375.0, 812.0),
    (812.0, 375.0),
    (375.0, 667.0),
    (667.0, 375.0),
    (320.0, 1180.0),
    (320.0, 320.0),
    (393.0, 852.0),
    (852.0, 393.0),
    (1920.0, 1080.0),
    (2800.0, 1900.0),
];

fn window((w, h): (f32, f32)) -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(w, h))
}

/// Whatever the window, every plate is inside it, none lies on another, and none is too small for a finger.
#[test]
fn the_plan_fits_every_window() {
    for size in SIZES {
        let (w, h) = size;
        let r = window(size).shrink(8.0).with_min_y(48.0);
        let cells = plan(r, 7.0);
        assert_eq!(cells.len(), 7);
        for (i, (cell, q)) in cells.iter().enumerate() {
            assert!(r.expand(0.5).contains_rect(*q), "{w}x{h} {cell:?}: {q:?}");
            assert!(q.width() >= 88f32.min(0.25 * w) && q.height() >= 40.0, "{w}x{h} {cell:?}: {:.0} x {:.0}", q.width(), q.height());
            assert!(cells[..i].iter().all(|(_, o)| !o.shrink(0.5).intersects(*q)), "{w}x{h} {cell:?} over another");
        }
    }
}

/// An editor context that writes into `params`, as a host would, and remembers what was touched.
fn live(params: &Arc<IkutaroParams>, touched: &Arc<Mutex<BTreeSet<u32>>>) -> Ctx {
    let (a, b, c, d, t) = (params.clone(), params.clone(), params.clone(), params.clone(), touched.clone());
    PluginContext::from_closures(
        truce_core::editor::ClosureBridge {
            begin_edit: Box::new(|_| {}),
            set_param: Box::new(move |id, v| {
                t.lock().unwrap().insert(id);
                a.set_normalized(id, v);
            }),
            end_edit: Box::new(|_| {}),
            request_resize: Box::new(|_, _| false),
            get_param: Box::new(move |id| b.get_normalized(id).unwrap_or(0.5)),
            get_param_plain: Box::new(move |id| c.get_plain(id).unwrap_or(0.0)),
            format_param: Box::new(move |id| d.format_value(id, d.get_plain(id).unwrap_or(0.0)).unwrap_or_default()),
            get_meter: Box::new(|_| 0.0),
            get_state: Box::new(Vec::new),
            set_state: Box::new(|_| {}),
            transport: Box::new(|| None),
        },
        params.clone() as Arc<dyn Params>,
    )
    .with_params(params.clone())
}

/// A panel, the hands on it, and the host behind it.
struct Hand {
    params: Arc<IkutaroParams>,
    ctx: Ctx,
    egui: egui::Context,
    desk: Desk,
    touched: Arc<Mutex<BTreeSet<u32>>>,
    cursor: egui::CursorIcon,
}

impl Hand {
    fn new() -> Self {
        let params = Arc::new(IkutaroParams::new());
        let touched = Arc::default();
        let ctx = live(&params, &touched);
        let mut h = Self { params, ctx, egui: egui::Context::default(), desk: Desk { folder: None, ..Desk::default() }, touched, cursor: egui::CursorIcon::Default };
        h.frame(vec![]);
        h.frame(vec![]);
        h
    }

    /// A thirtieth of a second goes by with every frame.
    fn frame(&mut self, events: Vec<egui::Event>) {
        let time = self.egui.input(|i| i.time) + 1.0 / 30.0;
        let input = egui::RawInput { screen_rect: Some(window(SIZE)), time: Some(time), events, focused: true, ..Default::default() };
        let (desk, ctx) = (&mut self.desk, &self.ctx);
        let out = self.egui.run_ui(input, |ui| {
            desk.paint(ui, ctx);
        });
        self.cursor = out.platform_output.cursor_icon;
    }

    fn button(at: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() }
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![Self::button(at, true)]);
        self.frame(vec![Self::button(at, false)]);
        // long enough for the next click to be one of its own
        for _ in 0..14 {
            self.frame(vec![]);
        }
    }

    fn double_click(&mut self, at: Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        for _ in 0..2 {
            self.frame(vec![Self::button(at, true)]);
            self.frame(vec![Self::button(at, false)]);
        }
        for _ in 0..14 {
            self.frame(vec![]);
        }
    }

    /// Press at `from`, move by `by` in steps, let go.
    fn drag(&mut self, from: Pos2, by: egui::Vec2) {
        self.frame(vec![egui::Event::PointerMoved(from)]);
        self.frame(vec![Self::button(from, true)]);
        for i in 1..=6 {
            self.frame(vec![egui::Event::PointerMoved(from + by * (i as f32 / 6.0))]);
        }
        self.frame(vec![Self::button(from + by, false)]);
        self.frame(vec![]);
    }

    /// Whether the pointer turns into a hand here, which it does over anything that can be dragged.
    fn corner_at(&mut self, at: Pos2) -> bool {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![]);
        self.cursor == egui::CursorIcon::Grab
    }

    fn get(&self, id: P) -> f32 {
        self.ctx.get_param(id)
    }

    fn cell(&self, which: Cell) -> Rect {
        let edge = 12.0;
        let r = window(SIZE).shrink(edge);
        let body = Rect::from_min_max(pos2(r.left(), r.top() + 40.0 + edge), r.max);
        plan(body, 10.0).into_iter().find(|(c, _)| *c == which).expect("a cell").1
    }
}

/// Up and right are more, by as much as the hand moved, and a double click puts it back.
#[test]
fn the_plates_answer() {
    for (cell, x, y) in [(Cell::Filter, P::Resonance, P::Cutoff), (Cell::Motion, P::Speed, P::Vibrato)] {
        let mut h = Hand::new();
        let r = h.cell(cell);
        h.drag(r.center(), vec2(40.0, -60.0));
        let want = (0.5 + 40.0 / (1.2 * r.width()), 0.5 + 60.0 / (1.2 * r.height()));
        assert!((h.get(x) - want.0).abs() < 0.02 && (h.get(y) - want.1).abs() < 0.02, "{cell:?}: {} {} and not {want:?}", h.get(x), h.get(y));
        h.double_click(r.center());
        assert!((h.get(x) - 0.5).abs() < 0.01 && (h.get(y) - 0.5).abs() < 0.01, "{cell:?} was not put back");
    }
    for (cell, id) in [(Cell::Chorus, P::Chorus), (Cell::Reverb, P::Reverb)] {
        let mut h = Hand::new();
        let r = h.cell(cell);
        h.drag(r.center(), vec2(-50.0, 0.0));
        assert!(h.get(id) < 0.35, "{cell:?}: {}", h.get(id));
    }
    let mut h = Hand::new();
    let r = h.cell(Cell::Envelope);
    h.drag(r.center() - vec2(50.0, 0.0), vec2(30.0, 0.0));
    h.drag(r.center() + vec2(50.0, 0.0), vec2(-30.0, 0.0));
    assert!(h.get(P::Attack) > 0.6 && h.get(P::Release) < 0.4, "{} {}", h.get(P::Attack), h.get(P::Release));
}

/// A hand that goes over the whole first page has touched every knob the host knows.
#[test]
fn every_knob_has_a_place() {
    let mut h = Hand::new();
    let mut y = 60.0;
    while y < SIZE.1 {
        let mut x = 14.0;
        while x < SIZE.0 {
            h.drag(pos2(x, y), vec2(9.0, -9.0));
            h.click(pos2(x, y));
            // a click on a shape opens the other page
            (h.desk.page, h.desk.browsing) = (Page::Play, false);
            x += 21.0;
        }
        y += 17.0;
    }
    let all: BTreeSet<u32> = IkutaroParams::new().param_infos().iter().map(|i| i.id).collect();
    let touched = h.touched.lock().unwrap().clone();
    let left: Vec<_> = IkutaroParams::new().param_infos().iter().filter(|i| !touched.contains(&i.id)).map(|i| i.name).collect();
    assert_eq!(touched, all, "nobody can reach {left:?}");
}

/// The same on the second page: every value of the sound can be reached, and every change reaches the sound.
#[test]
fn every_value_has_a_place() {
    let mut reached = BTreeSet::new();
    // one sound of drawn waves only, one that remembers
    for structure in [0u8, 5] {
        for focus in 0..7 {
            let mut h = Hand::new();
            let mut b = h.params.sound.copy();
            for half in 0..2 {
                b.0[COMMON[half] + c::STRUCTURE] = structure;
                // in the middle of their ranges, so that both ways are open
                for (list, base) in [(&PARTIAL_FIELDS[..], PARTIAL[half][0]), (&PARTIAL_FIELDS[..], PARTIAL[half][1]), (&COMMON_FIELDS[..], COMMON[half])] {
                    for f in list.iter().filter(|f| f.at != c::STRUCTURE || base != COMMON[half]) {
                        b.0[base + f.at] = f.max / 2;
                    }
                }
            }
            for f in &PATCH_FIELDS {
                b.0[PATCH + f.at] = f.max / 2;
            }
            h.params.sound.replace(&b);
            (h.desk.page, h.desk.focus) = (Page::Edit, focus);
            h.frame(vec![]);
            // the values stand wide apart; the corners of the envelopes have to be looked for
            for (top, dx, dy) in [(150.0, 61.0, 21.0), (330.0, 14.0, 14.0)] {
                let mut y = top;
                while y < if top > 200.0 && focus % 3 == 2 { top } else { SIZE.1 } {
                    let mut x = 20.0;
                    while x < SIZE.0 {
                        if top < 200.0 || h.corner_at(pos2(x, y)) {
                            let before = h.params.sound.copy();
                            h.drag(pos2(x, y), vec2(18.0, -18.0));
                            let after = h.params.sound.copy();
                            reached.extend((0..448).filter(|i| before.0[*i] != after.0[*i]));
                            // what decides which values are shown stays
                            h.params.sound.replace(&b);
                            h.frame(vec![]);
                        }
                        x += dx;
                    }
                    y += dy;
                }
            }
        }
    }
    let mut missing = Vec::new();
    for half in 0..2 {
        for i in 0..2 {
            missing.extend(PARTIAL_FIELDS.iter().filter(|f| !reached.contains(&(PARTIAL[half][i] + f.at))).map(|f| f.name));
        }
        // whether a partial is heard is its lamp's business
        missing.extend(COMMON_FIELDS.iter().filter(|f| f.at != c::SOUNDING && !reached.contains(&(COMMON[half] + f.at))).map(|f| f.name));
    }
    missing.extend(PATCH_FIELDS.iter().filter(|f| !reached.contains(&(PATCH + f.at))).map(|f| f.name));
    assert!(missing.is_empty(), "nobody can reach {missing:?}");
}

/// The lamps beside the shapes switch partials off and on; a double click on a value brings back the one the sound came with.
#[test]
fn a_changed_sound_shows_it_and_goes_back() {
    let mut h = Hand::new();
    h.desk.page = Page::Edit;
    h.frame(vec![]);
    let heard = h.params.sound.copy().0[COMMON[0] + c::SOUNDING];
    let unit = (SIZE.0 - 24.0 - 36.0) / 7.0;
    h.click(pos2(12.0 + unit - 11.0, 64.0 + 11.0));
    assert_eq!(h.params.sound.copy().0[COMMON[0] + c::SOUNDING], heard ^ 1, "the lamp does not answer");
    assert!(h.desk.changed());
    h.click(pos2(12.0 + unit - 11.0, 64.0 + 11.0));
    assert!(!h.desk.changed());
    // the cutoff: first value of the second plate
    let at = PARTIAL[0][0] + p::CUTOFF;
    let home = h.params.sound.copy().0[at];
    let mut spot = None;
    for x in (380..740).step_by(12) {
        for y in (170..260).step_by(8) {
            if spot.is_none() {
                h.drag(pos2(x as f32, y as f32), vec2(20.0, 0.0));
                if h.params.sound.copy().0[at] != home {
                    spot = Some(pos2(x as f32, y as f32));
                }
            }
        }
    }
    let spot = spot.expect("no cutoff on the second page");
    h.double_click(spot);
    assert_eq!(h.params.sound.copy().0[at], home);
}

/// The header: pages, the sounds one after another, silence.
#[test]
fn the_header_answers() {
    let mut h = Hand::new();
    let cy = 32.0;
    let sweep = |h: &mut Hand, from: f32, to: f32, done: &dyn Fn(&Hand) -> bool, what: &str| {
        let mut x = from;
        while !done(h) {
            assert!(x < to, "{what} does not answer");
            h.click(pos2(x, cy));
            x += 7.0;
        }
    };
    sweep(&mut h, 960.0, 1040.0, &|h| h.desk.page == Page::Edit, "Edit");
    sweep(&mut h, 900.0, 980.0, &|h| h.desk.page == Page::Play, "Play");
    let first = h.params.sound.copy();
    sweep(&mut h, 740.0, 790.0, &|h| h.params.sound.copy() == library::factory()[1].patch, "the next sound");
    sweep(&mut h, 340.0, 380.0, &|h| h.params.sound.copy() == first, "the one before");
    let panic = h.params.ui.panic.load(Ordering::Relaxed);
    sweep(&mut h, 1070.0, 1110.0, &|h| h.params.ui.panic.load(Ordering::Relaxed) != panic, "silence");
}

/// The shelves open, a touched sound is loaded and the knobs go back to the middle; a click beside them closes them.
#[test]
fn the_shelves_answer() {
    let mut h = Hand::new();
    h.params.set_plain(P::Cutoff.into(), 20.0);
    let pill = pos2(0.5 * SIZE.0, 32.0);
    h.click(pill);
    assert!(h.desk.browsing, "the shelves did not open");
    let before = h.params.sound.copy();
    // the second card of the second row
    h.click(pos2(0.5 * SIZE.0 - 100.0, 0.75 * SIZE.1));
    let now = h.params.sound.copy();
    assert!(now != before, "nothing on the shelf answers");
    assert_eq!(h.get(P::Cutoff), 0.5, "the last sound's knobs stay on");
    let (mine, i) = h.desk.current.expect("a place on the shelf");
    assert!(!mine && library::factory()[i].patch == now && !h.desk.changed());
    h.click(pill);
    assert!(!h.desk.browsing);
}

/// A sound is given a name and kept; it turns up on the player's own shelf, and is what plays.
#[test]
fn a_sound_can_be_kept() {
    let dir = std::env::temp_dir().join(format!("ikutaro-desk-{}", std::process::id()));
    let mut h = Hand::new();
    h.desk.folder = Some(dir.clone());
    h.params.sound.set(COMMON[0] + c::VIBRATO, 33);
    h.frame(vec![]);
    assert!(h.desk.changed());
    let mut x = 1030.0;
    while h.desk.naming.is_none() {
        assert!(x < 1080.0, "keeping does not answer");
        h.click(pos2(x, 32.0));
        x += 6.0;
    }
    h.desk.naming = Some("Aunt Clara 2".into());
    h.frame(vec![]);
    // "Keep" is at the right end of the pill
    let mut x = 660.0;
    while h.desk.naming.is_some() {
        assert!(x < 740.0, "Keep does not answer");
        h.click(pos2(x, 32.0));
        x += 6.0;
    }
    let found = library::yours(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].name == "Aunt Clara 2" && found[0].patch.0[COMMON[0] + c::VIBRATO] == 33);
    assert!(h.params.sound.copy() == found[0].patch && !h.desk.changed() && h.desk.current == Some((true, 0)));
}

/// A program change from the host reaches the header.
#[test]
fn the_panel_follows_the_host() {
    let mut h = Hand::new();
    h.params.sound.replace(&library::factory()[40].patch);
    h.frame(vec![]);
    assert_eq!(h.desk.current, Some((false, 40)));
    assert_eq!(h.desk.patch.name(), library::factory()[40].name);
}

/// Still when nothing sounds, moving when something does, still again after.
#[test]
fn it_only_moves_when_something_sounds() {
    let mut h = Hand::new();
    for _ in 0..60 {
        h.frame(vec![]);
    }
    assert!(!h.desk.moving(), "restless in an empty room");
    h.params.ui.voices[0].store(2, Ordering::Relaxed);
    store_f32(&h.params.ui.peak[0], 0.4);
    h.frame(vec![]);
    assert!(h.desk.moving());
    h.params.ui.voices[0].store(0, Ordering::Relaxed);
    for _ in 0..200 {
        h.frame(vec![]);
    }
    assert!(!h.desk.moving(), "still moving long after the last key");
}

/// Lettering against what it stands on, as the eye guidelines count it.
#[test]
fn the_lettering_can_be_read() {
    let light = |c: egui::Color32| {
        let l = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * l(c.r()) + 0.7152 * l(c.g()) + 0.0722 * l(c.b())
    };
    let ratio = |a, b| {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    for (what, a, b, least) in [
        ("ink on a plate", paint::INK, paint::CARD, 12.0),
        ("dim on a plate", paint::DIM, paint::CARD, 5.5),
        ("dim on a chip", paint::DIM, paint::RAISED, 4.5),
        ("a name on the pill", paint::INK, paint::BLUE, 4.0),
        ("a kind at its bright end", paint::NAVY, paint::ICE, 7.0),
    ] {
        assert!(ratio(a, b) >= least, "{what}: {:.1}", ratio(a, b));
    }
}

/// What a frame costs before it reaches the graphics card. `cargo test --release --lib panel_cost -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn panel_cost() {
    for (page, name) in [(Page::Play, "play"), (Page::Edit, "edit")] {
        let mut h = Hand::new();
        h.desk.page = page;
        h.params.ui.voices[0].store(4, Ordering::Relaxed);
        let (mut best, mut size) = (f64::MAX, (0, 0));
        for round in 0..200 {
            store_f32(&h.params.ui.peak[0], 0.4);
            let input = egui::RawInput { screen_rect: Some(window(SIZE)), time: Some(f64::from(round) / 30.0), focused: true, ..Default::default() };
            let (desk, ctx) = (&mut h.desk, &h.ctx);
            let t = std::time::Instant::now();
            let out = h.egui.run_ui(input, |ui| {
                desk.paint(ui, ctx);
            });
            let shapes = h.egui.tessellate(out.shapes, 2.0);
            best = best.min(t.elapsed().as_secs_f64());
            size = shapes.iter().fold((0, 0), |a, p| match &p.primitive {
                egui::epaint::Primitive::Mesh(m) => (a.0 + m.vertices.len(), a.1 + m.indices.len() / 3),
                egui::epaint::Primitive::Callback(_) => a,
            });
        }
        println!("{name}: {:.2} ms a frame, {} vertices, {} triangles", 1e3 * best, size.0, size.1);
    }
}
