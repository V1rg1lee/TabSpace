# TabSpace : prototype jetable d'onglets universels

Réunit des fenêtres d'applications différentes sous une même barre d'onglets. Les fenêtres restent
indépendantes : rien n'est injecté, reparenté ni caché.

## Essayer

Dans PowerShell, depuis ce dossier :

```powershell
.\tabspace.exe
```

Une icône apparaît près de l'horloge. Ensuite :

| Geste | Effet |
|---|---|
| `Ctrl+Alt+G`, ou clic sur l'icône | choisir les fenêtres à réunir |
| Clic sur un onglet, `Ctrl+Alt+→` / `Ctrl+Alt+←` | changer d'onglet |
| Glisser la partie vide de la barre | déplacer tout le groupe |
| Glisser un onglet dans la barre / hors de la barre | réordonner / détacher |
| Déposer une fenêtre sur la barre, ou `+` | l'ajouter au groupe |
| `×` ou clic du milieu | demander à l'application de se fermer |
| Clic droit sur un onglet | détacher, envoyer le groupe vers un nouveau bureau, dissoudre |
| **`Ctrl+Alt+Maj+Q`** | **tout remettre en place et quitter** |

Trois doigts pour changer d'onglet, sans programme supplémentaire : Paramètres > Bluetooth et appareils >
Pavé tactile > Mouvements avancés, puis enregistrer `Ctrl+Alt+←` et `Ctrl+Alt+→` comme raccourcis
personnalisés pour trois doigts à gauche et à droite. Laissez quatre doigts tel quel.

## En cas de problème

Si le prototype plante, un second processus, le gardien, remet les fenêtres en place. Si les deux
s'arrêtent, le prochain lancement s'en charge. Pour le faire sans rien lancer d'autre :

```powershell
.\tabspace.exe restore
```

Le journal est dans `etat\`. Il ne contient aucun titre de fenêtre.

## Construire

Il faut Rust 1.88 ou plus récent et les outils C++ de Visual Studio.

```powershell
powershell -ExecutionPolicy Bypass -File .\construire.ps1
```

## Tester

Le banc clique vraiment avec la souris : n'y touchez pas pendant ce temps. Il attend six secondes
d'inactivité, et s'arrête si un clic devait toucher une autre fenêtre que les siennes.

```powershell
.\banc.exe onglets deplacer agrandir reduire detacher recouvert
```

Autres scénarios : `quitter plantage double-plantage application-tuee fermer difficiles ecrans rapide
latence selecteur dialogues auxiliaire bureaux plantage-bureaux geste`.

**Ne redémarrez pas l'Explorateur tant que le dock de RustyFiles tourne** : il ne revient pas seul.
Voir le rapport.
