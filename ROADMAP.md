# Roadmap

Spaces → Groups → Tabs. A step starts when the previous one holds.

## Done

- **0.1**: tabs, remembered groups, recovery, smooth movement.
- **0.2**: tabs dragged between groups, detached and merged; names; bar with overflow and previews.
- **0.3**: Spaces: groups on several desktops, moved, listed and remembered; configurable shortcuts.
- **0.4**: Mission Control: every Space, group, tab and window on one screen, with search and drag and drop.
- **0.5**: workspaces saved and restored, optional rules for new windows, groups and tabs arranged in Mission Control.

## 1. Reliable foundation (in progress)

Daily use of tabs: remembered groups, settings, recovery after a failure, smooth movement, evidence of
compatibility. The step ends when the **P1** items of [docs/STATUS.md](docs/STATUS.md) are settled, and after two
weeks of real use without a lost window or a manual repair.

## 2. Comfort

- Start with Windows, if the user wants it.
- Each tab readable by Narrator (UI Automation). Today only the bar as a whole has a text.
- Split view of two tabs: studied, see `docs/research/split-view.md`.
- Clean installation and update.

## 3. Mission Control

Done in 0.4, except:

- Change the order of the Spaces. The undocumented interface has a call for it, never tried here: a wrong move would touch the desktops of the user.
- Join a group with one of another Space in a single drag. Today it takes two.
- Each card readable by Narrator (UI Automation). Today only the selected element is read.

## 4. Spaces

Done in 0.3, except:

- A full-screen application in its own Space, by rule: studied, see `docs/research/fullscreen-spaces.md`.
- VMs: see `docs/research/spaces-and-vms.md`.

## 5. Workspaces

Done in 0.5, except:

- A shortcut of its own for the list, or for one workspace.
- A choice remembered when several windows fit. Today it is asked again at each restoration.
- Undo after a restart of TabSpace.
- Several windows of one browser told apart. Nothing stable does it without reading titles.

## 6. To be studied

- **Spaces per screen**: Windows changes desktop on every screen at once. No documented interface allows
  anything else.
- **Gestures of TabSpace itself**: useless as long as the Windows settings are enough.

## Rejected

Injection into applications, driver, administrator rights, modification of Explorer, recording gestures in place
of Windows.
