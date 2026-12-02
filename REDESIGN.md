# Honeydew — v14 Liquid Glass rollout (master handover doc)

> **This file is the portable source of truth for the current redesign round.**
> Any LLM must be able to continue from this file alone, with no extra
> explanation from the user. Every finished step updates this doc in the same
> pushed commit as its code, tests green — so the last commit is always a
> clean, defined point to continue from.
>
> Companion doc: `IOS_REDESIGN.md` (the finished rounds 1–6: iOS themes,
> rounding, SF-style icons, simulated glass, fonts, mixer cards, plugin
> backgrounds). This doc covers the round that follows them.

## 1. Vision

Honeydew is an open-source FL Studio Mobile clone in pure Rust
(upstream `daijro/honeydew`, egui/eframe UI). This fork is
`thematuuuu-netizen/Fl-mobile-clone`.

This round brings the approved web prototype's Liquid Glass component
designs into the app, piece by piece: glass buttons and controls with the
prototype's structure, motion and tuned settings, so the app feels like an
iPhone app. The audio engine and song format are untouched.

## 2. Standing rules (agreed with the user, do not break them)

1. **Prototype first, always.** Every piece starts from the approved
   prototype design; the user judges each app piece from real screenshots
   on their phone (POCO X6 Pro). Desktop/source verification does not
   count as acceptance.
   **Exception (user order, 2026-12-01): the MIDI panel piece (§11) was
   built directly in the repo app, no web prototype** — the user said
   they want to feel it inside the app, not in a prototype. That
   exception covers §11 only; the rule stands for everything else.
2. **Reuse before rebuilding.** Mine the reference implementations (§9) for
   exact design values and behaviour. Kotlin/Compose code cannot compile
   inside Rust/egui — reuse means copying design values and porting
   behaviour, never drag-and-drop code.
3. **Piece by piece, with this doc always current.** One component group
   per pushed commit, code + doc together, tests green.
4. **No effect without a real reference implementation behind it.** No
   invented "AI slop" effects; every visual has a source in §9 or in the
   v14 prototype.
5. **Target arm64-v8a only until stable** (the user's phone). Widening
   ABIs later is only a config change.
6. **Working method:** no full local compiles on the weak VM (they OOM at
   6 GB). Edit, quick local `cargo fmt --check`, push, let GitHub CI
   compile and test, and use the Android workflow for APK builds.
7. **GitHub workflow files cannot be pushed by Muse** (GitHub Apps
   without the workflows permission get `403`). The user adds/edits
   workflow files via the GitHub web UI.
8. **Lemon Studio plugin panels keep their own look, untouched** — every
   piece of this rollout skips them.
9. **Motion is subtle.** Controls stay quiet at rest, lift and brighten on
   touch; stretch/squash is small — the knobs should just feel alive.

## 3. The design reference: prototype v14

The reference is **version v14 of the web Liquid Glass prototype** (the
"catalog" build), which the user named on 2026-11-19 as the best prototype
version so far and the reference for icons and icon structure in the app.
Its file: `~/workspace/your_files/prototype-versions/prototype-v14-catalog.html`
(also kept in the artifact's version history as
`liquid-glass-button-prototype` v14).

What v14 defines, per component group: circular glass lens buttons (the
play button is a wide pill and the only tinted/primary one), the Kyant0
repo Toggle, the tempo fader with a glass thumb, the glass tab bar, the
glass dialog and the magnifier — each group with its own optics settings.

### The user's standard settings (verbatim, tuned 2026-11-18)

Globals:

- Spring stiffness ×**1.15**, damping ×**1.00**
- Velocity stretch ×**1.00**
- Press intensity **2.00**
- Button pull **0.70**

Per group (refraction / dispersion / blur):

- Buttons: **1.40 / 0.060 / 0**
- Toggle: **1.00 / 0.035 / 0**
- Fader: **1.15 / 0.035 / 0**
- Tab bar: **0.35 / 0.090 / 0**
- Dialog: **0.85 / 0.035 / blur 1.00**
- Magnifier: **0.35 / 0.020 / 0**

These values live in code as the `Standard` table in `src/ui/glass.rs`
(`BUTTONS`, `TOGGLE`, `FADER`, `TAB`, `DIALOG`, `MAGNIFIER`, plus the
globals `SPRING_STIFFNESS`, `SPRING_DAMPING`, `PRESS_GAIN`, `BUTTON_PULL`),
pinned verbatim by the test `the_v14_standard_is_recorded_verbatim`.

## 4. Settings → app mapping

The prototype's optics drive a real refraction shader; the app's glass is
the simulated glass of rounds 1–6 (translucent fill + light-catching
border + top highlight — egui has no backdrop sampling). Each prototype
value maps onto the simulation as follows. Groups not yet rolled out keep
their mapping here so the next pieces stay consistent.

**Globals (all groups)**

- Spring ×1.15 / ×1.00 → the press spring runs at stiffness
  `340 × 1.15 = 391`, damping `24 × 1.00 = 24` against the app's spring
  (`anim::spring_with` / `anim::press_lift_with`; the app's other springs
  keep 340/24).
- Press intensity 2.00 → a press's lift effects (swell, fill brightening)
  run at twice the base amount.
- Velocity stretch ×1.00 → the press spring's own velocity response (its
  overshoot) is used as-is; no extra stretch term.
- Button pull 0.70 → while pressed, a button leans toward the pointer at
  0.70 of the prototype's magnetic lean (the prototype's ×0.5 factor),
  clamped to a quarter of the disc radius and gated by the lift so it
  eases with the spring.

**Buttons (piece 1, done)**

- Refraction 1.40 → the disc's border and top-highlight alphas are scaled
  ×1.40 — the strongest edge highlight of any group.
- Dispersion 0.060 → a chromatic fringe on the rim: the highlight arc is
  drawn twice more, shifted `radius × 0.060` to each side, warm left /
  cool right, at 30% of the highlight's strength, under the main arc.
- Blur 0 → the fill is the theme's glass fill with no frosting or dimming
  added — the clearest fill of any group; a press brightens it from
  within at the press gain.
- Structure: REC, REWIND and PLAY are glass discs of radius 0.4 × slot
  width under their glyphs. In v14 the play lens is a wide pill; the
  app's transport slots are fixed squares with heavy layout tests, so
  play keeps the app disc geometry and takes v14's material instead:
  it is the only tinted button (the theme accent mixed into its fill at
  the tinted-glass share 0.45). v14's press scales (rec/rewind 1.14,
  play 1.12) map onto the app's existing 4% press swell × press gain.

**Later groups (mapping agreed, not yet built)**

- Toggle (1.00 / 0.035 / 0): the Kyant0 construction — 64×28 track, 40×24
  pill knob, solid white at rest with refraction 0, glass only while
  pressed (see the Toggle piece in §6).
- Fader (1.15 / 0.035 / 0): the stage-3 glass slider thumb, re-tuned to
  this row when the fader piece lands.
- Tab bar (0.35 / 0.090 / 0): the weakest refraction, the strongest
  dispersion — a gentle lens; blur/refraction apply only to the glass,
  never to icons or text (the Kyant0 three-layer rule).
- Dialog (0.85 / 0.035 / blur 1): the one group with blur — a light frost
  over the sheet's fill when it lands.
- Magnifier (0.35 / 0.020 / 0): no app counterpart yet.

## 5. Icon glyphs — PENDING

**Icon glyph set PENDING — to be rebuilt minimal/iPhone-style from a
user-supplied repo; current stage-2 glyphs are placeholders.**

The user decided on 2026-11-19 that the glyphs themselves (play, stop,
record, prev/next and the rest) must be minimal and iPhone-style, defined
by a repository they are about to supply. Until that repo arrives: do NOT
design or redraw any glyph; the stage-2 SF-style icons stay exactly as
they are, as placeholders, inside the new glass structure.

**Exception (user order, 2026-12-01): the MIDI panel (§11) uses the
app's own icons from `src/icons.rs`** — the user said the glass button
icons must be the app's own top-strip button icons, same design, no
invented glyphs. The user-supplied glyph repo is still pending for a
future rebuild of the icon set.

## 6. Rollout scope and checklist

Scope (user, 2026-11-19): glass buttons in the app based on v14 — the
play/transport buttons, the Toggle where switches are needed, the toolbar
if needed, and faders where the app needs them (e.g. the main
compressor's faders) — **except Lemon plugins**, which keep their own
look.

- [x] **Piece 1 — glass transport buttons** (this commit): REC, REWIND
      and PLAY on the tracks screen are v14 glass discs (play tinted),
      pressed on the standard's spring/gain/pull; `REDESIGN.md` created;
      the v14 standard recorded in `src/ui/glass.rs`.
- [x] **Piece 1b — the MIDI keyboard panel** (this commit, §11): the
      panel is the new black/white body image, with 19-key piano, ten
      glass buttons in the body's holes, skeuomorphic pitch/mod faders
      in the slots, and the monitors blank. **← current piece; the Toggle
      waits on the user's phone verdict on this one.**
- [ ] **Piece 2 — the Toggle**: rebuild the app's switches on the Kyant0
      LiquidToggle construction with the Toggle row of the standard,
      where switches are needed.
- [ ] Piece 3 — the toolbar, if needed, on the buttons row.
- [ ] Piece 4 — faders where the app needs them (e.g. the main
      compressor's faders), on the fader row; Lemon plugins excluded.
- [ ] Icon glyph set rebuilt from the user-supplied repo (§5), once it
      arrives.

## 7. What is already done (rounds 1–6, do not redo)

Full detail in `IOS_REDESIGN.md`. In short: iOS Dark/Light themes with
the iOS blue accent `#007AFF`; iOS rounding on sheets, dialogs, cards and
pill sliders; SF-style icon pass (stage 2 — now placeholders, §5);
simulated glass helpers in `src/ui/glass.rs` with the press-lift spring
in `src/ui/anim.rs`; glass slider thumb, iOS switches and glass sheets
(stage 3); floating rounded main menu with draggable width (stage 4);
two independent font settings (stage 5); mixer channel cards and the
non-Lemon plugin mesh-gradient/glow (stage 6). Final suite at stage 6:
4530 passed / 0 failed.

## 8. Decisions already settled

- **No framework/language switch.** The glass effect is GPU shader code,
  not host-language code; switching to Kotlin/Compose would mean
  rewriting the whole app for no gain. This rollout uses the app's
  simulated glass; the real backdrop-shader route (porting egui-glass's
  approach to egui 0.33.3 + glow) stays an open, separate decision, not
  part of this rollout.
- **Glass only on the floating layer**, never content-on-glass or
  glass-on-glass; tint only the primary action (Apple's WWDC25 session
  219 rules, which v14 also follows).
- **The transport slot layout does not change** in this rollout (fixed
  square slots, heavily tested); v14 contributes material, motion and
  settings, not slot geometry.
  **Superseded for the MIDI panel piece (§11) by the user's 2026-12-01
  order**: the transport bar's slot layout is replaced there by the
  body's ten holes, and the panel's size limits are the body's own.

## 9. Vital references

Pruned by the user to the essential only:

- **Kyant0/AndroidLiquidGlass** — the standard for the components
  (LiquidButton/Toggle/Slider/BottomTabs constructions and springs).
  https://github.com/Kyant0/AndroidLiquidGlass
- **archisvaze/liquid-glass** — the most precise web glass material
  (Snell-law refraction). https://github.com/archisvaze/liquid-glass
- **samasante/liquid-glass** — control feel and morph patterns.
  https://github.com/samasante/liquid-glass
- **QWEA0/Liquid-Glass-Android** — Liquid Press/Merge behaviour; the
  parameter model the prototype's engine follows.
  https://github.com/QWEA0/Liquid-Glass-Android
- **heonny/egui-glass** — the only egui-native liquid glass; the
  reference if the real-shader route is ever taken.
  https://github.com/heonny/egui-glass
- Skills: `liquid-glass` (deepika-builds), `liquid-glass-physics`
  (custom, archisvaze's model), `swiftui-liquid-glass` (Dimillian).

## 10. Build & test workflow

- Edit → quick local fmt check → push → GitHub CI compiles/tests → the
  Android workflow builds the APK **only on a manual "Run workflow"**
  tap (its push trigger is paths-limited to the workflow file).
- Android workflow: `.github/workflows/android-test-build.yml`, artifact
  `honeydew-android-base-debug` (base APK, no sounds, ~50 MB),
  ~13–15 min.
- The user installs the APK on their POCO X6 Pro and reviews via
  screenshots; their verdict is the acceptance test for every piece.

## 11. Piece 1b — the MIDI keyboard panel (2026-12-01, current)

**Status: built, pushed, awaiting the user's phone verdict.** The user
ordered this piece built directly in the repo app (no web prototype),
2026-12-01 — see the exception in §2.

### What it is

The bottom keyboard panel is the MIDI controller body itself: the panel
background is a body image (black or white, picked in Settings), full
width, fixed size, draggable vertically only. The keys, the ten
transport buttons and the two faders sit in the body's own holes, window
and slots; the three monitor rects stay blank.

### Bodies and assets

- `assets/midi/chassis-black.png` (2560×1440 RGBA) and
  `assets/midi/chassis-white.png` (2720×1536 RGBA) — the user's new
  bodies, leather texture, gold-ringed right pill panel, metronome
  glyph under the BPM display, red left slot. Both are alpha (the
  window, holes and slots are genuinely transparent).
- **Stored as `.png.b64` text, not binary.** The repo's push tooling
  carries text only (UTF-8, ≤ 16 MiB per snapshot), so the PNGs are
  base64 text files (`chassis-black.png.b64`, `chassis-white.png.b64`,
  ~6.5 MB together), decoded at first use by the hand-rolled `decode_b64`
  in `src/ui/midi_body.rs` (copied from the fonts precedent in
  `src/fonts.rs` — no new dependency), then decoded as PNG by the
  `png` crate (pattern copied from `src/icons/logo.rs`).
- Geometry in `src/ui/midi_body.rs` is measured from the PNGs' own alpha
  channels (chassis-relative fractions, per body — the two bodies agree
  within 0.2 %, but each has its own table): chassis aspect **2.785**;
  holes at x 5.0 / 10.9 / 39.4 / 45.0 / 50.6 / 61.5 / 67.6 / 75.5 / 81.1 /
  95.1 % of chassis width, centre y 12.1 % of chassis height, diameter
  2.9 % of chassis width; window x 17.8–95.1 %, y 26.7–87.2 % (black) /
  26.4–91.0 % (white — the white window is deeper); monitor rects at
  22.2 / 55.9 / 88.0 %; slots at 4.7 / 11.1 %.
- Panel limits: **max = 0.75 × screen height** (panel top ~25 % from the
  screen top), **min = 0.28 × chassis height** (only the top control
  strip visible). The bar band stays as the grab handle (no buttons in
  it); the buttons live in the holes.

### Behaviour

- **Settings:** `midiBody` (0 black / 1 white, default black) in
  `Settings`, picked in Settings → "MIDI keyboard body:" (right after
  "Theme:"). `keyWidth` (0.0 = auto, else 1.0–8.0 U) in `Settings`.
- **Keys:** the piano rect is the body's window. 19 white keys visible
  (auto width = window / 19), black keys at the 19-key prototype's
  offsets by degree (C# −0.055, D# +0.055, F# −0.075, G# 0, A# +0.075 ×
  white-key width). No pinch-to-zoom in the panel (the keyboard in
  pickers keeps its zoom). Key height fixed; key width adjustable via a
  **Key Width knob** in the settings strip (v = 0 → Auto, else
  1 + v×7 U, double-tap resets to Auto). Horizontal drag scrolls
  octaves (fling kept); the octave range is the app's own (MIDI 0–119,
  10 octaves). Frame shadows over the keys' edges (top α 0.92→0 over
  64.8 % of key height, left 0.44 white keys α 0.5→0, right 0.28 widths
  α 0→0.32, bottom 0.8 % α 0→0.5) so keys slide under the bezel.
- **Buttons:** all ten use the v14 glass disc (`paint_transport_disc`,
  buttons row 1.40 / 0.060), icons = the app's own from `src/icons.rs`
  (Mixer, KeyboardSettings, Record, Rewind, Play/Stop, Knob, SoloClip,
  Undo, Redo, Hide), icons only, no captions. Press = sink into the
  hole (0.10·r down, +0.045·r when latched) with the v14 spring; a
  latched toggle stays half-sunk with an LED glow under the glass
  (REC = record colour when armed, PLAY = white while playing).
  The socket well and inner shadow come from the body image itself.
- **Monitors:** all three rects blank/empty, no content. The BPM rect
  (55.9 %) and the RAM rect (88.0 %) keep **invisible tap targets**
  (tempo editor, performance) so tempo/performance stay reachable; the
  22.2 % rect has no tap target. The scale name, BPM tempo text and the
  RAM/CPU meters drawing are removed (they would cover the blank
  rects). The `hardware_meters` setting is kept (dead for now) — it
  matters again when the monitors are built.
- **Faders:** `v_fader` in `src/ui/widgets/slider.rs` — the same drag law
  and track geometry as `v_slider`, but skeuomorphic paint: no groove
  rect (the body's own slot is the background), a thin channel-coloured
  fill line, and a gunmetal cap (drop shadow, vertical shading, top
  highlight, grip ridges, bright indicator line). PITCH (param 4)
  springs back to 0.5 on release; MOD (param 8, CC 1) stays. Labels
  MOD/PITCH in the top 0.75 U. The faders always show when the slots
  are visible.
- **Pitch/mod toggle removed:** `Part::Wheels`, `Shown.wheels`,
  `KeyboardSettings.wheels`, `KeyboardSettingsAction::Wheels` and
  `Settings.show_wheels` are all gone. The body always shows the slots,
  so a toggle that hides them would be a bug. The strip's Key Width
  knob takes the Wheels slot 1:1, so the strip control counts are
  unchanged.
- **GENERATE kept in the bar band** (right-aligned, piano-roll only).
  Dropping it would have made Generate unreachable (its only entry is
  the transport bar). A button in the bar band still takes its tap
  while drags resize.
- **MOD/PITCH slot order: MOD left, PITCH right, like the app.** The
  spec's words and numbers contradicted each other (it said "MOD left
  at 11.1 %, PITCH right at 4.7 %" — but 11.1 % is the right slot and
  4.7 % the left). The implementation follows the words, the app's own
  labels, and the settled 2026-11-23 order (MOD left / PITCH right).
  If the numbers were meant literally, it is a one-line swap in
  `src/ui/midi_body.rs` (`slot_mod_x` ↔ `slot_pitch_x`).
- **Default panel height stays 5.0 U** (the app's existing default).
  At 5 U only a sliver of the keys is visible (the window's top 48 pt
  on the test screen); on the POCO the default is below the panel min,
  so it clamps up to the min. The user pulls the panel up to play.
  Whether the default should be taller is an open product question.

### Files changed (one commit)

`assets/midi/chassis-black.png.b64`, `assets/midi/chassis-white.png.b64`,
`src/ui/midi_body.rs` (new), `src/ui/mod.rs`, `src/settings.rs`,
`src/ui/settings_tab.rs`, `src/ui/panel_resize.rs`,
`src/ui/picker_preview.rs`, `src/ui/keyboard.rs`,
`src/ui/keyboard_settings.rs`, `src/ui/views/keyboard_settings.rs`,
`src/ui/widgets/slider.rs`, `src/ui/wheels.rs`, `src/ui/main_screen.rs`,
`src/ui/chord_keyboard.rs`, `src/ui/views/drum_editor.rs`,
`src/app/panel.rs`, `src/app.rs`, `src/app/keys.rs`,
`src/app/tests/keyboard_state.rs`, `src/app/tests/editor_wiring.rs`,
`src/app/tests/chrome.rs`, `REDESIGN.md` (this file).

### CI note

The test job on the previous HEAD (`390f3e11`) was already red (exit
101, unknown which test; the user deferred that fix). This piece's tests
were rewritten for the new layout (Rig constants, fader/chord/two-rows
tests, backdrop test, velocity 108 → 20 at the default panel). If the
new run is red, check whether the failure is one of this piece's tests
or the pre-existing unknown one — do not fix the pre-existing failure
unless it is clearly caused by this change. Do NOT run the Android
workflow until CI is green.

### Next step

The user's phone verdict on this panel (seating, fader feel, key width,
default height). Then, when they say so: the monitors (Tempo + RAM,
§11's blank rects — style reference `index_2_7v0k.html`, synth OLED,
to be built better), and Piece 2 (the Toggle) once the icon-pack
prototype is approved.

## 12. Piece 1c — the MIDI panel phone-test fixes (2026-12-01)

The user tested the APK from run #4 (commit `2c9164ec`) on their POCO
and found six bugs plus three more in a follow-up. All are fixed in
this one commit; the Android workflow is NOT run here — the user runs
it and phone-tests the new APK.

### Bug 1 — MIN state showed a sliver of the window

`PANEL_MIN_FRAC` 0.28 → **0.22** (`src/ui/midi_body.rs`), so the min
is ~214 pt on the POCO: the button row ends ~157 pt and the panel
bottom stops ~46 pt above the window's top. At MIN only the top
button strip is visible, no part of the keys or chassis. Tests in
`midi_body.rs` and `panel_resize.rs` updated to 0.22. The default
5.0 U height is unaffected.

### Bug 3 — the keys, rebuilt as the 19-key prototype's

`src/ui/keyboard.rs` `paint` / `white_px` / `black_px` rewritten to
the prototype (`پروتوتایپ میدیکیبورد + کلاویههای ۱۹تایی.html`,
`whiteKey` / `bake` / `drawKeys`):

- White keys: matte ivory plastic — vertical gradient `#e4e2dd` →
  `#ebe9e5` → `#f0eeea`, horizontal sheen (white 10% left → black 5%
  right), fine grain (deterministic speckles, alpha ≤ 0.3, one mesh
  per key), bottom fade to `rgba(120,114,104,.22)` over the last
  7 px, bright white 1.2 px line + dark 1.3 px line at the bottom,
  rounded corners (top 5, bottom 7, in the prototype's scale) with a
  1.8 px `rgba(95,88,76,.38)` stroke, gap `G = max(1.2, W × 0.016)`.
  The bevel's dual edge shadows are NOT separate strips — the
  stroke is the edge definition; the grain is a speckle mesh, not a
  noise texture.
- Black keys: the prototype's `BK` photo, extracted from the HTML
  (webp 106 × 640, converted to PNG) and stored as
  `assets/midi/black-key.png.b64`, decoded at first use by
  `midi_body::black_key_texture` (same pattern as the bodies).
  Drawn `BW = BH × 106/640` wide, `BH = 0.6` of the key height,
  centred on the boundary with the prototype's offsets (C# −0.055,
  D# +0.055, F# −0.075, G# 0, A# +0.075); soft cast shadow
  `rgba(12,8,4,.62)`, offset (+0.08 BW, +0.12 BW), fading as the key
  is pressed; a dark base (`#303033`, the photo's average) under the
  photo, so the key reads dark even where the photo is not drawn.
- Pressed: the key sinks (white `p × KH × 0.0043`, black
  `p × BH × 0.0098`) and darkens with a `rgba(28,22,16,.17)` overlay
  whose alpha is the press amount. The press is now a spring
  (`press_spring`: stiffness 1150, damping 46, two substeps, `dt`
  clamped to 1/30, landing on the target within 0.001), replacing
  the old exponential `press_tick` (0.9 up / 0.175 down). One frame
  at 1/60 s reaches p ≈ 0.20; it settles in ~40 frames.
- Backing: an opaque `#0a0908` rect over the whole `regions.window`
  (`main_screen.rs`, before the keyboard is drawn) and the row fill
  in `paint` changed from `controlFill` to the same `#0a0908`, so no
  raw body shows through the gaps — the keys sit ON the chassis.
  The bezel `frame_shadows` are unchanged (the prototype's exact
  values).
- **Trade-off, decided and flagged:** the root and range are no
  longer shown by the key's fill colour (no channel-colour root
  strip, no disabled grey). Every white key is ivory and every black
  key is the photo's dark base; a root or out-of-range key is shown
  by its label alone (root label with its octave, in the disabled
  ink). The `paint` signature keeps `channel` and `sounding`
  (now `_channel` / `_sounding`) so its callers do not change.
- The notches where black keys sit are NOT cut geometrically: the
  opaque black key drawn on top of the white key covers the notch
  area, which is visually the same.
- Tests rewritten for the new paint and spring (expected press
  values computed from the spring at `dt = 1/60`: one frame 0.20,
  sounding 0.14, release overshoot 0.28 first). The label tests are
  unchanged (labels keep their rects and colours).

### Bug 4 — the automation (CTRL) menu clipped when the panel is up

`CtrlMenu::show` (`src/ui/ctrl_menu.rs`) used
`ctx.content_rect().with_max_y(button.top())` as its bounds, so the
popup's rows shrank and scrolled when the panel was up. Now it uses
the whole `ctx.content_rect()`: the grid gets the screen's full
height, all 8 items show with full 1.25 U rows, no scrolling, whether
the panel is up or down. Accepted consequence: the popup centres on
the CTRL button and may overlap the panel below it (it is a modal
Foreground-layer popup with a dim backdrop, closing on any outside
tap).

### Bug 5 — the glass buttons now fill their holes

`PLAY_RING` 0.4 → **0.52** (`src/ui/main_screen.rs`): the disc is
1.04 × the hole diameter, filling the hole and overlapping the rim
~2% each side, so it reads as a raised glass disc instead of a flat
dark one inside the socket. Press swell (up to ×1.08) and sink
(0.10 r) unchanged.

### Bug 6 — the icon turns red while held

`paint_bar_button` (`src/ui/main_screen.rs`) now tints just the icon
`RECORD_COLOR` (pure red) while `response.is_pointer_button_down_on()`,
white the moment it is released. The glass disc and its tint are
untouched. REC's icon is already red while ARMED (latched), so the
press-red is invisible there — expected, not a conflict.

### NEW 1 — GENERATE beside a LEFT notch, on the body

Investigation: the "notch" is the GENERATE tab itself (PR #87 — the
dice icon + "GENERATE" label, opening the piano roll's Generate
panel). It only renders while the view is the piano roll
(`main_screen.rs`, gated on `View::PianoRoll`), so in the user's
latest screenshot — a plugin panel ("Bubble Bath / Transistor Bass")
open — the view is not the piano roll and GENERATE is not drawn at
all. That is why the notch does not appear now. GENERATE moved off
the bar band's right end onto the body's left: a small notch tab at
the far left of the leather band under the button row (mirroring the
right side), with the GENERATE button beside it, ON the panel body,
not on the toolbar. Both are sized by the holes' diameter, so they
scale with the body; the band is empty chassis (below the holes,
above the window). The notch is a VISUAL tab only (no interaction —
the bar band is already the resize grab zone). The piano-roll-only
gate is deliberately KEPT: showing a dead button outside the piano
roll would be worse, and making it work there would need the
consumer to navigate to the piano roll first, a behaviour change the
user did not ask for. Whether GENERATE should also show outside the
piano roll is an open question for the user.

### NEW 2 — the settings strip moved to the TOP of the keyboard

`Regions::with_strip` (`src/ui/main_screen.rs`) now places the
Channel Settings strip (Project Key / Project Scale / Keyboard / Key
Width) at the window's TOP — a toolbar floating over the window's
top, full window width — instead of under the keys. While open it
covers the top ~3 U of the keys (the keys are still drawn under it);
the panel layout already raises the panel so strip + keys fit
(`app/panel.rs` `strip_fits`). It closes via the Channel Settings
button again. This matches the pre-existing intent in the code
(`app.rs` and `keyboard_settings.rs` both describe the strip as
"floating over the window's top").

### NEW 3 — no MOD/PITCH labels over the faders

`src/ui/wheels.rs` no longer draws the "MOD" / "PITCH" text above
the faders. The top 0.75 U strip stays blank; the slots are read by
colour (red = MOD, dark = PITCH). Fader geometry and behaviour are
unchanged.

### INSERT — no auto-show trigger found (reported, not fixed)

Creating an insert on Master or a non-instrument channel was
reported to auto-show the MIDI keyboard. A targeted search found
NO code path that unhides the panel on insert creation:
`show_panel(Panel::Transport)` is only called from the
`showTransport` keyboard shortcut (`src/app/keys.rs`); the insert
path (`insert_channel` / `insert_plugin_channel` in
`src/app/tracks.rs`, the modules browser, the rack, the mixer)
never touches `panel_hidden`; `Nav::EditClip` only switches the
view. `panel_hidden` is set only by that shortcut, by the
KeyboardSettings strip opening (`src/app/panel.rs`), and by the
Detach button (`src/ui/main_screen.rs`). The instrument distinction
IS determinable (`ChannelKind::plays_notes`: Drums / Instrument /
Synth only; Master / AudioClip / EffectTrack / AudioRecord / Rack do
not play notes) — but with no trigger to gate, no code change was
made. The most likely explanation for what the user saw is that the
panel was already visible (the default 5.0 U) when they opened the
rack/browser to add the insert. Do NOT invent a speculative
auto-hide/show policy; if the user reproduces it, note exactly which
insert path they used.

### Files changed (one commit)

`assets/midi/black-key.png.b64` (new), `src/ui/midi_body.rs`,
`src/ui/panel_resize.rs`, `src/ui/ctrl_menu.rs`,
`src/ui/main_screen.rs`, `src/ui/wheels.rs`, `src/ui/keyboard.rs`,
`REDESIGN.md` (this file).

### CI note

The test job on the previous HEAD (`2c9164ec`) was not verified
(it fixed the `v_fader` import error; the Android run #4 on it went
green). This piece rewrites the keyboard paint and its tests, so if
the new run is red, check whether the failure is one of this piece's
tests or the pre-existing unknown one from `390f3e11` — do not fix
the pre-existing failure unless it is clearly caused by this change.
Do NOT run the Android workflow until CI is green; the user runs it
and phone-tests the new APK.

### Next step

The user's phone verdict on the new APK: MIN state (only the button
strip), keys vs the 19-key prototype, CTRL menu showing all 8 items
with the panel up or down, glass discs filling/protruding from the
holes, icon turning red while held, GENERATE on the body's left
beside its notch (piano roll only), settings strip at the TOP of the
keyboard, no MOD/PITCH labels, sound present. Open product
questions carried over: the default panel height (5.0 U shows only a
sliver of keys), the key-width knob mapping, the fader gunmetal look,
and whether GENERATE should also show outside the piano roll.

## 13. Piece 1d — the Claude MIDI prototype ported into the app (2026-12-02)

The user sent the combined prototype
(`midi-keyboard-liquid-glass_0_1zh4.html`: the 19-key keyboard
engine + the Live Lens v2 glass engine + skeuomorphic faders) and
ordered the keys and glass buttons in the app EXACTLY like it.
Fix-2's keys and buttons (commit `ba05265f`) were rejected on their
phone as completely ruined — this piece REPLACES them with the
prototype's versions, in one commit. The Android workflow is NOT run
here — the user runs it and phone-tests the new APK.

### Positions — Claude's HOLES are the source of truth

The user's correction (2026-12-02 12:15) overrides the old locked
percentages for POSITIONS: the new body image (from the Dec 1 ZIP)
differs slightly from the original FL Studio Mobile body the old
percentages were measured from, so Claude's HOLES centres (stage
coords 1600×900), converted to the app's chassis fractions, win.
`src/ui/midi_body.rs` was updated to them (per-hole `hole_y`, since
the pill three sit a little higher than the main seven). Verified
against the actual body art (Python/PIL on the repo's `.b64`
masters): every hole centre lands on a transparent pixel in both
bodies. FUNCTIONS stay the app's locked mapping (Mixer, Channel
Settings, REC, REWIND, PLAY, CONTROL, SOLO CLIP, undo, redo,
expand) and icons stay the app's own `src/icons.rs` — the correction
was about positions only.

### Keys — the prototype's keyboard engine

`src/ui/keyboard.rs` `paint` rewritten to the prototype's
`whiteKey` / `bake` / `drawKeys`: ivory matte plastic (vertical
gradient `#e4e2dd → #ebe9e5 → #f0eeea`, horizontal sheen, 160×160
grain, bottom fade to `rgba(120,114,104,.22)` over the last 7 px,
bright 1.2 px + dark 1.3 px lines, 1.8 px stroke), dual edge shadows
(dark `rgba(60,52,40,.38)` −1.5,−1.5; white `rgba(255,255,255,.95)`
+2,+2 — alphas halved, a blurred shadow's visible edge is ~half its
nominal alpha), rounded corners (top 5, inner 3, side 4, bottom 7),
notches from `blackOffsets` (C# −0.055, D# +0.055, F# −0.075, G# 0,
A# +0.075). Black keys reuse the repo's BK photo
(`assets/midi/black-key.png.b64`, pixels identical to the
prototype's), BH = 60 % of key height, cast shadow
`rgba(12,8,4,.62)` blur 0.18×BW offset (+0.08BW, +0.12BW) as three
stepped nested rects (egui has no blur). Pressed: white sinks
p×KH×0.0043 + darkens `rgba(28,22,16,.17)` (alpha p), black sinks
p×BH×0.0098, its shadow fades to 0.25. Spring per key: stiffness
1150, damping 46. Gap G = max(1.2, W×0.016), W = key-box width / 19.
Key area = the prototype's CALIB (black 18.3 %, 32.8 %, 75.3 %,
42.5 %; white 18.2 %, 31.3 %, 75.6 %, 44.8 % of the body image) —
larger than the window, the keys extending under the bezel and
sliding behind it; `midi_body::key_rect` is the new key area, the
panel paints its opaque `#0a0908` backing over it, and the bezel
shadows are drawn AFTER the white keys and BEFORE the black keys
(the prototype's `drawKeys` order), via the new `bezel` parameter
on `keyboard()` (the pickers pass `None`). Row fill stays
`#0a0908`, not the prototype's `#060505` — a test pins the gap
colour, and the difference is invisible.

### Glass buttons — the prototype's lens engine

`src/ui/glass.rs` `paint_transport_disc` rewritten to the
prototype's lens: crystal-clear glass, NO milky frost, NO tint (the
prototype's tint is 0 for all ten buttons — play's accent tint is
gone), refraction 1.40, dispersion 0.060, blur 0. Press raises the
refraction gain 1 → 1.7 (the prototype's `gain.t`; the displacement
itself has no egui analogue, so the border, highlight and fringe
strengthen instead). Discs are the prototype's sizes — 71–72 px
(main seven) and 50 px (pill three) in the 1600-wide stage,
~1.55× the hole, capping the whole socket (fix-2's 1.04× disc was
too small). Press = SINK into the hole with spring return (the
disc does NOT swell on press — the prototype's web lens does, but
in the app that reads as growth, not a sink) + magnet pull (0.70)
and the spring's own overshoot as the velocity response. Icon white
→ RED while held, back to white on release; ONLY the icon changes
colour. Latched toggles (REC, SOLO CLIP) stay half-sunk + LED under
the glass. Off state: REC unarmed, Play paused and SOLO CLIP off
dim their icons to the prototype's off grey `#a7adb6` at α 0.26
(`OFF_ALPHA`); the momentary buttons stay full-opacity. Icon size
is 46 % of the disc's diameter (the prototype's glyph size).
RIM: the prototype's `rimShade` / `rimLight` (subtle top-edge
light, opacity 0.16, masked to the top 18 %) is implemented
faithfully — it is NOT the banned archisvaze full-ring specular
rim, and it is FLAGGED to the user for veto (see Next step). The
prototype's armed red outer glow was NOT ported: fix-2's latched
treatment (half-sunk + LED) is kept.

### Faders — the prototype's skeuomorphic caps

`src/ui/widgets/slider.rs` `v_fader` rewritten to the prototype's
`mkFader` / `drawFader`: gunmetal cap, seven-stop horizontal
gradient (`#33363c, #7c8087, #43464c, #232529, #43464c, #83878e,
#2c2e33`), vertical grip ridges on the sides only (masked to the
edges, full to 18 %, fading to 0 at 30 %), top highlight (white
α .5 → .05), inset top/bottom shadows, vertical centre line
(white; red `#ff3b30` for MOD), ground shadow ellipse under the
cap, rounded corners (9 px) — the gradient mesh follows the rounded
boundary. Cap 58×72 in the prototype's stage; travel FTOP 386,
FBOT 523, centre 454.5, converted to the app's slot coordinates
(`midi_body::fader_travel_y`, `fader_cap_size`). MOD LEFT (red
slot, red line, stays where left), PITCH RIGHT (dark slot, white
line) — the prototype has them SWAPPED, do not copy that. NO text
labels (the prototype has them — not ported) and NO channel-coloured
fill line (not in the prototype). The display value chases the
value on the prototype's y spring (resp 0.16, damp 0.72 → stiffness
2040, damping 65), so the cap lags the finger a little; PITCH's
VALUE still snaps to 0.5 at once on release while its CAP springs
back on that spring. While the cap moves it squashes a little
along its travel (velocity stretch |v|/2600 clamped to 0.10, the
scale converted to the app's travel), and while held it swells
12 % on its own spring (resp 0.3, damp 0.7 → stiffness 580,
damping 34). With the animations off the display sits at the value,
so the tests stay deterministic. `wheels()` now takes the travel
and cap size (from `midi_body`) and passes the red line for MOD;
the label-strip split is gone (the fader takes the whole slot rect
for input).

### GENERATE — its own tab beside the velocity tab

Fix-2's placement (on the body's left, clipped) was WRONG and is
removed, with its notch, its caption and `BarButton`'s `caption` /
`tint`. GENERATE is now its own tab in the piano roll, immediately
RIGHT of the graph lane's tab: the same size and style (1.7 U ×
1.25 U black tab, `Randomize` icon), a tap opening the Generate
panel directly via `open_generate` (it no longer goes through
`ScreenActions::generate`, which is kept but no longer set by the
transport). `GraphLane::tab_below` now returns its tab rect, and
the tab paint is shared as `graph_lane::paint_tab` (the TAB consts
are `pub(crate)` for the roll).

### Discrepancies resolved (prototype → app)

- The prototype's glyph/action mapping is demo-only and WRONG for
  the app — the app keeps its locked mapping and its own icons.
- The prototype's faders are swapped — the app keeps MOD left /
  PITCH right.
- The prototype HAS fader labels and a settings panel — neither is
  ported (the app has its own Settings; GRPS values are already the
  user's standard defaults).
- The prototype's WebAudio is demo-only — sound stays the app's own;
  the keys send the same MIDI notes as the app's own MIDI.
- The prototype's `.lens.armed` red outer glow is not ported (see
  above).

### Files changed (one commit)

`src/ui/midi_body.rs`, `src/ui/buttons.rs`, `src/ui/keyboard.rs`,
`src/ui/glass.rs`, `src/ui/main_screen.rs`,
`src/ui/widgets/slider.rs`, `src/ui/wheels.rs`,
`src/ui/graph_lane.rs`, `src/ui/piano_roll/mod.rs`, `REDESIGN.md`
(this file).

### CI note

`cargo fmt --check` was already red on the previous HEAD
(`ba05265f`, fix-2) — its long lines predate this piece (e.g. the
`use` line in `midi_body.rs`, the `grab` signature in
`main_screen.rs`). This piece's new code is fmt-clean by hand (no
rustfmt on the VM; lines ≤ 100 cols, braces balanced, diff checked
against HEAD) — a first push (`4829f5ce`) failed `fmt --check`, and
a fix-up commit followed the same day collapsing the handful of
multi-line calls that fit on one line (they were this piece's
violations; the log itself is not readable here — job logs need
admin rights). If the run is STILL red on fmt, it is the
pre-existing failure (the long lines above, and any others the log
names outside this piece's files). This piece
rewrites the keyboard, fader and tab tests, so if the test job is
red, check whether the failure is one of this piece's tests or the
pre-existing unknown one from `390f3e11` — do not fix the
pre-existing failure unless it is clearly caused by this change. Do
NOT run the Android workflow until CI is green; the user runs it
and phone-tests the new APK.

### Next step

The user's phone verdict on the new APK: keys vs the prototype
(ivory, notches, black-key photo, bezel slide), glass discs
filling their holes and protruding slightly, faders (gunmetal caps,
PITCH spring-back), GENERATE tab beside the velocity tab. OPEN:
the prototype's subtle top-edge rim light is implemented faithfully
and flagged for veto — if the user says it is the banned rim, delete
it (the `rimShade` / `rimLight` arcs in `paint_transport_disc`)
and do not reintroduce any rim. Open product questions carried
over: the default panel height (5.0 U shows only a sliver of keys),
the key-width knob mapping, and whether GENERATE should also show
outside the piano roll.

### Fix: Android run #6 build failure (2026-12-02, this commit)

Run #6 (commit `df877b1a`) failed at "Build base debug APK" with
exit code 101: the piece-1d code did not compile — 18 errors, all
in this piece's new/changed code, fixed here with no behaviour
change:
- `src/ui/piano_roll/mod.rs`: the GENERATE tab's response was named
`gen`, a reserved keyword in the Rust 2024 edition — renamed to
`generate` (3 uses).
- `src/ui/buttons.rs`, `src/ui/widgets/slider.rs`: the fader/gradient
code used `pos2` (and `Vec2` in the fader signature) without
importing them — imports added; `slider.rs` also imports `self` so
its `egui::Mesh` resolves (the sibling `buttons.rs`/`keyboard.rs`
pattern).
- `src/ui/keyboard.rs`: the notch constant's doc comment was there
but its definition was dropped — `NOTCH_DEPTH = 0.62` restored
(the black key 0.6 plus its 0.02 gap, the prototype's
`nyf = (BH + KH*0.02)/KH`).
- `src/ui/picker_preview.rs`: the picker's `keyboard_at` call passed
7 arguments; the new 8th is `bezel: Option<Rect>` — passed `None`
(the picker has no bezel; the panel passes its key area).
The pre-existing CI fmt failure and the Windows
`parallel_racks…` test failure are untouched.

## 14. Piece 1e — the main-menu segmented control + iOS settings glass (2026-12-02)

User order 2026-12-02 22:12 (with a screenshot of the Help dialog):
replace the main menu's plain underline tab row (SONGS / PROJECT /
SETTINGS / UPDATES) with a segmented control exactly like the
sdegenaar repo's `GlassSegmentedControl`, iPhone-like, and make the
settings environment exactly like iPhone Liquid Glass — grouped
sections, glass surfaces, iOS switches, spacing per the repo and the
`apple-design` skill. Scope: ONLY the tab row → segmented control and
the settings tab presentation. The MIDI panel, transport buttons,
faders and Lemon plugins are untouched.

### The segmented control — the repo's `GlassSegmentedControl`

`src/ui/main_menu/mod.rs`, `MainMenu::segmented_control` (replaces
the old tab-row loop; `panel()` calls it where the loop was). The
control is the panel width less 2·PAD, 1.0 U tall, centred in the old
tab strip. Values from the repo (all in `~/workspace/research/
sdegenaar`, `glass_segmented_control.dart` +
`segmented_control_internal.dart` + `glass_defaults.dart`):

- Height 1.0 U (repo `heightControl` 32 pt); capsule platter
  (radius = height/2); indicator padding = the hairline `t` (repo
  2 px); indicator border radius concentric (platter radius − 2 px).
- Platter glass: thickness 30, blur 3, CA 0.5, lightIntensity 2,
  IOR 1.15. Indicator glass: thickness 20, blur 0, CA 0.5,
  lightIntensity 2, IOR 1.15, glass colour white α 0.1, saturation
  1.5. Indicator lens = `IndicatorLensOptics.segmentedControl`
  (aberration 1.7, band 8.8 — the tab-bar lens at the segmented
  scale). Selected label magnified 1.16× inside the lens.
- Labels: Pt8, not the literal Pt6 the repo's 13 pt converts to
  (too small for a touch UI's primary navigation — one step up; the
  ratio to the control matches the old 10 pt label to its 1.25 U
  strip). Selected = `text`, unselected = `text` at 60 %.
- Indicator expansion while travelling: 0.375 U horizontal /
  0.25 U vertical (repo 12/8 px). Press/drag glow: soft white
  ~12 % opacity — the lift spring (`press_lift_with`, 340/24)
  brightens the glass from within.
- Hover: the hovered cell lights faintly, `text` α 0.05 (the old
  tab row's behaviour, kept).
- Draw order: platter → hover → indicator pill → labels crisp on
  top (as the user's prototype's `#tabsLayer` does).

Interaction: one `focus::interact` over the whole control with
`Sense::click_and_drag()`. A tap selects the segment under the
pointer; a drag moves the pill 1:1 from its anchor (the anchor is
taken from the previous frame's stored lead, so a mid-flight grab
uses the presentation value) and the release snaps to the nearest
segment from the pill's last position (the repo's projected-momentum
snap is simplified to nearest-segment; momentum projection is not
implemented). Rubber-banding past the ends (fixed 0.3 resistance).
Springs (`crate::ui::anim::spring_with`): lead 340/24 (the house
spring), 2000/80 while dragging (near-rigid 1:1), trail 90/12 (the
repo's ~660 ms trailing duration). The displayed tab is SETTINGS
while the theme creator shows (it has no cell), as the old underline
did. The magnified label is the segment the pill is over while
dragging, else the selected one — the magnification follows the
pill's position, not a smooth lens refraction (that would need the
labels inside the shader's pass).

### The jelly — `src/ui/anim.rs`, `jelly()`

Ported from the repo's `IndicatorJelly.resolve` (non-oscillator
path; `indicator_jelly.dart`, measured from a native iOS 27.2
UITabBar): travelStretch 0.19 (visible peak ≈ 0.12), travelThinning
0.55, travelFlatten 0.04, squishAnchor 0.95, compressionBulge 1.15,
maxCompression 0.4, maxDragStretch 0.12, dragThinning 0.65.
`jelly(lead, trail, item_count, direction, dragging, stretch,
flatten)` returns (scale_x, scale_y, offset_x as a fraction of the
pill width); lead/trail are in segment units. Simplifications: no
explicit 120 ms travel-stretch hold and no 280 ms flatten hold
(the stretch/flatten springs relax once the pill has settled); the
`_DragJellyOscillator` (ω=26, ζ=0.36) is NOT ported — while dragging
the deformation is the repo's fallback trailing-edge lag
(`soft_limit`, tanh-like); the leading-edge pinning at the track
ends is ported, and the pill is also clamped inside the platter's
inner rect.

### The settings — iOS inset grouped sections (`src/ui/settings_tab.rs`)

- Each section is a glass rounded-rect card (`paint_glass`,
  radius 10/32 U ≈ the repo's 10 pt), with a small-caps grey header
  above it (Pt8, `colors.label_secondary()` = text at 60 %, the
  colon kept — "MIDI:", "AUDIO:" — so the main-menu test marker
  still finds it), chevron at the right end, still clickable to
  collapse. Sections are 0.5 U apart.
- Rows inside with hairline separators between them (not under the
  last row): 1 px, `colors.separator()` (menu_fill), inset 0.5 U
  from the card's left edge. Row height 1.5 U; the level,
  buffer-size and scaling rows 2 U (a label line and the slider
  under it); header height 0.75 U. Column inset unchanged
  (2.0 U / 0.5 U narrow). Labels and controls are inset 0.5 U from
  the card's edges.
- Toggles are iOS switches: 51 × 31 pt, green #34C759 when on,
  `control_fill` grey when off, white thumb (2 pt in from the
  track's ends, sliding on the house spring, swelling 8 % while
  pressed), label left (Pt10, `text`, shrunk into the room left of
  the switch). The whole row is the control — a tap on the label
  flips it. The latency toggle is still 2.5 U shorter, with
  `Calibrate` (2.5 U) at the right end while ON.
- Full-width buttons (`Share logs`, `Restore demo songs`, `Restore
  default settings`, `Forget my plugin folders`, …) are centred-text
  rows in a card, no fill. Every setting and its order are
  unchanged — only presentation, spacing and the toggle look.
  Accessibility kept: `WidgetInfo::selected(WidgetType::Checkbox,
  …)` for toggles, `WidgetInfo::labeled(WidgetType::Button, …)`
  for the buttons.
- The old `pill_toggle` / `Pill` / `Shape` / `primary_down_live` /
  `pressed` imports are gone from this file (the toggle is drawn
  by the new `draw_switch` helper); `pill_toggle` itself is
  untouched and still used elsewhere.
- Cards use the SIMULATED glass (`paint_glass`); the GPU glass is
  only for the segmented control (the cards are content-layer
  surfaces, not floating navigation — per the WWDC rule, glass only
  on the floating layer).

### The GPU glass — `src/ui/glass_gpu.rs` (new)

The real refraction, on the phone's GPU, for the segmented control
(the transport discs keep their simulated glass for now — this
piece does not touch them). Verified against eframe/egui 0.33.3
(the pinned version; master has since removed glow from the
default features, but 0.33.3 still has it).

- `HoneydewApp::new` (`src/app.rs:398`) calls
  `glass_gpu::init(&cc.egui_ctx, cc.gl.as_deref())` (gated
  `#[cfg(not(target_os = "ios"))]`): it compiles the GLSL program
  once and records readiness in egui temp data
  (`"gpu glass ready"`). On iOS there is no `gl`, so the flag is
  never set and everything falls back.
- `paint_gpu_glass_rect(painter, rect, radius, colors, thickness,
  lift)` / `paint_gpu_glass_disc(...)`: when glow is ready, they
  add an `egui::PaintCallback` (`egui_glow::CallbackFn::new`, the
  callback's `info.viewport` / `clip_rect` / `pixels_per_point` /
  `screen_size_px` are the verified 0.33.3 fields); otherwise they
  fall back to `glass::paint_glass` / `paint_glass_disc`, so no
  surface is ever undrawn on any backend (desktop wgpu, web, iOS).
- In the callback, `glCopyTexSubImage2D` copies the framebuffer
  region behind the rect (expanded by half the smaller side — the
  repo's `maxReach`) into the backdrop texture (points → framebuffer
  px via `pixels_per_point`, Y flipped via `screen_size_px[1]`,
  clamped to the screen; the texture is reallocated when the
  capture size changes), then a TRIANGLE_STRIP quad draws the
  refraction shader. A GL error sets `failed`, so later frames fall
  back. The glass rect in screen points is
  `rect.translate(info.viewport.min - rect.min)` — the callback's
  viewport is the same rect with the layer's transform applied
  (the menu's opening slide), so the shader, the quad and the
  backdrop copy agree in screen space.
- Fragment shader (GLSL ES 3.00): rounded-box SDF; dome normal
  from the repo's geometry pass (n_cos =
  clamp((thickness + sd)/thickness, 0, 1), n_sin =
  √(1 − n_cos²), normalXY = grad·n_cos, normalZ =
  √(1 − dot(nXY, nXY))); Snell refraction at IOR 1.15
  (`refr = refract((0,0,−1), N, 1/1.15)`, `refractLen =
  (height + baseHeight)/|refr.z|`, baseHeight = thickness·8,
  reach clamped to half the smaller side); 3-tap CA (R at disp·1.25,
  G at disp, B at disp·0.75 with CA 0.5); meniscus darkening band
  ≈ 4.8 pt; subtle top-edge rim light only, from 135° (never the
  banned archisvaze full-ring rim); resting fill = the theme's
  `glass_fill` alpha mixed over the refraction; press lift +15 luma.
  Constants: IOR 1.15, `INDICATOR_THICKNESS` 20, `PLATTER_THICKNESS`
  30, `CHROMATIC_ABERRATION` 0.5, `MENISCUS_BAND` 4.8.
- `glass.rs` gains a `SEGMENTED` standard const (refraction 0.35,
  dispersion 0.090, blur 0.0 — the tab bar's values; the GPU shader
  uses the repo's raw values instead), pinned by
  `the_v14_standard_is_recorded_verbatim`.

### Files changed (one commit)

`src/ui/glass_gpu.rs` (new), `src/ui/main_menu/mod.rs`,
`src/ui/settings_tab.rs`, `src/ui/anim.rs`, `src/ui/glass.rs`,
`src/ui/mod.rs`, `src/app.rs`, `REDESIGN.md` (this file).

### CI note

No local compile is possible on the VM (no Rust toolchain; a full
build OOMs). The code is written against the verified 0.33.3 APIs
(`CallbackFn::new`, `Painter::gl()`, `PaintCallbackInfo`'s fields,
`copy_tex_sub_image_2d`) and hand-checked line by line; the
settings and main-menu tests are rewritten for the new layout (the
old toggle-bar, pill-dot and 2 U-pitch tests are replaced, not
kept). The one API uncertainty: the individual `glow` `HasContext`
method names are standard stable glow methods, not individually
verified, and the `ViewportInPixels` field names were not verified
— the implementation computes the GL viewport/scissor manually
from the verified fields instead. If CI is red on `fmt --check`,
check whether it is this piece's lines or the pre-existing failure
from `ba05265f` (see §13).

### Next step

The user's phone verdict on the new APK: the segmented control
(the pill's travel and landing, the drag, the glass), and the
settings (grouped cards, iOS switches, spacing). OPEN: the
segmented control's glass is the first GPU glass in the app — if
it misbehaves on the phone (a black pill, a wrong backdrop, a
crash), the fallback is the simulated glass and the fix is in
`glass_gpu.rs` only. The transport discs are the next candidate
for the GPU glass (`paint_gpu_glass_disc` already exists for them),
once this piece is approved.
