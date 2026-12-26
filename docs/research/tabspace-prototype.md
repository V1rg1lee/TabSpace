# TabSpace: prototype of universal tabs

*25 December 2026. Measured on the owner's PC (Windows 11 Home, version 26300) with the delivered prototype.
Translated from French on 26 December 2026; names of files and scenarios are those of the prototype.*

## The essentials

- **Universal tabs work on this PC**, without injection, reparenting or administrator rights. Firefox, RustyFiles, VS Code and Calculator were gathered in one group.
- **A free competitor already does almost all of this.** [WindowTabs (leafOfTree)](https://github.com/leafOfTree/WindowTabs) is free, under the MIT license, very active and much more complete than this prototype. Making tabs again is not enough to justify TabSpace.
- **What remains open is the hierarchy Spaces > Groups > Tabs.** None of the tools studied brings it together. The prototype already shows its core: four fingers change desktop, and each desktop keeps its group.
- **Advice: try both, one evening each.** Continue only if WindowTabs bothers you or if you really miss the link between tabs and spaces.

## An incident to know about

A restart of Explorer had been requested as a test. **It left the PC without taskbar or desktop for about four minutes.** Windows did not restart Explorer because the RustyFiles dock owns the window name of the taskbar. With the owner's agreement, the dock was stopped, Explorer started again, then the dock. Everything came back.

- **The prototype had a defect too**: its calls to virtual desktops crashed it when Explorer disappeared. They now run in a small separate process, which can fail without touching the tabs.
- **The real restart was not repeated.** The crash and the hang of that process were simulated; tabs keep working. The behaviour during a real restart is therefore **not verified**.
- **This risk exists without TabSpace**: if Explorer crashes one day with this dock open, it will probably not come back by itself. Quitting RustyFiles, then starting `explorer.exe` from Task Manager, should be enough.

## Competitors

| Tool | Tabs | Saved groups | Spaces | License | To remember |
|---|---|---|---|---|---|
| [WindowTabs, leafOfTree](https://github.com/leafOfTree/WindowTabs) | yes, very complete | yes | no: separate groups per desktop | MIT | the reference |
| [WindowTabs, standard-software](https://github.com/standard-software/WindowTabs) | yes | yes | a group can cover several desktops | MIT | active variant |
| [des-k](https://github.com/CanaanGM/des-k) | no | no | yes, per screen, with an overview | GPL-3 | asks to turn off the Windows gestures |
| [AutoSpaces](https://github.com/premekvibe/AutoSpaces) | no | no | one desktop per maximized window | GPL-3 | follows internal interfaces well |
| [VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor) | no | no | library only | MIT | technical building block |
| [Groupy 2](https://store.steampowered.com/app/2296360) | yes | yes | not observed | paid, $9.99 | "mixed" Steam reviews |
| [TidyTabs](https://nurgo-software.com/pricing/tidytabs) | yes | not observed | not observed | free for personal use | proprietary |
| PowerToys Workspaces and FancyZones | no | window layouts | no | MIT | launches or arranges, without grouping |

### WindowTabs up close

Its code and issues were read. **The program was not run at that time**: the points about its behaviour come from its sources and its users.

**What it does better than TabSpace today**: automatic grouping rules, split view, command palette, tab search, Alt+Tab replacement, saving and relaunching groups, transitions that hide blank frames. The project has about 78,000 lines, changed daily.

**What can bother**:

- slowness reported ([252](https://github.com/leafOfTree/WindowTabs/issues/252)) and redraw after maximizing ([248](https://github.com/leafOfTree/WindowTabs/issues/248));
- minimizing windows ([255](https://github.com/leafOfTree/WindowTabs/issues/255)) and hover with several screens ([234](https://github.com/leafOfTree/WindowTabs/issues/234));
- integration with virtual desktops and Win+Tab is **requested, but not done** ([249](https://github.com/leafOfTree/WindowTabs/issues/249)).

| | WindowTabs (leafOfTree) | TabSpace prototype |
|---|---|---|
| Technology | F#, .NET Framework 4.8 | Rust, a single dependency |
| Executable | 5.6 MB | 0.34 MB |
| Memory | not measured; an old closed issue speaks of about 200 MB ([127](https://github.com/leafOfTree/WindowTabs/issues/127)) | 5.4 MB of private memory, guardian included |
| Link with the application | the application becomes the owner of the bar | no link, only stacking |
| After a crash | groups restored at restart; no guardian found | windows put back by a guardian |
| Features | very many | the strict minimum |
| Maturity | years of real use | one day |

### Why choose TabSpace?

**Credible reasons**

1. A single logic for tabs, groups and spaces, with consistent navigation.
2. Groups that are sent, named and found again by space.
3. Everything put back at once if the tool crashes.
4. A very small footprint.

**Insufficient reasons**: "tabs everywhere", "in Rust" or "lighter". Few people would change tools for that alone.

**Another way**: propose the integration of virtual desktops to WindowTabs. Less work, but in 78,000 lines of F# and without control of the product.

## Architecture

**Principle**: the windows of a group are stacked in exactly the same place. Changing tab means bringing a window to the front. If TabSpace disappears, each application goes on normally.

| Subject | Choice |
|---|---|
| Bar | separate window, slipped just behind the active window, which never takes the keyboard |
| Events | announcements of Windows (`SetWinEventHook`), without injection; no monitoring loop |
| Alignment | on the visible rectangle (DWM), invisible borders deducted |
| Calls to applications | all asynchronous: a frozen application does not freeze the bar |
| Maximizing | the window stays maximized, lowered by the height of the bar; VS Code refuses and fills the screen as a normal window |
| Recovery | journal written **before** any change, guardian process, replay at the next start |
| Alt+Tab, taskbar | unchanged: each window stays visible there separately |
| Administrator applications | refused and greyed out in the list |
| Virtual desktops | adapter isolated in a disposable process |

**Undocumented interfaces**: a single area, creating desktops and moving windows to them. If an update of Windows breaks them, the command is greyed out and tabs go on.

## Touchpad gestures

| Gesture | Proposal | Today |
|---|---|---|
| 4 fingers left/right | spaces | **already native, nothing to replace** |
| 3 fingers left/right | tabs of the group | can be set in Windows, without code |
| 3 fingers up | view of the group | same setting, once the view exists |
| 4 fingers up | view of the spaces | same setting; Win+Tab meanwhile |

Windows can [assign a custom shortcut](https://www.elevenforum.com/t/change-touchpad-three-finger-swipe-gestures-in-windows-11.7514/) to each three or four-finger gesture. Assign `Ctrl+Alt+←` and `Ctrl+Alt+→` to three fingers. The gesture then acts once per swipe, without following the fingers. **The settings were not changed and this one was not tried.**

Reading the touchpad ourselves would require, like des-k, turning off the Windows gestures. Not advised.

## Measurements

Four real applications in one group:

| Measurement | Result |
|---|---|
| Processor at rest | 0 ms used in 30 s |
| Private memory | 4.1 MB, plus 1.3 MB for the guardian |
| Working set | 16.4 MB, plus 7.6 MB for the guardian |
| Executable | 339 KB |
| Events in 30 s of rest | 1, without any redraw |

Test windows, with real clicks:

| Measurement | Result |
|---|---|
| From click to active window | median 8.7 ms; 95 % under 23 ms; maximum 24 ms |
| Same measurement, previous run | median 16.3 ms; maximum 25 ms |
| Bar up to date during a resize | 20 ms on average (12.5 ms in the previous run) |
| Offset between covered windows | 0 px |
| Put back after a crash | 20 to 30 ms |
| Minimizing the group (real applications) | 41 to 62 ms |

Latency stops when the window becomes active. The time the application takes to redraw is not counted; a brief flash remains possible.

## Tests

**The 22 automatic scenarios pass on the final version**, plus 15 unit tests. One reservation: out of seven tours with real applications on this version, one reported an incomplete minimization. It used a fixed wait of 0.6 s; the next four, with a measured wait, passed. The cause was not established.

| Requested case | Result |
|---|---|
| Change tab, move, resize, reorder, detach | passed |
| Maximize, restore, minimize, recall | passed |
| Very fast clicks (60 clicks, 30 shortcuts) | passed |
| Close or kill an application | passed; after a crash, Windows decides who gets the keyboard |
| Foreign window on top, new window, dialog box | passed |
| Crash of TabSpace, then of TabSpace and the guardian | passed |
| Minimum size, fixed size, application not DPI-aware | passed |
| From one screen to another | passed on three screens |
| Different DPI (96 and 120) | passed on an earlier version only ¹ |
| One group per desktop, injected four-finger swipe | passed, three round trips |
| Restart of Explorer | **not verified** (see the incident) |
| Application run as administrator | **not tried**; only the refusal is programmed |

¹ At the end of the tests, Windows reported the three screens as 1920×1080 at 96 dpi, instead of one screen of 3440×1440 and another at 120 dpi. These settings were not touched; the screens may have gone to sleep.

| Application | State |
|---|---|
| Firefox | tabs, maximize, minimize: good. F11 not verified |
| VS Code | good, F11 included; maximized, it becomes a normal window that fills the screen |
| RustyFiles | good |
| Calculator | good, a little slow to move back |
| Discord, Notepad, classic Explorer, Spotify | **not tried** |

Discord and Notepad were avoided so as not to touch the owner's account or open documents.

**Windows that disappeared during the tests**: one Calculator window and two RustyFiles windows, all opened for the tests, closed. The cause was not found, so **the prototype cannot be ruled out**. *(Correction of 26 December: this report said that one disappearance had happened without a running prototype. That was wrong: tests had started it in that interval.)* No disappearance happened during the last complete series.

## Known limits

1. The bar does not slide with the animation when changing desktop: it disappears, then reappears.
2. Groups are not saved from one session to the next.
3. Alt+Tab and the taskbar still show each window. Alt+Tab with the keyboard was not tried with a group.
4. An administrator application cannot join a group.
5. If the active application crashes, the keyboard may go to a window other than the neighbouring tab.
6. Win+D, Windows Snap and the dark theme were not verified.
7. The bar takes 36 px above each group, on top of the title bar of the application.

## Roadmap at that time

Each step must be useful alone and make the next one desirable. The current roadmap is in [ROADMAP.md](../../ROADMAP.md).

| Step | Content | Continue if… |
|---|---|---|
| 0. Trial | this prototype and WindowTabs, one evening each | tabs are used without thinking about them |
| 1. Daily use | saved groups, Snap, Win+D, mixed DPI, administrator application, real failures | one week without having to quit it |
| 2. Groups | drag between groups, merge, split, simple rules | at least two groups stay open |
| 3. Spaces | one group per native desktop, names, sending and returning | better than WindowTabs with Win+Ctrl+arrows |
| 4. Overview | DWM thumbnails of spaces, groups and tabs | it replaces Win+Tab |
| 5. Options | full screen in its own space, VM as a space, spaces per screen, cropped thumbnails | on demand |

VMs stay in step 5: a VM window is first of all a window like any other.

**Stop the project if** WindowTabs is satisfying, if the 36 px still bother after a week, or if WindowTabs delivers the integration requested in its issue 249.

## To be checked by the owner

A second virtual desktop, empty and unnamed, exists on the PC. Whether one of the first tests created it could not be established, so it was not removed. `Win+Tab` can close it.
