# Android build errors

The Android APK workflow: `.github/workflows/android-test-build.yml`.
Target: **arm64-v8a only**, tested on a POCO X6 Pro 5G.

---

### Push fails with HTTP 413 — 2026-12-01

**Error:** A single push of 8.0 MB failed with HTTP 413 (payload too
large).
**Cause:** The MIDI panel push bundled the two new body images plus code
in one push.
**Fix:** Split the push into three batches, each under ~3.3 MB (black body
`05e8286c`, white body `962898b9`, code + `REDESIGN.md` `60c51249`).
**Lesson:** Keep every push under ~3.3 MB. Split large changes into
batches. If an approval card expires, re-push the already-prepared
batch — never rebuild from scratch.

---

### Code push does not trigger an Android build — ongoing

**Error:** Pushing code does not start the Android workflow, so no new
APK appears.
**Cause:** The Android workflow's push trigger is paths-limited to its own
file (`.github/workflows/android-test-build.yml`). Code pushes do not match
it.
**Fix:** Trigger it manually: GitHub → Actions → `android-test-build` →
`Run workflow`. There is no automatic trigger by design.
**Lesson:** After a code push, the Android build needs a manual `Run
workflow` tap. Do not wait for an APK that will not come on its own.

---

### APK installs but the panel is wrong on the phone — 2026-12-01

**Error:** The fix-2 build (`ba05265f`, Android run #5 green) was rejected
on the phone: keys and buttons wrong, GENERATE clipped at the panel's
left edge.
**Cause:** The panel code did not match the approved prototype
(button/disc sizes, key placement, GENERATE position).
**Fix:** The repair was the Claude-prototype port (Piece 1d), not another
patch on fix-2. Android run #7 went green and the user approved it on
the phone.
**Lesson:** A green Android build is not an approval. The only acceptance
test is the user's own phone screenshots. Desktop or source verification
does not count.
