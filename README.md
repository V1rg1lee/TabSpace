<img src="assets/tabspace.svg" alt="" width="96">

# TabSpace

Workspace manager for Windows 11: tabs that gather the windows of any applications. Free and open source, under
the [MIT license](LICENSE).

Version 0.1.1 is young: it was tested on one computer only, see [Compatibility](docs/COMPATIBILITY.md). There is no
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
| Drag a tab out of the bar | detach it |
| Drag the title bar of the window, or the empty part of the bar | move the whole group |
| Drop a window on the bar, or `+` | add it to the group |
| `×` or middle click | ask the application to close |
| Right-click a tab | detach, exclude the application, dissolve, send to a new desktop |
| Right-click the icon | settings |
| **`Ctrl+Alt+Shift+Q`** | **put everything back and quit** |

While a group is moved or resized, only the active window is on screen. The others wait outside the screens and
come back under it when the mouse is released.

## Settings

Right-click the icon, or edit `state\settings.txt`, read at startup:

| Key | Values | Default |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px) | `normal` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `exclude` | name of a program, one line per program | none |

`regroup = applications` forms a group again with another window of the same program when the first one is gone,
for example after a restart of the PC. `same-windows` only accepts windows that are still open.

**Coming from 0.1.0**: settings and groups in `etat\` are read once and copied to `state\` with English names.
The old folder stays, so 0.1.0 can still be used. See [Architecture](ARCHITECTURE.md#data-of-version-010).

## Three fingers to change tab

To be done by you, TabSpace does not touch these settings: Settings > Bluetooth & devices > Touchpad > Advanced
gestures. Record `Ctrl+Alt+←` and `Ctrl+Alt+→` as custom shortcuts for three fingers left and right. Leave four
fingers as they are: Windows uses them to change desktop.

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

Run it from this folder. Other series: `drag`, `crashes`, `groups`, `desktops`, `all`.

## Read next

[Status](docs/STATUS.md) · [Compatibility](docs/COMPATIBILITY.md) · [Benchmarks](docs/BENCHMARKS.md) ·
[Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE): use, change and share it freely, keep the copyright notice. There is no warranty.
