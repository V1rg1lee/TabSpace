# Switcher, Alt+Tab, taskbar and icons

Everything here is in the menu of the icon, **Switcher and Windows…**. Alt+Tab and the taskbar stay as Windows makes them until you change that. The button
**Give everything back to Windows** on this page, or the command `settings.reset-integration`, undoes both at once: groups, workspaces and icons stay.

## The switcher

`Ctrl+Alt+S` shows one tile for a group and one for each other window, the last used first. It does not depend on Alt+Tab.

![The switcher, open on the tabs of a group](images/switcher-light.png)

| Key | Effect |
|---|---|
| `Tab`, `Shift+Tab`, `←`, `→` | next, previous. The tabs of a group, once inside it |
| `↓`, `↑` | next row, then into the tabs of the group; back out |
| `1` to `9` | that tab of the chosen group, at once |
| `Space` | this Space, or every Space |
| `Enter`, a click | go there, on its Space if needed |
| `Escape`, a click elsewhere | nothing changes |

It opens on the screen of the window in use. The images are drawn by Windows from the live windows, as in Mission Control: TabSpace never receives them. Without images, icons
are shown instead (**Live previews** on the page).

Three commands do the same without showing anything, and can have a shortcut: `groups.last-used` (there and back between two groups), `switcher.next-group` and
`switcher.previous-group` (in the order of the last use). The order is kept in memory only, for 64 places at most, and is forgotten when TabSpace stops.

## Alt+Tab, if you want it

Off by default. Turned on, `Alt+Tab` opens the same switcher: `Tab` next, `Shift+Tab` back, arrows into the tabs, `Escape` to give up, and releasing `Alt` goes there. A short
press goes back to the last one without showing anything.

Windows keeps Alt+Tab for itself: no program can ask for it as a shortcut. TabSpace has to look at the keys before the other programs, with a keyboard hook (`WH_KEYBOARD_LL`).
What limits it:

- the hook exists only while the option is on, in a thread that does nothing else;
- it keeps `Tab` pressed with `Alt`, and the keys of the switcher while it is open. `Alt` itself always goes through, so it cannot stay stuck. Nothing typed is kept or written;
- if TabSpace does not answer within half a second, the next `Alt+Tab` is the one of Windows. If TabSpace dies, Windows removes the hook.

**Windows keeps Alt+Tab** in a full screen (games, videos), in remote desktops and virtual machines, in front of the applications that you left alone
([Inputs](INPUTS.md)), in front of a program run as administrator, and on the screens of Windows itself (lock, passwords).

If Windows ever finds the hook too slow, it drops it without a word: Alt+Tab is then the one of Windows, until the option is turned off and on, or TabSpace started again.

## One button in the taskbar for a group

![A group in the taskbar, with the star given to it](images/taskbar-group.png)

Off by default. The windows of a group share one button, with the name of the group. A click on it shows all of them, as for the windows of one application, and the one that you choose becomes the
active tab.

**What it is**: the grouping made by Windows itself, asked for by documented properties of the windows. No button is removed, no button is imitated.

**What it is not**: a real button of TabSpace. So:

- a click shows the windows of the group, it does not minimize the group;
- "Close all windows" in the menu of the button asks every window to close, pinned tabs included: Windows does not ask TabSpace. The cross on one image closes one window, as usual;
- the icon follows the first window, unless you give the group an icon;
- a button cannot be pinned while its windows are in the group. Buttons that are pinned already do not change;
- if the taskbar is set to never combine its buttons, Windows shows one for each window, side by side;
- another taskbar or dock may read these properties in its own way: **not verified**.

One group can differ from the others: right-click a tab, look of the group, **One button in the taskbar**, or `groups.toggle-taskbar-grouping`.

### What is written, and how it comes back

Four properties of each window of the group, by `SHGetPropertyStoreForWindow`. Windows keeps them with the window, and they go with it.

| Property | Written | Comes back |
|---|---|---|
| `RelaunchDisplayNameResource` | name of the group | as it was, most often absent |
| `RelaunchIconResource` | icon of the group, only if it has one | same |
| `PreventPinning` | yes: this button could not start the group | same |
| `AppUserModel.ID` | `TabSpace.Group.…`, the same for the group | same. An application that had its own identifier finds it again |

1. What the window said before is in `state\journal.txt`, on the disk, **before** anything is written. If it cannot be, nothing is written.
2. It comes back when the window leaves the group, when the group is dissolved, when the option is turned off, and when TabSpace quits.
3. If TabSpace is killed, the guardian does it. If the guardian is killed too, the next start does it, or `tabspace.exe restore`. **While no process of TabSpace is alive, nothing can
   do it**: the windows keep one button, and work as usual.
4. Before writing, the process of the window and its creation date are compared: a number that Windows gave to another window is left alone.
5. What an application changed by itself in the meantime stays.
6. Each window is read again. A record is forgotten only once the window says what it said before.

A version before 0.5.3 does not know these records: quit 0.5.3 before going back to one.

## Icon of a group

Right-click a tab, look of the group, **Icon**. It is shown in the bar, the switcher, Mission Control, the palette and the taskbar, and saved with the workspaces.

- **The application in front**, or one of the applications of the group. The taskbar does not follow the application in front: its button would blink at each tab.
- **TabSpace**, or one of ten signs, in the color of the group.
- **A file** `.ico` of at most 1 MB. It is checked, then copied to `state\icons`; where it came from is not written. In a workspace opened on another computer, the group has no icon.

![The same group with four icons: a sign, TabSpace, an application, a file](images/group-icons-light.png)

Nothing is downloaded.

## In the settings file

| Key | Values | Default |
|---|---|---|
| `switcher` | a shortcut, or `none` | `Ctrl+Alt+S` |
| `switcher-spaces` | `current`, `all` | `current` |
| `switcher-previews` | `yes`, `no` | `yes` |
| `alt-tab` | `yes`, `no` | `no` |
| `taskbar-groups` | `yes`, `no` | `no` |

If `Ctrl+Alt+S` already does something in your settings, the switcher gets no shortcut and yours stays.
