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

@RESULTATS@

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
