# Compatibility

**Verified**: an automatic or manual test showed it, on this PC. **Not verified**: nothing allows us to claim it.
Test equipment: Windows 11 Home 26300. Up to 0.5.1, screens of 1920×1080 and 3440×1440, both at 96 dpi (the second one through DisplayLink); since 0.5.2, 1920×1080 at 120 dpi
and 1280×1024 at 96 dpi.

## Issue 38: manual checks pending

A group that shrank when one of its windows was chosen: corrected in 0.6.1-alpha.3, with a scenario that passes (`background-resize`). The person who reported it has not confirmed it, and the
checks below were not done by hand. In a disposable Windows account or VM, group two fresh File Explorer windows and a test editor.
Stretch the group to the work area by its borders. Switch tabs rapidly and via Alt+Tab, then wait for late placement events.
Repeat after native maximize, restore, a custom snap, a split and a move between monitors at different scales.
Check bar access and restoration with the taskbar visible and with auto-hide. Test each configuration separately.
Restore a saved normal workspace with the new-group default set to maximized, then reverse both settings.
Check session recovery separately from the crash guard, which restores individual application windows.

## Applications

| Application | State | Peculiarities |
|---|---|---|
| Firefox | verified: tabs, maximize, minimize, movement of a group, also with a video | F11 not verified. Stretched fast, it draws late: the new part of its window stays transparent for a moment, without TabSpace too |
| VS Code | verified, F11 and movement of a group included | maximized, it becomes a normal window that fills the screen |
| Windows Terminal | verified: movement of a group | |
| RustyFiles | verified | two windows disappeared during the tests of 25 December, cause unknown |
| Calculator | verified | slow to move; one window disappeared on 25 December, cause unknown |
| Minimum or fixed size, not DPI-aware, slow | verified with test windows | a fixed-size window keeps its size |
| Claude desktop | **not verified** | not used, so as not to disturb the user's session; VS Code stands for Electron applications |
| Application run as administrator | **not verified** | refused with a message: Windows forbids moving it |
| Discord, Notepad, Spotify, Office, games | **not verified** | avoided so as not to touch accounts and documents |

## Windows

| Feature | State |
|---|---|
| Maximize, restore, minimize, recall | verified |
| Dragging and resizing a group, tab change, detach, crash or hang during the drag | verified |
| Active application frozen, before or during a drag | verified with a test window: no other window shows, no tab is lost, another tab can be chosen. With a real frozen application: **not verified** |
| Moving the ghost window of a frozen application by its title bar | **not verified**: Windows drops simulated clicks on it. The other windows are already away (verified); the bar stays where it was until the application responds |
| Win+D, there and back | verified: three round trips, on a separate desktop |
| Snap with the keyboard (Win+arrows) | verified: left, right, corners and back; the group, bar included, takes the same cell as a single window |
| Snap with the mouse by the title bar, left, right and top edges | verified: same cell as a single window, and the size comes back afterwards |
| Bar dragged to the left, right or top edge | verified: same place as a single window snapped there; Escape, another tab in front, size given back by the bar and by the title bar. Corners and layouts: not with the bar, but from its maximize button |
| Snap layouts from the maximize button of the bar, zones of your own | verified with test windows (`custom-layout`, `group-caption`). The picker of Windows 11, on at first: **experimental** |
| Bar dragged to an edge shared with another screen | not docked, by design: it is a way through. Windows itself docks a window there when the pointer stops on the edge (seen with two screens side by side) |
| Same, with snapping turned off in Windows, or a taskbar elsewhere than at the bottom | programmed, **not verified** |
| Snap from the maximize button of the application itself | **not verified** |
| Tabs dragged between groups, detached, merged | verified with test windows, also from one screen to another, and with Firefox and VS Code (mostly by command) |
| Preview of a tab | verified with test windows; a window that forbids screen capture has none |
| Live images in Mission Control | verified on screen with test windows: covered, minimized, inactive tab, other desktop, frozen. With VS Code, Firefox (WebGL page), RustyFiles and Calculator: here, on another Space, minimized. A window protected against capture shows its icon. Protected video in a real player: **not verified** |
| Mission Control on several screens | verified: 1920×1080 and 3440×1440, screen of the pointer or of the active window, closed by a change of screens (simulated) |
| Snap assistant | also offers the other tabs of the group: annoying, not fixed |
| Several screens | verified: from one screen to the other, of the same density and of different ones (120 and 96 dpi) |
| Unplugged screen, change of resolution | simulated announcement: verified; real unplugging: **not verified** |
| Virtual desktops, four-finger swipe | verified (injected gesture), one group on each desktop; the bar does not follow the animation |
| Group moved to another Space and back | verified with test windows: new or existing desktop, one application frozen, one that closes on the way, helper that dies, TabSpace killed or asked to quit in the middle. Also Firefox, VS Code, RustyFiles and Calculator in one group, three times there and back (`space-apps`) |
| Window taken to another desktop by another program, desktop removed under a group | verified by the same interface as the Task View; by hand in the Task View: **not verified** |
| Window shown on all desktops | verified: it leaves the group that moves. A whole application shown on all desktops: programmed the same way, **not verified** |
| Group in full screen moved to another Space | verified with a test window without border; video, game: **not verified** |
| List of the Spaces, new Space, new name | verified: keyboard and mouse |
| Virtual desktops of another version of Windows | **not verified**: build 26300 only. The interfaces that move and create are undocumented and have changed before |
| Without these interfaces | verified (simulated failure): tabs work, going to a Space still works if a group is there |
| Three-finger swipe recorded in Windows | **not verified**: it needs a change of the global settings, see [GESTURES.md](GESTURES.md) |
| Light and dark theme, accent color | verified by eye on test windows, normal and compact bar; theme change while running: **not verified** |
| Start menu or notification in front | verified, but the Start menu keeps the keyboard about once in ten runs |
| High contrast | **not verified** |
| Task View, and Alt+Tab as long as its option is off | show each window of the group; choosing a window activates its tab |
| Switcher | verified: keyboard, mouse, several Spaces, two screens of 120 and 96 dpi, windows that close while it is open (`switcher`, `switcher-*`) |
| Alt+Tab given to TabSpace | verified with injected keys: next, back, short press, tabs, Escape, mouse, no key left held, TabSpace stuck or killed in the middle (`alt-tab`, `alt-tab-left`, `alt-tab-crash`) |
| Alt+Tab left to Windows | verified: full screen, application left alone. Remote desktop, virtual machine, game in exclusive full screen, program run as administrator, other programs with a hook of their own, lock and unlock: programmed or left to Windows, **not verified** |
| One button in the taskbar for a group | verified: the properties by the scenarios `taskbar-*`; the real button, its name, icon and number of windows on the main taskbar of Windows. A click by hand on it and its images, the taskbar of a second screen, buttons never combined, high contrast: **not verified** |
| Other taskbars and docks | RustyFiles gives nothing to read to a test. What it shows for a group: **not verified** |
| Narrator | the bar has a text (group, tab in use, title); the tabs are not separate elements. Reading aloud: **not verified** |
| Touch screen, pen | **not verified** |
| Real restart of Windows | **seen once**, by the owner: the applications, opened afterwards, were grouped as before. Not repeated, and no test does it: the scenarios simulate it, by ending the session and replacing the windows |
| Minimizing a group | verified with test windows; in the daily use of the owner, it appears to work correctly |
| Restart of Explorer | **not verified**, and not to be done on this PC (see below) |

## Spaces of the screens (0.6.0)

Two real screens, 120 and 96 dpi. Windows of the bench only.

| Case | State |
|---|---|
| One screen changes, the other does not; both linked | verified (`local-switch`) |
| Ordinary group, split view, on top, maximized, pinned, named, bar on each side, taskbar button | verified: the same after three round trips (`local-groups`, `local-kinds`) |
| Minimized window or group, opened while its Space is away | verified: its screen goes to its Space |
| Dialog, frozen application, window that comes back by itself, window that closes | verified (`local-awkward`) |
| Window sent to the other screen, of another density | verified (`local-screens`) |
| Screen that goes away and returns | **simulated**: Windows announces a change, TabSpace is told that a screen is missing. Real unplugging: **not verified** |
| Two identical screens, three screens or more | unit tests only: **not verified** on real ones |
| TabSpace killed, its guardian too, during a change or a move between screens; journal impossible to write; helper dead | verified in 0.6.0 (`local-crash`, `local-faults`). In 0.6.1-alpha.3, `local-crash` passed only 2 times of 5: **not solved**, and not run since |
| Desktops of Windows used at the same time | verified: there and back (`local-faults`) |
| Mission Control, workspaces, option page | verified (`local-mission`, `local-workspace`, `local-page`) |
| Taskbar and Alt+Tab of Windows | they list the windows of every Space, by design. Choosing one goes there: verified through the foreground, by hand on the real taskbar **not verified** |
| Real applications (Firefox, VS Code, Calculator) | verified: changes of Space, moves between two screens, windows chosen while away, minimized, TabSpace killed (`local-endurance`) |
| Full screen with its own Space | verified with a test window without border (`local-full`) |
| Video in full screen in VS Code 1.151, which is made with Chromium | verified: away and back, during the recording of the README. Until 28 December 2026 it stayed on its screen |
| Window that behaves in full screen as those of Chromium: moves refused, comes back when it loses the front | verified with a test window: two screens, alone and in a group, crash (`local-browser`). Seen for 73 ms at most after the change, on a quick build of the bench |
| Video in Chrome, Edge or Firefox, presentation, exclusive full screen of a game | **not verified** |
| Virtual machine, remote session | **simulated** by a window that keeps every key and holds the pointer (`local-machine`). VirtualBox, VMware, Hyper-V, QEMU, Remote Desktop: **not verified**, [what remains](VIRTUAL-MACHINES.md#to-be-tried-with-a-real-one) |
| Change by a swipe recorded in Windows | **not verified**: global setting |

## Workspaces and rules (0.5.0)

| Case | State |
|---|---|
| Firefox, VS Code, Calculator: recognized, saved, put back with their order and place | verified with `workspace-real`, new windows with empty profiles |
| Windows Terminal, Edge, other browsers, web applications, Explorer | identity read and compared only; restoration **not verified** |
| The same three, dragged in Mission Control: joined, sent to another Space, back | verified with `mission-real-drag` |
| Several windows of one application | verified with test windows: predictable choice, told in the preview. Which page each browser window shows is not known |
| Start of a missing application | verified with test programs: slow, with a first window that does not stay, silent. A real application, and one of the Store: **not verified** |
| Application that starts through another program (launcher, update) | its window is recognized if the program has the right name; otherwise reported as missing. **Not verified** |
| Two screens of 3440×1440 and 1920×1080, 96 dpi both | verified, places exact to the pixel |
| Screen gone, other resolution, other density, impossible numbers | verified with altered files: always inside a real work area. No screen was unplugged |
| Mixed densities | verified on real screens of 120 and 96 dpi (`workspace-screens`, `drag-density`), also with an application slow to follow, after defects fixed in 0.5.2 and 0.5.3 |
| DisplayLink, laptop screen alone | **not verified** |
| Rules: group, Space, new Space, full screen, window held by the mouse, detached, dissolved | verified with test windows |
| Conditions of the rules: title that comes late, all or any, exception, stack, preview | verified with test windows (`rules-conditions`) |
| Rules with real applications in daily use | **not verified** |
| Import of a hostile file | verified: nothing starts, no folder outside the usual ones, no active rule |

## Split view (0.5.4)

Two to four panes in one row or column, tried for 0.5.4. What was tried with [panes inside panes](#panes-inside-panes-061-alpha5) is less.

| Point | State |
|---|---|
| Two to four panes, separators, bar, title bar, resize, maximize, snap, minimize, on one screen at 120 dpi | verified with test windows (`split`, `split-*`) |
| Firefox playing a video beside a test window: movement by the bar, separator | verified, measured in [Benchmarks](BENCHMARKS.md#split-view-054) |
| Application that does not answer, visible or hidden | verified with a test window |
| Minimum size declared, fixed size, minimum discovered late | verified with test windows |
| Dialog box of a visible application, Start menu | verified: the question keeps the keyboard, no key was lost (`split-dialog`) |
| Spaces, one failure in the middle, TabSpace killed in the middle | verified (`split-spaces`, `split-space-crash`) |
| Two screens, 120 and 96 dpi | verified with test windows: bar, title bar, Escape, maximize, TabSpace killed there, same size and shares after several returns (`split-screens`). Other densities: **not verified** |
| Native Alt+Tab, Task View, thumbnails of the taskbar | each pane is a window of its own there, as every tab is: not changed, **not verified** in split view |
| One taskbar button for the group, in split view | the option does not look at the layout; **not verified** together |
| Games, remote desktops, virtual machines, programs run as administrator in a pane | **not verified** |
| Screen readers | **not verified** |

### Panes inside panes (0.6.1-alpha.5)

One computer, one screen.

| Point | State |
|---|---|
| Made by a drop or by a command, up to eight; separators; smallest sizes | verified with test windows (`split-nested`) |
| Next start, crash | verified with test windows (`split-nested-back`) |
| With a stack, to another Space and back, from a workspace, TabSpace killed | verified with test windows (`stacks-split`, `together`) |
| Background seen near the separators during a fast resize | 13 % of the frames with four panes, 32 % with eight |
| Real applications | used by hand by the owner, without a remark. By a test: **not verified** |
| Several screens, other densities, one taskbar button for the group | **not verified** |

## Tabs (0.5.1)

| Case | State |
|---|---|
| Pins, several tabs at once, names, colors, sorting, going back | verified with test windows, in the bars and in Mission Control |
| Several windows closed, one of which asks a question or already shows one | verified with test windows. "Save?" of a real editor: **not verified**, so as not to touch a document |
| Bar at the bottom, left, right; hidden; as icons | verified with test windows, maximized included |
| The same on two screens of different densities | verified at 120 and 96 dpi (`tab-screens`, `sides`, `hide`) |
| Bar on the side of a full-screen application or a game | **not verified** |
| Always on top, given back at the end, after a crash too | verified with test windows |
| Application opened from `+` | verified with test programs, one that shows its only window again included. A real application, or one of the Store: **not verified** |
| Files released on the tab of a folder | moved, copied with `Ctrl`, several at once, refused question, missing folder: verified with real files and the folders of Windows, for test windows that stand for a folder (`folder-tabs`, and `folder-many` for 1,500 files copied in the background). Between two windows of the **File Explorer** of Windows 11, by a temporary scenario that is not in the series: one file moved, one copied with `Ctrl`, 39 at once, and two tabs in the same window, of which only the one on top gets the files. **A network drive, a protected folder, the right button, files that come from a browser, an archive or a mail program: not verified** |
| Stacks of tabs | made, folded, named, moved, remembered, after a crash: verified with test windows (`stacks`, `stacks-back`, `stacks-split`, `together`). Real applications in daily use: **not verified** |
| File carried over a tab | verified with a test program that carries a file as the Explorer does. The Explorer itself was tried only for the tab of a folder, above. A browser, a mail program: **not verified** |
| File carried from or to a program started as administrator | does not work, by a rule of Windows |
| Start with Windows | the value in the registry is verified, in a place of its own for tests. TabSpace really started by Windows: **not verified** |
| Shortcut `tab-keys` taken by another program | told when TabSpace starts; the other shortcuts keep working |

## Commands and inputs (0.5.2)

| Case | State |
|---|---|
| Palette, command line, shortcuts, their conflicts | verified with test windows, a real keyboard layout (that of this PC) and an injected keyboard |
| Corners, edges, gestures, applications left alone | verified with test windows and an injected mouse. By hand, with a touchpad or a wheel that spins freely: **not verified** |
| Two screens side by side | verified for the edge between them (unit tests); corners tried on the main screen only |
| Real game, film or remote desktop in full screen | **not verified**. A test window in full screen: verified, nothing starts |
| Computer locked, Ctrl+Alt+Delete, screen unplugged, sleep during a gesture | programmed, **not verified** |
| Program started as administrator in front | Windows gives neither its wheel nor its keys to TabSpace: corners, edges and gestures **not verified** there |
| `tabspace-cli` from another session or another user | refused by the code, **not verified** |
| Other tools that use corners or mouse gestures | **not verified** together |

## A single shadow

Unless it is turned off in Settings > Groups, the tabs that are not shown wait outside the screens all the time, not only during a drag.

| Point | State |
|---|---|
| Tab chosen with the bar, or window chosen from outside TabSpace; resize, maximize, minimize, detach, dissolve | verified with test windows |
| Tab closed by TabSpace, end of the Windows session | verified with test windows: back on the screen before |
| TabSpace killed; killed with its guardian | verified: the guardian brings the windows back; without it, the next start of TabSpace, or `tabspace.exe restore` |
| Waiting tab closed from the taskbar, or by its own program | **not handled**: an application that remembers its place may open outside the screens the next time |
| Tab closed by TabSpace while its application does not respond for more than a second | **not handled**: it may close outside the screens |
| Window of fixed size | verified: it keeps its size |
| Real applications, several screens | **not verified** |

## Each tab at its own size

Off by default, in Settings > Groups. The group takes the size of the tab that is shown, and keeps the corner where its tabs begin. The others wait outside the screens, with the limits above.

| Point | State |
|---|---|
| Tabs of three sizes, chosen with the bar or from outside TabSpace; one of them resized; group moved | verified with test windows |
| Maximized with a tab and given back with another; half of the screen; side by side; option turned on and off | verified with test windows: one size for all meanwhile, then each its own |
| Window of fixed size, group near a corner of the screen, bar below | verified with test windows |
| TabSpace closed and started again | verified with test windows: each tab finds its size again |
| In split view, maximized, snapped or in full screen | not used, by design: [why](LAYOUTS.md#a-size-for-each-tab) |
| Saved in a workspace | the size is written and read back; **not verified** with windows |
| Real applications, several screens | **not verified** |

## During a drag

| Point | State |
|---|---|
| Inactive windows | outside the screens, still running, neither hidden nor minimized. They were already fully covered by the active one. Sound and video during a drag: **not verified** by ear or eye. A program that watches its own position sees it change |
| Dialog box owned by an inactive window | **stays where it is** during the drag, as in 0.1.0 |
| TabSpace killed with all the processes it started | verified: the guardian is not one of them, and puts the windows back in about one second |
| TabSpace and its guardian both killed by name during a drag | the inactive windows stay outside the screens until TabSpace starts again, or `tabspace.exe restore` |
| Inactive application frozen before the drag | its window cannot be moved away: it stays where it was, visible, and joins the group again when it responds |

## Other programs

- **RustyFiles dock**: it owns a `Shell_TrayWnd` window, the one that tells Windows a desktop is already present. An
  Explorer that restarts sees it and stops at once. This conflict exists without TabSpace and was established by
  reading only. It is not fixed here: the fix belongs to RustyFiles.
  Seen on 1 January 2027 after signing in: no Explorer, hence no virtual desktops, and a group that could not go to one.
  TabSpace says so since then: verified by `mission-silent`, with a simulated absence. To get the desktop back: close the
  dock, end `explorer.exe` in the Task Manager, start it again from there, then start the dock.
- **WindowTabs and similar tools**: do not group the same window in two programs.

## The 36 pixels of the bar

| Idea | Verdict |
|---|---|
| Compact bar of 28 px | **available** in the settings |
| Bar on a side, or hidden behind a line of 6 px until the pointer comes | **available** since 0.5.1 |
| Bar on top of the title bar of the application | rejected by default: it would cover the tabs of Firefox, the menu of VS Code and the window buttons |
| Removing the title bar of the application | refused: it would mean modifying the window of another program |
