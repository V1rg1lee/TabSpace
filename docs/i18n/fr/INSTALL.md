<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Installation, mise à jour et désinstallation

Les deux éditions contiennent les deux mêmes programmes. Elles fonctionnent sous Windows 11 64 bits sans droits d’administrateur.

|  | Programme d’installation | Édition portable |
|---|---|---|
| Fichier | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Pour qui ? | La plupart des utilisateurs | Pour une clé USB, un essai ou un ordinateur où toute installation est interdite |
| Emplacement | `%LocalAppData%\Programs\TabSpace` ou le dossier de votre choix | Dossier d’extraction |
| Raccourcis et démarrage avec Windows | Choix proposés pendant l’installation | Démarrage avec Windows dans **Paramètres** > **Général** de TabSpace |
| Paramètres | Dans le dossier `state` à côté du programme | Même emplacement |
| Mise à jour | Exécutez le nouveau programme d’installation | Remplacez les fichiers en conservant `state` |
| Désinstallation | **Paramètres > Applications > Applications installées** | Supprimez le dossier |

Aucune édition n’est signée. Windows peut donc signaler un éditeur inconnu. [Marche à suivre](QUICKSTART.md#2-démarrer). Ne désactivez jamais une protection de Windows pour lancer TabSpace.

## Programme d’installation

Le programme d’installation demande d’abord sa propre langue. Celle de TabSpace se choisit sur une page suivante.

Choisissez un dossier, puis une configuration de départ.

- **Standard**. Onglets, vue fractionnée, Mission Control et raccourcis. Windows garde la gestion d’`Alt+Tab` et de la barre des tâches.
- **Étendue**. En plus des fonctions standard, `Alt+Tab` affiche vos groupes et chacun dispose d’un bouton dans la barre des tâches.

![Choix de la configuration de départ dans le programme d’installation](../../images/installer.png)

La page suivante permet de régler chaque option séparément. Vous y trouverez les raccourcis, le démarrage avec Windows, `Alt+Tab`, la barre des tâches et les [Espaces par écran](../../SCREEN-SPACES.md), une fonction expérimentale désactivée dans les deux configurations. Vous pourrez tout modifier dans les **Paramètres** de TabSpace. Les [Espaces dédiés au plein écran](../../SCREEN-SPACES.md) se règlent directement dans TabSpace, car vous devez sélectionner les applications concernées.

L’installation n’ajoute ni service ni pilote, ne change rien pour les autres utilisateurs de l’ordinateur et ne nécessite aucun redémarrage.

## Mise à jour

Exécutez le programme d’installation de la nouvelle version. Il conserve le dossier, les paramètres, les groupes, les profils de travail, la langue et les options sans vous les redemander. Seule la langue du programme d’installation est redemandée à chaque fois.

Si TabSpace est en cours d’exécution, il commence par remettre toutes les fenêtres en place et se ferme, comme avec `Ctrl+Alt+Shift+Q`. Le programme d’installation le vérifie. En cas d’échec, **rien ne change** et le programme ne force jamais la fermeture de TabSpace. Les groupes se reforment au prochain démarrage.

## Désinstallation

Choisissez **Paramètres > Applications > Applications installées > TabSpace > Désinstaller**. TabSpace remet toutes les fenêtres en place et se ferme. Si une fenêtre risque d’être encore hors écran, la désinstallation s’interrompt et conserve les outils nécessaires pour la récupérer. Consultez le [guide de récupération](RECOVERY.md).

Sauf demande de suppression, vos paramètres, groupes et profils de travail sont conservés. Une réinstallation dans le même dossier les retrouve. Les fichiers que TabSpace n’a pas créés ne sont jamais supprimés.

## Les deux éditions sur un même ordinateur

Une seule copie de TabSpace peut fonctionner à la fois, quelle que soit l’édition. Si vous lancez la seconde, la première ouvre la liste des fenêtres à regrouper.

Le programme d’installation laisse la copie portable et ses paramètres à leur emplacement et refuse de l’écraser. Pour reprendre ces paramètres, quittez TabSpace, puis copiez le **dossier `state`** de l’édition portable dans le dossier de l’édition installée. Activez **Démarrer avec Windows** dans la copie que vous gardez. Windows utilise une seule entrée pour les deux éditions.

## Installation sans intervention

| Option du programme d’installation | Effet |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Installe sans afficher de fenêtre. Le code 0 indique la réussite de l’installation. Tout autre code indique qu’aucune modification n’a été effectuée. |
| `/DIR="C:\My folder"` | Dossier de destination |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Active uniquement ces options lors de la première installation |
| `/LANG=en` | Langue |
| `/LOG="file"` | Crée un journal des opérations contenant des chemins de votre ordinateur |

Le programme de désinstallation `unins000.exe`, dans le dossier de TabSpace, accepte aussi la première et la dernière option, ainsi que `/REMOVESETTINGS=yes`.
