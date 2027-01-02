# User guide

Everything the mouse, the keyboard and the settings can do. To begin: [Quick start](QUICKSTART.md). If something goes wrong: [Recovery](RECOVERY.md).

**New here?** TabSpace offers a tour at its first start. To take it again: icon near the clock > **Settings** > **General** > **Take the tour**.

## Tabs and groups

| Action | Effect |
|---|---|
| **`Ctrl+Alt+P`** | [command palette](#commands-and-shortcuts): type what you want to do, or where to go |
| `Ctrl+Alt+G` | choose the windows to gather (arrows, Space, Enter, Escape)  |
| `Ctrl+A` | In the picker, select every eligible window in the list, including rows outside the viewport. Click or press Space to deselect one. |
| Double-click an empty part of the tab bar | Maximize the group or restore its previous size |
| Rest on the maximize button of the bar | Choose a place for the whole group, among the layouts of Windows 11 or those of TabSpace. `Shift` held before shows the other ones |
| Click a tab, `Ctrl+Alt+→` / `Ctrl+Alt+←` | change tab |
| Drag a tab, `Ctrl+Alt+Shift+→` / `←` | move it within the bar |
| Drop a tab on **another bar** | move it to that group |
| Drop a tab on the **title bar of a lone window** | new group with that window |
| Hold a tab over its own window, near a side | [split view](LAYOUTS.md): several tabs visible at once |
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
| Click `…` | the main actions of the group: detach a window, name, sort, maximize, dissolve |
| Right-click chosen tabs > *Stack of tabs* | folds them under one name: a [stack](TABS.md#stacks-tabs-folded-into-one). Click the name to fold or unfold it |
| Rest on a tab with a file in hand | shows its window, to release the file there. On the tab of a File Explorer window, the file can be [released at once](TABS.md#carry-a-file-to-a-tab) |
| Right-click a tab | everything else: pin, color, sort, close several, side and size of the bar, always on top, Spaces… |
| **`Ctrl+Alt+M`**, or the menu of the icon | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [switcher](INTEGRATION.md): groups and windows, the last used first |
| `Ctrl+Alt+↑`, or the menu of the icon | list of the Spaces |
| Right-click the icon | [workspaces and rules](WORKSPACES.md), settings, restore the last dissolved group |
| **`Ctrl+Alt+Shift+Q`** | **put everything back and quit** |

**[Tabs: the complete guide](TABS.md)** · [Split view](LAYOUTS.md)

| Rest on a tab: a preview | Drop a tab on another bar |
|---|---|
| ![The preview of a tab that is behind](images/preview-dark.png) | ![A tab carried from one group to another, with a card that says where it will go](images/move-dark.png) |

A small card follows the pointer during a drag and says what the release will do. Until then, nothing has changed.

While a group is moved or resized, only the active window is on screen. The others wait outside the screens. With
a single shadow around the group, as at first, they wait there all the time.

## Words

| | |
|---|---|
| **Tab** | one window, seen in a bar |
| **Group** | windows under one bar, which move together |
| **Stack** | some tabs of a group, folded under one name |
| **Space** | where groups and windows are: a virtual desktop of Windows or, with [an option](SCREEN-SPACES.md), a set of Spaces that TabSpace makes for each screen |
| **Workspace** | what you saved under a name, to [put it back later](WORKSPACES.md): a file, not a place |

## Mission Control

`Ctrl+Alt+M` shows everything on one screen: the Spaces at the top, and below them the groups of the selected Space, their
tabs, and the windows that are in no group. The pictures are live.

![Mission Control: the Spaces at the top, a group with two visible tabs and a window below](images/real-mission.png)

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
| `Ctrl+S`, `Ctrl+O` | save the selected Space as a [workspace](WORKSPACES.md); open the workspaces |
| `Ctrl`+click, `Shift`+click, `Space` | choose several windows, then drag them together |
| Right-click a tab, `Shift+F2` | the menu of the tab; give it a name |
| `F2`, `Delete` twice | rename a Space or a group; remove a Space, only if it is empty and not on screen |
| `Escape` | cancel the drag, then clear the search, then close: nothing has changed |

| Carry a window to another Space | Join two groups |
|---|---|
| ![A window on its way to another Space, with a card that says where it will go](images/real-mission-drag.png) | ![A group carried onto another one](images/mission-control-join-light.png) |

It opens on the screen of the pointer. Closed, nothing of it runs. An application that forbids screen capture shows its icon
instead of a picture, and opens like the others. To open it with three fingers: [Gestures](GESTURES.md).

## Commands and shortcuts

- The palette finds commands, open tabs, groups, Spaces and saved workspaces. [All the commands](COMMANDS.md).
- Icon > **Settings** > **Keyboard shortcuts**: change any of them, or give one to a workspace, a Space or a group. Conflicts are told before saving.
- Icon > **Settings** > **Corners, edges and gestures**: what the mouse can start, all off at first, and the applications to leave alone. [Guide](INPUTS.md).
- From a terminal or a script, while TabSpace runs: `.\tabspace-cli.exe tabs next`. [Command line](CLI.md).

## Spaces

Four fingers, `Win+Ctrl+arrows` and the Task View work as usual: groups and bars follow. In the list, arrows and Enter, a
digit or a click go to a Space, `F2` renames it, the last row makes a new one.

A group that moves keeps its windows, its name, its place and the tab in use, and you stay where you are
(`follow-moved-group` changes that). A window taken elsewhere from the Task View leaves its group. A window shown on all
desktops cannot follow, and leaves the group too.

TabSpace creates, renames or leaves desktops only when you ask, and removes one only from Mission Control, when it is empty. This part relies on
undocumented interfaces of Windows: if an update breaks them, moving and creating stop, tabs go on.

For a Space of its own on each screen, off by default: [Spaces of the screens](SCREEN-SPACES.md).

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
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Close button* (**Settings** > **Groups**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Snap layouts on maximize hover* | `windows` |
| `folder-drops` | `yes`, `no`: [Release files on the tab of a folder](TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: each tab keeps its own size, and the group takes the one of the tab shown; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes`: the first tab comes after the last one; `no` | `yes` |
| `follow-moved-group` | `yes`: go to the Space where a group is moved; `no` | `no` |
| `restore-spaces` | `yes`: at startup, a group found on another Space goes back to its own; `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window`: where Mission Control opens | `pointer` |
| `animations` | `yes`, `no`; also off when Windows shows no animation | `yes` |
| `language` | `en`, `system`, or the code of a file of the folder `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | a shortcut such as `Ctrl+Alt+Right` or `Win+F6`, or `none` | see [above](#tabs-and-groups) |
| `palette` | same | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | same | `none` |
| `tab-keys` | such as `Ctrl+Win`: with a digit from 1 to 9, goes to that tab; or `none` | `none` |
| `color` | `program.exe blue`, one line per program | none |
| `exclude` | name of a program, one line per program: never grouped | none |
| `bar-theme`, `saved-theme`, `snap-layout` | **Settings** > **Tab bar themes**, and **Settings** > **Appearance** > **Custom layouts** | none |
| `switcher`, `alt-tab`, `taskbar-groups`… | see [Integration](INTEGRATION.md#in-the-settings-file) | off, but the switcher |
| `screen-spaces`… | see [Spaces of the screens](SCREEN-SPACES.md#in-the-settings-file) | off |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | see [Inputs](INPUTS.md#in-the-settings-file) | off |

Previews are drawn by Windows itself from the live window. TabSpace never receives the picture, so nothing is recorded or
written, and it shows none for a window that forbids screen capture.

`regroup = applications` forms a group again with another window of the same program when the first one is gone,
for example after a restart of the PC. `same-windows` only accepts windows that are still open.

**Coming from 0.1.0**: settings and groups in `etat\` are read once and copied to `state\` with English names.
The old folder stays, so 0.1.0 can still be used. See [Architecture](../ARCHITECTURE.md#data-of-version-010).

## Three fingers to change tab

To be done by you, TabSpace does not touch the settings of Windows: Settings > Bluetooth & devices > Touchpad > Advanced
gestures, then record `Ctrl+Alt+→` for a swipe to the left and `Ctrl+Alt+←` for a swipe to the right. Leave four fingers as
they are: Windows uses them to change desktop. Step by step, with the limits: [Gestures](GESTURES.md).
