# Run after publication, from the checkout of the published version.
# GitHub's "latest" endpoint excludes pre-releases. Never guess a future asset.
[CmdletBinding()]
param(
    [switch]$Check,
    [string]$PublishedTag,
    [switch]$RefreshMetadata
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$repo = 'V1rg1lee/TabSpace'
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
if ($version -cnotmatch '^[0-9]+\.[0-9]+\.[0-9]+(-[A-Za-z0-9.-]+)?$') { throw 'Invalid package version.' }
if ($PublishedTag -and $PublishedTag -cne "v$version") { throw "Expected publication v$version, got $PublishedTag." }
$release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases" |
    ForEach-Object { $_ } | Where-Object { !$_.draft -and $_.published_at } |
    Sort-Object published_at -Descending | Select-Object -First 1
if ($release.tag_name -cne "v$version") { throw "Newest publication is $($release.tag_name), expected v$version." }

$web = "https://github.com/$repo/releases"
$base = "$web/download/v$version"
$name = "TabSpace-$version-win-x64"
$assets = @("$name-setup.exe", "$name-portable.zip", 'SHA256SUMS.txt')
foreach ($file in $assets) {
    $asset = $release.assets | Where-Object { $_.name -ceq $file }
    if ($asset.state -ne 'uploaded' -or $asset.size -le 0 -or $asset.browser_download_url -cne "$base/$file") {
        throw "Missing or unexpected asset $file."
    }
}

# Only these exact references can change. In particular, keep benchmarks
# and any other mention of an earlier release intact.
function Get-DownloadReferences([string]$v) {
    $prefix = "$web/download/v$v"
    "href=""$web/tag/v$v"""
    "(v$v)</a>"
    "href=""$prefix/SHA256SUMS.txt"""
    foreach ($suffix in 'setup.exe', 'portable.zip') {
        $filename = "TabSpace-$v-win-x64-$suffix"
        "href=""$prefix/$filename"""
        "``$filename``"
    }
}

$files = @(Get-Item "$root\README.md") + @(Get-ChildItem "$root\docs\i18n\*\README.md" -File)
$changes = @{}
$pattern = [regex]::Escape("$web/tag/v") + '([0-9][0-9A-Za-z.+-]*)"'
$old = [regex]::Match([IO.File]::ReadAllText($files[0].FullName), $pattern).Groups[1].Value
if (!$old) { throw 'Missing release link in README.md.' }
$before = Get-DownloadReferences $old
$after = Get-DownloadReferences $version
foreach ($file in $files) {
    $text = [IO.File]::ReadAllText($file.FullName)
    $new = $text
    for ($i = 0; $i -lt $before.Count; $i++) {
        if ([regex]::Matches($text, [regex]::Escape($before[$i])).Count -ne 1) {
            throw "Check $($before[$i]) in $file."
        }
        $new = $new.Replace($before[$i], $after[$i])
    }
    if ($new -cne $text) { $changes[$file.FullName] = $new }
}
if ($Check -and $changes.Count) { throw "$($changes.Count) outdated README files." }

function Invoke-TranslationTool {
    & cargo run --locked --quiet --manifest-path "$root\Cargo.toml" --example i18n -- @args
    if ($LASTEXITCODE) { throw "Translation check failed: $args" }
}

# Never carry forward an outdated review. Only version substitutions on
# previously current pages qualify for an automatic metadata refresh.
if ($RefreshMetadata) {
    Invoke-TranslationTool check --release
}
foreach ($path in $changes.Keys) {
    [IO.File]::WriteAllText($path, $changes[$path], (New-Object Text.UTF8Encoding $false))
}
if ($RefreshMetadata -and $changes.Count) {
    foreach ($page in $files | Select-Object -Skip 1) {
        Invoke-TranslationTool acknowledge --lang $page.Directory.Name --document README.md
    }
    Invoke-TranslationTool check --release
}
Write-Output "Verified $($files.Count) README files against v$version. Updated $($changes.Count)."
