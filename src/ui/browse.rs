//! The header, with the sound's name in a pill of light, and the shelves behind it.

use super::hold::{chip, icon};
use super::paint::*;
use super::{Ctx, Desk, Page};
use crate::library::{self, Entry};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use std::sync::atomic::Ordering;

pub fn header(ui: &mut Ui, ctx: &Ctx, k: Look, desk: &mut Desk, r: Rect) {
    let cy = r.center().y;
    let side = (34.0 * k.s).max(30.0);
    let mut left = r.left();
    // three shapes, one name
    {
        let pt = ui.painter();
        let u = 7.5 * k.s;
        let x = left + 1.4 * u;
        form(pt, Form::Circle, pos2(x, cy), u, 0.0, vec2(-0.7, -0.7), &[(0.0, DEEP), (1.0, SKY)], 1.0);
        form(pt, Form::Square, pos2(x + 2.5 * u, cy), 0.86 * u, 0.0, vec2(0.7, -0.7), &[(0.0, BLUE), (1.0, ICE)], 1.0);
        form(pt, Form::Triangle, pos2(x + 5.0 * u, cy + 0.16 * u), 0.9 * u, 0.0, vec2(0.0, -1.0), &[(0.0, SKY), (1.0, INK)], 1.0);
        left = x + 6.6 * u;
        if r.width() > 780.0 * k.s {
            left = text(pt, k, pos2(left + 4.0, cy), Align2::LEFT_CENTER, "Ikutaro Synth", k.medium(17.0), INK, 200.0 * k.s).right() + 8.0;
        }
    }
    let mut right = r.right();
    let mut take = |w: f32| {
        let b = Rect::from_min_max(pos2(right - w, cy - 0.5 * side), pos2(right, cy + 0.5 * side));
        right -= w + 4.0 * k.s;
        b
    };
    let stop = |pt: &egui::Painter, c: Color32, b: Rect| {
        pt.rect_filled(Rect::from_center_size(b.center(), Vec2::splat(0.32 * b.height())), 2.0, c);
    };
    let b = take(side);
    if icon(ui, b, "panic", "Silence, now", |pt, c| stop(pt, c, b)) {
        ctx.params().ui.panic.fetch_add(1, Ordering::Relaxed);
    }
    let b = take(side);
    if icon(ui, b, "save", "Keep this sound", |pt, c| {
        // a sheet going down into a tray
        let (o, u) = (b.center(), 0.2 * b.height());
        line(pt, vec![o + vec2(0.0, -1.3 * u), o + vec2(0.0, 0.5 * u)], 1.5, c);
        line(pt, vec![o + vec2(-0.7 * u, -0.2 * u), o + vec2(0.0, 0.5 * u), o + vec2(0.7 * u, -0.2 * u)], 1.5, c);
        line(pt, vec![o + vec2(-1.3 * u, 0.5 * u), o + vec2(-1.3 * u, 1.3 * u), o + vec2(1.3 * u, 1.3 * u), o + vec2(1.3 * u, 0.5 * u)], 1.5, c);
    }) {
        desk.naming = Some(desk.patch.name());
        desk.browsing = false;
    }
    // two pages
    let w = (52.0 * k.s).max(44.0);
    let both = take(2.0 * w);
    ui.painter().rect_filled(both, 0.5 * both.height(), CARD);
    for (i, (name, page)) in [("Play", Page::Play), ("Edit", Page::Edit)].into_iter().enumerate() {
        let b = Rect::from_min_size(both.min + vec2(i as f32 * w, 0.0), vec2(w, both.height()));
        if chip(ui, k, b, name, desk.page == page && !desk.browsing, ("page", i)).clicked() {
            desk.page = page;
            desk.browsing = false;
            desk.naming = None;
        }
    }
    // back, the sound, on
    let room = right - left - 8.0;
    let w = room.min(430.0 * k.s);
    let x0 = (r.center().x - 0.5 * w).clamp(left + 4.0, (right - w - 4.0).max(left + 4.0));
    for (key, x, dir) in [("prev", x0, -1i32), ("next", x0 + w - side, 1)] {
        let b = Rect::from_min_size(pos2(x, cy - 0.5 * side), Vec2::splat(side));
        if icon(ui, b, key, if dir < 0 { "The one before" } else { "The next one" }, |pt, c| chevron(pt, b.center(), dir as f32, 5.0 * k.s.max(0.9), 1.6, c)) {
            desk.walk(ctx, dir);
        }
    }
    let b = Rect::from_min_max(pos2(x0 + side + 2.0, cy - 0.5 * side), pos2(x0 + w - side - 2.0, cy + 0.5 * side));
    if let Some(name) = desk.naming.as_mut() {
        // the name is being written
        let pt = ui.painter();
        pt.rect_filled(b, 0.5 * b.height(), CARD_HOT);
        pt.rect_stroke(b, 0.5 * b.height(), Stroke::new(1.4_f32, BLUE), egui::StrokeKind::Inside);
        let keep = Rect::from_min_max(pos2(b.right() - 58.0 * k.s, b.top() + 3.0), b.max - vec2(3.0, 3.0));
        let edit = egui::TextEdit::singleline(name).char_limit(18).font(k.medium(15.0)).text_color(INK).frame(egui::Frame::NONE).hint_text("Name");
        let field = Rect::from_min_max(b.min + vec2(0.45 * b.height(), 0.18 * b.height()), pos2(keep.left() - 4.0, b.bottom()));
        let resp = ui.put(field, edit);
        if desk.fresh_name {
            resp.request_focus();
            desk.fresh_name = false;
        }
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if chip(ui, k, keep, "Keep", true, "keep").clicked() || enter {
            desk.keep(ctx);
        } else if esc {
            desk.naming = None;
        }
        return;
    }
    let resp = ui.interact(b, ui.id().with("sound"), Sense::click());
    if resp.clicked() {
        desk.browsing = !desk.browsing;
        if desk.browsing {
            desk.look_at_folder();
        }
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pt = ui.painter();
    pill(pt, b, &PILL, if resp.hovered() { 1.0 } else { 0.94 });
    let kind = desk.kind();
    let kind_w = if b.width() > 210.0 * k.s { (width_of(pt, &kind, k.light(12.0)) + 4.0).min(0.32 * b.width()) } else { 0.0 };
    let pad = 0.5 * b.height();
    let name = desk.patch.name();
    let room = b.width() - 2.0 * pad - kind_w - 8.0;
    let t = text(pt, k, pos2(b.left() + pad, cy), Align2::LEFT_CENTER, &name, fit(pt, &name, k.medium(16.0), room), INK, room);
    if desk.changed() {
        pt.circle_filled(pos2(t.right() + 7.0 * k.s, t.top() + 0.35 * t.height()), 2.4 * k.s, INK);
    }
    if kind_w > 0.0 {
        text(pt, k, pos2(b.right() - pad, cy), Align2::RIGHT_CENTER, &kind, k.light(12.0), NAVY, kind_w);
    }
    if desk.spark > 0.0 {
        // something was just kept
        sparkle(pt, b.right_top() + vec2(-6.0, 2.0), 13.0 * k.s * desk.spark.sqrt(), INK);
    }
}

/// All the sounds, a card to a kind.
pub fn shelves(ui: &mut Ui, ctx: &Ctx, k: Look, desk: &mut Desk, body: Rect) {
    let veil = ui.interact(body, ui.id().with("veil"), Sense::click_and_drag());
    let mut close = veil.clicked();
    let gap = 10.0 * k.s;
    let foot = (34.0 * k.s).max(28.0);
    let area = Rect::from_min_max(body.min, body.max - vec2(0.0, foot));
    let mut kinds: Vec<&str> = Vec::new();
    for e in library::factory() {
        if !kinds.contains(&e.kind.as_str()) {
            kinds.push(&e.kind);
        }
    }
    let yours = std::mem::take(&mut desk.yours);
    let row = (20.5 * k.s).max(19.0);
    let head = 40.0 * k.s;
    let cols = (area.width() / (225.0 * k.s.max(0.9))).floor().clamp(1.0, 4.0) as usize;
    let w = (area.width() - gap * (cols - 1) as f32) / cols as f32;
    // two lists to a card where they fit
    let lists = if w > 210.0 * k.s { 2 } else { 1 };
    let high = |n: usize| head + n.div_ceil(lists) as f32 * row + 14.0 * k.s;
    let rows = kinds.len().div_ceil(cols);
    let mut card_h = high(16);
    if rows as f32 * card_h + gap < area.height() && yours.is_empty() {
        card_h = (area.height() - gap * (rows - 1) as f32) / rows as f32 - 0.5;
    }
    let mine_h = if yours.is_empty() { 0.0 } else { gap + head + yours.len().div_ceil((area.width() / (118.0 * k.s)).floor().max(1.0) as usize) as f32 * row + 14.0 * k.s };
    let content = rows as f32 * (card_h + gap) - gap + mine_h;
    let current = desk.current;
    let mut tip: Option<String> = None;
    let mut chosen: Option<(bool, usize)> = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ui.set_clip_rect(area);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let (space, back) = ui.allocate_exact_size(vec2(area.width(), content.max(area.height() - 1.0)), Sense::click());
            close |= back.clicked();
            let kk = Look { safe: space.expand(4000.0), ..k };
            let mut entry = |ui: &Ui, b: Rect, e: &Entry, mine: bool, i: usize| {
                let resp = ui.interact(b, ui.id().with(("entry", mine, i)), Sense::click());
                let on = current == Some((mine, i));
                let pt = ui.painter();
                if on {
                    pill(pt, b.shrink2(vec2(0.0, 1.0)), &PILL, 1.0);
                } else if resp.hovered() {
                    pt.rect_filled(b.shrink2(vec2(0.0, 1.0)), 0.5 * b.height(), RAISED);
                }
                let room = b.width() - 14.0 * k.s;
                let col = if on || resp.hovered() { INK } else { mix(INK, DIM, 0.35) };
                text(pt, kk, pos2(b.left() + 8.0 * k.s, b.center().y), Align2::LEFT_CENTER, &e.name, fit(pt, &e.name, k.light(13.0), room), col, room);
                if resp.hovered() {
                    tip = Some(if mine { format!("From your bank “{}”", e.hint) } else { e.hint.clone() });
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    chosen = Some((mine, i));
                }
            };
            for (n, kind) in kinds.iter().enumerate() {
                let at = space.min + vec2((n % cols) as f32 * (w + gap), (n / cols) as f32 * (card_h + gap));
                let b = Rect::from_min_size(at, vec2(w, card_h));
                ui.painter().rect_filled(b, 18.0 * k.s, CARD);
                shape_of_kind(ui, k, pos2(b.right() - 18.0 * k.s, b.top() + 18.0 * k.s), n);
                text(ui.painter(), kk, b.min + vec2(14.0 * k.s, 11.0 * k.s), Align2::LEFT_TOP, kind, k.light(13.0), INK, w);
                let lw = (w - 14.0 * k.s) / lists as f32;
                let per = 16usize.div_ceil(lists);
                let step = ((card_h - head - 10.0 * k.s) / per as f32).min(1.3 * row);
                for (j, (i, e)) in library::factory().iter().enumerate().filter(|(_, e)| e.kind == *kind).enumerate() {
                    let o = b.min + vec2(7.0 * k.s + (j / per) as f32 * lw, head + (j % per) as f32 * step);
                    entry(ui, Rect::from_min_size(o, vec2(lw, step)), e, false, i);
                }
            }
            if !yours.is_empty() {
                let top = space.min.y + rows as f32 * (card_h + gap);
                let b = Rect::from_min_max(pos2(space.min.x, top), pos2(space.max.x, top + mine_h - gap));
                ui.painter().rect_filled(b, 18.0 * k.s, CARD);
                text(ui.painter(), kk, b.min + vec2(14.0 * k.s, 11.0 * k.s), Align2::LEFT_TOP, "Yours", k.light(13.0), INK, w);
                let across = (area.width() / (118.0 * k.s)).floor().max(1.0) as usize;
                let lw = (b.width() - 14.0 * k.s) / across as f32;
                for (i, e) in yours.iter().enumerate() {
                    let o = b.min + vec2(7.0 * k.s + (i % across) as f32 * lw, head + (i / across) as f32 * row);
                    entry(ui, Rect::from_min_size(o, vec2(lw, row)), e, true, i);
                }
            }
        });
    });
    desk.yours = yours;
    if let Some((mine, i)) = chosen {
        desk.choose(ctx, mine, i);
    }
    let said = tip.unwrap_or_else(|| {
        if desk.yours.is_empty() {
            library::folder()
                .map_or_else(String::new, |f| format!("Your own banks (.syx) go to {}", f.display().to_string().replace(&std::env::var("HOME").unwrap_or_default(), "~")))
        } else {
            desk.hint()
        }
    });
    let pt = ui.painter();
    text(pt, k, pos2(body.center().x, body.bottom() - 0.42 * foot), Align2::CENTER_CENTER, &said, fit(pt, &said, k.light(13.5), body.width() - 20.0), DIM, body.width() - 20.0);
    if close {
        desk.browsing = false;
    }
}

/// Each kind has a small sign made of the three shapes.
fn shape_of_kind(ui: &Ui, k: Look, c: egui::Pos2, n: usize) {
    let pt = ui.painter();
    let r = 5.0 * k.s;
    let stops: &[(f32, Color32)] = &[(0.0, DEEP), (0.6, SKY), (1.0, ICE)];
    let f = [Form::Circle, Form::Square, Form::Triangle][n % 3];
    form(pt, f, c, r, 0.0, vec2(-0.7, -0.7), stops, 1.0);
    if n >= 3 {
        let f = [Form::Square, Form::Triangle, Form::Circle][n % 3];
        form_line(pt, f, c - vec2(1.6 * r, 0.0), r, 0.0, 1.2, SKY);
    }
    if n >= 6 {
        form_line(pt, Form::Circle, c - vec2(3.4 * r, 0.0), r, 0.0, 1.2, ICE);
    }
}
