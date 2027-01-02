# Status on 2 January 2027, version 0.6.1-alpha.5

## In short

TabSpace can be **tried daily**, keeping the P1 items below in mind. What is corrected, what is only probably corrected and what is not: [where each defect stands](#where-each-defect-stands). Guides: [Virtual machines](VIRTUAL-MACHINES.md),
[Split view](LAYOUTS.md), [Switcher, Alt+Tab, taskbar](INTEGRATION.md), [Commands](COMMANDS.md), [Command line](CLI.md), [Inputs](INPUTS.md). What is missing before a version for everyone:
[Readiness](READINESS.md#before-a-version-for-everyone).

Three kinds of proof are kept apart on this page: a **scenario** on test windows, which can be run again; a **trial by hand**, seen once by one person; and **nothing**, written "not verified".

**0.6.1-alpha.5, [published](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5) on 2 January 2027**: [security and performance](#security-memory-and-performance-061-alpha5), and the [advanced features](#advanced-features-061-alpha5): stacks, panes inside panes, conditions of the rules, longer gestures, files released on the tab of a folder.
The executables of the release (`tabspace.exe`, SHA-256 `cb6eaff780cfa265a32ae7a7b0aec36a659e61a2c3243f2810c2852dce7ab0c2`) passed 81 of 81 scenarios chosen for these changes: 56 in an ordinary folder, and 25 among 3,527 false libraries of Windows, of which TabSpace loaded none. The 419 unit and documentation tests passed.
**The whole series did not run on these executables.** It ran on a build of the same branch, before the last hardening pass (201 passed, none failed, 17 skipped for want of a second screen). `upgrade`, endurance, real applications and measures: not run again. The workflow *Installer* passed on the same source. The false library has its [advisory](https://github.com/V1rg1lee/TabSpace/security/advisories/GHSA-x2qr-qm8r-hh95).

**Seen by the owner in real use**, on one computer. Positive observations by hand, neither exhaustive nor repeated:

- After a real restart of Windows, opening the applications made TabSpace form their previous group again.
- Minimizing a group appears to work correctly in normal daily use.

They do not say that TabSpace starts with Windows by itself, nor that it opens applications: those are [other items](#items-to-handle-by-priority).

**0.6.1-alpha.4, 1 January 2027**: welcome and guided tour, each tab at its own size (off by default), menu of the group, all groups dissolved at once, order of new groups, tips, icons of Windows 10, and a [single shadow around a group](BENCHMARKS.md#shadow-of-a-group), **on by default**.
The whole series of 207 scenarios ran once, without a failure, on the optimized build of `17d6463` (`tabspace.exe`, SHA-256 `9b026786b698dbe301b515bc32f926686b5841cee823a9ec7ebaa87f683c4b41`) and one computer with one screen:
190 passed, `upgrade` included, and 17 were skipped for want of a second screen. The 363 unit tests passed. `tour` also passed in German, Russian, Arabic and Japanese, on the build before.
The executables of the release come from the same source with the new version number (`tabspace.exe`, SHA-256 `e5cb6db715f7698265da8203621cccd54c18da032d0827b9de4afbcaea86bb80`): **the whole series did not run again on them**, a sample did. 31 of 31 scenarios passed, in two runs: the bench had stopped the first one, because a window of Windows was in front of its own. `upgrade`, `keyboard` and `shortcut-manager` were not in the sample: the TabSpace of the owner was running.

- **Windows 10, several screens and real applications were not tried** with the single shadow, nor with tabs of their own size. Endurance and the other benchmarks did not run.
- Defects found by the series before, and what became of them:
- `display-change`: a defect of TabSpace, corrected. After a change of the screens, it placed a group while Windows was still moving its windows. The scenario now changes the screens at seven moments; it
  failed 3 times of 3 before the correction.
- `snap`, "left right": a defect of TabSpace, corrected. For `Win+←` then `Win+→`, Windows frees the window, then moves it. TabSpace could put the group back on the left between the two. The new
  `snap-between` makes this moment last; it failed before the correction.
- `workspace-manager`: the test windows started by TabSpace opened a terminal, which hid the manager. Corrected in the tests.
- `space-navigator`: the scenario named the new Space before TabSpace had written it down. Corrected in the tests.
- `space-saved`: **cause not established**. Its move of a window is now checked and tried again. It has not failed since.
- `local-crash`: **not solved**, and not run again since. It needs two screens, and the computer used has one.
- Others, in the tests only: a notification of Windows over the manager (`settings-window`, `custom-layout`, `theme-import`, `shortcut-workspace`), a trace left by another scenario (`split-space-crash`), the
  place of a tab that now waits outside the screens (`shuffle`, `rules`).
- `keyboard` and `shortcut-manager` fail while another TabSpace runs: it holds their keys. Both pass without it.
- A scenario that needs a second screen is now `SKIP` on a computer that has one, neither passed nor failed.

**0.6.1-alpha.3, 31 December 2026**, as written that day. The source of `9ca21b3` was compiled and tried by hand by the owner, on one computer, and went through the complete graphical series: `tabspace.exe`, SHA-256
`a100505cef66a2556fd729bedbc6a380ffac351720d355162d18440f09a8d647`. The published executables come from the same source with the new version number: **the graphical series did not run again on them**. Their SHA-256 are in `SHA256SUMS.txt` of the release.

- 190 of 195 scenarios passed at first. The five others passed when run alone afterwards.
- **Not solved at the time, cause not known** ([since](#where-each-defect-stands)), passes among all the runs: `display-change` 2 of 5, `local-crash` 2 of 5, `space-navigator` 4 of 5, `space-saved` 4 of 5. The owner accepts them for this alpha.
- `workspace-manager`: the bench first refused to click, because Windows Terminal was in the way, then it passed.
- `taskbar-others` and the tab movements that failed before now pass. So do `activation-geometry`, `background-resize`, `group-caption`, `settings-window`, `custom-layout`, `theme-import` and `split-grid`.
- The shrinking of a group when one of its windows is chosen (#38) has a scenario that passes. **Its reporter has not confirmed it yet.**
- [Measures](BENCHMARKS.md#appearance-and-windows-061-alpha3). The movement by the title bar of Windows could not be measured.

**0.6.1-alpha.2, 30 December 2026**, built from `1f0e447`: `tabspace.exe`, SHA-256 `85724209fc5287a36614be809a6def8b493e737e8f18ac680e9dddf338d61d52`; `tabspace-cli.exe`, SHA-256
`129cec8504708178850399ffc6b9969292326c398ee29659962bdc5249c531f3`. On these files: 314 unit tests of the same source passed, and 185 of the 187 scenarios.

- `taskbar-others` **failed**, each time. The files of 0.6.1-alpha.1 failed in the same way on the same day, though they passed before. Cause not found.
- `shell-panel` **did not finish**: a panel of Windows was in front of the test window, and the bench refuses to click there.
- `language-real` passed in Czech and **failed** in the ten other new languages, before the renaming: the test window was not in front. In French, 0.6.1-alpha.1 failed at the same place. On
  builds made just before, the Arabic interface was walked through up to the saved workspaces, and looked at.
- Endurance, real applications and benchmarks: **not run**. The installer passed on machines of GitHub.

**0.6.1-alpha.1, 28 December 2026, first public alpha, [published](https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1) as a pre-release.** Tag `v0.6.1-alpha.1`, on `f6d5a26`. Built from `0a87177`, whose source is the same. `tabspace.exe`, SHA-256
`f7cd77d6d94cfdbfbe1dd8c701bd2656e1e79568779ec4de807b60de7b350251`; `tabspace-cli.exe`, SHA-256
`bc44a0630641b7f0df020d22ddcd3582ae7557fe4bdffbb80b846e28ea191660`. The published files were downloaded again: same SHA-256 as the tested ones.

**The complete series did not run on these executables.** Three were tested, in this order:

- **A**, `78ba434b…`, from `49f0ac3`: the complete series. It found one defect, a page that showed the name of a text instead of the text.
- **B**, `04affb09…`, from `bc3c002`: A with this defect corrected. Chosen scenarios, real applications, measures.
- **Final**, `f7cd77d6…`: B with two corrections. A video in full screen in VS Code leaves its screen with its Space; long descriptions, Chinese fonts and line breaks are drawn right. The first
  one moves windows, so every scenario of recovery, of dragging and of the Spaces of the screens that had been chosen for B ran again.

[Raw results](results/0.6.1-alpha.1)

| Check | Executable | Result |
|---|---|---|
| Format, Clippy, 284 unit tests, translations in the strict mode of a release | source of the final one | passed |
| 69 chosen scenarios: every crash and recovery, dragging, the Spaces of the screens, full screens, languages, commands | **final** | **69 passed**, each at its only run |
| Nine real translations: every page, menu, palette, switcher, Mission Control (`language-real`) | the same source but for the weight of the Chinese titles, then **final** for French and Japanese | passed, and the pictures were looked at |
| The archive extracted in an empty folder, started, two windows grouped, given back, quit | **final** | passed, without the tools of development in the path. **Not tried on another computer** |
| The installer: installation, update with grouped windows, TabSpace that does not answer, crash of both processes, removal, portable copy beside, account without rights, every page in ten languages | the same source, **built on a machine of GitHub**, Windows Server 2025, one screen | passed |
| The delivered installer and the application, by hand on Windows 11 | **final** | done by the owner, who then approved the publication |
| The programs taken out of the installer made here | **final** | same SHA-256 |
| VS Code in full screen with a video, in the film of the README | the correction of the full screen, before that of the display | passed |
| Complete series, 188 scenarios, screens of 120 and 96 dpi | A only | **185 passed, 3 failed**: `local-page` (the defect, corrected), `local-machine` and `space-navigator`, see below |
| VS Code twice and the terminal of Git, with storage of their own | **final** | `local-endurance`, `endurance` and `space-apps` passed once: 196 actions, 6 forced stops, no window lost. The storage of the user was not written |
| The same, longer | B only | `endurance` 2 out of 2, `local-endurance` 2 out of 2, `space-apps` passed: 413 actions, 12 forced stops, no window lost. The storage of the user was not written |
| Measures against 0.6.0 | B only | [no difference seen, but 0.2 to 0.3 MB of memory](BENCHMARKS.md#languages-061-alpha1) |
| Virtual machine, screen unplugged | | **simulated only** |
| Chrome, Edge and Firefox in full screen with a Space of their own; `mission-real`, `workspace-real`, `upgrade` on B or the final one | | **not run** |

- `local-machine`: the scenario asked for the front without a click, which Windows refuses right after `local-full`. The executables of 0.6.0 fail in the same way. The scenario now
  clicks, as a user does.
- `space-navigator`: at its end, the scenario could not name the Space just made. Twice right again on the same executable, and on the two others since. Cause not established.

**Known intermittent failures, not declared solved**: `open-in` (seen once in 0.5.3). It passed here. Its cause is not established. The bar 199 ms late, seen once in 0.5.1, was not seen again.

0.6.0 is merged into `main` and tagged `v0.6.0` ([its results](results/0.6.0)): 186 scenarios out of 187 the first time, on the delivered executables. 0.6.0 has no release. 0.5.4 is tagged `v0.5.4` ([its results](results/0.5.4)): its complete series ran on the build before the
delivered one, which passed 13 scenarios chosen for the last correction.

## Advanced features (0.6.1-alpha.5)

Built on 1 January 2027. Everything below was tried with test windows on **one computer with one screen**. The owner used stacks, panes inside panes and rules by hand, without a remark on how they work.

| Part | State |
|---|---|
| Stacks: made, folded, named, colored, moved, pinned tabs, dissolved; next start, crash, workspace | verified (`stacks`, `stacks-back`) |
| Panes inside panes: made by a drop or a command, separators, smallest sizes; next start, crash | verified (`split-nested`, `split-nested-back`) |
| Conditions of the rules: late title, all or any, exception, stack, preview, applied on request, what the user moved stays | verified (`rules-conditions`) |
| Gestures of several movements; slanted, one too many, the beginning of another | verified with an injected mouse (`gestures`) |
| Files released on the tab of a folder: moved, copied, several, refused question, no folder, switched off | verified with real files, for test windows that stand for a folder (`folder-tabs`) |
| 1,500 files from a program that lets Windows copy in the background, as the Explorer does | verified: all arrive, and that program is free at once (`folder-many`). Before the correction, none arrived |
| The same between two windows of the **File Explorer** | tried with a temporary scenario, on a quick build: moved, copied, 39 files at once, two tabs in a window. Not in the series: a test may not open the Explorer, see [CLAUDE.md](../CLAUDE.md) |
| All together: a stack in a nested split view, to another Space and back, found by its name, from a workspace, and TabSpace killed with the stack in hand | verified (`stacks-split`, `together`) |
| Several screens of different densities, Narrator | **not verified** |
| Translations of the new texts | done in the 20 other languages. Not read by native speakers |

**Tests of this work**, optimized build `tabspace.exe`, SHA-256 `8de3555781d02416425d8e161c189d01e73059656635f4bbc41559ecbdfb0055`:

- The whole series of 217 scenarios ran once: 197 passed, 17 skipped for want of a second screen, **3 failed**.
- `switcher-groups`: a defect of the scenario, which clicked while a merged group was coming to the front. It now waits for it: 6 passes of 6 on the same executable. It failed with the version before too.
- `minimize-unannounced`: a defect of TabSpace, which was there before: 2 failures of 8 with this build, 1 of 14 with the version before. Corrected since, see below.
- `shortcut-manager`: failed once in the series, then passed 7 times of 7. **Cause not established.**
- `together` found a defect of the workspaces, corrected before this build: a crash within five seconds of a restoration brought back the split view from before.
- VS Code twice and the terminal of Git, with storage of their own: `endurance` passed twice (205 actions, 6 forced stops, no window lost), `space-apps` once. They do not use stacks, nested panes, conditions or
  files released on a tab: **these were not tried with real applications.**
- The 406 unit and documentation tests passed. Measures: [benchmarks](BENCHMARKS.md#up-to-eight-panes-061-alpha5).

**After the first trial by the owner**, optimized build `tabspace.exe`, SHA-256 `6e252e3aa8047d204bb1d6c6d66601b55d16bd73579ccc300369f382fd2fe177`. Corrected: files released from the Explorer that
never arrived, the field for the name of a stack, a minimized application that came back, the gestures that were hard to find.

- **The whole series did not run again on this build.** A sample of 22 scenarios chosen for these changes: 22 passed. The 407 unit and documentation tests passed.
- `minimize-unannounced` passed 15 times of 15 on this build, `folder-many` 15 of 15. The first failed in 2 runs of 8 before: this makes the correction likely, not certain.
- Real applications and measures: not run again.

## Security, memory and performance (0.6.1-alpha.5)

2 January 2027. Read: every `unsafe` block, calls between programs, files, threads, the installer and the workflows of GitHub. The drawing and the pages of the interface were read in part only. Ordered by what could happen:

| Level | Found | State |
|---|---|---|
| High | A false library of Windows beside the portable program was loaded and ran with it: two at the start, five others later | corrected, `tests/planted.rs` failed before. The first correction only covered the start: 21 of 21 scenarios now pass among 3,527 false libraries, none loaded |
| Medium | A hook could be ended by the number of its thread, which Windows may have given to another program | corrected, unit tests |
| Medium | A call back of Windows while a file is carried over a folder tab ended TabSpace | corrected by reading. **Never reproduced**, so no test failed before |
| Medium | Settings and rules that cannot be read were erased by the next change; a power cut could leave an empty file | corrected, unit tests. A real power cut was not tried |
| Medium | One damaged byte hid the whole recovery journal | corrected, unit test |
| Low | Memory of a property read from a window was not freed; changes no longer followed after a full message queue; paths of programs longer than 520 characters not read | corrected by reading |
| Medium | A refused COM call released an object that did not exist, and ended the process. `platform/com::given` also trusted its caller without being marked `unsafe` | corrected, a unit test. The pointer is private, the contract is in the types |
| Low | A thing carried over the tab of a folder stayed held by its program if the helper stopped before it took it: a quick passage was enough | corrected, the unit test failed before. A few instructions remain where it may be kept, rather than released twice |
| Low | A gesture waited for the disk: 5.5 ms most often, 9.4 at most, out of 200 writes | corrected (`app/scribe`): 0.3 ms, 0.5 at most. The recovery journal is still written first |
| Low | A library asked for by its full path, such as an extension of the shell, is loaded as before | by design |

No critical defect was found. That is what this reading found, not a proof that none is left. TabSpace does not use the network. A program of another user gets no answer to what `tabspace-cli` asks: written so,
not tried with a second account. Programs of the same user are trusted: [what this means](../SECURITY.md#what-tabspace-assumes).

**Last corrections**, optimized build `tabspace.exe`, SHA-256 `9973f6020fe9d422…`: 21 of 21 targeted scenarios passed, and the 419 unit tests. The whole series did not run again: what follows is of the build before.

**Tests**, optimized build `tabspace.exe`, SHA-256 `92139eae90b7ceae4bd9ff1351930c39aaf5fb064ac2f5c6610ae10beb0c519b`, with one screen:

- The whole series of 218 scenarios ran once on this file: 201 passed, 0 failed, 17 skipped for want of a second screen. These 17 were **not run** on this build.
- 414 unit, integration and documentation tests passed.
- VS Code twice and the terminal of Git, with storage of their own: `endurance` passed twice (204 actions, 6 forced stops, no window lost), `space-apps` once. `local-endurance` was skipped for want of a second screen.
- Firefox and a playing video: **not tried**. A test may not open them, see the rules of the tests.
- Measures, before and after: [benchmarks](BENCHMARKS.md#security-and-performance-work-061-alpha5).

## Spaces of the screens (0.6.0)

[Guide](SCREEN-SPACES.md), [compatibility](COMPATIBILITY.md#spaces-of-the-screens-060), [study and decision](research/independent-spaces.md).

| Part | State |
|---|---|
| Each screen changes alone, or together with the others on request | done, verified on two screens |
| Groups of every kind, windows alone, dialogs, minimized or frozen windows | done, verified |
| Mission Control, switcher, workspaces, commands, `tabspace-cli` | done, verified |
| Screens recognized, gone and back | done, verified by simulation |
| Full screens with their own Space | done, off by default, verified with test windows and with a video in VS Code. Browsers: not verified |
| Virtual machines and remote sessions | recognized, their release keys shown, full screen as above: **simulated only**. [What remains](VIRTUAL-MACHINES.md#to-be-tried-with-a-real-one) |
| A swipe of the touchpad for these Spaces | [explained](GESTURES.md), **not verified**: global setting |
| Animation of a change; taskbar without the windows of the other Spaces | not done, [why](../ROADMAP.md) |

## Split view (0.5.4)

[Guide](LAYOUTS.md), [compatibility](COMPATIBILITY.md#split-view-054). This table is about two to four panes in one row or column. Panes inside panes came later and were tried less:
[Advanced features](#advanced-features-061-alpha5).

| Part | State |
|---|---|
| Two to four tabs, side by side or one above the other; separators; minimum sizes; Escape | done, verified (`split`, `split-separator`, `split-sizes`, `split-commands`) |
| The group moves, resizes, snaps, maximizes, minimizes | done, verified (`split-move`, `split-states`) |
| Pane closed, detached, frozen; merge, dissolution, pinned tab | done, verified (`split-changes`, `split-frozen`, `split-merge`) |
| Dialog boxes, Start menu | done, verified (`split-dialog`) |
| A tab held near a side of its group | done, verified (`split-drop`) |
| Next start, workspaces, Spaces | done, verified (`split-remembered`, `split-workspace`, `split-spaces`) |
| Mission Control, switcher, commands, `tabspace-cli` | done, verified (`split-seen`) |
| TabSpace killed in eight situations, and during a change of Space | verified (`split-crash`, `split-space-crash`) |
| 2 × 2 grid | done in 0.6.1-alpha.3, verified (`split-grid`) |
| Panes inside panes, up to eight | done in 0.6.1-alpha.5, verified with test windows on one screen, see [Advanced features](#advanced-features-061-alpha5) |
| Layouts saved by name | not done, [why](LAYOUTS.md#not-done) |

## Integration with Windows (0.5.3)

| Part | State |
|---|---|
| Switcher of groups and windows, order of the last use | done, verified (`switcher`, `switcher-*`) |
| Alt+Tab opens it | done, off by default, verified with injected keys (`alt-tab`, `alt-tab-left`, `alt-tab-crash`). Real games, remote desktops, virtual machines, programs run as administrator, a locked computer: **not verified** |
| One button in the taskbar for a group | done, off by default. The grouping is the one of Windows, asked for by documented properties. Verified on the main taskbar (`taskbar-*`, and the real buttons read once). A click by hand, a second taskbar, the RustyFiles dock: **not verified** |
| What was written on the windows comes back | verified: normal exit, option turned off, guardian, both processes killed then the next start or `restore`, number given to another window, application that does not answer, refusals (simulated) |
| Icons of the groups | done, verified (`group-icon`) |
| Snap of a whole group: half a screen, layouts, zones of your own | done in 0.6.1-alpha.3, verified (`snap`, `snap-bar`, `snap-between`, `custom-layout`). The picker of Windows 11 is experimental, and on at first. The assistant of Windows still offers the other tabs |
| A size for each tab | done in 0.6.1-alpha.4, off at first, verified on one screen (`own-sizes`, `own-sizes-ends`). Not used in split view, maximized or snapped: [why](LAYOUTS.md#a-size-for-each-tab) |

Not possible with this grouping, and said in the [guide](INTEGRATION.md): a click that minimizes the group, pinned tabs protected from "Close all windows" of the taskbar.

## Commands and inputs (0.5.2)

| Part | State |
|---|---|
| One registry for every way to start a command | done, verified (`keyboard`, `refusals`, `palette`, `command-line`, menus by the other series) |
| Command palette, search, last and pinned commands | done, verified (`palette`, `palette-spaces`, `palette-lasting`) |
| `tabspace-cli` | done, verified (`command-line`) |
| Page of the shortcuts; shortcuts of a workspace, a Space, a group | done, verified (`shortcut-manager`, `shortcut-targets`, `shortcut-workspace`) |
| Corners, wheel on an edge, gestures | done, off by default, verified with an injected mouse (`corners`, `edges`, `gestures`, `inputs-manager`). By hand, a real game, a locked computer: **not verified** |
| Applications left alone | done, verified (`left-alone`) |
| Gestures of several movements | done in 0.6.1-alpha.5, see [Advanced features](#advanced-features-061-alpha5) |
| Drawn gestures, gestures with the right button | put off, see the [roadmap](../ROADMAP.md) |

## Tabs (0.5.1)

| Part | State |
|---|---|
| Pinned tabs, several tabs at once, names, colors, sorting, going back | done, verified (`pinned`, `choose`, `carry`, `tab-names`, `recent`, `sort`) |
| Several windows closed, always by an ordinary request | done, verified (`close-many`) |
| Bar on the four sides, as icons, hidden | done, verified (`sides`, `hide`) |
| Always on top, given back after a crash | done, verified (`on-top`) |
| Application opened in the group, from `+` | done, verified with test programs (`open-in`) |
| File carried over a tab, which comes to the front | done, verified with a test program (`file-drag`). From the real Explorer, only a release on the tab of a folder was tried, see [Advanced features](#advanced-features-061-alpha5) |
| Same things in Mission Control | done, verified (`mission-choose`) |
| Start with Windows, off until asked for | registry verified (`startup`); TabSpace really started by Windows: **not verified** |
| Stacks of tabs | done in 0.6.1-alpha.5, see [Advanced features](#advanced-features-061-alpha5) |

## Workspaces and rules (0.5.0)

- **Verified with test windows**: save, restore on one or several Spaces, missing applications (slow, silent, with a first window that does not stay), cancel, undo,
  stop in the middle, altered screens, hostile imports, rules and their limits, the window that manages them, with the mouse and the keyboard.
- **Verified with real applications**: Firefox, VS Code and Calculator, saved and put back, 0.4 and 0.8 s for the three. The same three dragged in
  Mission Control: joined, one tab sent to another Space, the group sent there and back (`mission-real-drag`).
- **Not verified**: the start of real applications, rules in daily use (the owner only tried them by hand), Explorer windows, a real change of screens.
- Two windows of one browser cannot be told apart by a workspace: it does not read titles to recognize a window. The preview says when there is a doubt. Only a
  [condition of a rule](WORKSPACES.md#automatic-rules) reads titles, if you write one.
- The order of the Spaces is not changed from Mission Control: the undocumented call was not tried on the desktops of the user.
- Full-screen Spaces: looked at again and put off, see [the study](research/fullscreen-spaces.md).

## Mission Control (0.4.0)

| Part | State |
|---|---|
| Spaces, groups, tabs and other windows on one screen, live previews | done, verified on screen (`thumbnails`, `mission-pictures`) |
| Keyboard, mouse, going to a tab of another Space | done, verified (`mission-navigate`) |
| Search in every Space | done, verified (`mission-search`) |
| Group, tab or window dragged to a Space, a new Space, a group or a window | done, verified; comes back if Windows refuses, does not answer, or if TabSpace is killed (`mission-drag-group`, `mission-drag-tab`, `mission-failures`) |
| Create, rename, remove an empty Space | done, verified, only on desktops made by the test |
| Windows and Spaces that change while it is open | done, verified (`mission-changes`) |
| Two screens, screen of the pointer or of the active window | done, verified (`mission-screens`); a screen really unplugged: **not verified** |
| Opened and closed 40 times | no leak seen (`mission-lasting`) |
| Real applications | previews of Firefox, VS Code, RustyFiles and Calculator verified: here, on another Space, minimized (`mission-real`). Dragging them there: **not verified**, `space-apps` covers their moves by command |
| Three fingers up | possible with the settings of Windows, **not verified** ([guide](GESTURES.md)) |
| Merge two groups, change the order of tabs | done in 0.5.0, verified (`mission-arrange`) |
| Change the order of the Spaces | not done, [why](../ROADMAP.md#smaller-things-without-a-date) |
| Narrator | says the selected element only; **not verified** by ear |

**Correction.** In 0.3.0 this page said that Windows sometimes does not announce that another application took the front back,
so that the bar stayed behind it. That was wrong: Windows announces the new order (`EVENT_OBJECT_REORDER`), and TabSpace did not
listen to it. It does now (`stacking`, `stacking-silent`).

**Where tests run matters.** Started from an application installed as a package (MSIX), such as a terminal inside an editor or an
assistant, a program sees a private copy of a part of the registry. Changes of desktops are then never announced to it. The same
scenario passes from an ordinary terminal. Run the tests, and TabSpace, from an ordinary terminal.

## Spaces (0.3.0)

| Part | State |
|---|---|
| Groups on several desktops, native switch, bar of the current desktop only | done, verified (`desktops`, `gesture`) |
| Move a group to a Space, new or not, and back | done, verified; comes back entirely if it fails, if TabSpace is killed or quits in the middle (`space-move`, `space-failure`, `crash-desktops`) |
| Changes made outside TabSpace: window taken away, desktop removed, window on all desktops | done, verified (`space-taken`, `space-pinned`) |
| List of the Spaces, create, rename, switch | done, verified (`space-navigator`) |
| Remembered Spaces | done, verified after a restart of TabSpace; after a restart of Windows: simulated only (`space-saved`). The group [seen again](#in-short) after a real one says nothing about its Space |
| Tabs without the undocumented interfaces | verified: helper that crashes, hangs or dies (`helper`, `space-no-helper`) |
| Three fingers for tabs | shortcuts done and verified; the setting of Windows is yours to make, **not verified** here ([guide](GESTURES.md)) |
| Real applications moved between Spaces | verified: Firefox, VS Code, RustyFiles and Calculator in one group, three times there and back (`space-apps`); long daily use: **not verified** |
| Full-screen application in its own Space | studied and left for later, see [fullscreen-spaces.md](research/fullscreen-spaces.md) |
| Dragging a group by its bar to an edge | done, verified (`snap-bar`, `drag-edges`). Only the left, the right and the whole screen. Corners and layouts come from the maximize button, since 0.6.1-alpha.3 |

**During the tests, one of them renamed the only desktop of the owner of this PC**: the pointer, resting where the list
opened, changed the selection. The name was put back. The defect is fixed in the product (rule 17 of the architecture); the
bench now reads the field before typing, and gives every desktop its name back at the end.

## Tabs and groups (0.2.0)

| Part | State |
|---|---|
| Move a tab to another group, detach, new group, merge, name, full bar, preview, restore a dissolved group | done, one scenario each at least (`run-tests.ps1 tabs`) |
| Same with real applications | verified by command and a few drags (`shuffle` on Firefox and VS Code), 6 forced stops; long daily use: **not verified** |
| Application closed, or TabSpace killed, while a tab is carried or just after | verified: no window lost, all come back |
| Split view | since 0.5.4, see [above](#split-view-054) |
| Grouping by rules | since 0.5.0, see [above](#workspaces-and-rules-050) |
| Alt+Tab, taskbar | since 0.5.3, know the groups if you ask for it. The Task View shows every window |

## Movement of a group

**Trailing windows (0.1.1).** The inactive windows, which the active one covers entirely, leave the screen during the
drag and come back under it at the end.

**Busy applications (0.1.2).** Three problems reported with Firefox playing a video:

| Problem | Cause | State |
|---|---|---|
| The window trails far behind the mouse, then Firefox stops responding | dragging by the bar sent up to 250 requests per second; Firefox digests about 20 | **fixed**: one request at a time. From about 260 ms to 47-80 ms; Firefox alone takes 29-40 ms |
| Another window of the group shows and follows the mouse while the active one is frozen | at the release, the other windows were placed at the mouse, not where the frozen window was | **fixed** and tested with a frozen test window |
| Dark areas while stretching fast | Firefox draws late; its undrawn part is transparent. Same without TabSpace | **not fixable here**. The bar, which was late too, now follows better an ordinary window |

Details in [ARCHITECTURE.md](../ARCHITECTURE.md#moving-a-group), figures and rejected solutions in
[BENCHMARKS.md](BENCHMARKS.md#busy-applications-012).

**What remains**: by the bar, the window is still 10 to 50 ms later than when Firefox is dragged by its own title bar.
The bar and the window belong to two programs, so the bar is sometimes one frame late.

## Windows that disappeared: what is known

On 25 December, one Calculator window and two RustyFiles windows, opened for the tests, disappeared. **The cause is
not found. The problem is not declared solved.**

Established:

- The log of RustyFiles and those of Windows say nothing about these closings.
- Calculator disappeared between the forced stop of Explorer and the next test, its program still running. This is
  compatible with a window that died with Explorer, without proving it.
- The screens were disconnected at 23:05, probably by going to sleep. This explains the change of resolution seen
  that evening, not the disappearances.
- The prototype closed a window as soon as the close button of a tab was pressed, without a trace, and on a middle
  click started elsewhere. This is a **possible** cause, not demonstrated. Both defects are fixed and tested.

Each departure is now written in `state\diagnostic.log` with its reason and the origin of any request to close.

**Endurance with real applications**, opened for the test:

- 0.1.0, with Firefox, VS Code, RustyFiles and Calculator: 9 passes completed, 703 actions, 27 forced stops;
- 0.1.1, with Firefox, VS Code and Calculator: 4 passes out of 4, 241 actions, 12 forced stops;
- 0.1.2, with two Firefox windows, one playing a video, and VS Code: 4 passes out of 4, 305 actions, 12 forced stops.

No window lost. The disappearance was therefore not reproduced, which does not prove that it will not come back.

## Incomplete minimization

**Cause found.** A slow application carries out our requests late. TabSpace took their effect for an action of the user:
the group minimized and returned in a loop, or a window stayed on screen. Reproduced by the `minimize-storm` scenario
with a test window slow on purpose, then fixed.

**The case left open in 0.1.0 is very probably a defect of the test.** Over ten endurance passes of 0.1.0, one
minimization stayed incomplete. On a busier computer it happened in four passes out of six with 0.1.1, and in three out
of three with 0.1.0. Each time, the bench asked to minimize a window that was not back on screen yet: Windows ignores
such a request, and the group then finished coming back, as it should. A user cannot do that. The bench now waits until
the group is back, and fails if it does not come back.

**A close defect was found on the way and fixed**: TabSpace minimized again, for a moment, a window brought back about a
quarter of a second after a minimization, because Windows had not announced its return yet. It happened in 4 to 8
returns out of 24 in the `quick-return` scenario, in 0.1.0 too, and no longer happens. With real
applications, TabSpace now repeats 4 minimizations in four endurance passes, instead of 38. This very probably explains
one failure of the `minimize` scenario, seen once in about 130 runs just before the correction.

**Another cause, found by the endurance of 0.4.0 and fixed.** With applications opened a moment before, the group minimized
again right after its return, at every run. Between the click that minimizes and the announcement of Windows, TabSpace checked
the group and called the window back. The defect was in 0.3.0 too; the new hook of 0.4.0 made it frequent. The scenario
`minimize-unannounced` failed with both versions. It may also explain item 4 below, which is not proven.

**The same defect again in 0.6.1-alpha.5**, in 2 runs of 8, then corrected: `minimize-unannounced` passed 15 times of 15 on that build. Likely corrected, not certain. In daily use, the owner
sees minimization work. This is one person on one computer, and nobody counted.

## Languages (0.6.1-alpha.1)

Nine translations then, twenty since 0.6.1-alpha.2. The last rows say what was looked at in each.

| Behavior | State |
|---|---|
| Language chosen in the menu, applied at once, kept | done, verified (`language`) with an invented language |
| Incomplete, damaged, refused or missing file | done, verified: English, and TabSpace starts |
| Answers with `--json` | the same in every language, verified on a list and a refusal |
| Texts longer than English, other alphabets | ten pages and the palette looked at, nothing out of the window (`language-long`) |
| The first nine translations: French, Simplified and Traditional Chinese, Japanese, German, Spanish, Brazilian Portuguese, Korean, Dutch | complete, and nothing behind English. **On the screen**: every page, the menus, the palette, the switcher and Mission Control looked at for each (`language-real`), and the wizard of the installer. **The words**: compared with English, **not read by native speakers**. The messages of a recovery and of the command line were not looked at on a screen |
| The eleven of 0.6.1-alpha.2: Arabic, Czech, Hindi, Indonesian, Italian, Polish, Russian, Thai, Turkish, Ukrainian, Vietnamese | complete, and nothing behind English. Less looked at on the screen: [what failed then](#in-short). **Not read by native speakers** |
| Languages from right to left | mirrored for Arabic, looked at on test windows (`language-real`): bar, renaming, menus, palette, switcher, Mission Control, pages. An Arabic keyboard, a reader of Arabic and the installer on screen: **not verified** |

## Items to handle, by priority

**P1: to settle before daily use without reservation**

| # | Item | State |
|---|---|---|
| 1 | Unexplained disappearance of windows | instrumented, to be watched in real use |
| 2 | Real restart of Windows with remembered groups | **seen once** by the owner: the applications, opened by hand, were grouped again. Left: several restarts, several groups, groups on other Spaces or screens |
| 3 | Application run as administrator | refusal programmed, not tried |
| 4 | One incomplete minimization in ten passes | very probably a defect of the test, corrected. A close defect of TabSpace was corrected in alpha.5, [probably for good](#incomplete-minimization). Good in the daily use of the owner. Left: real use by others |
| 38 | Spaces of the screens with a real virtual machine, and with a screen really unplugged | simulated only |
| 40 | TabSpace killed while the Spaces of the screens are on (`local-crash`) | **not solved**: 2 passes of 5, cause not known. These Spaces are off at first |

**P2: annoying, workaround possible**

| # | Item | State |
|---|---|---|
| 5 | The Snap assistant offers the other tabs of the group | Escape closes it; no documented solution |
| 6 | Narrator reads the bar as one text, not each tab | UI Automation to be written |
| 7 | A desktop may stay orphan if Windows answers after the 2.5 s timeout | rare; to be closed in Win+Tab |
| 21 | A group leaves 0.2 to 0.8 s after the choice of a Space | time of the helper process and of slow applications; not hidden by an animation |
| 22 | Movement of a group on screen not measured for 0.3.0, 0.4.0, 0.5.2 and 0.5.3 | Windows refused the capture for 0.3.0; not done again since |
| 24 | An edge shared by two screens does not dock a group dragged by its bar | by design; Windows does it for a lone window |
| 8 | If the active application crashes, Windows chooses the window that gets the keyboard | intended: forcing it would separate picture and keyboard |
| 9 | F11 in Firefox | full screen by F11 not tried in a group |
| 10 | A dialog box owned by an inactive window stays in place while the group moves | as in 0.1.0; to be studied |
| 25 | Real applications **started by TabSpace**, from a workspace or from `+`, one of the Store included | verified with test programs only |
| 27 | Screens of different densities | tried on real screens of 120 and 96 dpi since 0.5.2: three defects found and fixed, the last one in 0.5.3. Other densities: not tried |
| 29 | A file carried from the real Explorer | released on the tab of a folder: tried with a temporary scenario, on one computer and a quick build. Over the tab of another application: test programs only |
| 39 | **TabSpace started by Windows** at the opening of a session | the setting in the registry is verified, a real start is not |
| 41 | An application closed by the taskbar or by itself while its tab waits outside the screens may open out of sight the next time | not corrected. Close it from the bar. More exposed since the single shadow, on at first |
| 11 | TabSpace **and** its guardian both killed by name during a drag: inactive windows stay off screen | the next start, or `restore`, brings them back. Ending TabSpace with its processes no longer does this |
| 17 | An inactive application already frozen when a drag starts cannot be moved away | it stays visible where it was, and joins the group when it responds |
| 18 | Stretching Firefox fast shows empty areas for a moment | comes from Firefox, same without TabSpace |
| 16 | Click on a tab less than 100 ms after the Start menu starts to open: the menu may take the click, or keep the keyboard | explained: Windows refuses the keyboard, or gives the click to the menu, during that animation. From 100 ms on, the click works, with a moving or a resting pointer (`shell-panel`, `shell-panel-still`) |
| 15 | Tab change slower on a very busy computer (about 40 to 55 ms instead of 13) | same in 0.1.0 |
| 19 | Merging hides the mark: the dragged group covers the bar it is dropped on | the card says after which tab it goes |
| 30 | If Windows drops the keyboard hook without a word, Alt+Tab is its own again until the option is turned off and on | never seen here; Windows gives no way to know it |
| 31 | "Close all windows" in the menu of the taskbar asks pinned tabs to close too | Windows does not ask TabSpace |
| 32 | A click on a tab without effect just after an application was started from `+` | seen once, not explained |
| 36 | The taskbar, Alt+Tab and the Task View of Windows list the windows of every Space of the screens | by design: these Spaces are not known to Windows. Choosing one goes there |
| 37 | A machine or an application in full screen over several screens: only the window in use gets a Space | not handled |
| 34 | A pane dragged by its title bar: the others follow one frame late, more often than in WindowTabs | drag the bar instead, everything moves in the same frame |
| 35 | A program that maximizes a visible tab without the keyboard, and gives it the keyboard in the same call: TabSpace puts the tab back | a click on its button works |
| 20 | The name of a dissolved group is forgotten when TabSpace stops | the restore command only covers the last one |

**P3: comfort**

| # | Item |
|---|---|
| 13 | The bar disappears then reappears during the animation between desktops |

## Where each defect stands

| Kind | Which |
|---|---|
| **Corrected**, a test failed before and passes now | `display-change`; `Win+←` then `Win+→` (item 33, `snap-between`); files released from the Explorer that never arrived (`folder-many`); split view from before, after a crash that follows a restoration (`together`); the false library (`tests/planted.rs`); most of the [security table](#security-memory-and-performance-061-alpha5) |
| **Probably corrected**, not certain | minimization (item 4): 15 passes of 15 after 2 failures of 8. Call back of Windows during a drag over a folder tab: corrected by reading, never reproduced |
| **Not solved** | windows that disappeared (item 1); `local-crash` (item 40); windows that open out of sight (item 41); a click without effect after `+` (item 32) |
| **Cause not established**, not seen lately | `space-saved`; `open-in`, failed once; `shortcut-manager`, failed once in the series of alpha.5; the bar late by 199 ms, once |
| **Defects of the tests**, not of TabSpace | `workspace-manager`, `space-navigator`, `switcher-groups`, `local-machine`, `shuffle`, `rules`; `keyboard` and `shortcut-manager` while another TabSpace holds the keys |
| **Not corrected, by choice or by a limit of Windows** | items 5, 8, 16, 24, 31 and 36 |

## Tests

Raw results in `docs/results/`, one folder per version.
