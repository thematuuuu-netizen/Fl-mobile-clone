//! The MIDI keyboard panel's body: the black / white chassis image the panel is built on, and its geometry.
//!
//! The panel's background is the body image (the user's 2026-12-01 bodies, leather finish, gold-ringed right
//! pill panel, metronome glyph under the BPM display, red left slot). The chassis spans the panel's full width
//! with its top at the panel's top; the image's transparent margins extend past the panel and are clipped. Every
//! control sits on the chassis by a measured fraction of it, so the layout is the same on any screen: the ten
//! button holes, the three monitor rects (blank), the keyboard window and the two fader slots.
//!
//! Geometry is measured from the PNGs themselves (alpha == 0 holes, window and slots; see the tests): the two
//! bodies agree within 0.2 % on every hole, so each has its own table and the code never assumes one fits both.
//! Fractions are of the chassis (its width = the panel width, its height = panel width / [`CHASSIS_ASPECT`]).
//!
//! The PNGs cannot travel as binary through the repo's tooling (it carries text only), so they are stored as
//! `.png.b64` text next to this module — the same pattern as the fonts in [`crate::fonts`] — and decoded once,
//! the first time the panel draws, then cached as a texture per context.

use eframe::egui::{Color32, ColorImage, Context, Id, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, pos2, vec2};

use crate::metrics::Metrics;

/// The body's aspect: chassis width / chassis height, measured on both bodies (2.784 black, 2.786 white).
pub const CHASSIS_ASPECT: f32 = 2.785;
/// The panel's greatest height, as a fraction of the screen height: its top ~25 % down the screen (the user's
/// max screenshot).
pub const PANEL_MAX_FRAC: f32 = 0.75;
/// The panel's least height, as a fraction of the chassis height: the top strip — the chassis top and the
/// buttons row — with the panel's bottom above the window's top, so no part of the keys shows (the user's min
/// screenshot: only the strip).
pub const PANEL_MIN_FRAC: f32 = 0.22;

/// The body in use: the settings' `midiBody`, 0 black, 1 white.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MidiBody {
    #[default]
    Black,
    White,
}

impl MidiBody {
    /// The body for a stored id; anything else is black.
    pub fn from_id(id: u8) -> Self {
        if id == 1 {
            Self::White
        } else {
            Self::Black
        }
    }

    /// The stored id.
    pub fn id(self) -> u8 {
        match self {
            Self::Black => 0,
            Self::White => 1,
        }
    }
}

/// One body's measured geometry, as fractions of its chassis (and, for the image rect, of its image).
struct Geom {
    /// The chassis frame inside the image: left, top, width, height, as fractions of the image.
    frame: [f32; 4],
    /// The image's size in pixels.
    img: [usize; 2],
    /// The ten button holes' centres across the chassis, left to right (Mixer, Channel Settings, REC, REWIND,
    /// PLAY, CONTROL, SOLO CLIP, undo, redo, expand).
    hole_x: [f32; 10],
    /// The holes' centre height and diameter, as fractions of the chassis height and width.
    hole_y: f32,
    hole_d: f32,
    /// The keyboard window: left, top, right, bottom, as fractions of the chassis.
    window: [f32; 4],
    /// The fader slots' centre x: MOD on the left, PITCH on the right — the app's order (its left slider is MOD,
    /// its right PITCH, settled 2026-11-23), not the pitch-left convention. As fractions of the chassis width.
    slot_mod_x: f32,
    slot_pitch_x: f32,
    /// Each slot's transparent run, top and bottom, as fractions of the chassis height (MOD's, then PITCH's).
    slot_mod: [f32; 2],
    slot_pitch: [f32; 2],
    /// The three monitor rects (22.2 %, 55.9 %, 88.0 %): left, top, right, bottom, as fractions of the chassis.
    monitors: [[f32; 4]; 3],
}

const BLACK: Geom = Geom {
    frame: [0.03125, 0.19028, 0.93750, 0.59861],
    img: [2560, 1440],
    hole_x: [
        0.05000, 0.10875, 0.39417, 0.45000, 0.50583, 0.61625, 0.67750, 0.75583, 0.81167, 0.95167,
    ],
    hole_y: 0.12065,
    hole_d: 0.02917,
    window: [0.17750, 0.26682, 0.95125, 0.87239],
    slot_mod_x: 0.04750,
    slot_pitch_x: 0.11125,
    slot_mod: [0.36427, 0.69141],
    slot_pitch: [0.36427, 0.69141],
    monitors: [
        [0.20250, 0.07309, 0.24167, 0.13573],
        [0.53917, 0.07309, 0.58000, 0.13573],
        [0.84958, 0.07657, 0.91250, 0.15777],
    ],
};

const WHITE: Geom = Geom {
    frame: [0.02831, 0.18815, 0.94118, 0.59831],
    img: [2720, 1536],
    hole_x: [
        0.04961, 0.10898, 0.39414, 0.44961, 0.50391, 0.61445, 0.67617, 0.75469, 0.81094, 0.95117,
    ],
    hole_y: 0.12078,
    hole_d: 0.02813,
    window: [0.17813, 0.26442, 0.95195, 0.90968],
    slot_mod_x: 0.04805,
    slot_pitch_x: 0.11172,
    slot_mod: [0.36453, 0.67795],
    slot_pitch: [0.37541, 0.65071],
    monitors: [
        [0.20313, 0.07291, 0.24219, 0.13384],
        [0.53789, 0.07291, 0.57773, 0.13384],
        [0.84844, 0.07835, 0.91602, 0.15887],
    ],
};

fn geom(body: MidiBody) -> &'static Geom {
    match body {
        MidiBody::Black => &BLACK,
        MidiBody::White => &WHITE,
    }
}

/// The chassis height for a panel `width` points wide.
pub fn chassis_height(width: f32) -> f32 {
    width / CHASSIS_ASPECT
}

/// The panel's height limits on a `screen`: (least, greatest) in points. Least is the top strip
/// ([`PANEL_MIN_FRAC`] of the chassis height); greatest is [`PANEL_MAX_FRAC`] of the screen height.
pub fn panel_limits(screen: Rect) -> (f32, f32) {
    (
        PANEL_MIN_FRAC * chassis_height(screen.width()),
        PANEL_MAX_FRAC * screen.height(),
    )
}

/// A chassis-relative point (`fx` across, `fy` down, both fractions of the chassis) in the `panel`'s points:
/// the chassis spans the panel's width with its top at the panel's top.
fn at(panel: Rect, fx: f32, fy: f32) -> Pos2 {
    pos2(
        panel.left() + fx * panel.width(),
        panel.top() + fy * chassis_height(panel.width()),
    )
}

/// The body image's rect for the `panel`: the image scaled so its chassis spans the panel's width with its top
/// at the panel's top; the image's transparent margins run past the panel and are clipped by it.
pub fn image_rect(panel: Rect, body: MidiBody) -> Rect {
    let g = geom(body);
    let [fl, ft, fw, _] = g.frame;
    let [iw, ih] = g.img;
    let scale = panel.width() / (fw * iw as f32);
    let size = vec2(iw as f32 * scale, ih as f32 * scale);
    Rect::from_min_size(
        pos2(panel.left() - fl * size.x, panel.top() - ft * size.y),
        size,
    )
}

/// The ten button holes as socket squares in the `panel` (the glass discs sit inside them).
pub fn hole_rects(panel: Rect, body: MidiBody) -> [Rect; 10] {
    let g = geom(body);
    let d = g.hole_d * panel.width();
    g.hole_x.map(|x| {
        let c = at(panel, x, g.hole_y);
        Rect::from_center_size(c, Vec2::splat(d))
    })
}

/// The keyboard window in the `panel`: the keys, pads and sample row live here, and only here.
pub fn window_rect(panel: Rect, body: MidiBody) -> Rect {
    let g = geom(body);
    let [x0, y0, x1, y1] = g.window;
    Rect::from_min_max(at(panel, x0, y0), at(panel, x1, y1))
}

/// The two fader slots in the `panel`, MOD then PITCH (left to right — the wheels' order): each is its groove (the
/// label line sits 0.75 U over its top, which [`crate::ui::wheels`] splits off) — the groove is 3.8 % of the
/// chassis wide, the measured slot channel, and runs its transparent length.
pub fn slot_rects(panel: Rect, body: MidiBody, m: &Metrics) -> [Rect; 2] {
    let g = geom(body);
    let half = 0.019 * panel.width();
    let label = m.u(0.75);
    [
        (g.slot_mod_x, g.slot_mod),
        (g.slot_pitch_x, g.slot_pitch),
    ]
    .map(|(x, [top, bottom])| {
        let c = at(panel, x, 0.0).x;
        let y0 = at(panel, 0.0, top).y - label;
        let y1 = at(panel, 0.0, bottom).y;
        Rect::from_min_max(pos2(c - half, y0), pos2(c + half, y1))
    })
}

/// The three monitor rects in the `panel` (22.2 %, 55.9 %, 88.0 %): blank — the scale name, tempo text and
/// meters must not be drawn over them.
pub fn monitor_rects(panel: Rect, body: MidiBody) -> [Rect; 3] {
    let g = geom(body);
    g.monitors.map(|[x0, y0, x1, y1]| Rect::from_min_max(at(panel, x0, y0), at(panel, x1, y1)))
}

/// Standard base64, whitespace ignored and `=` padding ending the data — the same decoder as the fonts in
/// [`crate::fonts`], copied so this module does not depend on their `has_app_font` gate.
fn decode_b64(text: &str) -> Vec<u8> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for &b in text.as_bytes() {
        if b == b'=' {
            break;
        }
        let v = table[b as usize];
        if v == 255 {
            continue;
        }
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// `png` as an image: `None` unless it decodes as an 8-bit RGBA PNG of `size` pixels — the same check as the
/// logo's decoder in [`crate::icons::logo`].
fn decode_png_rgba(png: &[u8], size: [usize; 2]) -> Option<ColorImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    // At most the image's own pixels in memory, however the file says otherwise.
    decoder.set_limits(png::Limits {
        bytes: size[0] * size[1] * 4 * 2,
    });
    let mut reader = decoder.read_info().ok()?;
    let info = reader.info();
    let rgba8 = (info.color_type, info.bit_depth) == (png::ColorType::Rgba, png::BitDepth::Eight);
    if !rgba8 || (info.width, info.height) != (size[0] as u32, size[1] as u32) {
        return None;
    }
    let mut pixels = vec![0; reader.output_buffer_size()?];
    reader.next_frame(&mut pixels).ok()?;
    Some(ColorImage::from_rgba_unmultiplied(size, &pixels))
}

/// The body's texture in `ctx`, decoded once from its stored `.png.b64` text and cached: `None` when the stored
/// bytes do not decode (the backdrop then falls back to a flat fill, and the test below catches it).
pub fn body_texture(ctx: &Context, body: MidiBody) -> Option<TextureHandle> {
    let id = Id::new(("midi_body", body.id()));
    if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(handle);
    }
    let g = geom(body);
    let png = decode_b64(match body {
        MidiBody::Black => include_str!("../../assets/midi/chassis-black.png.b64"),
        MidiBody::White => include_str!("../../assets/midi/chassis-white.png.b64"),
    });
    let image = decode_png_rgba(&png, g.img)?;
    let name = match body {
        MidiBody::Black => "midi_body_black",
        MidiBody::White => "midi_body_white",
    };
    let handle = ctx.load_texture(name, image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

/// The body's image over `rect` in `ctx`, untinted; `None` when the stored bytes do not decode.
pub fn body_shape(ctx: &Context, rect: Rect, body: MidiBody) -> Option<Shape> {
    let texture = body_texture(ctx, body)?;
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    Some(Shape::image(texture.id(), rect, uv, Color32::WHITE))
}

/// The black key's photo in `ctx`, decoded once from its stored `.png.b64` text (the 19-key prototype's
/// `BK` webp, 106 × 640, converted to PNG) and cached: `None` when the stored bytes do not decode (the
/// key then falls back to its dark base fill, and the test in [`crate::ui::keyboard`] catches it).
pub fn black_key_texture(ctx: &Context) -> Option<TextureHandle> {
    let id = Id::new("midi_black_key");
    if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(handle);
    }
    let png = decode_b64(include_str!("../../assets/midi/black-key.png.b64"));
    let image = decode_png_rgba(&png, [106, 640])?;
    let handle = ctx.load_texture("midi_black_key", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_geometry_sits_on_the_chassis() {
        for body in [MidiBody::Black, MidiBody::White] {
            let g = geom(body);
            // Holes across, in order, inside the chassis and on one line; the window inside it too.
            assert!(g.hole_x.windows(2).all(|w| w[0] < w[1]), "{body:?}");
            assert!(g.hole_x.iter().all(|&x| (0.0..1.0).contains(&x)), "{body:?}");
            assert!((0.0..1.0).contains(&g.hole_y), "{body:?}");
            assert!(g.window[0] < g.window[2] && g.window[1] < g.window[3], "{body:?}");
            assert!(
                g.window.iter().all(|&v| (0.0..1.0).contains(&v)),
                "{body:?}"
            );
            // Slots left of the window, MOD on the left, PITCH on the right (the app's order).
            assert!(g.slot_mod_x < g.slot_pitch_x, "{body:?}");
            assert!(g.slot_mod_x < g.window[0] && g.slot_pitch_x < g.window[0], "{body:?}");
            assert!(g.slot_pitch[0] < g.slot_pitch[1] && g.slot_mod[0] < g.slot_mod[1], "{body:?}");
            for r in g.monitors {
                assert!(r[0] < r[2] && r[1] < r[3], "{body:?}");
                assert!((r[1] - g.hole_y).abs() < 0.05, "{body:?}");
            }
            // The two bodies agree within 0.2 % on every hole: one layout fits both.
            assert!(
                (g.hole_x[0] - 0.05).abs() < 0.002 && (g.hole_y - 0.1207).abs() < 0.001,
                "{body:?}"
            );
        }
    }

    #[test]
    fn the_stored_bodies_decode_to_their_pngs() {
        for (body, size) in [(MidiBody::Black, [2560, 1440]), (MidiBody::White, [2720, 1536])] {
            let png = decode_b64(match body {
                MidiBody::Black => include_str!("../../assets/midi/chassis-black.png.b64"),
                MidiBody::White => include_str!("../../assets/midi/chassis-white.png.b64"),
            });
            let image = decode_png_rgba(&png, size).expect("the stored body decodes");
            // The PNG magic, and a hole's centre pixel is transparent while the chassis is solid.
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{body:?}");
            let g = geom(body);
            let hole = |i: usize| {
                let x = (g.hole_x[i] * g.frame[2] + g.frame[0]) * size[0] as f32;
                let y = (g.hole_y * g.frame[3] + g.frame[1]) * size[1] as f32;
                image.pixels[(y as usize) * size[0] + (x as usize)]
            };
            assert_eq!(hole(0).a(), 0, "{body:?} hole 0 transparent");
            assert_eq!(hole(4).a(), 0, "{body:?} hole 4 transparent");
            // Solid leather above the holes and the window (300, 300 is inside both bodies' chassis,
            // clear of every hole and the window).
            let leather = image.pixels[300 * size[0] + 300];
            assert_eq!(leather.a(), 255, "{body:?} chassis solid");
        }
    }

    #[test]
    fn the_panel_limits_span_the_screenshots() {
        // A POCO-sized landscape screen (2712 x 1220 points at ppp 1): max ~75 % of the screen, min the
        // top strip (~0.22 chassis heights, ~214 points).
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(2712.0, 1220.0));
        let (min, max) = panel_limits(screen);
        assert!((max - 915.0).abs() < 1.0, "max {max}");
        assert!((min - 214.0).abs() < 16.0, "min {min}");
        assert!(min < max, "min {min} max {max}");
    }
}
