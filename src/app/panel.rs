//! The keyboard panel's layout each frame: the panel's height in U by its rules ([`panel_resize`]):
//! - the keyboard settings strip shows a hidden panel as it opens, and raises a too-short one so the strip fits
//!   inside it (the strip floats over the window's top, so it needs the window's top plus the strip's height inside
//!   the panel); it closes itself once the panel is hidden or too short for it to fit.

use eframe::egui;

use crate::metrics::Metrics;
use crate::settings::Settings;
use crate::ui::keyboard_settings::{panel_target, strip_height};
use crate::ui::main_screen::{MainScreen, Regions};
use crate::ui::midi_body::{self, MidiBody};
use crate::ui::panel_resize::{self, Sizes};
use crate::ui::views::Overlay;

/// The regions of `screen` for the keyboard panel (before the rack and the strip go in), and the open strip's height
/// in U (0 while closed). `grabbed`: a hand resize let go this frame, which the panel aims at at once. `strip_n`: the
/// strip's controls for the current channel ([`crate::ui::keyboard_settings::strip_controls`]). The app's settings, its
/// keyboard panel and its overlays are the ones it lays out by.
#[allow(clippy::too_many_arguments)]
pub(super) fn panel_layout(
    ctx: &egui::Context,
    screen: egui::Rect,
    grabbed: Option<Sizes>,
    strip_n: usize,
    s: &mut Settings,
    ms: &mut MainScreen,
    overlays: &mut Vec<Overlay>,
    m: &Metrics,
) -> (Regions, f32) {
    let (u, screen_h) = (m.u(1.0), screen.height());
    let limits = panel_resize::limits(screen);
    let is_strip = |o: &Overlay| matches!(o, Overlay::KeyboardSettings);
    let mut strip = overlays.iter().any(is_strip);
    let strip_u = strip_height(strip_n, screen.width(), m);
    let body = MidiBody::from_id(s.midi_body);
    // The strip floats over the window's top: it fits inside a panel `h` points tall when the panel reaches the
    // window's top plus the strip's height. The window's top is a fixed share of the chassis height (the panel's
    // width), so it does not move with the panel's height.
    let window_top = {
        let panel = egui::Rect::from_min_max(
            egui::pos2(screen.left(), 0.0),
            egui::pos2(screen.right(), screen_h),
        );
        midi_body::window_rect(panel, body).top() - panel.top()
    };
    let strip_fits = |h: f32| h >= window_top + m.u(strip_u);
    if strip && !ms.strip_open {
        // The strip shows a hidden panel as it opens, and raises a too-short one so the strip fits inside it
        // (capped at the panel's maximum).
        ms.panel_hidden = false;
        if !strip_fits(s.preferred_kbd_size * u) {
            let need = window_top + m.u(strip_u);
            s.preferred_kbd_size = (need / u).min(limits.1 / u);
        }
    }
    // A resize let go this frame aims at its settled height at once.
    let preferred = grabbed.map_or(s.preferred_kbd_size, |g| g.preferred / u);
    if strip && (ms.panel_hidden || !strip_fits(preferred * u)) {
        overlays.retain(|o| !is_strip(o));
        strip = false;
    }
    ms.strip_open = strip;
    let target = panel_target(preferred, screen, m);
    // A live height from a taller window (a rotation) is capped at once, not eased down over the screen (#57).
    ms.panel = ms.panel.map(|h| h.min(limits.1));
    let panel_h = ms.panel_h(ctx, target, m);
    let mut regions = Regions::sized(screen, panel_h, m);
    if ms.panel_hidden {
        regions = regions.without_panel();
    }
    (regions, if strip { strip_u } else { 0.0 })
}
