# Ready for a public alpha?

Assessment of 28 December 2026, version 0.6.0. The versions are tagged, but no release and no executable were published.

**In short: the source can be shown, an executable should not be offered yet.** Two weeks of daily use without a lost window and one real restart of Windows
are still missing, and nobody has run it on another computer.

| Subject | State |
|---|---|
| README, screenshots | ready, in English, pictures made with test windows only |
| Documentation | use, workspaces and rules, format, architecture, compatibility, measurements, limits |
| License of the project | MIT, chosen by the owner |
| Dependencies | one: `windows-sys`, with `windows-link`. MIT or Apache-2.0, both compatible |
| Attribution | nothing required beside an executable but the text of the MIT license of `windows-sys`: **to be added to the archive of the first release** |
| Build | `build.ps1`, versions fixed by `Cargo.lock`, checked by GitHub for each push. The toolchain is not fixed, so two computers may give two different files |
| Windows | written for Windows 11. Tried on one computer, one edition, build 26300. Windows 10 and ARM: **not verified** |
| Portable use | `tabspace.exe`, `tabspace-cli.exe` for scripts only, and its `state` folder beside it. Elsewhere, only the value `TabSpace` in `Run` of the registry of the user, if they ask for the start with Windows |
| Signature | none: SmartScreen will warn. A certificate costs money or needs an application to a program for open source |
| Install, uninstall | copy the folder; turn "Start with Windows" off if it is on, quit, then delete the folder |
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
- The binary files are the icon and pictures of test windows.
- One test held the identifier of a real virtual desktop, a random number without meaning elsewhere. Replaced by an invented one.
- `docs/results` holds raw measurements, with the size of the screens and the build of Windows.

A search by patterns does not replace a reading by the owner.

## Before a first executable

1. Two weeks of daily use, with rules and workspaces.
2. A real restart of Windows with groups to form again.
3. A second computer, if possible with a scaled laptop screen: mixed densities were tried with test windows only.
4. The license of `windows-sys` in the archive, and a decision about the signature.
5. A page that says what an alpha is: what may go wrong, and how to get the windows back.
