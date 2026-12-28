# Opens real applications for the bench, each with empty storage of its own, and closes only those.
#
#   .\tests\real-apps.ps1 open    writes real-apps.txt beside bench.exe, then set BENCH_WINDOWS to the numbers it prints
#   .\tests\real-apps.ps1 close
#   .\tests\real-apps.ps1 open -demo   the windows of the film of the README (`bench film`), with invented content
#
# Only applications whose whole storage can be moved are here. An application of the Store (Calculator, Terminal, often
# Firefox) keeps a storage of its package, always the one of the user: a test does not open it.
param([Parameter(Mandatory)][ValidateSet('open', 'close')][string]$action, [string]$bench = (Split-Path $PSScriptRoot), [switch]$demo)
$ErrorActionPreference = 'Stop'
$list = Join-Path $bench 'real-apps.txt'
Add-Type -Namespace RealApps -Name User -MemberDefinition @'
[DllImport("user32")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
[DllImport("user32")] public static extern bool IsWindow(IntPtr h);
[DllImport("user32")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
'@
function Get-Owner([long]$window) { $id = 0; [void][RealApps.User]::GetWindowThreadProcessId([IntPtr]$window, [ref]$id); $id }

# What belongs to the user and must not move: dates only, nothing is read.
function Get-Stamps {
    $places = "$env:USERPROFILE\.vscode-shared", "$env:USERPROFILE\.vscode", "$env:APPDATA\Code",
        "$env:APPDATA\mintty", "$env:USERPROFILE\.minttyrc", "$env:USERPROFILE\.gitconfig",
        "$env:USERPROFILE\.gitk", "$env:USERPROFILE\.config\git"
    foreach ($p in $places) {
        if (Test-Path $p) {
            # Asked to go through a file, Get-ChildItem looks for its name in the whole folder around it.
            $last = if (Test-Path $p -PathType Leaf) { Get-Item $p -Force } else { Get-ChildItem $p -Recurse -Force -File -Depth 2 -ErrorAction SilentlyContinue |
                Sort-Object LastWriteTimeUtc | Select-Object -Last 1 }
            "$(Split-Path $p -Leaf) $($last.LastWriteTimeUtc.Ticks)"
        } else { "$(Split-Path $p -Leaf) absent" }
    }
}

if ($action -eq 'close') {
    if (-not (Test-Path $list)) { 'Nothing to close.'; return }
    $lines = Get-Content $list
    foreach ($l in $lines | Where-Object { $_ -like 'window *' }) {
        $w = $l -split ' '
        # A number may have been given to another program since.
        if ((Get-Owner $w[1]) -eq [uint32]$w[2]) { [void][RealApps.User]::PostMessage([IntPtr][long]$w[1], 0x10, [IntPtr]0, [IntPtr]0) }
    }
    Start-Sleep 5
    $left = @($lines | Where-Object { $_ -like 'window *' } | Where-Object { (Get-Owner ($_ -split ' ')[1]) -eq [uint32]($_ -split ' ')[2] })
    "Still open: $($left.Count)"
    $before = @($lines | Where-Object { $_ -like 'stamp *' } | ForEach-Object { $_.Substring(6) })
    if ($before.Count) {
        $moved = @(Compare-Object $before @(Get-Stamps) | Where-Object SideIndicator -eq '=>' | ForEach-Object { ($_.InputObject -split ' ')[0] })
        if ($moved.Count) { throw "Storage of the user written during the test: $($moved -join ', '). Do not use this application again before the cause is known." }
        'Storage of the user: not written.'
    }
    Remove-Item $list
    return
}

if (Test-Path $list) { throw 'Applications of an earlier run: close them first.' }
if (Get-Process Code -ErrorAction SilentlyContinue) { throw 'VS Code is in use: what the test writes could not be told from what you do.' }
$root = Join-Path $env:TEMP "tabspace-apps\$([guid]::NewGuid().ToString('N').Substring(0, 8))"
New-Item -ItemType Directory -Force "$root\code1", "$root\code2", "$root\roaming" | Out-Null
$stamps = Get-Stamps
$tabspace = Join-Path $bench 'tabspace.exe'
function Get-Windows {
    $out = "$root\list.txt"
    Start-Process $tabspace list -NoNewWindow -Wait -RedirectStandardOutput $out
    Get-Content $out | ForEach-Object { [long]($_ -split ' ')[0] }
}
$known = Get-Windows
$began = Get-Date

$code = "$env:LOCALAPPDATA\Programs\Microsoft VS Code\Code.exe"
$mintty = "$env:ProgramFiles\Git\usr\bin\mintty.exe"
$git = "$env:ProgramFiles\Git\cmd\git.exe"
$saved = $env:HOME, $env:APPDATA, $env:USERPROFILE
# Starts a program whose storage is the empty folder.
function Start-Apart([string]$program, [string]$arguments, [string]$in = $root) {
    if (-not (Test-Path $program)) { return }
    $env:HOME, $env:APPDATA, $env:USERPROFILE = $root, "$root\roaming", $root
    try { Start-Process $program $arguments -WorkingDirectory $in } finally { $env:HOME, $env:APPDATA, $env:USERPROFILE = $saved }
}
function Start-Code([string]$at, [string]$what) {
    if (-not (Test-Path $code)) { return }
    # Each of these moves a part: --user-data-dir alone leaves the shared storage of the user, and only another home moves
    # ~\.vscode\argv.json, which VS Code writes when the reports of crashes are off.
    $env:HOME, $env:APPDATA, $env:USERPROFILE, $env:VSCODE_PORTABLE = $root, "$root\roaming", $root, $at
    # With an empty folder of extensions, this only adds a message, which has no place in the film.
    $quiet = if ($demo) { '' } else { '--disable-extensions' }
    $out = "$root\$([guid]::NewGuid().ToString('N').Substring(0, 6))"
    try {
        Start-Process $code "--user-data-dir `"$at\user-data`" --extensions-dir `"$at\extensions`" --shared-data-dir `"$at\shared-data`" --disable-updates $quiet --skip-welcome --disable-workspace-trust --new-window $what" -RedirectStandardOutput "$out.txt" -RedirectStandardError "$out-errors.txt"
    } finally {
        $env:HOME, $env:APPDATA, $env:USERPROFILE = $saved
        Remove-Item Env:VSCODE_PORTABLE
    }
}
if ($demo) {
    . (Join-Path $PSScriptRoot 'demo-content.ps1')
} else {
    Start-Apart $mintty '-o ConfirmExit=no -t Terminal /usr/bin/sleep 7200'
    Start-Code "$root\code1"
    Start-Code "$root\code2"
}
Start-Sleep 20
$found = @(Get-Windows | Where-Object { $_ -notin $known } | ForEach-Object {
    $id = Get-Owner $_
    $p = Get-Process -Id $id
    # Only programs started above, after this script began.
    if ($p.Name -in 'Code', 'mintty', 'wish' -and $p.StartTime -gt $began) { "window $_ $id" }
})
@("root $root") + $found + ($stamps | ForEach-Object { "stamp $_" }) | Out-File $list -Encoding ascii
if (@(Compare-Object $stamps @(Get-Stamps)).Count) { throw 'Storage of the user written at the opening: close, and look for the cause.' }
($found | ForEach-Object { ($_ -split ' ')[1] }) -join ' '
