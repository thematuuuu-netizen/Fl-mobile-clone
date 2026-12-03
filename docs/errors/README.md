# Errors — Honeydew

A categorized log of every error this repo has hit, what caused it, and the fix.
If you are editing this repo and something fails, start here: find the category,
then the error. Most of these have already been solved once — do not re-diagnose
from scratch.

## Safety guarantee

This folder is **documentation only**. It contains nothing but Markdown (`.md`).
It is never compiled, never bundled into the app, and never read by any build
step:

- Cargo does not compile Markdown.
- The content tool (`tools/content-build`) only reads the `content/` directory
  (passed via `--sources`). It never scans `docs/`.
- Nothing in `src/`, `crates/`, or `tools/` references `docs/`.

Adding a note here cannot break the build. If you add a new error, keep it
Markdown-only and follow the entry format below.

## Categories

| File | What lives there |
|---|---|
| [`01-ci.md`](01-ci.md) | GitHub Actions CI: `cargo fmt`, clippy, `cargo test`, wasm check, and the Windows/macOS jobs that were removed. |
| [`02-compile.md`](02-compile.md) | Rust compile errors: the 18-error push, the missing-`}` parse error, the `v_fader` export fix. |
| [`03-android-build.md`](03-android-build.md) | Android APK builds: the `android-test-build` workflow, HTTP 413, manual trigger, run numbers. |
| [`04-push-and-access.md`](04-push-and-access.md) | Pushing to GitHub: 404 on the owner name, 403 on workflow files, the approval card. |
| [`05-local-toolchain.md`](05-local-toolchain.md) | Building locally on a weak machine: no Rust toolchain, OOM, the sparse clone and its missing vendor files. |
| [`06-runtime-bugs.md`](06-runtime-bugs.md) | Bugs in the app's runtime behaviour, caught by the test suite (not by the compiler). |

## Entry format

Every entry follows the same shape:

```markdown
### <Short title> — <date>
**Error:** the exact message or symptom.
**Cause:** why it happened.
**Fix:** what fixed it, with the command or commit.
**Lesson:** the rule that prevents it next time.
```

## Standing rules (do not forget these)

1. **Target is Android arm64-v8a only.** Windows, macOS and iOS are removed from
   CI. Their failures do not matter and must never block work.
2. **Before every push, run the pre-push gate:** `cargo fmt --check` +
   `cargo clippy --workspace --all-targets -- -D warnings` locally, then review
   the diff with the `rust-review` skill. Never push Rust code without it.
3. **Never push workflow files** (`.github/workflows/*`) with the push tool —
   GitHub returns 403. Workflow changes go through the GitHub web UI.
4. **Split large pushes.** A single push over ~3.3 MB fails with HTTP 413.
   Keep each push under that size.
5. **The owner name has four u's:** `thematuuuu-netizen`. Three u's 404s.
