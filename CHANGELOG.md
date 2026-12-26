# Historique

## 0.1.0 (en développement, décembre 2026)

Première base de travail, tirée du prototype. Le prototype d'origine est intact sous l'étiquette `prototype-v0`.

### Fiabilité

- Chaque fenêtre est identifiée par son numéro, son processus et la date de création de celui-ci. Un numéro
  repris par une autre fenêtre n'est plus confondu avec l'ancienne.
- Journal de diagnostic : entrées, départs et leur raison, demandes de fermeture et leur origine, relances.
- La croix d'un onglet agit au relâchement, et seulement si l'appui a commencé dessus. Avant, un simple appui
  fermait la fenêtre, sans trace.
- Le gardien est relancé s'il est tué. Il ne rejoue plus que le journal du programme qu'il surveillait.
- Une application lente ne fait plus se réduire et revenir le groupe en boucle : TabSpace distingue l'effet tardif
  de ses propres demandes d'un geste de l'utilisateur. Une réduction restée incomplète est consignée et relancée.
- Une fenêtre dont l'écran d'origine a été débranché est rendue sur l'écran le plus proche, et non hors de vue.
- Le clic du milieu ne ferme un onglet que s'il a commencé dessus.
- Les onglets répondent même quand le menu Démarrer ou une notification a le clavier.
- L'onglet actif est mémorisé à l'arrêt. Un fichier de groupes illisible est mis de côté au lieu d'être écrasé.
- Un bureau virtuel dont l'auxiliaire meurt juste après l'avoir créé est supprimé.
- Une fenêtre détruite n'est plus prise pour une fenêtre cachée par son application.
- Un seul TabSpace par session, même avec deux lancements simultanés. `restore` arrête proprement un TabSpace en
  marche au lieu de défaire ses groupes dans son dos.
- Fermeture de session Windows prise en compte.

### Nouveautés

- Groupes mémorisés, reformés au lancement et complétés au retour d'une fenêtre attendue.
- Réglages : thème, hauteur de barre, regroupement, raccourcis, applications exclues.
- Couleurs de Windows : clair, sombre, accentuation, contraste élevé.
- Onglets déplaçables au clavier ; sélecteur utilisable au clavier.
- Ancrage de Windows : le groupe, barre comprise, occupe la même case qu'une fenêtre seule.
- Groupe recalé après un changement d'écran, de résolution ou de densité.

### Rapidité

- La barre n'est redessinée que si son image change : environ un quart de processeur en moins à chaque changement
  d'onglet.

### Organisation

- Un seul fichier devenu des modules séparés (`ARCHITECTURE.md`). Banc de comparaison avec WindowTabs.

## Prototype (25 décembre 2026)

Onglets, déplacement, redimensionnement, agrandissement, réduction, plein écran, détachement, bureaux virtuels,
gardien. Rapport : `docs/recherche/rapport-tabspace.md`.
