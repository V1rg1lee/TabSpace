# Task: add languages to TabSpace

Ready to be given to a contributor or to a coding agent, such as Codex. Keep the languages you want in the first line.

> Add complete French, Simplified Chinese, Japanese, German, Spanish, Brazilian Portuguese, Korean and Dutch localization to TabSpace, by following docs/i18n/TRANSLATION_TASK.md.
> Translate the interface, the installer and the documents marked "first" in docs/i18n/MANIFEST.md, validate them, and change nothing in src/.

## Before

1. Read [AGENTS.md](../../AGENTS.md), [TRANSLATING.md](../../TRANSLATING.md), the [glossary](GLOSSARY.md) and the [list of documents and languages](MANIFEST.md).
2. Start a branch, `docs/translations`, from the branch the owner names. By default `origin/main`; if it has no `examples/i18n` yet, `origin/feat/first-public-alpha`. Never work on `main`.
3. `cargo test --test locales` and `cargo run --example i18n -- check` pass before anything is changed.
4. Read [how the English texts are followed](../../TRANSLATING.md#following-the-english-texts): a language is finished only when each of its texts was read again and written down as such.

## For each language, one after the other

| Step | Result |
|---|---|
| 1. Choose the words of the glossary | a section at the end of `GLOSSARY.md` |
| 2. `cargo run --bin tabspace-cli -- language new <code> <forms> <name>`, with the words of the [list](MANIFEST.md#languages-planned), then move the file | `locales/<code>.lang`, about 1300 lines |
| 3. Translate, section after section, with the English above each key | no `#` left in front of a key |
| 4. `cargo run --bin tabspace-cli -- language check locales/<code>.lang` | "Nothing is wrong" once `@state = complete` |
| 5. Copy `installer/languages/en.isl` and translate it, as [here](../../TRANSLATING.md#the-installer) | `installer/languages/<code>.isl`, about 40 lines |
| 6. Translate the documents marked **first** | `docs/i18n/<code>/…` |
| 7. [Read everything again](#reading-again) as a user would, against the English: same word for the same thing, nothing copied word for word, buttons no longer than needed | corrections, and `locales/reviewed/<code>.txt` |
| 8. Link it: line of the languages in `README.md` and in each translated README, "Languages" in `CHANGELOG.md` | see below |
| 9. `cargo run --example i18n -- check --release` | "ready for a release" |
| 10. One commit | `docs: French translation` |

Finish a language before the next one. If the work must stop, what is committed is complete and can be used; a language half done stays out, or keeps `@state = draft` and no link.

## Reading again

This is a second pass, after the translation, not a formality: `acknowledge` says that the text was read. Part after part, such as `menu.`, `command.`, `workspaces.`, then the capital letters of the installer:

1. `cargo run --example i18n -- diff --lang <code> --under menu. --to <file>` makes a sheet, outside of the project. Each text is there beside the English one.
2. Read each one. Correct the wrong ones in their file. A corrected text needs a new sheet: give another name of file.
3. Put `[x]` in front of those that are right, then `cargo run --example i18n -- acknowledge --lang <code> --from <file>`.
4. For each document read against its English page: `cargo run --example i18n -- acknowledge --lang <code> --document docs/QUICKSTART.md`. This writes its first line.

`cargo run --example i18n -- status` says what is left. Never write `locales/reviewed/<code>.txt` by hand or with a script, and never mark a text that was not read.

If an English text changes while the work goes on, `diff --lang <code>` shows it as stale: read it again.

## Links

- The line of the languages has its place in `README.md`, between `<!-- languages` and `<!-- end of the languages -->`: only links there. It makes no translated README stale. `English` first, then each language by its own name:
  `<p align="center">English · <a href="docs/i18n/fr/README.md">Français</a></p>`. In a translated README: `../../../README.md`, `../de/README.md`.
- From `docs/i18n/fr/`: a translated page is `QUICKSTART.md`, an English one `../../TABS.md`, a picture `../../images/real-tabs.png`, a file of the root `../../../LICENSE`.
- The part after `#` is made from the **translated** heading. The check refuses a wrong one.
- The blocks between `<!-- before the release -->` and `<!-- end -->` are translated too, and the two marks kept as they are: `scripts/package-release.ps1` takes them out.

## At the end

1. `cargo test --all-features` and `cargo fmt --all -- --check` pass. `cargo run --example i18n -- check --release` says that everything is ready, and
   `cargo run --example i18n -- status` shows only texts up to date for each language.
2. `git diff --stat <branch of the start>` lists only `locales/`, `installer/languages/`, `docs/i18n/`, `README.md` and `CHANGELOG.md`.
3. Push the branch. No merge, tag or release.
4. The report says: how much is translated for each language, which sentences are doubtful, and that **nothing was seen on a real screen**. Do not claim that a language was reviewed by a
   native speaker if it was not.

## Not part of it

- Any file of `src/`. If a sentence cannot be translated correctly, write it in the report: the English text must change, and that is another task.
- `locales/en.lang`, `installer/languages/en.isl`, `ChineseSimplified.isl`, `tabspace.iss`, names of commands, settings, `--json`, pictures, `examples/i18n`.
- Running `tabspace.exe`, the bench (`bench.exe`, `run-tests.ps1`) `build.ps1` or an installer: the first two move the windows of the user, and the executables of the release are already validated.

## Afterwards, by the owner

A translation is a text until someone has seen it. For each language: [look at the result](../../TRANSLATING.md#looking-at-the-result) in the program, with the installer in that language too, then make the archive and the installer again, with the same
executables: [checklist](../releases/CHECKLIST.md).
