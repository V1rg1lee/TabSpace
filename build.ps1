# Builds TabSpace and puts the executables in this folder.
# The intermediate folder is short on purpose: the path of this project exceeds the limit of link.exe.
$ErrorActionPreference = 'Stop'
$out = Join-Path $env:TEMP 'tabspace-build'
$env:CARGO_TARGET_DIR = $out
Push-Location $PSScriptRoot
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
    if (Get-Process tabspace -ErrorAction SilentlyContinue) {
        throw 'TabSpace is running: quit it (Ctrl+Alt+Shift+Q), then run this script again.'
    }
    foreach ($name in 'tabspace', 'tabspace-cli', 'test-window', 'bench') {
        Copy-Item (Join-Path $out "release\$name.exe") $PSScriptRoot -Force
    }
    "Ready: $(Join-Path $PSScriptRoot 'tabspace.exe')"
} finally { Pop-Location }
