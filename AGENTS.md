# Instructions for coding agents

For every agent that works in this repository, Codex included. [CLAUDE.md](CLAUDE.md) holds the complete rules of development and testing: read it before changing code. If the two disagree, CLAUDE.md is right.

TabSpace is a workspace manager for Windows 11, in Rust, with one dependency. It moves the windows of the user: a mistake can make a window hard to reach.

## Always

- **English** in everything that is written in the project: code, comments, commits, pull requests, documents. Exceptions: `locales/<code>.lang`, `installer/languages/<code>.isl` and `docs/i18n/<code>/`.
- A branch (`docs/…`, `fix/…`, `feat/…`) from `origin/main`, or from the branch the owner names. Atomic Conventional Commits.
- Without an explicit approval of the owner: no merge into `main`, no force-push, no rewritten history, no tag, no release, no published file.
- The repository is **public**: no personal data, name of an account, path of a computer, title of a window or picture of a real desktop.
- Say what was run and what was not. Never claim a test that did not happen.

## Never on the computer of the user

- Read, change or delete a folder `state` or `etat`, wherever it is: these are the groups and workspaces of the user.
- Start `tabspace.exe`, `bench.exe`, `run-tests.ps1` or an installer of TabSpace without being asked: they move windows and take the mouse.
- Stop a TabSpace that is running, restart Explorer, change a setting of Windows.

## Translations

Follow [the task](docs/i18n/TRANSLATION_TASK.md), step by step: it leads to [TRANSLATING.md](TRANSLATING.md), the [glossary](docs/i18n/GLOSSARY.md) and the [list of what to translate](docs/i18n/MANIFEST.md). In short:

- one file `installer/languages/<code>.isl` for each language, copied from `en.isl`;
- one file `locales/<code>.lang` for each language, made with `cargo run --bin tabspace-cli -- language new …`;
- keys, `{names}`, names of commands and of settings are never translated;
- **Space** and **Workspace** are two different things;
- one file `locales/reviewed/<code>.txt`, written by the command `acknowledge` once each text was read against the English one, never by hand;
- a language is linked from the README only when its first files are complete;
- nothing in `src/` changes for a translation.

These commands only read files and are safe to run:

```powershell
cargo run --bin tabspace-cli -- language check locales/fr.lang
cargo run --example i18n -- status
cargo run --example i18n -- diff --lang fr --json
cargo run --example i18n -- check
cargo test --test locales
```

`acknowledge` says that a text **was read** against the English one. Never use it to silence a warning.

## Texts of the interface

A new text goes in `locales/en.lang` under a key that says where it is used, and is asked for with `tr!("key")`, `tr!("key", name = value)` or `trn!("key", number)`. Whole sentences
only: never one built from pieces. To change an English text, change it and **keep its key**: every translation of it is then reported
as stale. Another key is for another message, or for values that no longer fit. A change of English does not need the translations: the checks give warnings, and pass. Do not translate, and do not run
`acknowledge`, unless that is the task. [More](TRANSLATING.md#changing-an-english-text). Logs, names of commands, settings and `--json` are not texts of the interface.

## Before a commit

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

The path of the build folder must be short (`CARGO_TARGET_DIR`), otherwise the linker fails.
