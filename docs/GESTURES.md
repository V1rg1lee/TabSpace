# Touchpad: three fingers for tabs and Mission Control, four for Spaces

This page is about the touchpad. For the mouse: [corners, edges and gestures](INPUTS.md).

TabSpace reads no gesture of the touchpad and changes no touchpad setting. Windows recognizes the fingers, then either changes desktop by
itself or presses a keyboard shortcut that TabSpace knows. You need a **precision touchpad**: if the pages below do not show
the "Three-finger gestures" part, your touchpad is not one, and only the keyboard shortcuts are available.

## Four fingers: change Space

Nothing to do. By default, four fingers to the left or to the right change desktop, with the animation of Windows that
follows the fingers. A Space of TabSpace *is* a desktop of Windows, so groups and bars go with it.

To check: Settings > Bluetooth & devices > Touchpad > Four-finger gestures > Swipes: "Switch desktops and show desktop".

[Spaces of the screens](SCREEN-SPACES.md), the option of 0.6.0, are not desktops of Windows: four fingers do not go through them. Two ways to give them a gesture:

- **a swipe of your own.** In **Advanced gestures**, record your shortcut for *Next Space of the screen* on a swipe of three or four fingers, as below. Given to four fingers, it
  replaces the change of desktop. The change is made once, at the end of the swipe: nothing follows the fingers. **Not verified**: it needs a change of the global settings;
- **a gesture of the mouse** with keys held, the wheel on an edge, or a corner: [Inputs](INPUTS.md). Nothing to change in Windows.

A recorded swipe is a shortcut for Windows: a [virtual machine](VIRTUAL-MACHINES.md) that holds the keyboard may keep it. The swipe that changes desktop is not one, and goes through.

## Three fingers: change tab

By default, three fingers change application. To give them to the tabs:

1. Open Settings > Bluetooth & devices > Touchpad > **Advanced gestures**.
2. Under "Configure three-finger gestures", open the list of **Swipe left** and choose **Custom shortcut**.
3. Choose **Start recording**, press `Ctrl+Alt+→`, then **Stop recording**. The tabs move with the fingers: a swipe to the
   left brings the next tab.
4. Do the same for **Swipe right** with `Ctrl+Alt+←`.
5. For **Mission Control**, do the same for **Swipe up** with `Ctrl+Alt+M`. The same swipe closes it.
6. Optional: **Swipe down** with `Ctrl+Alt+↑` for the list of Spaces.

The names of the pages may differ a little from one version of Windows to another. To go back, choose "Switch apps and show
desktop" again in Three-finger gestures > Swipes.

If TabSpace is running while you record, it receives the shortcut first and the recorder may see nothing: quit TabSpace, or
set `hotkeys = no` for that moment.

## What to expect

- One swipe changes one tab, at the end of the gesture. **The tabs do not follow the fingers**: Windows sends a shortcut, not
  the movement.
- Only the group in use on the current desktop changes. If the window in front is in no group, nothing happens.
- In [split view](LAYOUTS.md), it goes through all the tabs of the bar: a visible one gets the keyboard, a hidden one takes the place of the
  pane in use. To go only from pane to pane, record a shortcut of your own for the command *Next pane*.
- After the last tab comes the first one. `wrap = no` in the settings stops at the last one.
- Other keys can be chosen, for example if another program already uses these: see the `next-tab` and `previous-tab` lines of
  `state\settings.txt`, then record the same keys in Windows. When a shortcut is taken, TabSpace says so at startup.

## What was tested

| Point | State |
|---|---|
| Four fingers, there and back, one group on each desktop | verified with injected touchpad contacts (`gesture`) |
| Shortcuts: next, previous, last tab, group on another desktop, no group in use | verified with an injected keyboard (`tab-shortcuts`) |
| Mission Control by its shortcut, opened and closed | verified with an injected keyboard (`mission-navigate`) |
| Three fingers recorded in Windows as above | **not verified**: it needs a change of the global touchpad settings, which the tests never make |

Source for the settings: [Touch gestures for
Windows](https://support.microsoft.com/en-us/windows/touch-gestures-for-windows-a9d28305-4818-a5df-4e2b-e5590f850741)
(Microsoft).
