# Roadmap

Spaces → Groups → Tabs. A step starts when the previous one holds. What follows depends on what is found on the way, and
on the approval of the owner.

## Done

- **0.1**: tabs, remembered groups, recovery, smooth movement.
- **0.2**: tabs dragged between groups, detached and merged; names; bar with overflow and previews.
- **0.3**: Spaces: groups on several desktops, moved, listed and remembered; configurable shortcuts.
- **0.4**: Mission Control: every Space, group, tab and window on one screen, with search and drag and drop.
- **0.5.0**: workspaces saved and restored, optional rules for new windows, groups and tabs arranged in Mission Control.
- **0.5.1**: more for the tabs, see below.
- **0.5.2**: one registry of commands for every way to start them, see below.

## 0.5.1: Tab Experience Plus (done)

Pinned tabs, several tabs chosen together, names, closing many, order of use, sides and sizes of the bar, bars that hide,
colors, groups that stay on top, applications opened from "+", sorting, files carried over the tabs, start with Windows.

Deferred, with the reason:

- **Stacks of tabs** (several tabs folded into one). A stack is a group inside a group: every rule about order, pins,
  selection, saving, recovery and Mission Control would need a second level, and the same need is already served by
  naming, coloring, pinning, sorting, and by a second group merged back when needed. To be looked at again if groups of
  more than twenty tabs become common.
- **Explorer folders as targets of a file released on a tab.** The bar refuses every drop on purpose: only the
  application knows what a drop means.

## 0.5.2: Command System (done)

A registry of commands, a palette, `tabspace-cli`, a page for the shortcuts, shortcuts for workspaces, Spaces and groups, corners and edges of the screen, gestures of the
mouse with keys held, applications left alone.

Deferred, with the reason:

- **Gestures drawn with the mouse** (letters, shapes). They need the whole path of the pointer, a recognition that is wrong now and then, and a way to teach them. Four
  directions with keys held do the same without a doubt. In WindowTabs they exist in the beta version only, looked at on 27 December 2026.
- **Gestures with the right button held.** Every right click of every application would wait for TabSpace, then be made again by it. Menus, drags with the right button and games
  could break, against the rule "when in doubt, the input goes to the application".
- **A command when the pointer merely touches an edge.** It happens all day long. The wheel on the edge is a clear request.
- **Tabs that follow the fingers on the touchpad**: Windows gives no documented way to it.

## 0.5.3: Windows Integration

Alt+Tab that knows the groups, research on taskbar grouping, safe recovery of the shell properties of windows.

## 0.5.4: Advanced Window Composition

Split View, panes, focus, layouts remembered. The split of WindowTabs is studied first. See
`docs/research/split-view.md`.

## 0.6.0: Advanced Spaces

VMs, independent Spaces on each monitor, full-screen Spaces that the user configures. Windows changes desktop on every
screen at once, and no documented interface allows anything else: this one starts with research. See
`docs/research/spaces-and-vms.md` and `docs/research/fullscreen-spaces.md`.

## 0.7.0: Advanced Gestures

Useless as long as the settings of Windows are enough. To be proven first.

## 0.8.0: Public Alpha

Clean installation and update.

## 0.9.0: Polish

Accessibility, localization, stability. Each tab and each card readable by Narrator (UI Automation): today the bar has
one text, and only the selected element of Mission Control is read.

## 1.0.0: Stable

After weeks of real use without a lost window or a manual repair, and with the **P1** items of
[docs/STATUS.md](docs/STATUS.md) settled.

## Smaller things, without a date

- Change the order of the Spaces. The undocumented interface has a call for it, never tried here: a wrong move would touch
  the desktops of the user.
- Join a group with one of another Space in a single drag. Today it takes two.
- A choice remembered when several windows fit a workspace. Today it is asked again at each restoration.
- Undo a restoration after a restart of TabSpace.
- Several windows of one browser told apart. Nothing stable does it without reading titles.

## Rejected

Injection into applications, driver, administrator rights, modification of Explorer, recording gestures in place
of Windows.
