# Makes the installer of a folder that package-release.ps1 has prepared, then takes the programs out of it and compares them.
# It compiles installer/tabspace.iss, never TabSpace. See installer/README.md.
param(
    [Parameter(Mandatory)][string]$Stage,
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$To,
    [string]$Iscc,
    [string]$Script = "$PSScriptRoot\..\installer\tabspace.iss"
)
$ErrorActionPreference = 'Stop'
if (-not $Iscc) {
    $Iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" |
        Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $Iscc) { throw 'Inno Setup 6.7.3 is needed: see installer/README.md. For the archive alone, use -PortableOnly.' }

# The languages that TabSpace itself speaks, from the files that are delivered. English comes first.
$utf8 = New-Object Text.UTF8Encoding $false
$languages = 'en', 'English'
foreach ($f in Get-ChildItem "$Stage\locales\*.lang" | Where-Object Name -ne 'en.lang' | Sort-Object Name) {
    $own = [regex]::Match([IO.File]::ReadAllText($f.FullName, $utf8), '(?m)^@name = (.+?)\r?$').Groups[1].Value
    if (-not $own -or $own -match "[|']") { throw "$($f.Name): its name cannot be shown." }
    $languages += $f.BaseName, $own
}

$work = Join-Path ([IO.Path]::GetTempPath()) "tabspace-setup-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory $work | Out-Null
try {
    # Names in every alphabet: in a file, since a command line would lose some.
    $main = "$work\main.iss"
    $full = (Resolve-Path $Script).Path
    $lines = "#define Here `"$(Split-Path $full)\`"", "#define Version `"$Version`"", "#define Stage `"$((Resolve-Path $Stage).Path)`"", "#define AppLanguages `"$($languages -join '|')`"", "#include `"$full`""
    [IO.File]::WriteAllText($main, "[Setup]`r`nSourceDir=$(Split-Path $full)`r`n" + ($lines -join "`r`n") + "`r`n", (New-Object Text.UTF8Encoding $true))
    $said = & $Iscc /Q "/O$work\out" $main
    if ($LASTEXITCODE) { $said | Write-Host; throw 'The installer was not made.' }
    # A warning is a mistake: a text without a translation, a wrong path.
    if ($said -match 'Warning') { $said | Write-Host; throw 'Inno Setup gave a warning.' }

    $made = Get-Item "$work\out\*.exe"
    # Installs nothing: it writes the two programs in this folder, and ends.
    Start-Process $made.FullName "/VERYSILENT /SUPPRESSMSGBOXES `"/EXTRACT=$work\back`"" -Wait
    foreach ($p in 'tabspace.exe', 'tabspace-cli.exe') {
        if ((Get-FileHash "$work\back\$p").Hash -ne (Get-FileHash "$Stage\$p").Hash) { throw "$p is not the same in the installer." }
    }
    New-Item -ItemType Directory -Force $To | Out-Null
    Move-Item $made.FullName $To
    "Installer ready, with the same programs as the archive: $($made.Name)"
} finally {
    Remove-Item $work -Recurse -Force -Confirm:$false
}
