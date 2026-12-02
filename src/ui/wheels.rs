//! The pitch and mod faders in the body's slots (placed by [`crate::ui::midi_body::slot_rects`]).
//!
//! Each is a skeuomorphic vertical fader ([`crate::ui::widgets::v_fader`]) with no label text: the user reads
//! the slots by colour (the left slot is red, MOD; the right is dark, PITCH), so no `MOD` / `PITCH` text is
//! drawn. The fader keeps its drag law and the double-tap reset — no glass, no groove of its own (the body's slot
//! is the background). They show the current channel's values and report their moves; the app applies them
//! ([`Wheels`]): PITCH is channel param 4, the pitch wheel, and MOD param 8, MIDI CC 1. There is no toggle for them:
//! the body image always shows the slots, so a toggle would be a bug.
//!
//! - The cap's centre travels `travel` (the prototype's FTOP..FBOT, converted by [`crate::ui::midi_body`]),
//!   and its size is `cap` (the prototype's 58×72 cap, converted the same way); both slots share the one travel
//!   and the one cap size. MOD's centre line is red, PITCH's white.
//! - A long press opens only `Reset`: the CC link items stay disabled for the channel's own MIDI CC params, so they are
//!   left out (the CTRL menu still has `Add automation track`).
//! - Without a channel to play (the master alone), they are disabled, as the keys are.

use std::ops::RangeInclusive;

use eframe::egui::{Color32, Id, Rect, Ui, Vec2};

use crate::ui::UiCtx;
use crate::ui::widgets::{Control, ParamMenu, v_fader};

/// The channel params the wheels drive: the pitch wheel and MIDI CC 1.
pub const PITCH: i32 = 4;
pub const MOD: i32 = 8;

/// What the wheels did this frame: the values they set, in order (a PITCH release sends its last value, then 0.5),
/// and the param of the one pressed, which becomes the recent control.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wheels {
    pub moves: Vec<(i32, f32)>,
    pub pressed: Option<i32>,
}

/// Draws the `MOD` and `PITCH` faders in `rects` (left to right) at `values` (MOD's, PITCH's) in the channel
/// colour `channel`, with no label text over them, and returns what they did. `enabled`: there is a channel to play.
/// The caps' centres travel `travel` and are `cap` big; MOD's centre line is red, PITCH's white.
///
/// Eight arguments: the UI context and the two faders' geometry, values and look, one value each. The two
/// faders share one function because they are drawn and driven identically; splitting them would duplicate
/// the whole body, so the count is allowed here.
#[allow(clippy::too_many_arguments)]
pub fn wheels(
    ui: &mut Ui,
    cx: &UiCtx,
    rects: [Rect; 2],
    channel: Color32,
    values: [f32; 2],
    enabled: bool,
    travel: RangeInclusive<f32>,
    cap: Vec2,
) -> Wheels {
    let mut out = Wheels::default();
    for ((rect, mut v), (name, param, default)) in rects
        .into_iter()
        .zip(values)
        .zip([("MOD", MOD, 0.0), ("PITCH", PITCH, 0.5)])
    {
        let control = Control {
            menu: ParamMenu::Unbound,
            disabled: !enabled,
            ..Control::new(Id::new(("wheel", name)), rect, "", channel, default)
        };
        let response = v_fader(ui, cx, &control, &mut v, travel.clone(), cap, param == MOD);
        if enabled && response.is_pointer_button_down_on() && ui.input(|i| i.pointer.any_pressed())
        {
            out.pressed = Some(param);
        }
        if response.changed() {
            out.moves.push((param, v));
        }
        // PITCH springs back: its value, then 0.5 at once (no animation). MOD stays. The cap's own spring
        // back to the centre is the fader's display spring (see [`v_fader`]).
        if param == PITCH && (response.drag_stopped() || response.clicked()) {
            if out.moves.last() != Some(&(param, v)) {
                out.moves.push((param, v));
            }
            out.moves.push((param, 0.5));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::offscreen::Offscreen;
    use eframe::egui::{Event, PointerButton, Pos2, Shape, pos2, vec2};

    /// The wheels 2 U wide and 5 U tall at the left of a 1170-point screen, under a 1.75 U bar.
    fn rects() -> [Rect; 2] {
        let top = 540.0 - 5.0 * 32.0 - 0.5 * 32.0;
        [0.0, 64.0].map(|x| Rect::from_min_size(pos2(x, top), vec2(64.0, 160.0)))
    }

    /// The cap-centre travel in a slot: inset 40 points from each end of the slot (the cap's half-height plus
    /// margin), so the cap stays inside the slot at both ends.
    fn travel(rect: Rect) -> RangeInclusive<f32> {
        rect.top() + 40.0..=rect.bottom() - 40.0
    }

    /// The cap size: 0.85 of the slot wide and 1 U tall, as before.
    fn cap_size() -> Vec2 {
        vec2(0.85 * 64.0, 32.0)
    }

    /// The cap's centre y in `rect` at value `v`: the travel's bottom at 0, its top at 1.
    fn cap_y(rect: Rect, v: f32) -> f32 {
        let t = travel(rect);
        t.end() - v * (t.end() - t.start())
    }

    fn run(
        rig: &mut Offscreen,
        values: &mut [f32; 2],
        events: Vec<Event>,
    ) -> (Wheels, Vec<String>) {
        let mut out = Wheels::default();
        let rects = rects();
        let shapes = rig.frame(events, &mut |ui, cx| {
            out = wheels(
                ui,
                cx,
                rects,
                Color32::RED,
                *values,
                true,
                travel(rects[0]),
                cap_size(),
            );
        });
        for &(param, v) in &out.moves {
            values[usize::from(param == PITCH)] = v;
        }
        let texts = Offscreen::texts(&shapes).into_iter().map(|t| t.0).collect();
        (out, texts)
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    #[test]
    fn the_wheels_draw_no_mod_or_pitch_labels() {
        // The slots are read by colour (red MOD, dark PITCH): no label text over the faders.
        let mut rig = Offscreen::new();
        let rects = rects();
        let shapes = rig.frame(vec![], &mut |ui, cx| {
            wheels(
                ui,
                cx,
                rects,
                Color32::RED,
                [0.0, 0.5],
                true,
                travel(rects[0]),
                cap_size(),
            );
        });
        let texts = Offscreen::texts(&shapes);
        assert!(
            !texts.iter().any(|(t, _)| t == "MOD" || t == "PITCH"),
            "no MOD/PITCH labels: {texts:?}"
        );
    }

    #[test]
    fn pitch_follows_the_drag_and_springs_to_the_middle_on_release_and_mod_stays() {
        let [mod_rect, pitch_rect] = rects();
        let mut rig = Offscreen::new();
        let mut values = [0.0, 0.5];
        // PITCH: pressed on its cap (the travel's middle) and dragged up 40 points.
        let thumb = pos2(pitch_rect.center().x, cap_y(pitch_rect, 0.5));
        run(&mut rig, &mut values, vec![Event::PointerMoved(thumb)]);
        let (pressed, _) = run(&mut rig, &mut values, vec![button(thumb, true)]);
        assert_eq!(pressed.pressed, Some(PITCH));
        let up = thumb - vec2(0.0, 40.0);
        run(&mut rig, &mut values, vec![Event::PointerMoved(up)]);
        assert!(values[1] > 0.6, "{values:?}");
        // Let go: its value goes out again, then 0.5.
        let (out, _) = run(&mut rig, &mut values, vec![button(up, false)]);
        let last = out.moves.iter().rev().take(2).copied().collect::<Vec<_>>();
        assert_eq!(last[0], (PITCH, 0.5));
        assert_eq!(last[1].0, PITCH);
        assert!(last[1].1 > 0.6);
        assert_eq!(values[1], 0.5);
        // MOD: dragged up from its cap at the travel's bottom, it keeps its value when let go.
        let low = pos2(mod_rect.center().x, cap_y(mod_rect, 0.0));
        run(&mut rig, &mut values, vec![Event::PointerMoved(low)]);
        let (pressed, _) = run(&mut rig, &mut values, vec![button(low, true)]);
        assert_eq!(pressed.pressed, Some(MOD));
        run(
            &mut rig,
            &mut values,
            vec![Event::PointerMoved(low - vec2(0.0, 50.0))],
        );
        let (out, _) = run(
            &mut rig,
            &mut values,
            vec![button(low - vec2(0.0, 50.0), false)],
        );
        assert!(out.moves.iter().all(|&(p, _)| p == MOD));
        assert!(values[0] > 0.3, "{values:?}");
        // A double tap resets MOD to 0.
        for _ in 0..2 {
            run(&mut rig, &mut values, vec![button(low, true)]);
            run(&mut rig, &mut values, vec![button(low, false)]);
        }
        assert_eq!(values[0], 0.0);
    }

    #[test]
    fn disabled_wheels_take_nothing() {
        let mut rig = Offscreen::new();
        let thumb = rects()[1].center();
        let mut out = Wheels::default();
        for events in [
            vec![Event::PointerMoved(thumb)],
            vec![button(thumb, true)],
            vec![Event::PointerMoved(thumb - vec2(0.0, 40.0))],
            vec![button(thumb - vec2(0.0, 40.0), false)],
        ] {
            rig.frame(events, &mut |ui, cx| {
                let rects = rects();
                let o = wheels(
                    ui,
                    cx,
                    rects,
                    Color32::RED,
                    [0.0, 0.5],
                    false,
                    travel(rects[0]),
                    cap_size(),
                );
                out.moves.extend(o.moves);
                out.pressed = out.pressed.or(o.pressed);
            });
        }
        assert_eq!(out, Wheels::default());
    }

    #[test]
    fn the_fader_knobs_are_rectangular_caps_not_glass_discs() {
        // The knobs are gunmetal caps (a gradient mesh over a rectangular cap), not the glass slider's discs: no
        // circles are painted at all. Each cap is `cap_size`, centred on its value along the travel: MOD (0.0)
        // at the travel's bottom, PITCH (0.5) at its middle. The rects are 64 wide, 160 tall, the travel inset
        // 40 from each end (U = 32).
        let mut rig = Offscreen::new();
        let rects = rects();
        let shapes = rig.frame(vec![], &mut |ui, cx| {
            wheels(
                ui,
                cx,
                rects,
                Color32::RED,
                [0.0, 0.5],
                true,
                travel(rects[0]),
                cap_size(),
            );
        });
        assert!(
            !shapes.iter().any(|s| matches!(s.shape, Shape::Circle(_))),
            "no glass discs"
        );
        let meshes: Vec<Rect> = shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
                _ => None,
            })
            .collect();
        // One mesh per cap is the cap's gradient (the other meshes are the caps' top highlights, smaller):
        // the mesh whose bounds are the cap's rect.
        let near =
            |a: Rect, b: Rect| (a.min - b.min).length() < 0.01 && (a.max - b.max).length() < 0.01;
        let cap = |cx: f32, cy: f32| Rect::from_center_size(pos2(cx, cy), cap_size());
        let expected = [
            cap(32.0, cap_y(rects[0], 0.0)),
            cap(96.0, cap_y(rects[1], 0.5)),
        ];
        let caps: Vec<Rect> = meshes
            .into_iter()
            .filter(|r| expected.iter().any(|e| near(*r, *e)))
            .collect();
        assert_eq!(caps.len(), 2, "{caps:?} vs {expected:?}");
        for e in expected {
            assert!(caps.iter().any(|&r| near(r, e)), "{caps:?} vs {e:?}");
        }
    }
}
