# Push and access errors

Pushing to GitHub and the permissions around it. Owner:
`thematuuuu-netizen`. Repo: `Fl-mobile-clone`, branch `main`.

Push method: the push tool (`github push-files`) with a NUL-delimited
paths file (`printf 'path1\0path2\0...'`, ending in NUL). See
[`05-local-toolchain.md`](05-local-toolchain.md) for the local clone
setup.

---

### Push 404s — 2026-12-02

**Error:** First Piece 1e push attempt 404'd.
**Cause:** A typo in the owner name: `thematuuu-netizen` (three u's).
**Fix:** The owner is `thematuuuu-netizen` — **four** u's. Verified via
`github accounts`.
**Lesson:** The owner name has four u's. Three u's 404s. Copy it, do not
type it from memory.

---

### 403 pushing workflow files — 2026-11-16

**Error:** Pushing a change to `.github/workflows/*` returns 403
(GitHub Apps without the workflows permission).
**Cause:** The GitHub App token used by the tooling cannot write workflow
files. This is by design, not a bug in the push.
**Fix:** Workflow changes go through the GitHub web UI: open the file in
the repo, edit, commit. The user added the Android workflow this way
(commit `0c7200f`, 2026-11-16) and removed the `native-multicore` job
from `ci.yml` the same way (2026-12-02).
**Lesson:** Never attempt to push workflow files with the push tool. It
will always 403. Prepare the file, hand it to the user, and let them apply
it in the web UI.

---

### Every push needs a tap — ongoing

**Error:** A push waits on an approval card and does not go through on
its own.
**Cause:** GitHub writes have no standing Allow — the permission setting
offers only **Ask / Deny**, by design. Reads are Allow, background sync
is Allow; only writes ask, one card per push.
**Fix:** The user taps the card in the app. If a card expires, re-issue
the push from the already-prepared state — never rebuild from scratch.
**Lesson:** Do not suggest flipping the setting to Allow; Allow does not
exist for GitHub writes. Autonomy stops at the push: work can proceed
without waiting, but the push itself always needs the user's tap.
