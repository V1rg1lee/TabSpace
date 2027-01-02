# Run after publication, from the checkout of the published version.
# GitHub's "latest" endpoint excludes pre-releases. Never guess a future asset.
[CmdletBinding()]
param([switch]$Check)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$repo = 'V1rg1lee/TabSpace'
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
if (!$version) { throw 'Missing package version.' }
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

# Validate every page before writing any. Leave historical benchmark versions alone.
$files = @(Get-Item "$root\README.md") + @(Get-ChildItem "$root\docs\i18n\*\README.md" -File)
$changes = @{}
foreach ($file in $files) {
    $text = [IO.File]::ReadAllText($file.FullName)
    $pattern = [regex]::Escape("$web/tag/v") + '([0-9][0-9A-Za-z.+-]*)"'
    $old = [regex]::Match($text, $pattern).Groups[1].Value
    if (!$old) { throw "No release link in $file." }
    $new = $text.Replace("$web/tag/v$old""", "$web/tag/v$version""").Replace("(v$old)", "(v$version)")
    $new = $new.Replace("$web/download/v$old/", "$base/").Replace("TabSpace-$old-win-x64-", "$name-")
    foreach ($expected in @("href=""$web/tag/v$version""", "(v$version)</a>") + @($assets | ForEach-Object { "href=""$base/$_""" })) {
        if ([regex]::Matches($new, [regex]::Escape($expected)).Count -ne 1) { throw "Check $expected in $file." }
    }
    foreach ($archive in $assets[0..1]) {
        if (!$new.Contains(([char]96 + $archive + [char]96))) { throw "Missing filename $archive in $file." }
    }
    if ($new -cne $text) { $changes[$file.FullName] = $new }
}
if ($Check -and $changes.Count) { throw "$($changes.Count) outdated README files." }
foreach ($path in $changes.Keys) {
    [IO.File]::WriteAllText($path, $changes[$path], (New-Object Text.UTF8Encoding $false))
}
Write-Output "Verified $($files.Count) README files against v$version. Updated $($changes.Count)."
