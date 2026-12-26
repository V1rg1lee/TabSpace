# Compatibilité

**Vérifié** : un essai automatique ou manuel l'a montré, sur ce PC. **Non vérifié** : rien ne permet de l'affirmer.
Matériel d'essai : Windows 11 Famille 26300, écrans de 1920×1080 et 3440×1440.

## Applications

| Application | État | Particularités |
|---|---|---|
| Firefox | vérifié : onglets, agrandir, réduire | F11 non vérifié |
| VS Code | vérifié, F11 compris | agrandi, il devient une fenêtre normale qui remplit l'écran |
| RustyFiles | vérifié | deux fenêtres ont disparu pendant les essais du 25 décembre, cause inconnue |
| Calculatrice | vérifié | lente à se replacer ; une fenêtre a disparu le 25 décembre, cause inconnue |
| Taille minimale ou fixe, sans gestion du DPI, lente | vérifié avec des fenêtres d'essai | une fenêtre à taille fixe garde sa taille |
| Application lancée en administrateur | **non vérifié** | refusée avec un message : Windows interdit de la déplacer |
| Discord, Bloc-notes, Spotify, Office, jeux | **non vérifié** | évités pour ne pas toucher à vos comptes et documents |

## Windows

| Fonction | État |
|---|---|
| Agrandir, restaurer, réduire, rappeler | vérifié |
| Win+D, aller et retour | vérifié : trois allers-retours, sur un bureau à part |
| Snap au clavier (Win+flèches) | vérifié : gauche, droite, coins, et retour ; le groupe, barre comprise, occupe la même case qu'une fenêtre seule |
| Snap à la souris (bord d'écran, menu du bouton agrandir) | **non vérifié** |
| Assistant d'ancrage | propose aussi les autres onglets du groupe : gênant, non corrigé |
| Plusieurs écrans | vérifié : passage d'un écran à l'autre, trois écrans de même densité |
| Densités différentes d'un écran à l'autre | **non vérifié** : les trois écrans sont à 96 ppp |
| Écran débranché, changement de résolution | annonce simulée : vérifié ; vrai débranchement : **non vérifié** |
| Bureaux virtuels, balayage à quatre doigts | vérifié (geste injecté) ; la barre ne suit pas l'animation |
| Thème clair, sombre, accentuation | vérifié à l'œil sur des fenêtres d'essai, barre normale et compacte ; changement de thème en cours d'usage : **non vérifié** |
| Menu Démarrer ou notification au premier plan | vérifié : un clic sur un onglet l'active quand même |
| Contraste élevé | **non vérifié** |
| Alt+Tab, barre des tâches | montrent chaque fenêtre du groupe ; choisir une fenêtre active son onglet |
| Narrateur | **non pris en charge** : la barre ne se décrit pas |
| Écran tactile, stylet | **non vérifié** |
| Vrai redémarrage de Windows | **non vérifié** ; simulé par la fermeture de session et le remplacement des fenêtres |
| Redémarrage de l'Explorateur | **non vérifié**, et à ne pas faire sur ce PC (voir plus bas) |

## Autres programmes

- **Dock de RustyFiles** : il garde une fenêtre `Shell_TrayWnd`, celle qui signale à Windows qu'un bureau est déjà
  présent. Un Explorateur redémarré la voit et s'arrête aussitôt. Ce conflit existe sans TabSpace, établi par lecture
  seule. Il n'est pas corrigé ici : la correction appartient à RustyFiles.
- **WindowTabs et outils semblables** : ne pas grouper la même fenêtre dans deux programmes.

## Les 36 pixels de la barre

| Piste | Verdict |
|---|---|
| Barre compacte de 28 px | **disponible** dans les réglages |
| Barre posée sur la barre de titre de l'application | écarté par défaut : elle couvrirait les onglets de Firefox, le menu de VS Code et les boutons de fenêtre |
| Barre qui n'apparaît qu'au survol | possible, à essayer après l'étape de stabilisation |
| Retirer la barre de titre de l'application | refusé : il faudrait modifier la fenêtre d'un autre programme |
