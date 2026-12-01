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
