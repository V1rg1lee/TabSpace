<img src="assets/tabspace.svg" alt="" width="96">

# TabSpace

Workspace manager for Windows 11: tabs that gather the windows of any applications. Free and open source, under
the [MIT license](LICENSE).

![A tab carried from one group to another](docs/images/move-dark.png)

**Spaces → Groups → Tabs**: a Space is a virtual desktop of Windows, a group is a frame with a bar, a tab is a window.

Version 0.3.0 is young: it was tested on one computer only, see [Compatibility](docs/COMPATIBILITY.md). There is no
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
TabSpace, then delete this folder. TabSpace does not start with Windows.

## Use

| Action | Effect |
|---|---|
| `Ctrl+Alt+G`, or click the icon | choose the windows to gather (arrows, Space, Enter, Escape) |
| Click a tab, `Ctrl+Alt+→` / `Ctrl+Alt+←` | change tab |
| Drag a tab, `Ctrl+Alt+Shift+→` / `←` | move it within the bar |
| Drop a tab on **another bar** | move it to that group |
| Drop a tab on the **title bar of a lone window** | new group with that window |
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
| Right-click a tab | move to a group, detach, merge, name, move to another Space, exclude the application, dissolve |
| `Ctrl+Alt+↑`, or the menu of the icon | list of the Spaces |
| Right-click the icon | settings, restore the last dissolved group |
| **`Ctrl+Alt+Shift+Q`** | **put everything back and quit** |

A small card follows the pointer during a drag and says what the release will do. Until then, nothing has changed.

| Drop it away from any bar | Join two groups |
|---|---|
| ![A detached tab](docs/images/detach-light.png) | ![Two groups about to be merged](docs/images/merge-dark.png) |

While a group is moved or resized, only the active window is on screen. The others wait outside the screens and
come back under it when the mouse is released.

## Spaces

| Move a group | Go from one Space to another |
|---|---|
| ![Menu of a tab, open on the list of Spaces](docs/images/space-menu-dark.png) | ![List of the Spaces with their groups](docs/images/navigator-dark.png) |

Four fingers, `Win+Ctrl+arrows` and the Task View work as usual: groups and bars follow. In the list, arrows and Enter, a
digit or a click go to a Space, `F2` renames it, the last row makes a new one.

A group that moves keeps its windows, its name, its place and the tab in use, and you stay where you are
(`follow-moved-group` changes that). A window taken elsewhere from the Task View leaves its group. A window shown on all
desktops cannot follow, and leaves the group too.

TabSpace creates, renames or leaves desktops only when you ask, and never removes one that you use. This part relies on
undocumented interfaces of Windows: if an update breaks them, moving and creating stop, tabs go on.

## Settings

Right-click the icon, or edit `state\settings.txt`, read at startup:

| Key | Values | Default |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px) | `normal` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes`: the first tab comes after the last one; `no` | `yes` |
| `follow-moved-group` | `yes`: go to the Space where a group is moved; `no` | `no` |
| `restore-spaces` | `yes`: at startup, a group found on another Space goes back to its own; `no` | `no` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `quit` | a shortcut such as `Ctrl+Alt+Right` or `Win+F6`, or `none` | see [Use](#use) |
| `exclude` | name of a program, one line per program | none |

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

Run it from this folder. Other series: `tabs`, `drag`, `crashes`, `groups`, `desktops`, `all`.

## Read next

[Status](docs/STATUS.md) · [Gestures](docs/GESTURES.md) · [Compatibility](docs/COMPATIBILITY.md) · [Benchmarks](docs/BENCHMARKS.md) ·
[Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE): use, change and share it freely, keep the copyright notice. There is no warranty.
