# Full-screen Spaces: studied for 0.3.0, not built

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

## If it is built

- Off by default, one rule per application: `fullscreen-space = vlc.exe`.
- Wait until the window has covered the screen for about one second, so that a short full screen costs nothing.
- Remove the desktop only if TabSpace created it and if it is empty. Otherwise it belongs to the user.
- Reuse the transfer of 0.3.0, which already comes back entirely if something fails.

Virtual machines are a different subject: see [spaces-and-vms.md](spaces-and-vms.md).
