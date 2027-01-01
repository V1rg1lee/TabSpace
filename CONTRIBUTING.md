# Contributing to TabSpace

Thank you for your interest. The project is young, and one person maintains it: answers can take some days.

## Before you write code

- **A defect**: open an issue with the *Problem* form. A security problem goes through [another way](SECURITY.md).
- **An idea**: open an issue first, and wait for an answer before a large change. The [roadmap](ROADMAP.md) says what is planned.
- **A small correction** (a typo, a wrong link): open a pull request directly.

Read [ARCHITECTURE.md](ARCHITECTURE.md), at least the section "Rules that must hold". The state of the project is in [docs/STATUS.md](docs/STATUS.md).

## Get started

You need Windows 11, Git, Rust 1.88 or later and the C++ tools of Visual Studio.

Without write access, fork the repository, then work on a branch of your fork. Never work on `main`: it only changes by pull requests.

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

These are also run on every pull request, with a release build. If the linker fails because a path is too long, set `CARGO_TARGET_DIR` to a short folder.

## Tests on real windows

The scenarios move real test windows, so they cannot run on GitHub. They use the mouse: leave it alone meanwhile, and start them from an ordinary terminal.

```powershell
.\build.ps1
.\run-tests.ps1 quick
```

Other series: `integration`, `commands`, `tabs`, `drag`, `crashes`, `groups`, `desktops`, `mission`, `workspaces`, `split`, `screens`, `languages`, `all`. The bench really clicks: it
waits until the computer is unused, and refuses to click outside its own windows. `SKIP` marks a scenario that needs a
second screen, on a computer that has only one: it is counted apart, neither passed nor failed. Say so in the pull request.

You do not have to run everything: run what your change can break, one series at a time, and say in the pull request what you ran and what you did not. If you cannot run the scenarios, say so.
The tests only touch windows that they opened themselves. Never weaken this protection, and never remove or relax a test to make it pass.

## Rules of the code

- Everything in the repository is in plain, short English.
- A corrected defect comes with a test or a scenario that failed before.
- One dependency only, `windows-sys`. Another one needs a written reason in `ARCHITECTURE.md`.
- Every `unsafe` block has a `SAFETY` comment. Windows of other programs go through `platform/window`.
- No injection into other programs, no driver, no administrator rights.
- A setting or a saved file that changes its name needs a migration, and a test for it: existing installations must keep working.
- Write "fixed" or "compatible" only with a test. Otherwise write "not verified" in [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md).

`CLAUDE.md` holds the detailed guide used with Claude Code. Parts of it concern the computer of the owner only.

The installer has its own [guide](installer/README.md) and its own test, which runs only on a machine of GitHub.

## Documents and pictures

To change an English text, keep its key: [the translations are told by themselves](TRANSLATING.md#changing-an-english-text), and nothing waits for them until a release.

`cargo test --test locales` checks the links between documents, their headings, and that each new document is in the [list of what is translated](docs/i18n/MANIFEST.md) or not.

The film at the top of the README is a drawn illustration, attached to GitHub: its address is alone on its line, without which it is not played. It is made outside of this repository, and
its caption says that it is animated.

The pictures `docs/images/real-*.png` come from a recording of the real program, with invented content only. To make them again, on a computer with VS Code and Git for Windows, from an ordinary terminal:

1. `tests\real-apps.ps1 -demo` opens the applications, each with an empty profile, on the content of `tests\demo-content.ps1`, and gives `BENCH_WINDOWS`. The video of the film is drawn
   there by `tests\demo-video.cs`: nothing is downloaded;
2. `bench.exe film`, with `BENCH_SHOTS` set to an empty folder, records the scenes with the real TabSpace;
3. `assets\make-film.ps1 -scenes <that folder> -to docs\images -only stills` makes the pictures. Without `-only`, it also makes a GIF and an MP4, which are not kept here. `assets\montage.cs` puts the
   windows on the background, with the titles and the keys; what is in the windows is never drawn or accelerated. `-only look` first: one picture of all the film.

Look at the result, picture by picture, before it is committed.

## Branches, commits, pull requests

- Branches: `feat/…`, `fix/…`, `docs/…`.
- Commits: small, in English, with [Conventional Commits](https://www.conventionalcommits.org): `fix: keep the size of a group`.
- Add a line to [CHANGELOG.md](CHANGELOG.md) when a user can see the change.
- One subject for each pull request. It must be up to date with `main` and the check must pass before it is merged.
- Help from an AI tool is welcome. Say so, and answer for the result as for your own code.

**Everything here is public**, history included. No window titles, names of documents, personal paths, logs of a real use, `state` folders or executables. Look at your screenshots before you send them.
You can hide your address in commits with the [private address of GitHub](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-email-preferences/setting-your-commit-email-address).

By contributing, you agree that your work is published under the [MIT license](LICENSE).
