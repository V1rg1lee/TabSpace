# Exercise the release update in a fresh directory, without publishing or pushing.
param([Parameter(Mandatory)][string]$Destination)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$copy = (New-Item -ItemType Directory -Path $Destination).FullName
$tracked = git -C $root ls-files
if ($LASTEXITCODE) { throw 'Cannot list tracked files.' }
foreach ($path in $tracked) {
    $target = Join-Path $copy $path
    [void][IO.Directory]::CreateDirectory((Split-Path $target))
    [IO.File]::Copy((Join-Path $root $path), $target)
}

Push-Location $copy
try {
    $current = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $future = "$current-test.1"
    foreach ($path in 'Cargo.toml', 'Cargo.lock') {
        $text = [IO.File]::ReadAllText("$copy/$path")
        [IO.File]::WriteAllText("$copy/$path", $text.Replace("version = ""$current""", "version = ""$future"""))
    }

    # Substitute only the GitHub response. Use the actual updater and i18n tool.
    $tag = "v$future"
    $uploads = foreach ($assetName in "TabSpace-$future-win-x64-setup.exe", "TabSpace-$future-win-x64-portable.zip", 'SHA256SUMS.txt') {
        @{
            name = $assetName
            state = 'uploaded'
            size = 123
            browser_download_url = "https://github.com/V1rg1lee/TabSpace/releases/download/$tag/$assetName"
        }
    }
    function Invoke-RestMethod {
        @{ draft = $true; tag_name = 'unpublished' }
        @{ draft = $false; prerelease = $true; published_at = '2026-02-01'; tag_name = $tag; assets = $uploads }
        @{ draft = $false; published_at = '2026-01-01'; tag_name = 'older' }
    }

    $update = "$copy/scripts/update-readme-downloads.ps1"
    function Assert-Rejected([string]$expected, [scriptblock]$run) {
        try { & $run } catch {
            if ($_.Exception.Message -like $expected) { return }
            throw
        }
        throw "Expected failure: $expected"
    }
    Assert-Rejected 'Expected publication*' { & $update -PublishedTag 'older' }
    $uploads[0].state = 'new'
    Assert-Rejected 'Missing or unexpected asset*' { & $update -PublishedTag $tag }
    $uploads[0].state = 'uploaded'
    Assert-Rejected '*outdated README files*' { & $update -Check }

    $original = [IO.File]::ReadAllText("$copy/README.md")
    [IO.File]::AppendAllText("$copy/README.md", "Unreviewed change")
    Assert-Rejected 'Translation check failed*' { & $update -PublishedTag $tag -RefreshMetadata }
    if ([IO.File]::ReadAllText("$copy/README.md") -cne ($original + 'Unreviewed change')) {
        throw 'Stale content was changed.'
    }
    [IO.File]::WriteAllText("$copy/README.md", $original)
    & $update -PublishedTag $tag -RefreshMetadata
    & $update -PublishedTag $tag -Check
    foreach ($page in @(Get-Item README.md) + @(Get-ChildItem docs/i18n/*/README.md)) {
        $text = [IO.File]::ReadAllText($page.FullName)
        if (!$text.Contains("/download/$tag/TabSpace-$future-win-x64-setup.exe") -or
            !$text.Contains("/download/$tag/TabSpace-$future-win-x64-portable.zip")) { throw "Wrong links in $page." }
    }
    cargo test --locked --test locales
    if ($LASTEXITCODE) { throw 'Document checks failed.' }
} finally {
    Pop-Location
}
