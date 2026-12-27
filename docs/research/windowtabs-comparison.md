# WindowTabs and TabSpace, feature by feature

Study made for TabSpace 0.5.1, on 27 December 2026, by reading the code. Nothing here was measured, except where a
measurement is named. No code was copied: TabSpace is written in Rust with its own model, and only ideas were taken.
WindowTabs is under the MIT license (Copyright (c) 2018 Maurice Flanagan, and the WindowTabs contributors); a later
version of TabSpace that reuses some of its code must keep that notice.

## Versions read

| Name here | Repository | What was read |
|---|---|---|
| **stable** | [leafOfTree/WindowTabs](https://github.com/leafOfTree/WindowTabs) | tag `v2026.11.20`, commit `d4f822fb6cad2ac74e124efec0434df8056a1617` |
| **beta** | the same | tag `v2026.12.24-beta.2`, and the branch at `2526bfbe97e1e49f1e418ffeefe26be67f4d6363` (27 December 2026) |
| **fork** | [standard-software/WindowTabs](https://github.com/standard-software/WindowTabs) | release `ss_2026.12.24`, branch at `c41d3126660ef8bfe90aafaec420c4e8b2c4881a` |

Both are .NET programs in F#. The beta `v2026.12.17-beta.1` is announced by its authors as leaking memory: it must not be
used for a comparison. File names below are those of `WtProgram/`.

## Principle of each program

| | WindowTabs | TabSpace |
|---|---|---|
| Windows | Separate top-level windows, stacked at the same place | The same |
| Strip | Layered window placed by the program | The same, just behind the active window |
| Marks on a window (pinned, on top) | Properties set on the window of the other program, `WindowTabs.Pinned.v1` for example | Kept by TabSpace, in its own files |
| After a crash | The marks are found again on the windows | A journal and a guardian process put the windows back |
| Virtual desktops, workspaces | Workspaces (templates) in both | Spaces, Groups, Tabs and Mission Control |

A property on the window of another program is a clever store: it lives exactly as long as the window. TabSpace does not
take it. Rule 2 of `ARCHITECTURE.md` says that a window is not modified from the inside, and the remembered groups
already recognise a window by its number, its process and the birth of this process.

## Features

### Pinned tabs

- **WindowTabs**: stable. `Shared/TabStripTypes.fs` (`PinnedTabs`), `WindowGroup.fs` (`setTabsPinned`, `keepPinnedFirst`).
  Pinned tabs come first; a tab just pinned goes after the others, a tab unpinned goes first after them. A drag is limited
  to its own part. The pin takes the place of the close button. *Close others* and *Close all* leave them.
- **Strength**: simple rules, easy to guess. **Weakness**: the flag is on the window of another program.
- **TabSpace**: same rules. The model holds the *number* of pinned tabs, so that a pinned tab after an ordinary one cannot
  exist. A pinned tab is reduced to its icon, keeps its pin when it goes to another group, and loses it when it is detached.

### Selection of several tabs

- **WindowTabs**: absent from the strip in stable and beta. `TabStrip.fs` has a set of *marked* tabs, but it only
  highlights; the beta also uses it while a stack is composed. The fork has a real one: Ctrl+click, Shift+click, and the
  commands of the menu apply to the selected tabs.
- **TabSpace**: Ctrl+click and Shift+click as in a browser. One selection for the whole program, used by the bar, the menus,
  drag and drop, and Mission Control. In a bar it never spreads over two groups.

### Name given to a tab

- **WindowTabs**: stable. `Program.fs` (`windowNameOverride`): a table from window number to name, forgotten when the
  window closes. The title of the application is not touched. Issue
  [189](https://github.com/leafOfTree/WindowTabs/issues/189) asks for a faster way than the menu.
- **TabSpace**: same separation. The name follows the window from group to group and is saved with the remembered groups and
  the workspaces. A double click on a tab opens the field. Mission Control searches both the name and the title.

### Commands on several tabs

- **WindowTabs**: stable has *Close others*, *to the right*, *to the left* and *Close all*; the fork adds the selected tabs.
- **Problem to avoid**: several applications that ask at once whether to save. Their questions open behind the active tab.
- **TabSpace**: always an ordinary request to close. A window that already shows a dialog is not asked. If one of them asks
  a question, its tab comes to the front. Pinned tabs are left out unless they were selected by hand. Above three windows,
  a confirmation says how many.

### Tab used last, direct access

- **WindowTabs**: stable. `WindowGroup.fs` (`lastActive`) keeps **one** earlier tab. Direct access is by keyboard hook, which
  lets the keys through when the tab does not exist; the beta had to fix modifier keys that stayed down under load.
- **TabSpace**: the whole order of use of each group, bounded by its number of tabs. No keyboard hook: `RegisterHotKey`
  only, so the keys cannot be passed on. For this reason the new shortcuts have none by default.

### Bar on another side

- **WindowTabs**: top and bottom are stable, inside or outside of the window. Left and right are described as a preview in
  the stable documents (`docs/vertical-tabs-prototype.md`): columns of adjustable width that scroll. The beta removed the
  growth of the narrow column under the pointer. The fork has the four sides at the same time in one group.
- **TabSpace**: four sides, one per group, with a default for all. The bar takes its room from the frame of the group, and
  never covers a title bar.

### Hidden bar

- **WindowTabs**: stable. `TabStripDecorator.fs` (`autoHideMode`: never, always, maximized; `autoHideStyle`): hidden, or
  reduced to a line.
- **Reserve or cover?** Reserving the room again at each appearance resizes the application each time: flicker, reflow of
  its content, and a movement that can take the bar away from the pointer, so that it hides again. Covering a part of the
  window for a moment has none of these faults.
- **TabSpace**: covers. The windows are never resized by a bar that appears.

### Colors and icons

- **WindowTabs**: stable colors a tab, or all those of an application; the fork offers a background, a line or a border.
- **TabSpace**: a short list of named colors, readable in light and dark themes, for a group, a tab or an application. The
  accent color of Windows remains the mark of the active tab: a color never replaces a state.

### Always on top

- **WindowTabs**: stable. `Shared/Win32.fs` (`GroupTopmost`): first writes the earlier state of **all** the windows, then raises
  them; a window that was already on top stays so afterwards.
- **TabSpace**: same order, but the earlier state goes to the recovery journal, which the guardian also reads after a crash.

### Opening an application from the "+" button

- **WindowTabs**: stable opens another window of the application of a tab. `Workspace/WindowLaunchTracker.fs` (beta) keeps
  the list of the windows present before, and waits for a new one until a limit. The fork puts it behind the "+" itself.
- **TabSpace**: reuses the launcher of the workspaces, with the same proof: a window that was not there before, of the same
  application. An existing window that only comes to the front is never taken.

### Sorting

- **WindowTabs**: stable, one order: application, then title (`TabStripDecorator.fs`, `sortTabs`).
- **TabSpace**: by application, name or last use, both ways. Once, on demand. Pinned tabs are sorted apart.

### Dragging a file over a tab

- **WindowTabs**: stable. `OleDropTarget.fs`: the strip is an OLE drop target, waits 300 ms, then shows the tab. It refuses the
  file, except over a tab of Explorer, where it moves or copies it itself.
- **TabSpace**: the same way of showing the tab, and always a refusal. Explorer drops are left out: a mistake there would
  move files of the user.

### Stacks of tabs

- **WindowTabs**: beta only (`TabStacks.fs`, first commits on 22 December 2026). The order of the tabs is kept whole and a
  stack is only a way to show it, so that no window is lost.
- **TabSpace**: not in 0.5.1. See the decision in `ROADMAP.md`.

### Start with Windows

- **WindowTabs**: stable. A value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **TabSpace**: the same value, written only when the user asks, never by default.

### Left for later

Split View exists in stable (`SplitViewChrome.fs`) and is studied for 0.5.4. The replacement of Alt+Tab is studied for 0.5.3;
issue [235](https://github.com/leafOfTree/WindowTabs/issues/235) shows that it can open by accident.

## Defects reported there, and what they teach

| Report | Subject | Consequence here |
|---|---|---|
| [248](https://github.com/leafOfTree/WindowTabs/issues/248) | Redrawing after a maximized group is restored | Covered by the scenarios on maximized groups, on each side |
| [255](https://github.com/leafOfTree/WindowTabs/issues/255) | Another window flashes when a group is minimized | The order minimized, bar hidden, is kept |
| [252](https://github.com/leafOfTree/WindowTabs/issues/252) | Slow with many tabs | Groups of 50 windows are measured |
| [179](https://github.com/leafOfTree/WindowTabs/issues/179) | A group takes the size of a dialog of the application | Only real application windows can join |
| [234](https://github.com/leafOfTree/WindowTabs/issues/234), [260](https://github.com/leafOfTree/WindowTabs/issues/260) | Several screens | The side of the bar is tested on both screens |
| [212](https://github.com/leafOfTree/WindowTabs/issues/212) | Settings for one group only | Side, density and color can be set per group |
