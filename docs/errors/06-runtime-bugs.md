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
