# Split view: several tabs visible at once

A group shows one tab at a time. In split view it shows two to eight, side by side, one above the other, in a 2 × 2 grid, or with panes
inside panes. The other tabs stay in the group, behind. It is still one group: one bar, one name, one entry in Mission Control and in the switcher.

![Two tabs side by side, the separator, three tabs, one above the other](images/split.gif)

Nothing is reparented or injected: each window stays an ordinary window of its application, only its place is chosen.

## Make one

| How | What happens |
|---|---|
| Drag a tab of the group over its own window, near a side, and **wait a third of a second** | the place it would take shows in blue; release to put it there |
| Right-click a tab > **Split view** | side by side, one above the other, and what can be done to a pane |
| Choose two to eight tabs (`Ctrl`+click), then a command | exactly these tabs are shown |
| `Ctrl+Alt+P`, then "side by side" or "above" | the tab in use, and the last used one beside it |
| `tabspace-cli.exe layout split-left-right` | the same |

Over **a visible pane**, the same gesture looks at this pane only: near a side, the tab takes half of it; near the outer border of the group, it takes
that whole side, and the present layout keeps the rest.

Released before that time, or in the middle of the window, a tab leaves its group as it always did. `Escape` gives up.

![Where the tab would go](images/split-drop-light.png)

No command of this page has a shortcut at first. Give them yours in the [window of the shortcuts](INPUTS.md#shortcuts), category
Layout. The list: [Commands](COMMANDS.md).

For four tabs, choose **2 × 2 grid** from **Split view**. Drag either horizontal handle to change the height of both rows.
The vertical handle changes both columns. When a pane leaves the grid, the three others form a row.
For two tabs, **Pane proportions** offers 30/70, 50/50 and 70/30. The first number is the left or upper pane.

### Panes inside panes

A pane can be divided the other way: one application on the left, two others one above the other on the right, and so on, up to eight panes. Drop a
tab near a side of a pane, or use these commands, which work on the pane in use:

| Command | What it does |
|---|---|
| *Divide the pane in use* | the last used hidden tab takes half of it, on the side that you choose |
| *Go to the pane on a side* | the keyboard goes to the nearest one in this direction |
| *Move the pane in use* | it changes places with its neighbour, or goes along that side of the whole group |

Each separator changes only the two parts it stands between. A pane that closes gives its room to its neighbours, and a part with one pane left
becomes this pane. The ready-made arrangements and the 2 × 2 grid are as before.

The group remembers the proportions when you close and reopen a split. Swapping panes uses live previews
when animation is enabled and all applications allow previews.

## Use it

| Action | Effect |
|---|---|
| Click in a visible window | it gets the keyboard; its tab is the one in use |
| Click a **visible** tab | the same |
| Click a **hidden** tab | it takes the place of the pane in use. Also for the next and previous tab, and three fingers on the touchpad |
| Drag a separator | changes the two panes on its sides, live. `Escape` gives the sizes back |
| Double-click a separator | same size for every pane |
| Drag the empty part of the bar | moves the whole group; at the edge of the screen, docks or maximizes it |
| Drag the title bar of a pane | moves the whole group too |
| Drag an outer border of a pane | changes the size of the group |
| Drag an inner border of a pane | moves the separator |
| Maximize a pane | the whole group fills the screen, with its panes. Again: back to its size |
| Minimize a pane | minimizes the whole group |
| `Win+←`, `Win+→` in a pane | the whole group takes that half of the screen |
| *Expand the pane* | the pane in use takes the whole group for a while; again to come back. The layout is kept |

Visible tabs have a short mark. The active mark and separator handles use the group color, or the active tab's color
if the group has none. In Mission Control and in the switcher, each pane has its own live picture: click it to go straight to it.

![In the dark theme, three tabs](images/split-three-dark.png)

## What happens when…

| Event | Result |
|---|---|
| a visible application closes, or its tab is detached or sent to another group | its pane closes, the neighbours take the room. With one tab left visible, the group is an ordinary one |
| a visible application does not answer | the others move without it. It joins them when it answers |
| two groups are merged | the group that receives keeps its layout, the tabs that arrive are hidden |
| the group goes to another Space | it keeps its layout. If the move fails, everything comes back |
| the group is dissolved | each window gets back the size it had before |
| a tab is pinned | nothing changes in the panes |
| a window asks a question (save, open…) | the question keeps the keyboard, even if another pane is chosen by its tab |
| TabSpace stops or is killed | windows go back to their places, separators disappear: see [Recovery](#recovery) |

## Sizes

**Settings > Groups > New group size** applies only to new groups. **Keep original window size** is the default.
**Maximized** fills the monitor work area, including room for the tab bar. TabSpace leaves taskbar visibility to Windows.
The setting is `new-group-size = original` or `new-group-size = maximized`. An explicit drop, a saved session or a workspace uses its own geometry.
The session stores the maximized flag separately from the normal bounds. Older sessions without that flag open at normal size.

A hand-resized group remains a normal group, even when it fills the work area. A snap places the group in a cell.
Double-click an empty part of the bar to maximize or restore the group. Application full screen (for example F11) is separate.

- The proportions belong to the group, not to the screen: they stay when it is resized, moved to another screen or maximized.
- An application says how small it accepts to be. A separator stops there, and never under 160 logical pixels.
- If the chosen tabs do not fit in the group, the group grows. If the screen is too small, nothing changes and TabSpace says which size
  is missing.
- Some applications only reveal their real minimum once asked. The pane in use is then expanded, and TabSpace says so.
- A window of a fixed size is refused in a new pane.

### A size for each tab

**Settings > Groups > Each tab keeps its own size**, off at first (`own-sizes = yes`). The group then takes the size of the tab that is shown, and the corner where its
tabs begin stays in place. Resizing the group changes the size of this tab only. It is for a group shown as **one window**. Where the group has a shape of its own, that shape wins:

| The group is | What the sizes of the tabs do |
|---|---|
| ordinary, one tab visible | each tab has its own |
| in split view, nested or not | not used: each pane has the size that the separators give it |
| maximized, or in full screen | not used: every tab fills the same place |
| snapped to half a screen, or placed in a zone of a layout | not used: every tab fills the cell |

The sizes are kept meanwhile: when the group is an ordinary one again, each tab finds its own. They come back at the next start and with a workspace. An application keeps its smallest
size, a window of a fixed size keeps its size, and nothing gets larger than the work area. Turning the option on changes no size by itself.

Verified with test windows, on one screen (`own-sizes`, `own-sizes-ends`). Several screens, a workspace with real windows and Windows 10: not verified.

## Remembered

The layout, the proportions, the pane in use and the expansion are written with the group. They come back at the next start, and with a
[workspace](WORKSPACES.md). An application that is missing gives its room to the others; its pane comes back with its
window, unless you arranged the group in between. *Restore the last dissolved group* brings it back too.

## Recovery

A split group uses the recovery of every group: before a window is touched, its first place is written on disk. The guardian, the next
start, or `tabspace.exe restore` bring it back from there. Separators are windows of TabSpace, so Windows removes them with it.
If TabSpace *and* its guardian are both killed, nothing is left to act: windows stay where they are, visible and usable,
until the next start or `restore`.

Tested with test windows:

- **Two to four panes in one row or column** (since 0.5.4): TabSpace killed at rest, with a separator, the bar or a title bar in hand, while a tab replaces another, while a tab is offered
  a pane, during a move to another Space, and with the guardian killed too (`split-crash`, `split-space-crash`).
- **Panes inside panes** (since 0.6.1-alpha.5): the next start and a crash (`split-nested-back`), and a crash with a stack in hand (`together`). The other moments above were not repeated with them;
  the recovery itself is the same code, and does not look at the layout.

## For contributors

- `model/split.rs`: `Split<T>`, a tree. Each part is an axis and a list of (tab or part, share of 10,000). It knows nothing of windows: places, separators, minimum
  sizes, text form. `Group::split` is `None` for an ordinary group, which runs the same code as before.
- `app/panes.rs`: what the user does with it. `platform/carrier.rs`: moves several windows in one step, on a thread of its own, so that a
  slow application never holds the bar. Why this way and not another: [research](research/split-view.md).
- Written as a line `v` in `groups.txt`, and as `layout = row 0:5000 1:5000` (tab, share) in a [workspace](PROFILES.md#sections). Panes inside panes are written
  `tree row 0:5000 column:5000( 1:5000 2:5000 )`. A version before them ignores this line: the group comes back with one visible tab, and no window is lost.

## Limits

- **Dragged by the title bar of a pane**, the application moves its own window and the others can only follow: up to
  a frame late, about 20 px at a fast pace. Dragged by the bar, everything moves in the same frame.
  [Measures](BENCHMARKS.md#split-view-054), also against WindowTabs, which does better here.
- Eight panes at most, and as many as the smallest sizes of the applications allow on the screen.
- With four panes or more, a fast separator can show the background for a frame: 13 % of the frames with four panes, 32 % with eight ([measures](BENCHMARKS.md#up-to-eight-panes-061-alpha5)).
- Narrator: the elements have names, but it was not listened to.

What was tried is not the same for both kinds of layout:

| | One row or column, two to four panes | Panes inside panes, up to eight |
|---|---|---|
| Tried in | 0.5.4, and by the series since | 0.6.1-alpha.5 |
| Two screens of 120 and 96 dpi | verified with test windows in 0.5.4. Other densities: not verified | **not verified** |
| Real applications | Firefox with a video, Visual Studio Code, Calculator, in 0.5.4. Others: not verified | **none by a test**. The owner used them by hand, without a remark |

## Not done

- **Layouts saved by name**, to apply to any group. A workspace already keeps the layout of its groups.
- **Dragging a pane by its own title bar to another place**: drag its tab instead, or use *Swap the panes*.
