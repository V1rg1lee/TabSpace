# Translating TabSpace

A language is **one text file**. No compilation, no code: write it, put it in the folder `locales`, choose it. English is the reference, inside the program.

| | |
|---|---|
| Texts of the program | [`locales/en.lang`](locales/en.lang), the only English source. Never translate this file itself |
| A translation | `locales/<code>.lang`, such as `fr.lang`, `nl.lang`, `pt-BR.lang` |
| Texts of the installer | [`installer/languages/en.isl`](installer/languages/en.isl), then `<code>.isl` |
| Translated guides | `docs/i18n/<code>/` |
| What to translate, in which order, languages planned | [List](docs/i18n/MANIFEST.md) |
| Words to keep the same everywhere | [Glossary](docs/i18n/GLOSSARY.md) |
| A task ready to give to someone or to a coding agent | [TRANSLATION_TASK.md](docs/i18n/TRANSLATION_TASK.md) |

## In five steps

From the folder of the program. In a clone of the source without a build, `cargo run --bin tabspace-cli --` replaces `.\tabspace-cli.exe`.

1. Make the file. It holds every text to translate, with the English above each one:

   ```powershell
   .\tabspace-cli.exe language new fr zero-one Français
   ```

   `fr` is the code of the language, `zero-one` its [way of counting](#numbers), and the rest its own name. The file `fr.lang` appears in the present folder. An existing file is never replaced.
2. Translate. Remove the `#` in front of a key once its text is written.
3. Check, as often as you like:

   ```powershell
   .\tabspace-cli.exe language check fr.lang
   ```
4. Try it: put the file in the folder `locales` beside `tabspace.exe` (or in `state\locales`, which an update does not touch), then **icon > Settings > General > Language**. After a change of the file, press **Look for languages again**.
5. When every text is there and was read again, write `@state = complete`. The check must then say that nothing is wrong.

To give it to the project, there is one more thing: [saying what was read](#following-the-english-texts).

## The file

UTF-8, one text per line, `key = text`. A line that starts with `#` is a comment.

```text
@format = 1
@code = fr
@name = Français
@plural = zero-one
@state = draft

# Close
common.close = Fermer

# Group “{name}”
workspaces.group.named = Groupe « {name} »
```

| Rule | |
|---|---|
| The key | never changed, never translated. It says where the text is used: `inputs.…`, `workspaces.…`, `cli.…` |
| `{name}` | replaced by the program. Each one must stay, spelled the same; its place in the sentence is free. No other may be added |
| `\n` | a new line. `\\` is a backslash, `\s` a space at the start or the end of a text |
| Length | at most 512 KB for the file. Buttons and names of commands should stay near the length of the English: long ones are cut with `…` |
| What it is | only texts. A file cannot start anything, name a file to open, or change what a command does |

### Numbers

A text that depends on a number has one line for each form that the language needs. `{n}` is the number.

```text
count.tabs[one] = {n} onglet
count.tabs[other] = {n} onglets
```

The word given to `language new` says which forms these are. The template already has the right lines.

| Word | Forms | For example |
|---|---|---|
| `same` | other | Japanese, Chinese, Korean, Vietnamese, Thai |
| `one` | one (1), other | Dutch, German, English, Spanish, Italian, Swedish |
| `zero-one` | one (0 and 1), other | French, Brazilian Portuguese |
| `slavic` | one, few, many | Russian, Ukrainian, Serbian |
| `polish` | one, few, many | Polish |
| `czech` | one, few, other | Czech, Slovak |
| `slovenian` | one, two, few, other | Slovenian |
| `romanian` | one, few, other | Romanian |
| `lithuanian` | one, few, other | Lithuanian |
| `dual` | one, two, other | Hebrew |
| `arabic` | zero, one, two, few, many, other | Arabic |

Another family needs a few lines in `src/model/text.rs`, with their test.

### Words that find a command

`command.<name>.title` is its name in the menus and the palette, `.about` one sentence about it, `.words` other words that a person could type to find it, separated by spaces. Choose
words of your language for `.words`: they need not follow the English ones. The English names and words always find the command too.

## The installer

The buttons and the usual pages of the installer are translated by Inno Setup. What is ours, about 40 lines, is in `installer/languages/en.isl`:

1. Copy it to `installer/languages/<code>.isl`, the same code as your `.lang` file, in UTF-8.
2. Translate what is on the right of each `=`. Keep the names on the left, `%1` (a folder or a program) and `%n` (a new line).
3. Use the words of your `.lang` file, and those of Windows in your language for *Start menu*, *taskbar*, *Desktop*.

Keep the options to one line of about 70 letters. The languages offered are found by the presence of the file: `tabspace.iss` already knows those of the [list](docs/i18n/MANIFEST.md#languages-planned); another one needs a line
there. A lost `%1` or `%n` is refused at once; a missing text, or a complete language without its installer, before a release. The language of the installer is proposed for TabSpace, and can be changed there.

## What is never translated

- the keys, the lines `@format` and `@code`, the names between `{ }`;
- the names of commands (`tabs.next`), the words of the command line (`tabs next`, `--json`), the keys and values of `settings.txt`, the format of the workspaces;
- the answers with `--json`: programs read them. They stay in English whatever the language, with the same fields;
- `diagnostic.log`, the comments of `settings.txt`, the names of the keys of the keyboard (`Ctrl`, `Left`, `PageUp`);
- names of products: TabSpace, Windows, Mission Control, Alt+Tab, VirtualBox… See the [glossary](docs/i18n/GLOSSARY.md);
- names given by the user to groups, tabs, Spaces and workspaces.

Titles of a table printed by the command line without `--json` are the names of the fields, and stay the same as well.

## What happens with an incomplete or wrong file

| Case | Effect |
|---|---|
| A text is missing | shown in English. The page of the languages says how much is translated |
| A line is wrong: unknown or repeated key, lost or added `{name}`, empty text, wrong form | this line only is ignored, and shown in English |
| Wrong head, not UTF-8, too big, or `@code` different from the name of the file | the file is refused, with the reason, on the page of the languages |
| The chosen file is gone or refused at the start | English, and the choice is kept |

TabSpace starts in all these cases. `language list` shows the same from a terminal.

## Adding it to the project

1. `locales/<code>.lang`.
2. The guides, in `docs/i18n/<code>/`, in the order of the [list](docs/i18n/MANIFEST.md). Translate a whole file or leave it out: no empty page.
   - Start each one with the line that names its English version: `acknowledge` [writes it](#documents). The check then says when the English page has changed since.
   - Pictures are not copied: `../../images/palette-light.png`. Those that show English texts can stay.
   - Links go to the translated page if it exists, else to the English one. Names of menus and buttons are those of your `.lang` file, word for word.
   - Commands, keys of settings and code blocks stay as they are.
3. `locales/reviewed/<code>.txt`, written by [`acknowledge`](#many-texts-at-once) after each text was read against the English one.
4. A line of links at the top of `README.md` and of each translated README, once a translation exists: “English · Français”, each word a link to its page.
5. The checks:

   ```powershell
   cargo run --example i18n -- check --release
   cargo test --test locales
   ```

   The first refuses a wrong line in any file and a translated page without its first line, and, in a language that says it is `complete`, everything that is not up to date. The second refuses a broken link
   between documents or to a heading. A `draft` may lack texts: it can be merged, shows as a draft in the program, and is left out of a release.
6. One line in `CHANGELOG.md`. A pull request, as [CONTRIBUTING.md](CONTRIBUTING.md) says. The engine that moves windows (`src/app`, `src/platform`, `src/recovery`, `src/spaces`) has no reason to change.

The archive and the installer of a release take every file of `locales` that says `@state = complete`, and are not made if one of them is behind.

## Following the English texts

English changes; a translation must not stay behind without anyone knowing. For each message, the project remembers **which English text the translation was read against**: the first 16 digits of its
SHA-256, in `locales/reviewed/<code>.txt`. When the English text changes, under the same key, the two differ and the translation is reported.

```text
app common.close d3b0a4c1e29f8876
installer TaskDesktop 5f0c9a7be1d24433
```

This file belongs to the project only: TabSpace never reads it, and a release does not hold it. It is written by a command, never by hand.

| Status | |
|---|---|
| up to date | read against the English text of today |
| missing | no translation, or a form of a counted text is missing |
| stale | the English text changed since. The translation is still used until someone reads it |
| obsolete | the English text was removed |
| untracked | a translation that nobody has said to have read |
| invalid | a lost or added `{name}` or `%1`, a wrong form, an empty text, a key that never existed |

What counts is what the message says, with all its forms: `count.tabs[one]` and `count.tabs[other]` are one message. Comments, order of the lines and ends of lines count for nothing. A change of the
values between braces makes the translation stale too, and TabSpace shows English until it is corrected.

These commands need a clone of the project, with Rust. They only read, except `acknowledge`:

```powershell
cargo run --example i18n -- status                      # a table: languages, texts, statuses
cargo run --example i18n -- diff --lang fr              # what needs someone, with the English and the translated text
cargo run --example i18n -- report --to report.md       # everything, for a person. --json for a program
cargo run --example i18n -- check                       # what the checks of a pull request run
cargo run --example i18n -- check --release             # what a release needs
cargo run --example i18n -- acknowledge --lang fr --key common.close --key TaskDesktop
```

`status`, `diff` and `report` take `--json`. `diff` can be limited: `--status stale,untracked`, `--under menu.`.

### After a change of English

1. `diff --lang fr` shows each text to look at. `git log -p -- locales/en.lang` shows what the English one was.
2. Correct the translation if it needs it. Often it does not.
3. Say that you read it: `acknowledge --lang fr --key …`. Without this, a corrected text stays stale: the tool cannot know that it was corrected for this reason.
4. An obsolete text: remove its lines.

### Many texts at once

A sheet shows each text beside the English one, and holds a box to mark:

```powershell
cargo run --example i18n -- diff --lang fr --under menu. --to sheet.txt
```

```text
[ ] app menu.close-several 6b1f0e7c2a9d4458 90ab3c1de4f57720
    en: Close several windows
    fr: Fermer plusieurs fenêtres
```

Read, put an `x` in the box of each text that is right, `[x]`, then:

```powershell
cargo run --example i18n -- acknowledge --lang fr --from sheet.txt
```

Only the marked ones are written down. If the English text or the translation changed after the sheet was made, everything is refused: make another sheet. There is no command for "everything is right". The sheet
is not committed.

### Documents

A translated page names its English version in its first line: [how](docs/i18n/MANIFEST.md#kept-up-to-date). `acknowledge --lang fr --document docs/QUICKSTART.md` writes this line, once the page was
read against the English one.

## Changing an English text

For whoever writes a function of TabSpace, in English only:

- **Change the text, keep the key.** The languages are told by themselves. Do not rename a key to call the translators.
- Another key only if the message becomes another one, used elsewhere or for something else, or if it can no longer hold the same values.
- Write no translation, and touch nothing in `locales/reviewed`. The checks give a warning for each language that is behind, and pass.
- Before a release, `check --release` refuses a language that says it is `complete` and is behind. It is brought up to date, or goes back to `draft` and is left out: its line in `README.md` and its
  `installer/languages/<code>.isl` go too.

## Looking at the result

**A translation needs eyes.** The checks count texts; they do not see one that is cut, that overlaps, or that has no glyph in the font. Before a language is announced as tried, with your
language chosen, go through: the menu of the icon, the menu of a tab, each page of the settings (workspaces, rules, shortcuts, inputs, integration, Spaces of the screens), the palette, the
switcher, Mission Control, and the message of a refused command. Look for a cut button and a sentence that does not fit its place.

In the installer, go through each page and the removal: the options and the messages are the longest texts.

Then check that scripts did not change: `tabspace-cli command list --json` gives the same answer in every language.

The scenario `.\bench.exe language` checks the choice, the change without a restart, damaged and incomplete files, and the answers for programs, with an invented language that is
never delivered. `.\bench.exe language-long` makes pictures of the pages with it. `.\bench.exe language-real` does it with real translations: `BENCH_LOCALES` is the folder of the files,
`BENCH_LANGUAGE` the codes separated by commas, `BENCH_SHOTS` an existing folder for the pictures. It also finds commands by their translated names, and compares the answers for
programs. Someone must still look at the pictures. All need the [conditions of the tests](CONTRIBUTING.md).

## Limits

- **Languages written from right to left**: the interface is mirrored for Arabic (`ar`). Names, paths and keys inside a sentence get invisible marks by themselves: write none in a translation. Another such language needs its code in `Direction` and in the installer. [What was tried](docs/i18n/ARABIC.md).
- Other alphabets use the fonts that Windows chooses in place of Segoe UI. Chinese has its own, simplified or traditional.
  Seen with the nine translations, on a Windows in another language than Chinese, Japanese or Korean. Greek and Cyrillic: with invented texts only.
- The language of Windows decides the texts of its own dialogs, such as the choice of a file.
