# Ready for a public alpha?

Assessment of 28 December 2026, version 0.6.1-alpha.1. [Published](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1) that day as a pre-release.

**In short: an alpha can be offered to people who accept one**, with its [known issues](KNOWN-ISSUES.md) said first and a [way back](RECOVERY.md) in one gesture. Not to others: two
weeks of daily use without a lost window and one real restart of Windows are still missing, and nobody has run it on another computer.

| Subject | State |
|---|---|
| README, screenshots | ready, in ten languages; the screenshots are in English. Pictures of test windows, and of VS Code, gitk and a terminal opened with empty profiles on invented content |
| Languages | English and nine translations: interface, installer, six guides. Files checked by programs, pages looked at on one computer, **not read by native speakers**. Others are added without compiling, see [TRANSLATING.md](../TRANSLATING.md) |
| Documentation | use, workspaces and rules, format, architecture, compatibility, measurements, limits |
| License of the project | MIT, chosen by the owner |
| Dependencies | one: `windows-sys`, with `windows-link`. MIT or Apache-2.0, both compatible |
| Attribution | [THIRD-PARTY-NOTICES.txt](../THIRD-PARTY-NOTICES.txt), in the archive: `windows-sys`, the standard library of Rust with its parts, the C runtime of Microsoft |
| Build | `build.ps1`, versions fixed by `Cargo.lock`, checked by GitHub for each push. The toolchain is not fixed, so two computers may give two different files |
| Windows | written for Windows 11. Tried on one computer, one edition, build 26300. Windows 10 and ARM: **not verified** |
| Needed first | nothing: the C runtime is inside the executables since 0.6.1-alpha.1. Before, `VCRUNTIME140.dll` was needed. Not tried on a Windows just installed |
| Portable use | `tabspace.exe`, `tabspace-cli.exe` for scripts only, and its `state` folder beside it. Elsewhere, only the value `TabSpace` in `Run` of the registry of the user, if they ask for the start with Windows |
| Signature | none: SmartScreen will warn. A certificate costs money or needs an application to a program for open source |
| Install, update, remove | an installer for one user and a portable archive, with the same programs: [both](INSTALL.md). Tried by tests on machines of GitHub, and by hand on Windows 11 |
| Windows back in place | `Ctrl+Alt+Shift+Q`, `tabspace.exe restore`, automatic after a crash |
| Reporting a problem | form on GitHub, which asks not to paste titles or personal screenshots |
| Privacy | no network code, no account, no telemetry. See below |
| Keyboard | shortcuts are given by Windows, TabSpace sees no other key. With the Alt+Tab option, off by default, keys pass through it: nothing typed is kept or written |
| Security | no administrator rights, no injection; imported files are not trusted and start nothing |

## What is written on the disk

All of it in `state\`, never sent anywhere.

| File | Holds |
|---|---|
| `settings.txt`, `rules.txt`, `profiles\` | what you chose, names of programs, their folders |
| `screen-spaces.txt` | Spaces of the screens, if this option is on: their names, the identifiers of the screens, and which windows and groups are in them, by number |
| `groups.txt` | groups to form again: programs, places, names you gave to groups and tabs |
| `commands.txt` | names of the commands last used in the palette, and how many times. No title, no target |
| recovery journal | original places of the grouped windows, and what they said to the taskbar if this option is on; deleted on a normal exit |
| `icons\` | copies of the icons given to groups. Where they came from is not written |
| `diagnostic.log` | names of programs, numbers and places of windows, times. **No title, document or address** |

The folder of an application installed for one user is written `%LocalAppData%\…` in a workspace, without the name of the account. A program anywhere else keeps its full
path there: an export leaves it out.

## What was looked for in the repository

The tree and the whole history (all branches), by patterns: tokens and private keys, folders of the user, addresses, state files, logs, executables.

- No secret, no executable, no state file, no log of a real use.
- The binary files are the icon and pictures of test windows, or of applications opened with an empty profile.
- One test held the identifier of a real virtual desktop, a random number without meaning elsewhere. Replaced by an invented one.
- `docs/results` holds raw measurements, with the size of the screens and the build of Windows.

A search by patterns does not replace a reading by the owner.

The older commits carry a personal address of the author, visible in the public history. Those of now use the address that GitHub gives for this. Only a rewritten history would remove
the old ones: a decision of the owner.

## What the archive and the installer hold

`scripts/package-release.ps1` takes named files only, the same for both: the two executables, `restore-windows.cmd`, the user documents, the license, the notices, the complete languages. It refuses an executable that holds
a path of the computer, needs the C runtime or is of another version. No test program, no state, no log.

## Accepted by the owner for this alpha

A program that is not signed, the older commits with a personal address, one computer, translations not read by native speakers, and the intermittent failures of the
[status](STATUS.md). The next versions follow the [checklist](releases/CHECKLIST.md).

## Before a version for everyone

1. Two weeks of daily use, with rules and workspaces.
2. A real restart of Windows with groups to form again.
3. A second computer, if possible with a scaled laptop screen and without any tool of development.
4. A decision about the signature.
