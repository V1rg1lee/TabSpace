# Shortcuts, corners, edges and gestures

All of them start the same [commands](COMMANDS.md). Shortcuts are on; **everything the mouse can start is off** until you turn it on.

## Shortcuts

Click the notification area icon, then **Keyboard shortcuts** in the settings. To bind **Maximize the group, or restore it**, select it in the Windows category and choose an unused shortcut, for example `Ctrl+Alt+F8`.

| Every command, its keys, and the problems | Keys already used |
|---|---|
| ![List of the shortcuts](images/shortcuts-light.png) | ![Keys that another command has](images/shortcut-conflict-light.png) |

- Type the name of a command, or the keys themselves, to find them. *Problems* shows those that do not work, and why.
- Choose a command, then press the new keys. Nothing is started while TabSpace listens, and `Escape` gives up.
- Before anything is saved, the page says if the keys are free, used by another command of TabSpace, kept by Windows, or taken by another program.
  **It cannot see the keys that an application uses for itself**: a shortcut works everywhere, and is taken away from all applications.
- `Ctrl+Alt` with a letter types a character on some keyboards (it is `AltGr`). The page says so.
- *Restore the defaults* asks first. The shortcuts that you gave to a workspace, a Space or a group stay.

**A workspace, a Space or a group of its own**: choose *Restore a workspace*, *Go to a Space* or *Go to a group* in the list, or *Shortcuts* on the page
of a workspace. A shortcut follows its target by an identifier that does not change with the name. If the target is gone, nothing happens and a message
says so.

A workspace restored by a shortcut only puts back the windows that are open. **It starts no application and creates no Space**: for that, choose
*Open a workspace…*, which shows what would happen first.

## Corners of the screen

Icon > **Settings > Corners, edges and gestures**

![What the mouse can start](images/inputs-light.png)

The pointer rests in a corner: after the chosen time, 400 ms at first, the command runs once. Just before, a small text says which one. To start it again, leave
the corner and come back.

Nothing happens while a mouse button is held, while a menu is open, over or behind an application in full screen, when the computer is locked, or if the
keys to hold are not the chosen ones. A corner between two screens is not a corner: the pointer crosses it.

Windows can have something of its own at the bottom right (show the desktop). TabSpace does not turn it off.

## Edges of the screen

With the pointer against an edge, the wheel starts a command, one direction each. The first 40 pixels belong to the corners. Merely touching an edge starts
nothing: it would happen all day long.

The window under the pointer does not scroll during that time. Away from the edge, the wheel is not touched, and TabSpace does not listen to it.

## Gestures

In the same window, turn on **The mouse draws a gesture while keys are held**. The keys are `Ctrl+Alt+F9` at first, or the next free ones up to `F12`, and *Keys to hold* changes them. Then give a
command to each direction you want: nothing is chosen for you.

Hold the keys and move the mouse left, right, up or down. The screen shows the arrows of what was understood and the command that the release will
start. `Escape`, a button of the mouse, or the time below give up.

**Several movements** make one gesture, four at most: down then right, up then left then up… *New gesture of several movements…* makes it step by step, then asks
which command it starts. Any command can be chosen, except those that close windows or quit.

A doubt starts nothing. A slanted movement, a fifth one, or a direction without a command is said on the screen, and releasing the keys does nothing. The beginning
of a gesture is not the gesture: with *down then right* chosen, *down* alone starts only what you gave to *down*.

| Setting | What it changes |
|---|---|
| Length of the movement | how far each movement must go. Shorter ones are ignored |
| How straight each movement must be | *Roughly*, *Normal*, *Very straight*: how much it may go aside before it is refused |
| Time left to finish it | the gesture is given up after it |

The mouse buttons are not used, so a click, a drag or a context menu is never taken from an application. Gestures drawn as letters, or with the right
button, do not exist: see the [roadmap](../ROADMAP.md#052-command-system-done).

This is about the **mouse**. For the fingers on a touchpad: [Gestures of the touchpad](GESTURES.md).

## Applications left alone

**Settings > Advanced > Applications left alone**: for each application, choose what must not act on it: shortcuts, corners, edges, gestures.

While such an application is in front, TabSpace gives the keys back to Windows, so the application receives them. They return with the next application. This
is not the list of the programs that are never grouped: a window left alone can still be a tab.

An application is recognized by the name of its program, or by its identifier in the Store, never by the title of its window. A program renamed, or two programs
with the same name, are therefore not told apart.

## Stop everything at once

*Pause or resume corners, edges and gestures*, in the palette or by a shortcut. For the shortcuts: **Settings > General > Use the keyboard shortcuts**. Quitting TabSpace gives everything back
to Windows; so does a crash, because Windows forgets the shortcuts and the listeners of a program that is gone.

## In the settings file

`state\settings.txt`, read when TabSpace starts. The pages above write the same lines, and files of earlier versions are read as they are.

| Key | Values | Default |
|---|---|---|
| `hotkeys` | `yes`, `no`: all the shortcuts | `yes` |
| `next-tab`, `previous-tab`, `palette`… | keys, or `none` | see [Commands](COMMANDS.md) |
| `bind` | what starts it, the command, its target: one line each | none |
| `corners` | `yes`, `no` | `no` |
| `corner-delay` | milliseconds, 150 to 3000 | `400` |
| `corner-keys` | keys to hold, such as `Ctrl`, or `none` | `none` |
| `edges` | `yes`, `no` | `no` |
| `edge-keys` | as `corner-keys` | `none` |
| `corner-screens` | `all`, `main`: for the corners and the edges | `all` |
| `gesture-keys` | a shortcut, or `none` | `none` |
| `gesture-distance` | pixels, 30 to 600 | `80` |
| `gesture-straightness` | `loose`, `normal`, `strict` | `normal` |
| `gesture-time` | milliseconds, 1000 to 10000 | `4000` |
| `quiet` | `program.exe shortcuts corners edges gestures`, one line per application | none |
| `recent-commands` | `yes`, `no` | `yes` |

```
bind = Ctrl+Alt+F5 workspaces.restore coding-1
bind = corner-top-left mission-control.open
bind = wheel-right-down tabs.next
bind = gesture-up spaces.navigator
bind = gesture-down-right tabs.next
```

Corners: `corner-top-left`, `corner-top-right`, `corner-bottom-left`, `corner-bottom-right`. Edges: `wheel-` then `left`, `right`, `top` or `bottom`, then
`-up` or `-down`. Gestures: `gesture-` then `left`, `right`, `up` or `down`, one to four of them. A command that closes windows or quits is refused there.

## What was tested

| Point | State |
|---|---|
| Finding, changing, removing, conflicts, defaults, mouse and keyboard | verified (`shortcut-manager`) |
| Shortcuts of a Space, a group, a workspace; target gone | verified (`shortcut-targets`, `shortcut-workspace`) |
| Corners, edges, gestures: started once, never by a drag, a full screen or the wrong keys; wheel given back | verified with test windows and an injected mouse (`corners`, `edges`, `gestures`) |
| Gestures of several movements, slanted ones, one too many, the beginning of another | verified with an injected mouse, and by calculated paths (`gestures`). A real hand: **not verified** |
| Applications left alone, and the keys that they receive again | verified with a test program (`left-alone`) |
| Computer locked, screen unplugged, session of another user during a gesture | programmed, **not verified** |
| Real games, films, remote desktops, virtual machines | **not verified** |
| Keyboards other than the one of this PC | **not verified** |
