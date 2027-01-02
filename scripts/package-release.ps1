# Makes the portable archive and the installer from the executables that stand in a folder, without building them: what was
# tested is what is packed, the same in both. Example: scripts\package-release.ps1 -From . -To C:\releases
# A language that says it is complete and is behind English stops it: see TRANSLATING.md.
# The installer needs Inno Setup: see installer/README.md. Without it, -PortableOnly.
param(
    [Parameter(Mandatory)][string]$From,
    [Parameter(Mandatory)][string]$To,
    [switch]$PortableOnly
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$name = "TabSpace-$version-win-x64"
$To = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($To)
$zip = Join-Path $To "$name-portable.zip"
$setup = Join-Path $To "$name-setup.exe"
foreach ($f in $zip, $setup) { if (Test-Path $f) { throw "$f is already there: what was made is never replaced." } }

# Reads the texts only: this tool is not in what is delivered, and the executables are not built again.
cargo run --quiet --locked --manifest-path "$root\Cargo.toml" --example i18n -- check --release | Out-Host
if ($LASTEXITCODE) { throw 'The translations are not ready for a release: cargo run --example i18n -- check --release' }

$programs = 'tabspace.exe', 'tabspace-cli.exe'
foreach ($p in $programs) {
    # Each byte is one character: names of libraries and paths can be looked for as text.
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes((Join-Path $From $p)))
    if ($text -match 'VCRUNTIME140|api-ms-win-crt') { throw "$p needs the C runtime of Visual Studio: build it with .cargo\config.toml." }
    if ($text -match '[A-Za-z]:\\Users\\') { throw "$p holds a path of this computer." }
}
if ((& (Join-Path $From 'tabspace-cli.exe') '--version') -ne "TabSpace $version") { throw "The executables are not those of $version." }

$documents = 'README.md', 'TRANSLATING.md', 'docs/QUICKSTART.md', 'docs/INSTALL.md', 'docs/USER_GUIDE.md', 'docs/RECOVERY.md', 'docs/KNOWN-ISSUES.md', 'docs/i18n/GLOSSARY.md'
$complete = Get-ChildItem "$root\locales\*.lang" | Where-Object { $_.Name -eq 'en.lang' -or (Select-String -Path $_ -Pattern '^@state = complete$' -Quiet) }
foreach ($l in $complete) {
    $guides = "docs/i18n/$($l.BaseName)"
    if (Test-Path "$root\$guides") { $documents += Get-ChildItem "$root\$guides\*.md" | ForEach-Object { "$guides/$($_.Name)" } }
}
$files = $documents + 'LICENSE', 'THIRD-PARTY-NOTICES.txt' + ($complete | ForEach-Object { "locales/$($_.Name)" })

$work = Join-Path ([IO.Path]::GetTempPath()) "tabspace-pack-$([guid]::NewGuid().ToString('N'))"
$out = Join-Path $work $name
try {
    New-Item -ItemType Directory -Force $out, $To | Out-Null
    foreach ($p in $programs) { Copy-Item (Join-Path $From $p) $out }
    Copy-Item "$root\package\restore-windows.cmd" $out
    foreach ($f in $files) {
        $target = Join-Path $out $f
        New-Item -ItemType Directory -Force (Split-Path $target) | Out-Null
        Copy-Item (Join-Path $root $f) $target
    }
    # A link to what is not in the archive goes to GitHub, at this version.
    $utf8 = New-Object Text.UTF8Encoding $false
    $web = "https://github.com/V1rg1lee/TabSpace/blob/v$version/"
    foreach ($d in $documents) {
        $folder = Split-Path $d
        $change = {
            param($m)
            $link = $m.Groups[2].Value
            if ($link -match '^(#|[a-z]+:)') { return $m.Value }
            $path, $anchor = $link -split '#', 2
            $full = [IO.Path]::GetFullPath((Join-Path (Join-Path $out $folder) $path))
            if (Test-Path -LiteralPath $full) { return $m.Value }
            $inside = $full.Substring($out.Length + 1) -replace '\\', '/'
            $end = if ($inside -match '\.(png|gif|svg|mp4)$') { '?raw=true' } elseif ($anchor) { "#$anchor" } else { '' }
            $m.Groups[1].Value + $web + $inside + $end + $m.Groups[3].Value
        }
        $target = Join-Path $out $d
        $text = [IO.File]::ReadAllText($target, $utf8)
        # What is only true until the version is published.
        $text = [regex]::Replace($text, '(?s)<!-- before the release -->.*?<!-- end -->\r?\n(\r?\n)?', '')
        $text = [regex]::Replace($text, '(\]\()([^)\s]+)(\))', [Text.RegularExpressions.MatchEvaluator]$change)
        $text = [regex]::Replace($text, '(src(?:set)?=")([^"]+)(")', [Text.RegularExpressions.MatchEvaluator]$change)
        [IO.File]::WriteAllText($target, $text, $utf8)
    }
    # Nothing else than what was named goes in the archive.
    $extra = Get-ChildItem $out -Recurse -File | Where-Object { $_.Extension -notin '.exe', '.cmd', '.md', '.txt', '.lang' -and $_.Name -ne 'LICENSE' }
    if ($extra) { throw "Not expected in the archive: $($extra.Name -join ', ')" }
    Compress-Archive -Path $out -DestinationPath $zip -CompressionLevel Optimal
    if (-not $PortableOnly) { & "$PSScriptRoot\build-installer.ps1" -Stage $out -Version $version -To $To }

    $sums = @($zip, $setup | Where-Object { Test-Path $_ }) + ($programs | ForEach-Object { Join-Path $out $_ }) | ForEach-Object {
        '{0}  {1}' -f (Get-FileHash $_ -Algorithm SHA256).Hash.ToLower(), (Split-Path $_ -Leaf)
    }
    [IO.File]::WriteAllText((Join-Path $To 'SHA256SUMS.txt'), ($sums -join "`n") + "`n", $utf8)
    $sums
    "Ready: $To"
} finally {
    if (Test-Path $work) { Remove-Item $work -Recurse -Force -Confirm:$false }
}
