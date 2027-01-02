<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/fr-dark.svg">
  <img src="../../images/readme/fr-light.svg" width="100%" alt="TabSpace — Des onglets pour vos applications Windows.">
</picture></p>

<p align="center"><strong>Regroupez plusieurs applications sous une même barre d’onglets, affichez-les côte à côte et déplacez vos fenêtres ensemble.</strong><br>
Gratuit et open source · Windows 11 x64 · Sans droits administrateur, sans compte et sans télémétrie.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/fr-exe.svg" alt="Télécharger l’installeur (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/fr-zip.svg" alt="Version portable (.zip)"></a>
</p>

<p align="center"><strong>Version alpha · Fichiers non signés</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Notes de version (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#configuration-requise"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Écrit en Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
TabSpace vous plaît ? Soutenez son développement avec une étoile sur GitHub.</p>

---

<p align="center"><a href="#fonctionnalités">Fonctionnalités</a> · <a href="#télécharger-tabspace">Télécharger</a> · <a href="QUICKSTART.md">Démarrage rapide</a> · <a href="USER_GUIDE.md">Guide d’utilisation</a> · <a href="KNOWN-ISSUES.md">Problèmes connus</a> · <a href="#tous-les-guides">Tous les guides</a></p>

<details>
<summary>🌐 Lire en 21 langues</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · Français · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Voir la démo complète — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Voir la démo complète</strong></a> · <em>Présentation animée, avec du son.</em></p>

Dix fenêtres ouvertes, et jamais la bonne au premier plan. TabSpace réunit celles qui vont ensemble sous une même barre, **même si elles appartiennent à des applications différentes**. Votre éditeur, son terminal et sa documentation se déplacent, changent de taille et passent d’un Espace à l’autre ensemble. Retrouvez une fenêtre par son nom ou affichez tout sur un seul écran.

- **Vos fenêtres gardent leur fonctionnement habituel.** TabSpace n’y injecte rien, ne les rattache à aucun autre programme et n’utilise pas de droits d’administrateur. Quand vous quittez TabSpace, elles retrouvent leur place.
- **TabSpace est léger.** Le programme écrit en Rust occupe 2 Mo, utilise environ 7 Mo de mémoire privée avec un groupe et n’a aucune activité mesurable au repos. [Voir les chiffres](#consommation-et-performances).
- **Tout reste sur votre ordinateur.** Aucun droit d’administrateur, aucun compte, aucun code réseau, aucune télémétrie. L’édition portable s’utilise sans installation.

> **Version alpha.** Les essais n’ont porté que sur un ordinateur. Retenez d’abord le raccourci **`Ctrl+Alt+Shift+Q`** pour remettre toutes les fenêtres en place et quitter. Consultez ensuite les [problèmes connus](KNOWN-ISSUES.md).

## Télécharger TabSpace

Il vous faut Windows 11 64 bits. Aucun droit d’administrateur ni composant supplémentaire n’est nécessaire.

Sur la [page des versions](https://github.com/V1rg1lee/TabSpace/releases), choisissez l’un des deux fichiers. Ils contiennent les mêmes programmes.

- **Programme d’installation** (`TabSpace-0.6.1-alpha.5-win-x64-setup.exe`) pour votre compte uniquement, avec raccourcis, options au choix, mises à jour qui préservent vos paramètres et désinstallation propre.
- **Édition portable** (`TabSpace-0.6.1-alpha.5-win-x64-portable.zip`) à extraire dans l’un de vos dossiers. Lancez ensuite `tabspace.exe`.

Aucun des deux fichiers n’est encore signé. Windows peut donc signaler un éditeur inconnu. Le [guide de démarrage](QUICKSTART.md) détaille chaque étape, y compris la vérification du fichier. [Choisir une édition, mettre à jour et désinstaller](INSTALL.md)

**Compilation du code source.** Installez Git, Rust 1.88 ou ultérieur et les outils C++ de Visual Studio, puis exécutez les commandes suivantes.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Une icône apparaît près de l’horloge.

## Fonctionnalités

### Des onglets pour plusieurs applications

`Ctrl+Alt+G` regroupe des fenêtres sous une même barre. Déposez une fenêtre sur la barre pour l’ajouter. Pour la retirer, faites glisser son onglet hors de la barre. Vous pouvez épingler, nommer, colorer et trier les onglets, les survoler pour afficher un aperçu ou en sélectionner plusieurs pour les déplacer ensemble. Les applications exécutées en tant qu’administrateur sont exclues. [Onglets](../../TABS.md)

![Un terminal est déposé sur la barre d’un groupe qui contient un éditeur et un historique. Une infobulle indique sa future position.](../../images/real-tabs.png)

### Vue fractionnée

Affichez deux à huit onglets d’un groupe à la fois, côte à côte, l’un au-dessus de l’autre ou dans des volets imbriqués. Faites glisser les séparateurs pour régler leur taille. Le groupe se déplace toujours d’un seul bloc. [Vue fractionnée](../../LAYOUTS.md)

![Un éditeur et un terminal côte à côte sous la même barre](../../images/real-split.png)

### Mission Control

`Ctrl+Alt+M` affiche tous les Espaces, groupes et fenêtres sur un seul écran, avec des aperçus en direct. Tapez du texte pour lancer une recherche ou faites glisser un groupe vers un autre Espace. [Utiliser Mission Control](USER_GUIDE.md#mission-control)

| Tout sur un écran | D’un Espace à l’autre |
|---|---|
| ![Mission Control avec les Espaces en haut, un groupe et une fenêtre en dessous](../../images/real-mission.png) | ![Une fenêtre en cours de déplacement vers un autre Espace. Une infobulle indique sa destination.](../../images/real-mission-drag.png) |

### Des Espaces pour chaque écran

Windows change de bureau sur tous les écrans à la fois. Avec cette option, **un écran change d’Espace tandis que l’autre conserve le sien**. Cette fonction expérimentale est désactivée par défaut. [Guide et limites](../../SCREEN-SPACES.md)

![L’écran principal est passé à l’Espace « Research ». Le second écran n’a pas changé.](../../images/real-screens.png)

|  | Bureaux Windows | Espaces par écran |
|---|---|---|
| Création | Windows crée les bureaux. TabSpace y déplace les groupes. | TabSpace crée les Espaces en parallèle des bureaux Windows. |
| Changement | Tous les écrans à la fois | Un seul écran, ou tous si vous les liez |
| Accès | Quatre doigts, `Win+Ctrl+arrows`, Vue des tâches | Mission Control, palette, raccourcis ou gestes de votre choix |
| Barre des tâches et Alt+Tab de Windows | Affichent les fenêtres du bureau actuel | Affichent toutes les fenêtres. Sélectionnez-en une pour accéder à son Espace. |

### Profils de travail

Enregistrez sous un nom les groupes, les emplacements et les dispositions d’un projet pour les restaurer plus tard. TabSpace indique d’abord ce qui va changer de place et ne lance les applications manquantes qu’à votre demande. Aucune fenêtre ne se ferme. Vous pouvez annuler la restauration. [Profils de travail](../../WORKSPACES.md)

![Aperçu de la restauration avant tout déplacement](../../images/real-workspace.png)

### Tout au clavier

`Ctrl+Alt+P` recherche par nom les commandes, les onglets, les groupes, les Espaces et les profils de travail. `Ctrl+Alt+S` permet de passer d’un groupe ou d’une fenêtre à l’autre. Tous les raccourcis sont modifiables. Les scripts disposent d’une [interface en ligne de commande](../../CLI.md). [Commandes](../../COMMANDS.md)

| Palette de commandes | Raccourcis |
|---|---|
| ![La palette de commandes retrouve un profil de travail par son nom](../../images/real-palette.png) | ![Page de modification des raccourcis clavier](../../images/shortcuts-light.png) |

### Fonctions facultatives

Ces fonctions sont désactivées par défaut. Un bouton permet de revenir sur chaque choix.

- **`Alt+Tab` par groupe** et **un bouton par groupe dans la barre des tâches**. [Guide](../../INTEGRATION.md)
- **Coins et bords de l’écran, gestes de la souris**. [Commandes à la souris](../../INPUTS.md), [pavé tactile](../../GESTURES.md)
- **Règles** pour les nouvelles fenêtres, par exemple « Les terminaux rejoignent le groupe *Development* ». [Règles](../../WORKSPACES.md)
- **Un Espace dédié au plein écran**, y compris pour les machines virtuelles. **Les essais se limitent à une simulation**, sans machine virtuelle réelle. [Détails](../../VIRTUAL-MACHINES.md)

## Quatre termes à connaître

|  |  |
|---|---|
| **Onglet** | Une fenêtre représentée dans une barre |
| **Groupe** | Des fenêtres réunies sous une même barre et qui se déplacent ensemble |
| **Espace** | Le lieu où se trouvent les groupes et les fenêtres, sur un bureau Windows ou dans un [Espace propre à un écran](../../SCREEN-SPACES.md) |
| **Profil de travail** | Un fichier qui décrit une configuration enregistrée sous un nom pour la restaurer plus tard. Il ne contient aucune fenêtre. |

## En cas de problème

Pour afficher un onglet, TabSpace place les autres fenêtres du groupe **juste en dehors des écrans**. Elles restent ouvertes, sans être réduites ni masquées. Voici comment elles retrouvent leur place.

|  |  |
|---|---|
| Vous quittez TabSpace ou appuyez sur `Ctrl+Alt+Shift+Q` | Toutes les fenêtres reviennent. |
| TabSpace se ferme inopinément | Un second processus, le gardien, remet les fenêtres en place en quelques secondes. |
| Les deux processus s’arrêtent au même instant | Des fenêtres peuvent rester hors écran **jusqu’à ce que** vous double-cliquiez sur `restore-windows.cmd` ou relanciez TabSpace. |

Ces scénarios ont été testés sur un seul ordinateur avec des fenêtres créées à cet effet. Ces essais ne garantissent pas le résultat sur votre ordinateur. Enregistrez votre travail comme d’habitude. [Récupération pas à pas](RECOVERY.md)

## Consommation et performances

Mesures du 28 décembre 2026 sur un seul ordinateur avec un groupe de trois fenêtres. Deux essais par programme, à tour de rôle.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Mémoire privée | 6,7 / 6,8 Mo | 39,1 / 39,4 Mo |
| Du clic sur un onglet à l’activation de la fenêtre, médiane | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Du clic sur un onglet à l’affichage à l’écran, médiane | 45,7 / 45,7 ms | 177 / 175 ms |
| Écart entre les volets lors d’un déplacement par la barre de titre d’un volet en vue fractionnée, 95e centile | 22 / 22 px | **14 / 14 px** |

Ces chiffres demandent quelques précautions. Ils concernent une version antérieure. La version 0.6.1-alpha.5 a été [comparée uniquement à la précédente](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), avec d’autres écrans (6,9 Mo, 62,1 ms avant affichage). [WindowTabs](https://github.com/leafOfTree/WindowTabs) propose des fonctions absentes de TabSpace et sa consommation mémoire inclut l’environnement d’exécution .NET. Les résultats varient selon l’ordinateur. [Méthode et résultats détaillés](../../BENCHMARKS.md)

## Tous les guides

| Utiliser TabSpace |  |
|---|---|
| Premiers pas | [Démarrage rapide](QUICKSTART.md) · [Installation, mise à jour et désinstallation](INSTALL.md) · [Guide d’utilisation](USER_GUIDE.md) · [Récupération](RECOVERY.md) · [Problèmes connus](KNOWN-ISSUES.md) |
| Organisation | [Onglets](../../TABS.md) · [Vue fractionnée](../../LAYOUTS.md) · [Profils de travail et règles](../../WORKSPACES.md) · [Espaces par écran](../../SCREEN-SPACES.md) · [Machines virtuelles](../../VIRTUAL-MACHINES.md) |
| Commandes | [Commandes](../../COMMANDS.md) · [Raccourcis, coins et bords](../../INPUTS.md) · [Pavé tactile](../../GESTURES.md) · [Sélecteur, Alt+Tab et barre des tâches](../../INTEGRATION.md) · [Ligne de commande](../../CLI.md) |

| Le projet |  |
|---|---|
| Avancement | [État du projet](../../STATUS.md) · [Compatibilité](../../COMPATIBILITY.md) · [Mesures](../../BENCHMARKS.md) · [Prêt pour une version alpha ?](../../READINESS.md) |
| Fonctionnement | [Architecture](../../../ARCHITECTURE.md) · [Format des profils de travail](../../PROFILES.md) |
| Évolution | [Feuille de route](../../../ROADMAP.md) · [Historique des modifications](../../../CHANGELOG.md) |

## Participer

[Une étoile sur GitHub aide aussi à faire connaître TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Signaler un problème ou proposer une idée](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Contribuer, compiler et tester](../../../CONTRIBUTING.md) · [Signaler un problème de sécurité](../../../SECURITY.md)

**Traduire TabSpace.** L’interface de référence est en anglais. Pour ajouter une langue, un seul fichier texte suffit, sans compilation. [Guide de traduction](../../../TRANSLATING.md)

## Licence

La licence [MIT](../../../LICENSE) autorise l’utilisation, la modification et la redistribution du logiciel à condition de conserver la mention de droits d’auteur. Aucune garantie n’est fournie. [Mentions relatives aux composants tiers inclus dans les exécutables](../../../THIRD-PARTY-NOTICES.txt).
