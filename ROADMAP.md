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
- **0.5.3**: a switcher of groups, Alt+Tab and taskbar on request, icons of groups, see below.
- **0.5.4**: several tabs of a group visible at once, see below.
- **0.6.0**: Spaces of each screen, full screens with their own Space, see below.
- **0.6.1-alpha.1**: first public alpha, with an installer and ten languages, see below.

Now: what the first public alpha teaches, which leads to **0.6.1**, see below.

## 0.5.1: Tab Experience Plus (done)

Pinned tabs, several tabs chosen together, names, closing many, order of use, sides and sizes of the bar, bars that hide,
colors, groups that stay on top, applications opened from "+", sorting, files carried over the tabs, start with Windows.

Deferred, with the reason:

- **Stacks of tabs** (several tabs folded into one). Done since, see [Advanced features](#advanced-features-061-alpha5).
- **Explorer folders as targets of a file released on a tab.** Done since: Windows decides what the drop means, not the bar.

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

## 0.5.3: Windows Integration (done)

A switcher that knows the groups, order of the last use, Alt+Tab on request, one taskbar button for a group on request, icons of groups, recovery of the properties written on windows.
[Study](docs/research/windows-integration.md).

Deferred, with the reason:

- **A click on the button of a group that minimizes it, pinned tabs left out of "Close all windows".** The button belongs to Windows, which asks nobody. It would take a button of
  our own, whose stand-in windows would survive or disappear in the wrong way after a crash.
- **A size for each tab.** Every rule of movement relies on inactive windows being covered by the active one. To be looked at with Split View, which needs the same change.
- **Snap for the whole group.** The active window snaps, the group follows: already so. The assistant that offers the other tabs has no documented switch.

## 0.5.4: Advanced Window Composition (done)

Split view with two to four tabs, separators, commands, a tab dropped inside its group, layouts remembered. See
[the guide](docs/LAYOUTS.md) and `docs/research/split-view.md`. Left for later: panes inside panes, layouts saved by name,
a size for each tab.

## 0.6.0: Advanced Spaces (done, real virtual machines aside)

Windows changes desktop on every screen at once, and no documented interface allows anything else. TabSpace therefore has Spaces of its own, one set for each screen, on
request. Full screens get theirs in the same way. [Guide](docs/SCREEN-SPACES.md), [study and measures](docs/research/independent-spaces.md).

Left for later:

- **A real virtual machine**: [what to check](docs/VIRTUAL-MACHINES.md#to-be-tried-with-a-real-one). Nothing is claimed before.
- **An animation between two Spaces.** The windows change at once. Moving them step by step would ask every application to follow, the slow ones included.
- **The taskbar without the windows of the other Spaces.** It would take a call that removes buttons one by one, and gives them back the same way: after a crash, someone would have to. Not tried.
- **A machine spread over several screens** as one Space.

## 0.6.1: Stabilization, languages, first alpha

No large function is added. The steps come one after the other, and 0.6.1 itself only after its alphas:

1. **0.6.1, stabilization and preparation of a release**: tests that cannot reach the storage of the user, a visible way back for hidden windows, portable executables without
   anything to install first.
2. **0.6.1-alpha.0, ready for languages** (step inside the project, not published): every text in one file, languages added without compiling, a check for translators, guides that
   can be translated. [How](TRANSLATING.md).
3. **0.6.1-alpha.1, first public alpha** ([published](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1) on 28 December 2026): an installer and a portable archive, a quick start, a recovery guide, known issues, notices of licenses. In English and nine other languages.
4. **0.6.1-alpha.2, more languages** (30 December 2026): eleven more languages, Arabic with an interface mirrored from right to left, and names edited in their place.
5. **0.6.1-alpha.3, appearance and windows** (31 December 2026): settings in a window, themes, snap layouts and zones, grids in the split view, maximized groups.
6. **0.6.1-alpha.4, first steps** (1 January 2027): welcome and guided tour, menu of the group, a single shadow around a group, tabs of their own size.
7. **0.6.1-alpha.5, security and advanced features** (2 January 2027): libraries of Windows taken from its folder only, fewer losses after a crash or a power cut, less work; stacks, panes inside panes, conditions in the rules, longer gestures, files released on the tab of a folder.
8. **0.6.1**: after what the alphas teach.

Left for later: names of keys in the language of the user, translations read by native speakers, more languages.

## Advanced features (0.6.1-alpha.5)

[What was tested](docs/STATUS.md).

- **Stacks**: tabs of a group folded under one head. [Guide](docs/TABS.md#stacks-tabs-folded-into-one).
- **Panes inside panes**, up to eight. [Guide](docs/LAYOUTS.md#panes-inside-panes).
- **Conditions in the rules**: title, program, class, kind; all or any; a stack as target; a preview. [Guide](docs/WORKSPACES.md#automatic-rules).
- **Gestures of several movements** with keys held. [Guide](docs/INPUTS.md).
- **Files released on the tab of a folder.** [Guide](docs/TABS.md#carry-a-file-to-a-tab).

Not done, with the reason:

- **Regular expressions** in the rules: a library, or an engine that a pattern could keep busy for ever. `*` and `?` do what titles need.
- **Gestures with the fingers.** The documented `TouchpadGesturesController` works only for the window in front, and raw input wakes TabSpace hundreds of times per second without being able to keep the
  gesture from Windows. Three and four finger swipes set in Windows still start any command, see [Gestures of the touchpad](docs/GESTURES.md).
- **A stack inside a stack**, and **layouts saved by name**.

## 0.7.0: Advanced Gestures, and the rest of Advanced Spaces

Tabs or Spaces that follow the fingers. A swipe recorded in Windows runs a command once, at its end: following the fingers needs their positions, for which Windows has no
documented way outside the window in front. To be proven first. With it, what 0.6.0 left for later: a real virtual machine, an animation between two Spaces, a machine on several
screens.

## 0.8.0: Community Feedback and Improvements

What the users of the alphas report comes first. The deferred functions above are looked at again according to it.

## 0.9.0: Polish, Accessibility and Distribution

Each tab and each card readable by Narrator (UI Automation): today the bar has one text, and only the selected element of Mission Control is read. Signature, and updates that
TabSpace proposes itself. Not needed for 1.0: everything that WindowTabs does.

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
