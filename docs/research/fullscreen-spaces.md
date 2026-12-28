# Full-screen Spaces: studied for 0.3.0 and 0.5.0, built in 0.6.0

## Decision of 0.6.0

Built, off by default, one application at a time, **without any desktop of Windows**. The [Spaces of the screens](independent-spaces.md) removed the four reasons not to do it:

| Reason of before | With a Space of the screen |
|---|---|
| Windows does not say why a window covers the screen | the user names the applications; the others never change anything |
| The desktop comes after the full screen, with a jump of 0.2 s | the window does not move: the others leave around it |
| Exclusive full screen may be lost | left alone, as soon as Windows says that there is one (`SHQueryUserNotificationState`). Not tried with a real game |
| The end is not clean: removing a desktop moves unknown windows | what the Space holds is known, and goes back where the application was |

- **Entering**: in front, covering its screen, and still for one second. Each move starts the second again, so an application that hesitates changes nothing.
- **Leaving**: 250 ms after the window no longer covers the screen, or when it closes, even while its Space is away.
- **Listening**: one hook on the process of the chosen application, from its first time in front to its end. Nothing for the others, nothing polled.
- **Recovery**: the journal of the Spaces of the screens. A line in their file says which Space was made for a full screen, so that the next start can end it.
- **AutoSpaces** (GPL-3) gives each full screen a desktop of Windows; its delays for windows that hesitate or live briefly were read, no code was taken.

Verified with test windows: `local-full`. A video in a browser, a presentation, a game: **not verified**.

What follows is the study of before, kept as it was.

Idea: an application that goes full screen gets its own Space, and leaves it when it comes back to a window, as on macOS.

## What works already

A group whose active window is in full screen can be sent to another Space, today only by command (`tabspace space <window>`),
since its bar is hidden. Scenario `space-fullscreen`, three runs, with a test window that takes the whole
screen without a border:

- the window stays in full screen on the other desktop, and again when it comes back;
- the other tabs follow, the bar stays hidden and returns with the ordinary window;
- with `follow-moved-group = yes`, the picture is on the other desktop 186 to 203 ms after the request.

So nothing in Windows prevents it. The question is when to do it.

## Why it is not automatic

1. **Windows does not say why a window covers the screen.** A video for ten seconds, a presentation, a game and a borderless
   terminal look the same. A new desktop for each video would fill the Task View.
2. **The desktop comes after the full screen.** The application first covers the current desktop, then disappears for about
   0.2 s while it is moved. macOS does both in one animation, which no interface of Windows offers.
3. **Exclusive full screen** (older games) may lose the screen, or be minimized, when the desktop changes. Not tried: no such
   program can be started by the tests without touching those of the user.
4. **The end is not clean.** If the application crashes, or if the user opens another window on this desktop, removing it would
   move windows that TabSpace does not know.

## Looked at again for 0.5.0

The rules of 0.5.0 made it possible to ask the question again: `action = fullscreen-space`, for one application. Still put off.

| Kind of full screen | What a program can see from outside | Verdict |
|---|---|---|
| Maximized | `IsZoomed`, frame inside the work area | sure, and not concerned |
| F11 in a browser, video in a page | the window covers the screen; both look the same | cannot be told apart without reading the page |
| Borderless game or terminal | covers the screen, no caption | same as above |
| Exclusive full screen | `SHQueryUserNotificationState` says so for Direct3D | changing desktop minimizes it, or worse: must be excluded. Not tried |
| Virtual machine | covers the screen, keyboard often captured | the user leaves with a key of the virtual machine only. Not tried, no hypervisor here |

- **Detection** costs nothing: the changes of place are already announced for the windows of a group. For the others, it would need a hook on every window.
- **Debouncing**: one second, against short videos. It also means one second on the wrong desktop, then a jump of 0.2 s.
- **Return**: when full screen ends, the window comes back, and the desktop goes only if TabSpace made it and it is empty.
- **Recovery**: a desktop made for a full screen must be in the journal, and a crash of the application must end it too.

The last two exist for moves asked by the user. Doing it alone, for an application that enters and leaves full screen at will, would create and remove desktops without
any request: the opposite of rule 16 of [Architecture](../../ARCHITECTURE.md). **Meanwhile, no rule ever touches a full screen window.**

## If it is built

- Off by default, one rule per application: `fullscreen-space = vlc.exe`.
- Wait until the window has covered the screen for about one second, so that a short full screen costs nothing.
- Remove the desktop only if TabSpace created it and if it is empty. Otherwise it belongs to the user.
- Reuse the transfer of 0.3.0, which already comes back entirely if something fails.

Virtual machines are a different subject: see [spaces-and-vms.md](spaces-and-vms.md).
