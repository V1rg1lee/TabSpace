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

## Branches, commits, pull requests

- Branches: `feat/…`, `fix/…`, `docs/…`.
- Commits: small, in English, with [Conventional Commits](https://www.conventionalcommits.org): `fix: keep the size of a group`.
- Add a line to [CHANGELOG.md](CHANGELOG.md) when a user can see the change.
- One subject for each pull request. It must be up to date with `main` and the check must pass before it is merged.
- Help from an AI tool is welcome. Say so, and answer for the result as for your own code.

**Everything here is public**, history included. No window titles, names of documents, personal paths, logs of a real use, `state` folders or executables. Look at your screenshots before you send them.
You can hide your address in commits with the [private address of GitHub](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-email-preferences/setting-your-commit-email-address).

By contributing, you agree that your work is published under the [MIT license](LICENSE).
