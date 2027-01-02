<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Récupération

Pour afficher un onglet, TabSpace déplace les autres fenêtres du groupe juste en dehors des écrans. Elles restent des fenêtres ordinaires et leurs applications continuent de fonctionner si TabSpace s’arrête. Une fenêtre hors écran reste toutefois invisible tant qu’elle n’a pas été ramenée. TabSpace s’en charge quand vous quittez le programme. En cas de plantage, un second processus, le gardien, prend le relais. Voici comment procéder si cela ne suffit pas.

## Procédez dans cet ordre

|  | Action | Résultat |
|---|---|---|
| 1 | **`Ctrl+Alt+Shift+Q`** | Toutes les fenêtres retrouvent leur place et TabSpace se ferme. |
| 2 | Icône près de l’horloge > **Tout restaurer et quitter** | Même résultat. |
| 3 | Menu Démarrer > **Restaurer mes fenêtres (TabSpace)** si vous avez installé le programme, double-clic sur **`restore-windows.cmd`** dans son dossier ou exécution de `.\tabspace.exe restore` | Même résultat, depuis l’extérieur de TabSpace. Si TabSpace ne fonctionne plus ou ne répond pas dans les trois secondes, la restauration utilise le journal de récupération. |
| 4 | Terminez `tabspace.exe` dans le Gestionnaire des tâches (`Ctrl+Shift+Esc`). | Le gardien remet les fenêtres en place en quelques secondes. |
| 5 | Relancez `tabspace.exe`, puis quittez le programme. | Au démarrage, TabSpace restaure les fenêtres restées hors écran après un arrêt anormal. |

Si seules les fenêtres des autres Espaces d’un écran sont invisibles, choisissez l’icône > **Afficher toutes les fenêtres des Espaces**. TabSpace continue de fonctionner.

## Une fenêtre reste hors écran

Avec Windows seul, sans TabSpace, procédez comme suit.

1. Sélectionnez la fenêtre avec `Alt+Tab` ou cliquez sur son bouton dans la barre des tâches.
2. Utilisez `Win+Shift+←` ou `Win+Shift+→` pour déplacer la fenêtre active vers un autre écran. Utilisez `Win+↑` pour l’agrandir.
3. Vérifiez avec `Win+Tab` si elle se trouve sur un autre bureau.

Une application dont le programme s’est arrêté disparaît de la barre des tâches. Elle s’est fermée d’elle-même. TabSpace ne ferme une fenêtre qu’à votre demande.

## Après un redémarrage de l’ordinateur

Comme d’habitude, les anciennes fenêtres ont disparu. Vos groupes se reforment à l’ouverture des mêmes applications. Pour l’éviter, indiquez `regroup = no` dans `state\settings.txt`.

## L’installation ou la désinstallation s’est interrompue

Aucune modification n’a lieu tant que TabSpace ne s’est pas fermé et que toutes les fenêtres n’ont pas retrouvé leur place. Le message indique ce qui bloque.

1. **TabSpace est toujours en cours d’exécution.** Suivez les étapes 1, 2 et 4 ci-dessus, puis réessayez.
2. **Certaines fenêtres n’ont peut-être pas retrouvé leur place.** Suivez l’étape 3 ou 5, puis réessayez. Si le message revient, vérifiez vos fenêtres comme indiqué plus haut. Si elles sont toutes là, renommez `state\journal.txt`, puis réessayez.

Ne supprimez pas le dossier de TabSpace tant qu’une fenêtre reste hors écran. Il contient les outils pour la récupérer.

## Si les paramètres empêchent le démarrage

1. Quittez TabSpace.
2. Renommez le dossier `state` situé à côté de `tabspace.exe`. Au prochain démarrage, TabSpace en créera un nouveau avec les paramètres par défaut.
3. L’ancien dossier conserve vos groupes, vos règles et vos profils de travail (`state\profiles`). Recopiez les éléments dont vous avez besoin.

TabSpace ignore les lignes endommagées dans les paramètres ou les fichiers de langue. Elles n’empêchent pas le démarrage.

## Rendre la main à Windows

| Option désactivée par défaut | Où la désactiver |
|---|---|
| Alt+Tab ouvre le sélecteur, groupes dans la barre des tâches | Icône > **Paramètres** > **Sélecteur et Windows** > **Rendre la main à Windows** |
| Chaque écran a ses propres Espaces | Icône > **Paramètres** > **Espaces** |
| Coins, bords et gestes | Icône > **Paramètres** > **Coins, bords et gestes** |
| Démarrer avec Windows | Icône > **Paramètres** > **Général** > **Démarrer avec Windows** |

## Signaler un problème

[Ouvrez un ticket](https://github.com/V1rg1lee/TabSpace/issues/new/choose) en indiquant votre dernière action et la version utilisée. Le fichier `state\diagnostic.log` peut aider. Il contient des noms de programmes, des emplacements et des horaires, mais aucun titre. **Relisez-le avant de l’envoyer** et n’envoyez pas le reste du dossier `state`.

## Essais réalisés

Les essais ont porté sur des arrêts forcés pendant un glisser-déposer, un changement de bureau, un affichage en plein écran ou la restauration d’un profil de travail, sur l’arrêt successif des deux processus, la déconnexion simulée d’un écran et des journaux endommagés. Ils ont eu lieu sur un seul ordinateur avec des fenêtres de test. Si TabSpace **et** son gardien s’arrêtent au même instant, les fenêtres ne reviennent qu’à l’étape 3 ou 5.
