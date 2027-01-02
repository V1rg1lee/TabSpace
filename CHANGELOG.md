# Changelog

## 0.6.1-alpha.5 (2 January 2027, [pre-release](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5))

- **Security**: a false library of Windows, such as `dwmapi.dll`, placed beside the portable program was loaded and ran with it.
  Libraries now come from the folder of Windows only. All the versions before this one are concerned. Keep the
  portable version in a folder of its own, not among downloads. [Advisory](https://github.com/V1rg1lee/TabSpace/security/advisories/GHSA-x2qr-qm8r-hh95).
- **Stacks of tabs**: tabs of a group folded under one head, with a name and a color. Made from chosen tabs, moved as a whole,
  remembered, found by Mission Control and the palette. Fourteen commands.
- **Panes inside panes**: a split view holds up to eight tabs, in rows and columns inside each other. A tab dropped near a
  side of a pane takes half of this pane. Dropped on a side of the whole group across the present layout, it now takes that whole
  side, where it used to turn the layout.
- **Rules with conditions**: the title, the program, the class or the kind of window, all of them or any. Wildcards `*` and `?`.
  A rule can put a window in a stack. A page says what the rules would do with the open windows, and applies them if asked.
- **Gestures of several movements**, such as down then right, with their own commands. The screen shows the arrows that were
  understood. How straight and how long are settings. One box turns the gestures on, with keys to hold already chosen.
- **Files released on the tab of a File Explorer window** go into its folder. Windows copies or moves them, and asks its usual
  questions. Tried with the File Explorer of one computer. Settings > Groups can turn it off.
- **Fixed**: a busy application minimized right after its tab was clicked could come back once.
- **Fixed**: a crash in the seconds after a workspace was restored could bring back the split view that was there before.
- **Fixed**: when it turned off Alt+Tab or the wheel on the edges, TabSpace could in rare cases have asked a thread of another program to end.
- **Fixed**: TabSpace could end by itself while a file was carried over the tab of a folder.
- **Fixed**: settings and rules that could not be read were replaced by empty ones at the next change. They are now kept beside, as `.unreadable`.
- **Fixed**: a power cut just after a change could leave empty settings, and one damaged byte hid the whole recovery journal.
- **Fixed**: when Windows refused to give one of its objects, TabSpace, or the process that helps it, ended instead of
  going on without.
- **Fixed**: a file carried quickly over the tab of a folder could stay held by the program it came from until that
  program was closed.
- **Lighter**: a gesture no longer waits for the disk to remember the groups.
- **Lighter**: the bar of a minimized or hidden group is no longer drawn at each change of a title, and a group that is formed
  or dissolved writes its files once instead of once per window.

- **Settings > About > Resources** shows what TabSpace costs: its private memory and what it is made of, its processor time
  now and since the start, its threads and the objects of Windows it holds. Its second process is counted too. The figures
  are read every second, only while the page is shown.
- Mission Control says why a group or a window cannot go to another desktop, each time, and tries again at each move. Before,
  one failure stopped these moves without a word until the next start, and the only message was a notification of Windows.
- When Windows Explorer does not show the desktop, TabSpace names this cause.

## 0.6.1-alpha.4 (1 January 2027, [pre-release](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.4))

What was tried, and what was not: [status](docs/STATUS.md), [known issues](docs/KNOWN-ISSUES.md).

- A button `…` on the bar opens the main actions of the group: add or detach a window, name, sort, maximize, dissolve.
- Dissolve all the groups at once, from the menu near the clock, the palette or Settings > Groups. None comes back at
  the next start, and "Restore the last dissolved group" takes them all back while TabSpace runs.
- A new group puts the windows of each application side by side. Settings > Groups keeps the order of your choice instead.
- At its first start, TabSpace says what it is for and how to leave it, and offers a tour: eleven tips, one for each
  main feature. Each goes on when you make the gesture, or with "Next". Settings > General starts it again.
- The first group shows three tips, once. The first time groups come back by themselves, TabSpace says so and offers to
  dissolve them.
- Use the icon font of Windows 10 when the one of Windows 11 is missing, and say once that this version of Windows was
  never tried. **Not verified on Windows 10** (#38).
- The shadows of the windows of a group [add up](docs/BENCHMARKS.md#shadow-of-a-group). A group now has the
  shadow of a single window: the tabs that are not shown wait outside the screens. Settings > Groups can turn it off (#38).
- Each tab can keep its own size: the group takes the size of the tab that is shown, and its tabs stay where they are.
  Settings > Groups turns it on.
- `Win+←` then `Win+→` no longer leaves a group on the left from time to time.
- A group is no longer placed while Windows still moves its windows after a change of the screens.

## 0.6.1-alpha.3 (31 December 2026, [pre-release](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.3))

Some defects remain that do not happen each time: [known issues](docs/KNOWN-ISSUES.md), [what was tested](docs/STATUS.md).

- Recheck the stacking order of the remaining tabs when the active tab leaves a group.
- Keep the selected tab when the group bar maximizes or restores the group.
- Recheck background tabs that extend beyond the group after a resize.
- Keep group bounds during tab activation and recheck delayed window placements (#38).
- Double-click empty tab bar space or use the tab menu to maximize or restore a group. Choose the size of new groups
  in Settings > Groups. Sessions remember maximization separately from normal bounds.
- Select all eligible windows in the list with Ctrl+A, clear the selection or adjust individual rows when creating
  a group or adding windows. The picker shows the selected count.
- The notification area menu keeps eight everyday commands and shows extra actions only when available.
  Find configuration pages by their previous menu names in Settings search.
- Create custom snap layouts in Appearance or directly in the TabSpace picker.
- Arrange four panes in a grid, choose two-pane ratios and reuse proportions in the same group.
  Pane swaps animate when motion is enabled.
- Try colors on sample tabs and preview tab size and position in Appearance.
- TabSpace menus, including the notification area and close confirmation, use themed rows, icons and rounded highlights.
  High contrast keeps system menus.
- All 20 translations now cover custom layouts, split grids, pane proportions and sample tab colors.
- Tab bar themes and the snap layout picker settings are translated into all 20 supported languages.
- Preview ten tab bar themes, edit colors and gradients, and import or export a `.tabspace-theme` file.
  A group can keep its own theme in its appearance menu, including when saved to a workspace.
- Choose Windows 11 or TabSpace snap layouts in Appearance. Hold Shift before hovering over the group maximize button
  to use the other picker. Windows 11 suggestions are experimental and enabled by default.
- The group icon menu previews application icons, the TabSpace logo and built-in symbols.
- The active tab marker and split handles follow the group color. The full-length line beside the active pane is gone.
- Group bars now have minimize, maximize or restore, and close buttons. Hide the group close button in Appearance.
  Closing several windows asks for confirmation. Hover over maximize to preview and choose a screen layout.
- Left-click the TabSpace notification icon to open settings. Right-click for quick actions, including New group.
  The command palette offers `settings.open` and it can be assigned a shortcut. Press Ctrl+F in settings to
  search the categories. Appearance cards, per-application colors and exclusions use the same preferences as the menus.
- Tray commands, shortcuts and the command palette open their pages in the same settings window.
  The command palette is also available from the tray menu.
- The new settings window and its command are translated into all 20 supported languages alongside English.
- The tab menu has icons for common actions and swatches for the preset colors. Choose any custom color
  in the Windows color picker for a tab, a group or all tabs of an application.
- Dragging a tab moves it with the pointer while neighboring tabs slide into place. This follows the
  animation preferences in TabSpace and Windows.

## 0.6.1-alpha.2 (30 December 2026, [pre-release](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.2))

### Names

- The name of a group, a tab, a Space or a workspace is edited in its place, in the colors around it, without a frame of its own. The tabs move while the name of their group is typed.

### Languages

- Russian is available in the interface, the installer and the six introductory guides.
- Polish is available in the interface, the installer and the six introductory guides.
- Turkish is available in the interface, the installer and the six introductory guides.
- Italian is available in the interface, the installer and the six introductory guides.
- Vietnamese is available in the interface, the installer and the six introductory guides.
- Indonesian is available in the interface, the installer and the six introductory guides.
- Ukrainian is available in the interface, the installer and the six introductory guides.
- Thai is available in the interface, the installer and the six introductory guides.
- Hindi is available in the interface, the installer and the six introductory guides.
- Czech is available in the interface, the installer and the six introductory guides.
- Arabic is available in the interface, the installer and the six introductory guides. Arabic uses right-to-left layout and six plural forms.
- In Arabic, the interface and the installer go from right to left: bars, menus, pages, palette, Mission Control, switcher. The arrow keys follow what is seen; moving a window to the left still moves it to the left.
- Names, paths and keys inside an Arabic sentence keep their own direction.

## 0.6.1-alpha.1 (28 December 2026, [pre-release](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1))

First version meant to be given to others, with an installer or as a portable archive.

### Languages

- **Ten languages**: English, French, Simplified and Traditional Chinese, Japanese, German, Spanish, Brazilian Portuguese, Korean and Dutch, in the interface, the installer and the six
  introductory guides. Checked by programs and looked at on one computer, not read by native speakers yet.
- **The interface can be translated without compiling**: one text file for each language, in the folder `locales`. Icon > **Language…** applies it at once. [How to translate](TRANSLATING.md).
- What a file lacks or says wrongly stays in English, and no file can prevent the start.
- `tabspace-cli language list`, `language new` and `language check`: a template and a check for translators.
- The palette finds a command by its words in the chosen language and in English. With `--json`, the answers stay in English.
- Buttons and texts stay inside the pages when they are longer than in English.
- A description too long for its place beside the title of a page is written whole at the top of the page, instead of being cut.
- Chinese has its own fonts, and lines of Chinese and Japanese break where they should.

### Getting out of it

- **Show every window of the Spaces** in the menu of the icon, when the screens have their own Spaces.
- `restore-windows.cmd` in the archive: puts everything back with a double-click. [Recovery guide](docs/RECOVERY.md).

### Fixes

- **A video in full screen in VS Code did not leave its screen** when another Space was shown: it stayed behind the other windows. The windows of Chromium cancel a move that comes
  without their size, and come back when another one takes the front. Browsers made with Chromium should be concerned too: not tried.

### Distribution

- **An installer**, for one user and without administrator rights: folder, starting point (Standard or Enhanced), shortcuts, start with Windows. An update keeps the settings and asks nothing again; a removal
  puts the windows back first, and keeps the settings unless told otherwise. [Install, update, remove](docs/INSTALL.md).
- The portable archive stays, with the same programs. Its name now ends with `-portable.zip`.
- Nothing to install first: the C runtime is inside the executables. Until 0.6.0 they needed `VCRUNTIME140.dll`, which a new Windows does not have.
- [Quick start](docs/QUICKSTART.md), [user guide](docs/USER_GUIDE.md), [known issues](docs/KNOWN-ISSUES.md), [notices](THIRD-PARTY-NOTICES.txt) of the components of others.

### Documentation

- New README, with a recording of TabSpace at work, a video in full screen included, and a quick start for people who never used such a program.
- The guides say plainly that the windows behind a tab wait outside the screens, and what brings them back.
- [List of what to translate](docs/i18n/MANIFEST.md), planned languages, and a tool that says which translated text or page is behind English: [how](TRANSLATING.md#following-the-english-texts).

### Files

- New optional line `language` in `settings.txt`, new folder `locales`. 0.6.0 ignores both.

### Tests

- `language-real`: every page, menu and screen with the real translations, with pictures to look at.
- `local-browser`: a window that behaves in full screen as those of Chromium do.
- The real applications of the tests write in empty folders of their own. Until 0.6.0, VS Code also opened the storage that its windows share, which belongs to the user.

## 0.6.0 (not released)

### Spaces of the screens

- **Each screen can have its own Spaces and change alone**, which the desktops of Windows cannot do. Off by default: icon > **Spaces of the screens…**
  [Guide](docs/SCREEN-SPACES.md).
- Groups, split views and lone windows go with their Space, keep their place, and return after a crash, an exit or a screen that goes away.
- Mission Control, the switcher, `tabspace-cli` and the workspaces know them. New commands `screen-spaces.*`, without a shortcut at first.
- Choosing a window of another Space in the taskbar or with Alt+Tab takes its screen there.

### Full screens and virtual machines

- **An application of your choice gets its own Space when it goes full screen**, and one command goes there and back. Off by default.
- Virtual machines and remote sessions are recognized by their program: TabSpace says which keys give the keyboard back. Tried with a simulated machine only.
  [Guide](docs/VIRTUAL-MACHINES.md).

### Files

- New file `screen-spaces.txt`, new optional lines `screen-spaces…` in `settings.txt`, and `screen-space` in the workspaces. Those of 0.5.4 are read as before, and
  0.5.4 ignores what it does not know.

## 0.5.4 (not released)

### Split view

- **Two to four tabs of a group visible at once**, side by side or one above the other, with separators. [Guide](docs/LAYOUTS.md).
- Hold a tab near a side of its own window for a third of a second, or right-click it > **Split view**, or use one of 11 new commands. None has a
  shortcut at first.
- The panes move, resize, dock, maximize, minimize and change Space as one group. By the bar, they move in the same frame.
- Mission Control and the switcher show each pane, live, and take you straight to it.
- The layout comes back at the next start and with a workspace.

### Fixes

- A window maximized by its application while it was behind the others could stay maximized there, and never take the place of the group
  back. Older than 0.5.3 (`maximized-under`).

### Files

- `groups.txt` has a new optional line `v`, and the workspaces a new optional key `layout`. Files of 0.5.3 are read as before, and 0.5.3 ignores
  what it does not know: only the layout is lost when going back.

## 0.5.3 (not released)

[Guide](docs/INTEGRATION.md) for all of it.

### Switcher

- **`Ctrl+Alt+S`**: one tile for each group and each other window, the last used first, with live images. Arrows go into the tabs. On this Space or on all of them.
- New commands: last used group, next and previous group in the order of use.
- **Alt+Tab can open it**, if you want. Off by default. Windows keeps Alt+Tab in full screens, remote desktops, virtual machines and applications left alone.

### Taskbar

- **One button for a group**, with its name. Off by default, with a choice for each group. What the windows said before always comes back: normal exit, guardian, next start, `restore`.

### Groups

- **An icon**: the application in front, one of the applications, TabSpace, one of its signs, or your own `.ico` file.

### Fixes

- The command *Size of the tabs* said "Done" and changed nothing.
- A tab whose application asks a question gives the keyboard to the question, not to the window behind it. When several windows were closed together, `Enter` could do nothing.
- A group given up with `Escape` over a screen of another density could still come back 25 % too large, if its application was slow to follow. The fix of 0.5.2 was not complete.

### Files

- `settings.txt` has new optional lines; `groups.txt` and the workspaces have new values for `icon` and a line `taskbar`. Those of 0.5.2 are read as before, and 0.5.2 ignores what it does not know.
- `journal.txt` can hold records about the taskbar, unknown to older versions: quit 0.5.3 before going back to one of them.
- `Ctrl+Alt+S` is a new shortcut. If your settings already use it, yours stays.

## 0.5.2 (not released)

### Commands

- **One list of commands**, used by the shortcuts, the menus, the palette, the command line and the mouse. [Reference](docs/COMMANDS.md).
- **Command palette**, `Ctrl+Alt+P`: finds commands, tabs, groups, Spaces and workspaces. The last commands come first, a pinned one stays there. Only names of commands are
  remembered, and this can be emptied or turned off.
- **`tabspace-cli.exe`**: runs commands and lists what is open, for scripts, with `--json`. It never starts TabSpace. [Guide](docs/CLI.md).
- New commands: go to a tab, group or Space by name, next and previous Space, minimize or maximize the group, show the desktop, vertical tabs.

### Shortcuts

- **A page to change them**: search, conflicts told before saving, defaults given back on request.
- **Shortcuts for one workspace, one Space or one group.** Restoring by a shortcut starts no application.

### Mouse, all off at first

- **Corners** of the screen, **wheel on an edge**, **gestures** in four directions with keys held.
- **Applications left alone** by the shortcuts, corners, edges or gestures. They can still be grouped.

### Fixes

- A window outside any group finds its size again when a workspace brings it, or an undo takes it back, to a screen of another density.
- A group dragged by its bar up to a screen of another density, then given up with `Escape`, comes back at its own size.

### Files

- `settings.txt` has new optional lines, and `state\commands.txt` is new. Those of 0.5.1 are read as before.
- `Ctrl+Alt+P` is a new shortcut: if another program has it, TabSpace says so and goes on.

## 0.5.1 (not released)

### Tabs

- **Pinned tabs**: at the start of the bar, as icons, left out of the closing of several windows.
- **Several tabs at once**: `Ctrl`+click and `Shift`+click, then move, detach, pin, color or close them together.
- **A name for one tab**: double-click. The window keeps its own title.
- **Close several windows**: the others, before, after, same application. Always the ordinary request; the one that asks a question comes to the front.
- **Go back** to the last tabs used, **go straight** to tab 1 to 9: shortcuts to choose, none at first.
- **Sort** by application, name or last use, only when asked.
- **Open an application in the group**, from a right click on `+` or the menu of a tab.
- **Carry a file** onto a tab: its window comes up, to release it there.

### Bar

- On the **top, bottom, left or right**, for all the groups or for one.
- Icons only, or **hidden** until the pointer rests on its line.
- Colors for tabs, applications and groups, icons for groups, choice for the `×`.
- **Always on top**, for one group.

### Mission Control

- Pins, names, colors and icons are shown, and names are searched.
- Several windows chosen across groups and Spaces, then dragged together. The menu of the tabs works there too.

### Windows

- **Start with Windows**, off until asked for.

### Fixes

- A group whose windows were all taken to make another one no longer loses the last of them on the way.

### Files

- `groups.txt` and the workspaces have new optional lines. Those of 0.5.0 are read as before.

## 0.5.0 (not released)

### Workspaces

- **Save** one or several Spaces, or a group: applications, groups, order of the tabs, tab in front, places, screens. No title, document or command line.
- **Restore**: shows what will happen, reuses the open windows, puts everything back, then says what is missing and why. Nothing is closed. It can be
  cancelled, and undone.
- **Missing applications** start only if asked, without argument or shell, and count only once their window is there.
- Places follow the screen by its model, and stay visible when the screen is gone.
- **Import and export**: an imported workspace starts nothing and has no active rule.
- A window of its own to manage them, with the mouse or the keyboard.

### Automatic rules

- New windows of an application can join a named group, go to a Space, or be left alone. None at first.
- Each window is looked at once, never while the user moves something, and never brought back against the user.
- The menu of a tab says which rule placed it. The rules can be paused.

### Mission Control

- Two groups joined, a window given to a group, tabs in another order, with the mouse or `Ctrl` and an arrow.
- **Save this Space…** and **Workspaces…**.

### Fixes

- An empty text sent to Windows could stop TabSpace.
- Names lose the characters that nobody sees, such as the marks that reverse the direction of a text.

### Tests

- A Start menu left open by a scenario no longer spoils the next ones.
- Each test has a state folder of its own, even if Windows gives the number of a process again.
- Format, lints, unit tests and the release build are checked on GitHub for each push.

## 0.4.0 (not released)

### Mission Control

- **Every Space on one screen** (`Ctrl+Alt+M` or the icon): the Spaces at the top, the groups, tabs and other windows of the
  selected one below, with live previews. Looking at a Space does not go there.
- **Search by typing**, in every Space: application, title, group, Space. Titles stay in memory and are never written.
- **Go anywhere at once**: a tab of another Space comes to the front, with the keyboard, without showing anything else on the way.
- **Drag and drop**: a group to another Space; a tab or a window into a group, next to another window, to a Space or a new one. If
  Windows refuses, or if TabSpace stops in the middle, the window comes back.
- Create, rename and remove (empty, twice `Delete`) a Space.
- It opens on the screen of the pointer, or of the active window (`mission-control-screen`). Its transitions follow the setting of
  Windows, or `animations = no`.
- If it cannot be drawn, the list of Spaces opens instead.

### Fixes

- **The bar no longer stays behind its window** when another application gives the front back. Windows does tell about the new
  order, but through a hook that TabSpace did not have.
- **A group minimized while TabSpace checks it stays minimized.** Windows announces a minimization late when the application is
  busy; the window showed again for a moment, and its next return could minimize the whole group again. Also in 0.3.0.
- A crash of the program that talks to the virtual desktops is noticed at once. Windows kept it for one to four seconds to write
  its report, and TabSpace waited.
- Rounded shapes are drawn faster.

### Tests

- The bench only changes desktops that it created, known by their identity, and nothing else can: the helper refuses too.

## 0.3.0 (not released)

### Groups

- **A group dragged by its TabSpace bar can be maximized or put on a half of the screen**, like by its title bar: top, left and
  right edges. The place is shown before the release. Pulled away, the group takes its own size back. A maximized group can
  now be moved by its bar.

### Spaces

- **List of the Spaces** (`Ctrl+Alt+↑` or the icon): where you are, which groups are where, go there with the arrows, a digit or
  a click, `F2` to rename, last row for a new one. The icon near the clock tells the current Space.
- **Groups find their Space again** when TabSpace restarts. `restore-spaces = yes` also sends them back there after a restart
  of the computer. No application is started and no desktop is made again.
- **A Space is a virtual desktop of Windows**, and each group knows the one it lives on. Groups and bars follow the native
  switch (four fingers, `Win+Ctrl+arrows`, Task View).
- **A group moves to another Space from the menu of a tab**, new or not, with all its windows, its name, its place and the tab
  in use. You stay where you are. If a window does not follow, or if TabSpace dies in the middle, all come back.
- A window taken to another desktop from the Task View leaves its group, with its own size. When a desktop is removed, its
  group stays whole on the desktop where Windows brings it.
- The bar no longer waits for the program that talks to the virtual desktops: up to 2.5 s in 0.2.0 when it did not answer.
- **Changed**: a desktop created on request belongs to you. 0.2.0 removed it when it stopped; TabSpace now leaves it, and
  the windows on it, where you put them.

### Keyboard and touchpad

- **Every shortcut can be changed or removed** in `settings.txt`. `wrap = no` stops at the last tab.
- A shortcut no longer changes the tabs of a group that just left for another desktop.
- [Guide](docs/GESTURES.md) for three fingers (tabs) and four fingers (Spaces). TabSpace changes no setting of Windows.

### Fixed

- Quitting right after a group was sent to a new desktop could leave this desktop behind, empty.
- The field for a name could close at once when the window before it gave the keyboard back late.

## 0.2.0 (not released)

### Tabs and groups

- **A tab can be dropped on another group**, at the place shown by a mark, or on the title bar of a lone window to form a
  new group with it. Dropped anywhere else, it becomes a separate window again **at its original size**, even if it was
  maximized. In 0.1.2 it kept the size of the group.
- **Two groups merge** when one is dropped on the bar of the other, by its own bar or by the title bar of its application.
  Order and tab in use are kept.
- A lone window dropped on a bar goes where the mark shows, no longer at the end.
- Nothing changes before the release, and `Escape` gives up. A card beside the pointer says what will happen.
- **Groups have a name**, shown in the bar and remembered. Right-click, or double-click on the name.
- The same moves exist in the menu of a tab: move to a group, new group, merge into.
- The last dissolved group can be restored from the icon near the clock.
- The tab in use is remembered without waiting for another change.

### Bar

- **Full bars**: tabs keep a readable width. The others are reached by a list (arrow button, `Ctrl+Alt+↓`) or the wheel.
- **Preview** of an inactive tab under the pointer, drawn by Windows. Can be turned off (`previews`).
- The bar has a text for screen readers: group, tab in use, title.

### Fixed

- **TabSpace crashed when a group was maximized by dragging it to the top of the screen** (since 0.1.2). The guardian put
  the windows back, but the groups were gone until the next start. The group now also comes back to where the drag
  started.
- A group made while another application was in use could have its windows behind that application, and its bar missing
  for a moment after a click.

### Tests

- **A test can no longer reach the data of the user.** Programs refuse to run in a test without a folder made for it, and
  group only test windows (`src/recovery/isolation.rs`).
- 17 more scenarios: tabs (series `tabs`), snapping with the mouse, isolation.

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
