//! Taking hold of things: a knob of the host's, a value of the sound's.

use super::Ctx;
use super::paint::*;
use crate::dsp::patch::{Field, say};
use crate::params::IkutaroParamsParamId as P;
use egui::{Align2, Color32, CursorIcon, Rect, Response, Sense, Ui, Vec2, pos2, vec2};
use truce::prelude::*;
use truce_core::editor::PluginContextReadF32;

pub fn default_norm(ctx: &Ctx, id: P) -> f64 {
    let raw: u32 = id.into();
    ctx.params().param_infos().into_iter().find(|i| i.id == raw).map_or(0.5, |i| i.range.normalize(i.default_plain))
}

/// How far the pointer has moved. Taking hold needs a few points of travel before it counts as a drag: they are not lost.
fn moved(ui: &Ui, resp: &Response) -> Vec2 {
    if resp.drag_started() { ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map_or(Vec2::ZERO, |(a, b)| b - a) } else { resp.drag_delta() }
}

/// Edits up to two parameters at once, one along each axis: right and up are more. `full` is the travel from end to end.
/// A double click puts them back where they were.
pub fn drag(ui: &Ui, ctx: &Ctx, resp: &Response, x: Option<P>, y: Option<P>, full: Vec2) {
    let slow = if ui.input(|i| i.modifiers.shift) { 6.0 } else { 1.0 };
    let d = moved(ui, resp);
    for (id, by) in [(x, d.x / full.x), (y, -d.y / full.y)] {
        let Some(id) = id else { continue };
        let keep = resp.id.with(("raw", u32::from(id)));
        if resp.drag_started() {
            ctx.begin_edit(id);
            ui.ctx().data_mut(|m| m.insert_temp(keep, ctx.get_param(id)));
        }
        if resp.dragged() && by != 0.0 {
            let was: f32 = ui.ctx().data(|m| m.get_temp(keep)).unwrap_or_else(|| ctx.get_param(id));
            let raw = (was + by / slow).clamp(0.0, 1.0);
            ui.ctx().data_mut(|m| m.insert_temp(keep, raw));
            ctx.set_param(id, f64::from(raw));
        }
        if resp.drag_stopped() {
            ctx.end_edit(id);
        }
        if resp.double_clicked() {
            ctx.automate(id, default_norm(ctx, id));
        }
    }
    if resp.hovered() || resp.dragged() {
        let wheel = ui.input(|i| i.smooth_scroll_delta.y);
        if wheel != 0.0
            && let Some(id) = y.or(x)
        {
            ctx.automate(id, f64::from((ctx.get_param(id) + wheel / 900.0 / slow).clamp(0.0, 1.0)));
        }
        ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
    }
}

pub fn is_on(ctx: &Ctx, id: P) -> bool {
    ctx.get_param(id) > 0.5
}

/// A small pill that is either lit or not.
pub fn chip(ui: &Ui, k: Look, r: Rect, name: &str, on: bool, key: impl std::hash::Hash) -> Response {
    let resp = ui.interact(r, ui.id().with(key), Sense::click());
    let pt = ui.painter();
    let round = 0.5 * r.height();
    if on {
        pill(pt, r, &PILL, 1.0);
    } else {
        pt.rect_filled(r, round, if resp.hovered() { LINE } else { RAISED });
    }
    let room = r.width() - 0.6 * r.height();
    let col = if on || resp.hovered() { INK } else { DIM };
    text(pt, k, r.center(), Align2::CENTER_CENTER, name, fit(pt, name, k.medium(13.0), room), col, room);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// One value of the sound: its name, what it says, and a line for how much. Up or right for more, Shift for one at a time,
/// a double click for what the sound came with; where there are only a few words to choose from, a click for the next.
/// Returns the new value.
pub fn value(ui: &Ui, k: Look, r: Rect, f: &Field, v: u8, home: u8, key: impl std::hash::Hash) -> Option<u8> {
    let resp = ui.interact(r, ui.id().with(key), Sense::click_and_drag());
    let hot = resp.hovered() || resp.dragged();
    let pt = ui.painter();
    if hot {
        pt.rect_filled(r, 8.0 * k.s, RAISED);
    }
    let inner = r.shrink2(vec2(7.0 * k.s, 4.0 * k.s));
    let room = inner.width();
    let small = k.light((0.25 * r.height() / k.s).min(12.0));
    text(pt, k, inner.left_top(), Align2::LEFT_TOP, f.name, fit(pt, f.name, small, room), if hot { INK } else { DIM }, room);
    let said = say(f, v);
    let y = inner.bottom() - 2.0 * k.s;
    let large = k.medium((0.3 * r.height() / k.s).min(15.0));
    text(pt, k, pos2(inner.left(), y - 1.5 * k.s), Align2::LEFT_BOTTOM, &said, fit(pt, &said, large, room), INK, room);
    let (a, b) = (pos2(inner.left(), y), pos2(inner.right(), y));
    pt.line_segment([a, b], egui::Stroke::new(1.5_f32, LINE));
    let at = a.lerp(b, f32::from(v) / f32::from(f.max.max(1)));
    if v > 0 {
        glowing_line(pt, &[a, a.lerp(at, 0.5), at], 2.0, &[(0.0, DEEP), (1.0, if hot { ICE } else { SKY })]);
    }
    if v != home {
        pt.circle_filled(pos2(inner.right() - 2.0, inner.top() + 5.0 * k.s), 2.0 * k.s.min(1.4), SKY);
    }
    step(ui, &resp, v, f.max, home, 150.0 * k.s)
}

/// Up to this many steps, a click is the next one.
const FEW: u8 = 8;

/// The arithmetic of dragging a whole number.
pub fn step(ui: &Ui, resp: &Response, v: u8, max: u8, home: u8, full: f32) -> Option<u8> {
    let keep = resp.id.with("raw");
    let mut new = None;
    if resp.drag_started() {
        ui.ctx().data_mut(|m| m.insert_temp(keep, f32::from(v)));
    }
    if resp.dragged() {
        let d = moved(ui, resp);
        // few steps are further apart, many closer together
        let travel = if max <= FEW {
            26.0 * f32::from(max)
        } else if ui.input(|i| i.modifiers.shift) {
            9.0 * f32::from(max)
        } else {
            full
        };
        let raw = ui.ctx().data(|m| m.get_temp::<f32>(keep)).unwrap_or_else(|| f32::from(v)) + (d.x - d.y) / travel * f32::from(max);
        let raw = raw.clamp(0.0, f32::from(max));
        ui.ctx().data_mut(|m| m.insert_temp(keep, raw));
        new = Some(raw.round() as u8);
    }
    if max <= FEW {
        // one word after another
        if resp.clicked() {
            new = Some(if v >= max { 0 } else { v + 1 });
        }
    } else if resp.double_clicked() {
        new = Some(home);
    }
    if resp.hovered() && !resp.dragged() {
        // one step to a notch of the wheel
        let wheel: f32 = ui.input(|i| {
            i.events
                .iter()
                .map(|e| if let egui::Event::MouseWheel { unit, delta, .. } = e { delta.y / if *unit == egui::MouseWheelUnit::Point { 40.0 } else { 1.0 } } else { 0.0 })
                .sum()
        });
        let left = ui.ctx().data(|m| m.get_temp::<f32>(keep.with("wheel"))).unwrap_or(0.0) + wheel;
        let steps = left.trunc();
        if wheel != 0.0 {
            ui.ctx().data_mut(|m| m.insert_temp(keep.with("wheel"), left - steps));
            new = Some((i32::from(v) + steps as i32).clamp(0, i32::from(max)) as u8);
        }
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
    }
    new.filter(|n| *n != v)
}

/// The plate everything lies on.
pub fn card(ui: &Ui, k: Look, r: Rect, name: &str, value: &str, hot: bool) -> Rect {
    let pt = ui.painter();
    pt.rect_filled(r, 18.0 * k.s, if hot { CARD_HOT } else { CARD });
    let pad = 14.0 * k.s;
    let top = r.top() + 11.0 * k.s;
    let w = r.width() - 2.0 * pad;
    let t = text(pt, k, pos2(r.left() + pad, top), Align2::LEFT_TOP, name, k.light(13.0), INK, w);
    let room = r.right() - pad - t.right() - 8.0;
    if !value.is_empty() && room > 24.0 {
        text(pt, k, pos2(r.right() - pad, top), Align2::RIGHT_TOP, value, fit(pt, value, k.light(13.0), room), if hot { INK } else { DIM }, room);
    }
    Rect::from_min_max(pos2(r.left() + pad, t.bottom() + 6.0 * k.s), pos2(r.right() - pad, r.bottom() - 12.0 * k.s))
}

/// A line icon for the header.
pub fn icon(ui: &Ui, r: Rect, key: &str, hint: &str, draw: impl Fn(&egui::Painter, Color32)) -> bool {
    let resp = ui.interact(r, ui.id().with(key), Sense::click());
    if resp.hovered() {
        ui.painter().circle_filled(r.center(), 0.5 * r.width().min(r.height()), RAISED);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    draw(ui.painter(), if resp.hovered() { INK } else { DIM });
    let clicked = resp.clicked();
    resp.on_hover_text(hint);
    clicked
}
