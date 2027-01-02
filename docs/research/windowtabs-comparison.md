# WindowTabs and TabSpace, feature by feature

**Comparison of 2 January 2027**, TabSpace 0.6.1-alpha.5. The [study it replaces](#the-study-of-27-december-2026), made for TabSpace 0.5.1 to 0.5.3, is kept below for its reasons.

It says what each program **has**, from its documents, its list of changes and its code. WindowTabs was not run for it: nothing here says how well a function works, for either program. No code was
copied: TabSpace is written in Rust with its own model, and only ideas were taken. WindowTabs is under the MIT license (Copyright (c) 2018 Maurice Flanagan, and the WindowTabs contributors); a later
version of TabSpace that reuses some of its code must keep that notice.

## Versions compared

| Name here | Repository | What was read |
|---|---|---|
| **stable** | [leafOfTree/WindowTabs](https://github.com/leafOfTree/WindowTabs) | `v2026.11.20`, its latest stable release |
| **beta** | the same | `v2026.12.24-beta.2`, a preview for its authors |
| **unreleased** | the same | branch `main` at `c32c4a58fdc92c5584308ed7b094fb0364cdf70f`, 111 commits after the beta. In no release: it can still change |
| **fork** | [standard-software/WindowTabs](https://github.com/standard-software/WindowTabs) | `ss_2026.12.28`, its README at `9e61a9c69e382b8883b51c6eaf81904a17e20fff`. Its code was not read again |

TabSpace has no stable release of this version: 0.6.1-alpha.5 is a public alpha. WindowTabs is older, used by many more people, and its stable release is meant for everyone.

## What each one has

"Beta" and "unreleased" mean: not in the release before.

| | WindowTabs | TabSpace 0.6.1-alpha.5 |
|---|---|---|
| Several tabs chosen, pinned tabs, names, colors | stable | yes |
| Stacks of tabs | beta: made by hand, or by application without being asked again; list or accordion | yes, made by hand, or filled by a rule |
| Split view, panes inside panes | **stable**, a tree without a limit in its documents. Beta: several split views in one group | yes, up to eight panes, one split view for each group |
| A size for each tab | stable, the place too | yes, the size only; off at first |
| Bar on the four sides, hidden bar | top, sides (left and right) in stable; bottom in the beta. The fork: four sides at once in one group | four sides, one for each group |
| Themes of the bar | unreleased: gallery, editor, pictures as a background. The fork has 39 and an editor | yes, with an editor |
| Border around a group | beta | no. A single shadow around the group |
| Snap layouts | not in its documents. The fork places windows by a menu and a panel | layouts of Windows 11 (experimental) or zones of your own, for the whole group |
| Files released on the tab of a folder | stable | yes |
| Automatic grouping | stable: by application; across applications by title, class or command line | rules by application, title, program, class or kind, all or any, with exceptions, a stack as target and a preview. Not by command line |
| Workspaces, missing applications started | stable. Beta: templates that open their folders again | yes, over several Spaces, with a preview, a cancel and an undo. Applications started: verified with test programs only |
| Groups formed again after a restart | stable | yes. After a real restart of Windows: seen once |
| Command palette, shortcuts for any command | stable, settings included | yes. The settings have their own search |
| Command line | stable | yes, with answers for scripts and `--json` |
| Gestures with the right button | stable | **no**, [why](../../ROADMAP.md#052-command-system-done) |
| Gestures with keys held | no | yes, one to four movements |
| Drawn gestures | beta | **no** |
| Corners and edges of the screen | beta | yes, off at first |
| Programs of the user as commands | beta | **no** |
| Alt+Tab, one taskbar button for a group | stable, off at first. Beta: four styles, a wheel among them | yes, off at first |
| Other windows seen as groups on one screen | stable: editor of the groups, saved at the end. Unreleased: with the desktops | Mission Control: live pictures, every Space, changes made at once |
| Virtual desktops | stable: a group belongs to one desktop. Unreleased: sent to another one from the editor of the groups | groups moved, listed and remembered by Space |
| Spaces of each screen, Space of a full screen | no | yes, experimental, off at first |
| Tags, focus mode, timer | unreleased | **no** |
| Icons for a tab: files, emoji, sites | beta | an icon for a group, from a file or an application |
| Languages | 5 in stable, 20 in the beta | 21, not read by native speakers |
| After a crash | the marks are found again on the windows | a journal and a guardian put the windows back |
| Installation | one program | installer for one user, or a portable archive |
| ARM | unreleased | not built, not tried |
| Signature | its README states a policy for signed releases | **none** |

What WindowTabs has and TabSpace has not, in short: gestures with the right button and drawn ones, programs of the user as commands, several split views in a group, tags and focus (unreleased), a stable release.
Whether any of it is wanted here is for the [roadmap](../../ROADMAP.md) to say, not for this page.

## No claim about speed

The [measures against WindowTabs](../BENCHMARKS.md#general-comparison) are of TabSpace 0.1.0 to 0.5.4 and of WindowTabs `v2026.11.20`, with three test windows, on one computer. Neither 0.6.1-alpha.5 nor the
beta was measured against the other. WindowTabs announces less work in its beta and since, and TabSpace has changed too: **these figures do not say which one is faster or lighter today.**

## The study of 27 December 2026

Made for TabSpace 0.5.1 to 0.5.3 by reading the code, before split view, themes and stacks existed here. "TabSpace" below is the TabSpace of then, and **done since** marks what changed.
What was wrong is corrected in its place, and said.

### Versions read then

| Name here | Repository | What was read |
|---|---|---|
| **stable** | [leafOfTree/WindowTabs](https://github.com/leafOfTree/WindowTabs) | tag `v2026.11.20`, commit `d4f822fb6cad2ac74e124efec0434df8056a1617` |
| **beta** | the same | tag `v2026.12.24-beta.2`, and the branch at `2526bfbe97e1e49f1e418ffeefe26be67f4d6363` (27 December 2026) |
| **fork** | [standard-software/WindowTabs](https://github.com/standard-software/WindowTabs) | release `ss_2026.12.24`, branch at `c41d3126660ef8bfe90aafaec420c4e8b2c4881a` |

Both are .NET programs in F#. The beta `v2026.12.17-beta.1` is announced by its authors as leaking memory: it must not be
used for a comparison. File names below are those of `WtProgram/`.

### Principle of each program

| | WindowTabs | TabSpace |
|---|---|---|
| Windows | Separate top-level windows, stacked at the same place | The same. Since 0.6.1-alpha.4, those that are not shown wait outside the screens |
| Strip | Layered window placed by the program | The same, just behind the active window |
| Marks on a window (pinned, on top) | Properties set on the window of the other program, `WindowTabs.Pinned.v1` for example | Kept by TabSpace, in its own files |
| After a crash | The marks are found again on the windows | A journal and a guardian process put the windows back |
| Virtual desktops, workspaces | Workspaces (templates) in both | Spaces, Groups, Tabs and Mission Control |

A property on the window of another program is a clever store: it lives exactly as long as the window. TabSpace does not
take it. Rule 2 of `ARCHITECTURE.md` says that a window is not modified from the inside, and the remembered groups
already recognise a window by its number, its process and the birth of this process.

### Features

#### Pinned tabs

- **WindowTabs**: stable. `Shared/TabStripTypes.fs` (`PinnedTabs`), `WindowGroup.fs` (`setTabsPinned`, `keepPinnedFirst`).
  Pinned tabs come first; a tab just pinned goes after the others, a tab unpinned goes first after them. A drag is limited
  to its own part. The pin takes the place of the close button. *Close others* and *Close all* leave them.
- **Strength**: simple rules, easy to guess. **Weakness**: the flag is on the window of another program.
- **TabSpace**: same rules. The model holds the *number* of pinned tabs, so that a pinned tab after an ordinary one cannot
  exist. A pinned tab is reduced to its icon, keeps its pin when it goes to another group, and loses it when it is detached.

#### Selection of several tabs

- **WindowTabs**: stable, with Ctrl+click and Shift+click (`TabStripDecorator.fs`, `selection`). **Correction of 2 January 2027**: this page said that only the fork had it. It had looked at
  `TabStrip.fs` alone, where the *marked* tabs are only drawn.
- **TabSpace**: Ctrl+click and Shift+click as in a browser. One selection for the whole program, used by the bar, the menus,
  drag and drop, and Mission Control. In a bar it never spreads over two groups.

#### Name given to a tab

- **WindowTabs**: stable. `Program.fs` (`windowNameOverride`): a table from window number to name, forgotten when the
  window closes. The title of the application is not touched. Issue
  [189](https://github.com/leafOfTree/WindowTabs/issues/189) asks for a faster way than the menu.
- **TabSpace**: same separation. The name follows the window from group to group and is saved with the remembered groups and
  the workspaces. A double click on a tab opens the field. Mission Control searches both the name and the title.

#### Commands on several tabs

- **WindowTabs**: stable has *Close others*, *to the right*, *to the left* and *Close all*; the fork adds the selected tabs.
- **Problem to avoid**: several applications that ask at once whether to save. Their questions open behind the active tab.
- **TabSpace**: always an ordinary request to close. A window that already shows a dialog is not asked. If one of them asks
  a question, its tab comes to the front. Pinned tabs are left out unless they were selected by hand. Above three windows,
  a confirmation says how many.

#### Tab used last, direct access

- **WindowTabs**: stable. `WindowGroup.fs` (`lastActive`) keeps **one** earlier tab. Direct access is by keyboard hook, which
  lets the keys through when the tab does not exist; the beta had to fix modifier keys that stayed down under load.
- **TabSpace**: the whole order of use of each group, bounded by its number of tabs. No keyboard hook for it: `RegisterHotKey`
  only, so the keys cannot be passed on. For this reason the new shortcuts have none by default.

#### Bar on another side

- **WindowTabs**: top is stable, inside or outside of the window. The bottom came with the beta `v2026.12.17-beta.1` (**correction of 2 January 2027**: this page said stable). Left and right are described as a preview in
  the stable documents (`docs/vertical-tabs-prototype.md`): columns of adjustable width that scroll. The beta removed the
  growth of the narrow column under the pointer. The fork has the four sides at the same time in one group.
- **TabSpace**: four sides, one per group, with a default for all. The bar takes its room from the frame of the group, and
  never covers a title bar.

#### Hidden bar

- **WindowTabs**: stable. `TabStripDecorator.fs` (`autoHideMode`: never, always, maximized; `autoHideStyle`): hidden, or
  reduced to a line.
- **Reserve or cover?** Reserving the room again at each appearance resizes the application each time: flicker, reflow of
  its content, and a movement that can take the bar away from the pointer, so that it hides again. Covering a part of the
  window for a moment has none of these faults.
- **TabSpace**: covers. The windows are never resized by a bar that appears.

#### Colors and icons

- **WindowTabs**: stable colors a tab, or all those of an application; the fork offers a background, a line or a border.
- **TabSpace**: a short list of named colors, readable in light and dark themes, for a group, a tab or an application. **Done since**: any color, and themes of the bar (0.6.1-alpha.3). The
  accent color of Windows remains the mark of the active tab: a color never replaces a state.

#### Always on top

- **WindowTabs**: stable. `Shared/Win32.fs` (`GroupTopmost`): first writes the earlier state of **all** the windows, then raises
  them; a window that was already on top stays so afterwards.
- **TabSpace**: same order, but the earlier state goes to the recovery journal, which the guardian also reads after a crash.

#### Opening an application from the "+" button

- **WindowTabs**: stable opens another window of the application of a tab. `Workspace/WindowLaunchTracker.fs` (beta) keeps
  the list of the windows present before, and waits for a new one until a limit. The fork puts it behind the "+" itself.
- **TabSpace**: reuses the launcher of the workspaces, with the same proof: a window that was not there before, of the same
  application. An existing window that only comes to the front is never taken.

#### Sorting

- **WindowTabs**: stable, one order: application, then title (`TabStripDecorator.fs`, `sortTabs`).
- **TabSpace**: by application, name or last use, both ways. Once, on demand. Pinned tabs are sorted apart.

#### Dragging a file over a tab

- **WindowTabs**: stable. `OleDropTarget.fs`: the strip is an OLE drop target, waits 300 ms, then shows the tab. It refuses the
  file, except over a tab of Explorer, where it moves or copies it itself.
- **TabSpace**: the same way of showing the tab. Until 0.6.1-alpha.4 the answer was always a refusal. **Done since**, in 0.6.1-alpha.5:
  the tab of an Explorer window accepts files, and the folder itself files them through its own `IDropTarget`, in a separate
  process: see `ARCHITECTURE.md`. WindowTabs decides between a copy and a move; here Windows does.

#### Stacks of tabs

- **WindowTabs**: beta only (`TabStacks.fs`, first commits on 22 December 2026). The order of the tabs is kept whole and a
  stack is only a way to show it, so that no window is lost.
- **TabSpace**: not in 0.5.1. **Done since**, in 0.6.1-alpha.5, on the same principle: one order, and the tabs of a stack side by
  side in it. The stacks are also in the remembered groups, the workspaces, Mission Control, the palette and the rules.

#### Start with Windows

- **WindowTabs**: stable. A value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- **TabSpace**: the same value, written only when the user asks, never by default.

### Commands and input (0.5.2)

What each version has. *Beta* means that the feature is absent from `v2026.11.20` and present in `v2026.12.24-beta.2`. The
fork has none of these files.

| Feature | Files | First seen | Stable |
|---|---|---|---|
| Table of commands | `Commands.fs` | `v2026.10.25-beta.1` | yes |
| Command palette, recent commands | `CommandPalette.fs`, `TabSearch.fs` | `v2026.10.25-beta.1` | yes |
| Command line | `CommandLine.fs` | `v2026.10.25-beta.1` | yes |
| Shortcuts ignored in chosen applications | `Shared/ShortcutRules.fs` | `v2026.10.25-beta.1` | yes |
| Directional gestures with the right button | `Shared/MouseGestures.fs`, `DesktopPlugins/MouseGestureInput.fs` | `v2026.11.05-beta.1` | yes |
| Hot corners, wheel on the edges of the screen | `Shared/MouseTriggers.fs`, `DesktopPlugins/MouseTriggerInput.fs` | commit `2ef318b`, 26 November 2026 | no, beta |
| Drawn gestures compared with samples | `Shared/MouseGestures.fs`, `GestureTrail.fs` | December 2026 | no, beta |
| Commands made of a program and its arguments | `Commands.fs` | commit `2ef318b` | no, beta |

#### Table of commands

- **WindowTabs**: a record with an identifier, a text, a category, a scope, the key of its shortcut in the settings, a test
  `enabled` on the window in front, and a function to run. The palette, the shortcuts, the gestures and the command line
  read it. A command that cannot run is only dimmed: the user is not told why.
- **TabSpace**: the same principle, and three separations. The description of a command is data without any function
  (`src/model/command.rs`), so it can be read by the command line while TabSpace is not running. Whether it can run now
  is a question with a *reason* as its answer. What it acts on is found first, then checked again just before it runs.

#### Command palette

- **WindowTabs**: one list with the commands, the programs of the user and every setting. The eight last ones are kept as
  identifiers. A command that needs a choice shows a second list. It acts on the window that was in front before.
  Default shortcut: Ctrl+Alt+P.
- **Strength**: the second list, and one place for everything. **Weakness**: settings and actions are mixed.
- **TabSpace**: the second list and the window that was in front are taken as ideas. Commands, tabs, groups, Spaces and
  workspaces are found together; a sign at the start limits the search to one kind. A command that cannot run is shown
  with its reason.

#### Search

- **WindowTabs**: `TabSearch.fs` ranks whole words, then words joined together, then initials.
- **TabSpace**: exact text, start, start of a word, initials, inside a word, then letters in order, each always better than
  the next one. Mission Control keeps the order it had in 0.5.1.

#### Command line

- **WindowTabs**: `--command`, `--workspace`, `--group`, `--commands`, `--workspaces`, `--help`, through a named pipe whose
  name holds the session number. Output goes to the console of the parent, and a wrong name gets a suggestion.
- **TabSpace**: the noun, then the verb: `tabs next`, `spaces switch`. The message goes through the window that TabSpace
  already has for this, which Windows closes to other sessions and to programs with fewer rights, and the answer comes
  back the same way. A small console program carries it, so that a script waits and gets an exit code.

#### Shortcuts ignored in chosen applications

- **WindowTabs**: a list of paths. The keys are held for the whole system all the same, and a keyboard hook decides to
  let them through. Issue [102](https://github.com/leafOfTree/WindowTabs/issues/102) shows the need: Ctrl+Tab in a browser.
- **TabSpace**: no keyboard hook. The shortcuts are given back to Windows while such an application is in front, and taken
  again when it is left: the application gets the real keys.

#### Keyboard hooks: a warning

WindowTabs reads shortcuts with a low-level keyboard hook. Three of its last commits are repairs: `45ee582` (modifier keys
that stay down, hooks that Windows drops after a delay), `7dbc8c3` (finding the hooks again) and `2779564` (hooks moved to
their own thread, because a busy window delayed every key). TabSpace had no keyboard hook then. It has one since 0.5.3, only for the option that gives it `Alt+Tab`, which is off at first.

#### Hot corners and edges

- **WindowTabs** (beta): 5 pixels per corner, a delay, and a larger zone to leave before it can start again. Borders between
  two screens are not edges. Nothing happens in full screen or while a button is held. A mouse hook wakes a timer of 50 ms.
  The wheel is taken by the edge, on a band of 3 pixels that becomes 12 once it is in use.
- **TabSpace**: the same rules for the zones, without the permanent hook: a slow timer looks at the position of the pointer,
  and only while a corner or an edge is in use. A mouse hook exists only while the pointer is on an edge that has an action.

#### Mouse gestures

- **WindowTabs**: the press of the right button is **kept away from the application**, then sent again with `SendInput` if no
  gesture was made. It works, at a price: every right click of every program is delayed and made again by WindowTabs, and a
  long press becomes a press without its time.
- **TabSpace**: no button is taken. The user holds a shortcut of their choice and moves the mouse; Windows gives this
  shortcut to nobody else. No click can be lost, and no context menu can open. Gestures with the right button are not made.
- **Drawn gestures** (beta there): samples drawn by the user, compared as shapes, with a minimum likeness of 70 %. Left out:
  see `ROADMAP.md`. Gestures of several straight movements are **done since**, in 0.6.1-alpha.5: a path is read as directions, so there is
  no likeness to guess, and a doubt starts nothing.

#### Left for later

Split View exists in stable since v2026.11.20, panes inside panes included, and is studied in [split-view.md](split-view.md). **Done since**: in 0.5.4, and panes inside panes in 0.6.1-alpha.5. The replacement of Alt+Tab, **done since** in 0.5.3;
issue [235](https://github.com/leafOfTree/WindowTabs/issues/235) shows that it can open by accident.

### Integration with Windows (0.5.3)

Read again in stable (`d4f822f`) and in beta `v2026.12.24-beta.2` (`db109e3031344c7b2939b1756194c8f9a1ac37e2`). The whole study, with what was tried, is
in [windows-integration.md](windows-integration.md).

| | WindowTabs | TabSpace 0.5.3 |
|---|---|---|
| Taskbar button of a group | `GroupPlugins/SuperBarPlugin.fs`: a stand-in window (`TaskBarButton`), one more per tab (`RegisterTab`), the real windows taken out (`DeleteTab`) and owned by these (`GWLP_HWNDPARENT`) | the windows share an identifier of the taskbar; Windows groups them |
| If the program is killed | the windows have no button until WindowTabs runs again. `docs/architecture.md`: "needs no recovery file" | written in the journal; guardian, next start or `restore` |
| Click on the button | the active tab | the previews of Windows |
| Alt+Tab | `TaskSwitch.fs`: permanent keyboard hook when the option is on | the same means, off by default, and a switcher with its own shortcut that needs no hook |
| Snap by the keyboard | `TaskbarSnap.fs`: needed by the ownership | nothing needed |

Issues that decided: 10 (grouped windows on every desktop), 84 (combining does not work), 235 (native switcher still appears, or wrong screen),
260 (mixed densities).

### Defects reported there, and what they teach

| Report | Subject | Consequence here |
|---|---|---|
| [248](https://github.com/leafOfTree/WindowTabs/issues/248) | Redrawing after a maximized group is restored | Covered by the scenarios on maximized groups, on each side |
| [255](https://github.com/leafOfTree/WindowTabs/issues/255) | Another window flashes when a group is minimized | The order minimized, bar hidden, is kept |
| [252](https://github.com/leafOfTree/WindowTabs/issues/252) | Slow with many tabs | Groups of 50 windows are measured |
| [179](https://github.com/leafOfTree/WindowTabs/issues/179) | A group takes the size of a dialog of the application | Only real application windows can join |
| [234](https://github.com/leafOfTree/WindowTabs/issues/234), [260](https://github.com/leafOfTree/WindowTabs/issues/260) | Several screens | The side of the bar is tested on both screens |
| [212](https://github.com/leafOfTree/WindowTabs/issues/212) | Settings for one group only | Side, density and color can be set per group |
| [82](https://github.com/leafOfTree/WindowTabs/issues/82) | A shortcut to restore a workspace | A shortcut can restore a given workspace |
| [102](https://github.com/leafOfTree/WindowTabs/issues/102) | Shortcuts not wanted in some applications | Exclusions by application, for each kind of input |
