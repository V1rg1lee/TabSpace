# Benchmarks

Windows 11 Home build 26300, 26 December 2026 to 2 January 2027. Each section is about the version in its title, **and only that one**. Raw output in [`results/0.5.4/`](results/0.5.4/), [`results/0.5.3/`](results/0.5.3/), [`results/0.5.2/`](results/0.5.2/), [`results/0.5.1/`](results/0.5.1/), [`results/0.5.0/`](results/0.5.0/), [`results/0.4.0/`](results/0.4.0/), [`results/0.1.2/`](results/0.1.2/),
[`results/0.1.1/`](results/0.1.1/) and [`results/0.1.0/`](results/0.1.0/). One computer, one day: a difference of a few milliseconds proves nothing.

Contents: [security and performance work](#security-and-performance-work-061-alpha5), [appearance and windows, 0.6.1-alpha.3](#appearance-and-windows-061-alpha3), [split view, 0.5.4](#split-view-054), [integration, 0.5.3](#integration-with-windows-053), [commands and inputs, 0.5.2](#commands-and-inputs-052), [busy applications, 0.1.2](#busy-applications-012), [movement of a group, 0.1.1](#movement-of-a-group), [method](#method), [solutions compared](#solutions-compared),
[general comparison](#general-comparison), [run the benchmarks again](#run-the-benchmarks-again).

## Security and performance work (0.6.1-alpha.5)

2 January 2027, one computer, **one screen**. The same bench ran in turn the program before this work (`e058dc5`) and after it, twice each.
[Raw figures](results/hardening/).

| | Before | After |
|---|---|---|
| Drawings of the bar of a minimized group, for 120 titles that change | 120 | **0** |
| One title that changes, group minimized | 6.6, 6.7 million cycles | **0.7, 0.8 million** |
| One title that changes, bar on the screen | 6.6, 6.5 million cycles | 6.6, 6.7 million |
| 50 windows grouped | 295, 281 ms | 232, 231 ms |
| 25 windows grouped | 161, 173 ms | 137, 147 ms |
| 3 windows grouped | 94, 95 ms | 82, 84 ms |
| Processor at rest, 1 or 4 groups | 0 ms in 15 s | 0 ms in 15 s |
| Private memory, 1 group, 4 groups | 7.0 MB, 7.6 MB | 6.9 MB, 7.6 to 7.7 MB |
| Working set, 1 group, 4 groups | 31.9 MB, 33.2 MB | 31.9 to 32.0 MB, 33.3 to 33.4 MB |
| Threads, handles | 11, 296 | 11, 297 |
| Objects of drawing, of windows | 44, 9 | 44, 9 |
| Start, 1 group | 120, 94 ms | 105, 113 ms |
| Start, 4 groups | 166, 183 ms | 176, 165 ms |
| Click to active window, median | 8.0, 7.9 ms | 8.0, 7.9 ms |
| Click to displayed pixels, median | 62.3, 62.2 ms | 62.1, 62.1 ms |
| Resize, pointer to edge, median | 20.6, 20.9, 21.2 ms | 20.7, 20.7, 21.2 ms |
| Mission Control from the key: 10, 25, 50 windows, median | 37, 49, 52 ms, then 39, 53, 39 ms | 38, 48, 59 ms (one pass) |
| 20 windows of 5 groups put back | 317 to 354 ms | 313 to 370 ms |
| 120 groups formed, changed and dissolved: memory | +0.07, +0.09 MB | +0.21, +0.10 MB |
| The same: handles, objects, threads | +0 to 2, 0, 0 | +0 to 2, 0, 0 |

- **Rest, clicks, start and movement did not change**: differences between two passes are as large as those between the two programs.
- A change of settings or of groups now waits for the disk before the old file is replaced. Cost measured apart: 1 to 1.5 ms, 12 ms at most.
  The 140 turns of `groups-lasting` took 32.8 and 33.6 s before, 35.7 and 35.8 s after. This is the price of a file that survives a power cut.
- Processor times come in steps of 16 ms. The cost of one title is given in cycles for this reason.
- **Movement of a group on the screen: no measure.** The capture of Windows gave only black frames, before and after. Positions read from
  Windows gave a bar late by 0.9 and 1.1 ms before, 1.0 and 1.2 ms after.
- Two measures had been wrong since a single shadow became the default: `resize` always failed, and `mission-measure` clicked a window outside the screen. Both are corrected.

## Appearance and windows (0.6.1-alpha.3)

31 December 2026, Windows 11, one computer, optimized build of `9ca21b3`, one group of three test windows. Median of three runs of `compare`:

| | |
|---|---|
| Private memory, working set | 7.0 MB, 31.8 MB |
| Processor at rest | 0 ms in 15 s |
| Start | 108 ms |
| Click to active window | 10.2 ms |
| Click to displayed pixels | 63.8 ms |
| Processor for each change of tab | 7.5 ms |
| Delay of the bar in a movement | 1.2 ms |

Other scenarios:

- Latency: 8.5 ms for an activation, median.
- Resize: 24.2 ms from the pointer to the edge, median. No black frame, aligned 10 ms after the release.
- Movement by the bar of TabSpace: 18.2 ms median, 22.2 ms at the 95th percentile. No window seen behind the others in 261 frames, aligned after 10 ms, 7.1 MB of private memory.
- Split view: 18 ms in a movement, median. No gap seen in the tested frames, 5.7 MB of private memory at rest.
- Movement by the title bar of Windows: **no measure**. The capture of the screen (DXGI) gave only "the screen stays black". This says nothing about the application.

The display after a click took 47.5 to 48.3 ms in 0.6.1-alpha.1. The present figure is higher. It was not compared with 0.6.1-alpha.2 under the same conditions, so the part of the program in it is not known.

## Languages (0.6.1-alpha.1)

28 December 2026, delivered executables of this version and of 0.6.0 in turn, two passes each, same computer and screens as below. [Raw figures](results/0.6.1-alpha.1/measures.txt).

| One group of 3 windows | 0.6.0 | 0.6.1-alpha.1 |
|---|---|---|
| Private memory at rest | 6.7 and 6.8 MB | 7.0 and 7.0 MB |
| Working set at rest | 31.3 and 31.4 MB | 31.7 and 31.8 MB |
| Processor at rest, 15 s | 0 ms | 0 ms |
| Click to pixels, median | 49.5 and 48.1 ms | 47.5 and 48.3 ms |
| Bar behind its window, median | 1.9 and 1.8 ms | 1.5 and 1.8 ms |

The private memory belongs to TabSpace alone; the working set also counts what it shares with other programs. The executable grew from 1.72 to 1.97 MB: the texts, and the C runtime
that it no longer asks from Windows.

## Spaces of the screens (0.6.0)

28 December 2026, delivered executables, screens of 1920×1080 at 120 dpi and 1280×1024 at 96 dpi, windows of the bench. [Raw figures](results/0.6.0/measures.txt). The computer was in
ordinary use, with a browser and an editor open: small differences mean nothing.

**A change of Space** (`local-measure`, `local-cost`): from the start of the order, a whole program to launch included, to the pixels on the screen: the window that comes is
seen and the one that leaves is not. Median and worst of 20 changes, then of 10.

| Windows, half of them in each Space | Median | Worst |
|---|---|---|
| 2 | 76 ms | 126 ms |
| 10 | 86 ms | 110 ms |
| 26 | 133 ms | 181 ms |
| 50 | 224 ms | 280 ms |
| 6, each needs 25 ms for a move | 95 ms | 107 ms |
| 6, and a frozen window beside them | 54 ms | 79 ms |

By a shortcut, without the program to launch, the simulated machine in full screen took 28 ms, 38 at worst (quick build). A window sent to the other screen is there after 30 ms, 36 at worst.

**What the option costs**, 10 windows, one group, two Spaces on each screen:

| | Off | On |
|---|---|---|
| Private memory, guardian included | 7.1 MB | 7.2 MB |
| Working set | 34.7 MB | 34.8 MB |
| Processor at rest, 20 s | 0 ms | 0 ms |
| Mission Control, median / worst of 8 | 80 / 173 ms | 59 / 80 ms |
| Processor for one change | - | 5.0 ms |

At most one request of movement waits in an application: a rule of the code, not a figure of these runs. **Not measured**: the load of the graphics card; the time of the restoration of a
workspace with these Spaces; three screens.

### Against 0.5.4, option off

In turn, on the same day. `bench compare` with one group: five runs of each, medians below, extremes between brackets. The others: one or two runs.

| | 0.6.0 | 0.5.4 |
|---|---|---|
| Private memory, one group / three | 6.8 and 6.7 / 7.3 MB | 6.7 and 6.7 / 7.3 MB |
| Processor at rest, 15 s | 0 / 0 ms | 0 / 0 ms |
| Click to active window | 6.8 ms (6.8 to 6.9) | 7.2 ms (6.8 to 7.6) |
| Click to displayed pixels | 46.9 ms (38.8 to 49.1) | 45.0 ms (36.4 to 47.8) |
| Processor per change of tab | 9.4 ms (6.4 to 11.9) | 8.8 ms (6.7 to 9.7) |
| Bar behind the window during a move, median | 1.1 / 1.4 ms | 1.1 / 1.6 ms |
| Mission Control with 10, 25, 50 windows, median | 39, 45, 37 / 33, 45, 50 ms | 45, 48, 54 / 33, 45, 50 ms |
| Split view by the bar, 2 tabs: width wrong, middle / worst | 0 / 0 px | 0 / 0 px |

**No difference is established between 0.6.0 and 0.5.4**: the runs of one version differ more between themselves than the two versions do.

## Split view (0.5.4)

28 December 2026, build `0003327`, one correction before the delivered one, one screen, 1920×1080 at 120 dpi. `bench split-measure`: the group is held and swept from left to right, 220 px each way,
once per second, for four seconds. One row of the **screen** is read at each frame. *Apart* is the difference between the width
of the group on the screen and its real width: 0 means that every window moved in the same frame.
Middle / 95 % / worst. The pointer is synthetic, and the figures include the time to read the screen.

| By the bar | Apart | Behind the pointer |
|---|---|---|
| Ordinary group, 4 runs | 0 / 0 / 0 px | 17 / 21 / 26 ms, the slowest |
| 2 tabs | 0 / 0 / 0 px | 18 / 21 / 26 and 18 / 22 / 35 ms |
| 2 tabs, one window needs 25 ms for each step | 0 / 0 / 0 px | 36 / 52 / 71 ms |
| 4 tabs | 0 / 0 / 0 px | 18 / 24 / 37 ms |
| A test window and a Firefox playing a video | 0 / 0 / 0 px | 18 / 22 / 25 ms |
| Firefox, VS Code and Calculator, 3 runs | 0 / 0 / 0 px | 19 / 25 / 39 ms, the slowest |

| | |
|---|---|
| By a separator, 2 tabs | outer borders never move; no hole between the panes; 17 / 31 / 42 ms between frames at worst |
| By a separator, 4 tabs | the background shows between two panes in 28 frames of 228 |
| At rest, 2, 3 or 4 visible tabs | 0 to 16 ms of processor in 4 s, 5.4 to 5.6 MB, as with one |
| While moving, 2 tabs | about 500 ms of processor in 4 s, against 340 to 580 for one |
| In place after the release | 18 to 31 ms |

A slow application slows the whole group down. That is the price of the same frame.

### Up to eight panes (0.6.1-alpha.5)

1 January 2027, optimized build `8de35557`, same screen, same command, one run for each count. Eight panes are four columns, each cut in two.

| | 1 visible tab | 2 | 4 | 8 |
|---|---|---|---|---|
| By the bar: width wrong | 0 px | 0 px | 0 px | 0 px |
| By the bar: behind the pointer | 17 / 21 / 23 ms | 18 / 21 / 22 | 18 / 20 / 24 | 18 / 29 / 36 |
| By a separator: frames where the background shows | | 0 of 234 | 30 of 230 | **76 of 240** |
| Processor while moving, in 4 s | 469 to 688 ms | 531 ms | 484 ms | 609 ms |
| Processor at rest, in 4 s | 0 ms | 0 ms | 0 ms | 0 ms |
| Private memory | 5.6 to 5.7 MB | 5.6 MB | 5.7 MB | 5.9 MB |

Moving the group stays exact with eight windows. Dragging a separator does not: each application draws its new size when it can, and the more there are, the more often one is late.

### Against WindowTabs

`bench compare-split`: stable version 2026.11.20, same two test windows, same gesture to make the split view (a tab held on the right), one
product at a time, order 0.5.4, WindowTabs, WindowTabs, 0.5.4.

| | TabSpace 0.5.4 | WindowTabs |
|---|---|---|
| **Title bar of a pane**: apart, 95 % | 22 / 22 px | **14 / 14 px** |
| Frames with a gap between the panes, of 241 | 33 / 27 | **6 / 9** |
| Behind the pointer, middle | 20 / 19 ms | 18 / 18 ms |
| Separator: outer borders | 0 px | 2 px, constant: its panes touch |
| Processor during the 4 s, title bar | 672 / 562 ms | 1609 / 1844 ms |
| Private memory | 5.6 MB | 43 MB |
| Bar of the group in split view | 0 px apart | not measured: another gesture |

**By the title bar of a pane, WindowTabs does better.** In both, the application moves its own window and the others follow. The time is spent in Windows
and in the second application (2.6 ms for a step, against 0.8 ms to see the move). Reading the place four times as often changed nothing measurable;
not asking again for a size that does not change helped a little, and was kept.

### Ordinary groups

| `bench compare`, two runs each | 0.5.4 | 0.5.3 | WindowTabs |
|---|---|---|---|
| Private memory | 6.7 / 6.8 MB | 6.7 / 6.7 MB | 39.1 / 39.4 MB |
| Processor at rest, over 15 s | 0 / 0 ms | 0 / 0 ms | 16 / 16 ms |
| Click to active window, median | 9.5 / 9.0 ms | 8.3 / 9.3 ms | 25.7 / 26.0 ms |
| Click to displayed pixels, median | 45.7 / 45.7 ms | 45.7 / 45.6 ms | 177 / 175 ms |
| Processor per change of tab | 5.8 / 6.1 ms | 5.6 / 5.5 ms | 46.1 / 49.5 ms |
| Bar behind the window during a move, median | 1.6 / 1.4 ms | 1.6 / 1.5 ms | see [read with care](#windowtabs-read-with-care) |

**No difference is established between 0.5.4 and 0.5.3.**

**Not measured**: the load of the graphics card; two screens; `bench movement`, whose capture gives black pictures on this computer.

## Integration with Windows (0.5.3)

28 December 2026, delivered executables, main screen at 120 dpi, one group of three test windows. In the order of the runs: 0.5.3, 0.5.2, WindowTabs, WindowTabs, 0.5.2, 0.5.3.

| `bench compare` | 0.5.3 | 0.5.2 | WindowTabs |
|---|---|---|---|
| Private memory | 6.9 / 6.7 MB | 6.8 / 6.8 MB | 39.4 / 39.7 MB |
| Processor at rest, over 15 s | 0 / 0 ms | 0 / 0 ms | 47 / 0 ms |
| Click to active window, median | 7.3 / 7.7 ms | 7.4 / 6.9 ms | 56.4 / 52.6 ms |
| Click to displayed pixels, median | 37.5 / 36.6 ms | 36.4 / 47.9 ms | 154.9 / 156.1 ms |
| Processor per change of tab | 10.5 / 9.8 ms | 7.7 / 10.3 ms | 58.0 / 57.8 ms |
| Bar behind the window during a move, median | 1.5 / 1.5 ms | 1.3 / 1.5 ms | see [read with care](#windowtabs-read-with-care) |
| Three groups: private memory, at rest | 7.2 MB, 0 ms | 7.4 MB, 0 ms | not measured |

**No difference is established between 0.5.3 and 0.5.2.** WindowTabs does more things, and its .NET runtime counts in its memory.

| | |
|---|---|
| Switcher, from the shortcut to its window, 40 times | median 38 ms, slowest 68 ms |
| After 40 openings | no drawing object or window left, 0.2 MB more; 0 ms of processor in 8 s closed |
| Alt+Tab, from the keys to the switcher | 99 ms, 70 of them waited on purpose: a short press shows nothing |
| Taskbar button of a group, at rest for 5 s | 0 ms of processor |
| New name shown by three windows, start of the program included | median 39 ms |
| Palette, `tabspace-cli` | median 27 ms, 32 ms |

What the options cost, quick build, two rounds of off, on, off:

| | Off | Alt+Tab and taskbar on |
|---|---|---|
| Processor at rest, over 10 s | 0 ms | 0 ms |
| Private memory | 5.3 MB | 5.3 and 5.4 MB |
| A letter typed reaches its application, median | 1.2 to 2.0 ms | 1.7 ms |

**Not measured**: the movement as the screen shows it, and a busy Firefox with a video. The capture of Windows gave only black pictures that day, with 0.5.2 and WindowTabs too.

## Commands and inputs (0.5.2)

27 December 2026, delivered optimized executables, main screen at 120 dpi. Raw results: `docs/results/0.5.2`. **The screens changed since the figures of 0.5.1 below**, so 0.5.1 was measured again.

| `bench compare`, in the order of the runs | 0.5.2 | 0.5.1 | 0.5.1 | 0.5.2 |
|---|---|---|---|---|
| Private memory | 6.7 MB | 6.7 MB | 6.8 MB | 6.8 MB |
| Working set | 31.2 MB | 31.1 MB | 31.2 MB | 31.2 MB |
| Processor at rest, over 15 s | 0 ms | 0 ms | 16 ms | 0 ms |
| Click to active window, median | 7.2 ms | 7.4 ms | 11.7 ms | 10.7 ms |
| Click to displayed pixels, median | 43.8 ms | 42.7 ms | 45.4 ms | 60.9 ms |
| Processor per change of tab | 8.8 ms | 11.2 ms | 8.9 ms | 13.9 ms |
| Bar behind the window during a move, median | 1.6 ms | 1.3 ms | 1.2 ms | 1.8 ms |

**No difference is established**: two runs of the same version differ as much as the two versions.

| | |
|---|---|
| Palette, from the shortcut to the list, 40 times | median 39 ms, slowest 64 ms |
| Palette, one more letter | median 10 ms, slowest 23 ms |
| After 40 openings | no drawing object, window or memory left; 0 ms of processor in 8 s closed |
| `tabspace-cli`, its own start included, 30 times | median 38 ms, slowest 63 ms |
| From a corner to the tab in front (quick build) | 437 ms, 350 of which are the rest that was asked for |
| 31 shortcuts registered, then given back | 59 ms and 45 ms, once at the start |

| Left alone for 8 s | Processor | Looks at the pointer |
|---|---|---|
| Everything off | 0 ms | none |
| Corners; corners and edges; gestures too | 0 ms | 4 each second |
| The same, the pointer in movement all the time | 31 ms | 10 each second |

Processor times come in steps of about 16 ms: "0 ms" means less than one step. Not measured for 0.5.2: movement seen on the screen, large groups, WindowTabs.

## Tabs (0.5.1)

27 December 2026, delivered optimized executables of both versions, one at a time, in balanced order. Raw results: `docs/results/0.5.1`.

| `bench compare`, median of each run | 0.5.0, six runs | 0.5.1, six runs |
|---|---|---|
| Private memory | 5.8 to 5.9 MB | **6.4 MB** |
| Working set, two runs | 26.7 and 26.8 MB | **30.7 and 30.8 MB** |
| Processor at rest, over 15 s, two runs | 0 ms | 0 ms |
| Click to active window | 16.4 to 17.8 ms | 16.5 to 17.6 ms |
| Click to displayed pixels | 46.0 to 62.7 ms | 46.1 to 63.0 ms |
| Processor per change of tab, average | 11.2 ms (8.8 to 16.1) | 11.3 ms (7.7 to 13.9) |
| Bar behind the window during a move | 1.3 to 2.1 ms | 1.3 to 2.4 ms |

**0.5.1 keeps 0.5 MB more, and 4 MB more of working set. No other difference is established.** The likely reason is the part of Windows that hears files carried over
the bars (OLE); it was not measured apart.

| One group (`bench tabs-measure`, second of two runs) | 3 windows | 10 | 25 | 50 |
|---|---|---|---|---|
| Formed by command | 271 ms | 345 ms | 736 ms | 851 ms |
| Click to active window, median | 14.5 ms | 14.8 ms | 17.5 ms | 16.5 ms |
| Half of the tabs pinned | 79 ms | 96 ms | 172 ms | 152 ms |
| Bar taken to the left, every window at its new size | 66 ms | 110 ms | 312 ms | 436 ms |
| Half of the tabs to a new group, and back | | 86 and 93 ms | 182 and 140 ms | 251 and 132 ms |
| Private memory | 4.9 MB | 5.0 MB | 5.2 MB | 5.8 MB |
| Processor at rest | 0 ms | 0 ms | 0 ms | 0 ms |

Mission Control with 50 windows: 15.3 MB open, 148 ms of processor for one opening, 0 ms left open. 20 windows put back in 0.6 to 0.8 s.

Movement on screen, delay of the picture behind the pointer (median, one figure per run):

| | 0.5.0 | 0.5.1 |
|---|---|---|
| Test windows, by the title bar | 18.6 ms | 18.8 ms (one window alone: 20.8 ms) |
| Test windows, by the bar | 15.9 ms | 17.0 ms |
| Firefox with a 1080p video, by the bar | 35.9, 31.9 ms | 28.0, 34.4 ms |
| Firefox with a 1080p video, by the title bar | 34.9, 40.4, 28.8 ms | 44.4, 28.3, 26.0 ms |

Something trailed behind in 0 to 3 % of the frames, with either version. Not measured: a hidden bar apart, and a drag with a bar on the side.

### WindowTabs

WindowTabs 2026.11.20, the current stable version, official executable, limited to the test windows, same settings as [below](#windowtabs-read-with-care). Two runs, one group of three windows.

| | TabSpace 0.5.1 | WindowTabs |
|---|---|---|
| Private memory | 6.4 MB | 40.4 and 40.6 MB |
| Working set | 30.7 and 30.8 MB | 68.3 and 68.4 MB |
| Processor at rest, over 15 s | 0 ms | 16 and 62 ms |
| Click to active window, median | 16.5 to 17.6 ms | 47.4 and 55.2 ms |
| Click to displayed pixels, median | 46.1 to 63.0 ms | 171.7 and 177.1 ms |
| Processor per change of tab | 7.7 to 13.9 ms | 60.3 and 62.0 ms |
| Start until the bar shows | 98 and 332 ms | 3.3 s, a delay on purpose is not excluded |

These are not equivalent products: WindowTabs does more, and its .NET runtime counts in its memory.

**No conclusion about movement.** Something trailed behind WindowTabs in 30 to 33 % of the frames, three runs out of three, while the measures of 0.1.1 showed nothing. We do not
know why, so this may come from the bench. The move and resize figures of `bench compare` for WindowTabs reached the limit of the bench, and say nothing either.
Large groups and a busy browser were not compared.

## Workspaces and rules (0.5.0)

`bench workspace-measure`, 27 December 2026, test windows only. **0.5.0 was measured in a quick build** (`opt-level = 1`, no link-time optimization), while 0.4.0 was
the optimized executable: the times and the processor of 0.5.0 below are therefore not those of the version delivered, which should not be slower.

| | 0 rules | 20 rules |
|---|---|---|
| Private memory | 1.9 MB | 1.9 MB |
| Processor in 6 s at rest | 0 ms | 0 ms |
| Processor for each new window | 0 to 1.3 ms | 2.6 ms |

| 20 windows in 5 groups | |
|---|---|
| Save | 275 and 341 ms, seen from another program |
| Put back, windows already open and scattered | 1.1 to 1.5 s, six restorations |
| Processor for one restoration | 745 and 823 ms |
| Memory before and after three restorations | 5.1 and 5.2 MB |
| Window of the workspaces, opened 20 times | 24 ms of processor each time, no memory kept, then 0 ms in 6 s |

A window joins its group about 0.46 s after it opens: 0.35 s are waited on purpose, so that it is complete.

### Same measures as before

0.4.0 and 0.5.0 on the same evening. **The computer was busier than for 0.4.0**: a web page of the user kept two thirds of a core. The absolute times are
therefore not comparable with those below, only the two versions with each other. A first series, always 0.4.0 then 0.5.0, showed more processor for 0.5.0 each time: the
times simply grew from run to run. The balanced order below removes this trap.

| `bench compare`, in the order of the runs | 0.5.0 | 0.4.0 | 0.4.0 | 0.5.0 |
|---|---|---|---|---|
| Private memory | 5.8 MB | 5.5 MB | 5.5 MB | 5.8 MB |
| Processor at rest, over 15 s | 0 ms | 0 ms | 0 ms | 0 ms |
| Click to active window, median | 18.9 ms | 30.0 ms | 38.1 ms | 34.0 ms |
| Click to displayed pixels, median | 57.7 ms | 66.5 ms | 101.5 ms | 103.6 ms |
| Processor per change of tab | 10.9 ms | 12.7 ms | 15.3 ms | 20.2 ms |
| Bar behind the window during a move, median | 1.9 ms | 1.8 ms | 1.8 ms | 2.0 ms |

| `bench mission-measure`, in the order of the runs | 0.4.0 | 0.5.0 | 0.5.0 | 0.4.0 |
|---|---|---|---|---|
| 25 windows, from the shortcut to something on screen | 116 to 231 ms | 67 to 121 ms | 67 to 129 ms | 48 to 151 ms |
| 50 windows, same | 47 to 131 ms | 63 to 112 ms | 152 to 276 ms | 120 to 203 ms |
| 50 windows, processor for one opening | 146 ms | 190 ms | 241 ms | 212 ms |
| 50 windows, private memory open | 14.8 MB | 15.1 MB | 15.0 MB | 14.8 MB |

The optimized executable of 0.5.0, once, a little later: 5.8 MB, 0 ms at rest, 16.2 ms to the active window, 55.2 ms to the pixels, 10.0 ms of processor per change of tab, bar 1.3 ms behind.

**0.5.0 keeps 0.2 to 0.3 MB more. No other difference is established.** The 45 to 47 ms of 0.4.0 between a click and the pixels were not seen again that evening, with either version. The
movement on screen (`bench movement`) was not measured.

## Mission Control (0.4.0)

`bench mission-measure`, 27 December 2026, 1920×1080, all windows of the test, eleven openings for each line.

| | 10 windows, 2 Spaces | 25 windows, 3 Spaces | 50 windows, 5 Spaces |
|---|---|---|---|
| Live images on screen | 6 | 14 | 21 |
| From the shortcut to something on screen | 78 to 93 ms | 57 to 111 ms | 50 to 97 ms |
| From the shortcut to the end of the fade | 156 to 189 ms | 179 to 198 ms | 183 to 189 ms |
| Work of TabSpace before it shows, keyboard included, median | 28 ms | 74 ms | 62 ms |
| From a letter to the results | 20 ms at most | 16 to 37 ms | 20 to 32 ms |
| Processor for one opening | 62 ms | 138 ms | 139 ms |
| Processor in 3 s, left open | 0 ms | 0 ms | 0 ms |
| Private memory, closed then open | 4.9 and 13.4 MB | 5.6 and 14.0 MB | 6.6 and 15.0 MB |

The times on screen are given as "between the last look that came too early and the first good one". A run a few minutes earlier
gave the same order of magnitude, with a median of 43 ms instead of 74 for 25 windows. Forty openings in a row leave no memory,
window or drawing object behind (`mission-lasting`), and closed, it costs nothing: 0 ms of processor in 8 s.

**How not to measure this.** The first version read pixels in a loop and found openings of 0.5 to 1.5 s. The bench caused them:
while a program reads the screen, every call to a DWM thumbnail waits for a whole frame. The bench now looks once for each
opening, later and later.

### Same measures as before

`bench compare`, one group of three test windows, 0.3.0 and 0.4.0 in turn, then the final build alone.

| Measure | 0.3.0 | 0.4.0 | 0.4.0, final build |
|---|---|---|---|
| Private memory | 5.6, 5.6 MB | 5.5, 5.6 MB | 5.6 MB |
| Processor at rest, over 15 s | 0, 0 ms | 0, 0 ms | 0 ms |
| Click to active window, median | 17.6, 32.8 ms | 27.4, 15.9 ms | 15.3 ms |
| Click to displayed pixels, median | 67.1, 80.2 ms | 70.3, 47.1 ms | 45.5 ms |
| Processor per change of tab | 12.8, 13.0 ms | 11.4, 12.3 ms | 9.2 ms |
| Start, until the bar of a group shows | 224, 128 ms | 151, 87 ms | 74 ms |
| Bar behind the window during a move, median | 1.9, 2.0 ms | 2.0, 2.3 ms | 1.3 ms |

No difference established: two rounds of one version differ more than the two versions. The 250 ms measured on the day of 0.3.0
did not come back, with the same executable: they came from the state of the computer. The movement on screen (`bench
movement`) was not measured again. Raw output in [`results/0.4.0`](results/0.4.0).

## Cost of the new features (0.3.0)

`bench compare`, 27 December 2026, one group of three test windows, one round each, same bench.

| Measure | 0.2.0 | 0.3.0 |
|---|---|---|
| Private memory | 5.5 MB | 5.6 MB |
| Processor at rest, over 15 s | 0 ms | 0 ms |
| Click to active window, median | 81.5 ms | 80.5 ms |
| Click to displayed pixels, median | 253.7 ms | 251.3 ms |
| Processor per change of tab | 8.1 ms | 8.0 ms |
| Start, until the bar of a group shows | 83 ms | 107 ms |
| Bar behind the window during a move, median | 1.4 ms | 1.4 ms |

No difference established, except about 0.1 MB: one more thread, asleep, waits for the changes of the virtual desktops.

**The times from a click are not comparable with those of 0.2.0 below** (47 ms). Both versions were slow that day, by the same
amount, so the cause is in the state of the computer. It was not found. On the same day, Windows refused the screen capture
that `bench movement` needs (`0x80070005`), for both versions: **the movement on screen was not measured for 0.3.0**. The last
line of the table compares positions given by Windows, not pictures.

| Move of a group to another Space | Time, at most |
|---|---|
| Three test windows | 183 to 218 ms |
| Firefox, VS Code, RustyFiles and Calculator | 324 to 830 ms |
| Group in full screen, until it is on the other desktop | 186 to 203 ms |

From the order until the bench sees every window arrived. Most of it is the start of the helper process, three times. The bar
answers meanwhile. Raw output in [`results/0.3.0`](results/0.3.0).

## Cost of the new features (0.2.0)

`bench compare`, one group of three test windows, 0.1.2 and 0.2.0 in turn, two rounds each, same bench.

| Measure | 0.1.2 | 0.2.0 |
|---|---|---|
| Private memory | 5.5, 5.5 MB | 5.5, 5.5 MB |
| Processor at rest, over 15 s | 0, 0 ms | 0, 0 ms |
| Click to displayed pixels, median | 46.3, 45.9 ms | 46.7, 46.6 ms |
| Processor per change of tab | 7.0, 11.9 ms | 10.0, 7.8 ms |
| Start, until the bar of a group shows | 92, 134 ms | 98, 165 ms |
| Bar behind the window during a move, median | 1.4, 1.6 ms | 1.4, 1.2 ms |

No difference established: the two rounds of one version differ more than the two versions.

Group with a slow application (50 ms per move), dragged by its bar, median and p95 from pointer to picture: 18.3 / 27.3 and
15.5 / 28.3 ms with 0.1.2, 17.3 / 26.6 and 17.6 / 25.5 ms with 0.2.0. Raw output in [`results/0.2.0`](results/0.2.0).

Not measured: memory while a preview is on screen, and movement with a video in Firefox (0.1.2 figures below).

## Busy applications (0.1.2)

Firefox alone in its profile, playing a full-page 1080p video made on the spot, 1200×700, on the external screen
(DisplayLink), grouped with two test windows. Same mouse movement for all, three rounds in turn. "Delay" is the age of
the mouse position that the picture shows. Four figures: median / p95 / p99 / max.

### Dragging

| Drag | Delay of the picture (ms), one line per round | Firefox answers in (ms), median and max |
|---|---|---|
| Firefox alone | 36 / 65 / 189 / 221<br>40 / 78 / 146 / 266<br>29 / 48 / 128 / 176 | 8 and 48<br>8 and 56<br>18 and 43 |
| 0.1.1, by the bar | not measured (another window came in front)<br>245 / 673 / 829 / 868<br>278 / 645 / 696 / 716 | <br>18 and **2009**<br>2016 and **2033** |
| **0.1.2, by the bar** | 47 / 92 / 108 / 118<br>57 / 109 / 124 / 138<br>80 / 165 / 203 / 286 | 42 and 106<br>64 and 106<br>104 and 233 |
| 0.1.1, by the title bar | 29 / 51 / 108 / 163<br>47 / 173 / 272 / 299<br>29 / 51 / 61 / 82 | 16 and 47<br>16 and 81<br>20 and 44 |
| 0.1.2, by the title bar | 48 / 148 / 232 / 250<br>31 / 55 / 104 / 136<br>29 / 54 / 94 / 139 | 17 and 48<br>21 and 52<br>15 and 49 |

An answer of 2 s is the limit of the bench: Firefox had not answered at all. Windows calls it frozen after 5 s.

**Cause.** Firefox needs about 50 ms to digest one move with this video, whoever asks (measured apart: asynchronous,
synchronous, without redraw, without copy, no difference). TabSpace asked at every move of the mouse, up to 250 times
per second. The requests piled up; Firefox went through them one by one and read nothing else.

**What was tried**, by the bar, median delay:

| Step | Delay | Firefox answers |
|---|---|---|
| 0.1.1: one request per move of the mouse | 323 ms | not for 2 s |
| Next request as soon as the window has moved | 66 ms | still not for 2 s: always a request waiting |
| Next request once Firefox has read its messages again | 44 to 65 ms | yes |
| The same, for the place of the mouse at that very moment (**kept**) | 38 to 80 ms, final rounds included | yes |
| The same with a higher thread priority | no measurable gain | not kept |
| Drag handed over to Firefox, as if its title bar was held | does not start: Windows does not pass the pressed button on to another program | not kept |

**What remains.** By the bar, the picture is still 10 to 50 ms later than Firefox alone: a request carries the place of
the mouse when it leaves, and Firefox may finish something else before reading it. By the title bar, no difference with
Firefox alone beyond the variation between rounds.

**No moving picture in place of the window** (DWM thumbnail, screen capture). Firefox alone has nearly the same delay;
a picture would hide the window behind an image that is not updated by anything faster, at the price of a second way to
show a window, with its own failures. Not tried: the simple solution is close enough to the application alone.

### Reading the position every 2 ms

Drag by the title bar, test windows that take 20 ms per move. Share of the frames where the bar is seen away from the
window:

| Read every | Frames with the bar away |
|---|---|
| **2 ms** (kept) | 10 %, 6 % |
| 8 ms | 13 %, 17 % |
| events of Windows only | 80 % |

### Fast resize

`bench resize`: the lower right corner goes back and forth by ±300 px, a little over once per second.

| Window | Case | Delay of the edge (ms), median | Bar edge away from the window edge (px), median | Frames with the bar away | Frames not fully drawn |
|---|---|---|---|---|---|
| Test window | alone | 54, 58, 67 | | | 47, 48, 49 % |
| | 0.1.1 | 76, 63, 67 | 115, 8, 99 | 91, 54, 86 % | 54, 49, 47 % |
| | **0.1.2** | 72, 65, 57 | **32, 1, 1** | **67, 22, 44 %** | 53, 48, 46 % |
| Firefox, video | alone | 184, 175, 219 | | | 40, 45, 37 % |
| | 0.1.1 | 267, 200, 185 | 220, 142, 116 | 65, 69, 68 % | 46, 44, 41 % |
| | 0.1.2 | 195, 270, 195 | 91, 206, 154 | 66, 69, 68 % | 45, 37, 44 % |

- **The bar is late by less** with an ordinary window. It used to make a new image, with its fonts, at each step, and to
  change place before its drawing.
- **The empty areas come from the application.** Windows enlarges the frame at once; Firefox draws the new part up to
  0.2 s later. Until then that part is transparent and shows what is behind, a dark desktop for example. Firefox alone
  does the same, as often. TabSpace neither causes nor hides it. The distance between the bar and Firefox in the table
  is that same area: the bar follows the frame.
- **Pure black** was seen in one frame out of all these runs, with 0.1.1 and a test window. Not reproduced, so its cause
  is not established, and it is not declared fixed. The bar was never black.

### At rest

`bench compare`, one group of three test windows, two runs of each version in turn.

| Measure | 0.1.1 | 0.1.2 |
|---|---|---|
| Processor at rest, over 15 s | 0 ms, 0 ms | 0 ms, 0 ms |
| Private memory | 5.5, 5.4 MB | 5.5, 5.5 MB |
| Click to displayed pixels, median | 46.1, 46.0 ms | 46.2, 46.3 ms |
| Processor per change of tab | 22.5, 17.7 ms | 7.5, 8.6 ms |
| Start, until the bar of a group shows (6 more runs) | 77 to 181 ms, median 116 | 96 to 164 ms, median 130 |

The starts overlap: no difference established. The 0.1.1 measured here is the released code plus the separate instance
name that the bench needs.

## Movement of a group

### Root cause

In 0.1.0, each time the active window moved, TabSpace asked every other window of the group to follow
(`SetWindowPos` with `SWP_ASYNCWINDOWPOS`). Two delays added up:

1. **The other applications.** Such a request is only a message. The window moves when *its* program reads its
   messages, each at its own time. Until then it shows from behind the active window.
2. **TabSpace itself.** Every request makes Windows announce one more move. With three windows and one drag of
   4.5 s, 460 requests were sent; with ten, 882, and the announcements reached TabSpace up to **1.9 s** late.

The bar had a third delay: Windows announces the move of a window only once its application has handled it. With a
busy application, the bar followed the application, not the picture.

### Result

Test windows, same drag for all. The four figures are median / p95 / p99 / max. "Trailing windows" is what a camera
sees beyond the active window, at each composed frame of the horizontal part. "Whole group too wide" also counts the
bar, with the share of frames where the group looks wider than at rest. Processor time is a share of one core, during
the drag.

| Windows | Moved by | Trailing windows, px | Whole group too wide, px (frames) | Inactive windows late, ms | Bar late, ms | Frame time, ms | CPU | In place after |
|---|---|---|---|---|---|---|---|---|
| 1 | Single window, no tool | 0 / 0 / 0 / 0 | n/a | n/a | n/a | 20 / 35<br>23 / 44 | n/a | 0 ms |
| 2 | TabSpace 0.1.0 | 0 / 36 / 52 / 97<br>0 / 36 / 61 / 198 | 0 / 37 / 53 / 98 (38 %)<br>0 / 37 / 62 / 199 (38 %) | 0 / 10 / 14 / 22<br>0 / 9 / 14 / 23 | 0 / 5 / 9 / 14<br>0 / 5 / 9 / 16 | 25 / 53<br>22 / 40 | 13.4 %<br>11.7 % | 2 ms<br>0 ms |
| 2 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 21 / 29 / 36 (11 %)<br>0 / 12 / 25 / 26 (8 %) | 0 / 0 / 0 / 0 | 0 / 2 / 5 / 10<br>0 / 1 / 4 / 10 | 26 / 39<br>20 / 35 | 13.1 %<br>14.5 % | 13 ms<br>22 ms |
| 2 | WindowTabs | 0 / 0 / 0 / 0 | 0 / 41 / 58 / 59 (32 %)<br>0 / 84 / 107 / 108 (47 %) | 0 / 32 / 53 / 57<br>0 / 10 / 30 / 35 | 5 / 30 / 39 / 57<br>21 / 49 / 58 / 71 | 24 / 38<br>26 / 47 | 31.9 %<br>30.9 % | 45 ms<br>95 ms |
| 3 | TabSpace 0.1.0 | 0 / 86 / 463 / 463<br>6 / 39 / 51 / 253 | 0 / 86 / 463 / 463 (31 %)<br>6 / 40 / 51 / 254 (53 %) | 0 / 18 / 27 / 38<br>1 / 17 / 24 / 37 | 0 / 10 / 19 / 30<br>0 / 10 / 17 / 25 | 31 / 93<br>22 / 42 | 8.2 %<br>13.1 % | 3 ms<br>1 ms |
| 3 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 32 / 37 / 48 (14 %)<br>0 / 19 / 31 / 41 (9 %) | 0 / 0 / 0 / 0 | 0 / 2 / 5 / 11<br>0 / 1 / 4 / 8 | 25 / 40<br>19 / 36 | 10.7 %<br>14.1 % | 30 ms<br>25 ms |
| 3 | WindowTabs | 0 / 0 / 0 / 0 | 0 / 31 / 47 / 55 (15 %)<br>0 / 58 / 74 / 84 (31 %) | 0 / 21 / 41 / 46<br>0 / 37 / 58 / 63 | 0 / 24 / 48 / 86<br>12 / 35 / 43 / 60 | 28 / 41<br>24 / 39 | 25.4 %<br>33.7 % | 48 ms<br>47 ms |
| 5 | TabSpace 0.1.0 | 18 / 87 / 429 / 429<br>18 / 65 / 77 / 391 | 18 / 87 / 429 / 429 (59 %)<br>18 / 65 / 77 / 391 (70 %) | 7 / 40 / 54 / 73<br>6 / 34 / 46 / 59 | 0 / 29 / 43 / 62<br>0 / 25 / 36 / 48 | 38 / 66<br>36 / 48 | 9.2 %<br>13.7 % | 32 ms<br>10 ms |
| 5 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 20 / 38 / 39 (21 %)<br>0 / 0 / 28 / 31 (5 %) | 0 / 0 / 0 / 0 | 0 / 2 / 4 / 11<br>0 / 1 / 4 / 16 | 20 / 37<br>19 / 35 | 11.4 %<br>12.4 % | 30 ms<br>17 ms |
| 5 | WindowTabs | 0 / 0 / 0 / 0 | 0 / 22 / 45 / 138 (13 %)<br>0 / 51 / 200 / 241 (33 %) | 0 / 8 / 28 / 32<br>0 / 64 / 85 / 91 | 0 / 18 / 36 / 70<br>4 / 37 / 57 / 109 | 32 / 44<br>30 / 48 | 27.6 %<br>32.4 % | 58 ms<br>63 ms |
| 10 | TabSpace 0.1.0 | 47 / 165 / 195 / 195<br>54 / 134 / 454 / 454 | 47 / 165 / 195 / 195 (77 %)<br>54 / 134 / 454 / 454 (87 %) | 48 / 110 / 126 / 139<br>44 / 92 / 104 / 121 | 34 / 95 / 110 / 125<br>32 / 80 / 92 / 109 | 47 / 225<br>39 / 54 | 8.5 %<br>5.4 % | 30 ms<br>75 ms |
| 10 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 26 / 37 / 37 (17 %)<br>0 / 17 / 34 / 35 (9 %) | 0 / 0 / 0 / 0 | 0 / 1 / 4 / 8<br>0 / 2 / 4 / 8 | 21 / 36<br>20 / 35 | 13.8 %<br>12.7 % | 45 ms<br>55 ms |
| 10 | WindowTabs | 0 / 0 / 0 / 0 | 0 / 74 / 132 / 132 (35 %)<br>n/a | 0 / 126 / 153 / 160<br>0 / 0 / 15 / 30 | 0 / 74 / 160 / 211<br>n/a | 53 / 245<br>48 / 63 | 23.8 %<br>34.4 % | 135 ms<br>190 ms |

Two runs, on the external 3440×1440 screen (connected through DisplayLink), in opposite orders; one value when both
are equal. Same thing on the built-in 1920×1080 screen, one run:

| Windows | Moved by | Trailing windows, px | Whole group too wide, px (frames) | Inactive windows late, ms | Bar late, ms | Frame time, ms | CPU | In place after |
|---|---|---|---|---|---|---|---|---|
| 1 | Single window, no tool | 0 / 0 / 0 / 0 | n/a | n/a | n/a | 17 / 34 | n/a | 0 ms |
| 3 | TabSpace 0.1.0 | 8 / 37 / 45 / 48 | 8 / 37 / 45 / 48 (62 %) | 0 / 12 / 17 / 23 | 0 / 7 / 11 / 19 | 19 / 31 | 10.7 % | 1 ms |
| 3 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 23 / 36 / 41 (17 %) | 0 / 0 / 0 / 0 | 0 / 1 / 4 / 8 | 18 / 33 | 14.5 % | 26 ms |
| 3 | WindowTabs | 0 / 0 / 0 / 0 | 9 / 69 / 80 / 80 (52 %) | 0 / 127 / 152 / 157 | 22 / 48 / 58 / 73 | 24 / 42 | 33.3 % | 104 ms |
| 5 | TabSpace 0.1.0 | 17 / 66 / 183 / 195 | 17 / 66 / 183 / 195 (70 %) | 10 / 35 / 42 / 50 | 3 / 27 / 34 / 39 | 21 / 40 | 8.9 % | 4 ms |
| 5 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 0 / 27 / 32 (4 %) | 0 / 0 / 0 / 0 | 0 / 1 / 4 / 9 | 18 / 36 | 9.6 % | 30 ms |
| 5 | WindowTabs | 0 / 0 / 0 / 0 | 9 / 106 / 134 / 333 (55 %) | 0 / 15 / 37 / 42 | 17 / 52 / 106 / 157 | 28 / 47 | 28.9 % | 163 ms |

Real applications opened for the test (File Explorer, VS Code, Calculator, then also Firefox and Windows Terminal),
two runs per version. In one run something hid the backdrop: its pixels are not given, and the bench now refuses such a
run.

| Windows | Moved by | Trailing windows, px | Whole group too wide, px (frames) | Inactive windows late, ms | Bar late, ms | Frame time, ms | CPU | In place after |
|---|---|---|---|---|---|---|---|---|
| 3 | TabSpace 0.1.0 | camera blind<br>77 / 177 / 202 / 217 | n/a<br>77 / 177 / 202 / 217 (90 %) | 22 / 72 / 87 / 102<br>34 / 76 / 85 / 97 | 14 / 64 / 77 / 92<br>25 / 66 / 74 / 86 | 32 / 48<br>25 / 41 | 5.1 %<br>4.5 % | 38 ms<br>93 ms |
| 3 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 160 (2 %)<br>0 / 0 / 93 / 124 (3 %) | 0 / 0 / 0 / 0 | 0 / 0 / 4 / 12<br>0 / 0 / 28 / 86 | 31 / 67<br>30 / 56 | 6.5 %<br>8.6 % | 91 ms<br>83 ms |
| 5 | TabSpace 0.1.0 | 77 / 165 / 242 / 262<br>126 / 318 / 345 / 345 | 77 / 165 / 242 / 262 (98 %)<br>126 / 318 / 345 / 345 (83 %) | 44 / 91 / 101 / 112<br>53 / 122 / 142 / 178 | 32 / 78 / 87 / 96<br>40 / 107 / 124 / 163 | 33 / 47<br>45 / 181 | 6.9 %<br>4.5 % | 89 ms<br>162 ms |
| 5 | TabSpace 0.1.1 | 0 / 0 / 0 / 0 | 0 / 22 / 100 / 111 (6 %)<br>0 / 0 / 117 / 123 (4 %) | 0 / 0 / 0 / 0 | 0 / 0 / 4 / 12<br>0 / 0 / 5 / 12 | 25 / 42<br>28 / 45 | 7.2 %<br>6.5 % | 63 ms<br>106 ms |

What to read in it:

- **No window trails any more**, in any run: 2 to 10 windows, two screens, five applications.
- **The picture is as smooth as with a single window**: with ten windows, one frame every 20 ms, against 39 to 47 ms in
  0.1.0, which spent its time moving hidden windows.
- WindowTabs does not leave windows behind either. Its bar follows less closely, and it uses more processor time.
- "Inactive windows late" for a window sent away only counts the instant it leaves.

The computer was busy during these runs (processor at 87 % during a drag, other programs included).

### What it looks like

Widest frame of the same drag, five windows. The green backdrop is part of the test.

| TabSpace 0.1.0 | TabSpace 0.1.1 |
|---|---|
| ![0.1.0: two windows and the bar trail behind the active window](results/0.1.1/drag-0.1.0.png) | ![0.1.1: the bar and the window are together](results/0.1.1/drag-0.1.1.png) |

### What remains

- **The bar can be one frame late.** Bar and window belong to two programs, and Windows offers nothing that places
  both in the same frame. The figures "whole group too wide" of 0.1.1 come from the bar alone: no other window is on
  screen. Late by 5 ms at most in 95 % of the time, but once by 86 ms with a busy real application.
- **A little more processor time during a drag** than 0.1.0: about 13 % of one core instead of 5 to 9 % with ten
  windows, 7 to 9 % instead of 5 to 7 % with real applications. This is the thread that reads the position every 2 ms.
  It only exists during the drag; at rest the processor time is nil.
- **The other windows return at the end of the drag**, a few tens of milliseconds after the release, more with a busy
  application. The active window covers them, so nothing shows.

The measurements were made just before a last correction, which only concerns minimization (`quick-return`).

## Method

`bench movement` drags the active window by its real title bar, with real mouse input: 3 s of fast horizontal sweeps
(±250 px, a change of direction every half second), then 1.5 s vertically. A first drag of one second, not measured,
lets each program warm up. Two threads watch **from the outside**, in the same way for every product:

- *logical*: about every millisecond, the position Windows gives for each window. "Late" is the time since the active
  window was at the place where the other one still is;
- *visual*: each frame composed by Windows (Desktop Duplication), over a plain backdrop. Whatever is not backdrop
  belongs to the group. This is the figure that counts: it is what the user sees.

Limits: the reading of the screen may miss frames when the computer is busy (count given in the raw output). Two
pixels of tolerance for shadows and antialiasing. The mouse moves every 4 ms, faster than most hands. A single window
without any tool gives 0 px, so the bench adds no trailing of its own.

## Solutions compared

Each one was run by the bench itself, without TabSpace, on test windows, before the unmeasured first drag was added.
"Trailing" as above, horizontal part. Raw output: [`solutions.txt`](results/0.1.1/solutions.txt).

| Solution | 3 windows, px (frames) | 10 windows, px (frames) | Verdict |
|---|---|---|---|
| Asynchronous requests (0.1.0) | 0 / 26 / 36 / 45 (27 %) | 44 / 143 / 175 / 427 (83 %) | the defect |
| Synchronous requests | 5 / 30 / 38 / 58 (45 %) | not measured | worse, and one hung application blocks all |
| Requests without redraw or notification | 0 / 56 / 82 / 82 (21 %) | 38 / 98 / 212 / 282 (76 %) | no gain |
| One thread per window | 0 / 20 / 28 / 41 (10 %) | 22 / 73 / 109 / 244 (60 %) | better, not solved; 74 % of frames with real applications |
| `DeferWindowPos`, all at once | refused | refused | error 87: windows of several programs |
| Hide with `DWMWA_CLOAK` | refused | refused | error 0x80070005: only for one's own windows |
| Outside the screens during the drag (**0.1.1**) | 0 / 0 / 0 / 0 (0 %) | 0 / 0 / 0 / 0 (0 %) | **kept** |

Not tried, because the project excludes them without a new decision: loading code into the other programs, making the
windows children of a TabSpace window, a driver. Showing a picture of the group instead of the windows was ruled out:
the content would freeze during the drag, and it costs memory. Minimizing or hiding the windows was ruled out too:
applications react to it (pause, notification icon), and a crash would leave them invisible.

Why this one: the inactive windows are entirely covered, so nobody sees them leave. They stay open, visible for
Windows, at the same size. Two requests per window instead of one per move. The recovery journal, written when a
window joins, already covers a crash in the middle (tested).

## General comparison

`bench compare` treats both programs the same way and watches them **from the outside**: same test windows, same
size, same place, same real clicks. Memory and processor time count every process of the product, including the
guardian of TabSpace. One product at a time, one group of three windows.

| Measure | TabSpace 0.1.0 | TabSpace 0.1.1 | WindowTabs |
|---|---|---|---|
| Private memory | 5.4 MB | 5.4 MB | 38.6 to 39.2 MB |
| Working set | 24.6 to 24.8 MB | 24.6 to 24.7 MB | 67.0 to 67.4 MB |
| Private memory, four groups | 5.8 to 5.9 MB | 5.8 MB | 45.1 to 47.0 MB |
| Processor at rest, over 15 s | 0 ms | 0 ms | 0 to 125 ms |

Delays depend on what else the computer does. On a **quiet** computer, 0.1.0 and WindowTabs only (two runs each):

| Measure | TabSpace 0.1.0 | WindowTabs |
|---|---|---|
| Click to active window, median (p95) | 13 ms (19) | 32 to 38 ms (48 to 49) |
| Click to displayed pixels, median (p95) | 46 ms (48) | 179 ms (202 to 203) |
| Processor time per tab change | 10.5 to 10.8 ms | 58 to 61 ms |
| Other tabs at the new size, after the release | 0 ms | 7 to 8 ms |
| Start until the bar shows | 98 to 116 ms | 1449 to 1514 ms |

0.1.1 was only measured on a **busy** computer, in turn with 0.1.0 (two runs each):

| Measure | TabSpace 0.1.0 | TabSpace 0.1.1 |
|---|---|---|
| Click to active window, median | 38.3 and 56.6 ms | 42.1 and 49.9 ms |
| Click to displayed pixels, median | 120.5 and 157.5 ms | 118.6 and 193.9 ms |
| Processor time per tab change | 30.0 and 42.3 ms | 35.6 and 39.7 ms |
| Bar behind the window during a slow move, median | 5.7 and 7.3 ms | 2.1 and 2.1 ms |

The two versions are within the noise for tab changes: **no regression seen, none excluded below about 10 ms**. The
figures of a quiet computer have not been measured again for 0.1.1. The executable grows from 412,160 to 430,080 bytes.

WindowTabs could not be measured again on tab changes: on this busy computer, the bench clicked before its tabs were
ready (two failures out of two).

### WindowTabs: read with care

WindowTabs 2026.11.20 (leafOfTree), official executable, checksum verified, portable, limited to the test windows.
Automatic update, Alt+Tab replacement, taskbar grouping and activation on hover are off: TabSpace has no equivalent.

- **These are not equivalent products.** WindowTabs does much more: grouping rules, side by side tabs, previews,
  Alt+Tab replacement, command palette. Part of its memory serves that, even when off.
- **WindowTabs relies on .NET**, whose runtime counts in its memory.
- **It also moves the inactive windows away during a drag**, and leaves no window trailing. TabSpace 0.1.1 has no
  advantage on that point.
- Measured too soon after its start, WindowTabs looked far worse, with windows left behind for the whole drag. That
  came from its start, not from the drag: hence the unmeasured first drag. Those runs were discarded.
- Start: TabSpace reads its groups again, WindowTabs forms them from its rules. A delay on purpose is not excluded.
- "Displayed pixels" ends when the color read on screen changes. Reading adds up to one frame.

## Shadow of a group

`bench.exe one-shadow-measure`, 1 January 2027, optimized build, one screen: how much darker a plain window gets under
the bottom edge of the active window in front, 70 lines added together, and 24 changes of tab.

| In front | Shade | Click to window in place, median | Slowest |
|---|---|---|---|
| one window alone | 867 | | |
| a group of 10 windows, option off | 3073 | 15.1 ms | 22.7 ms |
| the same, with a single shadow (default) | 867 | 23.1 ms | 33.4 ms |

Windows draws a shadow for each window, and the inactive ones stay right behind the active one. With `one-shadow = yes`, the default,
they wait outside the screens, as they already do during a drag. The price is the time the application takes to come back.

The other ways change the windows of other programs more, and were left out:

| Way | Result |
|---|---|
| frame drawn by Windows turned off (`DWMWA_NCRENDERING_POLICY`) | the shadow goes, but an old frame, 8 pixels wide, shows around the group |
| the same, and the window cut by a region | same picture as one window, but the call waits for the application: still blocked after 3 s in front of a frozen one |
| transparent window (`WS_EX_LAYERED`) | same picture as one window, but it would stay invisible after a crash |

## Run the benchmarks again

Leave the mouse alone. The bench starts its own TabSpace; the one in daily use can keep running, but costs a little.

```powershell
.\bench.exe movement                                          # three test windows
$env:BENCH_COUNT = '10'; .\bench.exe movement                 # ten
$env:BENCH_MOVER = 'native'; .\bench.exe movement             # one window, without TabSpace
$env:BENCH_GRIP = 'bar'; .\bench.exe movement                 # drag by the bar of TabSpace
.\bench.exe resize                                            # fast resize
$env:BENCH_MOVER = 'threads'; .\bench.exe movement            # a rejected solution
$env:BENCH_PRODUCT = 'tabspace'; .\bench.exe compare          # memory, delays, start
```

| Variable | Use |
|---|---|
| `BENCH_MOVER` | `tabspace` (default), `native`, `windowtabs`, `async`, `sync`, `quiet`, `batch`, `threads`, `park`, `cloak` |
| `BENCH_COUNT` | number of test windows |
| `BENCH_SCREEN` | number of the screen, from 0 |
| `BENCH_WINDOWS` | numbers of real windows to use instead of test windows; with `BENCH_COUNT`, in front of them |
| `BENCH_GRIP` | `title` (default) or `bar` |
| `BENCH_SIZE` | size of the windows, `900x600` by default |
| `BENCH_SLOW` | options of the test windows, for example `heavy=20` |
| `BENCH_SHOT` | saves the widest frame as a BMP picture; slower, so do not use the figures of that run |
| `BENCH_WINDOWTABS` | path of `WindowTabs.exe`, in a folder of its own: its settings are overwritten |
| `BENCH_GROUPS` | number of groups of three windows for `compare` |
