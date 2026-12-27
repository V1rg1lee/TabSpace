# Split view: two tabs side by side

Studied for 0.2.0. **Decision: not in 0.2.0.** No code was written; this page gives the reasons and a starting point.

## What it would be

One group, two applications side by side under one bar, a divider to change the ratio. Two independent windows: no
reparenting, no injection.

## Why it waits

**It would undo the smooth movement of a group.** Another program can only be asked to move its window, and it does so
when it reads its messages. The measurements of 0.1.1 ([BENCHMARKS.md](../BENCHMARKS.md#movement-of-a-group)) show that no
request keeps several of them together during a drag. The solution in place sends the inactive windows out of the screen:
only one window is left to follow. In a split view, both must stay visible, so the second one would trail again, exactly
the defect that 0.1.1 removed.

**The model has one active window per group.** Frame, maximized state, minimization, parking, recovery after a frozen
application, order of the windows: about twenty places in `app/placement` and `app/mod` rely on it. A second visible
window touches all the code that must never lose a window.

**Windows already does the static part.** A group snaps to one half of the screen like a single window (`snap`,
`snap-mouse`), so two groups can stand side by side, each with its own bar. Whether Windows then resizes both by the border
between them was not tried.

## Starting point

1. During a drag, hide the second pane behind a still picture or an empty frame owned by TabSpace, moved with the bar.
   To be measured first: it decides whether the rest is worth writing.
2. A `Group` has one or two panes; each pane has its own active tab, and the frame of the group is cut by a ratio.
3. Minimum sizes: the divider stops at the largest of both; below that, the group goes back to a single pane.
4. The journal does not change: it holds the state from before the group.
5. Back to a single pane as soon as one of the two applications closes, freezes or refuses its size.
