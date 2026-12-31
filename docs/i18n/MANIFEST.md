# What to translate

The authoritative list of the English documents for users. `cargo test --test locales` reads the two tables: a document that is in neither is refused, and so is a translation of a
document that is not in the first one.

## Translated

In this order. **First** is the least for a language to be linked from the [README](../../README.md). **Then** can come later, one file at a time.

| English | Translation | When |
|---|---|---|
| `locales/en.lang` | `locales/<code>.lang` | first |
| `installer/languages/en.isl` | `installer/languages/<code>.isl` | first |
| `README.md` | `docs/i18n/<code>/README.md` | first |
| `docs/QUICKSTART.md` | `docs/i18n/<code>/QUICKSTART.md` | first |
| `docs/INSTALL.md` | `docs/i18n/<code>/INSTALL.md` | first |
| `docs/RECOVERY.md` | `docs/i18n/<code>/RECOVERY.md` | first |
| `docs/USER_GUIDE.md` | `docs/i18n/<code>/USER_GUIDE.md` | first |
| `docs/KNOWN-ISSUES.md` | `docs/i18n/<code>/KNOWN-ISSUES.md` | first |
| `docs/TABS.md` | `docs/i18n/<code>/TABS.md` | then |
| `docs/THEMES.md` | `docs/i18n/<code>/THEMES.md` | then |
| `docs/LAYOUTS.md` | `docs/i18n/<code>/LAYOUTS.md` | then |
| `docs/WORKSPACES.md` | `docs/i18n/<code>/WORKSPACES.md` | then |
| `docs/SCREEN-SPACES.md` | `docs/i18n/<code>/SCREEN-SPACES.md` | then |
| `docs/COMMANDS.md` | `docs/i18n/<code>/COMMANDS.md` | then |
| `docs/INPUTS.md` | `docs/i18n/<code>/INPUTS.md` | then |
| `docs/GESTURES.md` | `docs/i18n/<code>/GESTURES.md` | then |
| `docs/INTEGRATION.md` | `docs/i18n/<code>/INTEGRATION.md` | then |
| `docs/VIRTUAL-MACHINES.md` | `docs/i18n/<code>/VIRTUAL-MACHINES.md` | then |
| `docs/CLI.md` | `docs/i18n/<code>/CLI.md` | then |

## Only in English

For those who work on the project, or because their exact words matter.

| Document | |
|---|---|
| `ARCHITECTURE.md`, `ROADMAP.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `TRANSLATING.md`, `AGENTS.md`, `CLAUDE.md` | project |
| `docs/STATUS.md`, `docs/COMPATIBILITY.md`, `docs/BENCHMARKS.md`, `docs/READINESS.md`, `docs/PROFILES.md` | state, measurements, formats |
| `docs/i18n/`, `docs/releases/`, `docs/research/`, `docs/results/` | whole folders |
| `installer/README.md`, `installer/languages/ChineseSimplified.isl` | making the installer; the second comes from Inno Setup and is not changed |
| `LICENSE`, `THIRD-PARTY-NOTICES.txt` | their text is the one that counts |

## Languages planned

The code is the one of Windows (BCP 47), with a region only where it changes the words: `pt-BR`, `zh-CN`, `zh-TW`. The name of the file, `@code` and the folder of the guides are the same,
capitals included.

| Language | `language new` | Look at |
|---|---|---|
| English | the reference | |
| French | `fr zero-one Français` | 0 is singular; spaces that do not break before `: ; ! ?` |
| Simplified Chinese | `zh-CN same 简体中文` | another font, full-width punctuation |
| Japanese | `ja same 日本語` | another font, no space between words: where lines are cut |
| German | `de one Deutsch` | the longest words: buttons, menus, columns |
| Spanish | `es one Español` | `¿ ¡`; long sentences |
| Brazilian Portuguese | `pt-BR zero-one "Português (Brasil)"` | 0 is singular |
| Korean | `ko same 한국어` | another font; particles that depend on the word before `{name}`: write around them |
| Dutch | `nl one Nederlands` | long words |
| Traditional Chinese (Taiwan) | `zh-TW same 繁體中文` | Windows terminology in Taiwan, full-width punctuation, font fallback |
| Russian | `ru slavic Русский` | one, few and many, including 11–14 and 21–24 |
| Polish | `pl polish Polski` | only 1 is singular, 22–24 differ from 12–14 |
| Turkish | `tr one Türkçe` | dotted and dotless I, suffixes after names and numbers |
| Italian | `it one Italiano` | articles, gender agreement and long labels |
| Vietnamese | `vi same Tiếng Việt` | diacritics and short labels |
| Indonesian | `id same Bahasa Indonesia` | invariant counts and concise action labels |
| Ukrainian | `uk slavic Українська` | case after numerals, especially 11–14 and 21–24 |
| Thai | `th same ไทย` | word boundaries, combining marks and line wrapping |
| Hindi | `hi zero-one हिन्दी` | 0 is singular; signs above and below the letters, genders of the borrowed words |
| Czech | `cs czech Čeština` | 1, 2–4 and all other integers, including 21–24 |
| Arabic | `ar arabic العربية` | Exact 0, 1 and 2, then final two digits 03–10, 11–99 or 00–02. Check dual forms and mixed-direction text. |

A language is announced, in the README or elsewhere, only once its first eight files are there and complete.

## Kept up to date

**Texts of the program and of the installer**: one line for each message in `locales/reviewed/<code>.txt`. [How it works](../../TRANSLATING.md#following-the-english-texts).

**Documents**: the first line of a translated page names the English text it was made from:

```text
<!-- Translation of docs/QUICKSTART.md, version 1a2b3c4d5e6f. The English page prevails. -->
```

The version is the start of what `git hash-object docs/QUICKSTART.md` prints. Once the page was read against the English one, this command writes the line, or replaces it:

```powershell
cargo run --example i18n -- acknowledge --lang fr --document docs/QUICKSTART.md
```

When the English page changes, the version does too, and the translation is reported as stale, with the command that shows what changed:

```powershell
cargo run --example i18n -- diff --lang fr
```

A page that is behind does not stop a pull request on the English text; it stops the release of a language that is complete. A missing or wrong first line is always refused.

**The line of the languages** in `README.md`, between `<!-- languages` and `<!-- end of the languages -->`, is not part of the version: a new language there is no work for the others. The check
refuses anything else than names of languages in it. Because of this, the version of `README.md` is not the one that `git hash-object` prints; the command above knows it. Everything else in `README.md` counts.
Each translated README has its own line, to be completed by hand when a language is added.
