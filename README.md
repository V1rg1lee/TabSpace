# TabSpace

Gestionnaire d'espaces de travail pour Windows 11 : des onglets pour réunir les fenêtres de n'importe quelles
applications. Version de développement 0.1.0, usage personnel, non publiée.

Les fenêtres restent indépendantes. Rien n'est injecté, caché ni rattaché. Si TabSpace s'arrête ou plante, les
applications restent ouvertes et retrouvent leur place.

## Installer

Il faut Windows 11, Rust 1.88 ou plus récent et les outils C++ de Visual Studio. Construire, depuis ce dossier :

```powershell
powershell -ExecutionPolicy Bypass -File .\construire.ps1
```

Lancer, depuis n'importe quel dossier (si le projet est dans `Documents\TabSpace`) :

```powershell
& "$env:USERPROFILE\Documents\TabSpace\tabspace.exe"
```

Une icône apparaît près de l'horloge. Aucun droit d'administrateur, aucune installation dans Windows : pour
désinstaller, quittez TabSpace puis supprimez ce dossier. TabSpace ne démarre pas avec Windows.

## Utiliser

| Geste | Effet |
|---|---|
| `Ctrl+Alt+G`, ou clic sur l'icône | choisir les fenêtres à réunir (flèches, Espace, Entrée, Échap) |
| Clic sur un onglet, `Ctrl+Alt+→` / `Ctrl+Alt+←` | changer d'onglet |
| Glisser un onglet, `Ctrl+Alt+Maj+→` / `←` | le déplacer dans la barre |
| Glisser un onglet hors de la barre | le détacher |
| Glisser la partie vide de la barre | déplacer tout le groupe |
| Déposer une fenêtre sur la barre, ou `+` | l'ajouter au groupe |
| `×` ou clic du milieu | demander à l'application de se fermer |
| Clic droit sur un onglet | détacher, exclure l'application, dissoudre, envoyer vers un nouveau bureau |
| Clic droit sur l'icône | réglages |
| **`Ctrl+Alt+Maj+Q`** | **tout remettre en place et quitter** |

## Régler

Clic droit sur l'icône, ou fichier `etat\reglages.txt`, lu au lancement :

| Clé | Valeurs | Par défaut |
|---|---|---|
| `theme` | `systeme`, `clair`, `sombre` | `systeme` |
| `barre` | `normale` (36 px), `compacte` (28 px) | `normale` |
| `regrouper` | `applications`, `memes-fenetres`, `non` | `applications` |
| `raccourcis` | `oui`, `non` | `oui` |
| `exclure` | nom d'un programme, une ligne par programme | aucun |

`regrouper = applications` reforme un groupe avec une autre fenêtre du même programme quand la première n'existe
plus, par exemple après un redémarrage du PC. `memes-fenetres` s'en tient aux fenêtres encore ouvertes.

## Trois doigts pour changer d'onglet

À faire vous-même, TabSpace ne touche pas à ces réglages : Paramètres > Bluetooth et appareils > Pavé tactile >
Mouvements avancés. Enregistrez `Ctrl+Alt+←` et `Ctrl+Alt+→` comme raccourcis personnalisés pour trois doigts
vers la gauche et vers la droite. Laissez quatre doigts tel quel : Windows y change de bureau.

## En cas de problème

Si TabSpace plante, un second processus, le gardien, remet les fenêtres en place. Si les deux s'arrêtent, le
prochain lancement s'en charge. Pour tout rendre à la main :

```powershell
.\tabspace.exe restore
```

`etat\diagnostic.log` raconte la vie des fenêtres groupées, sans leur titre. Si une fenêtre disparaît, gardez ce
fichier : il dit si TabSpace avait demandé sa fermeture.

## Tester

Le banc clique vraiment : ne touchez ni souris ni clavier. Il attend que le PC soit au calme et refuse de cliquer
hors de ses propres fenêtres.

```powershell
powershell -ExecutionPolicy Bypass -File .\essais.ps1 rapides
```

À lancer depuis ce dossier. Autres séries : `pannes`, `groupes`, `bureaux`, `tout`.

## Lire ensuite

[État](docs/STATUS.md) · [Compatibilité](docs/COMPATIBILITY.md) · [Mesures](docs/BENCHMARKS.md) ·
[Architecture](ARCHITECTURE.md) · [Feuille de route](ROADMAP.md) · [Historique](CHANGELOG.md)
