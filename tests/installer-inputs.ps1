# What tests/installer.ps1 needs: the archive and the installer as they are delivered, the same under a later version, and one
# with an invented text for every planned language. Installs nothing. English may be ahead of its translations between two releases:
# the languages that are behind are then left out of this trial, never of a check.
param([Parameter(Mandatory)][string]$Built, [Parameter(Mandatory)][string]$To)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$utf8 = New-Object Text.UTF8Encoding $false
$Built = (Resolve-Path $Built).Path
$said = cargo run --quiet --locked --manifest-path "$root\Cargo.toml" --example i18n -- status --json | Out-String | ConvertFrom-Json
$behind = @($said.languages | Where-Object { -not $_.ready } | ForEach-Object language)
$project = $root
if ($behind) {
    "Left out of this trial, since they are not ready for a release: $($behind -join ', ')"
    $project = "$To\project"
    foreach ($f in git -C $root -c core.quotepath=off ls-files) {
        New-Item -ItemType Directory -Force (Split-Path "$project\$f") | Out-Null
        Copy-Item -LiteralPath "$root\$f" "$project\$f"
    }
    foreach ($code in $behind) {
        "locales\$code.lang", "locales\reviewed\$code.txt", "installer\languages\$code.isl", "docs\i18n\$code" | ForEach-Object { "$project\$_" } |
            Where-Object { Test-Path $_ } | Remove-Item -Recurse
    }
    $readme = [IO.File]::ReadAllText("$project\README.md", $utf8)
    $readme = [regex]::Replace($readme, '(?s)(<!-- languages.*?-->).*?(<!-- end of the languages -->)', "`$1`n`$2")
    [IO.File]::WriteAllText("$project\README.md", $readme, $utf8)
}
& "$project\scripts\package-release.ps1" -From $Built -To "$To\real"
Expand-Archive "$To\real\*-portable.zip" "$To\stage"
$stage = (Get-ChildItem "$To\stage" -Directory)[0].FullName
& "$root\scripts\build-installer.ps1" -Stage $stage -Version '0.6.2-later' -To "$To\next"

Copy-Item "$root\installer" "$To\installer" -Recurse
New-Item -ItemType Directory "$To\assets" | Out-Null
Copy-Item "$root\assets\tabspace.ico" "$To\assets"
$english = [IO.File]::ReadAllText("$root\installer\languages\en.isl", $utf8)
$names = [ordered]@{ fr = 'Français'; 'zh-CN' = '简体中文'; ja = '日本語'; de = 'Deutsch'; es = 'Español'; 'pt-BR' = 'Português (Brasil)'; ko = '한국어'; nl = 'Nederlands'; 'zh-TW' = '繁體中文' }
foreach ($code in $names.Keys) {
    # A third longer than English, with the letters of the language.
    $text = [regex]::Replace($english, '(?m)^(\w+)=(.*?)(\r?)$', { param($m) $v = $m.Groups[2].Value; "$($m.Groups[1].Value)=$v $($names[$code] * [Math]::Max(1, [int]($v.Length / 3 / $names[$code].Length)))$($m.Groups[3].Value)" })
    [IO.File]::WriteAllText("$To\installer\languages\$code.isl", $text, $utf8)
    [IO.File]::WriteAllText("$stage\locales\$code.lang", "@format = 1`n@code = $code`n@name = $($names[$code])`n", $utf8)
}
& "$root\scripts\build-installer.ps1" -Stage $stage -Version '0.6.1-speaking' -To "$To\speaking" -Script "$To\installer\tabspace.iss"
