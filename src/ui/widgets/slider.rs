//! Vertical and horizontal sliders.
//! The horizontal one is the vertical one turned on its side: same strips, the track runs left to right.

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, Pos2, Rect, Response, Ui, Vec2, pos2, vec2};

use super::{Control, Law, drag_control, growth, hovered, primary_down_on};
use crate::ui::UiCtx;
use crate::ui::buttons;

/// Alpha of the channel halo around the track while the slider is touched or hovered.
pub(super) const HALO: f32 = 0.4;
/// Width of that halo, in device pixels.
pub(super) const HALO_PX: f32 = 2.0;

/// The track: 3 t thick, centred across the body, inset 0.5 U from both ends of the body along it.
pub(super) fn track(body: Rect, horizontal: bool, t: f32, u: f32) -> Rect {
    let c = body.center();
    if horizontal {
        Rect::from_x_y_ranges(
            body.left() + 0.5 * u..=body.right() - 0.5 * u,
            c.y - 1.5 * t..=c.y + 1.5 * t,
        )
    } else {
        Rect::from_x_y_ranges(
            c.x - 1.5 * t..=c.x + 1.5 * t,
            body.top() + 0.5 * u..=body.bottom() - 0.5 * u,
        )
    }
}

/// The point at fraction `f` of the track's centre line, from its low end (bottom, or left when horizontal).
pub(super) fn point(track: Rect, horizontal: bool, f: f32) -> Pos2 {
    let c = track.center();
    if horizontal {
        Pos2::new(track.left() + f * track.width(), c.y)
    } else {
        Pos2::new(c.x, track.bottom() - f * track.height())
    }
}

/// The channel-coloured fill over the track: from the low end to the value, or from the middle when bipolar.
pub(super) fn fill(track: Rect, horizontal: bool, v: f32, bipolar: bool) -> Rect {
    let from = if bipolar { 0.5 } else { 0.0 };
    let half = if horizontal {
        vec2(0.0, track.height() / 2.0)
    } else {
        vec2(track.width() / 2.0, 0.0)
    };
    Rect::from_two_pos(point(track, horizontal, from), point(track, horizontal, v)).expand2(half)
}

/// Outer thumb radius: 4.5 t at rest, growing to 5.985 t at the far end. The inner disc is 2 t smaller.
fn thumb_radius(growth: f32, t: f32) -> f32 {
    (4.5 + 1.485 * growth) * t
}

/// The thumb's centre and outer radius at value `v`: it sits on the value and grows away from rest (the low end,
/// or the middle when bipolar).
fn thumb(track: Rect, horizontal: bool, v: f32, bipolar: bool, t: f32) -> (Pos2, f32) {
    (
        point(track, horizontal, v),
        thumb_radius(growth(v, bipolar), t),
    )
}

/// A vertical slider: label strip on top, optional value strip at the bottom, the track between.
pub fn v_slider(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
) -> Response {
    slider(ui, cx, c, value, display, false)
}

/// A horizontal slider: the strips of [`v_slider`], with the track running left to right.
pub fn h_slider(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
) -> Response {
    slider(ui, cx, c, value, display, true)
}

/// A vertical fader with a skeuomorphic knob, for the MIDI panel's pitch and mod slots: the same drag law as
/// [`v_slider`] (a drag on the knob moves the value the same way, and the double-tap reset works), but the paint
/// is hardware, not glass — no groove (the body's own slot is the background), no fill line, and a gunmetal cap
/// with grip ridges, a top highlight and a bright indicator line, exactly the prototype's fader: the cap's centre
/// travels `travel` (top at value 1), its size is `cap_size`, and `red_line` is the MOD cap's red centre line.
/// The display value chases the value on the prototype's y spring (resp 0.16, damp 0.72 — stiffness 2040,
/// damping 65 in the app's spring units), so the cap lags the finger a little and PITCH springs back to the
/// centre on release; the value itself snaps at once. While the cap moves it squashes a little along its travel
/// (the prototype's velocity stretch, |v|/2600 clamped to 0.10), and while held it swells 12 % on its own
/// spring (resp 0.3, damp 0.7 — stiffness 580, damping 34).
pub fn v_fader(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    travel: RangeInclusive<f32>,
    cap_size: Vec2,
    red_line: bool,
) -> Response {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (_, body, _) = c.strips(m);
    let len = travel.end() - travel.start();
    let (response, v) = drag_control(
        ui,
        cx,
        c,
        value,
        Law::Track {
            len,
            horizontal: false,
        },
    );
    let painter = ui.painter();
    let down = primary_down_on(ui, &response);
    // The display value on the prototype's y spring. With the animations off it sits at the value, so tests
    // stay deterministic.
    let dv = crate::ui::anim::spring_with(ui.ctx(), c.id.with("y"), v, 2040.0, 65.0);
    let centre_y = travel.end() - dv * len;
    // The cap's velocity, from its last drawn centre: only while the display lags the value — in a test the
    // display is the value, so this stays 0 and the cap keeps its resting size.
    let key = c.id.with("fader_v");
    let dt = ui.ctx().input(|i| i.stable_dt).max(0.0);
    let prev = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(key))
        .unwrap_or(centre_y);
    let vel = if dt > 0.0 && (dv - v).abs() > 1e-4 {
        (centre_y - prev) / dt
    } else {
        0.0
    };
    ui.ctx().data_mut(|d| d.insert_temp(key, centre_y));
    // The prototype's stretch, in its stage pixels: |v|/2600, clamped to 0.10. The app's travel is `len`
    // points where the prototype's is 137 stage pixels, so the scale is 2600 × len/137 points a second.
    let stretch = (vel.abs() / (2600.0 * len / 137.0)).clamp(0.0, 0.10);
    // The press swell on the prototype's scale spring: 1.12 while held, 1 at rest.
    let sc = crate::ui::anim::spring_with(
        ui.ctx(),
        c.id.with("scale"),
        if down { 1.12 } else { 1.0 },
        580.0,
        34.0,
    );
    let size = vec2(
        cap_size.x * sc * (1.0 + 0.4 * stretch),
        cap_size.y * sc * (1.0 - stretch),
    );
    let cap = Rect::from_center_size(pos2(body.center().x, centre_y), size);
    // The cap's corner radius, and the cap's top/bottom at `x`: the corner arc inside the radius, the edge
    // outside it. The gradient and the ridges follow the rounded boundary, so no square corner sticks out.
    let r = 9.0 / 58.0 * cap.width();
    let bounds = |x: f32| -> (f32, f32) {
        let ccx = if x < cap.left() + r {
            cap.left() + r
        } else if x > cap.right() - r {
            cap.right() - r
        } else {
            x
        };
        let dy = (r * r - (x - ccx) * (x - ccx)).max(0.0).sqrt();
        let corner = x < cap.left() + r || x > cap.right() - r;
        (
            if corner {
                cap.top() + r - dy
            } else {
                cap.top()
            },
            if corner {
                cap.bottom() - r + dy
            } else {
                cap.bottom()
            },
        )
    };
    // The ground shadow under the cap: the prototype's soft ellipse, a pill a little wider than the cap, its
    // bottom 7 px (of the prototype's 72 px cap) below the cap's bottom.
    let base = Rect::from_x_y_ranges(
        cap.center().x - 35.0 / 58.0 * cap.width()..=cap.center().x + 35.0 / 58.0 * cap.width(),
        cap.bottom() - 3.0 / 72.0 * cap.height()..=cap.bottom() + 7.0 / 72.0 * cap.height(),
    );
    painter.rect_filled(base, base.height() / 2.0, Color32::from_black_alpha(90));
    // The gunmetal cap: the prototype's seven-stop horizontal gradient (or the theme's two stops disabled),
    // as a mesh whose strips follow the rounded boundary.
    let stops: &[(f32, Color32)] = if c.disabled {
        &[
            (0.0, colors.control_fill.to_color32()),
            (1.0, colors.menu_fill.to_color32()),
        ]
    } else {
        &[
            (0.0, Color32::from_rgb(0x33, 0x36, 0x3c)),
            (0.10, Color32::from_rgb(0x7c, 0x80, 0x87)),
            (0.26, Color32::from_rgb(0x43, 0x46, 0x4c)),
            (0.50, Color32::from_rgb(0x23, 0x25, 0x29)),
            (0.74, Color32::from_rgb(0x43, 0x46, 0x4c)),
            (0.90, Color32::from_rgb(0x83, 0x87, 0x8e)),
            (1.0, Color32::from_rgb(0x2c, 0x2e, 0x33)),
        ]
    };
    let mut mesh = egui::Mesh::default();
    for i in 0..stops.len() - 1 {
        let (t0, c0) = stops[i];
        let (t1, c1) = stops[i + 1];
        let x0 = cap.left() + t0 * cap.width();
        let x1 = cap.left() + t1 * cap.width();
        let (top0, bot0) = bounds(x0);
        let (top1, bot1) = bounds(x1);
        let at = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x0, top0), c0);
        mesh.colored_vertex(pos2(x1, top1), c1);
        mesh.colored_vertex(pos2(x1, bot1), c1);
        mesh.colored_vertex(pos2(x0, bot0), c0);
        mesh.add_triangle(at, at + 1, at + 2);
        mesh.add_triangle(at, at + 2, at + 3);
    }
    painter.add(mesh);
    // The inset shadows: a 1 px white line under the top edge and a 2 px dark strip over the bottom edge,
    // over the flat part only (the corners' arcs carry none of it).
    let top_hi = Rect::from_x_y_ranges(
        cap.left() + r..=cap.right() - r,
        cap.top()..=cap.top() + 1.0,
    );
    painter.rect_filled(top_hi, 0.0, Color32::from_white_alpha(140));
    let bot_lo = Rect::from_x_y_ranges(
        cap.left() + r..=cap.right() - r,
        cap.bottom() - 2.0..=cap.bottom(),
    );
    painter.rect_filled(bot_lo, 0.0, Color32::from_black_alpha(140));
    // The grip ridges: vertical white/black stripe pairs every 7 px (of the prototype's 58 px cap), on the
    // sides only — the prototype's mask keeps them at the edges (full to 18 %, fading to 0 at 30 %) and hides
    // them in the middle. Each stripe is clipped to the cap's rounded boundary at its x.
    let period = 7.0 / 58.0 * cap.width();
    let stripe_w = 2.0 / 58.0 * cap.width();
    let mask = |fx: f32| {
        if fx < 0.18 {
            1.0
        } else if fx < 0.30 {
            1.0 - (fx - 0.18) / 0.12
        } else if fx < 0.70 {
            0.0
        } else if fx < 0.82 {
            (fx - 0.70) / 0.12
        } else {
            1.0
        }
    };
    let mut x = cap.left();
    while x < cap.right() {
        for (off, color) in [
            (0.0, Color32::from_white_alpha(33)),
            (stripe_w, Color32::from_black_alpha(51)),
        ] {
            let sx = x + off;
            let a = mask((sx + stripe_w / 2.0 - cap.left()) / cap.width());
            if a > 0.01 {
                let (top, bot) = bounds(sx + stripe_w / 2.0);
                let stripe = Rect::from_x_y_ranges(sx..=sx + stripe_w, top..=bot);
                painter.rect_filled(stripe, 0.0, color.gamma_multiply(a));
            }
        }
        x += period;
    }
    // The top highlight: a white gradient (α .5 → .05) over a rect inset 6 px at the sides, 5 px at the top,
    // 12 px tall — inside the cap, so its square corners never leave it.
    let hi = Rect::from_x_y_ranges(
        cap.left() + 6.0 / 58.0 * cap.width()..=cap.right() - 6.0 / 58.0 * cap.width(),
        cap.top() + 5.0 / 72.0 * cap.height()..=cap.top() + 17.0 / 72.0 * cap.height(),
    );
    buttons::gradient(
        painter,
        hi,
        Color32::from_white_alpha(128),
        Color32::from_white_alpha(13),
    );
    // The centre line: a vertical white (red for MOD) bar, 5 px wide, inset 9 px top and bottom, with a 1 px
    // dark outline.
    let lw = 5.0 / 58.0 * cap.width();
    let line = Rect::from_x_y_ranges(
        cap.center().x - lw / 2.0..=cap.center().x + lw / 2.0,
        cap.top() + 9.0 / 72.0 * cap.height()..=cap.bottom() - 9.0 / 72.0 * cap.height(),
    );
    painter.rect_filled(
        line.expand(1.0),
        3.0 / 58.0 * cap.width(),
        Color32::from_black_alpha(115),
    );
    painter.rect_filled(
        line,
        3.0 / 58.0 * cap.width(),
        if red_line {
            Color32::from_rgb(0xff, 0x3b, 0x30)
        } else {
            Color32::from_rgb(0xf2, 0xf3, 0xf5)
        },
    );
    response
}

fn slider(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
    horizontal: bool,
) -> Response {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (_, body, _) = c.strips(m);
    let t = m.t();
    let track = track(body, horizontal, t, m.u(1.0));
    let len = if horizontal {
        track.width()
    } else {
        track.height()
    };
    let (response, v) = drag_control(ui, cx, c, value, Law::Track { len, horizontal });
    let painter = ui.painter();
    c.strip_texts(painter, m, v, display);

    let (body_ink, ink) = match c.flat {
        Some(flat) => (flat, flat),
        None if c.disabled => (
            colors.control_fill.to_color32(),
            colors.menu_fill.to_color32(),
        ),
        None => (colors.control_fill.to_color32(), c.channel),
    };
    // iOS style: the track and its fill are pills, rounded by half their short side.
    let pill = if horizontal {
        track.height()
    } else {
        track.width()
    } / 2.0;
    let down = primary_down_on(ui, &response);
    if down || hovered(ui, &response) {
        painter.rect_filled(
            track.expand(HALO_PX / m.ppp()),
            pill,
            c.channel.gamma_multiply(HALO),
        );
    }
    painter.rect_filled(track, pill, body_ink);
    // The fill can be shorter than the pill radius at its ends: never round it past its own half length.
    let filled = fill(track, horizontal, v, c.bipolar);
    let fill_pill = if horizontal {
        pill.min(filled.width() / 2.0)
    } else {
        pill.min(filled.height() / 2.0)
    };
    painter.rect_filled(filled, fill_pill, ink);
    let (center, r) = thumb(track, horizontal, v, c.bipolar, t);
    if c.flat.is_none() && !c.disabled {
        // The iOS glass thumb: a soft shadow, a near-white glass disc, and the channel colour as a lens
        // inside it — the lens takes the colour of the fill it sits on. While the thumb is held it swells a
        // little (a spring, `anim::press_lift`): alive under the finger, quiet at rest.
        let lift = crate::ui::anim::press_lift(ui.ctx(), c.id, down);
        let r = r * (1.0 + 0.05 * lift);
        painter.circle_filled(
            center + vec2(0.0, 0.5 * t),
            r,
            Color32::from_rgba_unmultiplied(0, 0, 0, 90),
        );
        painter.circle_filled(center, r, colors.text.to_color32());
        painter.circle_filled(center, r - 2.0 * t, ink.gamma_multiply(0.85));
    } else {
        painter.circle_filled(center, r, body_ink);
        painter.circle_filled(center, r - 2.0 * t, ink);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
    }

    #[test]
    fn instrument_spec_check_at_u_85() {
        // U = 85 px (t = 6): track 18 × 126 px, thumb 27 / 15 px at rest.
        let body = rect(0.0, 0.0, 100.0, 126.0 + 85.0);
        let tr = track(body, false, 6.0, 85.0);
        assert_eq!(tr, rect(41.0, 42.5, 59.0, 168.5));
        assert_eq!(thumb_radius(0.0, 6.0), 27.0);
        assert_eq!(thumb_radius(0.0, 6.0) - 2.0 * 6.0, 15.0);
        // Turned on its side.
        let body = rect(0.0, 0.0, 126.0 + 85.0, 100.0);
        assert_eq!(track(body, true, 6.0, 85.0), rect(42.5, 41.0, 168.5, 59.0));
    }

    #[test]
    fn thumb_grows_to_5_985_t_at_the_far_end() {
        assert!(near(thumb_radius(1.0, 6.0), 5.985 * 6.0));
        assert!(near(thumb_radius(0.5, 2.0), (4.5 + 1.485 / 2.0) * 2.0));
    }

    #[test]
    fn bipolar_thumbs_grow_symmetrically_from_the_middle() {
        let t = 2.0;
        for (tr, horizontal) in [
            (rect(0.0, 0.0, 4.0, 100.0), false),
            (rect(0.0, 0.0, 100.0, 4.0), true),
        ] {
            let at = |v| thumb(tr, horizontal, v, true, t);
            // At rest in the middle: 4.5 t.
            assert_eq!(at(0.5), (point(tr, horizontal, 0.5), 9.0));
            // A quarter of the range either side: half the growth, the same both ways.
            let (lo, hi) = (at(0.25), at(0.75));
            let half = (4.5 + 1.485 / 2.0) * t;
            assert!(near(lo.1, half) && near(hi.1, half), "{lo:?} {hi:?}");
            assert_eq!(lo.0, point(tr, horizontal, 0.25));
            assert_eq!(hi.0, point(tr, horizontal, 0.75));
            // Full size at both ends.
            assert!(near(at(0.0).1, 5.985 * t) && near(at(1.0).1, 5.985 * t));
            // Unipolar for contrast: rest at the low end, a quarter of the growth at 0.25.
            let (_, r) = thumb(tr, horizontal, 0.25, false, t);
            assert!(near(r, (4.5 + 1.485 / 4.0) * t), "{r}");
            assert_eq!(thumb(tr, horizontal, 0.0, false, t).1, 9.0);
        }
    }

    #[test]
    fn the_thumb_sits_at_the_value_from_the_low_end() {
        let tr = rect(0.0, 0.0, 4.0, 100.0);
        assert_eq!(point(tr, false, 0.0), pos2(2.0, 100.0));
        assert_eq!(point(tr, false, 0.25), pos2(2.0, 75.0));
        assert_eq!(point(tr, false, 1.0), pos2(2.0, 0.0));
        let tr = rect(0.0, 0.0, 100.0, 4.0);
        assert_eq!(point(tr, true, 0.0), pos2(0.0, 2.0));
        assert_eq!(point(tr, true, 0.25), pos2(25.0, 2.0));
        assert_eq!(point(tr, true, 1.0), pos2(100.0, 2.0));
    }

    #[test]
    fn unipolar_fill_runs_from_the_low_end_to_the_value() {
        let tr = rect(0.0, 0.0, 4.0, 100.0);
        assert_eq!(fill(tr, false, 0.25, false), rect(0.0, 75.0, 4.0, 100.0));
        assert_eq!(fill(tr, false, 1.0, false), tr);
        assert_eq!(fill(tr, false, 0.0, false).height(), 0.0);
        let tr = rect(0.0, 0.0, 100.0, 4.0);
        assert_eq!(fill(tr, true, 0.25, false), rect(0.0, 0.0, 25.0, 4.0));
    }

    #[test]
    fn bipolar_fill_runs_from_the_middle_to_the_value() {
        let tr = rect(0.0, 0.0, 4.0, 100.0);
        assert_eq!(fill(tr, false, 0.25, true), rect(0.0, 50.0, 4.0, 75.0));
        assert_eq!(fill(tr, false, 0.75, true), rect(0.0, 25.0, 4.0, 50.0));
        assert_eq!(fill(tr, false, 0.5, true).height(), 0.0);
        let tr = rect(0.0, 0.0, 100.0, 4.0);
        assert_eq!(fill(tr, true, 0.25, true), rect(25.0, 0.0, 50.0, 4.0));
        assert_eq!(fill(tr, true, 1.0, true), rect(50.0, 0.0, 100.0, 4.0));
    }
}
