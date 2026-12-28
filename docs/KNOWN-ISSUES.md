# Known issues of 0.6.1-alpha.1

An alpha: tried on **one computer** (Windows 11 build 26300, two screens at 120 and 96 dpi), used by few people. Keep the [way out](RECOVERY.md) in mind, and save your work as usual.

## What may go wrong

| | |
|---|---|
| Unsigned program | the installer and TabSpace itself: SmartScreen may warn at the first start, and Smart App Control may refuse them. There is no certificate |
| Applications run as administrator | Windows does not let TabSpace move them: they are left out |
| Installer | tried on machines of GitHub (Windows Server 2025, one screen) with test windows, not yet by a person on Windows 11 |
| Windows 10, ARM, other builds of Windows 11 | not tried |
| Real restart of Windows with groups to form again | not tried |
| An update of Windows | moving a group to another Space relies on undocumented parts of Windows. If they change, this stops, and the tabs go on |
| TabSpace and its guardian ended at the same instant | windows can stay out of the screen until `restore-windows.cmd` or the next start |
| Right after the Start menu opens | a click on a tab less than a tenth of a second later may go to the menu |
| `Win+→` right after `Win+←` on a group | the group sometimes stays on the left. Seen in tests, cause not known. Press it again |
| Opening an application in a group from `+` | seen to fail once in tests, cause not known. The window opens, outside the group |
| Bar late by 0.2 s | seen once, not since, cause not known |
| Split view with four panes, resized fast | the background shows for a moment near the separators, and applications slow to draw show empty areas |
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

## Languages

English, and nine translations: French, Simplified and Traditional Chinese, Japanese, German, Spanish, Brazilian Portuguese, Korean and Dutch. Programs checked them, and they were looked at on one computer, but **no native speaker
has read them yet**. [Corrections are welcome](../TRANSLATING.md). The names of the keys stay in English. Languages written from right to left would not be mirrored.

## More

[Compatibility, application by application](COMPATIBILITY.md) · [Status and priorities](STATUS.md) · [Measurements](BENCHMARKS.md)
