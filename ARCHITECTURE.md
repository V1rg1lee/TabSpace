# Architecture

## Principe

Les fenêtres groupées restent **indépendantes**. TabSpace les empile au même endroit et place une barre
d'onglets juste derrière la fenêtre active, qui la recouvre de 10 pixels logiques. Aucune fenêtre n'est cachée,
rattachée, possédée ni modifiée de l'intérieur : pas d'injection, pas de pilote, pas de droits administrateur.

Conséquence voulue : si TabSpace disparaît à n'importe quel moment, les applications restent ouvertes, visibles
et utilisables. Il ne reste qu'à leur rendre leur place.

## Modèle

```
Espace   (à venir)   un bureau virtuel de Windows, plus tard une application plein écran ou une VM
 └─ Groupe            un cadre à l'écran, une barre
     └─ Onglet        une fenêtre d'application
```

Seuls Groupe et Onglet existent. L'Espace n'est aujourd'hui qu'une commande (« envoyer le groupe vers un
nouveau bureau »).

## Modules

Les dépendances vont vers le bas : `app` → `recovery`, `spaces` → `platform` → `model`. Une exception assumée :
`recovery` appelle `spaces` pour ramener une fenêtre sur son bureau d'origine.

| Module | Rôle | Appels à Windows |
|---|---|---|
| `model/geom` | Rectangles, place de la barre, densité | aucun |
| `model/tabs` | Ordre des onglets, onglet actif, héritier | aucun |
| `model/session` | Groupes mémorisés, rapprochement avec les fenêtres ouvertes | aucun |
| `model/settings` | Réglages, exclusions | aucun |
| `platform/window` | Accès sûr aux fenêtres étrangères, `Identity`, écrans | user32, dwmapi |
| `platform/gfx`, `icon`, `theme` | Dessin, icônes possédées, couleurs de Windows | gdi32, shell32 |
| `recovery/journal` | État d'origine, écrit **avant** toute modification | fichiers |
| `recovery/diary` | Journal de diagnostic, sans titre de fenêtre | fichiers |
| `spaces` | Bureaux virtuels, dans un **processus auxiliaire** | COM, en partie non documenté |
| `app/registry` | Registre des fenêtres groupées : identité, crochets, particularités | WinEvent |
| `app/groups` | Créer, rejoindre, quitter, dissoudre, exclure | |
| `app/placement` | Aligner, suivre, agrandir, réduire, vérifier, changement d'écran | |
| `app/bar`, `menu`, `picker` | Barre, menus, sélecteur | |
| `app/persist` | Lecture et écriture des groupes et des réglages | fichiers |
| `app/guard` | Lance le gardien et le remplace s'il meurt | |
| `app/commands` | Ordres en ligne de commande, relevé d'état pour les tests | |

## Processus

- **Principal** : un seul fil traite tout. Les événements passent par une file ; un événement reçu pendant un
  traitement attend son tour. Il n'y a donc ni verrou ni état partagé.
- **Gardien** (`--surveille <pid>`) : attend la fin du principal. Si celui-ci n'a pas rangé, il rejoue le journal.
  Un fil du principal le relance s'il est tué (5 fois au plus).
- **Auxiliaire** (`--bureaux …`) : exécute un appel sur les bureaux virtuels, puis se termine. Délai de 2,5 s. Ces
  interfaces ont déjà fait tomber le programme qui les appelait.

## Événements

Aucune interrogation périodique. Trois crochets WinEvent globaux (premier plan, déplacement, réduction) et trois
par fil d'application groupée. Les minuteries sont à un seul coup :

| Minuterie | Délai | Usage |
|---|---|---|
| `Settle` | 120 ms | fin d'un mouvement : décider du cadre |
| `Verify` | 120 ms, puis plus long | contrôler le résultat, relancer une application lente |
| `Follow` | 40 ms | cadence des fenêtres du dessous pendant un redimensionnement |
| `Display` | 700 ms | après un changement d'écran |

## Règles à ne pas casser

1. **Journal d'abord.** Si le journal ne peut pas être écrit, aucune fenêtre n'est touchée.
2. **Jamais d'attente sur une application étrangère.** `SWP_ASYNCWINDOWPOS`, `ShowWindowAsync`, délais courts.
3. **Un seul endroit ferme une fenêtre étrangère** : `Registry::close`, sur un geste de l'utilisateur, avec trace.
4. **Un numéro de fenêtre n'est pas une identité.** Comparer le processus et sa date de création (`Identity`).
5. **Une annonce de Windows peut arriver trop tôt.** Après chaque passage au premier plan, `verify` recontrôle.
6. **« Cachée » précède « détruite ».** On attend 100 ms avant de conclure qu'une application s'est cachée.
7. **Un journal appartient à un lancement.** Un gardien en retard ne rejoue pas celui du suivant.
8. **Un écho n'est pas un geste.** Une application lente obéit en retard. Réduire, rappeler ou ramener à la taille
   normale passe par `Registry`, qui reconnaît l'effet de nos demandes. Sinon le groupe se réduit et revient en boucle.
9. **Ne rien bouger tant que la touche Windows est enfoncée** sur une fenêtre ancrée : Win+← puis ↑ se compose.
10. **La barre refuse le clavier, sauf devant un panneau de Windows** (menu Démarrer, notification), et le décide au
    survol, avant le clic.

## Interfaces non documentées

| Interface | Où | Si elle change |
|---|---|---|
| `IVirtualDesktopManagerInternal`, vues d'application | `spaces`, processus auxiliaire | la commande « nouveau bureau » se grise |
| `AccentColor`, `ColorPrevalence` (registre) | `platform/theme` | repli sur `DwmGetColorizationColor`, ou couleurs par défaut |
| `AppsUseLightTheme` (registre) | `platform/theme` | thème clair, réglable à la main |

`IsWindowArranged` est documentée mais absente des bibliothèques d'import : elle est cherchée à l'exécution.

## Préparé, pas construit

- **Vue d'ensemble** : les vignettes DWM (`DwmRegisterThumbnail`) sont documentées. Elle lira les groupes sans
  changer leur modèle.
- **Espaces d'application plein écran et de VM** : `Group` porte déjà l'état plein écran ; `spaces` est le seul
  module à étendre.
- **Espaces par écran** : Windows change de bureau sur tous les écrans à la fois. Aucune solution documentée.
