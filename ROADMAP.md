# Roadmap

Spaces → Groups → Tabs. A step starts when the previous one holds.

## 1. Reliable foundation (in progress)

Daily use of tabs: remembered groups, settings, recovery after a failure, smooth movement, evidence of
compatibility. The step ends when the **P1** items of [docs/STATUS.md](docs/STATUS.md) are settled, and after two
weeks of real use without a lost window or a manual repair.

## 2. Comfort

- Start with Windows, if the user wants it.
- Bar readable by Narrator (UI Automation).
- Preview of a tab on hover (DWM thumbnails).
- Rules such as "this application always joins this group".
- Clean installation and update.

## 3. Overview

A page that shows every group and its tabs. Read-only at first: it moves nothing.

## 4. Spaces

- A group sent to its own desktop (already possible) becomes a named space, which closes by itself.
- Full-screen applications, then VMs: see `docs/research/spaces-and-vms.md`.

## 5. To be studied

- **Spaces per screen**: Windows changes desktop on every screen at once. No documented interface allows
  anything else.
- **Gestures of TabSpace itself**: useless as long as the Windows settings are enough.

## Rejected

Injection into applications, driver, administrator rights, modification of Explorer, recording gestures in place
of Windows.
