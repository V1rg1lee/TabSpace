# Mesures

26 décembre 2026, Windows 11 Famille 26300, écran 1920×1080 à 96 ppp. TabSpace 0.1.0 et WindowTabs 2026.11.20
(leafOfTree, exécutable officiel, empreinte vérifiée).

## Protocole

`banc comparer` traite les deux programmes de la même façon et les observe **de l'extérieur** :

- mêmes fenêtres d'essai, même taille, même place, mêmes clics réels ;
- aucune mesure ne vient du code interne de TabSpace ;
- mémoire et processeur : tous les processus du produit, gardien compris pour TabSpace ;
- WindowTabs en mode portable, limité aux fenêtres d'essai. Mise à jour automatique, remplacement d'Alt+Tab,
  regroupement dans la barre des tâches et activation au survol coupés, car TabSpace n'a pas l'équivalent ;
- un produit à la fois, passes alternées.

## Résultats

Un groupe de trois fenêtres, deux passes par produit ; quand elles diffèrent, les deux valeurs sont données.

| Mesure | TabSpace | WindowTabs |
|---|---|---|
| Mémoire privée | 5,4 Mo | 39,2 Mo |
| Ensemble de travail | 24,6 à 24,8 Mo | 67,0 à 67,4 Mo |
| Processeur au repos, sur 15 s | 0 ms | 0 à 31 ms |
| Processeur par changement d'onglet, sur 100 | 10,5 à 10,8 ms | 58 à 61 ms |
| Clic vers fenêtre active, médiane (95 %) | 13 ms (19) | 32 à 38 ms (48 à 49) |
| Clic vers pixels affichés, médiane (95 %) | 46 ms (48) | 179 ms (202 à 203) |
| Fenêtre déplacée à la souris, médiane | 6,3 à 6,4 ms | 5,1 à 5,3 ms |
| Retard de la barre sur la fenêtre, médiane (95 %) | 1,9 ms (3 à 4) | 3,9 à 4,3 ms (11) |
| Autres onglets à la nouvelle taille, après le relâchement | 0 ms | 7 à 8 ms |
| Démarrage jusqu'à la barre affichée | 98 à 116 ms | 1449 à 1514 ms |

Quatre groupes de trois fenêtres :

| Mesure | TabSpace | WindowTabs |
|---|---|---|
| Mémoire privée | 5,8 à 5,9 Mo | 45,1 à 45,7 Mo |
| Ensemble de travail | 25,5 à 25,7 Mo | 74,0 à 74,3 Mo |
| Processeur au repos, sur 15 s | 0 ms | 0 à 16 ms |
| Démarrage jusqu'aux quatre barres | 187 à 199 ms | 1351 à 1380 ms |

WindowTabs déplace la fenêtre un peu plus vite : pour les autres mesures, TabSpace est devant.

**Démarrage** : TabSpace relit ses groupes, WindowTabs reforme les siens selon ses règles. Le résultat visible est le
même, pas le travail. Un délai voulu dans WindowTabs n'est pas exclu.

**Au passage**, ces mesures ont montré que TabSpace redessinait sa barre même quand rien n'avait changé. Corrigé :
de 14 à 16 ms de processeur par changement, on passe à 11 ms environ.

## À lire avec prudence

- **Ce ne sont pas des produits équivalents.** WindowTabs propose bien plus : règles de regroupement, onglets côte à
  côte, aperçus, remplacement d'Alt+Tab, palette de commandes. Une partie de sa mémoire sert à cela, même coupé.
- **WindowTabs repose sur .NET** : son moteur d'exécution compte dans sa mémoire, quoi que fasse le programme.
- « Pixels affichés » s'arrête quand la couleur lue à l'écran change. Ce n'est pas la lumière émise par l'écran, et
  la lecture ajoute elle-même jusqu'à une image de retard.
- Fenêtres d'essai simples : une application lourde met plus de temps à se redessiner, avec l'un comme avec l'autre.
- Un seul PC, une seule journée. Un écart de quelques millisecondes ne prouve rien.

## Refaire les mesures

```powershell
$env:BANC_PRODUIT = 'tabspace'; .\banc.exe comparer
```

Pour WindowTabs : `BANC_PRODUIT=windowtabs`, et `BANC_WINDOWTABS` avec le chemin de l'exécutable, placé dans un
dossier à part. `BANC_GROUPES=4` mesure quatre groupes de trois fenêtres au repos.
