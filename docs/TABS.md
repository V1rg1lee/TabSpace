# Tabs: the complete guide

Everything here works with the mouse from the bar, and most of it from the menu of a tab (right click). A new group is
plain: what follows is there when you ask for it.

## Select windows for a group

Open the window picker with Ctrl+Alt+G for a new group or use **Add windows to the group…** for an existing group.
**Select all in list** (Ctrl+A) selects every eligible row in the current list, including rows outside the
scroll area. Windows filtered out of the list, excluded applications, elevated windows and TabSpace's own
windows are never added by this action. Existing selections keep their order. New selections follow list order.

Check the selected count, click a row or use the arrow keys and Space to change one selection.
**Deselect all** clears the selection. Enter confirms and Escape cancels.

## Pinned tabs

Right-click a tab, **Pin**. Pinned tabs stay together at the start of the bar and show only their icon; in a
column, on the left or right, they keep their title. They can be put in another order among themselves.

![Two pinned tabs, a named and colored one, a group with its color and icon](images/tabs-dark.png)

- They are left out of every "close several windows", unless you chose them by hand. They can always be closed one by one, and
  an application that closes by itself is never held back.
- A tab moved to another group stays pinned. Detached, it is an ordinary window again.
- Remembered with the group and in the workspaces, and shown in Mission Control.

## Several tabs at once

| Gesture | Effect |
|---|---|
| `Ctrl`+click | adds a tab to the choice, or takes it out |
| `Shift`+click | everything from the last tab chosen |
| `Escape`, or an ordinary click | forgets the choice |

Drag one of the chosen tabs, or right-click it: the same action applies to all of them, in their order. Move to a group, a
new group or another Space, detach, pin, color, close. In the bars, the choice stays within one group. In Mission Control it
may cover several groups and Spaces, and the `Space` key adds what the keyboard is on.

![Two chosen tabs carried to another group](images/choose-dark.png)

If one application closes or does not respond meanwhile, the others arrive, and none is lost.

## A name for one tab

Double-click a tab, type, `Enter`. **Show the title of the window** in its menu goes back to the real title. The application
does not know: its own title never changes.

- The name follows the window from group to group, and is found by the search of Mission Control along with the real title.
- After a restart of TabSpace, a name comes back only if there is no doubt: the very same window, or the only window of its
  application. Otherwise it is not given, because a name on the wrong document is worse than none.
- It is never written in the logs, and is removed from an exported workspace.

## Close several windows

Menu of a tab, **Close several windows**: the others, those before, those after, those of the same application, or the chosen
ones. It is always the ordinary request, as the `×` of the window. An application that asks a question, such as "save?",
has its tab brought to the front. One that already shows a dialog is not asked. Above three windows, TabSpace asks once more and says
how many.

## Go back, go straight

| Setting | What it does |
|---|---|
| `recent-tab` | the tab used just before. Hold the modifier and press again to go further back |
| `tab-keys` | with `Ctrl+Win` for example, `Ctrl+Win+3` goes to the third tab |
| `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | the same actions as with the mouse |

None of them has a shortcut at first: a shortcut of TabSpace is taken away from all the applications, so you decide.
Write one in `state\settings.txt`, then start TabSpace again. If another program already has it, TabSpace says so.
`Ctrl+Alt` with a digit is a bad choice on French and German keyboards, where it types a character. The shortcuts of the
[three-finger gestures](GESTURES.md) do not change.

## Where the bar is, and how much it shows

For every group in **Tab bars** (menu of the icon), or for one group in the menu of its tabs.

| | |
|---|---|
| **Side** | top, bottom, left or right. On the sides the tabs are in a column |
| **Size** | normal, compact, or icons only. A column of icons shows the titles under the pointer |
| **Hidden** | only a thin line stays. The bar comes when the pointer rests on it, and goes when it leaves |

![A column with titles on the left, a column of icons on the right](images/sides-light.png)

The bar takes its room beside the windows, so it never covers a title bar or a button. When it comes out of hiding, it passes over
them instead: the windows are never resized for that. Everywhere but on top, the line is a little thicker, because Windows takes
the pointer around the edge of a window to resize it. `show-bar` brings a hidden bar out from the keyboard.

## Colors, icons, on top

- A color for a tab, for every tab of an application, or for a group; an icon for a group. The accent color stays the mark of
  the tab in use, so colors never hide which one it is.
- **Always on top**, for one group. Each window goes back to what it was when the group ends, when a tab leaves, or when TabSpace stops
  or crashes. A pin next to the name shows it.
- `close-button`: on the tab in use, under the pointer only, or never. A middle click always works.

## Open an application in the group

Right-click `+`, or **Open in the group** in the menu of a tab: another window of the applications of the group, an application of a
saved workspace, or a program to choose.

The new window joins the group and comes to the front. Many applications have only one window and show it again instead: it stays
where it is, and TabSpace says so. If nothing comes within 30 seconds, it says so too. The program is started without
argument, document, shell or additional rights.

## Sort

Menu of a tab, **Sort the tabs**: by application, by name or by last use, in both directions. Once, when asked: the bar never
changes order by itself. Pinned tabs are sorted apart.

## Carry a file to a tab

Drag a file from the Explorer, rest on a tab: its window comes up under the pointer, and you go on to release the file
there. On the bar itself nothing can be released. TabSpace does not know what you carry, and never touches it.
A program started as administrator does not hear a drag from an ordinary one: that is a rule of Windows.

## Start with Windows

Menu of the icon, **Start with Windows**. Off until you ask. It is one value in your part of the registry (`Run`), removed
when you turn it off: no service, no scheduled task, no administrator rights. It starts TabSpace only, never a workspace. If it was
turned off in the settings of Windows, the menu says so and changes nothing.

**Before you delete or move the folder of TabSpace, turn it off.**
