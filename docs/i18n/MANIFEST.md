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

The code is the one of Windows (BCP 47), with a region only where it changes the words: `pt-BR`, `zh-CN`. The name of the file, `@code` and the folder of the guides are the same,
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

None exists yet. A language is announced, in the README or elsewhere, only once its first eight files are there and complete.

## Kept up to date

The first line of a translated page names the English text it was made from:

```text
<!-- Translation of docs/QUICKSTART.md, version 1a2b3c4d5e6f. The English page prevails. -->
```

The version is the start of what `git hash-object docs/QUICKSTART.md` prints. When the English page changes, the version does too, and the translation is reported as behind:

```powershell
cargo test --test locales translated_pages -- --nocapture
```

A page that is behind does not stop a pull request on the English text. A missing or wrong first line does. To see what changed since: `git diff <version> HEAD:docs/QUICKSTART.md`.
For the interface, `tabspace-cli language check` lists the missing texts; an English sentence that changes its meaning gets another key, so it comes back as missing.
