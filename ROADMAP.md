# Feuille de route

Espaces → Groupes → Onglets. Une étape commence quand la précédente tient.

## 1. Fondation fiable (en cours)

Usage quotidien des onglets : groupes mémorisés, réglages, reprise après panne, preuves de compatibilité.
Fin de l'étape quand les points **P1** de [docs/STATUS.md](docs/STATUS.md) sont réglés et après deux semaines
d'usage réel sans fenêtre perdue ni intervention manuelle.

## 2. Confort

- Démarrage avec Windows, au choix de l'utilisateur.
- Barre lisible par le Narrateur (UI Automation).
- Aperçu d'un onglet au survol (vignettes DWM).
- Règles « cette application rejoint toujours ce groupe ».
- Installation et mise à jour propres.

## 3. Vue d'ensemble

Une page qui montre tous les groupes et leurs onglets. Lecture seule d'abord : elle ne déplace rien.

## 4. Espaces

- Un groupe envoyé sur son propre bureau (déjà possible) devient un espace nommé, qui se referme seul.
- Applications plein écran, puis VM : voir `docs/recherche/rapport-espaces-vm.md`.

## 5. À étudier

- **Espaces par écran** : Windows change de bureau sur tous les écrans à la fois. Aucune interface documentée ne
  permet autre chose.
- **Gestes propres à TabSpace** : inutiles tant que les réglages de Windows suffisent.

## Écarté

Injection dans les applications, pilote, droits administrateur, modification de l'Explorateur, enregistrement de
gestes à la place de Windows.
