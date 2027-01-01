# Commands

Everything TabSpace does has one name. A shortcut, a menu, the palette, the command line, a corner of the screen, the wheel on an edge and a gesture all
start the same commands: they do the same thing, are refused for the same reasons, and are undone the same way.

| To start a command | Guide |
|---|---|
| Keyboard shortcut | [Shortcuts](INPUTS.md#shortcuts) |
| Command palette, `Ctrl+Alt+P` | [below](#palette) |
| Corner, edge, gesture | [Inputs](INPUTS.md) |
| Terminal, script, other program | [Command line](CLI.md) |
| Menus of the bar and of the icon | the usual actions, with their shortcut on the right |

## Palette

`Ctrl+Alt+P`, or the menu of the icon. Type a few letters, `Enter`.

| Just opened | While typing |
|---|---|
| ![The palette, just opened](images/palette-light.png) | ![Results of a search](images/palette-search-light.png) |

- It finds **commands**, and also open **tabs**, **groups**, **Spaces** and saved **workspaces**: `Enter` goes there.
- `>` first keeps only the commands, `@` the tabs and groups, `#` the Spaces and workspaces.
- Order: the whole name, its beginning, the beginning of a word, the initials (`mtr` finds *Move the tab right*), inside a word, letters scattered in order.
- A command that needs a target, such as *Move the group to a Space*, asks for it in a second step. `Escape` goes back one step, then closes.
- It acts on the group that was in front when it opened. A command that cannot run now is grey, and says why.
- Arrows, `Home`, `End`, `Page Up`, `Page Down` or the mouse choose a line. The shortcut of each command is on the right.
- When nothing is typed, the pinned commands (`Ctrl+P`) come first, then the last ones, then the most used. **Only names and numbers of uses are kept**, 12
  commands at most, in `state\commands.txt`: no title, no target, no time. *Forget the recent commands* empties the list, `recent-commands = no` turns it off.
- Titles of windows are searched on screen only. They are never written to a file.

## Maximize or restore a group

Double-click an empty part of the tab bar, use its maximize button or right-click a tab and choose **Maximize the group, or restore it**.
The same command is in the palette (`Ctrl+Alt+P`) and in **Settings > Keyboard shortcuts**. It has no default shortcut.
With the group in front, run `tabspace-cli command run windows.toggle-maximized`. This uses the monitor work area and keeps the group bar accessible.
Dragging a border to the edge does not set the maximized flag. See [group sizes](LAYOUTS.md#sizes).

## Reference

This part is written from the program itself, and a test fails when it is out of date. The keys are those of a new installation.
"A group in front": the active window is in a group, or the command line names one with `--group`.

<!-- commands: written by tests/commands.rs -->

### Tabs

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `tabs.next` | Next tab. Goes to the tab on the right, or below |  | a group in front | `Ctrl+Alt+Right` |
| `tabs.previous` | Previous tab. Goes to the tab on the left, or above |  | a group in front | `Ctrl+Alt+Left` |
| `tabs.last-used` | Last used tab. Goes back to the tab used before this one |  | a group in front |  |
| `tabs.go-to` | Go to tab number. Goes to a tab of this group by its place | tab number | a group in front |  |
| `tabs.activate` | Go to a tab. Goes to one tab, in any group and any Space | tab |  |  |
| `tabs.move-right` | Move the tab right. Exchanges the tab with the next one |  | a group in front | `Ctrl+Alt+Shift+Right` |
| `tabs.move-left` | Move the tab left. Exchanges the tab with the previous one |  | a group in front | `Ctrl+Alt+Shift+Left` |
| `tabs.show-list` | List the tabs. Opens the list of the tabs of this group |  | a group in front | `Ctrl+Alt+Down` |
| `tabs.show-menu` | Menu of the tab. Opens the menu of the tab in use |  | a group in front |  |
| `tabs.rename` | Name the tab. Gives the tab a name of its own. The window keeps its title |  | a group in front |  |
| `tabs.pin` | Pin or unpin the tab. A pinned tab stays first, reduced to its icon |  | a group in front |  |
| `tabs.color` | Color the tab. Gives a color to the tab, or to the chosen ones | `none`, `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink` | a group in front |  |
| `tabs.sort` | Sort the tabs. Sorts the tabs of this group once. Pinned ones stay first | `application`, `application-down`, `name`, `name-down`, `use`, `use-down` | a group in front |  |
| `tabs.new-group` | New group with the chosen tabs. Takes the chosen tabs out of this group, together |  | chosen tabs |  |
| `tabs.move-to-group` | Move the tab to a group. Moves the tab, or the chosen ones, to another group of this Space | group | a group in front |  |
| `tabs.move-to-space` | Move the tab to a Space. Moves the tab, or the chosen ones, to another Space | Space | a group in front, virtual desktops |  |
| `tabs.move-to-new-space` | Move the tab to a new Space. Creates a Space and moves the tab, or the chosen ones, there |  | a group in front, virtual desktops |  |
| `tabs.detach` | Detach the tab. The tab, or the chosen ones, become independent windows again |  | a group in front |  |
| `tabs.close` | Close the window. Asks the application to close this window. It may offer to save. Asks for `--yes` |  | a group in front |  |
| `tabs.close-selected` | Close the chosen tabs. Asks each chosen window to close. Asks for `--yes` |  | chosen tabs |  |
| `tabs.close-others` | Close the other tabs. Asks every other window of this group to close, except the pinned ones. Asks for `--yes` |  | a group in front |  |
| `stacks.create` | Make a stack of tabs. Puts the chosen tabs, or the one in use, under one name in the tab bar |  | a group in front |  |
| `stacks.select` | Select the tabs of the stack. Chooses every tab of this stack, for the commands that work on several |  | a group in front |  |
| `stacks.toggle-folded` | Fold or unfold the stack. A folded stack shows only its name, and its tabs that are on the screen |  | a group in front |  |
| `stacks.fold-all` | Fold every stack. Folds all the stacks of this group |  | a group in front |  |
| `stacks.unfold-all` | Unfold every stack. Shows all the tabs of this group |  | a group in front |  |
| `stacks.rename` | Rename the stack. Types its name in the tab bar |  | a group in front |  |
| `stacks.color` | Color the stack. Gives a color to this stack | `none`, `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink` | a group in front |  |
| `stacks.remove-tab` | Take the tab out of its stack. It stays in the group, beside the stack |  | a group in front |  |
| `stacks.move-right` | Move the stack right. Takes the whole stack past what is beside it |  | a group in front |  |
| `stacks.move-left` | Move the stack left. Takes the whole stack past what is beside it |  | a group in front |  |
| `stacks.move-to-group` | Move the stack to another group. It keeps its name, its color and the order of its tabs | group | a group in front |  |
| `stacks.new-group` | New group with the stack. Takes the stack out of this group, with all its tabs |  | a group in front |  |
| `stacks.dissolve` | Undo the stack. Its tabs stay in the group |  | a group in front |  |
| `stacks.close` | Close the windows of the stack. Each application is asked as by its own close button. Asks for `--yes` |  | a group in front |  |

### Groups

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `groups.new` | New group. Opens the list of the windows that can be put together |  |  | `Ctrl+Alt+G` |
| `groups.activate` | Go to a group. Brings a group to the front, in any Space | group |  |  |
| `groups.last-used` | Go to the last group. Goes back to the group in use before this one |  |  |  |
| `groups.toggle-taskbar-grouping` | One taskbar button for the group, or one per window. Only for this group, whatever the settings say |  | a group in front |  |
| `groups.add-windows` | Add windows to the group. Opens the list of the windows that can join this group |  | a group in front |  |
| `groups.open-application` | Open an application in the group. Starts an application whose window becomes a tab | application | a group in front |  |
| `groups.rename` | Name the group. Gives this group a name |  | a group in front |  |
| `groups.merge` | Merge the group into another. All the tabs of this group go to another group of this Space | group | a group in front |  |
| `groups.move-to-space` | Move the group to a Space. Moves the whole group to another Space. If a window does not follow, all come back | Space | a group in front, virtual desktops |  |
| `groups.move-to-new-space` | Move the group to a new Space. Creates a Space and moves this group there |  | a group in front, virtual desktops |  |
| `groups.toggle-topmost` | Keep the group on top, or not. The group stays above the windows of the other applications |  | a group in front |  |
| `groups.color` | Color the group. Gives a color to this group | `none`, `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink` | a group in front |  |
| `groups.set-icon` | Icon of the group. Shown in the bar, the switcher, Mission Control, the palette and the taskbar | `none`, `active`, `application`, `tabspace`, `work`, `code`, `web`, `mail`, `files`, `music`, `game`, `study`, `star`, `home`, `file` | a group in front |  |
| `groups.dissolve` | Dissolve the group. Every tab becomes an independent window again. Nothing is closed |  | a group in front |  |
| `groups.restore-dissolved` | Restore the last dissolved group. Puts together again the windows that are still open |  |  |  |
| `groups.dissolve-all` | Dissolve all the groups. A fresh start: every window becomes independent again, and no group comes back at the next start. Nothing is closed |  |  |  |

### Layout

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `layout.split-left-right` | Show two tabs side by side. The tab in use on the left, the last used one on the right, or the chosen tabs |  | a group in front |  |
| `layout.split-top-bottom` | Show two tabs one above the other. The tab in use on top, the last used one below, or the chosen tabs |  | a group in front |  |
| `layout.add-pane` | Show another tab beside. Chooses the tab to show beside the visible ones | tab number | a group in front |  |
| `layout.split-pane` | Divide the pane in use. The last tab used that is hidden takes the half of it on this side | `left`, `right`, `top`, `bottom` | a group in front |  |
| `layout.remove-pane` | Hide this pane. The tab stays in the group, and the others take its room |  | a group in front |  |
| `layout.close-split` | Show one tab at a time. Closes the split view. Every tab stays in the group |  | a group in front |  |
| `layout.swap-panes` | Swap the panes. The pane in use changes places with the next one |  | a group in front |  |
| `layout.equalize` | Give the panes the same size. As a double click on a separator does |  | a group in front |  |
| `layout.rotate` | Turn the split view. From side by side to one above the other, and back |  | a group in front |  |
| `layout.focus-next` | Next pane. Gives the keyboard to the next visible tab |  | a group in front |  |
| `layout.focus-previous` | Previous pane. Gives the keyboard to the previous visible tab |  | a group in front |  |
| `layout.focus-pane` | Go to the pane on a side. Gives the keyboard to the nearest visible tab in this direction | `left`, `right`, `top`, `bottom` | a group in front |  |
| `layout.move-pane` | Move the pane in use. It changes places with its neighbour on this side, or goes along that side of the group | `left`, `right`, `top`, `bottom` | a group in front |  |
| `layout.toggle-expanded` | Expand the pane, or restore the split view. The pane in use takes the whole group for a while |  | a group in front |  |

### Spaces

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `spaces.next` | Next Space. Goes to the Space on the right |  | virtual desktops |  |
| `spaces.previous` | Previous Space. Goes to the Space on the left |  | virtual desktops |  |
| `spaces.switch` | Go to a Space. Goes to one Space | Space | virtual desktops |  |
| `spaces.create` | New Space. Creates a Space and goes there |  | virtual desktops |  |
| `spaces.navigator` | Navigate the Spaces. Opens the small list of the Spaces and their groups |  |  | `Ctrl+Alt+Up` |
| `screen-spaces.enable` | Give each screen its own Spaces. Each screen changes alone. The virtual desktops of Windows stay as they are |  |  |  |
| `screen-spaces.disable` | Turn the Spaces of the screens off. Every window comes back. The Spaces and what they hold are remembered |  |  |  |
| `screen-spaces.next` | Next Space of the screen. Only this screen changes, unless the screens are linked |  |  |  |
| `screen-spaces.previous` | Previous Space of the screen. Only this screen changes, unless the screens are linked |  |  |  |
| `screen-spaces.switch` | Go to a Space of a screen. The screen of this Space shows it. The others do not change | Space |  |  |
| `screen-spaces.create` | New Space on the screen. Adds a Space to this screen and shows it |  |  |  |
| `screen-spaces.rename` | Name the Space of the screen. Gives a name to the Space that this screen shows |  |  |  |
| `screen-spaces.remove` | Remove a Space of a screen. Only an empty Space can be removed, and a screen keeps at least one | Space |  |  |
| `screen-spaces.move-right` | Move the Space of the screen right. Exchanges the Space that this screen shows with the next one |  |  |  |
| `screen-spaces.move-left` | Move the Space of the screen left. Exchanges the Space that this screen shows with the previous one |  |  |  |
| `screen-spaces.move-group` | Move the group to a Space of a screen. The whole group goes there, with its layout | Space | a group in front |  |
| `screen-spaces.move-window` | Move the window to a Space of a screen. The window in use goes there, with its group if it has one | Space |  |  |
| `screen-spaces.toggle-everywhere` | Keep the window whatever the Space, or not. The window in use, or its group, stays when its screen changes |  |  |  |
| `screen-spaces.toggle-linked` | Link the screens, or not. Linked, all the screens go to the Space of the same place together |  |  |  |
| `screen-spaces.go-back` | Take the Spaces back to their screen. For a screen that is plugged in again: its Spaces waited on the main one |  |  |  |
| `screen-spaces.toggle-full` | Between the full screen and the rest. Goes to the Space of an application in full screen, such as a virtual machine, or back to what was there |  |  |  |
| `screen-spaces.show-all` | Show every window of the Spaces. Brings back all that waits in another Space, until a screen changes again |  |  |  |

### Workspaces

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `workspaces.manage` | Workspaces. Opens the list of the saved workspaces |  |  |  |
| `workspaces.save` | Save a workspace. Chooses what to save: this Space, or several |  |  |  |
| `workspaces.preview` | Open a workspace. Shows what would move, start and be created. Nothing is done before you say so | workspace |  |  |
| `workspaces.restore` | Restore a workspace. Puts the open windows back at once. Starts no application and creates no Space | workspace |  |  |
| `workspaces.cancel` | Stop the restoration. Stops the restoration under way |  |  |  |
| `workspaces.undo` | Undo the last restoration. Puts the windows back where they were before it |  |  |  |
| `workspaces.rules` | Automatic rules. Opens the rules that sort new windows |  |  |  |
| `workspaces.pause-rules` | Pause or resume the automatic rules. New windows are left alone while the rules are paused |  |  |  |

### Navigation

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `switcher.next-group` | Next group. Goes through the groups, always in the same order |  |  |  |
| `switcher.previous-group` | Previous group. Goes through the groups the other way |  |  |  |
| `mission-control.open` | Mission Control. Shows every Space, group and window |  |  | `Ctrl+Alt+M` |
| `palette.open` | Command palette. Finds commands, tabs, groups, Spaces and workspaces |  |  | `Ctrl+Alt+P` |
| `switcher.open` | Switcher. Goes to a group or a window, the last used first |  |  | `Ctrl+Alt+S` |

### Windows

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `windows.minimize-group` | Minimize the group. Minimizes the group with all its tabs |  | a group in front |  |
| `windows.toggle-maximized` | Maximize the group, or restore it. The group fills the screen, or takes its size back |  | a group in front |  |
| `windows.show-desktop` | Show the desktop. As Win+D does. Once more, the windows come back |  |  |  |

### Appearance

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `appearance.toggle-vertical-tabs` | Vertical tabs, or not. The tabs of this group go to the left, or back to their usual side |  | a group in front |  |
| `appearance.bar-side` | Side of the tabs. Side where the tabs of this group are | `default`, `top`, `bottom`, `left`, `right` | a group in front |  |
| `appearance.bar-size` | Size of the tabs. Size of the tabs of this group | `default`, `normal`, `compact`, `icons` | a group in front |  |
| `appearance.toggle-hidden-tabs` | Hide the tabs, or not. The tabs of this group hide until the pointer comes |  | a group in front |  |
| `appearance.show-tabs` | Show the hidden tabs. Brings out tabs that hide, until you are done |  | a group in front |  |
| `appearance.theme` | Theme. Colors of TabSpace | `system`, `light`, `dark` |  |  |

### Settings

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `settings.screen-spaces` | Spaces of the screens. What belongs to them, and which screen the commands are for |  |  |  |
| `settings.open` | Open settings. Opens TabSpace settings |  |  |  |
| `settings.shortcuts` | Keyboard shortcuts. Lists every command with its shortcut, and changes them |  |  |  |
| `settings.inputs` | Corners, edges and gestures. Chooses what the mouse can start |  |  |  |
| `settings.pause-inputs` | Pause or resume corners, edges and gestures. They do nothing until you resume them, or restart TabSpace |  |  |  |
| `settings.integration` | Switcher and Windows. Settings of the switcher, and what TabSpace takes over from Windows |  |  |  |
| `settings.toggle-alt-tab` | Give Alt+Tab to TabSpace, or back to Windows. With TabSpace, Alt+Tab goes through the groups |  |  |  |
| `settings.toggle-taskbar` | One taskbar button per group, or per window. Applies to every group that has no choice of its own |  |  |  |
| `settings.reset-integration` | Give everything back to Windows. Alt+Tab, the taskbar and the Spaces are as without TabSpace. Groups and workspaces stay |  |  |  |
| `settings.language` | Language. Chooses the language of TabSpace |  |  |  |

### Application

| Command | What it does | Given | Needs | Keys |
|---|---|---|---|---|
| `application.forget-recent` | Forget the recent commands. Empties the list of the commands last used in the palette |  |  |  |
| `application.tour` | Take the tour. Shows what TabSpace does, one tip at a time |  |  |  |
| `application.quit` | Restore everything and quit. Every window goes back to its own place. Nothing is closed. Asks for `--yes` |  |  | `Ctrl+Alt+Shift+Q` |

<!-- end of the commands -->

## For other programs

Shortcuts and scripts keep the names of the first column: they are meant to stay the same from one version to the next.
