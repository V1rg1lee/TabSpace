# Makes the film of the README from scenes recorded with the real TabSpace, at the speed of the screen.
#
#   .\tests\real-apps.ps1 open -demo      opens the applications; set BENCH_WINDOWS to the numbers it prints
#   $env:BENCH_SHOTS = <folder>; .\bench.exe film      two screens, do not touch the mouse
#   .\tests\real-apps.ps1 close
#   .\assets\make-film.ps1 -scenes <folder> [-to <folder>] [-only gif|mp4|stills]
#
# Look at every scene before it is published. The parts chosen below leave out the taskbar.
param([Parameter(Mandatory)][string]$scenes, [string]$to = (Join-Path (Split-Path $PSScriptRoot) 'docs\images'), [ValidateSet('all', 'gif', 'mp4', 'stills')][string]$only = 'all')
$ErrorActionPreference = 'Stop'
Add-Type -Path (Join-Path $PSScriptRoot 'film.cs') -ReferencedAssemblies System.Drawing
$list = foreach ($s in @(
    @{ File = '1-tabs'; Text = 'Drop a window on a group: it becomes a tab'; X = 60; Y = 100; W = 1636; H = 920; From = 350; To = 6500 }
    @{ File = '2-split'; Text = 'Hold a tab near a side: two visible at once'; X = 70; Y = 160; W = 1360; H = 765; From = 350; To = 6300 }
    @{ File = '3-mission'; Text = 'Mission Control: everything, with drag and drop'; Keys = 'Ctrl+Alt+M'; X = 0; Y = 0; W = 1920; H = 1080; From = 700; To = 5550 }
    @{ File = '4-screens'; Text = 'Each screen changes its own Space (optional)'; X = 70; Y = 60; W = 1140; H = 916; X2 = 1390; W2 = 1510; Left = 'Screen 2'; Right = 'Main screen'; From = 400; To = 6500 }
    @{ File = '5-full'; Text = 'A full-screen video keeps its own Space (optional)'; Keys = 'a shortcut you choose'; X = 54; Y = 0; W = 1812; H = 1020; From = 300; To = 0 }
    @{ File = '6-palette'; Text = 'A saved workspace, found by its name'; Keys = 'Ctrl+Alt+P'; X = 60; Y = 60; W = 1700; H = 956; From = 350; To = 0 }
    @{ File = '7-quit'; Text = 'Quit: every window goes back to its place'; Keys = 'Ctrl+Alt+Shift+Q'; X = 54; Y = 0; W = 1812; H = 1020; From = 600; To = 0 }
)) {
    $one = New-Object Film.Scene
    $one.Path = Join-Path (Resolve-Path $scenes) "$($s.File).film"
    foreach ($k in 'Text', 'Keys', 'X', 'Y', 'W', 'H', 'X2', 'W2', 'Left', 'Right', 'From', 'To') { if ($s.ContainsKey($k)) { $one.$k = $s[$k] } }
    if ($one.To -eq 0) { $one.To = [Film.Reel]::Length($one.Path) }
    $one
}
"{0:0.0} s" -f (($list | ForEach-Object { $_.To - $_.From } | Measure-Object -Sum).Sum / 1000)
$to = (Resolve-Path $to).Path
if ($only -in 'all', 'gif') { [Film.Maker]::Gif("$to\tabspace.gif", $list, 960, 540, 52, 10) }
if ($only -in 'all', 'mp4') { [Film.Maker]::Mp4("$to\tabspace.mp4", $list, 1600, 900, 84, 30, 1600000) }
# Scene, time in it, part of it, size.
if ($only -in 'all', 'stills') {
    foreach ($p in @(
        @('real-tabs', 0, 2350, 100, 150, 1180, 700, 1180), @('real-split', 1, 5600, 110, 165, 1150, 790, 1150),
        @('real-mission', 2, 1500, 0, 0, 1920, 1080, 1440), @('real-mission-drag', 2, 3350, 0, 0, 1920, 1080, 1440),
        @('real-palette', 5, 2700, 60, 60, 1700, 956, 1360), @('real-workspace', 5, 4300, 60, 60, 1700, 956, 1360)
    )) {
        $s = New-Object Film.Scene -Property @{ Path = $list[$p[1]].Path; X = $p[3]; Y = $p[4]; W = $p[5]; H = $p[6] }
        [Film.Maker]::Still("$to\$($p[0]).png", $s, $p[2], $p[7], [int]($p[7] * $p[6] / $p[5]))
    }
    $s = $list[3]
    [Film.Maker]::Still("$to\real-screens.png", $s, 2000, 1440, 580)
}
Get-Item "$to\tabspace.gif", "$to\tabspace.mp4" -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name) $([Math]::Round($_.Length / 1MB, 2)) MB" }
