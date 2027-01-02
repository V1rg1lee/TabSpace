# Readiness

Assessment of 2 January 2027, version 0.6.1-alpha.5. [Published](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5) that day as a pre-release, the fifth public alpha.

**In short: still an alpha, for people who accept one**, with its [known issues](KNOWN-ISSUES.md) said first and a [way back](RECOVERY.md) in one gesture. It does much more than the first one, and has been
seen on no more computers. [What is missing](#before-a-version-for-everyone) is real use rather than functions.

## State

| Subject | State |
|---|---|
| Features | tabs, groups, stacks, split view up to eight panes, a size for each tab, Spaces of Windows, Spaces of each screen (experimental), Mission Control, switcher, workspaces, rules with conditions, command palette and `tabspace-cli`, mouse gestures, themes, snap layouts, guided tour, page of the resources used. [Which are off at first](KNOWN-ISSUES.md#off-at-first) |
| Architecture | one process, a guardian that gives the windows back if it stops, a helper for the undocumented parts of Windows, `tabspace-cli` apart. One thread for the interface, others for what may wait. [Rules](../ARCHITECTURE.md#rules-that-must-hold) |
| README, screenshots | ready, in 21 languages; the screenshots are in English, of test windows or of applications opened with empty profiles on invented content |
| Languages | English and 20 translations: interface, installer, six guides. Files checked by programs, pages looked at on one computer, **not read by native speakers**. Arabic goes from right to left. Others are added without compiling, see [TRANSLATING.md](../TRANSLATING.md) |
| Documentation | use, workspaces and rules, format, architecture, compatibility, measurements, limits. Compared with the code on 2 January 2027 |
| License of the project | MIT, chosen by the owner |
| Dependencies | one: `windows-sys`, with `windows-link`. MIT or Apache-2.0, both compatible |
| Attribution | [THIRD-PARTY-NOTICES.txt](../THIRD-PARTY-NOTICES.txt), in the archive: `windows-sys`, the standard library of Rust with its parts, the C runtime of Microsoft |
| Build | `build.ps1`, versions fixed by `Cargo.lock`, checked by GitHub for each push. The toolchain is not fixed, so two computers may give two different files |
| Windows | written for Windows 11. Tried on one computer, one edition, build 26300. Windows 10 and ARM: **not verified** |
| Needed first | nothing: the C runtime is inside the executables. Not tried on a Windows just installed |
| Portable use | `tabspace.exe`, `tabspace-cli.exe` for scripts only, and its `state` folder beside it. Keep it in a folder of its own. Elsewhere, only the value `TabSpace` in `Run` of the registry of the user, if they ask for the start with Windows |
| Install, update, remove | an installer for one user and a portable archive, with the same programs: [both](INSTALL.md). The workflow *Installer* passed on the source of alpha.5, on machines of GitHub (Windows Server 2025, one screen). By hand on Windows 11: one person |
| Signature | **none**. SmartScreen may warn, Smart App Control may refuse the programs, and an antivirus may be more suspicious of them. A certificate costs money or needs an application to a program for open source |
| Distribution | the releases of GitHub only, with their SHA-256. No update by itself, no MSI, no store, no package manager |
| Windows back in place | `Ctrl+Alt+Shift+Q`, `tabspace.exe restore`, automatic after a crash |
| Reporting a problem | form on GitHub, which asks not to paste titles or personal screenshots. Security: [private form](../SECURITY.md) |
| Privacy | no network code, no account, no telemetry. [What is written on the disk](#what-is-written-on-the-disk) |
| Keyboard | shortcuts are given by Windows, TabSpace sees no other key. With the Alt+Tab option, off by default, keys pass through it: nothing typed is kept or written |
| Security | no administrator rights, no injection; imported files are not trusted and start nothing. One [advisory](../SECURITY.md#versions), high: every version before alpha.5 is concerned. Alpha.5 takes the libraries of Windows from its folder only, and loses less after a crash or a power cut. Reviewed by the project itself, [which proves nothing about what it did not find](STATUS.md#security-memory-and-performance-061-alpha5) |

## What supports this

[STATUS](STATUS.md#in-short) has the details. In this order of strength:

| Proof | What it covers |
|---|---|
| The published executables of alpha.5 | 81 of 81 chosen scenarios on test windows, 25 of them among 3,527 false libraries; 419 unit and documentation tests of their source |
| An earlier build of the same branch | the whole series of 218 scenarios: 201 passed, none failed, 17 skipped for want of a second screen. VS Code and the terminal of Git: 204 actions, 6 forced stops, no window lost |
| Earlier versions | two screens of 120 and 96 dpi, Firefox, Calculator and RustyFiles in groups: [COMPATIBILITY](COMPATIBILITY.md) gives the version of each |
| The owner, in real use, on one computer | after a real restart of Windows, opening the applications formed their previous group again; minimizing a group appears to work correctly in daily use. Seen by hand, not exhaustive, not repeated |
| Nothing yet | stacks, nested panes and conditions with real applications in a test; several screens with what came in alpha.4 and alpha.5; the start of TabSpace with Windows; a real virtual machine; a screen really unplugged |

## What is written on the disk

All of it in `state\`, never sent anywhere.

| File | Holds |
|---|---|
| `settings.txt`, `rules.txt`, `profiles\` | what you chose, names of programs, their folders. A condition on a title is written as you typed it |
| `screen-spaces.txt` | Spaces of the screens, if this option is on: their names, the identifiers of the screens, and which windows and groups are in them, by number |
| `groups.txt` | groups to form again: programs, places, sizes, panes, stacks, names you gave to groups, tabs and stacks |
| `commands.txt` | names of the commands last used in the palette, and how many times. No title, no target |
| recovery journal | original places of the grouped windows, and what they said to the taskbar if this option is on; deleted on a normal exit |
| `icons\` | copies of the icons given to groups. Where they came from is not written |
| `locales\` | languages that you added yourself |
| `*.unreadable` | a file that could not be read, kept aside instead of being replaced |
| `diagnostic.log` | names of programs, numbers and places of windows, times. **No title, document or address** |

The folder of an application installed for one user is written `%LocalAppData%\…` in a workspace, without the name of the account. A program anywhere else keeps its full
path there: an export leaves it out.

## What the archive and the installer hold

`scripts/package-release.ps1` takes named files only, the same for both: the two executables, `restore-windows.cmd`, the user documents, the license, the notices, the complete languages. It refuses an executable that holds
a path of the computer, needs the C runtime or is of another version. No test program, no state, no log.

## Before a version for everyone

1. Two weeks of daily use, with rules and workspaces, without a lost window.
2. More than one restart of Windows with groups to form again: one was seen to work. The start of TabSpace with Windows, which is another thing, was not tried.
3. A second computer, if possible with a scaled laptop screen and without any tool of development.
4. Two screens again, for what came in alpha.4 and alpha.5, and for `local-crash`, which is [not solved](STATUS.md#where-each-defect-stands).
5. The translations read by people who speak them.
6. A decision about the signature.

## History: the first public alpha

Written on 28 December 2026 for 0.6.1-alpha.1, and true of that day only.

- An alpha could be offered to people who accept one. Missing then: two weeks of daily use without a lost window, one real restart of Windows, another computer. There were ten languages.
- **Accepted by the owner**: a program that is not signed, the older commits with a personal address, one computer, translations not read by native speakers, and the intermittent failures of the
  [status](STATUS.md). The next versions follow the [checklist](releases/CHECKLIST.md).
- **The repository was searched**, tree and whole history, by patterns: tokens and private keys, folders of the user, addresses, state files, logs, executables. No secret, no executable, no state file, no log of a real
  use. The binary files were the icon and pictures of test windows, or of applications opened with an empty profile. One test held the identifier of a real virtual desktop, a random number without meaning
  elsewhere: replaced by an invented one. `docs/results` holds raw measurements, with the size of the screens and the build of Windows. A search by patterns does not replace a reading by the owner.
- The older commits carry a personal address of the author, visible in the public history. Those of now use the address that GitHub gives for this. Only a rewritten history would remove the old ones:
  a decision of the owner.
