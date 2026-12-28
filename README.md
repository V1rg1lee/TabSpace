<img src="assets/tabspace.svg" alt="" width="96">

# TabSpace

Lightweight workspace manager for Windows 11: it gathers the windows of any applications in groups with tabs, and arranges them on your Spaces. Free and open source, under
the [MIT license](LICENSE).

![Mission Control: the Spaces at the top, the groups and windows of the selected one below](docs/images/mission-control.gif)

**Spaces → Groups → Tabs**: a Space is a virtual desktop of Windows, or on request a [Space of one screen](docs/SCREEN-SPACES.md); a group is a frame with a bar, a tab is a window.

Windows stay independent. Nothing is injected, hidden or attached. If TabSpace stops or crashes, the
applications stay open and go back to their place.

> **Alpha.** Version 0.6.1-alpha.1 was tried on one computer only. Read the [known issues](docs/KNOWN-ISSUES.md), and learn the way out first: **`Ctrl+Alt+Shift+Q`** puts
> every window back and quits. [Recovery](docs/RECOVERY.md).

## What it does

| | |
|---|---|
| [Tabs](docs/TABS.md) | windows of any applications under one bar: dragged, pinned, named, colored, sorted, previewed |
| [Split view](docs/LAYOUTS.md) | two to four tabs of a group visible at once |
| [Mission Control](#mission-control) | every Space, group and window on one screen, with search and drag and drop |
| [Workspaces](#workspaces) | applications and their places saved under a name, and put back later |
| [Command palette](#commands), [command line](docs/CLI.md) | everything by its name, or from a script |
| [Switcher, Alt+Tab, taskbar](#switcher) | groups known by both, on request |
| [Spaces of the screens](#a-space-for-each-screen) | each screen changes alone, and full screens get a Space, on request. Experimental |
| [Languages](TRANSLATING.md) | English today. A language is one text file, added without compiling |

## Install

**From an archive**: `TabSpace-<version>-win-x64.zip` on the page of the [releases](https://github.com/V1rg1lee/TabSpace/releases), if there is one already. Extract it in a folder of
your own and start `tabspace.exe`. Then follow the [quick start](docs/QUICKSTART.md).

**From the source**, with Git, Rust 1.88 or later and the C++ tools of Visual Studio:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git "$env:USERPROFILE\Documents\TabSpace"
```

Build, from that folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Start, from any folder (if the project is in `Documents\TabSpace`):

```powershell
& "$env:USERPROFILE\Documents\TabSpace\tabspace.exe"
```

An icon appears near the clock. No administrator rights, nothing installed in Windows: to uninstall, quit
TabSpace, then delete this folder. TabSpace starts with Windows only if you ask for it in its menu: turn that off first.

## Use

| Action | Effect |
|---|---|
| `Ctrl+Alt+G`, or click the icon | choose the windows to gather (arrows, Space, Enter, Escape) |
| Click a tab, `Ctrl+Alt+→` / `Ctrl+Alt+←` | change tab |
| Drop a tab on **another bar** | move it to that group |
| Hold a tab over its own window, near a side | [split view](#split-view): several tabs visible at once |
| Drop a tab **anywhere else** | separate window again, at its original size |
| Drag the title bar of the window, or the empty part of the bar | move the whole group |
| Drop a window on a bar, or `+` | add it to the group, where the mark shows |
| **`Ctrl+Alt+P`** | [command palette](#commands): type what you want to do, or where to go |
| **`Ctrl+Alt+M`**, or the menu of the icon | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [switcher](#switcher): groups and windows, the last used first |
| Right-click the icon | [workspaces and rules](#workspaces), settings, restore the last dissolved group |
| **`Ctrl+Alt+Shift+Q`** | **put everything back and quit** |

**[User guide](docs/USER_GUIDE.md)**: every action, shortcut and setting.

![A tab carried from one group to another](docs/images/move-dark.png)

| Drop it away from any bar | Join two groups |
|---|---|
| ![A detached tab](docs/images/detach-light.png) | ![Two groups about to be merged](docs/images/merge-dark.png) |

## Split view

Two to four tabs of a group visible at once, side by side or one above the other. They move, resize, minimize and change Space
as one group, and the layout is remembered. Right-click a tab > **Split view**, or hold a tab near a side of its window.

![A tab dropped on the right of its group, the separator, three tabs, one above the other](docs/images/split.gif)

**[Split view: the complete guide](docs/LAYOUTS.md)**.

## Commands

| `Ctrl+Alt+P`: everything by its name | Every shortcut on one page |
|---|---|
| ![Command palette](docs/images/palette-light.png) | ![Page of the shortcuts](docs/images/shortcuts-light.png) |

- The palette finds commands, open tabs, groups, Spaces and saved workspaces. [All the commands](docs/COMMANDS.md).
- **Keyboard shortcuts…** in the menu of the icon: change any of them, or give one to a workspace, a Space or a group. Conflicts are told before saving.
- **Corners, edges and gestures…**: what the mouse can start, all off at first, and the applications to leave alone. [Guide](docs/INPUTS.md).
- From a terminal or a script, while TabSpace runs: `.\tabspace-cli.exe tabs next`. [Command line](docs/CLI.md).

## Switcher

`Ctrl+Alt+S`: one tile for each group, one for each other window, the last used first. Arrows go into the tabs, `Enter` goes there, `Escape` changes nothing.

![The switcher, open on the tabs of a group](docs/images/switcher-light.png)

Two options, **off until you ask for them** in **Switcher and Windows…**:

- `Alt+Tab` opens this switcher instead of the one of Windows;
- a group has **one button in the taskbar**, with its name and its icon. Windows does the grouping; what it allows and what it does not is in the guide.

One button gives both back to Windows. A group can also have an icon. [Guide](docs/INTEGRATION.md).

## Mission Control

`Ctrl+Alt+M` shows everything on one screen: the Spaces at the top, and below them the groups of the selected Space, their
tabs, and the windows that are in no group. The pictures are live.

| Search | A group on its way to another Space |
|---|---|
| ![Search results with a large preview](docs/images/mission-control-search-light.png) | ![A group dropped on a Space](docs/images/mission-control-drag-dark.png) |

Still pictures: [dark](docs/images/mission-control-dark.png), [light](docs/images/mission-control-light.png).

[What the mouse and the keyboard do there](docs/USER_GUIDE.md#mission-control).

## Workspaces

Save a Space, several, or one group under a name, then find everything again later: which applications together, in which order, where.

| What will happen is shown first | Optional rules for new windows |
|---|---|
| ![Preview of a restoration](docs/images/workspace-preview-light.png) | ![List of the automatic rules](docs/images/rules-light.png) |

- **Workspaces…** in the menu of the icon or in Mission Control: save, restore, rename, duplicate, delete, import, export.
- Windows that are open are reused. What is missing starts only if you ask, without any document, and nothing is ever closed.
- A restoration can be cancelled, then undone.
- **Automatic rules** are off until you make one: "new terminals join the group *Development*", "mail opens on the Space *Communication*". They look at a
  window once, when it opens, and never act against you afterwards.
- No title, document, address or command line is saved.

Everything is explained in [Workspaces](docs/WORKSPACES.md); the files are described in [Format](docs/PROFILES.md).

## Spaces

| Move a group | Go from one Space to another |
|---|---|
| ![Menu of a tab, open on the list of Spaces](docs/images/space-menu-dark.png) | ![List of the Spaces with their groups](docs/images/navigator-dark.png) |

Four fingers, `Win+Ctrl+arrows` and the Task View work as usual: groups and bars follow. This part relies on undocumented interfaces of Windows: if an update breaks them, moving
and creating stop, tabs go on. [More](docs/USER_GUIDE.md#spaces).

### A Space for each screen

Windows changes desktop on every screen at once. With this option, off by default, **each screen goes from one Space to another alone**: icon > **Spaces of the screens…**

![The Spaces of two screens in Mission Control](docs/images/screen-spaces-dark.png)

These Spaces are made by TabSpace, not by Windows: they work beside the desktops of Windows and replace nothing. The windows of the others wait outside the
screens, and come back whatever happens. The taskbar and Alt+Tab of Windows still list them: choosing one goes to its Space.

An application in full screen can get its own Space, a virtual machine too: one shortcut between it and the rest, without leaving the full screen.

[Guide, with the limits](docs/SCREEN-SPACES.md) · [Virtual machines and remote sessions](docs/VIRTUAL-MACHINES.md)

No real virtual machine was tried yet: only a simulated one.

## If something goes wrong

If TabSpace crashes, a second process, the guardian, puts the windows back. If both stop, the next start does it.
To return everything by hand:

```powershell
.\tabspace.exe restore
```

or double-click `restore-windows.cmd` in the archive. The [recovery guide](docs/RECOVERY.md) goes from the simplest to the last resort.

`state\diagnostic.log` tells the life of the grouped windows, without their title. If a window disappears, keep
this file: it says whether TabSpace had asked it to close.

## Test

The bench really clicks: do not touch the mouse or the keyboard. It waits until the PC is unused and refuses to
click outside its own windows.

```powershell
powershell -ExecutionPolicy Bypass -File .\run-tests.ps1 quick
```

Run it from this folder. Other series: `integration`, `commands`, `tabs`, `drag`, `crashes`, `groups`, `desktops`, `mission`, `workspaces`, `integration`, `split`, `screens`, `all`.

## Read next

**To use it**: [Quick start](docs/QUICKSTART.md) · [User guide](docs/USER_GUIDE.md) · [Recovery](docs/RECOVERY.md) · [Known issues](docs/KNOWN-ISSUES.md) · [Tabs](docs/TABS.md) · [Split view](docs/LAYOUTS.md) · [Workspaces](docs/WORKSPACES.md) · [Spaces of the screens](docs/SCREEN-SPACES.md) · [Virtual machines](docs/VIRTUAL-MACHINES.md) · [Switcher, Alt+Tab, taskbar](docs/INTEGRATION.md) · [Inputs](docs/INPUTS.md) · [Gestures](docs/GESTURES.md) · [Commands](docs/COMMANDS.md) · [Command line](docs/CLI.md)

**About the project**: [Status](docs/STATUS.md) · [Compatibility](docs/COMPATIBILITY.md) · [Measurements](docs/BENCHMARKS.md) · [Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Ready for an alpha?](docs/READINESS.md)

## Take part

[How to contribute](CONTRIBUTING.md) · [Translate](TRANSLATING.md) · [Report a security problem](SECURITY.md) · [Open an issue](https://github.com/V1rg1lee/TabSpace/issues/new/choose)

## License

[MIT](LICENSE): use, change and share it freely, keep the copyright notice. There is no warranty. Components of others in the executables: [notices](THIRD-PARTY-NOTICES.txt).
