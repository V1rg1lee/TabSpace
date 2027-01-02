<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Guide d’utilisation

Retrouvez ici les actions à la souris et au clavier ainsi que les paramètres. Pour commencer, consultez le [guide de démarrage](QUICKSTART.md). En cas de problème, consultez le [guide de récupération](RECOVERY.md).

**Vous débutez ?** TabSpace propose une visite à son premier démarrage. Pour la refaire : icône près de l’horloge > **Paramètres** > **Général** > **Suivre la visite**.

## Onglets et groupes

| Action | Effet |
|---|---|
| **`Ctrl+Alt+P`** | Ouvrir la [palette de commandes](#commandes-et-raccourcis). Tapez l’action ou la destination souhaitée. |
| `Ctrl+Alt+G` | Choisir les fenêtres à regrouper (flèches, Space, Enter, Escape)  |
| `Ctrl+A` | Dans le sélecteur, sélectionner toutes les fenêtres admissibles de la liste, même hors de la zone visible. Un clic ou la touche Space permet d’en désélectionner une. |
| Double-cliquer sur une partie vide de la barre d’onglets | Agrandir le groupe ou rétablir sa taille précédente |
| Laisser le pointeur sur le bouton d’agrandissement de la barre | Choisir une place pour tout le groupe, parmi les dispositions de Windows 11 ou celles de TabSpace. `Shift` maintenu avant affiche les autres |
| Clic sur un onglet, `Ctrl+Alt+→` / `Ctrl+Alt+←` | Changer d’onglet |
| Faire glisser un onglet, `Ctrl+Alt+Shift+→` / `←` | Le déplacer dans la barre |
| Déposer un onglet sur **une autre barre** | Le transférer dans ce groupe |
| Déposer un onglet sur **la barre de titre d’une fenêtre seule** | Créer un groupe avec cette fenêtre |
| Maintenir un onglet sur sa propre fenêtre, près d’un bord | Activer la [vue fractionnée](../../LAYOUTS.md) pour voir plusieurs onglets à la fois |
| Déposer un onglet **ailleurs** | Rendre à la fenêtre son indépendance et sa taille d’origine |
| Faire glisser la barre de titre de la fenêtre ou une partie vide de la barre d’onglets | Déplacer tout le groupe |
| Déposer un groupe sur une autre barre | Fusionner les deux groupes |
| Déposer une fenêtre sur une barre ou utiliser `+` | L’ajouter au groupe à l’endroit indiqué |
| `Escape` ou clic droit pendant un glisser-déposer | Annuler sans rien changer |
| Double-clic sur le nom du groupe | Le renommer (la première fois, faites un clic droit sur un onglet) |
| Survol d’un onglet inactif | Afficher un aperçu de sa fenêtre |
| Flèche au bout d’une barre pleine, `Ctrl+Alt+↓` | Afficher la liste des onglets. La molette fait défiler la barre. |
| `×` ou clic du milieu | Demander à l’application de fermer la fenêtre |
| Faire glisser la partie vide de la barre vers le bord supérieur, gauche ou droit de l’écran | Agrandir le groupe ou l’ancrer sur la moitié correspondante |
| `Ctrl`+clic, `Shift`+clic | Sélectionner plusieurs onglets à déplacer, épingler ou fermer ensemble |
| Double-clic sur un onglet | Le nommer |
| Clic droit sur `+` | Ouvrir une application dans le groupe |
| Cliquer sur `…` | les actions principales du groupe : détacher une fenêtre, nommer, trier, agrandir, dissoudre |
| Clic droit sur des onglets sélectionnés > *Pile d’onglets* | Les réunir sous un seul nom : une [pile](../../TABS.md#stacks-tabs-folded-into-one). Cliquez sur le nom pour la replier ou la déplier |
| Survol d’un onglet en faisant glisser un fichier | Afficher la fenêtre pour y déposer le fichier. Sur l’onglet d’une fenêtre de l’Explorateur, le fichier peut être [lâché aussitôt](../../TABS.md#carry-a-file-to-a-tab) |
| Clic droit sur un onglet | Accéder aux autres options (épinglage, couleur, tri, fermeture multiple, position et taille de la barre, maintien au premier plan, Espaces…) |
| **`Ctrl+Alt+M`** ou menu de l’icône | Ouvrir [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | Ouvrir le [sélecteur](../../INTEGRATION.md) avec les groupes et fenêtres les plus récents en premier |
| `Ctrl+Alt+↑` ou menu de l’icône | Afficher la liste des Espaces |
| Clic droit sur l’icône | Accéder aux [profils de travail et règles](../../WORKSPACES.md) et aux paramètres, restaurer le dernier groupe dissous |
| **`Ctrl+Alt+Shift+Q`** | **Tout restaurer et quitter** |

**[Guide complet des onglets](../../TABS.md)** · [Vue fractionnée](../../LAYOUTS.md)

| Aperçu au survol d’un onglet | Dépôt sur une autre barre |
|---|---|
| ![Aperçu d’un onglet en arrière-plan](../../images/preview-dark.png) | ![Un onglet passe d’un groupe à l’autre. Une infobulle indique sa future position.](../../images/move-dark.png) |

Pendant le déplacement, une infobulle suit le pointeur et indique ce qui se passera au dépôt. Rien ne change avant que vous relâchiez le bouton.

Quand vous déplacez ou redimensionnez un groupe, seule la fenêtre active reste à l’écran. Les autres attendent hors des écrans. Avec une ombre unique autour du groupe, comme au départ, elles y attendent en permanence.

## Vocabulaire

|  |  |
|---|---|
| **Onglet** | Une fenêtre représentée dans une barre |
| **Groupe** | Des fenêtres réunies sous une même barre et qui se déplacent ensemble |
| **Pile** | Des onglets d’un groupe réunis sous un même nom |
| **Espace** | Le lieu où se trouvent les groupes et les fenêtres. Il peut s’agir d’un bureau virtuel Windows ou, si vous activez [cette option](../../SCREEN-SPACES.md), d’un des Espaces créés par TabSpace pour chaque écran. |
| **Profil de travail** | Un fichier qui décrit une configuration enregistrée sous un nom pour la [restaurer plus tard](../../WORKSPACES.md). Il ne contient aucune fenêtre. |

## Mission Control

`Ctrl+Alt+M` rassemble tout sur un écran. En haut figurent les Espaces. En dessous figurent les groupes de l’Espace sélectionné, leurs onglets et les fenêtres sans groupe. Les aperçus sont en direct.

![Mission Control avec les Espaces en haut, un groupe de deux onglets visibles et une fenêtre en dessous](../../images/real-mission.png)

| Action | Effet |
|---|---|
| Taper du texte | Rechercher dans tous les Espaces par application, titre, groupe ou Espace. `Enter` ouvre le premier résultat. |
| Flèches, `Tab`, `Enter` | Choisir un Espace, une vignette ou un onglet, puis y accéder |
| Clic sur un Espace | Voir son contenu sans y accéder. Un second clic permet d’y accéder. |
| Clic sur une vignette ou un onglet | Accéder à la fenêtre sur son Espace |
| Faire glisser un groupe sur un Espace ou sur `+` | Le déplacer vers cet Espace ou vers un nouvel Espace |
| Faire glisser un onglet ou une fenêtre sur un groupe, une fenêtre, un Espace ou une zone vide | Rejoindre un groupe, en créer un, changer d’Espace ou quitter le groupe |
| Survol d’un Espace pendant un glisser-déposer | Afficher ses vignettes pour déposer l’élément sur l’une d’elles |
| Faire glisser un onglet dans sa vignette, `Ctrl+←` / `Ctrl+→` | Réorganiser les onglets |
| Faire glisser un groupe sur un autre groupe ou une fenêtre | Les réunir |
| `Ctrl+S`, `Ctrl+O` | Enregistrer l’Espace sélectionné comme [profil de travail](../../WORKSPACES.md) ou ouvrir les profils de travail |
| `Ctrl`+clic, `Shift`+clic, `Space` | Sélectionner plusieurs fenêtres pour les déplacer ensemble |
| Clic droit sur un onglet, `Shift+F2` | Ouvrir le menu de l’onglet ou le nommer |
| `F2`, deux pressions sur `Delete` | Renommer un Espace ou un groupe, ou supprimer un Espace uniquement s’il est vide et non affiché |
| `Escape` | Annuler le déplacement, puis effacer la recherche, puis fermer sans rien modifier |

| Déplacer une fenêtre vers un autre Espace | Fusionner deux groupes |
|---|---|
| ![Une fenêtre en cours de déplacement vers un autre Espace. Une infobulle indique sa destination.](../../images/real-mission-drag.png) | ![Un groupe déposé sur un autre](../../images/mission-control-join-light.png) |

Mission Control s’ouvre sur l’écran du pointeur et cesse toute activité à la fermeture. Si une application interdit la capture d’écran, son icône remplace l’aperçu. Elle s’ouvre comme les autres. Pour ouvrir Mission Control avec trois doigts, consultez le [guide des gestes](../../GESTURES.md).

## Commandes et raccourcis

- La palette recherche les commandes, les onglets ouverts, les groupes, les Espaces et les profils de travail enregistrés. [Toutes les commandes](../../COMMANDS.md).
- Dans le menu de l’icône, **Paramètres** > **Raccourcis clavier** permet de modifier les raccourcis ou d’en attribuer à un profil de travail, un Espace ou un groupe. Les conflits sont signalés avant l’enregistrement.
- **Paramètres** > **Coins, bords et gestes** permet de choisir les commandes à déclencher avec la souris et les applications exemptées. Tout est désactivé par défaut. [Guide](../../INPUTS.md).
- Dans un terminal ou un script, pendant que TabSpace fonctionne, utilisez `.\tabspace-cli.exe tabs next`. [Ligne de commande](../../CLI.md).

## Espaces

Les gestes à quatre doigts, `Win+Ctrl+arrows` et la Vue des tâches fonctionnent comme d’habitude. Les groupes et les barres suivent. Dans la liste, accédez à un Espace avec les flèches et Enter, un chiffre ou un clic. `F2` permet de le renommer. La dernière ligne crée un Espace.

Un groupe déplacé conserve ses fenêtres, son nom, sa position et l’onglet actif. Vous restez dans votre Espace, sauf si vous modifiez `follow-moved-group`. Une fenêtre déplacée depuis la Vue des tâches quitte son groupe. Une fenêtre visible sur tous les bureaux ne peut pas suivre le groupe et le quitte aussi.

TabSpace ne crée, ne renomme ou ne quitte un bureau qu’à votre demande. Seul Mission Control peut en supprimer un dans TabSpace, à condition qu’il soit vide. Ces fonctions utilisent des interfaces non documentées de Windows. Si une mise à jour les rend inopérantes, le déplacement de groupes entre bureaux et la création de bureaux deviennent indisponibles. Les onglets continuent de fonctionner.

Pour attribuer des Espaces à chaque écran, consultez le guide [Espaces par écran](../../SCREEN-SPACES.md). Cette option est désactivée par défaut.

## Paramètres

Faites un clic droit sur l’icône ou modifiez le fichier `state\settings.txt`, lu au démarrage.

| Clé | Valeurs | Valeur par défaut |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (survolez la ligne fine pour afficher la barre) | `never` |
| `bar-width` | Largeur des barres latérales, de 120 à 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Bouton Fermer* (**Paramètres** > **Groupes**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Dispositions au survol du bouton Agrandir* | `windows` |
| `folder-drops` | `yes`, `no`: [Déposer des fichiers sur l’onglet d’un dossier](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes` : chaque onglet garde sa propre taille, et le groupe prend celle de l’onglet affiché ; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (après le dernier onglet, revenir au premier), `no` | `yes` |
| `follow-moved-group` | `yes` (suivre le groupe vers son nouvel Espace), `no` | `no` |
| `restore-spaces` | `yes` (au démarrage, replacer dans son Espace tout groupe trouvé ailleurs), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (écran où s’ouvre Mission Control) | `pointer` |
| `animations` | `yes`, `no` (désactivées aussi si Windows n’affiche aucune animation) | `yes` |
| `language` | `en`, `system` ou le code d’un fichier du dossier `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Un raccourci comme `Ctrl+Alt+Right` ou `Win+F6`, ou `none` | Voir [plus haut](#onglets-et-groupes) |
| `palette` | Idem | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Idem | `none` |
| `tab-keys` | Par exemple `Ctrl+Win` avec un chiffre de 1 à 9 pour accéder à l’onglet correspondant, ou `none` | `none` |
| `color` | `program.exe blue`, une ligne par programme | Aucune |
| `exclude` | Nom d’un programme à ne jamais regrouper, une ligne par programme | Aucun |
| `bar-theme`, `saved-theme`, `snap-layout` | **Paramètres** > **Thèmes de la barre d’onglets** ; **Paramètres** > **Apparence** > **Dispositions personnalisées** | Aucun |
| `switcher`, `alt-tab`, `taskbar-groups`… | Voir [Intégration](../../INTEGRATION.md#in-the-settings-file) | Désactivés sauf le sélecteur |
| `screen-spaces`… | Voir [Espaces par écran](../../SCREEN-SPACES.md#in-the-settings-file) | Désactivés |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | Voir [Commandes à la souris](../../INPUTS.md#in-the-settings-file) | Désactivés |

Windows produit les aperçus directement à partir de la fenêtre en cours d’utilisation. TabSpace ne reçoit jamais l’image et ne l’enregistre donc nulle part. Aucun aperçu ne s’affiche si la fenêtre interdit les captures d’écran.

Avec `regroup = applications`, le groupe se reforme avec une autre fenêtre du même programme quand la première n’existe plus, par exemple après un redémarrage du PC. Avec `same-windows`, seules les fenêtres encore ouvertes sont acceptées.

**Mise à niveau depuis la version 0.1.0**. TabSpace lit une seule fois les paramètres et les groupes dans `etat\` et les copie dans `state\` sous des noms anglais. L’ancien dossier reste en place pour permettre de continuer à utiliser la version 0.1.0. Voir [Architecture](../../../ARCHITECTURE.md#data-of-version-010).

## Changer d’onglet avec trois doigts

TabSpace ne modifie pas les paramètres de Windows. Pour configurer ce geste, ouvrez Paramètres > Bluetooth et appareils > Pavé tactile > Gestes avancés. Enregistrez `Ctrl+Alt+→` pour un balayage vers la gauche et `Ctrl+Alt+←` pour un balayage vers la droite. Conservez les gestes à quatre doigts, que Windows utilise pour changer de bureau. Consultez le [guide des gestes](../../GESTURES.md) pour connaître les étapes et les limites.
