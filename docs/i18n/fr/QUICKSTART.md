<!-- Translation of docs/QUICKSTART.md, version a413ebbe21b1. The English page prevails. -->
# Démarrage rapide

Dix minutes suffisent pour passer du téléchargement à votre premier groupe. Aucune connaissance en programmation n’est nécessaire.

## Configuration requise

- **Windows 11 64 bits** sur processeur Intel ou AMD. Windows 10 et les processeurs ARM n’ont pas été testés.
- Aucun droit d’administrateur, package Visual C++ ou compte n’est nécessaire.

TabSpace est une **version alpha testée sur un seul ordinateur**. Enregistrez votre travail avant le premier essai et consultez les [problèmes connus](KNOWN-ISSUES.md).

## 1. Télécharger

<!-- before the release -->
> **Publication à venir.** La première version sera disponible sur la page indiquée ci-dessous. En attendant, il faut [compiler TabSpace à partir du code source](README.md#télécharger-tabspace).
<!-- end -->

1. Ouvrez la [page des versions](https://github.com/V1rg1lee/TabSpace/releases). Le projet ne publie ses fichiers nulle part ailleurs. Téléchargez `SHA256SUMS.txt` et l’un des fichiers suivants. Les deux contiennent les mêmes programmes.
   - `TabSpace-<version>-win-x64-setup.exe`, le **programme d’installation**, convient à la plupart des utilisateurs.
   - `TabSpace-<version>-win-x64-portable.zip` est l’édition **portable**, sans installation. [Quelle édition choisir ?](INSTALL.md)
2. **Vérifiez le fichier.** Dans le dossier qui le contient, faites un clic droit dans une zone vide, choisissez **Ouvrir dans le Terminal**, puis exécutez cette commande.

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Le résultat doit correspondre à celui de `SHA256SUMS.txt`, sans tenir compte des majuscules. Dans le cas contraire, supprimez le fichier.
3. Pour l’édition portable uniquement, faites un clic droit sur l’archive, puis choisissez **Extraire tout…**. Sélectionnez un de vos dossiers, par exemple `Documents\TabSpace`. Évitez `Program Files`, car TabSpace enregistre ses paramètres à côté du programme.

## 2. Démarrer

- **Programme d’installation**. Double-cliquez sur le fichier et suivez les instructions. En cas de doute, gardez la configuration **Standard**. Vous pourrez tout modifier par la suite.
- **Édition portable**. Double-cliquez sur `tabspace.exe` dans le dossier extrait.

Une icône apparaît près de l’horloge, parfois derrière la flèche `^`. Faites-la glisser hors de ce menu pour qu’elle reste visible.

**Windows peut signaler un éditeur inconnu**, car le programme n’est pas signé. Si la vérification ci-dessus a réussi, choisissez **Informations complémentaires**, puis **Exécuter quand même**. Si Windows ne propose aucun choix (Smart App Control ou règle de votre entreprise), TabSpace ne peut pas fonctionner sur cet ordinateur. Ne désactivez aucune protection de Windows pour le lancer.

## 3. Savoir quitter TabSpace

| Objectif | Marche à suivre |
|---|---|
| Remettre toutes les fenêtres en place et quitter | **`Ctrl+Alt+Shift+Q`** ou icône > **Tout restaurer et quitter** |
| Faire de même quand rien ne répond | Menu Démarrer > **Restaurer mes fenêtres (TabSpace)** ou `restore-windows.cmd` à côté de `tabspace.exe` |

Dans les deux cas, vos applications restent ouvertes. Consultez le [guide de récupération](RECOVERY.md).

## 4. Créer un groupe

1. Ouvrez deux ou trois fenêtres, par exemple un navigateur, un dossier et un document texte.
2. Appuyez sur **`Ctrl+Alt+G`**. Sélectionnez les fenêtres avec les flèches et Space, puis appuyez sur Enter.
3. Une barre apparaît au-dessus des fenêtres avec un onglet par fenêtre. Cliquez sur un onglet ou utilisez `Ctrl+Alt+→` et `Ctrl+Alt+←`.

Déplacez le groupe en faisant glisser sa barre. Toutes les fenêtres suivent. Essayez ensuite les actions suivantes.

| Objectif | Marche à suivre |
|---|---|
| Ajouter une fenêtre | Faites-la glisser par sa barre de titre et déposez-la sur la barre d’onglets. |
| Retirer une fenêtre | Faites glisser son onglet hors de la barre. |
| Voir deux fenêtres à la fois | Faites glisser un onglet sur sa fenêtre, près d’un bord. Quand la zone devient bleue, relâchez pour activer la [vue fractionnée](../../LAYOUTS.md). |
| Voir les autres options | Faites un clic droit sur un onglet. |

![Un terminal est déposé sur la barre d’un groupe. Une infobulle indique sa future position.](../../images/real-tabs.png)

## 5. Tout afficher

Appuyez sur **`Ctrl+Alt+M`** pour ouvrir Mission Control. Les Espaces s’affichent en haut, leurs groupes et fenêtres en dessous. Cliquez sur un élément pour y accéder, faites-le glisser vers un autre Espace ou tapez du texte pour rechercher. Fermez avec `Escape`.

| Touches | Fonction |
|---|---|
| `Ctrl+Alt+P` | Palette de commandes. Tapez ce que vous voulez faire. |
| `Ctrl+Alt+S` | Sélecteur. Les groupes et fenêtres les plus récents s’affichent en premier. |

Pour modifier un raccourci, choisissez l’icône > **Raccourcis clavier…**. Pour changer de langue, choisissez l’icône > **Langue…**.

## Options désactivées par défaut

Le menu de l’icône permet d’activer `Alt+Tab` par groupe, un bouton par groupe dans la barre des tâches, les coins, bords et gestes, les règles automatiques, les Espaces par écran, les Espaces dédiés au plein écran et le démarrage avec Windows. [Fonctionnement et limites](KNOWN-ISSUES.md#fonctions-désactivées-par-défaut)

## Désinstaller

- **Version installée**. Dans Windows, choisissez **Paramètres > Applications > Applications installées > TabSpace > Désinstaller**. Vous pourrez choisir de supprimer aussi vos paramètres.
- **Édition portable**. Si vous avez activé **Démarrer avec Windows**, désactivez cette option dans le menu. Quittez avec `Ctrl+Alt+Shift+Q`, puis supprimez le dossier. Vos paramètres et profils de travail se trouvent dans le sous-dossier `state`. Gardez-en une copie si vous envisagez de réutiliser TabSpace.

[En savoir plus](INSTALL.md#désinstallation)

## En cas de problème

Si des fenêtres restent hors écran, consultez le [guide de récupération](RECOVERY.md), puis [signalez le problème](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Précisez votre dernière action, la version (dans le nom du fichier) et ce que vous avez constaté. N’incluez ni capture d’écran personnelle ni titre de document.

Pour continuer, consultez le [guide d’utilisation](USER_GUIDE.md).
