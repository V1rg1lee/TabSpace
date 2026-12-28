# Quick start

Five minutes to gather windows, and to know how to get out of it.

## Start

1. Extract the whole archive in a folder of your own, such as `Documents\TabSpace`. Not in `Program Files`: TabSpace writes its settings beside itself.
2. Start `tabspace.exe`. Windows may warn about an unknown publisher, since the program is not signed: **More info**, then **Run anyway**, if the
   [fingerprint](#check-the-file) is right.
3. An icon appears near the clock. Windows may hide it under the arrow `^`.

Nothing else is needed: no installation, no administrator rights, no account. You need Windows 11, 64 bits.

## Know the way out first

| To | Do |
|---|---|
| Put everything back and quit | **`Ctrl+Alt+Shift+Q`**, or icon > **Restore everything and quit** |
| The same when nothing answers | double-click `restore-windows.cmd` |

Your applications stay open in both cases. More: [Recovery](RECOVERY.md).

## Gather windows

1. Press `Ctrl+Alt+G`, or click the icon.
2. Choose two or three windows with the arrows and Space, then press Enter.
3. A bar with one tab for each window appears above them. Click a tab, or press `Ctrl+Alt+→` and `Ctrl+Alt+←`.

Then try:

- drag a tab away from the bar: its window is separate again;
- drop a window on the bar, by its title: it joins the group;
- hold a tab near a side of its own window: two tabs visible at once, the [split view](LAYOUTS.md).

## Find your way

| Keys | |
|---|---|
| `Ctrl+Alt+P` | command palette: type what you want to do |
| `Ctrl+Alt+M` | Mission Control: every Space, group and window |
| `Ctrl+Alt+S` | switcher: groups and windows, the last used first |

Every shortcut can be changed: icon > **Keyboard shortcuts…**. The language too: icon > **Language…**.

## Words

A **Space** is a place on your screens: a virtual desktop of Windows. A **group** is a set of windows under one bar, and a **tab** is one of them. A **workspace** is
something else: a list of applications and places that you save under a name, to open it again another day.

## Leave it

Turn off **Start with Windows** in the menu if you turned it on, quit, then delete the folder. Nothing remains in Windows.

## Check the file

```powershell
Get-FileHash .\TabSpace-*.zip
```

The result must be the one published with the archive.

Next: [User guide](USER_GUIDE.md) · [Known issues](KNOWN-ISSUES.md)
