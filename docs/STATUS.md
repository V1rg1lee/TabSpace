# Status on 27 December 2026, version 0.3.0

## In short

TabSpace can be **tried daily**, keeping the P1 items below in mind. Groups now live on the virtual desktops of Windows, move
from one to another, and find their place again. On the final build, 80 scenarios
out of 81 pass. The other one, `stacking`, passes alone and fails in the series, with 0.2.0 too: item 23 below. Endurance,
random tab moves and transfers between Spaces on real applications lost no window.

`keyboard` and `upgrade` were **not run** for 0.3.0: they need the TabSpace in daily use to be closed. Shortcuts are covered,
with other keys, by `tab-shortcuts`.

0.3.0 is on the branch `feat/spaces-and-gestures`, not merged. 0.2.0 is in `main`, tagged `v0.2.0`. No release is published.

**0.1.2 crashes when a group is maximized by dragging it to the top of the screen.** Found while writing a scenario for
0.2.0, where it is fixed (`snap-mouse`). The guardian puts the windows back. Until 0.2.0 is used, maximize a group with the
button of the window or `Win+↑`.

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
| 22 | Movement of a group on screen not measured for 0.3.0 | Windows refused the capture that day, also with 0.2.0; to be done again |
| 23 | The bar may stay behind another application, until the next change of window | Windows did not announce two changes of foreground, nor any change of keyboard focus, to two programs that listened. Seen when another application takes the foreground back while windows open. Same in 0.2.0. Without any announcement, only a permanent watch would see it |
| 8 | If the active application crashes, Windows chooses the window that gets the keyboard | intended: forcing it would separate picture and keyboard |
| 9 | F11 in Firefox | not tried in a group |
| 10 | A dialog box owned by an inactive window stays in place while the group moves | as in 0.1.0; to be studied |
| 11 | TabSpace **and** its guardian both killed by name during a drag: inactive windows stay off screen | the next start, or `restore`, brings them back. Ending TabSpace with its processes no longer does this |
| 17 | An inactive application already frozen when a drag starts cannot be moved away | it stays visible where it was, and joins the group when it responds |
| 18 | Stretching Firefox fast shows empty areas for a moment | comes from Firefox, same without TabSpace |
| 16 | Click on a tab while the Start menu opens: the menu sometimes keeps the keyboard | once in about ten runs of `shell-panel`; not seen in the only full run of 0.1.2, which proves nothing; cause unknown |
| 15 | Tab change slower on a very busy computer (about 40 to 55 ms instead of 13) | same in 0.1.0 |
| 19 | Merging hides the mark: the dragged group covers the bar it is dropped on | the card says after which tab it goes |
| 20 | The name of a dissolved group is forgotten when TabSpace stops | the restore command only covers the last one |

**P3: comfort**

| # | Item |
|---|---|
| 12 | No start with Windows |
| 13 | The bar disappears then reappears during the animation between desktops |
| 14 | Alt+Tab shows each window of the group |

## Tests

Raw results in `docs/results/`, one folder per version.
