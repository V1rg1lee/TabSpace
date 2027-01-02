# Security

## Report a problem

Do not open a public issue. Use the [private form](https://github.com/V1rg1lee/TabSpace/security/advisories/new) (tab **Security**, then **Report a vulnerability**): only you and the maintainer can read it.

Say which version you use, how to see the problem again, and what it lets someone do. Leave out window titles, documents and personal paths.

One person maintains the project in their free time. There is no promised delay and no reward. You will be told when the problem is confirmed, and when a fix is ready.

## Versions

Only the latest version, on `main`, gets fixes. Executables are published only on the [releases](https://github.com/V1rg1lee/TabSpace/releases) of this repository, with their SHA-256: a download from elsewhere does not come from here.

| Advisory | Versions concerned | Corrected in |
|---|---|---|
| [GHSA-x2qr-qm8r-hh95](https://github.com/V1rg1lee/TabSpace/security/advisories/GHSA-x2qr-qm8r-hh95), high: a false library of Windows placed beside the program is loaded and runs with it | every version before 0.6.1-alpha.5 | 0.6.1-alpha.5 |

The portable version is the most exposed, since it can stand among downloads. Update, keep it in a folder of its own, and delete the folder of the older one: it stays vulnerable.

## What matters most

- a file of settings, a workspace or an icon received from someone else that starts a program or writes outside the folder of TabSpace;
- another program that makes TabSpace act through its commands, beyond what that program could already do alone;
- something typed, a window title or the content of a window that is written to disk or leaves the computer;
- a window that stays hidden or out of reach after TabSpace stops.

A program that already runs with your account can do all that you can do. This alone is not a problem of TabSpace.

## What TabSpace assumes

- **The programs of your account are trusted.** They can change its files, close it, or ask it for a command.
- **The folder of Windows is trusted.** The libraries of Windows come from there only, for those loaded at the start and for those that parts of Windows ask for later by their name. One asked for by its full path,
  such as an extension of the shell, is loaded as before.
- **What you import is not trusted**: workspaces, rules, themes, icons. It is checked, bounded in size, and starts nothing by itself.
- **It runs with your rights**, never as administrator. It has no driver, puts nothing inside other programs, and has no network code.

## How it is checked

- `unsafe` code is refused by the compiler without a written reason (`SAFETY`), and is kept at the border with Windows. This is a rule of writing, not a proof.
- Recovery is part of it: the first place of a window is on the disk before TabSpace touches it. [What comes back, and what does not](docs/RECOVERY.md).
- The code was last reviewed for 0.6.1-alpha.5, by the project itself. [What it found, and what was read in part only](docs/STATUS.md#security-memory-and-performance-061-alpha5). Nobody from outside has
  reviewed it. **A review that finds defects does not show that none is left.**
- Not verified: Windows 10, ARM, a computer shared by several accounts, a real power cut, the programs on a Windows just installed.
- The executables are not signed: compare their SHA-256 with the one of the release.
