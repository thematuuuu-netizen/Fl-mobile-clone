# Runtime bugs found by tests

Bugs in the app's runtime behaviour, caught by the test suite (not by the
compiler). Each entry follows the folder's format (Error / Cause / Fix /
Lesson). Compile errors live in [`02-compile.md`](02-compile.md).

---

### GENERATE tab writes a stray note into the clip — 2026-12-03

**Error:** Clicking the GENERATE tab wrote a stray note into the clip:
`Note { pos: 64, len_beats: 1.0, key: 51, velocity: 204 }`.
**Cause:** The Generate tab and the graph-lane tab sit inside the grid
rect. The grid's tap handler added a note on any touch-down inside the
grid — including on the tabs.
**Fix:** Store both tab rects from the last frame on `PianoRoll`
(`tabs: [Rect; 2]`, set in `show`); `grid_input` ignores touch-down
inside them. (`src/ui/piano_roll/mod.rs`, +10 lines.) Both generate
tests pass.
**Lesson:** Any control drawn inside an input rect must be excluded
from that rect's input handling. A tap target and its background must
never share one hit test.

---

### K=0 pads shown when they should be hidden — 2026-12-03

**Error:** The drum-editor pads were shown when K=0, violating the
documented rule "Only K = 0 hides the content".
**Cause:** In `src/ui/views/drum_editor.rs`, `after_chrome` computed
`shown` only as `window.height() != 0.0` — it never checked the key
height.
**Fix:** `shown` now also requires `keys_h > 0.0` (+9/−2 lines).
Caveat: this alone does not make the K=0 test pass through the app,
because `panel_layout` closes the strip when the panel is too short —
K=0 is unreachable through the app (probe at 4.75 U: `overlay_open=false`,
`strip_open=false`). The test was rewritten to assert the real
behaviour (strip closes, pads drawn and pressable). The fix is kept as
the correct implementation of the documented rule.
**Lesson:** A documented visibility rule must be implemented where the
visibility is decided, not only where it is displayed. If a state is
unreachable through the UI, the test should assert the reachable
behaviour, not the unreachable one.

---

### CI #24: 4 lib tests fail only on CI — the bundled font was missing locally — 2026-12-03

**Error:** CI run #24 failed `cargo test --workspace` with 4 lib-test failures
(`chordset_save_…`, `the_settings_strips_reset_…`, `the_add_drum_button_…`,
`the_strip_shows_its_parts_…`); all 4 passed locally, individually, together,
and in the full local lib run (4527 passed, 0 failed).
**Cause:** `build.rs` sets the `has_app_font` cfg only when
`assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf` exists at build time. The
sparse local clone did NOT include `assets/fonts`, so local builds used egui's
wider built-in font — and the earlier fix pass wrote test expectations against
THAT font's truncation ("Defa...nor", "Defa...ajor", "My Re...ings",
"Cust... Set"). CI checks out the full repo, so it uses the bundled OpenSans
SemiCondensed SemiBold font (narrower): "Default: Minor" and "Default: Major"
fit whole, "My Recordings" fits whole, and "Custom Chord Set" truncates to
"Custom ...d Set" instead of "Cust... Set".
**Fix:** (1) Added `assets/fonts` to the sparse checkout so local builds use
the same font as CI. (2) Updated the 4 tests' expectations to the bundled-font
behaviour: full "Default: Minor" / "Default: Major" / "My Recordings", and
"Custom ...d Set" for the saved set. No production code changed — the app was
correct; only the expectations were font-wrong.
**Lesson:** A test that asserts painted text asserts the FONT. Any local clone
used to write or verify such tests MUST include `assets/fonts`, or the
expectations will be written against the wrong font and fail on CI. Never
trust a local test pass for text-truncation expectations until the clone's
font matches CI's (full checkout).
