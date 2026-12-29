# The installer

Made with [Inno Setup](https://jrsoftware.org/isinfo.php) **6.7.3**: free for every use, also commercial, under [its license](https://jrsoftware.org/files/is/license.txt). It is a tool for whoever makes the
installer; the users of TabSpace need nothing.

| File | |
|---|---|
| `tabspace.iss` | the whole installer |
| `languages/en.isl` | its texts that Inno Setup does not have. Translations go beside it: see [TRANSLATING.md](../TRANSLATING.md#the-installer) |
| `languages/ChineseSimplified.isl` | texts of Inno Setup in Simplified Chinese, from its folder of unofficial translations, tag `is-6_7_3`, unchanged |
| `inno/ChineseTraditional.isl` | Traditional Chinese (Taiwan) for the standard pages, translated from [Default.isl](https://github.com/jrsoftware/issrc/blob/is-6_7_3/Files/Default.isl). The unofficial translation lacks messages required by 6.7.3. |
| `inno/Vietnamese.isl` | [Vietnamese by Memecoder](https://github.com/jrsoftware/issrc/blob/is-6_7_3/Files/Languages/Unofficial/Vietnamese.isl), with three wording corrections under the [Inno Setup License](inno/LICENSE.txt) |
| `inno/Indonesian.isl` | [Indonesian by MozaikTM and Edward Tie](https://github.com/jrsoftware/issrc/blob/cbea1b6e3e14bf57f315abc1ef7b1af5c21bc744/Files/Languages/Unofficial/Indonesian.isl), adapted under the [Inno Setup License](inno/LICENSE.txt). The copy at `is-6_7_3` lacks 20 entries. |
| `inno/Ukrainian.isl` | One replacement message after the bundled Ukrainian translation. Remove it when Inno Setup fixes the repeated `%1` in `VerificationKeyNotFound`. |
| `inno/Arabic.isl` | Replaces `InvalidPath` after the [bundled Arabic translation](https://github.com/jrsoftware/issrc/blob/is-6_7_3/Files/Languages/Arabic.isl). Remove it when Inno Setup restores the missing `n` in the second `%n` after the drive example. |
| `inno/Hindi.isl` | Hindi for the standard pages, translated for TabSpace from [Default.isl](https://github.com/jrsoftware/issrc/blob/is-6_7_3/Files/Default.isl) under the [Inno Setup License](inno/LICENSE.txt). The contributed Hindi file targets 5.5.3 and lacks required messages. |
| `images/`, `make-images.ps1` | pictures of the wizard, drawn from the logo |

## Make it

```powershell
scripts\package-release.ps1 -From <folder of the validated executables> -To <empty folder>
```

This makes the archive, the installer and `SHA256SUMS.txt`. **It never compiles TabSpace**: both hold the executables of `-From`. It first runs the check of the translations, a small tool of the project that needs Rust, and stops if a complete language
is behind English. `build-installer.ps1` then takes them out of the installer again (`/EXTRACT=<folder>`,
which installs nothing) and compares them. Without Inno Setup, `-PortableOnly` makes the archive alone.

Another version of Inno Setup is refused. To change it: read its history, change the number in `tabspace.iss` and here, the address and the SHA-256 in `.github/workflows/installer.yml`, take
`ChineseSimplified.isl` again, check the language files in `inno/` against the new `Default.isl`, and run the tests.

## Choices

- **For one user**, `PrivilegesRequired=lowest`. TabSpace has no reason to be there for the whole computer.
- **Settings stay in `state`, beside the program**, as in the portable edition. The folder belongs to the user, so TabSpace can write there, and one rule for both editions means one place to look at, to copy
  and to recover from. A separate folder would have needed a new executable, a migration, and two rules. The price: the folder of the program stays after a removal that keeps the settings.
- **The first settings** are a few lines of `settings.txt`, the file of TabSpace, only if there is none. TabSpace completes it. `tests/locales.rs` reads these lines with the program's own code.
- **TabSpace is asked to quit, never ended.** `tabspace.exe quit` puts the windows back and removes `state\journal.txt`. The installer goes on only when no TabSpace runs, no copy of the program is in use and
  no journal is left. Otherwise it tries `tabspace.exe restore`, then gives up before any change. The removal follows the same rule.
- **The identifier `AppId` never changes.** Windows and the updates find the installed version by it.
- **No update by itself, no MSI, no signature** for now.

## Right-to-left setup

Inno Setup handles [control placement and reading order](https://jrsoftware.org/ishelp/topic_langoptionssection.htm) from the installer's language. The preset and application language pages use native option lists. Leave their logical order unchanged. The application language does not control wizard direction.

Only display copies receive the marks of a direction (U+202A to U+202C, U+200F). Windows draws the isolates of Unicode as boxes. The language page and review share the same label, while settings use the original language code. The directory edit, executable checks and startup command comparisons always use the original values. The uninstaller can ask about recovery before its progress form exists, so `InstallerRTL` checks the active language there. Extend that check for any future RTL language beyond Arabic.

## Tests

Run `tests\installer-rtl.ps1` with Inno Setup 6.7.3 for a compiler-only check. It uses a temporary wrapper to set English to each reading direction, a dummy input file and `ISCC /O-`. It verifies that the Pascal code compiles and every application language has an installer catalogue. It never runs setup. This does not test the visual layout or exercise installer events.

`tests/installer.ps1` installs, updates and removes for real, imitates crashes and a TabSpace that does not answer, and takes pictures of each page. It runs **only on a machine of GitHub**, by the workflow *Installer*, and
refuses any other computer. Its executables are built there from the same source: they are not those of a release. Its logs and pictures are kept for five days; the installers are not.
