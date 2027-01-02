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
- **0.6.1-alpha.1 to alpha.5**: public alphas, 28 December 2026 to 2 January 2027. An installer, 21 languages, a settings window, themes, snap layouts, a guided tour, stacks, panes inside
  panes, security work, see below.

Now: what the alphas teach, which leads to **0.6.1**, see below.

## Where things stand

On 2 January 2027, in 0.6.1-alpha.5. Implemented is not the same as proven: [STATUS](docs/STATUS.md) says what each test covered.

| State | What |
|---|---|
| **Done, tested with test windows** | tabs, groups, Spaces, Mission Control, workspaces, commands, split view with panes inside panes, stacks, conditions in the rules, settings window, themes |
| **Done in part** | Snap: a group goes to half a screen, a zone of a layout or the whole screen, but the assistant of Windows still offers its other tabs. Narrator: one text for the whole bar. Right to left: Arabic only, not read by an Arabic speaker |
| **Experimental** | Spaces of the screens, Spaces of full screens (off at first); the picker of Windows 11 on the maximize button (on at first) |
| **Done, waiting for real use** | a real start of Windows with TabSpace, real virtual machines, a screen really unplugged, several screens with the single shadow or with tabs of their own size, stacks, nested panes and conditions with real applications, Windows 10 |
| **Not done** | in the lists "Deferred", "Left for later" and "Not done" below |

The sections of older versions say what was true then. What changed since is marked **done since**.

## 0.5.1: Tab Experience Plus (done)

Pinned tabs, several tabs chosen together, names, closing many, order of use, sides and sizes of the bar, bars that hide,
colors, groups that stay on top, applications opened from "+", sorting, files carried over the tabs, start with Windows.

Deferred at the time, **done since** in [0.6.1-alpha.5](#advanced-features-061-alpha5): stacks of tabs, and files released on the tab of a folder (Windows decides what the drop means, not the bar).

## 0.5.2: Command System (done)

A registry of commands, a palette, `tabspace-cli`, a page for the shortcuts, shortcuts for workspaces, Spaces and groups, corners and edges of the screen, gestures of the
mouse with keys held, applications left alone.

**Done since**: gestures of up to four movements, in [0.6.1-alpha.5](#advanced-features-061-alpha5). Still deferred, with the reason:

- **Gestures drawn with the mouse** (letters, shapes). They need the whole path of the pointer, a recognition that is wrong now and then, and a way to teach them.
  Directions with keys held do the same without a doubt. WindowTabs has them in its beta version, looked at on 2 January 2027.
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
- **The assistant of Snap, which offers the other tabs of the group.** The active window snaps and the group follows, but this assistant has no documented switch.

**Done since**: a size for each tab, in 0.6.1-alpha.4, as an option that is off at first ([guide](docs/LAYOUTS.md#a-size-for-each-tab)). Snap layouts and zones for the whole group, in 0.6.1-alpha.3.

## 0.5.4: Advanced Window Composition (done)

Split view with two to four tabs in one row or column, separators, commands, a tab dropped inside its group, layouts remembered. See
[the guide](docs/LAYOUTS.md) and `docs/research/split-view.md`.

**Done since**: a 2 × 2 grid in 0.6.1-alpha.3, a size for each tab in 0.6.1-alpha.4, panes inside panes, up to eight, in 0.6.1-alpha.5. Still left for later: layouts saved by name.

## 0.6.0: Advanced Spaces (done, real virtual machines aside)

Windows changes desktop on every screen at once, and no documented interface allows anything else. TabSpace therefore has Spaces of its own, one set for each screen, on
request. Full screens get theirs in the same way. [Guide](docs/SCREEN-SPACES.md), [study and measures](docs/research/independent-spaces.md).

Left for later:

- **A real virtual machine**: [what to check](docs/VIRTUAL-MACHINES.md#to-be-tried-with-a-real-one). Nothing is claimed before.
- **An animation between two Spaces.** The windows change at once. Moving them step by step would ask every application to follow, the slow ones included.
- **The taskbar without the windows of the other Spaces.** It would take a call that removes buttons one by one, and gives them back the same way: after a crash, someone would have to. Not tried.
- **A machine spread over several screens** as one Space.

## 0.6.1: Stabilization, languages, first alpha

The plan was to add no large function. It held for the first two alphas. The three next ones did add some: appearance and snap layouts, a tour and sizes of tabs, then the
[advanced features](#advanced-features-061-alpha5). Each step below says what it really brought. 0.6.1 itself comes only after its alphas:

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
- **Gestures of several movements**, up to four, with keys held. [Guide](docs/INPUTS.md).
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
