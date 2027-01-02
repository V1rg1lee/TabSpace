# Recovery

To show one tab, TabSpace moves the other windows of the group just outside the screens. They stay ordinary windows of their applications, which go on if TabSpace stops. But a window left
there cannot be seen until it is brought back. TabSpace does it when it quits, and a second process, the guardian, when it crashes. This page says what to do when that is not enough.

## Try in this order

| | Do | What happens |
|---|---|---|
| 1 | **`Ctrl+Alt+Shift+Q`** | every window goes back to its place, and TabSpace quits |
| 2 | icon near the clock > **Restore everything and quit** | the same |
| 3 | Start menu > **Put my windows back (TabSpace)** if it was installed, or double-click **`restore-windows.cmd`** in its folder, or run `.\tabspace.exe restore` | the same, from outside. If TabSpace does not run any more, or does not answer within three seconds, the windows are put back from the recovery journal |
| 4 | end `tabspace.exe` in the Task Manager (`Ctrl+Shift+Esc`) | a second process, the guardian, puts the windows back within a few seconds |
| 5 | start `tabspace.exe` again, then quit it | the start puts back what an abnormal end left |

If only the windows of the other Spaces of a screen are out of sight: icon > **Show every window of the Spaces**. TabSpace goes on.

## A window is still out of sight

With Windows alone, without TabSpace:

1. `Alt+Tab` to the window, or a click on its button in the taskbar.
2. `Win+Shift+←` or `Win+Shift+→` brings the active window to another screen; `Win+↑` maximizes it.
3. `Win+Tab` shows whether it is on another desktop.

An application whose program ended is no longer in the taskbar: it closed by itself. TabSpace closes a window only when you ask for it.

## After a restart of the computer

The windows of before are gone, as always. The groups you had are formed again when the same applications are open. To prevent it, put `regroup = no` in `state\settings.txt`.

## The installer or the uninstaller stopped

It changes nothing until TabSpace has quit and every window is back. It says which of the two is missing:

1. **TabSpace is still running**: steps 1, 2 and 4 above, then try again.
2. **Some windows may not be back**: step 3 or 5, then try again. If the message returns, look at your windows as in the previous part. If they are all there, rename `state\journal.txt`, then try again.

Do not delete the folder of TabSpace while a window is out of sight: it holds what brings it back.

## Settings that prevent a start

1. Quit TabSpace.
2. Rename the folder `state` beside `tabspace.exe`. The next start makes a new one with the settings of the beginning.
3. The old folder keeps your groups, rules and workspaces (`state\profiles`): copy back what you need.

A damaged line of the settings or of a language file is ignored and does not prevent a start.

## What gives everything back to Windows

| Option, off at first | Turn it off |
|---|---|
| Alt+Tab opens the switcher, groups in the taskbar | icon > **Settings** > **Switcher and Windows** > **Give everything back to Windows** |
| Each screen has its own Spaces | icon > **Settings** > **Spaces** |
| Corners, edges and gestures | icon > **Settings** > **Corners, edges and gestures** |
| Start with Windows | icon > **Settings** > **General** > **Start with Windows** |

## Report it

[Open an issue](https://github.com/V1rg1lee/TabSpace/issues/new/choose) with what you did last and the version. `state\diagnostic.log` helps: it holds names of programs, places and times,
no title. **Read it before you send it**, and do not send the rest of the folder `state`.

## What was tried

An end by force during a drag, a change of desktop, a full screen, a restoration of a workspace; both processes ended one after the other; a screen that goes away (simulated); damaged
journals. With test windows, on one computer. If TabSpace **and** its guardian are ended at the same instant, nothing puts the windows back until step 3 or 5.
