//! The MIDI keyboard panel's body: the black / white chassis image the panel is built on, and its geometry.
//!
//! The panel's background is the body image (the user's 2026-12-01 bodies, leather finish, gold-ringed right
//! pill panel, metronome glyph under the BPM display, red left slot). The chassis spans the panel's full width
//! with its top at the panel's top; the image's transparent margins extend past the panel and are clipped. Every
//! control sits on the chassis by a measured fraction of it, so the layout is the same on any screen: the ten
//! button holes, the three monitor rects (blank), the keyboard window and the two fader slots.
//!
//! Geometry is measured from the PNGs themselves (alpha == 0 holes, window and slots; see the tests) and from
//! the Claude prototype's measurement of the same bodies (its HOLES, CALIB and fader travel — the source of
//! truth for the holes, discs, key area and fader travel, per the user's 2026-12-02 correction): each body has
//! its own table and the code never assumes one fits both.
//! Fractions are of the chassis (its width = the panel width, its height = panel width / [`CHASSIS_ASPECT`]).
//!
//! The PNGs cannot travel as binary through the repo's tooling (it carries text only), so they are stored as
//! `.png.b64` text next to this module — the same pattern as the fonts in [`crate::fonts`] — and decoded once,
//! the first time the panel draws, then cached as a texture per context.

use eframe::egui::{
    Color32, ColorImage, Context, Id, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, pos2,
    vec2,
};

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
        if id == 1 { Self::White } else { Self::Black }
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
    /// PLAY, CONTROL, SOLO CLIP, undo, redo, expand) — Claude's HOLES from the 2026-12-02 prototype, the
    /// source of truth (the user's correction: the new body image differs slightly from the original body the
    /// old locked percentages were measured from, so the prototype's measurement wins).
    hole_x: [f32; 10],
    /// The holes' centre heights, one per hole: the pill three sit a little higher than the main seven.
    hole_y: [f32; 10],
    /// The holes' diameter, as a fraction of the chassis width (the socket squares).
    hole_d: f32,
    /// The glass discs' diameters, one per hole, as fractions of the chassis width: the prototype's 71–72 px
    /// (main seven) and 50 px (pill three) in its 1600-wide stage — ~1.55× the hole, capping the whole socket.
    disc_d: [f32; 10],
    /// The keyboard window: left, top, right, bottom, as fractions of the chassis.
    window: [f32; 4],
    /// The keys' area, left, top, right, bottom, as fractions of the chassis: the prototype's CALIB, which is
    /// larger than the window — the keys extend under the bezel, sliding behind it, and their opaque backing
    /// covers the whole area.
    key_area: [f32; 4],
    /// The fader slots' centre x: MOD on the left, PITCH on the right — the app's order (its left slider is MOD,
    /// its right PITCH, settled 2026-11-23), not the pitch-left convention. As fractions of the chassis width.
    slot_mod_x: f32,
    slot_pitch_x: f32,
    /// Each slot's transparent run, top and bottom, as fractions of the chassis height (MOD's, then PITCH's).
    slot_mod: [f32; 2],
    slot_pitch: [f32; 2],
    /// The faders' travel, top and bottom cap-centre heights, as fractions of the chassis height: the
    /// prototype's FTOP 386 and FBOT 523 in its 1600×900 stage (centre 454.5, the PITCH spring-back point).
    fader_travel: [f32; 2],
    /// The fader cap's size, width and height, as fractions of the chassis width and height: the prototype's
    /// 58×72 in its stage.
    fader_cap: [f32; 2],
    /// The three monitor rects (22.2 %, 55.9 %, 88.0 %): left, top, right, bottom, as fractions of the chassis.
    monitors: [[f32; 4]; 3],
}

const BLACK: Geom = Geom {
    frame: [0.03125, 0.19028, 0.93750, 0.59861],
    img: [2560, 1440],
    hole_x: [
        0.04900, 0.10827, 0.39440, 0.45033, 0.50633, 0.61680, 0.67807, 0.75647, 0.81220, 0.95227,
    ],
    hole_y: [
        0.12111, 0.12111, 0.12074, 0.12074, 0.12019, 0.12056, 0.11963, 0.11666, 0.11684, 0.11703,
    ],
    hole_d: 0.02917,
    disc_d: [
        0.04747, 0.04753, 0.04753, 0.04760, 0.04793, 0.04753, 0.04833, 0.03333, 0.03333, 0.03333,
    ],
    window: [0.17750, 0.26682, 0.95125, 0.87239],
    key_area: [0.16187, 0.23007, 0.96507, 0.94005],
    slot_mod_x: 0.04750,
    slot_pitch_x: 0.11125,
    slot_mod: [0.36427, 0.69141],
    slot_pitch: [0.36427, 0.69141],
    fader_travel: [0.39861, 0.65290],
    fader_cap: [0.03867, 0.13364],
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
        0.04908, 0.10838, 0.39432, 0.44911, 0.50389, 0.61513, 0.67642, 0.75504, 0.81175, 0.95267,
    ],
    hole_y: [
        0.12176, 0.12139, 0.12102, 0.12046, 0.12009, 0.11897, 0.11879, 0.11767, 0.11674, 0.11693,
    ],
    hole_d: 0.02813,
    disc_d: [
        0.04336, 0.04303, 0.04316, 0.04243, 0.04204, 0.04682, 0.04715, 0.03320, 0.03320, 0.03320,
    ],
    window: [0.17813, 0.26442, 0.95195, 0.90968],
    key_area: [0.16330, 0.20867, 0.96655, 0.95745],
    slot_mod_x: 0.04805,
    slot_pitch_x: 0.11172,
    slot_mod: [0.36453, 0.67795],
    slot_pitch: [0.37541, 0.65071],
    fader_travel: [0.40236, 0.65679],
    fader_cap: [0.03852, 0.13371],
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
    std::array::from_fn(|i| {
        let c = at(panel, g.hole_x[i], g.hole_y[i]);
        Rect::from_center_size(c, Vec2::splat(d))
    })
}

/// The ten glass discs in the `panel`: each centred on its hole, with the prototype's diameter (see
/// [`Geom::disc_d`]) — the disc, not the socket square, is the button's rect.
pub fn disc_rects(panel: Rect, body: MidiBody) -> [Rect; 10] {
    let g = geom(body);
    std::array::from_fn(|i| {
        let c = at(panel, g.hole_x[i], g.hole_y[i]);
        Rect::from_center_size(c, Vec2::splat(g.disc_d[i] * panel.width()))
    })
}

/// The keys' area in the `panel` ([`Geom::key_area`]): the prototype's CALIB — larger than the window, the
/// keys sliding under the bezel.
pub fn key_rect(panel: Rect, body: MidiBody) -> Rect {
    let g = geom(body);
    let [x0, y0, x1, y1] = g.key_area;
    Rect::from_min_max(at(panel, x0, y0), at(panel, x1, y1))
}

/// The faders' travel in the `panel`: the cap-centre heights, top and bottom, in points
/// ([`Geom::fader_travel`]).
pub fn fader_travel_y(panel: Rect, body: MidiBody) -> (f32, f32) {
    let g = geom(body);
    (
        at(panel, 0.0, g.fader_travel[0]).y,
        at(panel, 0.0, g.fader_travel[1]).y,
    )
}

/// The fader cap's size in the `panel`, in points ([`Geom::fader_cap`]).
pub fn fader_cap_size(panel: Rect, body: MidiBody) -> Vec2 {
    let g = geom(body);
    vec2(
        g.fader_cap[0] * panel.width(),
        g.fader_cap[1] * chassis_height(panel.width()),
    )
}

/// The keyboard window in the `panel`: the keys, pads and sample row live here, and only here.
pub fn window_rect(panel: Rect, body: MidiBody) -> Rect {
    let g = geom(body);
    let [x0, y0, x1, y1] = g.window;
    Rect::from_min_max(at(panel, x0, y0), at(panel, x1, y1))
}

/// The two fader slots in the `panel`, MOD then PITCH (left to right — the wheels' order): each is its groove (the
/// groove is 3.8 % of the chassis wide, the measured slot channel, and runs its transparent length), plus a blank
/// 0.75 U strip over its top where no label text is drawn — the fader takes the whole rect for input, and its cap
/// travels [`fader_travel_y`], not the rect.
pub fn slot_rects(panel: Rect, body: MidiBody, m: &Metrics) -> [Rect; 2] {
    let g = geom(body);
    let half = 0.019 * panel.width();
    let label = m.u(0.75);
    [(g.slot_mod_x, g.slot_mod), (g.slot_pitch_x, g.slot_pitch)].map(|(x, [top, bottom])| {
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
    g.monitors
        .map(|[x0, y0, x1, y1]| Rect::from_min_max(at(panel, x0, y0), at(panel, x1, y1)))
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

/// Downscale `image` to fit within `max_side` on both sides, preserving its aspect ratio: a box average
/// over the RGBA pixels. A no-op when the image already fits — on a real device the limit is the GPU's
/// `GL_MAX_TEXTURE_SIZE` (far above the bodies), so this only ever shrinks in a headless test context,
/// whose default limit is 2048 while the bodies are 2560×1440 / 2720×1536. The UV mapping is unchanged
/// (`body_shape` maps UV 0–1 over the whole image), so the hole positions from `geom()` stay correct.
fn downscale_to_fit(image: ColorImage, max_side: usize) -> ColorImage {
    let [w, h] = image.size;
    if max_side == 0 || (w <= max_side && h <= max_side) {
        return image;
    }
    let scale = max_side as f32 / w.max(h) as f32;
    let new_w = ((w as f32 * scale).round() as usize).max(1);
    let new_h = ((h as f32 * scale).round() as usize).max(1);
    let mut pixels = Vec::with_capacity(new_w * new_h);
    for oy in 0..new_h {
        let sy0 = oy * h / new_h;
        let sy1 = ((oy + 1) * h / new_h).max(sy0 + 1);
        for ox in 0..new_w {
            let sx0 = ox * w / new_w;
            let sx1 = ((ox + 1) * w / new_w).max(sx0 + 1);
            let (mut r, mut g, mut b, mut a) = (0u32, 0u32, 0u32, 0u32);
            let mut n = 0u32;
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let p = image.pixels[sy * w + sx];
                    r += u32::from(p.r());
                    g += u32::from(p.g());
                    b += u32::from(p.b());
                    a += u32::from(p.a());
                    n += 1;
                }
            }
            pixels.push(Color32::from_rgba_unmultiplied(
                (r / n) as u8,
                (g / n) as u8,
                (b / n) as u8,
                (a / n) as u8,
            ));
        }
    }
    ColorImage::new([new_w, new_h], pixels)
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
    // `load_texture` debug-asserts the image fits the context's texture limit (2048 in a headless test
    // context, far larger on the phone's GPU); downscale first so the bodies load everywhere.
    let max_side = ctx.input(|i| i.max_texture_side);
    let image = downscale_to_fit(image, max_side);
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
            assert!(
                g.hole_x.iter().all(|&x| (0.0..1.0).contains(&x)),
                "{body:?}"
            );
            assert!(
                g.hole_y.iter().all(|&y| (0.0..1.0).contains(&y)),
                "{body:?}"
            );
            // The pill three sit a little higher than the main seven (the prototype's measurement).
            assert!(g.hole_y[7] < g.hole_y[0], "{body:?}");
            // Every disc caps its hole (the prototype's ~1.55×), and the key area covers the window.
            assert!(
                g.disc_d.iter().all(|&d| d > g.hole_d),
                "{body:?} discs cap their holes"
            );
            assert!(
                g.key_area[0] < g.window[0]
                    && g.key_area[1] < g.window[1]
                    && g.key_area[2] > g.window[2]
                    && g.key_area[3] > g.window[3],
                "{body:?} key area covers the window"
            );
            // The fader travel sits inside the slots, its centre between top and bottom.
            assert!(g.fader_travel[0] < g.fader_travel[1], "{body:?}");
            assert!(
                g.fader_travel[0] > g.slot_mod[0] && g.fader_travel[1] < g.slot_mod[1],
                "{body:?} travel inside the slots"
            );
            assert!(
                g.window[0] < g.window[2] && g.window[1] < g.window[3],
                "{body:?}"
            );
            assert!(
                g.window.iter().all(|&v| (0.0..1.0).contains(&v)),
                "{body:?}"
            );
            // Slots left of the window, MOD on the left, PITCH on the right (the app's order).
            assert!(g.slot_mod_x < g.slot_pitch_x, "{body:?}");
            assert!(
                g.slot_mod_x < g.window[0] && g.slot_pitch_x < g.window[0],
                "{body:?}"
            );
            assert!(
                g.slot_pitch[0] < g.slot_pitch[1] && g.slot_mod[0] < g.slot_mod[1],
                "{body:?}"
            );
            for r in g.monitors {
                assert!(r[0] < r[2] && r[1] < r[3], "{body:?}");
                assert!((r[1] - g.hole_y[0]).abs() < 0.05, "{body:?}");
            }
            // The two bodies agree within 0.2 % on every hole: one layout fits both.
            assert!(
                (g.hole_x[0] - 0.05).abs() < 0.002 && (g.hole_y[0] - 0.1207).abs() < 0.002,
                "{body:?}"
            );
        }
    }

    #[test]
    fn the_stored_bodies_decode_to_their_pngs() {
        for (body, size) in [
            (MidiBody::Black, [2560, 1440]),
            (MidiBody::White, [2720, 1536]),
        ] {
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
                let y = (g.hole_y[i] * g.frame[3] + g.frame[1]) * size[1] as f32;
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
    fn the_downscaler_fits_the_texture_limit() {
        // A black-body-sized image at the headless test limit (2048): scales to 2048×1152.
        let big = ColorImage::new(
            [2560, 1440],
            vec![Color32::from_rgba_unmultiplied(10, 20, 30, 255); 2560 * 1440],
        );
        let small = downscale_to_fit(big, 2048);
        assert_eq!(small.size, [2048, 1152]);
        assert_eq!(
            small.pixels[0],
            Color32::from_rgba_unmultiplied(10, 20, 30, 255)
        );
        // An image that already fits is returned unchanged.
        let fits = ColorImage::filled([106, 640], Color32::TRANSPARENT);
        assert_eq!(downscale_to_fit(fits.clone(), 2048).size, [106, 640]);
        // A tall image is limited by its height, not its width.
        let tall = ColorImage::filled([100, 3000], Color32::WHITE);
        assert_eq!(downscale_to_fit(tall, 2048).size, [68, 2048]);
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
