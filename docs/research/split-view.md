# Split view: several tabs visible at once

Studied for 0.2.0 (decision then: no) and again for 0.5.4. **Decision of 0.5.4: go**, with the real windows moved together
by one native batch on a thread of its own ([`platform/carrier.rs`](../../src/platform/carrier.rs)). No live picture, no outline,
no capture.

## Why the first answer was no

The measurements of 0.1.1 show several windows trailing behind each other during a drag, whatever request is sent. The
inactive windows are therefore sent out of the screen, which a visible pane cannot be. That conclusion was right for the
requests tried then: sent at each mouse event and never waited for (`SWP_ASYNCWINDOWPOS`). It was wrong in general.

## What the others do

Read in their source, at these exact versions. Nothing was copied.

| Program | Version read | License | How it moves several windows |
| --- | --- | --- | --- |
| leafOfTree/WindowTabs | stable v2026.11.20, `d4f822f`; head `2526bfb` | MIT | one blocking `SetWindowPos` in flight for each window, on up to 4 worker threads, only the latest place kept (`Shared/WindowPlacementQueue.fs`) |
| komorebi | v0.1.41, `72aa4c9` | its own, not open source | `SetWindowPos`, asynchronous or not, once for each window (`windows_api.rs`, `position_window`) |
| GlazeWM | v3.10.1, `5709ad0` | GPL-3.0 | asynchronous `SetWindowPos`, a second time when the density differs (`platform_sync.rs`, `reposition_window`) |
| PowerToys FancyZones | v0.103, `8304b13` | MIT | `SetWindowPlacement`, twice (`FancyZonesLib/WindowUtils.cpp`). Places windows, does not keep them together |

WindowTabs has a real Split View since v2026.10.25-beta.1 (issue #48, discussion #51, `docs/split-view-design.md`): a binary tree of
panes, a separator of 4 px inside a grab band of 14, panes of 120 px at least, the group brought back to one tab when another
tab is clicked. Two of its findings are worth keeping: a bar owned by a window of an application shares its input queue, and
trails by 55 ms instead of 2; and the minimum size of a pane can be asked for (`WM_GETMINMAXINFO`) with a time limit.

## The prototype

`bench composition` ([source](../../src/bin/bench/composition.rs)), outside TabSpace so that only the method differs. Windows side
by side cover 1300 × 560 px (960 in the runs marked †); a place that changes every 4 ms plays the pointer for 4 s, ±250 px each
second.

**What is measured is the picture on the screen**, one row of it, 60 times per second, read through GDI: the duplication of the desktop used
by `bench movement` returns black pictures on this computer, cause unknown. A single window is measured in the same way, and gives 0 px and
14 ms: what the method itself adds. "Apart" is by how many pixels the windows together are wider or narrower than at rest.
The pointer is synthetic. Graphics load was not measured.

### Two windows moved together

Pixels apart: middle / 95 % / worst. Milliseconds behind the pointer: middle / 95 % / worst.

| Way | Test windows † | One busy 25 ms at each move | Firefox playing a video |
| --- | --- | --- | --- |
| A1. A request at each move, not waited for | 5 / 95 / 131; 14 / 19 / 29 | not run | **199 / 467 / 484; 297 / 682 / 785**, in place after 1.9 s |
| A2. One native batch (`DeferWindowPos`), waited for | 0 / 0 / 0; 17 / 20 / 22 | 0 / 0 / 0; 39 / 58 / 70 | **0 / 0 / 0; 23 / 42 / 81** |
| B1. One request at a time for each window | 0 / 5 / 7; 14 / 19 / 24 | 12 / 40 / 67; 14 / 19 / 24 | 6 / 14 / 20; 20 / 27 / 30 |
| B2. The same, waiting for each other | 0 / 0 / 7; 14 / 28 / 35 | 0 / 0 / 0; 29 / 41 / 50 | 0 / 0 / 16; 19 / 26 / 30 |
| C1. Live pictures of both in a window of ours | 2 / 2 / 2; 14 / 18 / 20 | not run | 2 / 2 / 2; 14 / 18 / 22 |
| C2. Real window, live picture of the other | 1 / 7 / 13; 14 / 18 / 26 | not run | 1 / 6 / 14; 18 / 24 / 28 |
| **Kept: A2 on its own thread, B2 when one freezes** | 0 / 0 / 0; 17 / 20 / 22 | 0 / 0 / 0; 40 / 59 / 77 | **0 / 0 / 0; 30 / 64 / 88** |

Three test windows: 0 / 0 / 0; 18 / 22 / 23 for the way that was kept.

### One window frozen for 2.5 s

| Way | The windows that answer, behind the pointer | Longest call |
| --- | --- | --- |
| A2 | 85 / 441 / 491 ms: the whole group waits | 2.4 s |
| B2 | 15 / 33 / 36 ms | 2.4 s, on the thread of the frozen window |
| Kept | 14 / 20 / 220 ms: one hesitation, when the frozen window is discovered | 0.1 ms for the caller |

The frozen window stays where it is, whatever the way: only its application can move it. All were in place when it came back.

### Separator moved, both windows resized

Space between the panes, by how many pixels it differs from 8.

| Way | Test windows | With Firefox playing a video |
| --- | --- | --- |
| A2 | 0 / 8 / 9 | 0 / 10 / 10 |
| B1 | 5 / 24 / 48 | 10 / 25 / 37 |
| B2 | 0 / 27 / 37 | 0 / 28 / 52 |
| Kept | 0 / 7 / 9 | 0 / 8 / 10 |

## Why this one

- Windows applies a batch in one picture. Nothing else keeps real windows of two programs together, and none of the programs
  above uses it for that.
- One step at a time, only the latest place kept: nothing piles up, which was the defect with Firefox.
- The cost is the slowest application: all the windows are as late as it is. That is what a single window of that application
  would do.
- Live pictures (C1) follow the pointer slightly better, but the panes would be pictures: a protected video is black, a resize
  is stretched, and a TabSpace killed at that moment leaves the real windows out of the screen until the guardian brings
  them back. With the batch, windows are never anywhere else than on the screen.

Criteria of the go/no-go: no window out of reach (the panes never leave the screen), no queue (one step in flight), recovery unchanged (the
journal holds the state from before the group), no change for groups with one visible tab (the thread does not exist for them),
final place always asked for again after a step left behind. Cancellation is not in the prototype: it is tested on the real
engine (`split-separator`, `split-move`), which was then [measured the same way](../BENCHMARKS.md#split-view-054). Two screens and mixed
densities could not be tested: a single screen was connected.

## Not kept

- Hidden panes or an outline during a drag: not needed any more.
- `SWP_NOCOPYBITS`, `WM_SETREDRAW` on the windows of others: the second one can leave a window frozen on the screen if TabSpace dies.
- Panes nested in panes: done since, in 0.6.1-alpha.5. Layouts reused by name: see [the guide](../LAYOUTS.md#not-done).
