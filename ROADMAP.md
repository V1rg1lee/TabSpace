# Roadmap

Spaces → Groups → Tabs. A step starts when the previous one holds.

## Done

- **0.1**: tabs, remembered groups, recovery, smooth movement.
- **0.2**: tabs dragged between groups, detached and merged; names; bar with overflow and previews.
- **0.3**: Spaces: groups on several desktops, moved, listed and remembered; configurable shortcuts.
- **0.4**: Mission Control: every Space, group, tab and window on one screen, with search and drag and drop.

## 1. Reliable foundation (in progress)

Daily use of tabs: remembered groups, settings, recovery after a failure, smooth movement, evidence of
compatibility. The step ends when the **P1** items of [docs/STATUS.md](docs/STATUS.md) are settled, and after two
weeks of real use without a lost window or a manual repair.

## 2. Comfort

- Start with Windows, if the user wants it.
- Each tab readable by Narrator (UI Automation). Today only the bar as a whole has a text.
- Split view of two tabs: studied, see `docs/research/split-view.md`.
- Rules such as "this application always joins this group".
- Clean installation and update.

## 3. Mission Control

Done in 0.4, except:

- Merge two groups, or change the order of the tabs and of the Spaces, from there.
- Each card readable by Narrator (UI Automation). Today only the selected element is read.

## 4. Spaces

Done in 0.3, except:

- A full-screen application in its own Space, by rule: studied, see `docs/research/fullscreen-spaces.md`.
- VMs: see `docs/research/spaces-and-vms.md`.

## 5. To be studied

- **Spaces per screen**: Windows changes desktop on every screen at once. No documented interface allows
  anything else.
- **Gestures of TabSpace itself**: useless as long as the Windows settings are enough.

## Rejected

Injection into applications, driver, administrator rights, modification of Explorer, recording gestures in place
of Windows.
