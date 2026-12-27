# Status on 27 December 2026, version 0.5.1

## In short

TabSpace can be **tried daily**, keeping the P1 items below in mind. New: everything that is done every day with tabs, from pinned tabs to bars on the four
sides. Guide: [Tabs](TABS.md). What is missing before a public alpha: [Ready for an alpha?](READINESS.md).

**Everything below ran on the delivered optimized executable** (1,088,512 bytes, SHA-256 `a3d5ff20e45620864bf59b57515a2f15ec1de44f0a0250f2dc34178cddcacd29`), in this order:

| Check | Result |
|---|---|
| Format, Clippy, unit tests | passed, 128 tests |
| Complete series, 123 scenarios | 120 passed. The three others passed when run again on the same file |
| Endurance with Firefox, VS Code and Calculator, just opened | 3 passes out of 3, 244 actions, 9 forced stops, no window lost; one minimization had to be asked twice |
| The same three, saved, put back, dragged in Mission Control | passed |
| `mission-real` | not run: it writes pictures of real applications on the disk |
| Memory, delays, movement, WindowTabs | [Benchmarks](BENCHMARKS.md) |

The three scenarios: `drag-maximized` and `snap-bar` met a check of the bench that had become stricter than in 0.5.0; the bench was corrected, and `tabspace.exe`, built
again, was the same file to the byte. `drag-heavy` saw the bar 199 ms late, once, for a limit of 30; not seen again in 4 runs (3 to 14 ms). **Its cause is not established**: other
commands were running at that moment. Raw results: [`docs/results/0.5.1`](results/0.5.1).

0.5.0 is merged into `main` and tagged `v0.5.0`; no release is published. 0.5.1 is on `feat/tab-experience-plus`.

## Tabs (0.5.1)

| Part | State |
|---|---|
| Pinned tabs, several tabs at once, names, colors, sorting, going back | done, verified (`pinned`, `choose`, `carry`, `tab-names`, `recent`, `sort`) |
| Several windows closed, always by an ordinary request | done, verified (`close-many`) |
| Bar on the four sides, as icons, hidden | done, verified (`sides`, `hide`) |
| Always on top, given back after a crash | done, verified (`on-top`) |
| Application opened in the group, from `+` | done, verified with test programs (`open-in`) |
| File carried over a tab | done, verified with a test program (`file-drag`). The Explorer: **not verified** |
| Same things in Mission Control | done, verified (`mission-choose`) |
| Start with Windows, off until asked for | registry verified (`startup`); a real start of Windows: **not verified** |
| Stacks of tabs | put off, see the [roadmap](../ROADMAP.md) |

## Workspaces and rules (0.5.0)

- **Verified with test windows**: save, restore on one or several Spaces, missing applications (slow, silent, with a first window that does not stay), cancel, undo,
  stop in the middle, altered screens, hostile imports, rules and their limits, the window that manages them, with the mouse and the keyboard.
- **Verified with real applications**: Firefox, VS Code and Calculator, saved and put back, 0.4 and 0.8 s for the three. The same three dragged in
  Mission Control: joined, one tab sent to another Space, the group sent there and back (`mission-real-drag`).
- **Not verified**: the start of real applications, rules in daily use, Explorer windows, a real change of screens.
- Two windows of one browser cannot be told apart without reading titles, which TabSpace refuses to do. The preview says when there is a doubt.
- The order of the Spaces is not changed from Mission Control: the undocumented call was not tried on the desktops of the user.
- Full-screen Spaces: looked at again and put off, see [the study](research/fullscreen-spaces.md).

## Mission Control (0.4.0)

| Part | State |
|---|---|
| Spaces, groups, tabs and other windows on one screen, live previews | done, verified on screen (`thumbnails`, `mission-pictures`) |
| Keyboard, mouse, going to a tab of another Space | done, verified (`mission-navigate`) |
| Search in every Space | done, verified (`mission-search`) |
| Group, tab or window dragged to a Space, a new Space, a group or a window | done, verified; comes back if Windows refuses, does not answer, or if TabSpace is killed (`mission-drag-group`, `mission-drag-tab`, `mission-failures`) |
| Create, rename, remove an empty Space | done, verified, only on desktops made by the test |
| Windows and Spaces that change while it is open | done, verified (`mission-changes`) |
| Two screens, screen of the pointer or of the active window | done, verified (`mission-screens`); a screen really unplugged: **not verified** |
| Opened and closed 40 times | no leak seen (`mission-lasting`) |
| Real applications | previews of Firefox, VS Code, RustyFiles and Calculator verified: here, on another Space, minimized (`mission-real`). Dragging them there: **not verified**, `space-apps` covers their moves by command |
| Three fingers up | possible with the settings of Windows, **not verified** ([guide](GESTURES.md)) |
| Merge two groups, change the order of tabs or Spaces | not in Mission Control |
| Narrator | says the selected element only; **not verified** by ear |

**Correction.** In 0.3.0 this page said that Windows sometimes does not announce that another application took the front back,
so that the bar stayed behind it. That was wrong: Windows announces the new order (`EVENT_OBJECT_REORDER`), and TabSpace did not
listen to it. It does now (`stacking`, `stacking-silent`).

**Where tests run matters.** Started from an application installed as a package (MSIX), such as a terminal inside an editor or an
assistant, a program sees a private copy of a part of the registry. Changes of desktops are then never announced to it. The same
scenario passes from an ordinary terminal. Run the tests, and TabSpace, from an ordinary terminal.

## Spaces (0.3.0)

| Part | State |
|---|---|
| Groups on several desktops, native switch, bar of the current desktop only | done, verified (`desktops`, `gesture`) |
| Move a group to a Space, new or not, and back | done, verified; comes back entirely if it fails, if TabSpace is killed or quits in the middle (`space-move`, `space-failure`, `crash-desktops`) |
| Changes made outside TabSpace: window taken away, desktop removed, window on all desktops | done, verified (`space-taken`, `space-pinned`) |
| List of the Spaces, create, rename, switch | done, verified (`space-navigator`) |
| Remembered Spaces | done, verified after a restart of TabSpace; after a restart of Windows: simulated only (`space-saved`) |
| Tabs without the undocumented interfaces | verified: helper that crashes, hangs or dies (`helper`, `space-no-helper`) |
| Three fingers for tabs | shortcuts done and verified; the setting of Windows is yours to make, **not verified** here ([guide](GESTURES.md)) |
| Real applications moved between Spaces | verified: Firefox, VS Code, RustyFiles and Calculator in one group, three times there and back (`space-apps`); long daily use: **not verified** |
| Full-screen application in its own Space | studied and left for later, see [fullscreen-spaces.md](research/fullscreen-spaces.md) |
| Dragging a group by its bar to an edge | done, verified (`snap-bar`, `drag-edges`). It is not Windows Snap: no corners, no layouts, no assistant |

**During the tests, one of them renamed the only desktop of the owner of this PC**: the pointer, resting where the list
opened, changed the selection. The name was put back. The defect is fixed in the product (rule 17 of the architecture); the
bench now reads the field before typing, and gives every desktop its name back at the end.

## Tabs and groups (0.2.0)

| Part | State |
|---|---|
| Move a tab to another group, detach, new group, merge, name, full bar, preview, restore a dissolved group | done, one scenario each at least (`run-tests.ps1 tabs`) |
| Same with real applications | verified by command and a few drags (`shuffle` on Firefox and VS Code), 6 forced stops; long daily use: **not verified** |
| Application closed, or TabSpace killed, while a tab is carried or just after | verified: no window lost, all come back |
| Split view | not started, see [split-view.md](research/split-view.md) |
| Grouping by rules | not started; an application that comes back still finds its remembered group |
| Alt+Tab, taskbar, Task View | unchanged: they show every window. Removing the buttons of windows that belong to other programs would leave them missing after a crash |

## Movement of a group

**Trailing windows (0.1.1).** The inactive windows, which the active one covers entirely, leave the screen during the
drag and come back under it at the end.

**Busy applications (0.1.2).** Three problems reported with Firefox playing a video:

| Problem | Cause | State |
|---|---|---|
| The window trails far behind the mouse, then Firefox stops responding | dragging by the bar sent up to 250 requests per second; Firefox digests about 20 | **fixed**: one request at a time. From about 260 ms to 47-80 ms; Firefox alone takes 29-40 ms |
| Another window of the group shows and follows the mouse while the active one is frozen | at the release, the other windows were placed at the mouse, not where the frozen window was | **fixed** and tested with a frozen test window |
| Dark areas while stretching fast | Firefox draws late; its undrawn part is transparent. Same without TabSpace | **not fixable here**. The bar, which was late too, now follows better an ordinary window |

Details in [ARCHITECTURE.md](../ARCHITECTURE.md#moving-a-group), figures and rejected solutions in
[BENCHMARKS.md](BENCHMARKS.md#busy-applications-012).

**What remains**: by the bar, the window is still 10 to 50 ms later than when Firefox is dragged by its own title bar.
The bar and the window belong to two programs, so the bar is sometimes one frame late.

## Windows that disappeared: what is known

On 25 December, one Calculator window and two RustyFiles windows, opened for the tests, disappeared. **The cause is
not found. The problem is not declared solved.**

Established:

- The log of RustyFiles and those of Windows say nothing about these closings.
- Calculator disappeared between the forced stop of Explorer and the next test, its program still running. This is
  compatible with a window that died with Explorer, without proving it.
- The screens were disconnected at 23:05, probably by going to sleep. This explains the change of resolution seen
  that evening, not the disappearances.
- The prototype closed a window as soon as the close button of a tab was pressed, without a trace, and on a middle
  click started elsewhere. This is a **possible** cause, not demonstrated. Both defects are fixed and tested.

Each departure is now written in `state\diagnostic.log` with its reason and the origin of any request to close.

**Endurance with real applications**, opened for the test:

- 0.1.0, with Firefox, VS Code, RustyFiles and Calculator: 9 passes completed, 703 actions, 27 forced stops;
- 0.1.1, with Firefox, VS Code and Calculator: 4 passes out of 4, 241 actions, 12 forced stops;
- 0.1.2, with two Firefox windows, one playing a video, and VS Code: 4 passes out of 4, 305 actions, 12 forced stops.

No window lost. The disappearance was therefore not reproduced, which does not prove that it will not come back.

## Incomplete minimization

**Cause found.** A slow application carries out our requests late. TabSpace took their effect for an action of the user:
the group minimized and returned in a loop, or a window stayed on screen. Reproduced by the `minimize-storm` scenario
with a test window slow on purpose, then fixed.

**The case left open in 0.1.0 is very probably a defect of the test.** Over ten endurance passes of 0.1.0, one
minimization stayed incomplete. On a busier computer it happened in four passes out of six with 0.1.1, and in three out
of three with 0.1.0. Each time, the bench asked to minimize a window that was not back on screen yet: Windows ignores
such a request, and the group then finished coming back, as it should. A user cannot do that. The bench now waits until
the group is back, and fails if it does not come back.

**A close defect was found on the way and fixed**: TabSpace minimized again, for a moment, a window brought back about a
quarter of a second after a minimization, because Windows had not announced its return yet. It happened in 4 to 8
returns out of 24 in the `quick-return` scenario, in 0.1.0 too, and no longer happens. With real
applications, TabSpace now repeats 4 minimizations in four endurance passes, instead of 38. This very probably explains
one failure of the `minimize` scenario, seen once in about 130 runs just before the correction.

**Another cause, found by the endurance of 0.4.0 and fixed.** With applications opened a moment before, the group minimized
again right after its return, at every run. Between the click that minimizes and the announcement of Windows, TabSpace checked
the group and called the window back. The defect was in 0.3.0 too; the new hook of 0.4.0 made it frequent. The scenario
`minimize-unannounced` failed with both versions. It may also explain item 4 below, which is not proven.

## Items to handle, by priority

**P1: to settle before daily use without reservation**

| # | Item | State |
|---|---|---|
| 1 | Unexplained disappearance of windows | instrumented, to be watched in real use |
| 2 | Real restart of Windows with remembered groups | not tried |
| 3 | Application run as administrator | refusal programmed, not tried |
| 4 | One incomplete minimization in ten passes | very probably a defect of the test, corrected, see above |

**P2: annoying, workaround possible**

| # | Item | State |
|---|---|---|
| 5 | The Snap assistant offers the other tabs of the group | Escape closes it; no documented solution |
| 6 | Narrator reads the bar as one text, not each tab | UI Automation to be written |
| 7 | A desktop may stay orphan if Windows answers after the 2.5 s timeout | rare; to be closed in Win+Tab |
| 21 | A group leaves 0.2 to 0.8 s after the choice of a Space | time of the helper process and of slow applications; not hidden by an animation |
| 22 | Movement of a group on screen not measured for 0.3.0 and 0.4.0 | Windows refused the capture for 0.3.0; not done again since |
| 24 | An edge shared by two screens does not dock a group dragged by its bar | by design; Windows does it for a lone window |
| 8 | If the active application crashes, Windows chooses the window that gets the keyboard | intended: forcing it would separate picture and keyboard |
| 9 | F11 in Firefox | not tried in a group |
| 10 | A dialog box owned by an inactive window stays in place while the group moves | as in 0.1.0; to be studied |
| 25 | Real applications started by a workspace or from `+`, one of the Store included | verified with test programs only |
| 27 | Screens of different densities | both screens here have 96 dpi; tried with altered files and a window that ignores density |
| 29 | A file carried from the Explorer over a tab; a real start with Windows | verified with test programs only |
| 11 | TabSpace **and** its guardian both killed by name during a drag: inactive windows stay off screen | the next start, or `restore`, brings them back. Ending TabSpace with its processes no longer does this |
| 17 | An inactive application already frozen when a drag starts cannot be moved away | it stays visible where it was, and joins the group when it responds |
| 18 | Stretching Firefox fast shows empty areas for a moment | comes from Firefox, same without TabSpace |
| 16 | Click on a tab less than 100 ms after the Start menu starts to open: the menu may take the click, or keep the keyboard | explained: Windows refuses the keyboard, or gives the click to the menu, during that animation. From 100 ms on, the click works, with a moving or a resting pointer (`shell-panel`, `shell-panel-still`) |
| 15 | Tab change slower on a very busy computer (about 40 to 55 ms instead of 13) | same in 0.1.0 |
| 19 | Merging hides the mark: the dragged group covers the bar it is dropped on | the card says after which tab it goes |
| 20 | The name of a dissolved group is forgotten when TabSpace stops | the restore command only covers the last one |

**P3: comfort**

| # | Item |
|---|---|
| 13 | The bar disappears then reappears during the animation between desktops |
| 14 | Alt+Tab shows each window of the group |

## Tests

Raw results in `docs/results/`, one folder per version.
