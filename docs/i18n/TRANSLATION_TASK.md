# Task: add languages to TabSpace

Ready to be given to a contributor or to a coding agent. Replace the languages of the first line.

> Add complete French, Dutch and German localization to TabSpace. Follow AGENTS.md and TRANSLATING.md. Translate the interface resources and user-facing documentation, validate the
> translations, and do not modify the window-management engine.

## Before

1. Read [AGENTS.md](../../AGENTS.md), [TRANSLATING.md](../../TRANSLATING.md) and the [glossary](GLOSSARY.md).
2. Start a branch from `origin/main`: `docs/translations`. Never work on `main`.
3. `cargo test --test locales` passes before anything is changed.

## For each language

| Step | Result |
|---|---|
| 1. Choose the words of the glossary | a section at the end of `GLOSSARY.md` |
| 2. `cargo run --bin tabspace-cli -- language new <code> <forms> <name>`, then move the file | `locales/<code>.lang`, about 1300 lines |
| 3. Translate, section after section, with the English above each key | no `#` left in front of a key |
| 4. `cargo run --bin tabspace-cli -- language check locales/<code>.lang` | "Nothing is wrong" once `@state = complete` |
| 5. Translate `README.md`, `docs/QUICKSTART.md`, `docs/RECOVERY.md`, `docs/USER_GUIDE.md` | `docs/i18n/<code>/…`, with the first line that names the English commit |
| 6. Read it again as a user would: same word for the same thing, no sentence copied from English word for word | corrections |

French: `fr zero-one Français`. Dutch: `nl one Nederlands`. German: `de one Deutsch`.

## At the end

1. Links between languages at the top of `README.md` and of each translated one. The link to the English README of a translated page is `../../../README.md`.
2. `cargo test --all-features` passes; `cargo fmt --all -- --check` too.
3. `git diff --stat origin/main` lists only `locales/`, `docs/i18n/`, `README.md` and `CHANGELOG.md`.
4. One commit for each language: `docs: French translation`. In English, like the description of the pull request.
5. The report says: how much is translated for each language, what was not seen on a real screen, and which sentences are doubtful. **Do not claim that a language was reviewed by a
   native speaker if it was not.**

## Not part of it

- Any file of `src/`. If a sentence cannot be translated correctly, write it in the report: the English text or its key must change, and that is another task.
- `locales/en.lang`, names of commands, settings, `--json`.
- Merging, tags, releases.
- Running the bench (`bench.exe`, `run-tests.ps1`): it takes the mouse and the screen of the computer.
