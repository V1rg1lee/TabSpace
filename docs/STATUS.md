# État au 26 décembre 2026, version 0.1.0

## En bref

TabSpace peut être **essayé au quotidien**, en gardant à l'esprit les points P1 ci-dessous. Groupes multiples et mémorisés,
thèmes, réglages, exclusions, Snap au clavier et Win+D fonctionnent. Les 36 scénarios passent sur la version actuelle.

Rien n'est publié : dépôt local, sans adresse distante.

## Fenêtres disparues : ce que l'on sait

Le 25 décembre, une fenêtre Calculatrice et deux fenêtres RustyFiles, ouvertes pour les essais, ont disparu.
**La cause n'est pas trouvée. Le problème n'est pas déclaré résolu.**

Établi :

- Le journal de RustyFiles et ceux de Windows ne disent rien de ces fermetures.
- La Calculatrice a disparu entre l'arrêt forcé de l'Explorateur et l'essai suivant, son programme toujours en
  marche. C'est compatible avec une fenêtre morte avec l'Explorateur, sans le prouver.
- Les écrans se sont débranchés à 23 h 05, sans doute une mise en veille. Cela explique le changement de résolution
  constaté ce soir-là, pas les disparitions.
- Le prototype fermait une fenêtre dès l'appui sur la croix d'un onglet, sans trace, et sur un clic du milieu commencé
  ailleurs. C'est une cause **possible**, non démontrée. Les deux défauts sont corrigés et testés.

Désormais, chaque départ est écrit dans `etat\diagnostic.log` avec sa raison et l'origine d'une éventuelle demande
de fermeture. 

**Endurance avec de vraies applications** (Firefox, VS Code, RustyFiles, Calculatrice), ouvertes pour l'essai : 9 passes
terminées, 703 actions, 27 arrêts brutaux de TabSpace. Aucune fenêtre n'a disparu. La disparition n'a donc pas été
reproduite, ce qui ne prouve pas qu'elle ne reviendra pas. Une dixième passe a échoué pour une autre raison (point 4),
deux ont été interrompues par la sécurité du banc : une fenêtre étrangère était devant.

## Réduction incomplète

**Cause trouvée.** Une application lente exécute nos demandes en retard. TabSpace prenait leur effet pour un geste de
l'utilisateur : le groupe se réduisait et revenait en boucle, ou une fenêtre restait affichée. Reproduit par le scénario
`reductions`, avec une fenêtre d'essai volontairement lente, puis corrigé : trois passes de 18 réductions réussies.

**Reste un cas ouvert** : sur dix passes d'endurance, une réduction est restée incomplète, juste après un arrêt brutal
suivi d'une relance. TabSpace n'a rien écrit à ce moment. Cause inconnue, non reproduit ensuite. Le banc nomme
désormais la fenêtre qui résiste.

## Points à traiter, par priorité

**P1 : à régler avant un usage quotidien sans réserve**

| # | Point | État |
|---|---|---|
| 1 | Disparitions de fenêtres inexpliquées | instrumenté, à surveiller en usage réel |
| 2 | Vrai redémarrage de Windows avec des groupes mémorisés | non essayé |
| 3 | Application lancée en administrateur | refus programmé, non essayé |
| 4 | Une réduction incomplète, une fois sur dix passes, après un arrêt brutal | cause inconnue, voir plus haut |

**P2 : gênant, contournement possible**

| # | Point | État |
|---|---|---|
| 5 | L'assistant d'ancrage propose les autres onglets du groupe | Échap le ferme ; pas de solution documentée |
| 6 | La barre n'existe pas pour le Narrateur | UI Automation à écrire |
| 7 | Un bureau peut rester orphelin si Windows répond après le délai de 2,5 s | rare ; à fermer dans Win+Tab |
| 8 | Si l'application active plante, Windows choisit la fenêtre qui reçoit le clavier | voulu : forcer séparerait l'image et le clavier |
| 9 | F11 dans Firefox | non essayé dans un groupe |

**P3 : confort**

| # | Point |
|---|---|
| 10 | Pas de démarrage avec Windows |
| 11 | La barre disparaît puis réapparaît pendant l'animation entre bureaux |
| 12 | Alt+Tab montre chaque fenêtre du groupe |

## Essais

Résultats du 26 décembre, détail dans `docs/resultats/`. 27 tests unitaires et 36 scénarios sur 36 (`scenarios.txt`), endurance
(`endurance.txt`), comparaison avec WindowTabs (`comparaison.txt`).
