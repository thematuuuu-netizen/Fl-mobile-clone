//! Real GPU Liquid Glass, ported from sdegenaar/liquid_glass_widgets.
//!
//! The app's glass so far is simulated ([`crate::ui::glass`]): a translucent fill, a border and a top
//! highlight, because egui has no backdrop blur. On Android (and the desktop and the web) the app renders
//! with OpenGL ES through eframe's `glow` backend, so a real refraction shader can run on the phone's GPU:
//! the repo's GLSL, ported line by line, through egui's [`egui::PaintCallback`].
//!
//! How it works, per glass rect:
//!   1. The paint callback runs after the backdrop (the panel, the platter under an indicator) is already in
//!      the framebuffer, so the rect's region — expanded by the refraction's reach — is copied into a texture
//!      (`glCopyTexSubImage2D`): the backdrop the shader refracts.
//!   2. The fragment shader computes the shape's dome normal analytically (the repo's geometry pass, but a
//!      rounded box's SDF is closed-form), bends the backdrop sample with Snell's law at the repo's IOR 1.15,
//!      splits the channels (the repo's CA 0.5), and adds the meniscus band and the subtle top-edge rim light.
//!   3. The shader is one program for every shape (pill, platter, disc): the rect and its corner radius are
//!      uniforms, and the thickness is a uniform too (20 for the segmented indicator, 30 for a platter).
//!
//! The program is compiled once, at startup, from [`HoneydewApp::new`](crate::app::HoneydewApp::new), where
//! the GL context is available (`cc.gl`); [`init`] records whether it compiled. The painting code asks
//! [`glow_available`] each frame: a surface whose GPU glass is not ready paints the simulated glass instead,
//! so a surface is never left undrawn — on iOS (wgpu, no `glow` feature at all) the module compiles to the
//! fallback only. A GL error while drawing marks the GPU failed, and later frames fall back too (a lost
//! context must not leave a hole).

use std::sync::Arc;

use eframe::egui::{self, Painter, Rect};

use crate::theme::ThemeColors;

/// The repo's glass values, as the shader uses them (see [`crate::ui::glass`] for the simulated mapping).
/// IOR 1.15, CA 0.5, light from 135° (upper-left), press brightening ≈ +15 luma over 150 ms in / 60 ms out.
pub const IOR: f32 = 1.15;
/// The segmented indicator's glass thickness, in points (the repo's `indicatorSettings`).
pub const INDICATOR_THICKNESS: f32 = 20.0;
/// A platter's glass thickness, in points (the repo's container `GlassDefaults.thickness`).
pub const PLATTER_THICKNESS: f32 = 30.0;
/// The chromatic split: R at `disp · 1.25`, G at `disp`, B at `disp · 0.75` (CA 0.5, the repo's render pass).
pub const CHROMATIC_ABERRATION: f32 = 0.5;
/// The meniscus darkening band, in points inward from the rim (the repo's render pass).
pub const MENISCUS_BAND: f32 = 4.8;

/// Whether the glow backend is up and the GPU glass compiled ([`init`]): the painting code's gate. On iOS
/// this is never set, so every surface falls back to the simulated glass.
pub fn glow_available(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::new("gpu glass ready")))
        .unwrap_or(false)
        && !gpu_failed()
}

/// [`glow_available`]'s writer, called once at startup (see [`init`]).
fn set_glow_available(ctx: &egui::Context, available: bool) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("gpu glass ready"), available));
}

/// Compile the GPU glass program on `gl` (if any) and record whether it is ready. Call once, from
/// [`HoneydewApp::new`](crate::app::HoneydewApp::new), where `cc.gl` is available; on iOS there is no `gl`
/// and this is never called (the call site is `#[cfg(not(target_os = "ios"))]`).
#[cfg(not(target_os = "ios"))]
pub fn init(ctx: &egui::Context, gl: Option<&eframe::glow::Context>) {
    let ready = match gl {
        Some(gl) => {
            let state = gpu_state();
            let mut state = state.lock();
            // SAFETY: the GL context is current on this thread (eframe created it for this window).
            unsafe { state.init(gl) }
        }
        None => false,
    };
    set_glow_available(ctx, ready);
}

/// The GPU glass program and its backdrop texture, created once by [`init`] and shared by every surface.
#[cfg(not(target_os = "ios"))]
struct GpuGlass {
    program: Option<eframe::glow::Program>,
    texture: Option<eframe::glow::Texture>,
    vao: Option<eframe::glow::VertexArray>,
    vbo: Option<eframe::glow::Buffer>,
    /// The backdrop texture's size, in framebuffer pixels.
    tex_w: i32,
    tex_h: i32,
    /// A GL error while drawing: the GPU path is off, and later frames fall back to the simulated glass.
    failed: bool,
}

#[cfg(not(target_os = "ios"))]
impl GpuGlass {
    fn new() -> Self {
        Self {
            program: None,
            texture: None,
            vao: None,
            vbo: None,
            tex_w: 0,
            tex_h: 0,
            failed: false,
        }
    }

    /// Compiles the shaders and creates the texture and the quad. `true` when the program linked.
    ///
    /// # Safety
    /// The GL context must be current on this thread.
    unsafe fn init(&mut self, gl: &eframe::glow::Context) -> bool {
        use eframe::glow::HasContext as _;

        // SAFETY: every call below is a plain GL call on the current context; the shader sources are
        // well-formed GLSL ES 3.00 (they are checked here, and a failure leaves the program unset).
        unsafe {
            let program = match compile_program(gl, VERTEX_SHADER, FRAGMENT_SHADER) {
                Some(program) => program,
                None => return false,
            };
            let Some(texture) = gl.create_texture().ok() else {
                return false;
            };
            gl.bind_texture(eframe::glow::TEXTURE_2D, Some(texture));
            gl.tex_parameter_i32(
                eframe::glow::TEXTURE_2D,
                eframe::glow::TEXTURE_MIN_FILTER,
                eframe::glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                eframe::glow::TEXTURE_2D,
                eframe::glow::TEXTURE_MAG_FILTER,
                eframe::glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                eframe::glow::TEXTURE_2D,
                eframe::glow::TEXTURE_WRAP_S,
                eframe::glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                eframe::glow::TEXTURE_2D,
                eframe::glow::TEXTURE_WRAP_T,
                eframe::glow::CLAMP_TO_EDGE as i32,
            );
            let Some(vao) = gl.create_vertex_array().ok() else {
                return false;
            };
            let Some(vbo) = gl.create_buffer().ok() else {
                return false;
            };
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(eframe::glow::ARRAY_BUFFER, Some(vbo));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, eframe::glow::FLOAT, false, 0, 0);
            gl.bind_vertex_array(None);
            self.program = Some(program);
            self.texture = Some(texture);
            self.vao = Some(vao);
            self.vbo = Some(vbo);
            true
        }
    }

    /// Copies the framebuffer region behind `rect` into the backdrop texture and draws the glass quad over
    /// it. `info` is the callback's info (its viewport is the NDC mapping for the vertex shader).
    ///
    /// # Safety
    /// The GL context must be current on this thread (egui calls the callback while painting).
    ///
    /// Nine arguments: the GL context and the callback info, plus one value per shader uniform
    /// (`rect`, `radius`, `thickness`, `lift`, `fill_alpha`, `dark`). Grouping them would hide the
    /// 1:1 mapping to the uniforms, so the count is allowed here.
    #[allow(clippy::too_many_arguments)]
    unsafe fn paint(
        &mut self,
        gl: &eframe::glow::Context,
        info: &egui::PaintCallbackInfo,
        rect: Rect,
        radius: f32,
        thickness: f32,
        lift: f32,
        fill_alpha: f32,
        dark: bool,
    ) {
        use eframe::glow::HasContext as _;

        let (Some(program), Some(texture), Some(vao), Some(vbo)) =
            (self.program, self.texture, self.vao, self.vbo)
        else {
            return;
        };
        // SAFETY: every call below is a plain GL call on the current context; the copied region is clamped
        // to the screen, and the texture is (re)allocated to the copied size before the copy.
        unsafe {
            let ppp = info.pixels_per_point;
            let screen_w = info.screen_size_px[0] as i32;
            let screen_h = info.screen_size_px[1] as i32;
            // The refraction pulls backdrop in from outside the rect: the reach is clamped to half the
            // smaller side (the repo's `maxReach`), so the capture expands by that much each way.
            let margin = rect.width().min(rect.height()) * 0.5;
            let cap = rect.expand(margin);
            let x0 = (cap.left() * ppp).round() as i32;
            let y1 = (cap.bottom() * ppp).round() as i32;
            let x1 = (cap.right() * ppp).round() as i32;
            let y0 = (screen_h as f32 - cap.top() * ppp).round() as i32;
            let (x0, y0) = (x0.clamp(0, screen_w), y0.clamp(0, screen_h));
            let (x1, y1) = (x1.clamp(0, screen_w), y1.clamp(0, screen_h));
            let (w, h) = (x1 - x0, y1 - y0);
            if w <= 0 || h <= 0 {
                return;
            }
            // The captured region, in screen points (its top-left is the shader's texture origin).
            let origin = egui::pos2(x0 as f32 / ppp, (screen_h - y1) as f32 / ppp);
            let size = egui::vec2(w as f32 / ppp, h as f32 / ppp);
            if self.tex_w != w || self.tex_h != h {
                gl.bind_texture(eframe::glow::TEXTURE_2D, Some(texture));
                gl.tex_image_2d(
                    eframe::glow::TEXTURE_2D,
                    0,
                    eframe::glow::RGBA as i32,
                    w,
                    h,
                    0,
                    eframe::glow::RGBA,
                    eframe::glow::UNSIGNED_BYTE,
                    eframe::glow::PixelUnpackData::Slice(None),
                );
                self.tex_w = w;
                self.tex_h = h;
            }
            gl.bind_texture(eframe::glow::TEXTURE_2D, Some(texture));
            gl.copy_tex_sub_image_2d(eframe::glow::TEXTURE_2D, 0, 0, 0, x0, y0, w, h);

            // The quad: the glass rect's corners, in screen points (y down).
            let verts: [f32; 8] = [
                rect.left(),
                rect.top(),
                rect.right(),
                rect.top(),
                rect.left(),
                rect.bottom(),
                rect.right(),
                rect.bottom(),
            ];
            gl.bind_buffer(eframe::glow::ARRAY_BUFFER, Some(vbo));
            // SAFETY: an `[f32; 8]` is contiguous with no padding, so its bytes are the vertices.
            // (Already inside the `unsafe` block above, so no second block is needed.)
            let bytes = std::slice::from_raw_parts(
                verts.as_ptr() as *const u8,
                verts.len() * std::mem::size_of::<f32>(),
            );
            gl.buffer_data_u8_slice(
                eframe::glow::ARRAY_BUFFER,
                bytes,
                eframe::glow::DYNAMIC_DRAW,
            );
            gl.use_program(Some(program));
            let uniform = |name: &str| gl.get_uniform_location(program, name);
            if let Some(loc) = uniform("uBackdrop") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            gl.active_texture(eframe::glow::TEXTURE0);
            gl.bind_texture(eframe::glow::TEXTURE_2D, Some(texture));
            if let Some(loc) = uniform("uTexOrigin") {
                gl.uniform_2_f32(Some(&loc), origin.x, origin.y);
            }
            if let Some(loc) = uniform("uTexSize") {
                gl.uniform_2_f32(Some(&loc), size.x, size.y);
            }
            if let Some(loc) = uniform("uRect") {
                gl.uniform_4_f32(
                    Some(&loc),
                    rect.left(),
                    rect.top(),
                    rect.width(),
                    rect.height(),
                );
            }
            if let Some(loc) = uniform("uRadius") {
                gl.uniform_1_f32(Some(&loc), radius);
            }
            if let Some(loc) = uniform("uThickness") {
                gl.uniform_1_f32(Some(&loc), thickness);
            }
            if let Some(loc) = uniform("uLift") {
                gl.uniform_1_f32(Some(&loc), lift);
            }
            if let Some(loc) = uniform("uFill") {
                gl.uniform_1_f32(Some(&loc), fill_alpha);
            }
            if let Some(loc) = uniform("uDark") {
                gl.uniform_1_f32(Some(&loc), if dark { 1.0 } else { 0.0 });
            }
            if let Some(loc) = uniform("uViewport") {
                gl.uniform_4_f32(
                    Some(&loc),
                    info.viewport.left(),
                    info.viewport.top(),
                    info.viewport.width(),
                    info.viewport.height(),
                );
            }
            // The GL viewport and scissor, from the callback's own info (the painter set them for the
            // callback's clip; restoring them here keeps the draw inside it).
            let vp = |r: Rect| {
                let x = (r.left() * ppp).round() as i32;
                let y = (screen_h as f32 - r.bottom() * ppp).round() as i32;
                let w = (r.width() * ppp).round() as i32;
                let h = (r.height() * ppp).round() as i32;
                (x, y, w, h)
            };
            let (vx, vy, vw, vh) = vp(info.viewport);
            gl.viewport(vx, vy, vw, vh);
            let (sx, sy, sw, sh) = vp(info.clip_rect);
            gl.scissor(sx, sy, sw, sh);
            gl.enable(eframe::glow::BLEND);
            gl.blend_func(eframe::glow::SRC_ALPHA, eframe::glow::ONE_MINUS_SRC_ALPHA);
            gl.bind_vertex_array(Some(vao));
            gl.draw_arrays(eframe::glow::TRIANGLE_STRIP, 0, 4);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            if gl.get_error() != eframe::glow::NO_ERROR {
                self.failed = true;
            }
        }
    }
}

/// The shared GPU glass state, behind a lock so the paint callback (which runs on the paint thread) can use
/// it. `OnceLock`: the app has one window, and the state is created once at startup.
#[cfg(not(target_os = "ios"))]
fn gpu_state() -> Arc<egui::mutex::Mutex<GpuGlass>> {
    use std::sync::OnceLock;

    static STATE: OnceLock<Arc<egui::mutex::Mutex<GpuGlass>>> = OnceLock::new();
    STATE
        .get_or_init(|| Arc::new(egui::mutex::Mutex::new(GpuGlass::new())))
        .clone()
}

/// Whether a GL error while drawing has switched the GPU path off (later frames fall back).
fn gpu_failed() -> bool {
    #[cfg(not(target_os = "ios"))]
    {
        gpu_state().lock().failed
    }
    #[cfg(target_os = "ios")]
    {
        false
    }
}

/// Compiles `vertex` + `fragment` into a program, logging the error and returning `None` on failure.
///
/// # Safety
/// The GL context must be current on this thread.
#[cfg(not(target_os = "ios"))]
unsafe fn compile_program(
    gl: &eframe::glow::Context,
    vertex: &str,
    fragment: &str,
) -> Option<eframe::glow::Program> {
    use eframe::glow::HasContext as _;

    // SAFETY: plain GL calls on the current context; a compile or link failure deletes the objects and
    // returns `None`, so no half-built program escapes.
    unsafe {
        let program = gl.create_program().ok()?;
        let compile = |kind: u32, source: &str| -> Option<eframe::glow::Shader> {
            let shader = gl.create_shader(kind).ok()?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if gl.get_shader_compile_status(shader) {
                Some(shader)
            } else {
                eprintln!(
                    "glass_gpu: shader failed: {}",
                    gl.get_shader_info_log(shader)
                );
                gl.delete_shader(shader);
                None
            }
        };
        let vs = compile(eframe::glow::VERTEX_SHADER, vertex)?;
        let fs = compile(eframe::glow::FRAGMENT_SHADER, fragment)?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if gl.get_program_link_status(program) {
            Some(program)
        } else {
            eprintln!(
                "glass_gpu: link failed: {}",
                gl.get_program_info_log(program)
            );
            gl.delete_program(program);
            None
        }
    }
}

/// Paints a glass rect over `rect` with corners `radius`: the GPU refraction where it is ready, the
/// simulated glass ([`crate::ui::glass::paint_glass`]) elsewhere. `thickness` is the repo's glass thickness
/// for this surface (20 for the segmented indicator, 30 for a platter); `lift` is the press spring's output
/// (0 at rest, 1 pressed), which brightens the glass from within.
pub fn paint_gpu_glass_rect(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    colors: &ThemeColors,
    thickness: f32,
    lift: f32,
) {
    if !glow_available(painter.ctx()) {
        crate::ui::glass::paint_glass(painter, rect, radius, colors);
        return;
    }
    #[cfg(not(target_os = "ios"))]
    {
        let state = gpu_state();
        let fill_alpha = colors.glass_fill().a;
        let dark = colors.is_dark();
        let callback = egui::PaintCallback {
            rect,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                let gl = painter.gl();
                let mut state = state.lock();
                // The glass rect in screen points: the callback's viewport is the same rect with the
                // layer's transform applied (the menu's opening slide), so the shader, the quad and
                // the backdrop copy all agree in screen space.
                let screen_rect = rect.translate(info.viewport.min - rect.min);
                // SAFETY: egui calls the callback while painting, with the GL context current.
                unsafe {
                    state.paint(
                        gl,
                        &info,
                        screen_rect,
                        radius,
                        thickness,
                        lift,
                        fill_alpha,
                        dark,
                    );
                }
            })),
        };
        painter.add(callback);
    }
    #[cfg(target_os = "ios")]
    {
        // Unreachable: `glow_available` is never set on iOS (no `gl` at startup).
        let _ = (rect, radius, thickness, lift);
        crate::ui::glass::paint_glass(painter, rect, radius, colors);
    }
}

/// Paints a glass disc over `center` with radius `r`: the GPU refraction where it is ready, the simulated
/// disc ([`crate::ui::glass::paint_glass_disc`]) elsewhere. A disc is a square rect with a half-width
/// corner radius, so the same rounded-box shader draws it.
pub fn paint_gpu_glass_disc(
    painter: &Painter,
    center: egui::Pos2,
    r: f32,
    colors: &ThemeColors,
    thickness: f32,
    lift: f32,
) {
    let rect = Rect::from_center_size(center, egui::vec2(2.0 * r, 2.0 * r));
    if !glow_available(painter.ctx()) {
        crate::ui::glass::paint_glass_disc(painter, center, r, colors);
        return;
    }
    paint_gpu_glass_rect(painter, rect, r, colors, thickness, lift);
}

/// The vertex shader: the quad's corners in screen points (y down), mapped to clip space through the
/// callback viewport's `[-1, +1]` (see [`egui::PaintCallbackInfo::viewport`]).
#[cfg(not(target_os = "ios"))]
const VERTEX_SHADER: &str = r#"
#version 300 es
in vec2 aPos;
uniform vec4 uViewport;
out vec2 vPos;
void main() {
    vPos = aPos;
    vec2 clip = (aPos - uViewport.xy) / uViewport.zw * 2.0 - 1.0;
    clip.y = -clip.y;
    gl_Position = vec4(clip, 0.0, 1.0);
}
"#;

/// The fragment shader: the repo's glass, in one pass, for a rounded box.
///
/// The SDF is the rounded box's; the dome normal is the repo's geometry pass (`n_cos` from the SDF over the
/// thickness, `normalXY = grad · n_cos`); the refraction is the repo's render pass (Snell at IOR 1.15, the
/// height from the circular-arc dome profile, `baseHeight = thickness · 8`, the reach clamped to half the
/// smaller side); the channels split ±25 % (CA 0.5); the meniscus darkens a ~4.8 pt band inside the rim; the
/// rim is only the subtle top-edge light from 135° — never a full ring. The resting fill is the theme's glass
/// fill mixed over the refraction; a press lifts it by ≈ +15 luma.
#[cfg(not(target_os = "ios"))]
const FRAGMENT_SHADER: &str = r#"
#version 300 es
precision highp float;
precision highp sampler2D;

uniform sampler2D uBackdrop;
uniform vec2 uTexOrigin;
uniform vec2 uTexSize;
uniform vec4 uRect;
uniform float uRadius;
uniform float uThickness;
uniform float uLift;
uniform float uFill;
uniform float uDark;
uniform vec4 uViewport;
in vec2 vPos;
out vec4 fragColor;

float sdRoundBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

vec2 sampleUV(vec2 d) {
    vec2 s = vPos + d;
    return vec2((s.x - uTexOrigin.x) / uTexSize.x, 1.0 - (s.y - uTexOrigin.y) / uTexSize.y);
}

void main() {
    vec2 center = uRect.xy + 0.5 * uRect.zw;
    vec2 halfSize = 0.5 * uRect.zw;
    vec2 p = vPos - center;
    float sd = sdRoundBox(p, halfSize, uRadius);
    float edge = 1.0 - smoothstep(-1.0, 1.0, sd);
    if (edge <= 0.001) discard;

    float th = uThickness;
    float n_cos = clamp((th + sd) / th, 0.0, 1.0);
    float e = 0.5;
    vec2 grad = vec2(
        sdRoundBox(p + vec2(e, 0.0), halfSize, uRadius) - sdRoundBox(p - vec2(e, 0.0), halfSize, uRadius),
        sdRoundBox(p + vec2(0.0, e), halfSize, uRadius) - sdRoundBox(p - vec2(0.0, e), halfSize, uRadius)
    ) / (2.0 * e);
    grad /= max(length(grad), 1e-4);
    vec2 nXY = grad * n_cos;
    float nZ = sqrt(max(0.0, 1.0 - dot(nXY, nXY)));
    vec3 N = vec3(nXY, nZ);

    float t = clamp(-sd / th, 0.0, 1.0);
    float height = sqrt(t * (2.0 - t)) * th;

    vec3 refr = refract(vec3(0.0, 0.0, -1.0), N, 1.0 / 1.15);
    float refractLen = (height + th * 8.0) / max(abs(refr.z), 1e-4);
    vec2 disp = refr.xy * refractLen;
    float maxReach = 0.5 * min(uRect.z, uRect.w);
    float dl = length(disp);
    if (dl > maxReach) disp *= maxReach / dl;

    float ca = 0.5 * 0.5;
    vec3 col;
    col.r = texture(uBackdrop, clamp(sampleUV(disp * (1.0 + ca)), 0.0, 1.0)).r;
    col.g = texture(uBackdrop, clamp(sampleUV(disp), 0.0, 1.0)).g;
    col.b = texture(uBackdrop, clamp(sampleUV(disp * (1.0 - ca)), 0.0, 1.0)).b;

    float men = smoothstep(0.0, 2.0, -sd) * (1.0 - smoothstep(4.8, 9.6, -sd));
    col *= 1.0 - 0.12 * men;

    vec2 lightDir = vec2(-0.7071, -0.7071);
    float rimBand = smoothstep(0.0, 2.0, -sd) * (1.0 - smoothstep(6.0, 14.0, -sd));
    float rim = pow(max(dot(normalize(nXY + vec2(1e-4)), lightDir), 0.0), 2.0);
    col += vec3(1.0) * rim * rimBand * 0.12;

    col = mix(col, vec3(1.0), uFill);
    col += vec3(1.0) * uLift * 0.15 * mix(1.0, 0.5, uDark);

    fragColor = vec4(col, edge);
}
"#;
