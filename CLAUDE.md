# TabSpace: development guide

Workspace manager for Windows 11, written in Rust. Read `docs/STATUS.md` first, then `ARCHITECTURE.md`
(section "Rules that must hold").

## Language: English everywhere in the project

Permanent rule, for every session and contributor. The following are always written in English: source code,
names (variables, functions, types, modules, files), comments, documentation, test names and descriptions,
configuration keys, logs, error messages, user interface text, commit messages, branch names, pull requests,
GitHub Actions workflows, release notes. English is the application's default language.

The only French is the conversation with the owner: explanations, summaries, questions and reports to them are
always in French.

Renaming a configuration key or a persisted file requires a migration that keeps existing installations working,
and a test for it.

## Git

- Remote: `https://github.com/V1rg1lee/TabSpace`. **It is public**, history, pull requests and workflow logs included:
  no personal data, local path or window title in anything pushed. MIT license.
- Never work on `main`; use `fix/…`, `feat/…`, `docs/…`.
- Atomic commits, Conventional Commits, in English. Push validated work to the development branch.
- Without the owner's explicit approval: no merge into `main`, force-push, history rewrite, tag or release.
- Pull requests are opened by Claude's own account: push the branch, then
  `gh workflow run open-pull-request.yml -f branch=<branch>`.
- Never commit local state (`state/`, `etat/`), logs, recovery journals, executables or personal data.

## Commands

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
.\build.ps1            # optimized build, executables copied here
.\run-tests.ps1 quick  # scenarios on real windows; do not touch the mouse
```

The build folder needs a short path (`CARGO_TARGET_DIR`), otherwise the linker fails.

## Rules

- Plain, short English. No window titles in logs.
- A single dependency (`windows-sys`). Adding one needs a written reason in `ARCHITECTURE.md`.
- Every `unsafe` block has a `SAFETY` comment. Windows of other programs go through `platform/window`.
- A fixed defect gets a scenario or a test that failed before.
- Do not write "fixed" or "compatible" without a test. Otherwise write "not verified" in `docs/COMPATIBILITY.md`.
- Movement and latency claims need a measurement of what the screen shows, not only of API calls
  (`bench movement`, see `docs/BENCHMARKS.md`).

## Forbidden on the owner's computer

- Restarting or stopping Explorer: the RustyFiles dock prevents it from coming back on its own.
- Changing touchpad settings without approval.
- Stopping an application the test did not start. The bench refuses to click outside its own windows.

## Tests

- Scenarios share the mouse and the screen: **one at a time**.
- A group created by command does not always get the foreground, so `trio()` clicks every tab.
- `DISTURBED`: someone used the mouse during the test; the bench tries again.
- `TABSPACE_TRACE=<file>` records every decision, but slows things enough to hide some races.
