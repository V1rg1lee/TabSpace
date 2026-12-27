# Integration with Windows: switcher, Alt+Tab, taskbar, Snap

Study made for TabSpace 0.5.3, on 27 December 2026, on Windows 11 build 26300. Every line that says **observed** was seen with
disposable test windows only. What was not tried says so.

WindowTabs was read again for this study, not trusted from the previous comparison: stable `v2026.11.20`
(`d4f822fb6cad2ac74e124efec0434df8056a1617`) and beta `v2026.12.24-beta.2` (`db109e3031344c7b2939b1756194c8f9a1ac37e2`). It is under
the MIT license; no code was copied.

## Decisions

| Subject | Decision |
|---|---|
| Group-aware switcher with its own shortcut | **go** |
| Replacement of Alt+Tab, by a keyboard hook | go **as an option, off by default** |
| One taskbar button per group, by a shared identifier (A) | **go**, as an option, off by default |
| One taskbar button per group, by a stand-in window (B, C) | **no-go** |
| Previews of each tab in the taskbar | come with A, made by Windows |
| Snap of a whole group from the Snap assistant | no documented way: left as it is |
| A different size for each tab | not done: contradicts the shared frame, and Split View |

## Taskbar: the three ways

| | A. Shared identifier | B. Stand-in window and `DeleteTab` | C. The same, and ownership |
|---|---|---|---|
| Who does it | nobody read here | WindowTabs, first part | WindowTabs, whole |
| How | the windows of a group get the same AppUserModelID; Windows puts them under one button | a window of the program stands for the group; the real ones are taken out of the taskbar | the real ones also become *owned* by hidden windows of the program |
| Documented | yes: `SHGetPropertyStoreForWindow`, `System.AppUserModel.*` | yes, `ITaskbarList3`, though meant for one's own windows | `GWLP_HWNDPARENT` on the window of another process is not a documented use |
| Changed on windows of others | 3 or 4 properties of the taskbar | nothing that can be read back | the owner |
| Original can be read | yes, "absent" included | **no** | yes |
| Original "absent" can be put back | yes, **observed** | `AddTab` | yes |
| After a crash | the windows stay under one button, all reachable; anyone can put them back | **no button at all** for these windows, and nothing on them tells it (**observed**) | the same: no button (**observed**); the windows live |
| Virtual desktops | each window keeps its button on its own desktop | a window without a button belongs to no desktop and shows on all of them: reason for C, says WindowTabs (issue 10) | right, by the owner |
| Alt+Tab, Task View | unchanged | unchanged | unchanged |
| Pinned applications | the windows leave the button of their pinned application while they are grouped. The pin itself does not change | same | same |
| Input | nothing | nothing | the input queues of both programs are attached: one that hangs may hold the other |
| Complete recovery | yes, as long as the window lives | no | no |

**Why A.** The rule of TabSpace is that a stop at any moment leaves every application usable. B and C break it for as long as nobody repairs: the
windows have no button, and nothing shows which ones. With A, the worst case is a shared button that stays until the next start, or until
`tabspace.exe restore`.

**A is grouping by Windows, not a button of TabSpace.** So:

- a plain click shows the previews of the windows, as for any application with several windows. It does not go straight to the active tab;
- "Combine taskbar buttons" decides. Set to "never", Windows shows one button per window;
- *Close all windows*, in the menu of the button, belongs to Windows: pinned tabs are not protected from it;
- the menu of the button has no recent documents of the application.

### Properties written by A

On each window of a group, `System.AppUserModel.*` (format `9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3`), in this order:

| Id | Property | Value | Why |
|---|---|---|---|
| 4 | `RelaunchDisplayNameResource` | name of the group | text of the button. Works without a relaunch command (**observed**) |
| 3 | `RelaunchIconResource` | only if the group has an icon of its own | otherwise Windows shows the icon of a window |
| 9 | `PreventPinning` | true | a group cannot be pinned: nothing would start it |
| 5 | `ID` | `TabSpace.Group.…` | last: Windows reads the others when it changes |

Nothing else: no style, no owner, no position, no visibility.

### Prototype

A separate program, outside the repository, that refuses any window whose class does not start with `TabSpaceTest`. Three windows of three different programs, and
a fourth as a witness. The buttons were read by UI Automation.

| Step | A | B | C |
|---|---|---|---|
| Three windows, one button | 12 buttons → 10, "3 running windows" | yes | yes |
| Witness unchanged | yes | yes | yes |
| Name of the group | yes | yes | yes |
| Icon | that of the first window, or the one given (picture of the button) | that of the stand-in | same |
| Minimize, restore | one button all along | – | – |
| One window taken out | 11 buttons | – | – |
| A window that had its own identifier | given back exactly | – | – |
| One window that does not answer for 5 s | written and put back in the usual time | – | – |
| One application killed | "2 running windows" | – | – |
| Everything put back | 12 buttons, every property absent again | – | – |
| Program killed | nothing lost; another process puts back | **3 windows without a button** | **3 windows without a button** |

Not tried in the prototype: a real click on the button (UI Automation offers no action on it). Desktops, forced stops and `restore` are checked with the
program itself, by the `taskbar-*` scenarios.

### In the program

What the prototype said was found again with TabSpace 0.5.3 and test windows:

- on the main taskbar of Windows: one button with the name and the icon of the group, "3 running windows", then "2 running windows" once a tab is detached, then the original
  buttons once the group is dissolved;
- the taskbar remembers the name and the icon of an identifier. An identifier kept after a new name went on showing the old one, so it changes with them;
- forced stops of TabSpace, of its guardian, of both; a window that closes, or does not answer, in the middle; a refusal when writing, and one when putting back: each has its scenario.
  The two refusals are **simulated** by the program, no real application refused;
- a restart of the Explorer was **not** tried. The properties belong to the windows, not to the Explorer, so they should stay: deduced, not verified;
- a dock that replaces the taskbar, here RustyFiles, offers nothing to read by UI Automation. What it shows for a group: **not verified**.

## Switcher and Alt+Tab

WindowTabs (`WtProgram/TaskSwitch.fs`, `Shared/KeyboardHooks.fs`) installs a permanent low-level keyboard hook, decides inside it, draws on another queue, and
leaves the original window active until the choice. Its issues tell what is hard: the native switcher still appears at times, or its own opens on the wrong
screen (235, open); keys that stop working in elevated windows (46).

**What Windows offers.** `RegisterHotKey` refuses Alt+Tab, Alt+Shift+Tab, Ctrl+Alt+Tab and Ctrl+Alt+Space with error 1409: already registered (**observed**). So:

| Way | Verdict |
|---|---|
| `RegisterHotKey` on another shortcut | the switcher itself: documented, nothing is listened to |
| `WH_KEYBOARD_LL` | the only documented way to take Alt+Tab. It sees every key of the session, and a slow one slows typing |
| Changing the Alt+Tab setting of Windows, or replacing its window | touches Explorer or the settings of the user: no |
| Driver, injected code | no |

Consequences for the option:

- the hook lives in a thread that does nothing else, and only while the option is on. It keeps no key, and writes none;
- it takes Alt+Tab only if the main thread answers. Otherwise the keys go to Windows, whose switcher opens;
- it never sees the keys typed in a window with more rights, nor the secure desktop. Windows decides so, and its own switcher works there;
- applications left alone, full screens, remote desktops and virtual machines keep the Alt+Tab of Windows.

## Snap

- The Snap assistant shows the windows that Alt+Tab shows. No documented call takes a window out of it, except styles that also take it out of the taskbar.
- Only the active window of a group is snapped, by its title bar or the keyboard, and the group follows it: this already works.
- WindowTabs (`TaskbarSnap.fs`) sets `WS_EX_APPWINDOW` for a moment on its owned windows, so that Windows accepts to snap them. TabSpace does not own windows, so it needs nothing.

Decision: nothing changes. The Snap assistant goes on offering each tab as a window.

## A size for each tab

The windows of a group cover each other exactly. This is what makes a change of tab a change of order only, hides the inactive windows without
touching them, and lets the bar belong to one frame. With one size per tab, a smaller active window would show the others behind it: they would have to be
parked or minimized at each change, which is slower and loses their previews. Split View (0.5.4) needs several frames in one group, which is the
right place for this. Not done.
