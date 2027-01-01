# Installs, updates and removes TabSpace for real, then looks at what is left. It writes in the profile of the user, ends
# TabSpace by force to imitate a crash, and creates an account: it runs only on a machine of GitHub, thrown away afterwards.
param(
    [Parameter(Mandatory)][string]$Setup,    # the installer
    [Parameter(Mandatory)][string]$Next,     # the same programs, under a later version
    [Parameter(Mandatory)][string]$Speaking, # the same, with an invented text for every planned language
    [Parameter(Mandatory)][string]$Programs, # tabspace.exe, tabspace-cli.exe and test-window.exe that were packed
    [Parameter(Mandatory)][string]$Out,      # logs and pictures
    [ValidateSet('files', 'wizard')][string]$Part = 'files'
)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Only on a machine of GitHub: this test would change your installation of TabSpace.' }
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text; using System.Text.RegularExpressions;
public static class Native {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr w);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr w, StringBuilder s, int n);
    delegate bool Each(IntPtr w, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr w, Each f, IntPtr p);
    static bool Fits(IntPtr w, string kind, string text) {
        var a = new StringBuilder(256); var b = new StringBuilder(256);
        GetClassNameW(w, a, 256); GetWindowTextW(w, b, 256);
        return IsWindowVisible(w) && Regex.IsMatch(a.ToString(), "^(" + kind + ")$") && Regex.IsMatch(b.ToString().Replace("&", ""), text);
    }
    public static IntPtr Top(string kind) { var r = IntPtr.Zero; EnumWindows((w, p) => { if (Fits(w, kind, "")) { r = w; return false; } return true; }, IntPtr.Zero); return r; }
    public static IntPtr Child(IntPtr top, string kind, string text) {
        var r = IntPtr.Zero;
        if (top != IntPtr.Zero) EnumChildWindows(top, (w, p) => { if (IsWindowEnabled(w) && Fits(w, kind, text)) { r = w; return false; } return true; }, IntPtr.Zero);
        return r;
    }
    [DllImport("ntdll.dll")] public static extern int NtSuspendProcess(IntPtr p);
    [DllImport("ntdll.dll")] public static extern int NtResumeProcess(IntPtr p);
}
'@
New-Item -ItemType Directory -Force $Out | Out-Null
$home1 = "$env:LOCALAPPDATA\Programs\TabSpace"
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$entries = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$menu = "$([Environment]::GetFolderPath('Programs'))\TabSpace"
$desktop = "$([Environment]::GetFolderPath('Desktop'))\TabSpace.lnk"
$script:failed = 0
$script:turn = 0

function Check([string]$what, $ok) {
    if ($ok) { "  ok      $what" } else { "  FAILED  $what"; $script:failed++ }
}
function Wait-For([scriptblock]$what, [int]$seconds = 15) {
    for ($i = 0; $i -lt $seconds * 5; $i++) { if (& $what) { return $true }; Start-Sleep -Milliseconds 200 }
    $false
}
function Invoke-Quietly([string]$exe, [string]$more) {
    $script:turn++
    $p = Start-Process $exe "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART `"/LOG=$Out\$('{0:00}' -f $script:turn).log`" $more" -PassThru
    if (-not $p.WaitForExit(90000)) { throw "$exe does not end" }
    $p.ExitCode
}
function Invoke-Uninstall([string]$more = '') {
    $code = Invoke-Quietly "$home1\unins000.exe" $more
    # The uninstaller continues as a copy of itself.
    [void](Wait-For { -not (Get-Process | Where-Object { $_.ProcessName -like '_unins*' -or $_.ProcessName -like 'unins*' }) })
    $code
}
function Get-Entry { @(Get-ChildItem $entries -ErrorAction SilentlyContinue | Where-Object { $_.GetValue('DisplayName') -eq 'TabSpace' }) }
function Get-Startup { (Get-ItemProperty $run -ErrorAction SilentlyContinue).TabSpace }
function Get-Running { @(Get-Process tabspace -ErrorAction SilentlyContinue) }
function Test-Programs([string]$folder) {
    -not ('tabspace.exe', 'tabspace-cli.exe' | Where-Object { (Get-FileHash "$folder\$_").Hash -ne (Get-FileHash "$Programs\$_").Hash })
}
$script:windows = @()
function Open-Windows {
    $script:windows = foreach ($i in 0, 1) {
        $info = New-Object Diagnostics.ProcessStartInfo "$Programs\test-window.exe", "Setup$i $(80 + 60 * $i) $(80 + 40 * $i) 500 350"
        $info.UseShellExecute = $false; $info.RedirectStandardOutput = $true; $info.RedirectStandardInput = $true; $info.CreateNoWindow = $true
        $p = [Diagnostics.Process]::Start($info)
        [pscustomobject]@{ P = $p; H = [IntPtr][long]$p.StandardOutput.ReadLine().Trim() }
    }
}
function Close-Windows { $script:windows | ForEach-Object { if (-not $_.P.HasExited) { $_.P.Kill() } } }
function Get-Places { $script:windows | ForEach-Object { $r = New-Object Native+Rect; [void][Native]::GetWindowRect($_.H, [ref]$r); "$($r.Left),$($r.Top),$($r.Right),$($r.Bottom)" } }
function Test-Back($before) { -not ($script:windows | Where-Object { $_.P.HasExited -or -not [Native]::IsWindowVisible($_.H) }) -and "$(Get-Places)" -eq "$before" }
# Starts a TabSpace and puts the two windows in a group. One of them then waits outside the screens.
function Start-Group([string]$folder) {
    Start-Process "$folder\tabspace.exe"
    [void](Wait-For { (Get-Running).Count -ge 2 })
    Start-Sleep 1
    & "$folder\tabspace.exe" group ([long]$script:windows[0].H) ([long]$script:windows[1].H) | Out-Null
    Wait-For { Test-Path "$folder\state\journal.txt" }
}
function Stop-ByForce { Get-Running | ForEach-Object { $_.Kill() }; [void](Wait-For { -not (Get-Running) }) }
function Save-Screen([string]$name) {
    $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $p = New-Object Drawing.Bitmap $b.Width, $b.Height
    $g = [Drawing.Graphics]::FromImage($p); $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $g.Dispose()
    $p.Save("$Out\$name.png"); $p.Dispose()
}

"== Nothing before"
if ((Get-Entry) -or (Get-Startup) -or (Test-Path $home1) -or (Get-Running)) { throw 'TabSpace is already on this machine.' }
$machine = (Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall').Count
$services = (Get-Service).Count

if ($Part -eq 'files') {
"== First installation, usual choices"
Check 'ends well' ((Invoke-Quietly $Setup) -eq 0)
Check 'in the folder of the user' (Test-Path "$home1\tabspace.exe")
Check 'the programs are those that were packed' (Test-Programs $home1)
Check 'recovery file and notices are there' ((Test-Path "$home1\restore-windows.cmd") -and (Test-Path "$home1\THIRD-PARTY-NOTICES.txt") -and (Test-Path "$home1\locales\en.lang"))
Check 'two shortcuts in the Start menu, one of them for recovery' (@(Get-ChildItem $menu -Filter *.lnk).Count -eq 2 -and (Test-Path "$menu\*windows back*.lnk"))
Check 'no shortcut on the desktop, no start with Windows' (-not (Test-Path $desktop) -and -not (Get-Startup))
Check 'no setting written: Alt+Tab, taskbar and Spaces are those of Windows' (-not (Test-Path "$home1\state"))
Check 'one entry for the user in the installed applications' ((Get-Entry).Count -eq 1)
Check 'nothing for the whole machine, no service' ((Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall').Count -eq $machine -and (Get-Service).Count -eq $services)
Check 'does not start by itself when silent' (-not (Get-Running))
Start-Process "$home1\tabspace.exe"
Check 'TabSpace starts, with its guardian' (Wait-For { (Get-Running).Count -ge 2 })
Start-Sleep 1
& "$home1\tabspace-cli.exe" groups list | Out-Null
Check 'and answers' ($LASTEXITCODE -eq 0)

"== Removal while it runs"
Check 'ends well' ((Invoke-Uninstall) -eq 0)
Check 'TabSpace quit' (-not (Get-Running))
Check 'program, shortcuts and entry are gone' (-not (Test-Path "$home1\tabspace.exe") -and -not (Test-Path $menu) -and -not (Get-Entry))
$kept = @(Get-ChildItem "$home1\state" -ErrorAction SilentlyContinue).Count
Check "what TabSpace wrote is kept ($kept files), or there was nothing" ($kept -gt 0 -or -not (Test-Path $home1))
if (Test-Path $home1) { Remove-Item $home1 -Recurse -Force }

"== Every option"
Check 'ends well' ((Invoke-Quietly $Setup '/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"') -eq 0)
$said = Get-Content "$home1\state\settings.txt"
Check 'the settings hold the choices, and only them' (($said -join ';') -eq 'alt-tab = yes;taskbar-groups = yes;screen-spaces = yes')
Check 'starts with Windows, in the words of TabSpace' ((Get-Startup) -eq "`"$home1\tabspace.exe`"")
Check 'shortcut on the desktop' (Test-Path $desktop)
Start-Process "$home1\tabspace.exe"; [void](Wait-For { (Get-Running).Count -ge 2 }); Start-Sleep 1
& "$home1\tabspace-cli.exe" appearance theme dark | Out-Null
[void](Wait-For { (Get-Content "$home1\state\settings.txt").Count -gt 20 })
$said = Get-Content "$home1\state\settings.txt"
Check 'TabSpace read them: it writes them again with its own' ('alt-tab = yes', 'taskbar-groups = yes', 'screen-spaces = yes', 'theme = dark' | ForEach-Object { $said -contains $_ } | Where-Object { -not $_ } | Measure-Object | ForEach-Object { $_.Count -eq 0 })
& "$home1\tabspace.exe" quit | Out-Null; [void](Wait-For { -not (Get-Running) })

"== Update while windows are grouped"
New-Item -ItemType Directory -Force "$home1\state\profiles" | Out-Null
'a workspace' | Set-Content "$home1\state\profiles\kept.txt"
# The tips of a first group are already said: TabSpace writes down each one that it says, and this file must not change.
Set-Content "$home1\state\settings.txt" ($said -replace '^alt-tab = yes', 'alt-tab = no' -replace '^tips-seen = .*', 'tips-seen = welcome windows group restored')
$written = Get-Content "$home1\state\settings.txt"
$settings = (Get-FileHash "$home1\state\settings.txt").Hash
Open-Windows; $before = Get-Places
Check 'a group is made, a window waits outside the screens' ((Start-Group $home1) -and "$(Get-Places)" -ne "$before")
Remove-Item $desktop
Check 'ends well' ((Invoke-Quietly $Next '/TASKS="desktop,alttab"') -eq 0)
Check 'both windows are open, back in their place' (Test-Back $before)
Compare-Object $written (Get-Content "$home1\state\settings.txt") | ForEach-Object { "          $($_.SideIndicator) $($_.InputObject)" }
Check 'settings and workspaces are the same' ((Get-FileHash "$home1\state\settings.txt").Hash -eq $settings -and (Test-Path "$home1\state\profiles\kept.txt"))
Check 'one entry, of the later version' ((Get-Entry).Count -eq 1 -and (Get-Entry)[0].GetValue('DisplayVersion') -like '*later*')
Check 'no shortcut comes back or twice, the start with Windows is the same' (-not (Test-Path $desktop) -and @(Get-ChildItem $menu -Filter *.lnk).Count -eq 2 -and (Get-Startup) -eq "`"$home1\tabspace.exe`"")
Check 'refuses another folder' ((Invoke-Quietly $Next "`"/DIR=$env:TEMP\elsewhere`"") -ne 0 -and -not (Test-Path "$env:TEMP\elsewhere\tabspace.exe"))

"== A TabSpace that does not answer"
[void](Start-Group $home1)
$main = Get-Running | Sort-Object StartTime | Select-Object -First 1
[void][Native]::NtSuspendProcess($main.Handle)
$log = (Get-Item "$home1\tabspace.exe").LastWriteTime
Check 'the update gives up' ((Invoke-Quietly $Next) -ne 0)
Check 'the removal too' ((Invoke-Uninstall) -ne 0)
Check 'nothing was closed nor changed' (-not $main.HasExited -and (Test-Programs $home1) -and (Test-Path "$home1\state\journal.txt") -and (Get-Entry).Count -eq 1 -and (Get-Startup))
[void][Native]::NtResumeProcess($main.Handle)
Start-Sleep 2

"== TabSpace and its guardian ended at once, then a removal"
if (-not (Get-Running)) { [void](Start-Group $home1) } elseif (-not (Test-Path "$home1\state\journal.txt")) { & "$home1\tabspace.exe" group ([long]$script:windows[0].H) ([long]$script:windows[1].H) | Out-Null; Start-Sleep 1 }
Stop-ByForce
Check 'a window is lost outside the screens, the journal says where it was' ((Test-Path "$home1\state\journal.txt") -and "$(Get-Places)" -ne "$before")
$lock = [IO.File]::Open("$home1\state\journal.txt", 'Open', 'Read', 'Read')
Check 'while the recovery cannot be proven, the removal gives up' ((Invoke-Uninstall) -ne 0)
Check 'guardian, journal and recovery file are still there' ((Test-Path "$home1\tabspace.exe") -and (Test-Path "$home1\state\journal.txt") -and (Test-Path "$home1\restore-windows.cmd") -and (Get-Entry).Count -eq 1)
$lock.Close()
Check 'then it ends well' ((Invoke-Uninstall) -eq 0)
Check 'both windows are open, back in their place' (Test-Back $before)
Check 'program, shortcuts, entry and start with Windows are gone' (-not (Test-Path "$home1\tabspace.exe") -and -not (Test-Path $menu) -and -not (Get-Entry) -and -not (Get-Startup))
Check 'settings and workspaces are kept' ((Test-Path "$home1\state\settings.txt") -and (Test-Path "$home1\state\profiles\kept.txt"))

"== Installed again over the settings that were kept, then removed with them"
Set-Content "$home1\state\settings.txt" $said
$settings = (Get-FileHash "$home1\state\settings.txt").Hash
Check 'ends well' ((Invoke-Quietly $Setup '/TASKS="startmenu"') -eq 0)
Check 'the settings are the same' ((Get-FileHash "$home1\state\settings.txt").Hash -eq $settings)
'mine' | Set-Content "$home1\state\a file of someone.doc"
Set-ItemProperty $run TabSpace '"C:\Portable\tabspace.exe"'
Check 'ends well' ((Invoke-Uninstall '/REMOVESETTINGS=yes') -eq 0)
Check 'settings are gone, the file of someone else stays' (((Get-ChildItem "$home1" -Recurse -File).Name -join ';') -eq 'a file of someone.doc')
Check 'the start with Windows of another copy stays' ((Get-Startup) -eq '"C:\Portable\tabspace.exe"')
Remove-ItemProperty $run TabSpace
Remove-Item $home1 -Recurse -Force

"== Beside a portable copy that runs"
$portable = "$env:TEMP\a portable copy"
New-Item -ItemType Directory $portable | Out-Null
Copy-Item "$Programs\tabspace.exe", "$Programs\tabspace-cli.exe" $portable
Check 'its folder is refused' ((Invoke-Quietly $Setup "`"/DIR=$portable`"") -ne 0 -and -not (Test-Path "$portable\unins000.exe"))
$before = Get-Places
[void](Start-Group $portable)
$custom = "$env:TEMP\my programs\TabSpace é 日本"
Check 'installed in a folder of my own' ((Invoke-Quietly $Setup "`"/DIR=$custom`"") -eq 0 -and (Test-Programs $custom))
Check 'the portable copy quit and gave the windows back' (-not (Get-Running) -and (Test-Back $before))
Check 'it is still there, with what it wrote' ((Test-Programs $portable) -and (Test-Path "$portable\state"))
Start-Process "$custom\tabspace.exe"; [void](Wait-For { (Get-Running).Count -ge 2 }); Start-Sleep 1
Start-Process "$portable\tabspace.exe"; Start-Sleep 2
Check 'the two never run together' (-not (Get-Running | Where-Object { $_.Path -like "$portable*" }))
$home1 = $custom
Check 'removed from there' ((Invoke-Uninstall '/REMOVESETTINGS=yes') -eq 0 -and -not (Test-Path $custom) -and (Test-Path (Split-Path $custom)))
$home1 = "$env:LOCALAPPDATA\Programs\TabSpace"
Close-Windows

"== An account without administrator rights"
$password = ConvertTo-SecureString ([guid]::NewGuid().ToString() + 'aA1!') -AsPlainText -Force
New-LocalUser plain -Password $password | Out-Null
Add-LocalGroupMember -SID S-1-5-32-545 -Member plain
$shared = "$env:SystemDrive\shared"; New-Item -ItemType Directory $shared | Out-Null
icacls $shared /grant '*S-1-5-32-545:(OI)(CI)M' | Out-Null
Copy-Item $Setup "$shared\setup.exe"
$p = Start-Process "$shared\setup.exe" "/VERYSILENT /SUPPRESSMSGBOXES /LOG=$shared\plain.log" -Credential (New-Object pscredential 'plain', $password) -LoadUserProfile -WorkingDirectory $shared -PassThru
Check 'ends' ($p.WaitForExit(60000))
Start-Sleep 1
Copy-Item "$shared\plain.log" "$Out\plain.log"
Check 'installed for this account only' ((Test-Path "$env:SystemDrive\Users\plain\AppData\Local\Programs\TabSpace\tabspace.exe") -and -not (Test-Path $home1))

} else {
"== The wizard, as a person sees it"
function Get-Window([string]$class) { $w = [Native]::Top($class); if ($w -ne [IntPtr]::Zero) { $w } }
function Get-Button([string]$class, [string]$name) { $b = [Native]::Child([Native]::Top($class), 'TNewButton|Button', "^$name"); if ($b -ne [IntPtr]::Zero) { $b } }
function Push-Button([string]$class, [string]$name) {
    if (-not (Wait-For { Get-Button $class $name })) { Check "button $name" $false; return }
    [void][Native]::PostMessageW((Get-Button $class $name), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero) # BM_CLICK
    Start-Sleep -Milliseconds 700
}
# The second starting point: arrow down, then space, given to the list itself.
function Select-Enhanced {
    $list = [Native]::Child([Native]::Top('TWizardForm'), 'TNewCheckListBox', '')
    foreach ($key in 0x28, 0x20) {
        [void][Native]::PostMessageW($list, 0x100, [IntPtr]$key, [IntPtr]::Zero); [void][Native]::PostMessageW($list, 0x101, [IntPtr]$key, [IntPtr]::Zero)
        Start-Sleep -Milliseconds 300
    }
}
# With several languages, the installer asks for its own first: English is the one of this machine. It then has a page more, for TabSpace.
function Open-Wizard {
    [void](Wait-For { (Get-Window 'TSelectLanguageForm') -or (Get-Window 'TWizardForm') }); Start-Sleep 1
    $script:several = [bool](Get-Window 'TSelectLanguageForm')
    if ($script:several) { Push-Button 'TSelectLanguageForm' 'OK' }
    [bool](Wait-For { Get-Window 'TWizardForm' }); Start-Sleep 1
}
$p = Start-Process $Setup "/LOG=$Out\cancelled.log" -PassThru
Check 'opens' (Open-Wizard)
Save-Screen 'wizard-1-welcome'
foreach ($page in @('2-folder', '3-preset') + @(if ($several) { '3-language' }) + @('4-options', '5-ready')) { Push-Button 'TWizardForm' 'Next'; Save-Screen "wizard-$page" }
Push-Button 'TWizardForm' 'Cancel'
Save-Screen 'wizard-6-cancel'
Push-Button '#32770' 'Yes'
Check 'cancelled: ends, and nothing was installed' ($p.WaitForExit(15000) -and $p.ExitCode -ne 0 -and -not (Test-Path $home1) -and -not (Get-Entry) -and -not (Test-Path $menu))

$p = Start-Process $Setup "/LOG=$Out\enhanced.log" -PassThru
[void](Open-Wizard)
Push-Button 'TWizardForm' 'Next'; Push-Button 'TWizardForm' 'Next'
Select-Enhanced
Save-Screen 'enhanced-3-preset'
if ($several) { Push-Button 'TWizardForm' 'Next'; Save-Screen 'enhanced-3-language' }
Push-Button 'TWizardForm' 'Next'; Save-Screen 'enhanced-4-options'
Push-Button 'TWizardForm' 'Next'; Save-Screen 'enhanced-5-ready'
Push-Button 'TWizardForm' 'Install'
[void](Wait-For { Get-Button 'TWizardForm' 'Finish' } 30); Save-Screen 'enhanced-6-done'
Push-Button 'TWizardForm' 'Finish'
Check 'Enhanced: Alt+Tab and the taskbar, not the experimental Spaces' (((Get-Content "$home1\state\settings.txt" -ErrorAction SilentlyContinue | Where-Object { $_ -match '^(alt-tab|taskbar-groups|screen-spaces) =' } | Select-Object -Unique) -join ';') -match '^alt-tab = yes;taskbar-groups = yes(;screen-spaces = no)?$')
Check 'TabSpace was started at the end' (Wait-For { (Get-Running).Count -ge 2 })
$p = Start-Process $Next "/LOG=$Out\update.log" -PassThru
[void](Open-Wizard)
Push-Button 'TWizardForm' 'Next'; Save-Screen 'update-1-ready'
Check 'an update asks nothing again: the page after the first one is the last' (Get-Button 'TWizardForm' 'Install')
Push-Button 'TWizardForm' 'Cancel'; Push-Button '#32770' 'Yes'
Check 'given up there, TabSpace still runs' ($p.WaitForExit(15000) -and (Get-Running).Count -ge 2)
$p = Start-Process "$home1\unins000.exe" -PassThru
[void](Wait-For { Get-Button '#32770' 'Yes' }); Save-Screen 'uninstall-1-sure'
Check 'asks before TabSpace is stopped' ((Get-Running).Count -ge 2)
Push-Button '#32770' 'Yes'; [void](Wait-For { Get-Button '#32770' 'No' }); Start-Sleep 1; Save-Screen 'uninstall-2-settings'
Push-Button '#32770' 'No'; [void](Wait-For { Get-Button '#32770' 'OK' }); Start-Sleep 1; Save-Screen 'uninstall-3-done'
Push-Button '#32770' 'OK'
Check 'removed, settings kept' (-not (Test-Path "$home1\tabspace.exe") -and (Test-Path "$home1\state\settings.txt") -and -not (Get-Running))
Remove-Item $home1 -Recurse -Force

if ($several) {
    "== Every delivered language, with its own texts"
    foreach ($code in 'fr', 'de', 'es', 'pt_BR', 'nl', 'ja', 'ko', 'zh_CN', 'zh_TW') {
        $p = Start-Process $Setup "/LANG=$code `"/LOG=$Out\real-$code.log`"" -PassThru
        Check "${code}: opens" (Wait-For { Get-Window 'TWizardForm' }); Start-Sleep 1; Save-Screen "real-$code-0-welcome"
        foreach ($page in '1-folder', '2-preset', '3-language', '4-options', '5-ready') {
            [void][Native]::SetForegroundWindow((Get-Window 'TWizardForm')); Start-Sleep -Milliseconds 200
            [Windows.Forms.SendKeys]::SendWait('{ENTER}'); Start-Sleep -Milliseconds 600
            Save-Screen "real-$code-$page"
        }
        Get-Process | Where-Object { $_.Path -like "$env:TEMP*" -and $_.ProcessName -like '*setup*' } | ForEach-Object { $_.Kill() }
        if (-not $p.HasExited) { $p.Kill() }
        Start-Sleep 1
        Check "${code}: installs" ((Invoke-Quietly $Setup "/LANG=$code") -eq 0 -and ((Get-Content "$home1\state\settings.txt" -Encoding utf8) -contains "language = $($code -replace '_', '-')"))
        $p = Start-Process "$home1\unins000.exe" -PassThru
        [void](Wait-For { Get-Window '#32770' }); Start-Sleep 1; Save-Screen "real-$code-6-remove"
        # Enter is No, in every language.
        [void][Native]::SetForegroundWindow((Get-Window '#32770')); Start-Sleep -Milliseconds 200
        [Windows.Forms.SendKeys]::SendWait('{ENTER}')
        Check "${code}: Enter does not remove" ($p.WaitForExit(15000) -and (Test-Path "$home1\tabspace.exe"))
        [void](Invoke-Uninstall '/REMOVESETTINGS=yes')
        Check "${code}: removed" (-not (Test-Path $home1))
    }
}

"== Every planned language, with invented texts"
$p = Start-Process $Speaking "/LOG=$Out\speaking.log" -PassThru
Check 'asks for the language' (Wait-For { Get-Window 'TSelectLanguageForm' }); Start-Sleep 1; Save-Screen 'languages-0-choice'
$p.Kill(); Start-Sleep 1; Get-Process | Where-Object { $_.ProcessName -like '*setup*' -and $_.Path -like "$env:TEMP*" } | ForEach-Object { $_.Kill() }
foreach ($code in 'de', 'ja', 'zh_CN', 'zh_TW', 'pt_BR') {
    $p = Start-Process $Speaking "/LANG=$code `"/LOG=$Out\speaking-$code.log`"" -PassThru
    Check "${code}: opens" (Wait-For { Get-Window 'TWizardForm' }); Start-Sleep 1
    foreach ($page in '1-folder', '2-preset', '3-language', '4-options', '5-ready') {
        # Enter goes to the next page in every language.
        [void][Native]::SetForegroundWindow((Get-Window 'TWizardForm')); Start-Sleep -Milliseconds 200
        [Windows.Forms.SendKeys]::SendWait('{ENTER}'); Start-Sleep -Milliseconds 600
        Save-Screen "languages-$code-$page"
    }
    Get-Process | Where-Object { $_.Path -like "$env:TEMP*" -and $_.ProcessName -like '*setup*' } | ForEach-Object { $_.Kill() }
    if (-not $p.HasExited) { $p.Kill() }
    Start-Sleep 1
}
Check 'the language of TabSpace follows the one of the installer' ((Invoke-Quietly $Speaking '/LANG=pt_BR') -eq 0 -and ((Get-Content "$home1\state\settings.txt" -Encoding utf8) -contains 'language = pt-BR'))
[void](Invoke-Uninstall '/REMOVESETTINGS=yes')
Check 'nothing left' (-not (Test-Path $home1) -and -not (Get-Entry) -and -not (Get-Startup))
}

""
if ($script:failed) { "$($script:failed) FAILED"; exit 1 }
'Everything passed.'
