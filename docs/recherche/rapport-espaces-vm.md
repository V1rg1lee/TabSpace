# Des « Spaces » pour Windows et les machines virtuelles : étude de faisabilité

25 décembre 2026. Étude faite en partie sur votre PC, sans installer d'hyperviseur ni construire l'application.

**Lecture des preuves**
- **[T]** : testé sur votre PC aujourd'hui.
- **[D]** : documenté par l'éditeur, lien fourni.
- **[R]** : rapporté par un tiers ou lu dans un dépôt.
- **[H]** : hypothèse à vérifier.

## 1. Conclusion

**C'est faisable, et la partie que vous pensiez la plus difficile existe déjà dans Windows.** Un balayage à quatre doigts change de bureau virtuel même quand une application plein écran capture le clavier et la souris.

J'ai simulé cette situation sur votre PC : **10 balayages sur 10 ont réussi**, sans touche de libération, et la fenêtre a retrouvé le focus au retour. Dans la même situation, Ctrl+Win+flèche est resté bloqué. **[T]** Un article de 2018 décrit [le même comportement avec de vraies VM](https://www.rahulpnath.com/blog/four-finger-swipe-gesture-to-switch-between-virtual-machines). **[R]**

Cela change le projet :

- **Ce qui n'est pas un argument de vente :** « glisser entre l'hôte et une VM ». Windows sait le faire dès qu'on range la VM à la main sur son propre bureau.
- **Ce qui manque vraiment :** que les VM soient reconnues et rangées toutes seules, et qu'un raccourci clavier unique fonctionne aussi depuis la VM.
- **Le risque principal n'est pas technique, c'est la concurrence.** Deux projets Rust récents couvrent presque toute votre vision à long terme, sans parler de VM :
  - [des-k](https://github.com/CanaanGM/des-k) : espaces par écran, vue d'ensemble, gestes à trois et quatre doigts, disposition restaurée après redémarrage ;
  - [AutoSpaces](https://github.com/premekvibe/AutoSpaces) : un bureau par fenêtre maximisée ou plein écran.

**Avis :** faites le petit prototype centré sur les VM. **Ne lancez pas l'application complète depuis zéro** : essayez d'abord des-k et AutoSpaces. Si le prototype est concluant, le proposer à l'un d'eux est une option sérieuse.

### À essayer dès que vous avez une VM

1. Win+Tab, puis « Nouveau bureau ».
2. Sur ce bureau, lancez la VM et passez-la en plein écran.
3. Balayez à quatre doigts vers la gauche ou la droite.

Si cela vous suffit déjà, le projet perd une grande part de son intérêt pour vous. Mieux vaut le savoir avant de coder.

## 2. Votre environnement

| Élément | Constat **[T]** | Conséquence |
|---|---|---|
| Windows | 11 **Famille**, 26H2, version 26300.10251 | Pas de gestionnaire Hyper-V, pas de Windows Sandbox, pas de serveur Bureau à distance |
| Hyperviseurs | Aucun installé ; le socle de virtualisation tourne pour WSL | VirtualBox ou VMware devront cohabiter avec ce socle, sans doute plus lentement **[H]** |
| Pavé tactile | Type Precision, actif, réglages par défaut | Tous les gestes nécessaires sont disponibles |
| Écrans | 2 (3440×1440 et 1920×1080) | Idéal pour tester l'indépendance par écran |
| Ressources | 2,4 Go de mémoire et 27 Go de disque libres au moment du relevé | Une VM Linux légère, pas deux VM Windows |
| Bureaux virtuels | 1 avant et après mes tests | Rien n'a été laissé derrière |

**Sur ce PC, vous ne pourrez tester vous-même que VirtualBox et VMware.** Hyper-V, Sandbox et une cible Bureau à distance exigent une autre édition de Windows ou une autre machine.

## 3. Ce que Windows fait déjà

| Fonction de macOS | Équivalent natif | Limite restante |
|---|---|---|
| Balayer entre espaces | [Quatre doigts à gauche ou à droite](https://support.microsoft.com/en-us/windows/touch-gestures-for-windows-a9d28305-4818-a5df-4e2b-e5590f850741) **[D]** ; un geste peut aussi déclencher un raccourci choisi dans les réglages avancés **[R]** | Animation non modifiable par une application |
| Mission Control | Vue des tâches : trois doigts vers le haut, ou Win+Tab **[D]** | Ne distingue pas une VM d'une fenêtre ordinaire **[H]** |
| Plein écran = espace dédié | Rien d'équivalent | **Manque réel** |
| Espaces distincts par écran | Rien : [Microsoft confirme](https://learn.microsoft.com/en-us/answers/questions/6011631/how-to-setup-a-independent-virtual-desktops-per-mo) que tous les écrans changent ensemble **[D]** | **Manque réel**, visible sur vos deux écrans |
| Affecter une application à un espace | Rien dans l'interface | **Manque réel** |
| Dispositions enregistrées | [PowerToys Workspaces](https://learn.microsoft.com/en-us/windows/powertoys/workspaces) relance des applications à leur place **[D]** | Peu lié aux bureaux virtuels **[H]** |
| Onglets universels | Rien | Couvert par WindowTabs, Groupy et TidyTabs |

## 4. Peut-on basculer sans libérer la capture ?

### Pourquoi le geste passe

Les raccourcis clavier vont à la fenêtre active, et un hyperviseur les intercepte pour l'invité. Les gestes suivent un autre chemin : Microsoft indique que les gestes globaux sont remis [au shell, et non à l'application](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/precision-touchpad-portal). **[D]**

### Le test réalisé sur votre PC

J'ai créé une « fausse VM » : une fenêtre plein écran qui avale les touches et enferme le pointeur. Les gestes ont été injectés par l'[API officielle](https://learn.microsoft.com/en-us/windows/win32/input-precisiontouchpad/createsyntheticpointerdevice2).

| Action pendant la capture | Résultat **[T]** |
|---|---|
| Ctrl+Win+flèche | Bloqué, le bureau ne change pas |
| Quatre doigts, VM vers hôte | 5 sur 5, en 252 à 260 ms |
| Quatre doigts, hôte vers VM | 5 sur 5, en 257 à 301 ms |
| Focus rendu à la VM au retour | 5 sur 5, sans clic |

Ces durées partent du premier contact et incluent environ 150 ms de mouvement des doigts. Elles indiquent quand Windows déclare le bureau changé, pas la fin de l'animation.

**Ce que ce test ne prouve pas**
- Un vrai hyperviseur peut capturer autrement, par exemple avec son propre pilote clavier.
- Des doigts réels sont moins réguliers qu'un geste simulé.
- La fluidité perçue n'a pas été mesurée.

### Le risque à long terme

Une application au premier plan peut désormais réclamer ces gestes avec [TouchpadGesturesController](https://learn.microsoft.com/en-us/uwp/api/windows.ui.input.touchpadgesturescontroller). Microsoft cite les clients de bureau à distance parmi les développeurs visés. **[D]** Si VMware ou Microsoft transmettent un jour les gestes à l'invité, le geste natif cessera de fonctionner dans cette application. Rien de tel n'apparaît dans les [nouveautés de VMware 26H2](https://techdocs.broadcom.com/us/en/vmware-cis/desktop-hypervisors/workstation-pro/26H2/release-notes/vmware-workstation-pro-26h2-release-notes.html), publiées le 17 décembre 2026. **[D]**

## 5. Compatibilité par environnement

Seule la dernière ligne a été testée, avec la fausse VM. Le reste vient de sources ou de déductions.

| Environnement | Geste à quatre doigts | Clavier | Réglage utile | Testable chez vous |
|---|---|---|---|---|
| **VMware Workstation** | Rapporté fonctionnel pour des VM **[R]** | Capturé ; Ctrl+Win peut servir de [touches de libération](https://communities.vmware.com/t5/VMware-Workstation-Pro/Passing-Hotkeys-to-Host-for-Windows-10-Virtual-Desktop-Switching/td-p/1409134) **[R]** | Préférences des raccourcis | Oui, [gratuit](https://knowledge.broadcom.com/external/article/368667/), compte Broadcom requis |
| **VirtualBox** | Probable **[H]** | [Capturé ; touche Hôte](https://docs.oracle.com/en/virtualization/virtualbox/7.1/user/Introduction.html) (Ctrl droit) pour libérer **[D]** | Désactiver la capture automatique du clavier **[R]** | Oui, libre et sans compte |
| **Hyper-V** | Probable **[H]** | La session améliorée [repose sur le Bureau à distance](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/enhanced-session-mode) **[D]** | Session améliorée | Non, édition Famille |
| **Windows Sandbox** | Probable **[H]** | Non vérifié | Aucun connu | Non, [absent de l'édition Famille](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/) **[D]** |
| **Bureau à distance** | Probable **[H]** | En plein écran, les touches Windows partent [par défaut vers l'autre PC](https://learn.microsoft.com/en-us/windows/win32/termserv/imsrdpclientsecuredsettings-keyboardhookmode) **[D]** | [`keyboardhook:i:0`](https://learn.microsoft.com/en-us/azure/virtual-desktop/rdp-properties) les garde en local **[D]** | Client oui, cible non |
| **Applications ordinaires** | Oui **[T]** | Normal | Aucun | Oui |

**Points d'attention communs [H]**
- Une VM étalée sur plusieurs écrans crée plusieurs fenêtres à déplacer ensemble.
- Un hyperviseur lancé en administrateur échappera à une application qui ne l'est pas. [DeskFlip](https://github.com/AaronFeng753/DeskFlip) signale déjà cette limite. **[R]**
- Le pointeur capturé doit être libéré au départ et repris au retour. Windows l'a fait avec la fausse VM.

## 6. API documentées et interfaces internes

| Besoin | Voie documentée | Voie interne | Constat |
|---|---|---|---|
| Savoir sur quel bureau est une fenêtre | [IVirtualDesktopManager](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) | | Fonctionne **[T]** |
| Déplacer la fenêtre d'un **autre** programme | Refusé : erreur « accès refusé » sur 3 essais sur 3 **[T]** | Oui | **Dépendance interne inévitable** |
| Créer, fermer ou changer de bureau | Simuler les raccourcis Windows ; fonctionne **[T]** | Oui, plus précis | Solution de repli disponible |
| Simuler un geste | CreateSyntheticPointerDevice2 | | Fonctionne **[T]**, documentation encore marquée « préversion » |
| Lire les doigts en arrière-plan | Raw Input, [exemple existant](https://github.com/emoacht/RawInput.Touchpad) | | Pavé détecté **[T]**, lecture non testée |
| Recevoir les gestes globaux | TouchpadGesturesController | | Présent **[T]**, mais seulement **au premier plan** |
| Miniatures en direct | [Miniatures DWM](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail) | | Non testées entre bureaux |
| Personnaliser l'animation native | Aucune trouvée | | À considérer comme impossible |

Les interfaces internes répondent sur votre version 26300. **[T]** Je n'y ai fait que des lectures.

**Fragilité après les mises à jour.** Une mise à jour de janvier 2025 a [cassé VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor/issues/99). En décembre 2026, un utilisateur de VirtualDesktop a signalé [une panne](https://github.com/MScholtes/VirtualDesktop/issues/114), disparue le lendemain après une autre mise à jour. **[R]**

**Parade recommandée :** isoler ces appels dans un petit module, vérifier les interfaces au démarrage et, en cas d'échec, passer en mode réduit. Ce mode garderait le geste natif et la création de bureaux par raccourci. Il ne pourrait plus ranger les VM automatiquement.

## 7. Bureaux natifs ou couche maison ?

| Critère | Bureaux natifs | Couche maison |
|---|---|---|
| Geste depuis une VM | **Gratuit, déjà fonctionnel** | À lire soi-même ; l'utilisateur doit d'abord désactiver le geste de Windows, comme avec des-k **[R]** |
| Fluidité | Celle de Windows | À construire avec des miniatures animées |
| Un écran à la fois | Impossible | **Possible** |
| Risque après mise à jour | Interfaces internes | Plus faible, API surtout documentées |
| Risque en cas de plantage | Faible | Fenêtres cachées à restaurer |
| VM plein écran | Rien à cacher | Comportement inconnu si on la masque **[H]** |

**Recommandation : commencer par les bureaux natifs.** Ils offrent le geste, l'animation et la reprise du focus. La couche maison ne se justifie que pour l'indépendance par écran. des-k et [IndepenDesk](https://github.com/harungecit/IndepenDesk) montrent qu'elle est réalisable. **[R]** Le risque de fenêtres perdues est réel : un [problème ouvert de des-k](https://github.com/CanaanGM/des-k/issues/50) signale qu'elles ne reviennent pas après un arrêt forcé.

## 8. Concurrents et place à prendre

| Projet | Ce qu'il apporte | Ce qu'il ne fait pas |
|---|---|---|
| [AutoSpaces](https://github.com/premekvibe/AutoSpaces) (Rust, GPL-3, 1★) | Un bureau par fenêtre maximisée ou plein écran, applications affectées à un bureau, environ 3 Mo de mémoire annoncés | Aucune mention des VM ; animations natives |
| [IndepenDesk](https://github.com/harungecit/IndepenDesk) (C#, 10★) | Bureaux par écran, glissement animé, vue d'ensemble, gestes convertis en raccourcis Windows | Aucune mention des VM ; un geste converti en raccourci risque d'être capturé par la VM **[H]** |
| [WindowAssist](https://github.com/DOBOFood/WindowAssist) (AutoHotkey, 3★) | Bureaux par écran, vue d'ensemble, placement automatique | Pas d'animation |
| **[des-k](https://github.com/CanaanGM/des-k)** (Rust, GPL-3, 4★, octobre 2026) | [Espaces par écran, vue d'ensemble, recherche de fenêtres, gestes lus directement, règles par application, restauration après redémarrage](https://canaangm.github.io/des-k/) ; bascule annoncée en 40 à 90 ms | Aucune mention des VM ; fondus plutôt que glissement ; **ses raccourcis ne répondent pas devant un Bureau à distance** |
| [WindowTabs](https://github.com/leafOfTree/WindowTabs) (F#, 1 080★) | Onglets, groupes, espaces enregistrés, gestes | Pas d'espaces façon macOS |
| [Groupy 2](https://www.stardock.com/products/groupy/) | Onglets soignés, payant avec essai | Pas de VM **[H]** |
| [TidyTabs](https://www.nurgo-software.com/products/tidytabs) | Onglets, gratuit pour un usage personnel | Idem **[H]** |
| [VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor) (Rust, 1 143★) | Bibliothèque pour les bureaux natifs | Exige 24H2 ou plus ; 26H2 non annoncé |
| [WindowsVirtualDesktopHelper](https://github.com/dankrusi/WindowsVirtualDesktopHelper) (988★) et [VirtualDesktop](https://github.com/MScholtes/VirtualDesktop) (804★) | Indicateur et commandes pour bureaux | Interfaces internes |
| [DeskFlip](https://github.com/AaronFeng753/DeskFlip) (C#, 5★) | Change de bureau en frottant les bords de l'écran | Se désactive en plein écran, donc inutile pour une VM |
| [FancyZones](https://learn.microsoft.com/en-us/windows/powertoys/fancyzones) et [MultiMonitorTool](https://www.nirsoft.net/utils/multi_monitor_tool.html) | Zones et gestion d'écrans | Pas d'espaces |
| VMware KVM | Bascule par raccourci entre VM VMware **[H]** | Un seul hyperviseur ; documentation introuvable lors de cette recherche |

**Y a-t-il une vraie place ?** Oui, mais étroite. L'intégration cohérente que vous imaginez existe déjà en grande partie dans des-k. Je n'ai en revanche trouvé aucun projet qui traite les VM comme des espaces à part entière. des-k et AutoSpaces pourraient l'ajouter, car ils ont déjà les fondations.

La différence doit donc venir de ce qu'un outil généraliste ne fait pas :
1. reconnaître chaque VM par son nom et la remettre toujours au même endroit ;
2. gérer le clavier : un raccourci unique qui marche aussi depuis la VM, là où des-k s'arrête ;
3. montrer dans une même vue l'hôte, les VM et les sessions distantes, avec leur état ;
4. offrir un vrai glissement, comme sur macOS.

**La demande n'est pas prouvée.** Je n'ai trouvé que quelques discussions, souvent anciennes, dont une [demande VirtualBox vieille de 19 ans](https://www.virtualbox.org/ticket/1415). Le public qui utilise des VM plein écran sur un portable est limité.

**Brevet aperçu.** [US10511674](https://patents.google.com/patent/US10511674B2/en), attribué à VMware et actif jusqu'en 2035, a un titre proche. Son texte porte sur le transfert d'une session d'un appareil à un autre, ce qui n'est pas votre idée. Ce n'est pas un avis juridique.

## 9. Un moteur Rust commun ?

Oui pour les données et les règles, non pour tout le reste.

| Module | Rôle | Partagé par |
|---|---|---|
| **Registre des fenêtres** | Suivre ouverture, plein écran, focus et fermeture | Tout |
| **Règles et sauvegarde** | « Cette VM va dans cet espace », dispositions | Tout |
| **Détecteurs de VM** | Un petit adaptateur par hyperviseur | Espaces, vue d'ensemble |
| **Fournisseur d'espaces** | Bureaux natifs, puis couche maison | Espaces, vue d'ensemble |
| **Entrées** | Raccourcis, lecture du pavé tactile | Espaces, onglets |
| **Rendu** | Miniatures et animations | Vue d'ensemble, couche maison |
| **Onglets** | Barre d'onglets accrochée aux fenêtres | Lui-même seulement |

Les **onglets** sont la partie la moins commune : ils doivent suivre chaque fenêtre au pixel près et gérer d'innombrables exceptions. Je les placerais en dernier, ou je conseillerais WindowTabs en complément.

**Bibliothèques envisagées :** `windows` pour les API, `winvd` (celle de VirtualDesktopAccessor) comme référence ou dépendance, sauvegarde en TOML. Pour rester léger : réagir aux événements, jamais de surveillance en boucle, et aucun rendu hors de la vue d'ensemble.

## 10. Le plus petit prototype utile : « Passe-VM »

**Promesse :** passez une VM en plein écran, elle obtient son propre bureau. Balayez pour en sortir. Quittez le plein écran, tout revient en place.

**Contenu**
- une icône près de l'horloge, sans fenêtre de réglages ;
- la détection du plein écran pour VirtualBox et VMware, puis pour la fausse VM ;
- la création d'un bureau à son nom, le déplacement de la fenêtre et la fermeture propre du bureau ;
- **un raccourci unique hôte/VM**, qui doit fonctionner pendant la capture ;
- un contrôle des interfaces internes au démarrage, avec mode réduit.

**Hors périmètre :** onglets, vue d'ensemble, animation maison, écrans indépendants.

**Ordre de travail**
1. Reprendre la fausse VM en Rust comme banc d'essai automatique.
2. Automatiser le bureau dédié avec elle.
3. Vérifier avec une VM Linux légère sous VirtualBox, puis sous VMware.
4. Ajouter le raccourci, partie la plus incertaine.

**Critères de réussite**

| Contrôle | Seuil proposé |
|---|---|
| Allers-retours par geste réel | 50 sur 50 par hyperviseur |
| Touches restées enfoncées | 0 |
| Focus et clavier rendus à la VM | 50 sur 50, sans clic |
| Bureau orphelin après plantage ou fermeture | 0 |
| Processeur au repos | Proche de 0 % |
| Mémoire | Moins de 15 Mo |

**On arrête si** le geste échoue avec VirtualBox **et** VMware, ou si des-k ou AutoSpaces (mode « plein écran seulement ») offre déjà la même expérience avec vos VM. **Ce second essai est à faire avant d'écrire du code.**

**Démo de 15 secondes :** Windows, un balayage, Ubuntu plein écran, un balayage, une autre VM, un balayage, retour à Windows. Aucune touche.

## 11. Feuille de route

Chaque étape doit être utile seule et peut être la dernière.

| Étape | Contenu | On continue si |
|---|---|---|
| **0. Essai à la main** | VM sur son bureau, geste réel, puis des-k et AutoSpaces | Il reste une gêne précise à supprimer |
| **1. Passe-VM** | Prototype ci-dessus | Les critères sont atteints sur deux hyperviseurs |
| **2. Fiabilité** | Bureau à distance, plusieurs VM, VM sur deux écrans, journal des pannes. Hyper-V et Sandbox avec l'aide de testeurs | Une mise à jour de Windows passe sans casse grave |
| **Décision** | Continuer seul, ou proposer le module VM à des-k ou AutoSpaces (GPL-3 tous les deux) | Une raison claire de rester indépendant existe |
| **3. Espaces persistants** | Applications et VM affectées, dispositions restaurées au démarrage | Vous l'utilisez chaque jour |
| **4. Vue d'ensemble** | Hôte, VM et sessions en miniatures, au clavier ou à la souris | Elle apporte plus que Win+Tab |
| **5. Écrans indépendants** | Couche maison en option, transitions animées, journal de restauration | Aucune fenêtre perdue lors de coupures forcées |
| **6. Onglets** | Groupes à onglets, ou intégration avec WindowTabs | Des utilisateurs le demandent |

Les étapes 3 à 5 referaient en grande partie des-k. Elles n'ont de sens que si la décision précédente est de rester indépendant.

## 12. Évaluation selon vos priorités

| Priorité | Évaluation | Raison |
|---|---|---|
| Faisabilité technique | **Forte** | Mécanisme central vérifié sur votre PC |
| Compatibilité entre hyperviseurs | **Probable** | Un seul témoignage ancien, aucun hyperviseur testé ici |
| Sensation native | **Forte** avec les bureaux natifs | C'est l'animation de Windows |
| Transitions fluides | **Forte** en natif, **incertaine** en maison | Votre écran DisplayLink sera exigeant |
| Peu de ressources | **Forte** | Événements seulement ; AutoSpaces annonce 3 Mo |
| Résistance aux mises à jour | **Moyenne** | Interfaces internes inévitables pour ranger les VM |
| Différence avec l'existant | **Faible** pour l'application complète, **moyenne** pour les VM | des-k couvre l'essentiel, sauf les VM |

## 13. Ce qui reste incertain

- Aucun hyperviseur réel n'a été testé. C'est la première chose à faire.
- Je n'ai pas vérifié si une VM reste en plein écran lorsqu'une interface interne la déplace vers un autre bureau.
- Je n'ai pas pu lire la documentation de VMware KVM ni la discussion VMware citée, connue par un extrait de recherche.
- Les prix actuels de Groupy et des licences professionnelles de TidyTabs n'ont pas été relevés.
- Les fonctions des concurrents viennent de leurs pages, pas d'essais.
