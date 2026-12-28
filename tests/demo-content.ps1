# Content of the windows of the film: invented, written in the empty folder of real-apps.ps1, which includes this file.
function Write-Text([string]$path, [string]$text) {
    New-Item -ItemType Directory -Force (Split-Path $path) | Out-Null
    [IO.File]::WriteAllText($path, $text.Replace("`r", ''))
}
Write-Text "$root\code1\user-data\User\settings.json" @'
{
  "window.title": "${activeEditorShort}", "window.titleBarStyle": "native", "window.menuBarVisibility": "hidden", "window.zoomLevel": 1,
  "window.newWindowDimensions": "default", "window.restoreWindows": "none", "window.commandCenter": false,
  "workbench.startupEditor": "none", "workbench.tips.enabled": false, "workbench.activityBar.location": "hidden", "workbench.statusBar.visible": false,
  "workbench.editor.showTabs": "none", "workbench.layoutControl.enabled": false, "workbench.editor.empty.hint": "hidden",
  "workbench.secondarySideBar.defaultVisibility": "hidden", "workbench.editorAssociations": { "*.md": "vscode.markdown.preview.editor" },
  "breadcrumbs.enabled": false, "editor.minimap.enabled": false, "editor.occurrencesHighlight": "off", "editor.renderLineHighlight": "none",
  "editor.cursorBlinking": "solid", "editor.stickyScroll.enabled": false, "editor.lightbulb.enabled": "off", "editor.inlayHints.enabled": "off",
  "explorer.openEditors.visible": 0, "git.enabled": false, "chat.disableAIFeatures": true, "chat.commandCenter.enabled": false,
  "telemetry.telemetryLevel": "off", "update.mode": "none", "extensions.ignoreRecommendations": true, "security.workspace.trust.enabled": false
}
'@
function Write-Room([string]$name, [string]$theme, [string]$file, [string]$text) {
    Write-Text "$root\$name\.vscode\settings.json" "{ `"workbench.colorTheme`": `"$theme`", `"files.exclude`": { `"**/.vscode`": true } }"
    Write-Text "$root\$name\$file" $text
}
Write-Room 'Atlas' 'Default Dark Modern' 'server.rs' @'
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

/// Answers every request with the state of the station.
fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("Atlas listens on {}", listener.local_addr()?);
    for stream in listener.incoming() {
        answer(stream?)?;
    }
    Ok(())
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut request = [0; 1024];
    let size = stream.read(&mut request)?;
    let line = String::from_utf8_lossy(&request[..size]);

    let (status, body) = match line.split_whitespace().nth(1) {
        Some("/health") => ("200 OK", "ready"),
        Some("/version") => ("200 OK", env!("CARGO_PKG_VERSION")),
        _ => ("404 Not Found", "unknown"),
    };
    write!(stream, "HTTP/1.1 {status}\r\n\r\n{body}")
}
'@
Write-Room 'Study' 'Default Light Modern' 'Reading list.md' @'
# Weather stations

Notes for the next version of **Atlas**.

![Response time](chart.svg)

- Small stations answer within 40 ms
- Wind sensors need a calibration each spring
- Three sources agree on the formula

> Compare with the figures of last year.
'@
Write-Text "$root\Study\chart.svg" @'
<svg xmlns="http://www.w3.org/2000/svg" width="620" height="190" font-family="Segoe UI" font-size="13"><g fill="#3b82a0"><rect x="30" y="110" width="60" height="50"/><rect x="120" y="86" width="60" height="74"/><rect x="210" y="96" width="60" height="64"/><rect x="300" y="60" width="60" height="100"/><rect x="390" y="44" width="60" height="116"/></g><rect x="480" y="22" width="60" height="138" fill="#e08a3c"/><path d="M20 160H560" stroke="#888"/><g fill="#666"><text x="48" y="180">Jan</text><text x="138" y="180">Feb</text><text x="226" y="180">Mar</text><text x="318" y="180">Apr</text><text x="406" y="180">May</text><text x="498" y="180">Jun</text></g></svg>
'@
Write-Room 'News' 'Default Light Modern' 'Announcement.md' @'
# Atlas 2.0 is here

Hello everyone,

The new version is **ready to try**. What changed:

1. Stations report their health
2. Charts load twice as fast
3. Settings follow you

Thank you to the eleven people who tested it.

*The Atlas team*
'@
Write-Room 'Plan' 'Default Dark Modern' 'Roadmap.md' @'
# Roadmap

| Month | Goal | State |
|---|---|---|
| June | Version 2.0 | done |
| July | Mobile page | in progress |
| August | Alerts by mail | planned |
| September | Offline maps | planned |

**Next meeting**: Tuesday, 10:00
'@
# A video about the project. Its window takes the color of the video: no frame around it in full screen.
Write-Text "$root\Talk\.vscode\settings.json" @'
{
  "files.exclude": { "**/.vscode": true }, "mediaPreview.video.autoPlay": true, "mediaPreview.video.loop": true,
  "workbench.colorTheme": "Default Dark Modern", "workbench.experimental.modernUI": false, "workbench.editor.editorActionsLocation": "hidden",
  "workbench.colorCustomizations": { "editor.background": "#121a2b", "editorGroupHeader.tabsBackground": "#121a2b", "sash.hoverBorder": "#121a2b" }
}
'@
Add-Type -Path (Join-Path (Split-Path $PSScriptRoot) 'assets\film.cs'), (Join-Path $PSScriptRoot 'demo-video.cs') -ReferencedAssemblies System.Drawing
[Film.Talk]::Write("$root\Talk\Atlas talk.mp4")
# A history with invented authors.
$repo = "$root\atlas-history"
New-Item -ItemType Directory -Force $repo | Out-Null
$env:HOME, $env:USERPROFILE, $env:GIT_CONFIG_NOSYSTEM = $root, $root, '1'
& $git -C $repo init -q -b main
$step = 0
function Add-Commit([string]$text, [string]$who = 'Ada') {
    $script:step++
    $env:GIT_AUTHOR_DATE = $env:GIT_COMMITTER_DATE = "2026-06-{0:00}T10:{0:00}:00" -f $script:step
    [IO.File]::AppendAllText("$repo\$($who.ToLower()).txt", "$text`n")
    & $git -C $repo add -A
    & $git -C $repo -c user.name=$who -c user.email="$($who.ToLower())@example.com" commit -q -m $text
}
Add-Commit 'First station'
Add-Commit 'Read the sensors'
& $git -C $repo checkout -q -b charts
Add-Commit 'Draw the charts' 'Linus'
Add-Commit 'Cache the charts' 'Linus'
& $git -C $repo checkout -q main
Add-Commit 'Report the health'
& $git -C $repo -c user.name=Ada -c user.email=ada@example.com merge -q --no-ff -m 'Merge the charts' charts
& $git -C $repo checkout -q -b settings
Add-Commit 'Settings follow the user' 'Grace'
& $git -C $repo checkout -q main
Add-Commit 'Answer /version'
& $git -C $repo -c user.name=Ada -c user.email=ada@example.com merge -q --no-ff -m 'Merge the settings' settings
Add-Commit 'Version 2.0'
& $git -C $repo tag 2.0
Write-Text "$root\show.sh" @'
export PATH="/usr/bin:/mingw64/bin:$PATH"
cd "$HOME/atlas-history"
printf '\e[32m~/atlas\e[0m $ git log --oneline --graph\n'
git -c color.ui=always --no-pager log --oneline --graph --all
printf '\n\e[32m~/atlas\e[0m $ ./atlas --check\n'
printf '  sensors   \e[32mok\e[0m\n  charts    \e[32mok\e[0m\n  settings  \e[32mok\e[0m\n\n\e[32m~/atlas\e[0m $ '
sleep 7200
'@
Remove-Item Env:GIT_AUTHOR_DATE, Env:GIT_COMMITTER_DATE
$env:HOME, $env:USERPROFILE = $saved[0], $saved[2]
$script = "$root/show.sh".Replace('\', '/')
Start-Apart $mintty "-o ConfirmExit=no -o FontHeight=12 -o ForegroundColour=220,223,228 -o BackgroundColour=24,28,36 -o Scrollbar=none -t Terminal /usr/bin/bash --norc `"$script`""
Start-Apart "$env:ProgramFiles\Git\cmd\gitk.exe" '--all' $repo
Remove-Item Env:GIT_CONFIG_NOSYSTEM
foreach ($r in 'Atlas\server.rs', 'Study\Reading list.md', 'News\Announcement.md', 'Plan\Roadmap.md', 'Talk\Atlas talk.mp4') {
    Start-Code "$root\code1" "`"$root\$(Split-Path $r)`" `"$root\$r`""
    Start-Sleep 5
}
