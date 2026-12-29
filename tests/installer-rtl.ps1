# Compile the real script in both directions. Never build or start an installer.
param([string]$Iscc)
$ErrorActionPreference = 'Stop'
if (-not $Iscc) {
    $Iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" |
        Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if (-not $Iscc) { throw 'Inno Setup 6.7.3 is required.' }
$root = Split-Path $PSScriptRoot
$here = Join-Path $root 'installer'
$utf8 = New-Object Text.UTF8Encoding $true
$names = 'en', 'English'
foreach ($file in Get-ChildItem "$root\locales\*.lang" | Where-Object Name -ne 'en.lang' | Sort-Object Name) {
    $name = [regex]::Match([IO.File]::ReadAllText($file.FullName), '(?m)^@name = (.+?)\r?$').Groups[1].Value
    if (-not $name -or $name -match "[|']") { throw "Invalid language name in $($file.Name)" }
    $names += $file.BaseName, $name
}
$temp = [IO.Path]::GetTempPath()
$work = Join-Path $temp ("tabspace-rtl-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
$main = Join-Path $work 'main.iss'
$sample = Join-Path $work 'sample.txt'
try {
    [IO.File]::WriteAllText($sample, 'Compilation only')
    foreach ($rtl in 'no', 'yes') {
        # Only the temporary wrapper changes the direction of English. Preserve the language table.
        $lines = @(
            '[Setup]'
            "SourceDir=$here"
            "#define Here `"$here\`""
            '#define Version "0.0.0-check"'
            "#define Stage `"$work`""
            "#define AppLanguages `"$($names -join '|')`""
            "#include `"$here\tabspace.iss`""
            '[LangOptions]'
            "en.RightToLeft=$rtl"
        )
        [IO.File]::WriteAllLines($main, [string[]]$lines, $utf8)
        $log = & $Iscc /O- $main
        $exitCode = $LASTEXITCODE
        if ($exitCode -ne 0 -or $log -match 'Warning' -or
            -not ($log -match 'Compiling \[Code\] section') -or
            -not ($log -match 'Skipping creating setup files, output is disabled')) {
            $log | Write-Output
            throw "Inno Setup failed with RightToLeft=$rtl."
        }
        foreach ($i in 0..($names.Count / 2 - 1)) {
            $catalog = Join-Path $here ("languages\" + $names[2 * $i] + '.isl')
            if (-not ($log -match ([regex]::Escape($catalog) + '$'))) {
                throw "Inno Setup did not load $catalog"
            }
        }
        if (Get-ChildItem -LiteralPath $work -Filter '*.exe') { throw 'Unexpected compiler output.' }
        "Inno Setup 6.7.3, RightToLeft=$rtl, $($names.Count / 2) application languages, no output."
    }
} finally {
    Remove-Item -LiteralPath $main, $sample -ErrorAction SilentlyContinue
    [IO.Directory]::Delete($work)
}
