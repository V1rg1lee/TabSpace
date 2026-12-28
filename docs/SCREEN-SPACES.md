# Spaces of the screens

With this option, each screen goes from one set of windows to another **alone**: the left one stays on your mail while the right one goes from the code to the browser.
It is **off by default**. Turn it on in the menu of the icon > **Spaces of the screens…**, or with the command *Give each screen its own Spaces*.

![The Spaces of two screens in Mission Control](images/screen-spaces-dark.png)

## Two kinds of Spaces

| | Desktops of Windows | Spaces of the screens |
|---|---|---|
| Made by | Windows | TabSpace |
| What changes | every screen at once. Windows offers nothing else, see the [study](research/independent-spaces.md#does-windows-support-it) | one screen, or all of them if you link them |
| Where they are seen | Task View, Mission Control | Mission Control only: Windows knows nothing of them |
| Four fingers, `Win+Ctrl+arrows` | yes | no: shortcuts of your own, corners, edges, gestures |
| Animation | that of Windows | none: the windows change at once |
| Taskbar, Alt+Tab of Windows | show the windows of the desktop on screen | show **every** window, those of the other Spaces too |
| If TabSpace stops | nothing changes | every window comes back on screen |

Both can be used together. The Spaces of the screens are the same on every desktop of Windows, and each desktop shows its own windows in them.
Nothing replaces the desktops of Windows: four fingers and `Win+Ctrl+arrows` do what they always did.

**How it works.** The windows of a Space that no screen shows wait just outside the screens. They are neither minimized nor hidden nor closed: a video goes on, a
download too. That is also why the taskbar still lists them.

## Use

| To | Do |
|---|---|
| Add a Space | command *New Space on the screen*, or `+` in Mission Control |
| Go to the next or previous one | *Next Space of the screen*, *Previous Space of the screen* |
| Go to one of them | *Go to a Space of a screen*, a click in Mission Control, or simply choose one of its windows in the taskbar or with Alt+Tab: its screen goes there |
| Move a group or a window | drag it onto a Space in Mission Control, or *Move the group to a Space of a screen*, *Move the window…* |
| Name, reorder, remove | `F2`, `Ctrl+←` / `Ctrl+→`, `Delete` twice in Mission Control, or the commands. Only an empty Space can be removed |
| Keep something in sight everywhere | *Keep the window whatever the Space, or not*, or for an application: **Applications that stay** in the page of the option |
| Change all the screens together | *Link the screens, or not*: all go to the Space of the same place |
| See everything again | *Show every window of the Spaces*. For good: turn the option off, or **Give everything back to Windows** |

None of these commands has a shortcut at first. Give them yours in **Keyboard shortcuts…**, or put them on [a corner, an edge or a gesture](INPUTS.md).
From a script: `tabspace-cli screen-spaces next`, `… switch 2`, `… switch "Mail"`. All of them: [Commands](COMMANDS.md).

**Which screen?** The one of the pointer. The page of the option can choose the one of the window in use, or always the main one.

## What belongs to a Space

![The page of the option](images/screen-page-light.png)

The page says how many groups and windows are concerned **before** you turn it on.

- **Groups, and what I put there** (at first): the groups, whole, and the windows that you send to a Space. Every other window stays in sight in all of them.
- **Every window**: the others too. A window that opens belongs to the Space on screen where it opens.

Never concerned: excluded applications, those run as administrator, those of *Applications that stay*.

A dialog leaves and comes back with its window. A window that opens while its Space is away waits with it. A minimized window stays minimized: opening it takes its screen to its Space.

## Screens that come and go

A screen is known by the identifier that Windows gives to its connection (`DisplayConfigGetDeviceInfo`), not by its number or its place, which change.
Another resolution, another scale, or another order of the cables does not matter.

| Case | What happens |
|---|---|
| Same screen, another socket | recognized by its model, if no other screen of this model is there |
| Two screens of the same model that exchange their sockets | cannot be told apart: each keeps the Spaces of its socket |
| A screen goes away | its Spaces go to the main screen, after the others. No window is lost; nothing is shown that was not |
| It returns | TabSpace says so. *Take the Spaces back to their screen* returns them. The page has an option to do it without asking |
| Screens of different densities | a window keeps its size for the eye: 480 points stay 480 points. Tried at 100 % and 125 % |

## If something goes wrong

The place of every window is written in the recovery journal **before** the window leaves. If this cannot be written, nothing leaves.

| Case | What happens |
|---|---|
| TabSpace crashes | its guardian brings every window back at once |
| Both are killed | `tabspace.exe restore`, or the next start |
| Normal exit, end of the session | every window comes back first; the Spaces are remembered in `state\screen-spaces.txt`, without any title |
| An application does not answer | it follows once it does. Nobody waits for it |
| A window comes back by itself | it is sent away again a few times, then left alone |
| The desktops of Windows cannot be used | no effect: these Spaces do not need them |

## Full screens with their own Space

As on macOS, an application can get a Space of its own when it goes full screen: the rest is one command away, and the full screen is not lost.

![Choosing the applications whose full screen has its own Space](images/full-screens-light.png)

1. In the page of the option, open **Full screens with their own Space** and choose the applications. None at first.
2. Put the application in full screen. After **one second**, so that a short film changes nothing, it has a Space beside the one it left.
3. *Between the full screen and the rest* goes there and back.
4. When the full screen ends, or the application closes, this Space goes away. What it holds returns to the Space of before.

- The window itself never moves for that: the others leave the screen.
- **Maximized is not full screen**: nothing happens.
- Games that take the screen for themselves alone (exclusive full screen) are left alone: changing what is around them could make them lose the picture. Windows
  says that there is one, and this answer is trusted. **Not verified** with a real game.
- Virtual machines and remote sessions: see [their guide](VIRTUAL-MACHINES.md).
- [Workspaces](WORKSPACES.md) do not save these Spaces: they come and go with the full screen.

## Limits

- Windows shows a window of another Space in the taskbar, in Alt+Tab and in the Task View. The switcher of TabSpace says in which Space it is, and can leave it out.
- A change is not animated.
- An application may save the place of its window while it is away, and open there the next time. TabSpace brings a new window that opens outside the screens back in sight.
- Screen capture programs that follow one window may still see it while it is away.
- Three screens or more: covered by unit tests only, **not verified** on real ones.

## In the settings file

| Key | Values | At first |
|---|---|---|
| `screen-spaces` | `yes`, `no` | `no` |
| `screen-spaces-windows` | `chosen`: groups and what you put there; `all` | `chosen` |
| `screen-spaces-target` | screen of the commands: `pointer`, `active-window`, `main` | `pointer` |
| `screen-spaces-go-back` | `yes`: a screen that returns takes its Spaces back | `no` |
| `screen-spaces-leave` | `program.exe`, one line per application that stays | none |
| `screen-spaces-full` | `program.exe`, one line per application whose full screen has its own Space | none |

What was tested, and how: [Compatibility](COMPATIBILITY.md#spaces-of-the-screens-060).
