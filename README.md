<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/readme/en-dark.svg">
  <img src="docs/images/readme/en-light.svg" width="100%" alt="TabSpace — Tabs for your Windows apps.">
</picture></p>

<p align="center"><strong>Group different apps under one tab bar. Split the view. Move them together.</strong><br>
Free and open source · Windows 11 x64 · No admin rights, account or telemetry.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="docs/images/readme/en-exe.svg" alt="Download installer (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="docs/images/readme/en-zip.svg" alt="Download portable (.zip)"></a>
</p>

<p align="center"><strong>State: alpha · Unsigned files</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Release notes (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="docs/QUICKSTART.md#what-you-need"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Written in Rust"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Like TabSpace? Give it a star on GitHub to support development.</p>

---

<p align="center"><a href="#what-it-does">Features</a> · <a href="#get-it">Get it</a> · <a href="docs/QUICKSTART.md">Quick start</a> · <a href="docs/USER_GUIDE.md">User guide</a> · <a href="docs/KNOWN-ISSUES.md">Known issues</a> · <a href="#read-next">All the guides</a></p>

<details>
<summary>🌐 Read in 21 languages</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center">English · <a href="docs/i18n/fr/README.md">Français</a> · <a href="docs/i18n/zh-CN/README.md">简体中文</a> · <a href="docs/i18n/ja/README.md">日本語</a> · <a href="docs/i18n/de/README.md">Deutsch</a> · <a href="docs/i18n/es/README.md">Español</a> · <a href="docs/i18n/pt-BR/README.md">Português (Brasil)</a> · <a href="docs/i18n/ko/README.md">한국어</a> · <a href="docs/i18n/nl/README.md">Nederlands</a> · <a href="docs/i18n/zh-TW/README.md">繁體中文</a> · <a href="docs/i18n/ru/README.md">Русский</a> · <a href="docs/i18n/pl/README.md">Polski</a> · <a href="docs/i18n/tr/README.md">Türkçe</a> · <a href="docs/i18n/it/README.md">Italiano</a> · <a href="docs/i18n/vi/README.md">Tiếng Việt</a> · <a href="docs/i18n/id/README.md">Bahasa Indonesia</a> · <a href="docs/i18n/uk/README.md">Українська</a> · <a href="docs/i18n/th/README.md">ไทย</a> · <a href="docs/i18n/hi/README.md">हिन्दी</a> · <a href="docs/i18n/cs/README.md">Čeština</a> · <a href="docs/i18n/ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="docs/images/readme/demo.svg" width="100%" alt="Watch the full demo — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Watch the full demo</strong></a> · <em>An animated presentation, with sound.</em></p>

Ten windows open, and always the wrong one in front. TabSpace puts the windows that belong together under one bar, **even from different applications**: your editor, its terminal and
its documentation move, resize and change Space as one. You then find any of them by its name, or see everything on one screen.

- **Your windows stay ordinary windows.** Nothing is injected into them, attached to another program, or run as administrator. Quit TabSpace, and they go back to their place.
- **It is light.** One Rust program of 2 MB, about 7 MB of private memory with a group, and no measurable work at rest. [Figures](#light-with-figures).
- **It keeps to itself.** No administrator rights, no account, no network code, no telemetry. A portable edition needs no installation.

> **Alpha.** Tried on one computer only. Learn the way out first: **`Ctrl+Alt+Shift+Q`** puts every window back and quits.
> Then read the [known issues](docs/KNOWN-ISSUES.md).

## Get it

You need Windows 11, 64 bits. No administrator rights and no other component.

From the [releases](https://github.com/V1rg1lee/TabSpace/releases), one of two files, with the same programs inside:

- **Installer**, `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`: for you only, with shortcuts, the options you choose, updates that keep your settings, and a clean removal.
- **Portable**, `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`: extract it in a folder of your own, and start `tabspace.exe`.

Neither is signed yet, so Windows may warn about an unknown publisher. The [quick start](docs/QUICKSTART.md) goes through each step, with the check of the file. [Which one, updates, removal](docs/INSTALL.md)

**Source.** With Git, Rust 1.88 or later and the C++ tools of Visual Studio:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

An icon appears near the clock.

## What it does

### Tabs across applications

`Ctrl+Alt+G` gathers windows under one bar. Drop a window on the bar to add it, drag a tab away to take it out. Pin, name, color and sort the tabs, rest on one to preview it, choose
several to move them together. Applications run as administrator are left out. [Tabs](docs/TABS.md)

![A terminal dropped on the bar of a group that holds an editor and a history: a card says where it will go](docs/images/real-tabs.png)

### Split view

Two to eight tabs of a group visible at once, side by side, one above the other, or panes inside panes, with separators to drag. The group still moves as one. [Split view](docs/LAYOUTS.md)

![An editor and a terminal side by side under the same bar](docs/images/real-split.png)

### Mission Control

`Ctrl+Alt+M`: every Space, group and window on one screen, with live pictures. Type to search, drag a group to another Space. [What it can do](docs/USER_GUIDE.md#mission-control)

| Everything on one screen | From one Space to another |
|---|---|
| ![Mission Control: the Spaces at the top, a group and a window below](docs/images/real-mission.png) | ![A window on its way to another Space, with a card that says where it will go](docs/images/real-mission-drag.png) |

### A set of Spaces for each screen

Windows changes desktop on every screen at once. With this option, **one screen goes to another Space while the other keeps its own**. Off at first, and experimental.
[Guide and limits](docs/SCREEN-SPACES.md)

![Two screens: the main one went to the Space "Research", the other did not change](docs/images/real-screens.png)

| | Desktops of Windows | Spaces of the screens |
|---|---|---|
| Made by | Windows; TabSpace moves groups between them | TabSpace, beside the desktops of Windows |
| Changes | all the screens together | one screen alone, or all if you link them |
| Go there with | four fingers, `Win+Ctrl+arrows`, Task View | Mission Control, the palette, shortcuts or gestures of your choice |
| Taskbar, Alt+Tab of Windows | list the windows of the present desktop | list every window. Choosing one goes to its Space |

### Workspaces

Save the groups, places and layouts of a project under a name, and put them back another day. TabSpace shows first what will move. It starts a missing application only if you ask,
closes nothing, and can undo. [Workspaces](docs/WORKSPACES.md)

![What a restoration will do, shown before anything moves](docs/images/real-workspace.png)

### Everything from the keyboard

`Ctrl+Alt+P` finds commands, tabs, groups, Spaces and workspaces by their name. `Ctrl+Alt+S` switches between groups and windows. Every shortcut can be changed, and scripts have a
[command line](docs/CLI.md). [Commands](docs/COMMANDS.md)

| Command palette | Shortcuts |
|---|---|
| ![Command palette, with a saved workspace found by its name](docs/images/real-palette.png) | ![Page where every shortcut can be changed](docs/images/shortcuts-light.png) |

### On request

Off until you turn them on, each with a button to go back:

- **`Alt+Tab` by group** and **one taskbar button for each group**. [Guide](docs/INTEGRATION.md)
- **Corners and edges of the screen, gestures of the mouse**. [Inputs](docs/INPUTS.md), [touchpad](docs/GESTURES.md)
- **Rules** for new windows: "terminals join the group *Development*". [Rules](docs/WORKSPACES.md)
- **A Space for a full screen**, meant for virtual machines too. **No real virtual machine was tried**: only a simulated one. [Details](docs/VIRTUAL-MACHINES.md)

## Four words

| | |
|---|---|
| **Tab** | one window, seen in a bar |
| **Group** | windows under one bar, which move together |
| **Space** | where groups and windows are: a desktop of Windows, or a [Space of one screen](docs/SCREEN-SPACES.md) |
| **Workspace** | what you saved under a name, to put it back later: a file, not a place |

## If something goes wrong

To show one tab, TabSpace keeps the other windows of the group **just outside the screens**. They are not closed, minimized or hidden. That is why the way back matters:

| | |
|---|---|
| You quit, or press `Ctrl+Alt+Shift+Q` | every window comes back |
| TabSpace crashes | a second process, the guardian, puts the windows back within a few seconds |
| Both stop at the same instant | windows can stay out of sight **until** you double-click `restore-windows.cmd` or start TabSpace again |

These cases are tested with windows made for it, on one computer. No program can promise more than that: save your work as usual. [Recovery, step by step](docs/RECOVERY.md)

## Light, with figures

One group of three windows, on one computer, on 28 December 2026. Two runs each, in turn.

| | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Private memory | 6.7 / 6.8 MB | 39.1 / 39.4 MB |
| Click on a tab to the window active, median | 9.5 / 9.0 ms | 25.7 / 26.0 ms |
| Click on a tab to the pixels on the screen, median | 45.7 / 45.7 ms | 177 / 175 ms |
| Split view, moved by the title bar of a pane: distance between them, 95 % | 22 / 22 px | **14 / 14 px** |

Read them with care. They come from an earlier version. 0.6.1-alpha.5 was measured [against the version before it only](docs/BENCHMARKS.md#security-and-performance-work-061-alpha5), with other
screens (6.9 MB, 62.1 ms to the pixels). [WindowTabs](https://github.com/leafOfTree/WindowTabs) has functions that TabSpace does not, and its .NET runtime counts in its memory. Another computer will give other figures.
[Method and every result](docs/BENCHMARKS.md)

## Read next

| To use it | |
|---|---|
| Begin | [Quick start](docs/QUICKSTART.md) · [Install, update, remove](docs/INSTALL.md) · [User guide](docs/USER_GUIDE.md) · [Recovery](docs/RECOVERY.md) · [Known issues](docs/KNOWN-ISSUES.md) |
| Arrange | [Tabs](docs/TABS.md) · [Split view](docs/LAYOUTS.md) · [Workspaces and rules](docs/WORKSPACES.md) · [Spaces of the screens](docs/SCREEN-SPACES.md) · [Virtual machines](docs/VIRTUAL-MACHINES.md) |
| Control | [Commands](docs/COMMANDS.md) · [Shortcuts, corners, edges](docs/INPUTS.md) · [Touchpad](docs/GESTURES.md) · [Switcher, Alt+Tab, taskbar](docs/INTEGRATION.md) · [Command line](docs/CLI.md) |

| About the project | |
|---|---|
| State | [Status](docs/STATUS.md) · [Compatibility](docs/COMPATIBILITY.md) · [Measurements](docs/BENCHMARKS.md) · [Ready for an alpha?](docs/READINESS.md) |
| Inside | [Architecture](ARCHITECTURE.md) · [Format of the workspaces](docs/PROFILES.md) |
| Time | [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) |

## Take part

[A GitHub star also helps others discover TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Report a problem or an idea](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Contribute, build and test](CONTRIBUTING.md) · [Report a security problem](SECURITY.md)

**Translate it**: the interface is written in English, and each other language is one text file, added without compiling. [How to translate](TRANSLATING.md)

## License

[MIT](LICENSE): use, change and share it freely, keep the copyright notice. There is no warranty. Components of others in the executables: [notices](THIRD-PARTY-NOTICES.txt).
