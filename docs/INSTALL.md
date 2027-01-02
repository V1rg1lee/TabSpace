# Install, update, remove

Two editions, with the same two programs inside. Windows 11, 64 bits, without administrator rights in both cases.

| | Installer | Portable |
|---|---|---|
| File | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| For | most people | a USB stick, a try, a computer where nothing may be installed |
| Goes in | `%LocalAppData%\Programs\TabSpace`, or a folder you choose | the folder where you extract it |
| Shortcuts, start with Windows | asked during the installation | the start with Windows is in **Settings** > **General** of TabSpace |
| Settings | in the folder `state` beside the program | the same |
| Update | run the next installer | replace the files, keep `state` |
| Remove | **Settings > Apps > Installed apps** | delete the folder |

Neither is signed: Windows may warn about an unknown publisher. [What to do](QUICKSTART.md#2-start). Never turn a protection of Windows off for it.

## The installer

It first asks for its own language. The language of TabSpace is chosen on a later page.

It asks for a folder, then for a starting point:

- **Standard**: tabs, split view, Mission Control and shortcuts. `Alt+Tab` and the taskbar stay as Windows makes them.
- **Enhanced**: the same, and `Alt+Tab` shows your groups, with one button for each group in the taskbar.

![The page of the installer where the starting point is chosen](images/installer.png)

The next page has each option by itself: shortcuts, start with Windows, `Alt+Tab`, taskbar, and the experimental [Spaces of the screens](SCREEN-SPACES.md), off in both. All of them can be
changed later in the **Settings** of TabSpace. A [Space for full screens](SCREEN-SPACES.md) is not asked here: it needs a list of applications, which you choose in TabSpace.

It adds no service, no driver and nothing for the other users of the computer, and needs no restart.

## Update

Run the installer of the new version. It keeps the folder, the settings, the groups, the workspaces, the language and the options, and asks nothing about them again. Only the language of
the installer itself is asked each time.

If TabSpace runs, it puts every window back and quits first, as with `Ctrl+Alt+Shift+Q`. The installer checks that it did. If it does not, **nothing is changed**, and TabSpace is never closed by
force. Your groups are formed again at the next start.

## Remove

**Settings > Apps > Installed apps > TabSpace > Uninstall.** TabSpace puts every window back and quits. If a window may still be out of sight, the removal stops there and keeps what can bring it
back: see [Recovery](RECOVERY.md).

Your settings, groups and workspaces stay, unless you ask to delete them: an installation in the same folder finds them again. A file that TabSpace did not write is never deleted.

## Both on one computer

Only one TabSpace runs at a time, whatever its edition. Starting the second one opens, in the first, the list of the windows to gather.

The installer leaves a portable copy where it is, with its settings, and refuses to install over it. To take these settings with you: quit TabSpace, then copy the **folder `state`** of the portable copy
into the folder of the installed one. Turn **Start with Windows** on in the copy that you keep: Windows holds one entry for both.

## Without questions

| Option of the installer | |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | installs without a window. Code 0 means done; another one, that nothing was changed |
| `/DIR="C:\My folder"` | where |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | exactly these options, for a first installation |
| `/LANG=en` | language |
| `/LOG="file"` | says what was done. It holds paths of your computer |

The uninstaller, `unins000.exe` in the folder of TabSpace, takes the first and the last one too, and `/REMOVESETTINGS=yes`.
