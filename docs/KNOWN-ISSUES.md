# Known issues of 0.6.1-alpha.5

An alpha: tried on **one computer** (Windows 11 build 26300, two screens at 120 and 96 dpi), used by few people. Keep the [way out](RECOVERY.md) in mind, and save your work as usual.

## What may go wrong

| | |
|---|---|
| Unsigned program | the installer and TabSpace itself: SmartScreen may warn at the first start, and Smart App Control may refuse them. There is no certificate |
| Installer | tried by tests on machines of GitHub (Windows Server 2025, one screen), and by hand on Windows 11 by one person |
| Windows 10, ARM, other builds of Windows 11 | not tried |
| Several screens | 120 and 96 dpi only. What came with 0.6.1-alpha.4 and alpha.5 was tried on one screen |
| Real restart of Windows with groups to form again | seen to work once: the applications were opened after the restart, and their group came back. Not repeated. The start of TabSpace with Windows was not tried |
| Minimizing a group | works in daily use on one computer. The last correction is likely, not certain |
| An update of Windows | moving a group to another Space relies on undocumented parts of Windows. If they change, this stops, and the tabs go on |
| TabSpace and its guardian ended at the same instant | windows can stay out of the screen until `restore-windows.cmd` or the next start |
| Right after the Start menu opens | a click on a tab less than a tenth of a second later may go to the menu |
| Single shadow (on at first), tabs of their own size | tried with test windows, on one screen only. The tabs that are not shown wait outside the screens: if the taskbar or the application itself closes one there, the application may open out of sight the next time. Close it from the bar instead |
| TabSpace crashes while the Spaces of the screens are on | the test passed only 2 times of 5, cause not known, and was not tried again since: it needs two screens. If a window stays out of sight, follow [Recovery](RECOVERY.md) |
| Opening an application in a group from `+` | seen to fail once in tests, cause not known. The window opens, outside the group |
| Bar late by 0.2 s | seen once, not since, cause not known |
| Split view with four panes or more, resized fast | the background shows for a moment near the separators (13 % of the frames with four panes, 32 % with eight), and applications slow to draw show empty areas |
| Files released on the tab of a folder | tried with the File Explorer of one computer only. If it finds no folder, nothing happens and the files stay where they are |
| Panes inside panes, stacks, conditions of the rules, gestures of several movements | tried with test windows, on one screen only |
| A game in full screen | left alone. Games with protection against cheating: not tried |
| A browser in full screen, with a Space of its own | not tried with Chrome, Edge or Firefox. A video in VS Code was |
| Narrator and other screen readers | the bar is read as one text; Mission Control reads the selected element only |

## Off at first

These features change what Windows does, or are less tried. They are off until you turn them on, and [each has its way back](RECOVERY.md#what-gives-everything-back-to-windows).

- **Spaces of the screens** and **Spaces of full screens**: experimental. TabSpace emulates them, by moving windows out of the screens: Windows has no such thing. The taskbar and the
  Alt+Tab of Windows still show every window. A screen really unplugged was not tried, only simulated.
- **Virtual machines**: recognized by the name of their program. **No real VirtualBox, VMware, Hyper-V or remote session was tried.**
- **Alt+Tab** opened by TabSpace, **one button for each group** in the taskbar.
- Corners, edges, gestures, automatic rules, start with Windows.
- **Each tab keeps its own size.**

## On at first, though little tried

- **Snap layouts on maximize hover**: those of Windows 11 are experimental. Those of TabSpace can be chosen in **Settings** > **Appearance**.
- **Keep a single shadow around a group**, **Release files on the tab of a folder**: **Settings** > **Groups**.

## Limits by design

- **Applications run as administrator**: Windows does not let TabSpace move them: they are left out.
- The Snap assistant of Windows offers the other tabs of the group.
- A workspace cannot tell two windows of one browser apart. It says so before it acts.

## Languages

English, and twenty translations. Programs checked them, and they were looked at on one computer, but **no native speaker has read them yet**. [Corrections are welcome](../TRANSLATING.md).
The names of the keys stay in English. In Arabic, the interface goes from right to left; this was tried with test windows only, without an Arabic keyboard.

## More

[Compatibility, application by application](COMPATIBILITY.md) · [Status and priorities](STATUS.md) · [Measurements](BENCHMARKS.md)
