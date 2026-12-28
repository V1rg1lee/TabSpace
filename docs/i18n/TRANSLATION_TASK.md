# Task: add languages to TabSpace

Ready to be given to a contributor or to a coding agent, such as Codex. Keep the languages you want in the first line.

> Add complete French, Simplified Chinese, Japanese, German, Spanish, Brazilian Portuguese, Korean and Dutch localization to TabSpace, by following docs/i18n/TRANSLATION_TASK.md.
> Translate the interface, the installer and the documents marked "first" in docs/i18n/MANIFEST.md, validate them, and change nothing in src/.

## Before

1. Read [AGENTS.md](../../AGENTS.md), [TRANSLATING.md](../../TRANSLATING.md), the [glossary](GLOSSARY.md) and the [list of documents and languages](MANIFEST.md).
2. Start a branch, `docs/translations`, from the branch the owner names. By default `origin/main`; if it has no `docs/i18n/MANIFEST.md` yet, `origin/feat/first-public-alpha`. Never work on `main`.
3. `cargo test --test locales` passes before anything is changed.

## For each language, one after the other

| Step | Result |
|---|---|
| 1. Choose the words of the glossary | a section at the end of `GLOSSARY.md` |
| 2. `cargo run --bin tabspace-cli -- language new <code> <forms> <name>`, with the words of the [list](MANIFEST.md#languages-planned), then move the file | `locales/<code>.lang`, about 1300 lines |
| 3. Translate, section after section, with the English above each key | no `#` left in front of a key |
| 4. `cargo run --bin tabspace-cli -- language check locales/<code>.lang` | "Nothing is wrong" once `@state = complete` |
| 5. Copy `installer/languages/en.isl` and translate it, as [here](../../TRANSLATING.md#the-installer) | `installer/languages/<code>.isl`, about 40 lines |
| 6. Translate the documents marked **first**, each with its first line | `docs/i18n/<code>/…` |
| 7. Read it again as a user would: same word for the same thing, nothing copied from English word for word, buttons no longer than needed | corrections |
| 8. Link it: line of the languages in `README.md` and in each translated README, "Languages" in `CHANGELOG.md` | see below |
| 9. One commit | `docs: French translation` |

Finish a language before the next one. If the work must stop, what is committed is complete and can be used; a language half done stays out, or keeps `@state = draft` and no link.

## Links

- The line of the languages has its place marked in `README.md`. `English` first, then each language by its own name:
  `<p align="center">English · <a href="docs/i18n/fr/README.md">Français</a></p>`. In a translated README: `../../../README.md`, `../de/README.md`.
- From `docs/i18n/fr/`: a translated page is `QUICKSTART.md`, an English one `../../TABS.md`, a picture `../../images/real-tabs.png`, a file of the root `../../../LICENSE`.
- The part after `#` is made from the **translated** heading. The check refuses a wrong one.
- The blocks between `<!-- before the release -->` and `<!-- end -->` are translated too, and the two marks kept as they are: `scripts/package-release.ps1` takes them out.

## At the end

1. `cargo test --all-features` and `cargo fmt --all -- --check` pass. `cargo test --test locales -- --nocapture` says 100 % for each language and no page behind.
2. `git diff --stat <branch of the start>` lists only `locales/`, `installer/languages/`, `docs/i18n/`, `README.md` and `CHANGELOG.md`.
3. Push the branch. No merge, tag or release.
4. The report says: how much is translated for each language, which sentences are doubtful, and that **nothing was seen on a real screen**. Do not claim that a language was reviewed by a
   native speaker if it was not.

## Not part of it

- Any file of `src/`. If a sentence cannot be translated correctly, write it in the report: the English text or its key must change, and that is another task.
- `locales/en.lang`, `installer/languages/en.isl`, `ChineseSimplified.isl`, `tabspace.iss`, names of commands, settings, `--json`, pictures.
- Running `tabspace.exe`, the bench (`bench.exe`, `run-tests.ps1`) `build.ps1` or an installer: the first two move the windows of the user, and the executables of the release are already validated.

## Afterwards, by the owner

A translation is a text until someone has seen it. For each language: [look at the result](../../TRANSLATING.md#looking-at-the-result) in the program, with the installer in that language too, then make the archive and the installer again, with the same
executables: [checklist](../releases/CHECKLIST.md).
