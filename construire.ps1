# Construit le prototype et place tabspace.exe dans ce dossier.
# Le dossier intermédiaire est court exprès : le chemin de ce projet dépasse la limite de link.exe.
$ErrorActionPreference = 'Stop'
$sortie = Join-Path $env:TEMP 'tabspace-build'
$env:CARGO_TARGET_DIR = $sortie
Push-Location $PSScriptRoot
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'La construction a échoué.' }
    if (Get-Process tabspace -ErrorAction SilentlyContinue) {
        throw 'TabSpace est en cours : quittez-le (Ctrl+Alt+Maj+Q), puis relancez ce script.'
    }
    foreach ($nom in 'tabspace', 'cobaye', 'banc') {
        Copy-Item (Join-Path $sortie "release\$nom.exe") $PSScriptRoot -Force
    }
    "Prêt : $(Join-Path $PSScriptRoot 'tabspace.exe')"
} finally { Pop-Location }
