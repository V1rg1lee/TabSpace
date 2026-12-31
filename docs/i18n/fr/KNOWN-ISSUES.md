<!-- Translation of docs/KNOWN-ISSUES.md, version e73fec5b9e30. The English page prevails. -->
# Problèmes connus de la version 0.6.1-alpha.3

Cette version alpha a été testée sur **un seul ordinateur** (Windows 11 build 26300, deux écrans à 120 et 96 ppp) et compte peu d’utilisateurs. Gardez à l’esprit la [procédure de récupération](RECOVERY.md) et enregistrez votre travail comme d’habitude.

## Difficultés possibles

|  |  |
|---|---|
| Programme non signé | Le programme d’installation et TabSpace n’ont pas de certificat. SmartScreen peut afficher un avertissement au premier lancement et Smart App Control peut bloquer leur exécution. |
| Applications exécutées en tant qu’administrateur | Windows empêche TabSpace de déplacer leurs fenêtres. Elles sont donc exclues. |
| Programme d’installation | Testé sur des machines de GitHub (Windows Server 2025, un écran) avec des fenêtres de test, puis à la main sous Windows 11 par une seule personne. |
| Windows 10, ARM et autres builds de Windows 11 | Aucun essai |
| Redémarrage réel de Windows avec des groupes à reformer | Aucun essai |
| Mise à jour de Windows | Le déplacement d’un groupe vers un autre Espace dépend d’interfaces non documentées de Windows. Si elles changent, cette fonction peut cesser de fonctionner. Les onglets restent utilisables. |
| Arrêt simultané de TabSpace et de son gardien | Des fenêtres peuvent rester hors écran jusqu’à l’exécution de `restore-windows.cmd` ou au prochain démarrage. |
| Juste après l’ouverture du menu Démarrer | Dans le dixième de seconde qui suit, le menu peut intercepter un clic sur un onglet. |
| `Win+→` juste après `Win+←` sur un groupe | Il arrive que le groupe reste à gauche. Ce problème a été observé en test et sa cause reste inconnue. Répétez le raccourci. |
| Changement d’écrans, ou plantage de TabSpace avec les Espaces par écran activés | Les tests de ces deux cas n’ont réussi que 2 fois sur 5, cause inconnue. Si une fenêtre reste hors de vue, suivez le [guide de récupération](RECOVERY.md) |
| Ouverture d’une application dans un groupe avec `+` | Un échec de cause inconnue a été observé en test. La fenêtre s’ouvre en dehors du groupe. |
| Retard de 0,2 s de la barre | Observé une seule fois et jamais reproduit. Cause inconnue. |
| Redimensionnement rapide d’une vue fractionnée à quatre volets | L’arrière-plan apparaît brièvement près des séparateurs. Les applications dont l’affichage est lent présentent des zones vides. |
| Jeu en plein écran | TabSpace n’intervient pas. Les jeux dotés d’un système antitriche n’ont pas été testés. |
| Navigateur en plein écran avec son propre Espace | Non essayé avec Chrome, Edge ou Firefox. Essayé avec une vidéo dans VS Code. |
| Narrateur et autres lecteurs d’écran | La barre est lue d’un seul bloc. Dans Mission Control, seul l’élément sélectionné est lu. |

## Fonctions désactivées par défaut

Ces fonctions modifient le comportement de Windows ou ont fait l’objet de moins d’essais. Elles restent désactivées tant que vous ne les activez pas. [Vous pouvez revenir sur chaque choix](RECOVERY.md#rendre-la-main-à-windows).

- **Espaces par écran** et **Espaces dédiés au plein écran**. Ces fonctions expérimentales n’existent pas dans Windows. TabSpace les simule en déplaçant les fenêtres hors écran. La barre des tâches et Alt+Tab de Windows affichent toujours toutes les fenêtres. La déconnexion d’un écran a seulement été simulée.
- **Machines virtuelles**. TabSpace les reconnaît au nom du programme. **Aucun essai réel avec VirtualBox, VMware, Hyper-V ou une session à distance n’a été effectué.**
- **Alt+Tab** géré par TabSpace et **un bouton par groupe** dans la barre des tâches.
- Coins, bords, gestes, règles automatiques et démarrage avec Windows.

## Langues

L’interface existe en anglais et en vingt traductions. Des programmes les ont vérifiées et leur affichage a été contrôlé sur un ordinateur, mais **aucune personne dont c’est la langue maternelle ne les a encore relues**. [Vos corrections sont les bienvenues](../../../TRANSLATING.md). Les noms des touches restent en anglais. En arabe, l’interface est disposée de droite à gauche ; elle n’a été essayée qu’avec des fenêtres de test, sans clavier arabe.

## Pour en savoir plus

[Compatibilité par application](../../COMPATIBILITY.md) · [État du projet et priorités](../../STATUS.md) · [Mesures](../../BENCHMARKS.md)
