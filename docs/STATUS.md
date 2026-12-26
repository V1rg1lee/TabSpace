# Status on 26 December 2026, version 0.1.1

## In short

TabSpace can be **tried daily**, keeping the P1 items below in mind. Several remembered groups, themes, settings,
exclusions, keyboard Snap and Win+D work. A group now moves as one window. On the final build, 49 scenarios
out of 50 pass; the last one, a click on a tab while the Start menu opens, fails about once in ten runs.

The group movement is merged into `main`. The version is tagged `v0.1.1`; no release is published.

## Movement of a group

**Cause found and measured.** 0.1.0 asked every inactive window to follow at each step. Such a request is only
carried out when the application that owns the window reads its messages, so each window lagged by its own delay. With
ten windows, TabSpace also received events faster than it could handle them.

**Solution.** The inactive windows, which the active one covers entirely, leave the screen during the drag and come
back under it at the end. A thread that exists only during the drag keeps the bar with the window, even when the
application is busy. Details in [ARCHITECTURE.md](../ARCHITECTURE.md#moving-a-group), figures and rejected solutions in
[BENCHMARKS.md](BENCHMARKS.md).

**What remains**: the bar and the window belong to two programs, so nothing guarantees that both appear in the same
frame. The bar is sometimes one frame late.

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
- 0.1.1, with Firefox, VS Code and Calculator: 4 passes out of 4, 241 actions, 12 forced stops.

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
| 6 | The bar does not exist for Narrator | UI Automation to be written |
| 7 | A desktop may stay orphan if Windows answers after the 2.5 s timeout | rare; to be closed in Win+Tab |
| 8 | If the active application crashes, Windows chooses the window that gets the keyboard | intended: forcing it would separate picture and keyboard |
| 9 | F11 in Firefox | not tried in a group |
| 10 | A dialog box owned by an inactive window stays in place while the group moves | as in 0.1.0; to be studied |
| 11 | TabSpace **and** its guardian killed during a drag: inactive windows stay off screen | the next start, or `restore`, brings them back |
| 16 | Click on a tab while the Start menu opens: the menu sometimes keeps the keyboard | once in about ten runs of `shell-panel`; cause unknown |
| 15 | Tab change slower on a very busy computer (about 40 to 55 ms instead of 13) | same in 0.1.0 |

**P3: comfort**

| # | Item |
|---|---|
| 12 | No start with Windows |
| 13 | The bar disappears then reappears during the animation between desktops |
| 14 | Alt+Tab shows each window of the group |

## Tests

Raw results in `docs/results/`, one folder per version.
