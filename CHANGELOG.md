# Changelog

## 0.1.2 (not released)

### Movement

- **Dragging a group by its bar no longer chokes a busy application.** TabSpace sent one request per move of the mouse;
  they piled up in Firefox playing a video, which trailed far behind the mouse and stopped responding. Now one request
  at a time, always for the latest place (`docs/BENCHMARKS.md`). Same for a tab pulled out of the bar.
- **A frozen application no longer uncovers the other windows of its group.** They used to appear beside it, where the
  mouse was, at each release. They now wait out of sight until the application responds or another tab is chosen.
- A frozen application no longer risks leaving its group while Windows hides its window.
- Stretching a group: the bar keeps its image instead of making a new one at each step, and takes its place, size and
  drawing at once. It follows the window more closely.

### Recovery

- The guardian survives when TabSpace is ended together with all the processes it started, during a drag for example:
  the windows come back by themselves. They used to stay outside the screens until the next start.

### Tests

- Five more scenarios: active application frozen before or during a drag, TabSpace killed with its processes.
- The bench measures the delay between the mouse and the picture, drags by the bar (`BENCH_GRIP`), and films a fast
  resize (`bench resize`). It runs beside the TabSpace in daily use (`TABSPACE_INSTANCE`), and never uses its groups:
  without `TABSPACE_DIR`, it takes a folder of its own.

### Other

- TabSpace is open source, under the MIT license.
- The logo near the clock is as large as its neighbours: no margin around the drawing, and an image of 20 pixels instead
  of 16 at 100 %.

## 0.1.1 (December 2026)

### Logo

- TabSpace has a logo: in Explorer, near the clock and in the documentation.

### Movement

- **A group moves as one window.** The inactive windows no longer trail behind the active one: during a move or a
  resize they wait outside the screens, and come back under it at the end. Up to 345 px of trailing with real
  applications before, 0 px now (`docs/BENCHMARKS.md`).
- The tab bar no longer waits for a busy application such as Firefox to follow the window.
- Dragging a large group no longer floods TabSpace with requests: 882 before, 9 now, for one drag of ten windows.
- Dragging a maximized window down restores the group with it; it used to leave the group behind.
- A drag that ends while its tab is no longer the active one is finished properly.

### Tabs

- A quick click on a tab, with the mouse leaving at once, no longer reorders or detaches the tab when the computer is
  busy: the position of the click counts, not where the mouse is when TabSpace handles it.
- A window brought back a fraction of a second after a minimization is no longer minimized again for a moment.

### Language

- Interface, logs, settings, code and documentation are in English. Settings, groups and recovery journal of 0.1.0
  are adopted at the first start (`ARCHITECTURE.md`, "Data of version 0.1.0").

### Tests

- 14 more scenarios (drag of a group, quick click, quick return, upgrade from 0.1.0), and a bench that films what the
  screen shows (`bench movement`).

## 0.1.0 (December 2026)

First working base, taken from the prototype. The original prototype is intact under the tag `prototype-v0`.

### Reliability

- Each window is identified by its number, its process and the creation date of that process. A number reused by
  another window is no longer confused with the old one.
- Diagnostic log: joins, departures and their reason, requests to close and their origin, retries.
- The close button of a tab acts on release, and only if the press started on it. Before, a simple press closed the
  window, without a trace.
- The guardian is restarted if it is killed. It only replays the journal of the program it was watching.
- A slow application no longer makes the group minimize and return in a loop: TabSpace tells the late effect of its
  own requests from an action of the user. A minimization left incomplete is logged and asked again.
- A window whose original screen was unplugged is returned to the nearest screen, not out of sight.
- A middle click only closes a tab if it started on it.
- Tabs answer even when the Start menu or a notification has the keyboard.
- The active tab is remembered on exit. An unreadable groups file is set aside instead of being overwritten.
- A virtual desktop whose helper dies just after creating it is removed.
- A destroyed window is no longer taken for a window hidden by its application.
- A single TabSpace per session, even with two simultaneous starts. `restore` stops a running TabSpace cleanly
  instead of undoing its groups behind its back.
- The end of the Windows session is taken into account.

### New

- Remembered groups, formed again at startup and completed when an awaited window returns.
- Settings: theme, bar height, regrouping, shortcuts, excluded applications.
- Colors of Windows: light, dark, accent, high contrast.
- Tabs can be moved with the keyboard; the picker can be used with the keyboard.
- Windows Snap: the group, bar included, takes the same cell as a single window.
- Group placed again after a change of screen, resolution or density.

### Speed

- The bar is redrawn only if its picture changes: about a quarter less processor time at each tab change.

### Organization

- A single file became separate modules (`ARCHITECTURE.md`). Comparison bench with WindowTabs.

## Prototype (25 December 2026)

Tabs, move, resize, maximize, minimize, full screen, detach, virtual desktops, guardian. Report:
`docs/research/tabspace-prototype.md`.
