# Compile errors

Rust compile errors in the app code itself. (CI/tooling failures live in
[`01-ci.md`](01-ci.md); local-machine build problems live in
[`05-local-toolchain.md`](05-local-toolchain.md).)

---

### 18 compile errors fail Android run #6 — 2026-12-02

**Error:** Android workflow run #6 failed with 18 compile errors in the
Piece 1d port.
**Cause:** The port was pushed without a local compile check (no Rust
toolchain on the VM at the time, and local compiles OOM — see
[`05-local-toolchain.md`](05-local-toolchain.md)).
**Fix:** Fixed all 18 errors in commit `1a3c4348`. Android run #7 then
went green.
**Lesson:** The pre-push gate exists because of this push. Never push Rust
code without `cargo fmt --check` + `cargo clippy` locally and a
`rust-review` pass over the diff.

---

### Missing `}` in `settings_tab.rs` — 2026-12-02

**Error:** `cargo fmt --check` failed to **parse**
`src/ui/settings_tab.rs`: an unclosed delimiter. The `for r in toggles() {`
loop (line 2187, in the rewritten tests) was missing its closing `}`.
The `}` at 8 spaces closed the outer `for (ppp, scale)` loop and the `}`
at 4 spaces closed the `fn`, leaving the inner loop unclosed — which left
`mod tests` unclosed at EOF (line 3284).
**Cause:** The Piece 1e test rewrite dropped a closing brace.
**Fix:** One line: insert the missing `}` (12 spaces) after the
`if !latency` block closes, before the outer loop's `}`. Then
`cargo fmt` the whole workspace. Pushed as commit `773edb88`.
**Lesson:** Piece 1e as pushed (commit `77f0de58`) could **not** have
compiled at all — the compile error was hidden behind the fmt failure,
because CI's `test` job never got past `fmt --check`. A parse error is a
compile error: if `cargo fmt` cannot parse a file, the code does not
compile. Always run `cargo fmt --check` locally; it catches this class of
bug for free.

---

### `v_fader` not exported — 2026-12-01

**Error:** Android run #4 failed because `v_fader` was not exported.
**Cause:** A missing export after the MIDI panel work.
**Fix:** A one-line export fix, commit `2c9164ec`. Android run #4 then
went green — the first installable APK with the new MIDI panel.
**Lesson:** Small, named exports break the build silently when a module
is refactored. After moving code between modules, check the exports.
