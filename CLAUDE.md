# TabSpace: development guide

Workspace manager for Windows 11, written in Rust. Read `docs/STATUS.md` first, then `ARCHITECTURE.md`
(section "Rules that must hold").

## Language: English everywhere in the project

Permanent rule, for every session and contributor. The following are always written in English: source code,
names (variables, functions, types, modules, files), comments, documentation, test names and descriptions,
configuration keys, logs, error messages, user interface text, commit messages, branch names, pull requests,
GitHub Actions workflows, release notes. English is the application's default language.

Exceptions: the translations, `locales/<code>.lang`, `installer/languages/` and `docs/i18n/<code>/`, see `TRANSLATING.md`. A new text of the interface goes in `locales/en.lang` and is asked for with
`tr!` or `trn!`; `cargo test --test locales` checks both. An English text changes under the same key, without its translations: `cargo run --example i18n -- check` reports those that are behind, and
only a release needs them. `acknowledge` means that someone read the translation against the English: never run it to remove a warning.

The only French otherwise is the conversation with the owner: explanations, summaries, questions and reports to them are
always in French.

Renaming a configuration key or a persisted file requires a migration that keeps existing installations working,
and a test for it.

## Git

- Remote: `https://github.com/V1rg1lee/TabSpace`. **It is public**, history, pull requests and workflow logs included:
  no personal data, local path or window title in anything pushed. MIT license.
- Never work on `main`; use `fix/…`, `feat/…`, `docs/…`. GitHub enforces it, for the owner too: `main` changes only by a pull request
  that is up to date and whose check `checks` passed. A merged branch is deleted on GitHub: start the next one from `origin/main`.
- A pushed `v*` tag can no longer be moved or deleted: check the commit before pushing it.
- Atomic commits, Conventional Commits, in English. Push validated work to the development branch.
- Without the owner's explicit approval: no merge into `main`, force-push, history rewrite, tag or release.
- Pull requests are opened by Claude's own account: push the branch, then
  `gh workflow run open-pull-request.yml -f branch=<branch>`. The secret it needs is in the environment `claude`, open to `main` only.
  Read the description afterwards, and correct it if it says something wrong.
- Never commit local state (`state/`, `etat/`), logs, recovery journals, executables or personal data.
- Before anyone else gets write access: in the rule of `main`, one approval and the review of code owners (`.github/CODEOWNERS`).
  Without it, a change of the workflow merged into `main` could read the secret.

## Commands

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --test locales   # languages and links between documents
cargo run --example i18n -- check   # translations: mistakes, and what is behind English. --release before a release
.\build.ps1            # optimized build, executables copied here
scripts\package-release.ps1 -From <folder> -To <folder>   # archive and installer of executables already built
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
- Installing or removing TabSpace: `tests/installer.ps1` runs on a machine of GitHub only (workflow *Installer*).
- Stopping an application the test did not start. The bench refuses to click outside its own windows.

## Testing policy

Permanent rule. Expensive tests run at the end of a milestone, not after every change.

**While developing**, run only what the change can break:

- the unit tests of the changed modules, and the smallest scenario that covers it (`.\bench.exe <scenario>`);
- the reported problem itself, reproduced before and after;
- short measurements (one mover, one count of windows), never the same benchmark twice on unchanged code;
- incremental builds, and one expensive check for several related changes.

Visibility, positions, recovery and threads always get their targeted safety scenarios (`drag-*`, `crash`,
`double-crash`), even for a small change.

**At the end of a milestone**, once, when the targeted tests pass, in this order:

1. finish the source: nothing changes after this point;
2. format and clippy;
3. all unit tests;
4. build the final optimized executable (`.\build.ps1`), the one that is delivered;
5. write down its SHA-256;
6. the complete integration series on this very file;
7. endurance with real applications on this very file;
8. final benchmarks on this very file;
9. check that the delivered file has the same SHA-256.

A quick build never replaces it silently. The executable is not rebuilt or changed after this validation; if it is, the
results must be looked at again. If something fails: investigate with targeted tests, fix, then validate the new
executable. Until all of this is done, it is called an **incompletely validated candidate**.

Reports say for each check: passed, failed, skipped, not run, passed on a quick build only, or passed on the delivered
executable.

Never remove, weaken, skip or bend a test to save time.

## Tests

- The bench starts its own TabSpace (`TABSPACE_INSTANCE`): the one in daily use can keep running, except for `upgrade`.
- Never run two series, or a compilation, at the same time as a measurement.
- Isolation is enforced by the programs, not by scripts (`src/recovery/isolation.rs`, scenario `isolation`). A test instance
  stops at once unless its state folder carries the marker that only the bench writes, in an empty folder; it groups only
  windows of class `TabSpaceTest…`, or those listed in `BENCH_WINDOWS`, opened on purpose. The bench chooses its folder
  itself, kills only programs standing next to it, and Windows closes its test windows with it. Never weaken this.
- Real applications are opened only by `tests/real-apps.ps1`: VS Code twice and the terminal of Git, each with all of its storage in an empty folder. The bench refuses any other
  window in `BENCH_WINDOWS`. Closing them checks, by dates only, that the storage of the user was not written. An application whose whole storage cannot be moved, like
  those of the Store (Calculator, Terminal, Firefox here), is never opened by a test. Until 0.6.0, VS Code was given `--user-data-dir` only, and wrote in the
  `.vscode-shared` of the user. Moving its data is not enough either: `argv.json` is written in the profile of the user, so HOME and USERPROFILE are moved too.
- `real-apps.ps1 -demo` and `bench.exe film` record the real program, for the pictures `docs/images/real-*.png` (the film of the README is drawn, outside of this repository): see [CONTRIBUTING.md](CONTRIBUTING.md#documents-and-pictures).
- Start scenarios from an ordinary terminal. Under an application installed as a package (MSIX), changes of desktops are never
  announced, because a part of the registry is a private copy.
- Scenarios share the mouse and the screen: **one at a time**.
- A group created by command does not always get the foreground, so `trio()` clicks every tab.
- `DISTURBED`: someone used the mouse during the test; the bench tries again.
- `TABSPACE_TRACE=<file>` records every decision, but slows things enough to hide some races.
