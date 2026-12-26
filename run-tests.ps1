# Runs a series of scenarios, one by one: they share the mouse and the screen.
param([ValidateSet('quick', 'drag', 'crashes', 'groups', 'desktops', 'all')][string]$series = 'quick')
$bench = Join-Path $PSScriptRoot 'bench.exe'
if (-not (Test-Path $bench)) { throw 'Run build.ps1 first.' }
# The tests start their own TabSpace, but two of them cannot share keyboard shortcuts or the place of version 0.1.0.
if ($series -in 'quick', 'crashes', 'all' -and (Get-Process tabspace -ErrorAction SilentlyContinue)) {
    throw 'Quit TabSpace (Ctrl+Alt+Shift+Q) before this series.'
}
# A separate state: the tests do not use the groups and settings of the user.
$env:TABSPACE_DIR = Join-Path $env:TEMP 'tabspace-tests'
$all = [ordered]@{
    quick    = 'tabs', 'move', 'maximize', 'minimize', 'quick-return', 'detach', 'close', 'close-button', 'keyboard', 'compact'
    drag     = 'drag-switch', 'drag-cancel', 'drag-change', 'drag-app-dies', 'drag-crash', 'drag-double-crash', 'drag-tree-kill', 'drag-hung', 'drag-hung-bar', 'drag-hung-title', 'grab-frozen', 'frozen', 'drag-maximized', 'drag-bar', 'drag-heavy', 'drag-two-groups'
    crashes  = 'crash', 'double-crash', 'guardian', 'late-guardian', 'stale-journal', 'app-killed', 'hidden', 'minimize-storm', 'quit'
    groups   = 'remembered', 'session-end', 'exclusion', 'covered', 'awkward', 'screens', 'display-change', 'rapid', 'click-and-leave', 'latency', 'picker', 'dialogs', 'helper'
    desktops = 'desktops', 'crash-desktops', 'gesture', 'snap', 'win-d', 'shell-panel'
}
# The upgrade scenario needs the executable of version 0.1.0.
if ($env:BENCH_OLD) { $all.crashes += 'upgrade' }
$list = if ($series -eq 'all') { $all.Values | ForEach-Object { $_ } } else { $all[$series] }
$env:BENCH_PATIENCE = '300'
$failed = 0
foreach ($name in $list) {
    & $bench $name | Out-Host
    if ($LASTEXITCODE -ne 0) { $failed++ }
}
"$($list.Count - $failed) of $($list.Count) scenario(s) passed"
exit $failed
