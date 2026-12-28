# Makes the film of the README from scenes recorded with the real TabSpace, at the speed of the screen.
#
#   .\tests\real-apps.ps1 open -demo      opens the applications; set BENCH_WINDOWS to the numbers it prints
#   $env:BENCH_SHOTS = <folder>; .\bench.exe film      two screens, do not touch the mouse
#   .\tests\real-apps.ps1 close
#   .\assets\make-film.ps1 -scenes <folder> [-to <folder>] [-only gif|mp4|stills|look]
#
# `look` writes look.png, a picture of every half second. Look at it before anything is published: `Take` leaves out the
# taskbar, the border of the recorded desktop, and what Windows shows at the top of the screen during a drag.
param([Parameter(Mandatory)][string]$scenes, [string]$to = (Join-Path (Split-Path $PSScriptRoot) 'docs\images'), [ValidateSet('all', 'gif', 'mp4', 'stills', 'look')][string]$only = 'all')
$ErrorActionPreference = 'Stop'
Add-Type -Path (Join-Path $PSScriptRoot 'film.cs'), (Join-Path $PSScriptRoot 'montage.cs') -ReferencedAssemblies System.Drawing
$to = (Resolve-Path $to).Path
$scenes = (Resolve-Path $scenes).Path
function Get-Area($n) { New-Object Drawing.Rectangle $n[0], $n[1], $n[2], $n[3] }

# Views are: time, left, top, width, height. Times are those of the recording.
$list = foreach ($s in @(
    @{ Title = 'TabSpace'; Sub = 'Bring order to your Windows desktop'; To = 1700 }
    @{ File = '1-tabs'; Title = 'Windows become tabs'; Sub = 'Drop one on a group, whatever its application'; Take = 2, 100, 1916, 916; From = 900; To = 6200
        Views = (0, 110, 140, 1680, 790), (3300, 110, 140, 1130, 790) }
    @{ File = '2-split'; Title = 'Two tabs, side by side'; Sub = 'Hold a tab near a side of its window'; Take = 2, 100, 1916, 916; From = 500; To = 6000
        Views = (, (0, 110, 140, 1130, 790)) }
    @{ File = '3-mission'; Title = 'Mission Control'; Sub = 'Every window and every Space, with drag and drop'; Keys = 'Ctrl', 'Alt', 'M'; Press = , 1400
        Take = 0, 0, 1920, 1080; Screen = $true; From = 1400; To = 5550 }
    @{ File = '4-screens'; Title = 'Each screen has its own Spaces'; Sub = 'One changes, the other stays (optional)'; Take = 70, 60, 1140, 916; Second = 1390, 60, 1510, 916
        Screen = $true; Left = 'Screen 2'; Right = 'Main screen'; From = 600; To = 5900 }
    @{ File = '5-full'; Title = 'A full-screen video keeps its Space'; Sub = 'Go to your other windows and back (optional)'; Keys = , 'a shortcut you choose'; Press = 3750, 5400
        Take = 2, 2, 1916, 1016; Screen = $true; From = 700; To = 6800 }
    @{ File = '6-palette'; Title = 'A workspace comes back'; Sub = 'Saved once, then found by its name'; Keys = 'Ctrl', 'Alt', 'P'; Press = , 1100; Take = 2, 40, 1916, 976; From = 700; To = 6900
        Views = (0, 100, 120, 1700, 800), (6100, 110, 140, 1130, 790) }
    @{ File = '7-quit'; Title = 'Quit whenever you want'; Sub = 'Every window goes back to its place'; Keys = 'Ctrl', 'Alt', 'Shift', 'Q'; Press = , 1480; Take = 2, 2, 1916, 1016; From = 900; To = 3400
        Views = (0, 110, 140, 1130, 790), (1900, 50, 40, 1820, 960) }
    @{ Title = 'TabSpace'; Sub = 'Free and open source, for Windows 11'; To = 1700 }
)) {
    $one = New-Object Film.Shot
    foreach ($k in 'Title', 'Sub', 'Keys', 'Press', 'Screen', 'Left', 'Right', 'From', 'To') { if ($s.ContainsKey($k)) { $one.$k = $s[$k] } }
    if ($s.File) { $one.File = "$scenes\$($s.File).film" }
    if ($s.Take) { $one.Take = Get-Area $s.Take }
    if ($s.Second) { $one.Second = Get-Area $s.Second }
    if ($s.Views) { $one.Views = foreach ($v in $s.Views) { New-Object Film.View -Property @{ At = $v[0]; X = $v[1]; Y = $v[2]; W = $v[3]; H = $v[4] } } }
    $one
}
"{0:0.0} s" -f ([Film.Montage]::Length($list) / 1000)
if ($only -eq 'look') { [Film.Montage]::Look("$to\look.png", $list, 2); return }
if ($only -in 'all', 'gif') { [Film.Montage]::Gif("$to\tabspace.gif", $list, 960, 10) }
if ($only -in 'all', 'mp4') { [Film.Montage]::Mp4("$to\tabspace.mp4", $list, 1600, 30, 66) }
# Name, scene, time in it, part of it, width.
if ($only -in 'all', 'stills') {
    foreach ($p in @(
        @('real-tabs', '1-tabs', 2350, 100, 150, 1180, 700, 1180), @('real-split', '2-split', 5600, 110, 165, 1150, 790, 1150),
        @('real-mission', '3-mission', 1500, 0, 0, 1920, 1080, 1440), @('real-mission-drag', '3-mission', 3350, 0, 0, 1920, 1080, 1440),
        @('real-palette', '6-palette', 2700, 60, 60, 1700, 956, 1360), @('real-workspace', '6-palette', 4300, 60, 60, 1700, 956, 1360)
    )) {
        [Film.Maker]::Still("$to\$($p[0]).png", "$scenes\$($p[1]).film", $p[2], $p[7], [int]($p[7] * $p[6] / $p[5]), @((Get-Area $p[3..6])), @())
    }
    [Film.Maker]::Still("$to\real-screens.png", "$scenes\4-screens.film", 2000, 1440, 580, @((Get-Area 70, 60, 1140, 916), (Get-Area 1390, 60, 1510, 916)), @('Screen 2', 'Main screen'))
}
Get-Item "$to\tabspace.gif", "$to\tabspace.mp4" -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name) $([Math]::Round($_.Length / 1MB, 2)) MB" }
