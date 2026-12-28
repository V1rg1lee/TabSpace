<img src="assets/tabspace.svg" alt="" width="96">

# TabSpace

Workspace manager for Windows 11: tabs that gather the windows of any applications. Free and open source, under
the [MIT license](LICENSE).

![Mission Control: the Spaces at the top, the groups and windows of the selected one below](docs/images/mission-control.gif)

**Spaces → Groups → Tabs**: a Space is a virtual desktop of Windows, or on request a [Space of one screen](docs/SCREEN-SPACES.md); a group is a frame with a bar, a tab is a window.

Version 0.6.0 is young: it was tested on one computer only, see [Compatibility](docs/COMPATIBILITY.md). There is no
ready-made download yet, you build it from the source.

Windows stay independent. Nothing is injected, hidden or attached. If TabSpace stops or crashes, the
applications stay open and go back to their place.

## Install

You need Windows 11, Git, Rust 1.88 or later and the C++ tools of Visual Studio. Get the source:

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
| **`Ctrl+Alt+P`** | [command palette](#commands): type what you want to do, or where to go |
| `Ctrl+Alt+G`, or click the icon | choose the windows to gather (arrows, Space, Enter, Escape) |
| Click a tab, `Ctrl+Alt+→` / `Ctrl+Alt+←` | change tab |
| Drag a tab, `Ctrl+Alt+Shift+→` / `←` | move it within the bar |
| Drop a tab on **another bar** | move it to that group |
| Drop a tab on the **title bar of a lone window** | new group with that window |
| Hold a tab over its own window, near a side | [split view](#split-view): several tabs visible at once |
| Drop a tab **anywhere else** | separate window again, at its original size |
| Drag the title bar of the window, or the empty part of the bar | move the whole group |
| Drop a group on another bar | merge both groups |
| Drop a window on a bar, or `+` | add it to the group, where the mark shows |
| `Escape` or right click during a drag | give up, nothing changes |
| Double-click the name of the group | rename it (first time: right-click a tab) |
| Rest on an inactive tab | preview of its window |
| Arrow at the end of a full bar, `Ctrl+Alt+↓` | list of all the tabs; the wheel scrolls the bar |
| `×` or middle click | ask the application to close |
| Drag the empty part of the bar to the top, left or right edge of the screen | maximize the group, or dock it to that half |
| `Ctrl`+click, `Shift`+click | choose several tabs, to move, pin or close them together |
| Double-click a tab | give it a name |
| Right-click `+` | open an application in the group |
| Rest on a tab with a file in hand | shows its window, to release the file there |
| Right-click a tab | everything else: pin, color, sort, close several, side and size of the bar, always on top, Spaces… |
| **`Ctrl+Alt+M`**, or the menu of the icon | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [switcher](#switcher): groups and windows, the last used first |
| `Ctrl+Alt+↑`, or the menu of the icon | list of the Spaces |
| Right-click the icon | [workspaces and rules](#workspaces), settings, restore the last dissolved group |
| **`Ctrl+Alt+Shift+Q`** | **put everything back and quit** |

**[Tabs: the complete guide](docs/TABS.md)**.

A small card follows the pointer during a drag and says what the release will do. Until then, nothing has changed.

![A tab carried from one group to another](docs/images/move-dark.png)

| Drop it away from any bar | Join two groups |
|---|---|
| ![A detached tab](docs/images/detach-light.png) | ![Two groups about to be merged](docs/images/merge-dark.png) |

While a group is moved or resized, only the active window is on screen. The others wait outside the screens and
come back under it when the mouse is released.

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

| Action | Effect |
|---|---|
| Type | search in every Space, by application, title, group or Space; `Enter` goes to the first result |
| Arrows, `Tab`, `Enter` | choose a Space, a card or a tab, then go there |
| Click a Space | look at what it holds, without going there; a second click goes there |
| Click a card or a tab | go to that window, on its Space |
| Drag a group onto a Space, or onto `+` | move it there, or to a new Space |
| Drag a tab or a window onto a group, a window, a Space or an empty place | join, make a group, move, or leave the group |
| Rest on a Space during a drag | shows its cards, to drop into one of them |
| Drag a tab within its card, `Ctrl+←` / `Ctrl+→` | change the order of the tabs |
| Drag a group onto another group, or onto a window | join them |
| `Ctrl+S`, `Ctrl+O` | save the selected Space as a [workspace](#workspaces); open the workspaces |
| `Ctrl`+click, `Shift`+click, `Space` | choose several windows, then drag them together |
| Right-click a tab, `Shift+F2` | the menu of the tab; give it a name |
| `F2`, `Delete` twice | rename a Space or a group; remove a Space, only if it is empty and not on screen |
| `Escape` | cancel the drag, then clear the search, then close: nothing has changed |

| Search | A group on its way to another Space |
|---|---|
| ![Search results with a large preview](docs/images/mission-control-search-light.png) | ![A group dropped on a Space](docs/images/mission-control-drag-dark.png) |

Still pictures: [dark](docs/images/mission-control-dark.png), [light](docs/images/mission-control-light.png).

It opens on the screen of the pointer. Closed, nothing of it runs. An application that forbids screen capture shows its icon
instead of a picture, and opens like the others. To open it with three fingers: [Gestures](docs/GESTURES.md).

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

Four fingers, `Win+Ctrl+arrows` and the Task View work as usual: groups and bars follow. In the list, arrows and Enter, a
digit or a click go to a Space, `F2` renames it, the last row makes a new one.

A group that moves keeps its windows, its name, its place and the tab in use, and you stay where you are
(`follow-moved-group` changes that). A window taken elsewhere from the Task View leaves its group. A window shown on all
desktops cannot follow, and leaves the group too.

TabSpace creates, renames or leaves desktops only when you ask, and removes one only from Mission Control, when it is empty. This part relies on
undocumented interfaces of Windows: if an update breaks them, moving and creating stop, tabs go on.

### A Space for each screen

Windows changes desktop on every screen at once. With this option, off by default, **each screen goes from one Space to another alone**: icon > **Spaces of the screens…**

![The Spaces of two screens in Mission Control](docs/images/screen-spaces-dark.png)

These Spaces are made by TabSpace, not by Windows: they work beside the desktops of Windows and replace nothing. The windows of the others wait outside the
screens, and come back whatever happens. The taskbar and Alt+Tab of Windows still list them: choosing one goes to its Space.

An application in full screen can get its own Space, a virtual machine too: one shortcut between it and the rest, without leaving the full screen.

[Guide, with the limits](docs/SCREEN-SPACES.md) · [Virtual machines and remote sessions](docs/VIRTUAL-MACHINES.md)

## Settings

Right-click the icon, or edit `state\settings.txt`, read at startup:

| Key | Values | Default |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always`: a thin line shows the bar under the pointer | `never` |
| `bar-width` | width of the bars on the left or right, 120 to 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes`: the first tab comes after the last one; `no` | `yes` |
| `follow-moved-group` | `yes`: go to the Space where a group is moved; `no` | `no` |
| `restore-spaces` | `yes`: at startup, a group found on another Space goes back to its own; `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window`: where Mission Control opens | `pointer` |
| `animations` | `yes`, `no`; also off when Windows shows no animation | `yes` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | a shortcut such as `Ctrl+Alt+Right` or `Win+F6`, or `none` | see [Use](#use) |
| `palette` | same | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | same | `none` |
| `tab-keys` | such as `Ctrl+Win`: with a digit from 1 to 9, goes to that tab; or `none` | `none` |
| `color` | `program.exe blue`, one line per program | none |
| `exclude` | name of a program, one line per program: never grouped | none |
| `switcher`, `alt-tab`, `taskbar-groups`… | see [Integration](docs/INTEGRATION.md#in-the-settings-file) | off, but the switcher |
| `screen-spaces`… | see [Spaces of the screens](docs/SCREEN-SPACES.md#in-the-settings-file) | off |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | see [Inputs](docs/INPUTS.md#in-the-settings-file) | off |

Previews are drawn by Windows itself from the live window. TabSpace never receives the picture, so nothing is recorded or
written, and it shows none for a window that forbids screen capture.

`regroup = applications` forms a group again with another window of the same program when the first one is gone,
for example after a restart of the PC. `same-windows` only accepts windows that are still open.

**Coming from 0.1.0**: settings and groups in `etat\` are read once and copied to `state\` with English names.
The old folder stays, so 0.1.0 can still be used. See [Architecture](ARCHITECTURE.md#data-of-version-010).

## Three fingers to change tab

To be done by you, TabSpace does not touch the settings of Windows: Settings > Bluetooth & devices > Touchpad > Advanced
gestures, then record `Ctrl+Alt+→` for a swipe to the left and `Ctrl+Alt+←` for a swipe to the right. Leave four fingers as
they are: Windows uses them to change desktop. Step by step, with the limits: [Gestures](docs/GESTURES.md).

## If something goes wrong

If TabSpace crashes, a second process, the guardian, puts the windows back. If both stop, the next start does it.
To return everything by hand:

```powershell
.\tabspace.exe restore
```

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

[Status](docs/STATUS.md) · [Spaces of the screens](docs/SCREEN-SPACES.md) · [Virtual machines](docs/VIRTUAL-MACHINES.md) · [Split view](docs/LAYOUTS.md) · [Commands](docs/COMMANDS.md) · [Command line](docs/CLI.md) · [Inputs](docs/INPUTS.md) · [Switcher, Alt+Tab, taskbar](docs/INTEGRATION.md) · [Workspaces](docs/WORKSPACES.md) · [Ready for an alpha?](docs/READINESS.md) · [Gestures](docs/GESTURES.md) · [Compatibility](docs/COMPATIBILITY.md) · [Benchmarks](docs/BENCHMARKS.md) ·
[Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

## Take part

[How to contribute](CONTRIBUTING.md) · [Report a security problem](SECURITY.md) · [Open an issue](https://github.com/V1rg1lee/TabSpace/issues/new/choose)

## License

[MIT](LICENSE): use, change and share it freely, keep the copyright notice. There is no warranty.
