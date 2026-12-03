//! The keyboard panel's hand resize and tap toggle, and the piano's scroll zone over the panel's button bar and
//! settings strip (the scroll and fling follow the editors' scroll law).
//!
//! - The grab follows the primary pointer (the mouse, or the first finger) from a press in the zone: the bar band
//!   and the strip, less the strip's `Velocity` and `Timing` knobs. The press must land in the panel's own layer,
//!   under no overlay or popup. A button there still takes its tap; a drag that starts on it is the grab's.
//! - The first axis past its calm distance decides what the touch does: more than 1 U vertically resizes, more than
//!   0.5 U horizontally (the scroller's calm zone) scrolls the keys, only from a press in the scroll zone and only while
//!   the drag is mostly sideways (|dx| > |dy|), so that a wobbly upward drag still resizes. The move
//!   that crosses 1 U only starts the resize, so the panel does not jump; the moves after it resize.
//! - egui gathers a frame's moves into one delta, so the last move event is the last frame whose pointer moved.
//! - A fling runs the scroller's law in points: v ← 0.9·v, then the keys move by v, stopping under 0.001 or at an end of
//!   their range. Any touch-down in the panel stops it (as in the mixer), a key's among them.
//! - The sizes are kept in U ([`crate::settings::Settings`]), not in pixels, so that the panel keeps its
//!   size in U across UI scales.
//! - The panel is the body ([`crate::ui::midi_body`]): its height runs between the top strip (the chassis top and
//!   the buttons row, [`midi_body::PANEL_MIN_FRAC`] of the chassis height) and 75 % of the screen (its top ~25 % down
//!   it). A height kept from a taller window is capped at every layout.
//! - No zoom in the panel: the fixed body is never resized by a pinch or a wheel. A pinch does nothing there; the
//!   wheel over the scroll zone scrolls the keys sideways by its delta in points (a vertical wheel scrolls them too,
//!   the piano being horizontal), and stops a fling. The zoom is opt-in ([`PanelGrab::track`]'s `allow_zoom`): the
//!   keyboard in pickers keeps its pinch and wheel zoom, which is not the panel.

use eframe::egui::{Id, Pos2, Rect, Sense, Ui, Vec2};

use crate::metrics::Metrics;
use crate::ui::gesture;
use crate::ui::main_screen::TRANSPORT_H;
use crate::ui::midi_body;
use crate::ui::scroller::{WHEEL_FLOOR, WHEEL_ZOOM};

/// The vertical travel, in U, past which a grab resizes.
const RESIZE_U: f32 = 1.0;
/// The least open height over the least height, in U: a let-go height under min + 0.75 U collapses to the top strip.
pub const OPEN_MIN: f32 = 0.75;
/// A let-go height follows the last move this many times over: h' = h − 10·Δy.
const THROW: f32 = 10.0;
/// The least last move, in U, that flings the keys, and the fling's speed kept per frame.
const FLING_MIN_U: f32 = 0.125;
const DECAY: f32 = 0.9;

/// The bar band's height (the transport bar alone, one row of 1.75 U): trunc(1.75 U) px, in points. The bar is
/// always one row: the buttons live in the body's holes, not in the bar.
pub fn collapsed(m: &Metrics) -> f32 {
    (m.u_px() * TRANSPORT_H).trunc() / m.ppp()
}

/// The panel's height limits on a `screen`: (least, greatest) — least the top strip, greatest 75 % of the screen
/// ([`midi_body::panel_limits`]).
pub fn limits(screen: Rect) -> (f32, f32) {
    midi_body::panel_limits(screen)
}

/// The height a resize let go at `h` settles at, after a last move of `last_dy` points, between the limits
/// (least `min`, greatest `max`): h' = h − 10·Δy within [min, max]; max when h' is within the bar height `c` of it,
/// min when h' is under min + 0.75 U, else h'.
pub fn released(h: f32, last_dy: f32, (min, max): (f32, f32), c: f32, m: &Metrics) -> f32 {
    let thrown = (h - THROW * last_dy).clamp(min, max);
    if thrown > max - c {
        max
    } else if thrown < min + m.u(OPEN_MIN) {
        min
    } else {
        thrown
    }
}

/// The tap toggle's height (the bar's empty space, the strip's, `toggleKeyboardPanel`): the top strip (0, snapped up
/// to min) while the `preferred` height is over the least height `min`, else the restore height max(`recent`, min +
/// 0.75 U); either through the release snap ([`released`]). All in points. "Over" is by more than half a device
/// pixel: a height kept in U comes back a hair off the strip's own.
pub fn toggled(preferred: f32, recent: f32, (min, max): (f32, f32), c: f32, m: &Metrics) -> f32 {
    let target = if (preferred - min) * m.ppp() > 0.5 {
        0.0
    } else {
        recent.max(min + m.u(OPEN_MIN))
    };
    released(target, 0.0, (min, max), c, m)
}

/// What the panel's sizes become, in points: the preferred height, and the recent one when it changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub preferred: f32,
    pub recent: Option<f32>,
}

impl Sizes {
    /// The sizes after a resize settles at `h`: the recent height too while `h` is over the least height `min`.
    pub fn settled(h: f32, min: f32) -> Self {
        Self {
            preferred: h,
            recent: (h > min).then_some(h),
        }
    }
}

/// Where a grab may start.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    /// The button bar and the settings strip (none while it is closed).
    pub bar: Rect,
    pub strip: Rect,
    /// The strip's knobs, where no grab starts.
    pub knobs: Vec<Rect>,
}

impl Zone {
    fn grabs(&self, p: Pos2) -> bool {
        (self.bar.contains(p) || self.strip.contains(p))
            && !self.knobs.iter().any(|k| k.contains(p))
    }

    /// The scroll zone is the grab zone: the bar and the strip run the panel's full width, so any grab there may
    /// scroll the keys sideways (the faders sit in the body's slots, outside this zone, and take their own drags).
    fn scrolls(&self, p: Pos2) -> bool {
        self.grabs(p)
    }
}

/// What a grab does, decided by its first axis past its calm distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Calm,
    Resize,
    Scroll,
}

#[derive(Clone, Copy, Debug)]
struct Touch {
    origin: Pos2,
    mode: Mode,
    /// It went down in the scroll zone.
    scrolls: bool,
    /// The pointer's travel in the last frame it moved.
    last: Vec2,
}

/// The tap toggle over `zone`: a tap (calm, released within 0.3 s) that no button took. Call it before the bar's buttons
/// are drawn: under them, a drag-only layer keeps drags from a view drawn under a tall panel, and the click layer over it
/// takes only the taps no button takes.
pub fn tap(ui: &Ui, zone: &Zone, m: &Metrics) -> bool {
    let id = Id::new("keyboard_panel_grab");
    let rect = zone.bar.union(zone.strip);
    ui.interact(rect, id.with("drags"), Sense::drag());
    let mut background = ui.interact(rect, id, Sense::click());
    gesture::press(ui, &mut background, m, Vec2::length).tap
}

/// The grab's state between frames, and the keys' fling.
#[derive(Clone, Debug, Default)]
pub struct PanelGrab {
    touch: Option<Touch>,
    /// The keys' fling, in points a frame (the keys move by it: `left −= fling`).
    pub fling: f32,
}

/// What the grab did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grabbed {
    /// The panel grows by this many points now (a resize under way; negative shrinks it).
    pub grow: f32,
    /// A resize was let go: its last move's y travel, for [`released`].
    pub released: Option<f32>,
    /// The keys follow the finger by this many points (`left −= scroll`), or fling by it.
    pub scroll: f32,
    /// The keys zoom by this factor, anchored at this x — only when the grab allows zoom (the keyboard in pickers);
    /// the panel never sets it.
    pub zoom: Option<(f32, f32)>,
}

impl PanelGrab {
    /// A resize is under way: the panel follows the finger, not its preferred height.
    pub fn resizing(&self) -> bool {
        self.touch.is_some_and(|t| t.mode == Mode::Resize)
    }

    /// The touch scrolls the keys: it left the calm zone sideways.
    pub fn scrolling(&self) -> bool {
        self.touch.is_some_and(|t| t.mode == Mode::Scroll)
    }

    /// A touch is down that has left neither calm distance yet.
    pub fn calm(&self) -> bool {
        self.touch.is_some_and(|t| t.mode == Mode::Calm)
    }

    /// One frame of the grab over `zone` (the last frame's, so that a resize lays the panel out in the frame it moves):
    /// the pointer's drags and the wheel, read from the input with no widget. `covered`: an overlay lies over the
    /// pointer. Any touch-down stops the fling. The tap is [`tap`]'s. `allow_zoom` is the keyboard in pickers only: a
    /// pinch there zooms the keys, and the wheel over the scroll zone zooms them too; the panel passes false, so a
    /// pinch does nothing and the wheel scrolls the keys sideways instead.
    pub fn track(
        &mut self,
        ui: &Ui,
        zone: &Zone,
        covered: bool,
        m: &Metrics,
        allow_zoom: bool,
    ) -> Grabbed {
        let mut out = Grabbed::default();
        let (pressed, down, origin, pos, delta, wheel, zoom, multi, hover) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.primary_down(),
                p.press_origin(),
                p.interact_pos(),
                p.delta(),
                i.raw_scroll_delta,
                i.zoom_delta_2d().x,
                i.multi_touch().is_some(),
                p.hover_pos(),
            )
        });
        let ours = |p: Pos2| ui.ctx().layer_id_at(p).is_none_or(|l| l == ui.layer_id());
        // The fling runs from the frame after the release on.
        let coasting = self.touch.is_none();
        if pressed {
            self.fling = 0.0;
            self.touch = origin
                .filter(|&p| !covered && zone.grabs(p) && ours(p))
                .map(|p| Touch {
                    origin: p,
                    mode: Mode::Calm,
                    scrolls: zone.scrolls(p),
                    last: Vec2::ZERO,
                });
        }
        if let Some(t) = &mut self.touch {
            if down {
                if delta != Vec2::ZERO {
                    t.last = delta;
                }
                let travel = pos.unwrap_or(t.origin) - t.origin;
                match t.mode {
                    _ if multi => {}
                    Mode::Calm if travel.y.abs() > m.u(RESIZE_U) => t.mode = Mode::Resize,
                    Mode::Calm
                        if t.scrolls
                            && travel.x.abs() > m.u(gesture::CALM_U)
                            && travel.x.abs() > travel.y.abs() =>
                    {
                        t.mode = Mode::Scroll
                    }
                    Mode::Calm => {}
                    Mode::Resize => out.grow = -delta.y,
                    Mode::Scroll => out.scroll = delta.x,
                }
                // Two fingers that went down in the scroll zone zoom the keys, where the grab allows it.
                if allow_zoom && multi && t.scrolls && zoom != 1.0 {
                    out.zoom = Some((zoom, pos.unwrap_or(t.origin).x));
                }
            } else {
                let t = self.touch.take().expect("matched above");
                match t.mode {
                    Mode::Resize => out.released = Some(t.last.y),
                    Mode::Scroll
                        if t.last.x.abs() > m.u(FLING_MIN_U)
                            && crate::ui::anim::inertia(ui.ctx()) =>
                    {
                        self.fling = t.last.x
                    }
                    _ => {}
                }
            }
        }
        // The wheel over the scroll zone: where the grab allows zoom it zooms the keys (the scroller's wheel law:
        // points per key ← ·1/(1 − 0.001·dy), the divisor kept above 0.05); in the panel it scrolls them sideways
        // by its delta in points — a vertical wheel scrolls them too, the piano being horizontal. Either stops a
        // fling. A pinch does nothing in the panel.
        if let Some(p) = hover.filter(|&p| !covered && zone.scrolls(p) && ours(p)) {
            if allow_zoom {
                let dy = if ui.input(|i| i.modifiers.command) {
                    0.0
                } else {
                    wheel.y
                };
                // The scroller's wheel law: points per key ← ·1/(1 − 0.001·dy), the divisor kept above 0.05.
                let wheel_zoom = 1.0 / (1.0 - WHEEL_ZOOM * dy).max(WHEEL_FLOOR);
                let factor = wheel_zoom * if multi { 1.0 } else { zoom };
                if factor != 1.0 {
                    self.fling = 0.0;
                    out.zoom = Some((factor, p.x));
                }
            } else {
                let d = if wheel.x != 0.0 { wheel.x } else { wheel.y };
                if d != 0.0 {
                    self.fling = 0.0;
                    out.scroll = d;
                }
            }
        }
        if coasting && self.touch.is_none() && self.fling != 0.0 {
            self.fling *= DECAY;
            if self.fling.abs() < 0.001 {
                self.fling = 0.0;
            }
            out.scroll = self.fling;
            ui.ctx().request_repaint();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::DEFAULT_UI_SCALE;

    fn metrics(ppp: f32) -> Metrics {
        Metrics::from_pixels_per_point(ppp, DEFAULT_UI_SCALE)
    }

    #[test]
    fn a_let_go_height_follows_its_last_move_ten_times_and_snaps_to_the_limits() {
        for ppp in [1.0, 2.0] {
            let m = metrics(ppp);
            let (u, screen) = (
                m.u(1.0),
                Rect::from_min_size(Pos2::ZERO, Vec2::new(540.0, 540.0)),
            );
            let (min, max) = limits(screen);
            let c = collapsed(&m);
            // The limits: least 0.22 chassis heights, greatest 75 % of the screen.
            assert!((max - 0.75 * 540.0).abs() < 1e-3, "max {max}");
            assert!((min - 0.22 * 540.0 / 2.785).abs() < 1e-3, "min {min}");
            assert_eq!(c, (1.75 * m.u_px()).trunc() / ppp);
            // Still: h' = h; the last move 3 points up throws it 30 points taller.
            assert_eq!(released(8.0 * u, 0.0, (min, max), c, &m), 8.0 * u);
            assert_eq!(released(8.0 * u, -3.0, (min, max), c, &m), 8.0 * u + 30.0);
            // Within the bar height of the greatest: greatest.
            assert_eq!(released(max - c + 1.0, 0.0, (min, max), c, &m), max);
            assert_eq!(released(max - c, 0.0, (min, max), c, &m), max - c);
            // Under min + 0.75 U: the least; at it, it stays.
            assert_eq!(released(min + 0.75 * u - 0.5, 0.0, (min, max), c, &m), min);
            assert_eq!(
                released(min + 0.75 * u, 0.0, (min, max), c, &m),
                min + 0.75 * u
            );
            // The toggle: an open panel collapses to the least; a collapsed one opens to the recent height, at
            // least min + 0.75 U.
            assert_eq!(toggled(min + 1.0 / ppp, 7.0 * u, (min, max), c, &m), min);
            assert_eq!(toggled(min, 7.0 * u, (min, max), c, &m), 7.0 * u);
            assert_eq!(toggled(min, 0.0, (min, max), c, &m), min + 0.75 * u);
            assert_eq!(toggled(min, 900.0, (min, max), c, &m), max);
        }
    }

    #[test]
    fn a_collapsed_panel_kept_in_u_reopens_at_every_density_and_ui_scale() {
        // The settings keep sizes in U: the bar alone comes back as c / U · U, which may land an ulp off c (at
        // 150 % DPI and 110 % scale, U = 53 px).
        for ppp in [1.0, 1.25, 1.5, 2.0, 2.75, 3.0] {
            for factor in [60, 75, 90, 100, 110, 125, 150, 175, 200] {
                let m = Metrics::from_pixels_per_point(ppp, factor);
                let (u, c) = (m.u(1.0), collapsed(&m));
                let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(2000.0, 2000.0));
                let (min, max) = limits(screen);
                let back = m.u(c / u);
                // The restore height is max(recent, min + 0.75 U): at small scales 7 U is under that least open
                // height (the 2000-wide screen's least is ~158), so it comes back as min + 0.75 U, not 7 U.
                assert_eq!(
                    toggled(back, 7.0 * u, (min, max), c, &m),
                    (7.0 * u).max(min + m.u(OPEN_MIN)),
                    "ppp {ppp}, scale {factor}"
                );
                // And a panel a pixel over the least still collapses to it.
                let over = m.u((min + 1.0 / ppp) / u);
                assert_eq!(toggled(over, 7.0 * u, (min, max), c, &m), min, "ppp {ppp}");
            }
        }
    }
}
