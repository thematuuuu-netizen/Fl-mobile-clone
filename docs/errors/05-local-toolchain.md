# Local toolchain errors

Building or checking the repo on the VM (a weak machine: 4 cores,
~6 GB RAM). The heavy compiles run on GitHub CI instead — see
[`01-ci.md`](01-ci.md) and [`03-android-build.md`](03-android-build.md).

---

### No Rust toolchain on the VM — until 2026-12-02

**Error:** `cargo`, `rustc` and `rustfmt` did not exist on the VM, so no
local `cargo fmt` or clippy was possible. Formatting and compile errors
were only discovered by CI.
**Cause:** The VM shipped without Rust.
**Fix:** Installed rustup + Rust **1.91.0** (the same version CI uses:
`dtolnay/rust-toolchain@1.91.0`) at `~/.cargo`. `cargo 1.91.0`,
`rustc 1.91.0`, `rustfmt 1.8.0-stable`. Verify with
`~/.cargo/bin/cargo --version`.
**Lesson:** The toolchain is now installed. Use it for the pre-push gate
(`cargo fmt --check` + `cargo clippy`). Never push Rust code without
running the gate locally first.

---

### `cargo test` OOM-killed — 2026-11-16

**Error:** `cargo test --workspace` was OOM-killed on the VM (6 GB
limit), even though clippy passed.
**Cause:** The full workspace compile + test exceeds the VM's memory.
**Fix:** Do not run `cargo test`, `cargo clippy` on the whole workspace
with default parallelism, or full builds locally. Limit jobs
(`CARGO_BUILD_JOBS=2`) and prefer `cargo fmt --check` plus targeted
clippy. Let GitHub CI do the heavy compile/test and the Android build.
**Lesson:** Local checks are `fmt` and targeted clippy only. CI does the
rest. A local OOM is a machine limit, not a code bug — do not "fix" the
code for it.

---

### Sparse clone is missing vendor asset files — 2026-12-02

**Error:** Local clippy failed with `couldn't read
vendor/lemon-studio/os-theme/src/../themes/<name>.flstheme: No such file
or directory`, then the same for `vendor/lemon-studio/os-ui/fonts/*.ttf`.
The crates could not compile (`os-theme`, then `os-ui`).
**Cause:** The working clone is a sparse shallow clone
(`~/workspace/projects/Fl-mobile-clone-graphify`) whose sparse-checkout
only included `src/`, `crates/`, `tests/`, `Cargo.toml`, `Cargo.lock` and
`REDESIGN.md`. Vendor crates read asset files at compile time with
`include_str!` / `include_bytes!`, and those asset directories were not
checked out.
**Fix:** Add the missing paths to the sparse checkout, then re-run:
```bash
git sparse-checkout add vendor/lemon-studio/os-theme/themes
git sparse-checkout add vendor   # whole vendor tree, safest
```
**Lesson:** If a local compile fails with `couldn't read vendor/...`,
the sparse clone is missing files — fetch them with
`git sparse-checkout add <path>`. It is a clone problem, not a code
problem. Do not edit code to work around a missing file.

---

### Clippy argument order — 2026-12-02

**Error:** `error: Unrecognized option: 'message-format'` from
clippy-driver, and the crate failed to compile.
**Cause:** `--message-format short` was placed **after** the `--`
separator, so cargo passed it to rustc/clippy-driver instead of using it
itself.
**Fix:** Cargo options go **before** `--`, rustc/clippy flags after it:
```bash
cargo clippy --workspace --all-targets --message-format short -- -D warnings
```
**Lesson:** Everything after `--` is a rustc flag. Cargo's own options
(`--message-format`, `--workspace`, `--all-targets`) go before it.
