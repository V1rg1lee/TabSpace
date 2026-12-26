# TabSpace : prototype d'onglets universels

*25 décembre 2026. Mesures faites sur votre PC (Windows 11 Famille, version 26300), avec la version livrée.*

## L'essentiel

- **Les onglets universels fonctionnent sur votre PC**, sans injection, sans reparentage et sans droits administrateur. Firefox, RustyFiles, VS Code et la Calculatrice ont été réunis dans un même groupe.
- **Un concurrent libre fait déjà presque tout cela.** [WindowTabs (leafOfTree)](https://github.com/leafOfTree/WindowTabs) est gratuit, sous licence MIT, très actif et beaucoup plus complet que ce prototype. Refaire des onglets ne suffit pas à justifier TabSpace.
- **Ce qui reste libre, c'est la hiérarchie Espaces > Groupes > Onglets.** Aucun des outils étudiés ne la réunit. Le prototype en montre déjà le cœur : quatre doigts changent de bureau, et chaque bureau garde son groupe.
- **Mon conseil : essayez les deux, un soir chacun.** Continuez seulement si WindowTabs vous gêne ou si le lien entre onglets et espaces vous manque vraiment.

## Essayer

Le mode d'emploi est dans [LISEZMOI.md](../../../TabSpace-prototype/LISEZMOI.md). En bref :

1. Lancez `tabspace.exe` dans le dossier `TabSpace-prototype`, voisin de ce dépôt.
2. `Ctrl+Alt+G`, cochez trois fenêtres, puis « Réunir ».
3. `Ctrl+Alt+Maj+Q` remet tout en place et quitte.

À regarder en priorité : le confort de la barre au-dessus de vos vraies applications, l'agrandissement, et l'habitude (ou non) de passer par les onglets plutôt que par Alt+Tab.

## Un incident à connaître

Vous aviez demandé un test de redémarrage de l'Explorateur. Je l'ai fait, et **il a laissé votre PC sans barre des tâches ni bureau pendant environ quatre minutes**. Windows ne relançait pas l'Explorateur parce que le dock de RustyFiles occupe le nom de fenêtre de la barre des tâches. Avec votre accord, j'ai arrêté ce dock, relancé l'Explorateur, puis le dock. Tout est revenu.

- **Le prototype avait aussi un défaut** : ses appels aux bureaux virtuels l'ont fait planter quand l'Explorateur a disparu. Ils tournent maintenant dans un petit processus séparé, qui peut échouer sans toucher aux onglets.
- **Je n'ai pas refait le vrai redémarrage.** J'ai simulé la panne et le blocage de ce processus ; les onglets continuent de marcher. Le comportement lors d'un vrai redémarrage n'est donc **pas vérifié**.
- **Ce risque existe sans TabSpace** : si l'Explorateur plante un jour avec ce dock ouvert, il ne reviendra probablement pas seul. Quitter RustyFiles, puis lancer `explorer.exe` depuis le Gestionnaire des tâches, devrait suffire.

## Les concurrents

| Outil | Onglets | Groupes sauvegardés | Espaces | Licence | À retenir |
|---|---|---|---|---|---|
| [WindowTabs, leafOfTree](https://github.com/leafOfTree/WindowTabs) | oui, très complets | oui | non : groupes séparés par bureau | MIT | la référence |
| [WindowTabs, standard-software](https://github.com/standard-software/WindowTabs) | oui | oui | un groupe peut couvrir plusieurs bureaux | MIT | variante active |
| [des-k](https://github.com/CanaanGM/des-k) | non | non | oui, par écran, avec vue d'ensemble | GPL-3 | demande de couper les gestes Windows |
| [AutoSpaces](https://github.com/premekvibe/AutoSpaces) | non | non | un bureau par fenêtre agrandie | GPL-3 | bon suivi des interfaces internes |
| [VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor) | non | non | bibliothèque seulement | MIT | brique technique |
| [Groupy 2](https://store.steampowered.com/app/2296360) | oui | oui | non constaté | payant, 9,99 $ | avis Steam « mitigés » |
| [TidyTabs](https://nurgo-software.com/pricing/tidytabs) | oui | non constaté | non constaté | gratuit pour un usage personnel | propriétaire |
| PowerToys Workspaces et FancyZones | non | dispositions de fenêtres | non | MIT | relance ou range, sans grouper |

### WindowTabs de près

J'ai lu son code et ses tickets. **Je n'ai pas exécuté le programme** : les points sur son comportement viennent donc de ses sources et de ses utilisateurs.

**Ce qu'il fait mieux que TabSpace aujourd'hui** : règles de groupement automatique, vue partagée, palette de commandes, recherche d'onglets, remplacement d'Alt+Tab, sauvegarde et relance de groupes, transitions qui masquent les images blanches. Le projet compte environ 78 000 lignes, avec des modifications quotidiennes.

**Ce qui peut gêner** :

- lenteurs signalées ([252](https://github.com/leafOfTree/WindowTabs/issues/252)) et réaffichage après agrandissement ([248](https://github.com/leafOfTree/WindowTabs/issues/248)) ;
- réduction des fenêtres ([255](https://github.com/leafOfTree/WindowTabs/issues/255)) et survol avec plusieurs écrans ([234](https://github.com/leafOfTree/WindowTabs/issues/234)) ;
- l'intégration aux bureaux virtuels et à Win+Tab est **demandée, mais pas faite** ([249](https://github.com/leafOfTree/WindowTabs/issues/249)).

| | WindowTabs (leafOfTree) | Prototype TabSpace |
|---|---|---|
| Technique | F#, .NET Framework 4.8 | Rust, une seule dépendance |
| Exécutable | 5,6 Mo | 0,34 Mo |
| Mémoire | non mesurée ; un ancien ticket fermé parle d'environ 200 Mo ([127](https://github.com/leafOfTree/WindowTabs/issues/127)) | 5,4 Mo de mémoire privée, gardien compris |
| Lien avec l'application | l'application devient propriétaire de la barre | aucun lien, seulement l'empilement |
| Après un plantage | groupes restaurés au redémarrage ; pas de gardien trouvé | fenêtres remises en place par un gardien |
| Fonctions | très nombreuses | le strict nécessaire |
| Maturité | des années d'usage réel | une journée |

### Pourquoi choisir TabSpace ?

**Raisons crédibles**

1. Une seule logique pour les onglets, les groupes et les espaces, avec une navigation cohérente.
2. Des groupes que l'on envoie, nomme et retrouve par espace.
3. Une remise en place immédiate si l'outil plante.
4. Une empreinte très faible.

**Raisons insuffisantes** : « des onglets partout », « en Rust » ou « plus léger ». Peu de gens changeraient d'outil pour cela seul.

**Autre voie** : proposer l'intégration des bureaux virtuels à WindowTabs. Ce serait moins de travail, mais dans un code F# de 78 000 lignes et sans maîtrise du produit.

## Architecture

**Principe** : les fenêtres d'un groupe sont empilées exactement au même endroit. Changer d'onglet, c'est amener une fenêtre devant. Si TabSpace disparaît, chaque application continue normalement.

| Sujet | Choix |
|---|---|
| Barre | fenêtre distincte, glissée juste derrière la fenêtre active, qui ne prend jamais le clavier |
| Événements | annonces de Windows (`SetWinEventHook`), sans injection ; aucune boucle de surveillance |
| Alignement | sur le rectangle visible (DWM), bordures invisibles déduites |
| Appels aux applications | tous asynchrones : une application figée ne fige pas la barre |
| Agrandissement | la fenêtre reste agrandie, abaissée de la hauteur de la barre ; VS Code le refuse et remplit l'écran en fenêtre normale |
| Récupération | journal écrit **avant** toute modification, processus gardien, relecture au lancement suivant |
| Alt+Tab, barre des tâches | inchangés : chaque fenêtre y reste visible séparément |
| Applications administrateur | refusées et grisées dans la liste |
| Bureaux virtuels | adaptateur isolé dans un processus jetable |

**Interfaces non documentées** : une seule zone, la création de bureaux et le déplacement de fenêtres vers eux. Si une mise à jour de Windows les casse, la commande se grise et les onglets continuent.

## Gestes du pavé tactile

| Geste | Proposition | Aujourd'hui |
|---|---|---|
| 4 doigts gauche/droite | espaces | **déjà natif, rien à remplacer** |
| 3 doigts gauche/droite | onglets du groupe | réglable dans Windows, sans code |
| 3 doigts vers le haut | vue du groupe | même réglage, quand la vue existera |
| 4 doigts vers le haut | vue des espaces | même réglage ; Win+Tab en attendant |

Windows sait [associer un raccourci personnalisé](https://www.elevenforum.com/t/change-touchpad-three-finger-swipe-gestures-in-windows-11.7514/) à chaque geste à trois ou quatre doigts. Attribuez `Ctrl+Alt+←` et `Ctrl+Alt+→` à trois doigts. Le geste agit alors une fois par balayage, sans suivre les doigts. **Je n'ai pas changé vos réglages et n'ai pas essayé ce réglage.**

Lire soi-même le pavé tactile obligerait, comme des-k, à désactiver les gestes de Windows. Je le déconseille.

## Mesures

Quatre vraies applications dans un groupe :

| Mesure | Résultat |
|---|---|
| Processeur au repos | 0 ms consommée en 30 s |
| Mémoire privée | 4,1 Mo, plus 1,3 Mo pour le gardien |
| Mémoire de travail | 16,4 Mo, plus 7,6 Mo pour le gardien |
| Exécutable | 339 Ko |
| Événements en 30 s de repos | 1, sans aucun redessin |

Fenêtres de test, avec de vrais clics :

| Mesure | Résultat |
|---|---|
| Du clic à la fenêtre active | médiane 8,7 ms ; 95 % sous 23 ms ; maximum 24 ms |
| Même mesure, passage précédent | médiane 16,3 ms ; maximum 25 ms |
| Barre à jour pendant un redimensionnement | 20 ms en moyenne (12,5 ms au passage précédent) |
| Décalage entre fenêtres cachées | 0 px |
| Remise en place après plantage | 20 à 30 ms |
| Réduction du groupe (vraies applications) | 41 à 62 ms |

La latence s'arrête quand la fenêtre devient active. Le temps que met l'application à se redessiner n'est pas compté ; un bref flash reste possible.

## Tests

**Les 22 scénarios automatiques passent sur la version finale**, plus 15 tests unitaires. Une réserve : sur sept parcours d'applications réelles avec cette version, un a signalé une réduction incomplète. Il utilisait une attente fixe de 0,6 s ; les quatre suivants, avec une attente mesurée, ont réussi. Je n'ai pas établi la cause.

| Cas demandé | Résultat |
|---|---|
| Changer d'onglet, déplacer, redimensionner, réordonner, détacher | réussi |
| Agrandir, restaurer, réduire, rappeler | réussi |
| Clics très rapides (60 clics, 30 raccourcis) | réussi |
| Fermer ou tuer une application | réussi ; après un plantage, Windows décide qui reçoit le clavier |
| Fenêtre étrangère par-dessus, nouvelle fenêtre, boîte de dialogue | réussi |
| Plantage de TabSpace, puis de TabSpace et du gardien | réussi |
| Taille minimale, taille fixe, application sans gestion du DPI | réussi |
| Passer d'un écran à l'autre | réussi sur trois écrans |
| DPI différents (96 et 120 ppp) | réussi sur une version antérieure seulement ¹ |
| Un groupe par bureau, balayage à quatre doigts injecté | réussi, trois allers-retours |
| Redémarrage de l'Explorateur | **non vérifié** (voir l'incident) |
| Application lancée en administrateur | **non essayé** ; seul le refus est programmé |

¹ Pendant la fin des tests, Windows annonçait vos trois écrans en 1920×1080 à 96 ppp, au lieu d'un écran 3440×1440 et d'un autre à 120 ppp. Je n'ai rien changé à ces réglages ; une mise en veille des écrans est possible.

| Application | État |
|---|---|
| Firefox | onglets, agrandissement, réduction : bon. F11 non vérifié |
| VS Code | bon, F11 compris ; agrandi, il devient une fenêtre normale qui remplit l'écran |
| RustyFiles | bon |
| Calculatrice | bon, un peu lente à se replacer |
| Discord, Bloc-notes, Explorateur classique, Spotify | **non essayés** |

J'ai évité Discord et le Bloc-notes pour ne toucher ni à votre compte ni à vos documents ouverts.

**Fenêtres disparues pendant les tests** : une fenêtre Calculatrice et deux fenêtres RustyFiles, toutes ouvertes par moi, se sont fermées. Je n'ai pas trouvé la cause, donc **je ne peux pas exclure le prototype**. *(Correction du 26 décembre : j'avais écrit qu'une des disparitions avait eu lieu sans prototype en marche. C'était faux : des tests l'avaient lancé dans cet intervalle.)* Aucune disparition n'a eu lieu pendant la dernière série complète.

## Limites connues

1. La barre ne glisse pas avec l'animation quand on change de bureau : elle disparaît, puis réapparaît.
2. Les groupes ne sont pas sauvegardés d'une session à l'autre.
3. Alt+Tab et la barre des tâches montrent toujours chaque fenêtre. Je n'ai pas essayé Alt+Tab au clavier avec un groupe.
4. Une application administrateur ne peut pas rejoindre un groupe.
5. Si l'application active plante, le clavier peut passer à une autre fenêtre que l'onglet voisin.
6. Win+D, l'ancrage Windows (Snap) et le thème sombre n'ont pas été vérifiés.
7. La barre prend 36 px au-dessus de chaque groupe, en plus de la barre de titre de l'application.

## Feuille de route

Chaque étape doit être utile seule et donner envie de passer à la suivante.

| Étape | Contenu | On continue si… |
|---|---|---|
| 0. Votre essai | ce prototype et WindowTabs, un soir chacun | vous utilisez les onglets sans y penser |
| 1. Usage quotidien | groupes sauvegardés, Snap, Win+D, DPI mixtes, application administrateur, vraies pannes | une semaine sans devoir le quitter |
| 2. Groupes | glisser entre groupes, fusionner, scinder, règles simples | vous gardez au moins deux groupes ouverts |
| 3. Espaces | un groupe par bureau natif, noms, envoi et retour | c'est mieux que WindowTabs avec Win+Ctrl+flèches |
| 4. Vue d'ensemble | miniatures DWM des espaces, groupes et onglets | elle remplace Win+Tab chez vous |
| 5. Options | plein écran dans un espace dédié, VM comme espace, espaces par écran, miniatures recadrées | selon la demande |

Les VM restent à l'étape 5 : une fenêtre de VM est d'abord une fenêtre comme une autre.

**Arrêtez le projet si** WindowTabs vous satisfait, si les 36 px vous gênent toujours après une semaine, ou si WindowTabs livre l'intégration demandée dans son ticket 249.

## À vérifier de votre côté

Un second bureau virtuel vide et sans nom existe sur votre PC. Je n'ai pas pu établir si un de mes premiers tests l'a créé, donc je ne l'ai pas supprimé. S'il n'est pas à vous, `Win+Tab` permet de le fermer.
