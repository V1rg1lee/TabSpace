# Architecture

## Principle

Grouped windows stay **independent**. TabSpace stacks them in the same place and puts a tab bar just behind the
active window, which covers 10 logical pixels of it. No window is hidden, attached, owned or modified from the
inside: no injection, no driver, no administrator rights. With a single shadow around the group, which is on at first, or if each tab keeps its own size, the
windows that are not shown wait just outside the screens instead: see [Moving a group](#moving-a-group). One option writes something on the windows, four properties that the
taskbar reads: see [Taskbar](#taskbar).

Intended consequence: if TabSpace disappears at any time, the applications stay open and usable. All that is left
is to give them their place back.

## Model

```
Space                a virtual desktop of Windows, or a Space of one screen (option)
 └─ Group             a frame on screen, a bar
     └─ Tab           a window of an application
```

The desktops belong to Windows: a group only remembers the identifier of the one where its windows are. The [Spaces of the screens](#spaces-of-the-screens) belong to
TabSpace, and exist only if the user asks for them.

## Modules

Dependencies point down: `app` → `recovery`, `spaces` → `platform` → `model`. One accepted exception: `recovery`
calls `spaces` to bring a window back to its original desktop.

| Module | Role | Calls to Windows |
|---|---|---|
| `model/geom` | Rectangles, place of the bar, parking place, density | none |
| `model/tabs` | Order of the tabs, how many are pinned, order of use, active tab, heir | none |
| `model/stack` | Stack of tabs: number, name, color, folded; its text form. `model/tabs` keeps the tabs of a stack side by side | none |
| `model/bar` | Side, size and thickness of the bar, places of its tabs, room left to the windows | none |
| `model/bar_theme` | Colors of a theme of the bar, and its text form | none |
| `model/zones` | Snap layouts of the user: a few cuts of the screen, so its zones always cover it | none |
| `model/look` | Colors, icon and bar of a group; name, pin and color of a tab; as words of the files | none |
| `model/selection` | Tabs chosen together: the only selection of the program | none |
| `model/split` | Layout of a group that shows several tabs: shares, places, minimum sizes, text form | none |
| `model/session` | Remembered groups, matching with the open windows | none |
| `model/overview` | Mission Control: places of the cards, proportions, search | none |
| `model/settings`, `model/shortcut` | Settings, exclusions, keyboard shortcuts as text | none |
| `model/app_id` | What an application is, whatever its window, version or folder | none |
| `model/profile`, `model/rules` | Workspaces and rules as text, screens, limits | none |
| `model/condition` | One condition of a rule: what is looked at, how, and its text | none |
| `model/board` | **Spaces of the screens**: which screen has which Space, which one it shows, who belongs where. The only authority on it | none |
| `model/vm` | Programs that show another computer, and the keys that give the keyboard back | none |
| `model/restore` | Plan of a restoration: which window takes which place, what is missing | none |
| `model/command` | **The registry**: every command, its name, what it needs and is given | none |
| `model/search`, `model/recent` | Search shared by the palette and the pages; pinned and last commands | none |
| `model/input` | Corners, edges, gestures: where, how long, which way; applications left alone | none |
| `model/gesture` | Gesture of one to four movements: read point after point, and when it means nothing | none |
| `model/history` | Groups and windows, last used first. In memory only, 64 at most | none |
| `model/switcher`, `model/alt_tab` | Tiles and moves of the switcher; which keys Alt+Tab keeps | none |
| `model/ico` | Icon files: checked, or built | none |
| `model/line` | Words of `tabspace-cli`, its answers and results | none |
| `platform/identity` | Identifier of an application, place of its program, start of a missing one | shell32, packages |
| `platform/screens`, `platform/files` | Description of the screens; dialogs to choose a file | user32, comdlg32 |
| `platform/dropping` | Hears what another program carries over the bars. Answers "refused", except on the tab of a folder | ole32 |
| `platform/filing` | Folder of a File Explorer window, and the release of files there, in a process of its own | ole32, shell32 |
| `platform/com` | A COM object, released when it is dropped; COM itself, for as long as a thread needs it | ole32 |
| `platform/property` | One property of a window, of an application or of a shortcut: read, written, always freed | ole32 |
| `platform/hook` | A hook of the mouse or of the keyboard on a thread of its own, taken off when its value is dropped | user32 |
| `platform/keyboard` | Keys held now, characters of `AltGr` | user32 |
| `platform/edge` | The wheel, only while the pointer is on an edge that does something | mouse hook |
| `platform/alt_tab` | Alt+Tab, only if the user gives it to TabSpace | keyboard hook |
| `platform/taskbar` | What a window tells the taskbar: read, written, put back | shell32 |
| `platform/ask` | Question of `tabspace-cli` to the running TabSpace, and its answer | `WM_COPYDATA` |
| `platform/system` | Version of Windows, and the warning before Windows 11 | registry, user32 |
| `platform/usage` | Memory, processor time and objects that TabSpace and its guardian use. Read only while the page *Resources* is shown | kernel32, user32 |
| `platform/startup` | Start with Windows, when the user asks for it | registry |
| `platform/carrier` | Moves several windows of other programs in one step, on its own thread | user32 |
| `platform/window` | Safe access to the windows of other programs, `Identity`, screens | user32, dwmapi |
| `platform/gfx`, `icon`, `theme` | Drawing, owned icons, colors of Windows | gdi32, shell32 |
| `recovery/journal` | Original state, written **before** any change | files |
| `recovery/dressed` | What a window said to the taskbar before, and what must go back | none |
| `recovery/legacy` | Data of version 0.1.0 | files |
| `recovery/diary` | Diagnostic log, without window titles | files |
| `model/text`, `app/locales`, `app/language_page` | Texts of the interface, language files, choice of the language | files |
| `spaces` | Virtual desktops, in a **helper process** | COM, partly undocumented |
| `spaces/layout` | List, names and current desktop, and the announcement of their changes | registry |
| `app/registry` | Grouped windows: identity, hooks, peculiarities | WinEvent |
| `app/groups` | Create, join, leave, dissolve, exclude | |
| `app/placement` | Align, park, follow, maximize, minimize, verify, screen change | |
| `app/choosing` | What is done to one tab or several: move, pin, close, sort, color, go back; look of a group | |
| `app/own_size` | Option: a size for each tab. Says too which tabs wait outside the screens | |
| `app/snap`, `zones` | Places the group in a cell, from the maximize button; editor of the layouts of the user | user32 |
| `app/hiding` | Bars that hide or unfold | |
| `app/hovering` | Something carried rests on a tab: its window comes up, without the keyboard | |
| `app/launching` | Applications started from "+", and which window is theirs | |
| `app/panes` | Split view: layouts, separators, panes, drop of a tab inside its group | user32, GDI |
| `app/stacks` | What the user does with a stack: make, fold, name, color, move, undo | user32 |
| `app/watch` | Reads the position of the dragged window, only during a drag | user32 |
| `app/space` | Which group is where, move of a group to another Space | |
| `app/local` | Spaces of the screens: sends windows out of the screens and brings them back, screens that come and go, their file | |
| `app/full` | Full screens with their own Space | WinEvent |
| `app/screen_pages` | Pages of this option | |
| `app/navigator` | List of the Spaces, made on request | |
| `app/overview`, `overview_view` | Mission Control: what is shown and asked, then its picture | user32, dwmapi |
| `app/errand` | One window taken to another Space, group or window | |
| `app/profiles` | Saved workspaces: files, and what a workspace becomes from what is open | files |
| `app/restoring` | A restoration, step by step, its cancellation and its undoing | |
| `app/automatic` | Rules for the windows that have just opened | |
| `app/manager`, `widgets` | The window of the settings, workspaces and rules: elements, focus, screen readers | user32 |
| `app/preferences`, `pages`, `rule_pages` | Its pages: settings and their search, workspaces, rules | |
| `app/themes` | Editor of the themes, on a draft until it is saved | files |
| `app/resources` | Page *Resources*: what TabSpace uses, read each second while it is shown | |
| `app/tour` | Guided tour, one tip at a time | user32 |
| `app/run` | **The only place that runs a command**: context, refusal, result | |
| `app/palette`, `app/hint` | Command palette; short words on the screen | user32 |
| `app/tips` | What TabSpace says once: the first group, the groups that came back | user32 |
| `app/key_pages`, `app/input_pages` | Pages of the shortcuts, then of the corners, edges and gestures | |
| `app/pointing` | What the pointer starts | user32 |
| `app/switcher` | The switcher: tiles, tabs, images, keyboard, mouse | user32, dwmapi |
| `app/integration` | Page of the integration; Alt+Tab on and off; buttons of the taskbar | |
| `app/picture` | Icon of a group | files |
| `app/line` | Answers to `tabspace-cli` | |
| `app/dock` | Edges of the screen, for a group dragged by its bar | user32, DWM |
| `app/steer` | Moves a window after the pointer, one request at a time | user32 |
| `app/bar`, `menu`, `picker`, `rename` | Bar, menus, picker, field for the name of a group | |
| `app/menu_surface` | Draws the rows of the menus. Windows keeps their place, their closing and the keyboard | user32 |
| `app/slide`, `exchange` | Movements that are only drawn: tabs that slide, pictures of two panes that change places | dwmapi |
| `app/bidi` | Keeps names and titles in their own direction inside a sentence, for display only | none |
| `app/drag` | Everything dropped on a bar or away from it: tab, group, lone window | user32 |
| `app/card` | Card beside the pointer, preview of a tab | dwmapi |
| `recovery/isolation` | Stops a test that could reach the data of the user | files |
| `app/persist` | Reading and writing groups and settings | files |
| `app/scribe` | Writes groups and Spaces in a thread, which ends with the last file | files |
| `app/guard` | Starts the guardian and replaces it if it dies | |
| `app/commands` | Command line orders, state dump for the tests | |

## Processes

- **Main**: a single thread handles everything. Events go through a queue; an event received during a handling
  waits for its turn. So there is neither lock nor shared state. During a drag, one more thread (`app/watch`) only
  reads a position and posts a message.
- **Guardian** (`--guard <pid>`): waits for the end of the main process. If that one did not tidy up, it replays
  the journal. A thread of the main process restarts it if it is killed (5 times at most). It is not a child of the
  main process: a third one (`--start-guard <pid>`) starts it and ends at once. Otherwise, ending TabSpace "with its
  tree", or closing the terminal it was started from, would kill both.
- **Helper** (`--desktops …`): makes one call on virtual desktops, then ends. Timeout of 2.5 s. These interfaces
  have already brought down the program that called them. It belongs to a job of the main process, so it ends with it:
  otherwise it could go on moving windows that the guardian is bringing back.
- **Courier** (`--file-away`): one for each thing carried over the tab of a folder, see [Files released on a tab](#files-released-on-a-tab). It belongs to no job: a copy goes on
  if TabSpace stops. Killed with the drag as long as nothing was released.

## Events

No periodic polling at rest, unless the user turns corners or edges on (below). Three global WinEvent hooks (foreground, move, minimize) and three per thread of
grouped application. One more, open with Mission Control only, tells which other windows appear and go. Timers fire once:

| Timer | Delay | Use |
|---|---|---|
| `Settle` | 120 ms (40 ms while a dragged window arrives, 250 ms while the active application is frozen) | end of a movement: decide on the frame |
| `Verify` | 120 ms, then longer | check the result, ask a slow application again |
| `Follow` | 40 ms | pace of the other windows when a move has no visible start |
| `Display` | 700 ms | after a screen change |
| `Preview` | 450 ms | the pointer rests on an inactive tab |
| `Loose` | 120 ms, then 240 ms | check the size of a detached window |
| `Active` | 5 s | remember which tab is active |
| `Overview` | 40 ms | Mission Control: read everything once after a burst of events |
| `Frame` | 10 ms | Mission Control: next step of a transition, or next live images; stops with them |
| `Spring` | 450 ms | something in hand rests on a Space |
| `Pointer` | 30, 80 or 240 ms | corners and edges, **only if they are on**: in a corner, while the mouse moves, at rest |
| `Gesture` | 15 ms | only while the keys of the gestures are held |
| `Switch` | 10 to 70 ms | the switcher: its next live images, or its first showing with Alt held |

## Moving a group

Another program can only be *asked* to move its window: the window moves when that program reads its messages.
No API moves several windows of different programs in the same frame (measured in
[docs/BENCHMARKS.md](docs/BENCHMARKS.md)). So TabSpace does not try to keep them together:

1. **Start** (`EVENT_SYSTEM_MOVESIZESTART`, or drag of the empty part of the bar): `park` sends the inactive
   windows, all covered by the active one, just outside the screens. `parking_spot` picks a place whose nearest
   screen stays the same, so neither density nor taskbar button changes. They are neither hidden, minimized nor
   resized. With a single shadow (on at first) or a size for each tab, they are there already, and stay there at the end.
2. **During the drag**: only the active window and the bar move. Windows announces a move once the application has
   handled it, but shows it before; `watch` therefore reads the position every 2 ms, and the bar does not wait for a
   busy application.
   Two kinds of drag:
   - **title bar or border of the application**: the application moves its own window, TabSpace only follows;
   - **empty part of the bar, or a tab pulled out**: `steer` asks the application to move. The next request waits until
     the application has handled the previous one and gone back to its messages (an empty message sent behind each
     request comes back), then asks for the place of the pointer **at that moment**. So at most one request is waiting,
     whatever the application does. The last place is always asked for at the release.
3. **End** (`MOVESIZEEND`, capture lost, tab change, detach, death of the window): `drop_group` puts every window at
   its final place, under the active one or outside the screens, in one request each. `verify` checks.

After a drag by the bar, `land` waits until the active window has reached its last place (1 s at most). Before that, the
other windows would show beside it.

**Frozen active application.** After about five seconds without an answer, Windows hides the window and shows a copy, the
"ghost", which belongs to Windows and is in no group. `on_freeze` then parks the other windows even without a drag:
moving the ghost uncovers nothing. The tab stays active, and nothing more is asked of the application. Choosing another
tab brings that one back at once. When the application responds again, the group gathers at the place of its window.

Crash in the middle: the journal was written when the windows joined, so guardian or next start bring them back.

## Split view

Group → tabs → layout → visible panes. `Group::split` is `None` for an ordinary group, and everything above holds for it unchanged.
With `Some(Split)`, a group has a *slot* for each visible tab, computed from its frame: nothing else decides where a pane is. A
single tab is the case where the slot is the frame.

- **By the bar or a separator**, no application moves by itself. All the visible windows, the bar and the separators go in
  one step (`DeferWindowPos`), so the screen never shows one without the others. The step waits for every application, so it runs on a
  thread of `platform/carrier`. One step at a time, and only the latest places count.
- **An application that does not answer** would hold that step. After 150 ms it is left behind, and each window gets its own thread: only
  the frozen one stays behind.
- **By the title bar of a pane**, Windows moves that window, `watch` reads its place, and the others follow in the next step. They can be
  one frame late.
- Hidden tabs wait outside the screens during the movement, as in an ordinary group.
- **Places are asked, then checked.** `verify` compares each window with its slot and asks again, a limited number of times.
- The recovery is the one of every group: same journal, same guardian. A layout adds nothing to undo.
- **Panes inside panes**: `Split` is a tree, whose parts go side by side and one above the other in turn. Everything above asks it for slots and dividers only, so a row of two and a tree
  of eight run the same code. A tree is always kept in its simplest form: a part with one pane is this pane, and a part along the same axis as the part around it is merged with it.
  The flat forms are written as before; only a real tree has a new word (`tree`), which an older version ignores.

The research, the prototypes and their measures: [docs/research/split-view.md](docs/research/split-view.md). Behaviour in each case:
[docs/LAYOUTS.md](docs/LAYOUTS.md).

## Spaces

**Reading** needs no undocumented interface. Explorer writes the list, the names and the current desktop in the registry
(`Explorer\VirtualDesktops`); a thread sleeps in `RegNotifyChangeKeyValue` until they change. The desktop of a window comes from
`IVirtualDesktopManager`, documented. Nothing is polled. A change of desktop also cloaks and uncloaks windows, which TabSpace
hears like any other event: the bar follows without waiting for the registry.

**Moving a group** (`app/space`), each step from a thread that posts its answer, so the bar never waits:

1. Ask where every window is, and create the desktop if it is a new one.
2. Write the origin of each window in the journal, and the new desktop.
3. Move the windows. The active one leaves last and arrives first, so no other tab shows.
4. Ask again where they are. All arrived: the group belongs to its new Space, and the journal forgets the origins. One is
   missing: a second try, then all come back and the new desktop is removed.

A crash between 2 and 4 is repaired by the guardian, from the journal. After 4, the desktop belongs to the user: neither the
guardian nor a normal exit removes it.

**What others do.** 250 ms after windows were cloaked or uncloaked, TabSpace asks where they are. If the whole group moved, it
follows. If only some windows did, those leave the group, with their own size. TabSpace never moves them back.

**The keyboard.** When a group leaves the current desktop, the next window there gets it, or the desktop itself. Giving it to a
window of another desktop would take the user there.

**Moving one window** (`app/errand`) follows the same steps, with one more at the end: the window joins a group, makes one or
stays alone only once it has arrived. Until then it belongs to its old group and to the journal.

## Spaces of the screens

An option, off by default. [Guide](docs/SCREEN-SPACES.md), [study, prototypes and decision](docs/research/independent-spaces.md).

**One authority.** `model/board` holds everything: the screens in order, their Spaces, the one each shows, the members of each (a group, or a window alone). It calls
nothing and is tested alone. `app/local` compares it with what is on screen, and makes the difference go away. A member belongs to one Space only; a group, whole,
split view included.

**Hiding.** The windows go just outside every screen, by `SetWindowPos`, the way inactive tabs already do during a drag. Five ways were measured: this one is documented, needs no
cooperation of the application, and whoever kills TabSpace leaves windows that a move brings back. Hiding or cloaking them would leave nothing to click.

**A change**, in this order:

1. The place of every window that leaves is in the journal. Not written: nothing moves.
2. The windows that arrive are asked to come, the active one of each group first in the pile.
3. Those that leave are asked to go. No answer is waited for.
4. The keyboard goes to the window that had it there. If the Space is empty, to the desktop.
5. 250 ms later, once: who did not obey is asked again, a few times, then left alone. One request at most waits in an application.

**Identity of a screen**: the path given by `DisplayConfigGetDeviceInfo`; if it is unknown, the only absent screen of the same model. Two that fit: neither is chosen.
A screen that goes away gives its Spaces to the main one, and they remember where they come from.

**Activation.** A window of a hidden Space that gets the foreground (taskbar, Alt+Tab, another program) takes its screen to its Space. TabSpace never goes against it.

**Full screens** (`app/full`): one second in front and over the whole screen, then `board` gets a Space beside the shown one, with this window alone. The window does not move. It ends when the
window does not cover the screen any more, or closes. Exclusive full screens are left alone.

**With the desktops of Windows**: a window is out of sight if one of the two says so. The Spaces of the screens never call the helper process.

## Mission Control

An ordinary window over the whole screen, made when it is asked for and destroyed when it loses the keyboard. TabSpace draws the
cards with the same software image as the bar; DWM composes the live images over them.

**Why DWM thumbnails.** Checked by reading the screen (`thumbnails`): they show windows that are covered, minimized, inactive in a
group, on another desktop, frozen, or drawn by the graphics processor. The application is not asked for anything, no desktop is
changed, no window moves, and TabSpace never receives a pixel.

| Solution | Why not |
|---|---|
| Windows Graphics Capture, Direct3D 11 | gives the pixels to TabSpace, a session for each window, a yellow border on some versions; nothing for minimized windows |
| `PrintWindow` | asks the application to draw: slow or empty with a frozen one |
| Direct2D, DirectWrite, DirectComposition | useful to animate many layers. Here one image is drawn again in 15 to 25 ms, only when something changes |

- **Data.** Groups come from the model, other windows from Windows, their desktop from the helper. After a burst of events
  everything is read once, and drawn only if it differs. No index, no cache after closing.
- **Never late because of a picture.** The window is shown with icons first. Live images are placed for 30 ms at most at a time.
- **The fade has its own thread**: taking the keyboard makes the main one wait for the application that had it. It ends with
  the fade.
- **Going to a window of another Space**: Windows changes desktop first, then the right tab is activated, then Mission Control
  goes. It covers the screen meanwhile, so no other tab is seen. If the change of desktop fails, activating the window is
  enough: Windows goes there.
- **If it cannot be drawn**, the list of Spaces opens instead. Tabs do not depend on it.

## Commands

```
shortcut   menu   palette   tabspace-cli   corner   edge   gesture
    └────────┴───────┴──────────┬┴────────────┴───────┴───────┘
                         Call { id, argument }
                                 │
                     App::run(call, context, source)
                                 │
           refused, with a reason  ·  done  ·  started  ·  asks for a target
```

- **`model/command::ALL`** is a constant table without any call to Windows. The palette, the page of the shortcuts, `tabspace-cli command list` and
  [docs/COMMANDS.md](docs/COMMANDS.md) read it; a test fails if the document differs. An `enum` names the commands in the code, so a command without
  an action does not compile.
- **`Context`** is taken when the user acts, before a palette or a menu takes the keyboard: the group in front, its tab, the chosen tabs. The command runs on that,
  not on what is in front later. It is checked again when the command runs: a group that is gone is a refusal, never another group.
- **`Source`** changes only how a refusal or a missing target is told, never what the command does. The exceptions are about safety: `tabspace-cli` needs `--yes` to
  close something, and a corner, an edge or a gesture cannot be given such a command.
- **To add one**: a line in `ALL`, a branch in `App::run`, then `UPDATE_DOCS=1 cargo test --test commands`. It is then found, listed, bound and called
  everywhere. The commands of the split view go through here too.
- **Targets** are kept by an identifier: file of the workspace, GUID of the Space, name of the group. Never by title.

**Command line.** `tabspace-cli` finds the control window of the running program and sends one `WM_COPYDATA`; the answer comes back the same way. The receiver
checks the size, the text, and that the other process has the same user and session. Nothing is started, listened to on a port, or passed to a shell. A
named pipe was the other choice: one more thread that waits, for the same service.

## Inputs

**Shortcuts** are `RegisterHotKey` only: Windows finds the keys, and tells when another program has them. Without the Alt+Tab option there is no keyboard hook, so TabSpace never sees what is
typed. For an application left alone, the shortcuts are given back to Windows while it is in front: nothing else lets the application receive them.
Counted: about 1 ms for each.

**Alt+Tab** is refused by `RegisterHotKey`, so the option needs `WH_KEYBOARD_LL`. Every key of every program passes there, which is why it is off by default and kept small:

- its thread waits for keys and does nothing else. What a key means is decided by `model/alt_tab`, a pure state machine tested with random sequences: every key taken down is taken up, and no other;
- `Alt` is never taken. An unassigned key (0xE8) is sent when the switcher opens, otherwise releasing `Alt` alone would open the menu of the application;
- it only posts to the main thread. 500 ms without an answer, and the keys are for Windows again;
- it steps aside in front of a full screen, a remote desktop, a virtual machine and an application left alone. Windows itself does not show it the keys of an elevated program nor of its secure desktop.

| Solution | Why not |
|---|---|
| Take the place of the window of Alt+Tab (`Win+Tab`, `MultitaskingView`) | belongs to Explorer |
| Raw input | sees the keys, cannot keep them: two switchers would open |
| Turn Alt+Tab off by the registry | a lasting change of the computer, for every program, that a crash leaves behind |

**Corners** are read by a timer, 4 times a second at rest and 12 while the mouse moves. This is the one accepted exception to "no polling", and it exists only if the user turned
them on.

| Solution | Why not |
|---|---|
| Mouse hook all the time | every movement of every program would wait for TabSpace; a slow moment of TabSpace would slow the mouse |
| Raw input | wakes TabSpace hundreds of times per second |
| A tiny window in each corner | takes clicks from what is under it, and does not see a corner covered by another topmost window |

**Edges** need to take the wheel away from the window under the pointer, which only a hook does (`WH_MOUSE_LL`). It exists **only while the pointer is on an edge that does
something**, in a thread of its own that does nothing else. The first movement away from the edge removes it, in the hook itself. If TabSpace dies, Windows removes it.

**Gestures** start with a registered shortcut, then read the pointer until the keys are released. Mouse buttons are never read nor kept: a gesture with the right button would have
to hold back each right click of each program, then give it again.

**Coming to the front.** Windows lets a program activate a window only just after an input meant for it. A shortcut is one, a pointer at rest is not. `claim_front` sends an empty
mouse event (no movement, no button) from TabSpace itself: Windows then accepts. Without it, the `corners` scenario fails.

## Taskbar

Windows gives one button to the windows that say the same `AppUserModel.ID`. `SHGetPropertyStoreForWindow` lets any program of the same user say it for them. Two other ways were tried and refused: taking the
buttons away and showing one of ours, or making the windows owned by one of ours. [Study and measures](docs/research/windows-integration.md); table of the properties in [Integration](docs/INTEGRATION.md#what-is-written-and-how-it-comes-back).

- `app/integration::mind_taskbar` compares what the groups want with the records of the journal, after each change of a group. Only the differences reach Windows; at rest it costs nothing.
- Order of writing: journal, then name, icon, pin, and the identifier last. Order of the return: the identifier first, the pin last. So a stop anywhere leaves a trace of TabSpace until the return is complete.
- `recovery/dressed::undo` decides from three states (before, written, now), without any call to Windows. With an identifier of TabSpace, everything goes back. Without it, only what still has the value written by
  TabSpace. Without any trace, nothing: it is another window with the same number.
- The taskbar remembers the name and the icon of an identifier. So the identifier holds a number made from them, and changes with them.
- `platform/identity` never sees the identifier of a group: an application stays itself for the rules and the workspaces.

## Workspaces

Four things that are easily confused, and never mixed in the code:

| | Type | Lives |
|---|---|---|
| What is on screen now | `Group`, `Registry` | while TabSpace runs |
| A saved description | `model/profile::Profile` | in a file |
| An application | `model/app_id::AppId` | anywhere: no number, no folder, no title |
| A window | `platform/window::Identity` | until it closes |

**Restoring** is a plan, then steps. `model/restore::plan` is pure: the same windows and the same profile give the same plan, tested without Windows. The preview shows
this plan and nothing else. Then `app/restoring` runs, at a step every 100 ms **only while it lasts**:

1. *Gather*: missing Spaces are created, missing applications started. Each group waits only for its own windows.
2. *Travel*: windows on another Space go there with the transfer of 0.3.0, written in the journal first.
3. *Settle*: the group is formed or completed, in order, at its place. The keyboard is given once, at the end.
4. *Done*: each group says what is in place and what is not, with the reason.

What was there before is remembered for undoing: groups, Spaces, places. The journal still holds the original place of each window, so a stop at any
step brings everything back, as for any group.

**Starting** (`platform/identity`): `CreateProcessW` with the full path and no argument, or `IApplicationActivationManager` for an application of the Store. Never
`ShellExecute`, which would open documents and links. The program of a profile is a bare file name, looked up where it was, then in *App Paths*; the preview shows what was
found. A process is not a success: the window that opens must be of this application, otherwise the place is lost after 30 s.

**Rules** (`app/automatic`) hang on an event that already existed: a window outside any group comes to the front. A one-shot timer lets it settle. Nothing runs without an active
rule. A loop is impossible, because a window is looked at once in its life, by its number and its thread. One exception, which ends by itself: if a rule reads titles and none took the window, it
is looked at again after 0.8, 2.5 and 6 seconds, then never more.

A condition (`model/condition`) is a subject, a test and a text. What is not understood makes the rule unusable, never wider. Regular expressions were left out: they take a library, or an engine of our
own that a pattern could keep busy for ever. `*` and `?` are matched in a time proportional to the lengths.

**The window of the workspaces** draws with the canvas of the bars and exists only while it is open. A page is a list of elements; it is made again when something changes, and drawn only
if the list is different. The keyboard, the mouse, the screen reader and the tests all read this same list.

## Dragging tabs and groups

**Nothing changes before the release.** A carried tab stays in its group; only a card and a mark in the target bar show
what would happen. So Escape, a crash, a lost mouse or an application that closes has nothing to undo.

| Dropped on | A tab | A group | A lone window |
|---|---|---|---|
| a bar | `transfer` | `merge` | `join_at` |
| the title bar of a lone window | `pair`: new group | moves | moves |
| anything else | `set_apart`: separate window | moves | moves |

- A press becomes a drag after 6 pixels. A tab leaves its bar only one bar height away, or over another bar.
- Escape is a global shortcut taken **only during a drag** by a bar: the application keeps the keyboard meanwhile.
- The journal does not change during a transfer or a merge. It holds the place each window had before any group, so a stop
  at any moment brings every window back there.
- A detached window takes the size written in the journal, adapted to the density of the screen where it is dropped.
- A lone window dragged by its own title bar joins only if it really moved: resized, snapped, maximized or brought back by
  Escape, it stays out.
- **Edges of the screen, by the bar** (`app/dock`): Windows snaps only the windows it moves itself. Handing the drag over to it
  (`SC_MOVE`, even with the input state shared by `AttachThreadInput`) was tried: the move does not start, because the
  button was pressed in another program. So TabSpace announces the place, then asks for a real maximized state at the top,
  or gives half of the work area on the sides. It is **not** Windows Snap: no corners, no Snap layouts, no Snap assistant,
  and Win+arrows does not see the group as snapped. The title bar and the keyboard keep all of that. The Windows setting
  that turns snapping off is respected. An edge shared with another screen is only a way through.
- A maximized window left behind another tab is restored at the end of the drag only: restored earlier, it would show.
- In a merge, the active window keeps its place in the stacking order. It already has the keyboard, so Windows would not
  raise it again.

**Previews** use DWM thumbnails. Windows composes the picture; TabSpace gets no pixel, stores none, and frees the
thumbnail with the card.

## Languages

`model/text.rs` holds the texts, `app/locales.rs` finds the files. Everything shown to a person is asked for by key: `tr!("key")`, `tr!("key", name = value)`, `trn!("key", number)`.

- **English is `locales/en.lang`, inside the executable.** It is the reference for the keys, the names between braces and the plurals. Titles and words of the commands are there too.
- **Another language is a file read at run time**, from `state\locales`, then `locales` beside the program. It is only data: 512 KB at most, UTF-8, read line by line. A wrong line
  is left out alone, a wrong head refuses the file, and English fills what is missing. The path is made from a checked code, never from a text of a file.
- **The format is our own, `key = text`.** Fluent and gettext would each bring a dependency, or a parser larger than the need; JSON and TOML have neither comments kept above each
  text nor errors told by line without a parser of their own. A line for each text is easy to read, to compare in a pull request and to check. Eleven ways of counting are built in.
- **What programs read does not change**: names of commands, keys of the settings, formats, logs. For `--json`, the sentences said during the request are remembered with their
  English (`text::record`), and the answer gives the English one.
- A loaded language stays in memory until the end, so that a text can be kept anywhere: each choice of a language costs the size of its texts.
- `text::pseudo` makes an invented language, longer and with other alphabets, for the tests only.

`tests/locales.rs` refuses a key that does not exist or is never used, values that do not match, a wrong line in any language, and a broken link between documents.

**Which translation is behind** is a question for the project, not for the program. `examples/i18n`, a tool that is never delivered, compares each English message with the start of the SHA-256 that
`locales/reviewed/<code>.txt` holds: the text that the translation was read against. Keys stay the same when a text changes. Every day this only gives warnings, so that English can change alone; `check --release`,
which `scripts/package-release.ps1` runs, refuses a complete language that is behind. The tool has its own reading of the files, because the one of the program keeps neither wrong lines nor their
place; `tests/i18n.rs` checks that both refuse the same lines. SHA-256 is written there too, 40 lines with the published examples as a test, rather than a dependency.

## Rules that must hold

1. **Journal first.** If the journal cannot be written, no window is touched.
2. **Never wait for another program.** `SWP_ASYNCWINDOWPOS`, `ShowWindowAsync`, short timeouts.
3. **Only one place closes a window of another program**: `Registry::close`, on an action of the user, with a trace.
4. **A window number is not an identity.** Compare the process and its creation date (`Identity`).
5. **An announcement of Windows can come too early.** After each change of foreground, `verify` checks again.
6. **"Hidden" comes before "destroyed".** Wait 100 ms before concluding that an application hid itself.
7. **A journal belongs to one run.** A late guardian does not replay the journal of the next run.
8. **An echo is not a gesture.** A slow application obeys late. Minimizing, recalling or restoring goes through
   `Registry`, which recognizes the effect of our own requests. Otherwise the group minimizes and returns in a loop.
9. **Move nothing while the Windows key is down** on a snapped window: Win+← then ↑ is one combination.
10. **The bar refuses the keyboard, except in front of a panel of Windows** (Start menu, notification), and decides
    it on hover, before the click.
11. **Whoever parks must bring back.** Every way out of a drag goes through `drop_group` or `leave`, and the request to
    come back is sent without checking the current position: an earlier request may still be waiting in a hung
    application. With a single shadow, or if each tab keeps its own size, windows also wait there at rest: `Registry` notes where each belongs, and brings it back
    before it closes, is minimized, leaves its group, or the session ends.
12. **Never more than one move request waiting in an application.** The pointer moves faster than a busy application can
    follow. Requests that pile up make it late, then deaf, then frozen.
13. **Show the bar before stacking anything under it.** Still hidden, it may be behind every other application, and the
    windows placed under it would go there too.
14. **Inactive windows go where the active one is, never where it should be.** It may be slow, or frozen.
15. **Never activate a window of another desktop** without a request to go there: Windows would change desktop.
16. **A desktop is removed only if TabSpace created it for a move that failed**, or if the user asks twice in Mission Control
    and it is empty.
17. **A pointer that appears is not a pointer that moves.** Windows announces a movement when a window opens under the mouse:
    compare the positions before changing a selection.
18. **A window minimized without a request of TabSpace was minimized by the user**, even if nothing was announced yet. Windows
    says so only once the application has handled every message of the change: 40 ms to several hundred. Wait, do not align.
19. **A profile describes, it does not order.** It never holds the number of a window, a title, an argument or a document. What it asks for is shown before it is done.
20. **What the user does wins over a rule.** A window is looked at once, or for six seconds when a rule waits for its title; moved, taken out or dissolved by the user, it is never taken again.
21. **One selection, one way to move several tabs.** Bars and Mission Control share `App.selected` and `transfer_all`. A group that gives all its
    tabs is merged whole: taken one by one, its last tab would be let go.
22. **A bar that comes out never changes the room of the windows.** Hidden, it keeps the room of its line; out, it passes over them.
23. **A name follows a window, not an application.** After a restart it is given back only beyond doubt.
24. **What was not done by the user is not done.** The state "on top" of a window is in the journal before it changes, and comes back.
25. **TabSpace never copies, moves or deletes a file.** On the tab of a folder known for certain, Windows does, after the screen said what and where. Everywhere else the bar answers "refused", and brings a window up without taking the keyboard from the program that
    carries.
26. **A program that starts is not a window that opens.** Only a window that was not there before, of the same application, joins a group. One that
    was already open belongs to the user.
27. **One command, one place.** What a shortcut, a menu, the palette or a script does goes through `App::run`. None has its own version.
28. **No listener stays on the mouse or the keyboard without the user asking for it.** The hook of the wheel lives as long as the pointer is on the edge, the one of Alt+Tab as long as its option is on.
    When in doubt, the input goes to the application.
29. **What the mouse starts by accident must be harmless**: off by default, never a command that closes, nothing during a drag, over a full screen or while a menu is open.
30. **No title and no target in a history or a log.** Names of commands only.
31. **What is written on the window of another program is in the journal first, and its record stays until the window was read again.** Not only until the request was accepted.
32. **Windows keeps what it had unless the user says otherwise.** Alt+Tab and the taskbar are off by default, and one command gives both back.
33. **A place read outside the screens is never the place of a window.** Neither remembered, nor written in a workspace, nor given back.
34. **A window minimized when its Space leaves is known as away.** Opened later, it takes its screen to its Space, not itself to the wrong one.
35. **The end of a full screen wins over a return.** The whole screen is not a place to go back to.
36. **Only `model/board` says who belongs to which Space of a screen.** Mission Control, the switcher and the workspaces ask it, and keep no copy.
37. **What is emulated has another name than what Windows does**, in the interface as in the documents.
38. **A text of the interface is a whole sentence under a key of `en.lang`**, never pieces put together, and never read again by the program: no decision depends on what is shown.
39. **No language file can prevent the start**, start something or name a path.
40. **A stack is not a group.** It has no window, no bar and no place of its own; the order of the tabs says where it is, so undoing it moves nothing.
41. **The number of a thread is used only while its handle is open.** Windows gives the number of a thread that ended to another one, perhaps of another program.
42. **Nothing stays borrowed during a call that can run messages** (COM, `SendMessage`, a menu): a second borrow ends the program, since a panic may not cross Windows.
43. **Libraries come from the folder of Windows only** (`/DEPENDENTLOADFLAG:0x800` in `build.rs` for the start, `system::trust_windows_only` for what parts of Windows load later). The portable program may stand in a folder of downloads, beside anything. `tests/planted.rs` starts it among false libraries.
44. **What the user made is never erased because it could not be read.** The file is renamed `.unreadable` first. Settings, rules, groups and Spaces reach the disk before they replace the old file.
45. **Several windows that leave together are written once** (`App::at_once`). Only for windows that go away: until the end, the journal still has them.
46. **A COM pointer is owned only through the `unsafe` functions of `platform/com`.** The field is private: whoever holds a `Com` holds a valid object. It is made after a success only, never by `then_some`, which makes it in all cases and releases it: a refused call would then end the program.
47. **What one process lends to another is given back if nobody takes it** (`filing::Ticket`). In doubt it is kept: given back twice, an object could go while someone uses it.
48. **A gesture does not wait for the disk** (`app/scribe`): remembered groups and Spaces are written by a thread, in order, last content only. The recovery journal never goes there: no window changes before it is written. An answer to `tabspace-cli`, the exit and the end of the session wait for the disk.
49. **`unsafe` is explained, or the build of the checks fails** (`[lints]` of `Cargo.toml`, `clippy.toml`): a `SAFETY` comment for each block, a `# Safety` section for each `unsafe fn`. `model` and the modules that need none forbid it (`#![forbid(unsafe_code)]`).

## Data of version 0.1.0

0.1.0 used French names. `recovery/legacy` handles them at startup, once no other TabSpace runs:

| 0.1.0 | Now | What happens |
|---|---|---|
| `etat\` | `state\` | the old folder is kept |
| `reglages.txt` and its keys | `settings.txt` | copied once, translated; unknown lines are kept |
| `groupes.txt` | `groups.txt` | copied once |
| `journal.txt` | same name | moved, then replayed: windows left by a crash of 0.1.0 come back |

A file that already exists under its new name is never replaced. Both versions use the same mutex, so they cannot
run together, and the new program can give orders to a running 0.1.0. The format of the files did not change.

## Dependencies

One: `windows-sys`, declarations without code. Parts of it added since 0.5.0, each for one need:

| Feature | Reason |
|---|---|
| `Win32_Storage_Packaging_Appx` | identifier of an application of the Store, from its process |
| `Win32_UI_Shell_PropertiesSystem` | identifier that a window gives to the taskbar: tells a web application from its browser |
| `Win32_UI_Controls_Dialogs` | the dialogs of Windows to open and save a file |
| `Win32_System_SystemServices` | keys held during a mouse message: Ctrl+click and Shift+click |
| `Win32_System_Memory`, `Win32_System_Diagnostics_ToolHelp` | what the memory of TabSpace is made of, and its number of threads, for the page *Resources* |
| `Win32_System_Ole`, `Win32_System_Com_Marshal` | hears a file carried over the bars (`RegisterDragDrop`), and gives it to the courier process |
| `Win32_UI_Shell_Common` | place of a folder, for the files released on its tab |
| `Win32_System_Com_StructuredStorage`, `Win32_System_Variant` | frees a property after reading it (`PropVariantClear`) |
| `Win32_System_WindowsProgramming` | the bench only: processor cycles of a process, exact where its times come in steps of 16 ms |

## Undocumented interfaces

| Interface | Where | If it changes |
|---|---|---|
| `IVirtualDesktopManagerInternal`, application views | `spaces`, helper process | moving and creating are greyed out; going to a Space activates one of its windows instead; tabs are not concerned |
| `Explorer\VirtualDesktops` (registry) | `spaces/layout` | the list of Spaces says that it is not available |
| `AccentColor`, `ColorPrevalence` (registry) | `platform/theme` | `DwmGetColorizationColor` instead, or default colors |
| `AppsUseLightTheme` (registry) | `platform/theme` | light theme, can be set by hand |

`IsWindowArranged` is documented but missing from the import libraries: it is looked up at run time.

## Logo

`assets/tabspace.svg` is the source. After a change, `assets/make-icon.ps1` draws `assets/tabspace.ico` again, with
nothing to install. The drawing touches the edges: a margin makes it look small near the clock. `build.rs` puts the
`.ico` into `tabspace.exe`: it writes the resource file itself, so no resource compiler and no dependency are needed.
`tests/icon.rs` checks that Windows finds it and that it fills its square.

At 100 %, the icons near the clock of Windows 11 have 20 pixels. One of 32 is reduced to 20, but 16 and 24 stay as
they are: too small, or too large.
`platform/icon` therefore asks for 1.25 times the usual "small icon". Measured at 100 % only.

## Files released on a tab

The bar is an `IDropTarget`. On the tab of a File Explorer window, and nowhere else, its answer is the one of the folder:

1. The bar starts a courier process and gives it the `IDataObject` of the drag (`CoMarshalInterface`), then the window, the keys and the point each time they change. It never waits: until the answer
   comes, it says "refused".
2. The courier looks for the folder: `IShellWindows`, then for each view `IShellBrowser`, `IFolderView`, `IPersistFolder2`. Of several tabs of the same window, the one on top, if the title agrees.
   Any doubt, and there is no folder.
3. It asks this folder for its own `IDropTarget` (`IShellFolder::CreateViewObject`) and passes everything on. Copy or move, questions, rights, progress: all of it is Windows.
4. The Explorer, as a source, lets folders copy in the background (`IDataObjectAsyncCapability`). The folder then works in a thread of the courier, and nothing says when it is done: the courier used
   to stop before, and nothing was copied. It now turns this off, tells the source that the operation has started, which sets it free, files everything itself, and says when it has ended. Of a move,
   the source is told "nothing": Windows takes the originals away, and a source told "moved" would delete them before they are copied.
5. At the release, the courier looks for the folder again. If it is another one, nothing is done. Meanwhile the bar waits as any target does, but its messages go on: a question about a file left open
   does not stop the tabs.

Why another process: the extensions of the Explorer are loaded by the folder, a dead network drive can take a minute to answer, and a copy must not end with TabSpace. Rejected: `IFileOperation`
called by TabSpace, which would have to guess what each combination of keys, disks and formats means.

## Tabs in 0.5.1

- `Tabs` holds the order, the number of pinned tabs (always the first ones) and the order of use. No second list can disagree with it.
- `Look` (group) and `Marks` (tab) are written with the same words in the session, in the workspaces and in the commands of the tests. Unknown
  words are ignored, a value that makes no sense gives the default.
- `Stance` is what a bar really does: the look of the group where it says something, the settings elsewhere. `Edge` turns it into rectangles, for the
  four sides with the same code.
- Closing several windows sends the ordinary request to each, then looks once, after 700 ms, for one that shows a question.
- Going back through the tabs looks at the modifier keys every 40 ms, only while they are held, without a keyboard hook.
- The timers shared by the program are the numbers below 32 (four for each group, from the group 8).

## Prepared, not built

- **A change that follows the fingers**: `app/local` changes at once, in one step. See the [roadmap](ROADMAP.md).
- **A desktop of Windows for each screen**: Windows changes desktop on every screen at once, without a documented way around it. TabSpace has [Spaces of its own](#spaces-of-the-screens) instead, since 0.6.0.
