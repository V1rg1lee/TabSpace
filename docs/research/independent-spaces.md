# Independent Spaces for each screen: study, prototype and decision

28 December 2026, Windows 11 Home 26300.10251, for version 0.6.0.

**[T]** tested on this computer with windows of the bench, **[S]** read in a source or a ticket, **[D]** documented by its
vendor, **[H]** not verified.

## Decision

**Go**, as an option that is off by default: Spaces of TabSpace itself, one set per screen, inside one desktop of Windows.
The windows of the Spaces that no screen shows wait **outside the screens**, moved there by the documented `SetWindowPos`.
The desktops of Windows stay the usual way, unchanged.

They are **emulated**. Windows has no independent desktop per screen, and nothing in TabSpace may suggest otherwise. Three
things must keep three names:

| Name in the documentation | What it is | Changes |
|---|---|---|
| Space, or desktop of Windows | Native virtual desktop. Task View, Ctrl+Win+arrow, gestures of Windows | Every screen at once |
| Space of a screen, or independent Space | Made by TabSpace. Windows does not know it | One screen |
| Independent native desktop | **Does not exist** in Windows 11 26H2 | - |

## Does Windows support it?

- **Documented.** `IVirtualDesktopManager` has three functions: is a window on the current desktop, which desktop is it on,
  move it. No screen appears in any of them, and moving the window of another program is refused **[T]**, already seen in
  [spaces-and-vms.md](spaces-and-vms.md). [Reference](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) **[D]**.
- **Undocumented.** The internal interface of Explorer switches one current desktop. Some builds of Windows 10 and 11 took a
  monitor as a parameter in it; the present build does not, and projects that follow these interfaces, such as
  [VirtualDesktop](https://github.com/MScholtes/VirtualDesktop), offer no switch for one screen **[S]**.
- **Announced?** Nothing found in what Microsoft says of [26H2](https://techcommunity.microsoft.com/blog/windows-itpro-blog/an-it-pro’s-guide-to-windows-11-version-26h2/4559760);
  users [still ask for it](https://learn.microsoft.com/answers/questions/788101/windows-11-indendent-virtual-desktops-on-each-moni.html) **[S]**.

Approach A of the brief, independent native desktops, is therefore impossible, not merely difficult.

## What the others do

Read in their sources on 28 December 2026. Nothing was copied: several are under the GPL, TabSpace is under MIT.

| Project | Licence | Commit read | How an inactive window is hidden |
|---|---|---|---|
| [des-k](https://github.com/CanaanGM/des-k) 0.11.0 | GPL-3.0 | `569413fcd3` | `IApplicationView::SetCloak`, `src/cloak.rs`. Checks the identifiers first, writes its list before hiding |
| [GlazeWM](https://github.com/glzr-io/glazewm) 3.10.1 | GPL-3.0 | `5709ad0a3c` | Same (`set_cloaked`), or `SW_HIDE`, or a corner of the screen |
| [komorebi](https://github.com/LGUG2Z/komorebi) | Not an open-source licence | `72aa4c97ad` | Same, or minimize, or hide. Its own notes speak against the last two |
| [IndepenDesk](https://github.com/harungecit/IndepenDesk) 0.4.0 | MIT | `21c9b74020` | `SW_HIDE`; the list is written, and shown again at the next start |
| [AutoSpaces](https://github.com/premekvibe/AutoSpaces) 0.3.1 | GPL-3.0 | `64c1acdfbb` | Native desktops only: see [fullscreen-spaces.md](fullscreen-spaces.md) |
| [PowerToys](https://github.com/microsoft/PowerToys) 0.104 | MIT | `b38c64175f` | No Space. Its Workspaces place windows once |
| WindowTabs, [leafOfTree](https://github.com/leafOfTree/WindowTabs) and [standard-software](https://github.com/standard-software/WindowTabs) | MIT | `2526bfbe97`, `537d9def96` | No Space |
| [VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor), [VirtualDesktop](https://github.com/MScholtes/VirtualDesktop) | MIT | `ceb648849d`, `a725cbd3cd` | Drive the native desktops |

`SetCloak` belongs to Explorer and is not documented. Tickets show the price: windows that stay invisible after a remote
session (GlazeWM [#1446](https://github.com/glzr-io/glazewm/issues/1446)), after being minimized
([#1358](https://github.com/glzr-io/glazewm/issues/1358)), or never uncloaked (komorebi
[#925](https://github.com/LGUG2Z/komorebi/issues/925)); a desktop that no longer reacts
([#1755](https://github.com/LGUG2Z/komorebi/issues/1755)) **[S]**.

Worth keeping, as ideas: write before hiding (des-k, IndepenDesk); the windows of an unplugged screen wait for it (des-k);
an application of another workspace that comes to the front brings its workspace (des-k).

## Prototype 1: five ways to hide

`bench away-park away-minimize away-hide away-cloak away-desktop`: eight windows on the second screen, one on the first.
Milliseconds until the screen itself shows the change, median and worst of 12. **[T]**

| | Outside the screens | Minimized | `SW_HIDE` | `SetCloak` | Another native desktop |
|---|---|---|---|---|---|
| Documented | yes | yes | yes | **no** | **no** |
| Property changed | position | show state | visibility | cloak of Explorer | desktop |
| Away | 25 (45) | 262 (359) | 152 (209) | 17 (20) | 20 (30) |
| Back | 35 (58) | 128 (128) | 25 (59) | 17 (26) | 21 (65) |
| Place kept after 12 round trips | 8 of 8 | 8 of 8 | 8 of 8 | 8 of 8 | 8 of 8 |
| Other screen: windows and keyboard | untouched | **keyboard lost** | untouched | untouched | untouched |
| Still listed by Alt+Tab | **yes** | yes | no | no | no |
| Buttons left in the taskbar, of 9 windows with 8 put away | 9 | 9 | 1 | **9** | 1 |
| Picture of the window, content changed since | as it was | as it was | as it was | up to date | up to date |
| Brought to the front by Windows while away | in front, still outside | in front, still minimized | in front, invisible | shown by Explorer | **every screen changes desktop** |
| Application busy or frozen | stays until it answers | stays | stays | leaves | leaves |
| Maximized window | stays so | loses it while away | stays so | stays so | stays so |
| Order of the windows | kept | lost | lost | kept | kept |
| After TabSpace is killed | outside, listed, `tabspace restore` | in the taskbar | invisible, listed nowhere | **invisible, no documented way back** | on a desktop that can be opened |

The test windows draw with GDI and only when Windows asks: outside the screens, Windows does not ask. A program that draws
by itself may well stay up to date there **[H]**.

Reading:

- **`SetCloak` is the best in speed and with frozen applications.** It is still refused: not documented, changed by Windows
  several times, and the only one whose failure leaves a window that nothing documented can show again.
- **Minimizing** takes the keyboard from the other screen, loses the order of the windows and cannot be told from what the
  user minimized.
- **Hiding** makes a window that no list of Windows shows: an accident would hide it for good.
- **Another desktop** changes every screen as soon as Windows brings one of these windows to the front.
- **Outside the screens** keeps everything reachable by Alt+Tab and the taskbar even without TabSpace, changes one property
  that the journal already knows how to put back, and TabSpace has done it at every drag since 0.1.1.

What this choice costs, and will be said to the user:

- a frozen application stays on screen until it answers (it then leaves by itself);
- Alt+Tab and the taskbar show the windows of every Space of a screen. Choosing one brings its Space;
- a window closed while its Space is away may remember a place outside the screens. Most applications check it **[H]**.

## Prototype 2: two screens, two Spaces each

`bench away-rooms`, eight windows, model `src/model/board.rs`, journal of TabSpace. Screens of 1920 x 1080 at 120 dpi and
1280 x 1024 at 96 dpi, the second one at negative coordinates. **[T]**

| Asked by the brief | Result |
|---|---|
| Switch one screen, then the other | Independent: the other screen keeps its windows and the keyboard |
| 30 switches, seen on the screen | 64 ms, worst 80 |
| Window in use kept for each Space | Given back when its Space returns, only if the keyboard was on that screen |
| Move an application to a hidden Space of the other screen | Same size after 3 round trips between 96 and 120 dpi |
| Minimized window | Not opened |
| Dialog box | Leaves and comes back with its window |
| Busy application | Stays on screen, leaves once it answers, comes back |
| 9 switches in a burst | Every window at its place, **after a correction** |
| Window closed while away | Nothing else changes |
| Everything killed | 4 hidden windows out of 4 returned by `tabspace.exe restore` alone |

**Defect found by the prototype.** In a burst, a window is asked to leave again before it has read the request to come back:
its present position, outside, was taken for its place, and it was lost for good. Rule for the product: *a position outside
the screens is never the place of a window.*

Not tested for real: three screens, an ultrawide one, unplugging, sleep. The screens of the owner are neither unplugged nor
reconfigured by the tests. The model is tested with screens that come and go; Windows itself is not **[H]**.

## Conditions for a go

| Condition | Met |
|---|---|
| Each screen really switches alone | yes |
| Other screens unchanged | yes |
| Every application stays reachable | yes, by Alt+Tab, the taskbar, TabSpace and `restore` |
| Predictable keyboard | yes |
| No permanent loss | yes, tested with every process killed |
| State can be recovered | yes, same journal as the groups |
| Acceptable speed | yes, 64 ms for four windows |
| Compatible with ordinary groups | to be shown by the scenarios `local-*` of the product |
| No invasive change | yes: documented position of the window, nothing in Explorer |

## In the product

**Built and tested in 0.6.0**, scenarios `local-*`: ordinary and split groups, dialogs, frozen applications, 120 and 96 dpi, a screen that goes away (simulated), Mission Control,
workspaces, full screens, every process killed. [Guide](../SCREEN-SPACES.md), [measures](../BENCHMARKS.md), [what is not verified](../COMPATIBILITY.md#spaces-of-the-screens-060).

See `ARCHITECTURE.md`. In short: `model/board.rs` alone says who belongs where and what each screen shows; `app/local.rs`
applies it; a group of a hidden Space is parked by the code that already parks it during a drag; a window outside any group
is taken only if the user puts it in a Space, or asks for all of them.
