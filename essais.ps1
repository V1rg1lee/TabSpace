# Lance une série de scénarios, un par un : ils partagent la souris et l'écran.
param([ValidateSet('rapides', 'pannes', 'groupes', 'bureaux', 'tout')][string]$serie = 'rapides')
$banc = Join-Path $PSScriptRoot 'banc.exe'
if (-not (Test-Path $banc)) { throw 'Lancez construire.ps1 d''abord.' }
if (Get-Process tabspace -ErrorAction SilentlyContinue) { throw 'Quittez TabSpace (Ctrl+Alt+Maj+Q) avant les essais.' }
# Un état à part : les groupes et les réglages de l'utilisateur ne servent pas aux essais.
$env:TABSPACE_DIR = Join-Path $env:TEMP 'tabspace-essais'
$series = [ordered]@{
    rapides = 'onglets', 'deplacer', 'agrandir', 'reduire', 'detacher', 'fermer', 'croix', 'clavier', 'compacte'
    pannes  = 'plantage', 'double-plantage', 'gardien', 'gardien-tardif', 'journal-perime', 'application-tuee', 'cachee', 'reductions', 'quitter'
    groupes = 'memoire', 'fin-session', 'exclusion', 'recouvert', 'difficiles', 'ecrans', 'affichage', 'rapide', 'latence', 'selecteur', 'dialogues', 'auxiliaire'
    bureaux = 'bureaux', 'plantage-bureaux', 'geste', 'ancrage', 'win-d', 'panneau'
}
$liste = if ($serie -eq 'tout') { $series.Values | ForEach-Object { $_ } } else { $series[$serie] }
$env:BANC_PATIENCE = '300'
$rates = 0
foreach ($nom in $liste) {
    & $banc $nom | Out-Host
    if ($LASTEXITCODE -ne 0) { $rates++ }
}
"$($liste.Count - $rates) scénario(s) réussi(s) sur $($liste.Count)"
exit $rates
