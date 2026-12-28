; Texts of the installer of TabSpace that Inno Setup does not have. English is the reference: see TRANSLATING.md.
; A translation is a copy of this file named after the language, such as fr.isl, in UTF-8. Names on the left never change.
; %1 is replaced: keep it. %n is a new line.

[CustomMessages]
PresetTitle=Choisissez une configuration de départ
PresetAbout=Vous pourrez modifier chaque option à la page suivante, puis dans le menu de TabSpace.
PresetStandard=Standard (recommandé)%nOnglets, vue fractionnée, Mission Control et raccourcis. Windows garde la gestion d’Alt+Tab et de la barre des tâches.
PresetEnhanced=Étendue%nEn plus des fonctions standard, Alt+Tab affiche vos groupes et chacun dispose d’un bouton dans la barre des tâches.

LanguageTitle=Langue de TabSpace
LanguageAbout=Vous pouvez choisir une autre langue que celle de l’installation et la modifier à tout moment.

GroupShortcuts=Raccourcis :
TaskStartMenu=Menu Démarrer, avec un raccourci pour restaurer vos fenêtres
TaskDesktop=Bureau
GroupWindows=Intégration à Windows (désactivable dans le menu de TabSpace) :
TaskStartup=Démarrer TabSpace à l’ouverture de ma session
TaskAltTab=Afficher les groupes de TabSpace avec Alt+Tab
TaskTaskbar=Un bouton par groupe dans la barre des tâches
GroupExperimental=Fonction expérimentale :
TaskScreenSpaces=Chaque écran a ses propres Espaces

ShortcutRecovery=Restaurer mes fenêtres (TabSpace)
Launch=Démarrer TabSpace

MemoLanguage=Langue de TabSpace :
MemoRunning=TabSpace est en cours d’exécution
MemoRunningText=TabSpace remettra toutes les fenêtres en place et se fermera avant toute modification.
MemoOther=Une autre copie de TabSpace est en cours d’exécution
MemoOtherText=%1%nElle remettra toutes les fenêtres en place et se fermera. Elle conservera son emplacement et ses paramètres. Cette installation aura ses propres paramètres.
MemoStartup=Démarrage avec Windows
MemoStartupText=Cette copie remplacera celle qui démarre actuellement avec Windows :%n%1

FolderPortable=Ce dossier contient déjà une copie portable de TabSpace. Choisissez un autre dossier pour conserver cette copie intacte.
FolderOther=TabSpace est déjà installé dans un autre dossier :%n%n%1%n%nPour changer de dossier, désinstallez d’abord TabSpace.
FolderProtected=TabSpace enregistre ses paramètres dans son propre dossier et ne peut pas écrire ici. Choisissez un dossier qui vous appartient.

NotStopped=TabSpace est toujours en cours d’exécution. Aucune modification effectuée.%n%nDans le menu de l’icône près de l’horloge, choisissez « Tout restaurer et quitter », puis réessayez.
NotRestored=Certaines fenêtres n’ont peut-être pas retrouvé leur place. Aucune modification effectuée.%n%nDémarrez TabSpace, quittez avec Ctrl+Alt+Shift+Q, puis réessayez. Ce fichier permet aussi de restaurer les fenêtres :%n%n%1

UninstallSettings=Supprimer aussi vos paramètres, groupes et profils de travail ?%n%nChoisissez Non pour les conserver en vue d’une prochaine installation. Ils se trouvent dans ce dossier :%n%1
