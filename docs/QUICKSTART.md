# Quick start

Ten minutes, from the download to your first group. No knowledge of programming is needed.

## What you need

- **Windows 11, 64 bits**, on an Intel or AMD processor. Windows 10 and ARM were not tried.
- Nothing else: no administrator rights, no Visual C++ package, no account.

TabSpace is an **alpha, tried on one computer**. Save your work before the first try, and read the [known issues](KNOWN-ISSUES.md).

## 1. Download

<!-- before the release -->
> **Not published yet.** The first version will be on the page below. Until then, TabSpace can only be [built from its source](../README.md#get-it).
<!-- end -->

1. Open the [releases](https://github.com/V1rg1lee/TabSpace/releases). The project publishes its files nowhere else. Take `SHA256SUMS.txt` and one of these, with the same programs inside:
   - `TabSpace-<version>-win-x64-setup.exe`, the **installer**, for most people;
   - `TabSpace-<version>-win-x64-portable.zip`, the **portable** edition, which installs nothing. [Which one?](INSTALL.md)
2. **Check the file.** In its folder, right-click an empty place > **Open in Terminal**, then:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   The result must be the one of `SHA256SUMS.txt`, capital letters aside. If it is not, delete the file.
3. Portable edition only: right-click the archive > **Extract All…**, in a folder of your own such as `Documents\TabSpace`. Not in `Program Files`: TabSpace writes its settings beside itself.

## 2. Start

- **Installer**: double-click it, and follow the pages. Keep **Standard** if you hesitate: everything can be changed later.
- **Portable**: double-click `tabspace.exe` in the folder you extracted.

An icon appears near the clock, sometimes behind the arrow `^`. Drag it out of there to keep it in sight.

**Windows may warn about an unknown publisher**, since the program is not signed. If the check above was right, choose **More info**, then **Run anyway**. If your computer refuses
without a choice (Smart App Control, or a rule of your company), TabSpace cannot run there. Do not turn a protection of Windows off for it.

## 3. Know the way out

| To | Do |
|---|---|
| Put every window back and quit | **`Ctrl+Alt+Shift+Q`**, or icon > **Restore everything and quit** |
| The same when nothing answers | Start menu > **Put my windows back (TabSpace)**, or `restore-windows.cmd` beside `tabspace.exe` |

Your applications stay open in both cases. More: [Recovery](RECOVERY.md).

## 4. Make a group

1. Open two or three windows, for example a browser, a folder and a text.
2. Press **`Ctrl+Alt+G`**. Choose them with the arrows and Space, then press Enter.
3. A bar appears above them, with one tab for each. Click a tab, or press `Ctrl+Alt+→` and `Ctrl+Alt+←`.

Move the group by its bar: all its windows go together. Then:

| To | Do |
|---|---|
| Add a window | drop it on the bar, by its title |
| Take one out | drag its tab away from the bar |
| See two at once | drag a tab over its window, near a side, wait until the place turns blue, and release: the [split view](LAYOUTS.md) |
| See more | right-click a tab |

![A terminal dropped on the bar of a group: a card says where it will go](images/real-tabs.png)

## 5. See everything

Press **`Ctrl+Alt+M`** for Mission Control: your Spaces at the top, their groups and windows below. Click one to go there, drag it to another Space, type to search, `Escape` to close.

| Keys | |
|---|---|
| `Ctrl+Alt+P` | command palette: type what you want to do |
| `Ctrl+Alt+S` | switcher: groups and windows, the last used first |

Every shortcut can be changed: icon > **Keyboard shortcuts…**. The language: icon > **Language…**.

## Off until you want them

`Alt+Tab` by group, one taskbar button for each group, corners, edges and gestures, automatic rules, a set of Spaces for each screen, a Space for full screens, start with Windows.
They are in the menu of the icon. [What each one does, and its limits](KNOWN-ISSUES.md#off-at-first)

## Remove it

- **Installed**: Windows **Settings > Apps > Installed apps > TabSpace > Uninstall**. It asks whether to delete your settings too.
- **Portable**: turn off **Start with Windows** in the menu if you turned it on, quit with `Ctrl+Alt+Shift+Q`, then delete the folder. Your settings and workspaces are in it, in `state`: keep a copy if
  you may come back.

[More](INSTALL.md#remove)

## Something is wrong

Read [Recovery](RECOVERY.md) for windows out of sight, then [report it](https://github.com/V1rg1lee/TabSpace/issues/new/choose): what you did last, the version (in the name of the
file), and what you saw. No personal screenshot, no title of a document.

Next: [User guide](USER_GUIDE.md)
