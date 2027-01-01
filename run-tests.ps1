# Runs a series of scenarios, one by one: they share the mouse and the screen.
param([ValidateSet('quick', 'tabs', 'drag', 'crashes', 'groups', 'desktops', 'mission', 'workspaces', 'commands', 'integration', 'split', 'screens', 'languages', 'all')][string]$series = 'quick')
$bench = Join-Path $PSScriptRoot 'bench.exe'
if (-not (Test-Path $bench)) { throw 'Run build.ps1 first.' }
# The tests start their own TabSpace, but two of them cannot share keyboard shortcuts or the place of version 0.1.0.
if ($series -in 'quick', 'crashes', 'all' -and (Get-Process tabspace -ErrorAction SilentlyContinue)) {
    throw 'Quit TabSpace (Ctrl+Alt+Shift+Q) before this series.'
}
$all = [ordered]@{
    quick      = 'isolation', 'isolation-desktops', 'tabs', 'move', 'activation-geometry', 'background-resize', 'maximize', 'group-caption', 'minimize', 'quick-return', 'detach', 'close', 'close-button', 'keyboard', 'compact'
    tabs       = 'stacking', 'stacking-silent', 'tab-move', 'tab-cancel', 'tab-detach', 'tab-guest', 'tab-pair', 'tab-merge', 'tab-app-dies', 'tab-crash', 'tab-screens', 'tab-successor', 'overflow', 'name', 'preview', 'reform', 'shuffle', 'pinned', 'choose', 'carry', 'tab-names', 'close-many', 'recent', 'sort', 'sides', 'hide', 'on-top', 'file-drag', 'folder-tabs', 'folder-many', 'open-in', 'startup', 'mission-choose'
    commands   = 'refusals', 'palette', 'palette-spaces', 'palette-lasting', 'command-line', 'shortcut-manager', 'shortcut-targets', 'shortcut-workspace', 'corners', 'edges', 'gestures', 'inputs-manager', 'left-alone', 'inputs-cost'
    integration = 'switcher', 'switcher-mouse', 'switcher-groups', 'switcher-spaces', 'switcher-screens', 'switcher-lasting', 'alt-tab', 'alt-tab-left', 'alt-tab-crash', 'taskbar', 'taskbar-merge', 'taskbar-crash', 'taskbar-refused', 'taskbar-others', 'taskbar-spaces', 'taskbar-cost', 'group-icon'
    drag       = 'drag-switch', 'drag-cancel', 'drag-edges', 'drag-density', 'drag-change', 'drag-app-dies', 'drag-crash', 'drag-double-crash', 'drag-tree-kill', 'drag-hung', 'drag-hung-bar', 'drag-hung-title', 'grab-frozen', 'frozen', 'drag-maximized', 'drag-bar', 'drag-heavy', 'drag-two-groups'
    crashes    = 'crash', 'double-crash', 'guardian', 'late-guardian', 'stale-journal', 'app-killed', 'hidden', 'minimize-storm', 'minimize-unannounced', 'quit'
    groups     = 'remembered', 'session-end', 'exclusion', 'covered', 'awkward', 'screens', 'display-change', 'rapid', 'click-and-leave', 'latency', 'picker', 'dialogs', 'helper', 'settings-window', 'resources', 'custom-layout', 'theme-import', 'group-menu', 'fresh-start', 'new-order', 'tips', 'tour', 'own-sizes', 'own-sizes-ends', 'one-shadow', 'one-shadow-ends', 'one-shadow-crash'
    desktops   = 'desktops', 'crash-desktops', 'space-move', 'space-taken', 'space-pinned', 'space-failure', 'space-navigator', 'space-saved', 'space-no-helper', 'space-fullscreen', 'tab-shortcuts', 'gesture', 'snap', 'snap-between', 'snap-mouse', 'snap-bar', 'win-d', 'show-desktop', 'shell-panel', 'shell-panel-still'
    mission    = 'thumbnails', 'mission-navigate', 'mission-search', 'mission-drag-group', 'mission-drag-tab', 'mission-arrange', 'mission-changes', 'mission-failures', 'mission-silent', 'mission-screens', 'mission-lasting'
    workspaces = 'workspace-save', 'workspace-restore', 'workspace-spaces', 'workspace-launch', 'workspace-cancel', 'workspace-crash', 'workspace-manager', 'workspace-screens', 'workspace-import', 'rules', 'rules-spaces', 'rules-manager', 'rules-conditions'
    stacks     = 'stacks', 'stacks-back', 'stacks-split', 'together'
    split      = 'split', 'split-grid', 'split-separator', 'split-move', 'split-states', 'split-changes', 'split-sizes', 'split-frozen', 'split-commands', 'split-seen', 'split-spaces', 'split-merge', 'split-dialog', 'split-drop', 'split-nested', 'split-nested-back', 'split-crash', 'split-space-crash', 'split-remembered', 'split-workspace', 'split-screens'
    languages  = 'language'
    screens    = 'local-switch', 'local-groups', 'local-awkward', 'local-crash', 'local-screens', 'local-mission', 'local-workspace', 'local-full', 'local-browser', 'local-machine', 'local-kinds', 'local-faults', 'local-page'
}
# The upgrade scenario needs the executable of version 0.1.0.
if ($env:BENCH_OLD) { $all.crashes += 'upgrade' }
$list = if ($series -eq 'all') { $all.Values | ForEach-Object { $_ } } else { $all[$series] }
$env:BENCH_PATIENCE = '300'
$failed = 0
# What this computer cannot run, for want of a second screen: neither passed nor failed.
$skipped = 0
foreach ($name in $list) {
    & $bench $name | Tee-Object -Variable said | Out-Host
    if ($LASTEXITCODE -ne 0) { $failed++ } elseif ($said -match '^SKIP ') { $skipped++ }
}
"$($list.Count - $failed - $skipped) passed, $failed failed, $skipped skipped, of $($list.Count) scenario(s)"
exit $failed
