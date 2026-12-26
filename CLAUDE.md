# TabSpace : consignes de développement

Gestionnaire d'espaces de travail pour Windows 11, en Rust. Lire `docs/STATUS.md` d'abord, puis `ARCHITECTURE.md`
(section « Règles à ne pas casser »).

## Commandes

```powershell
cargo fmt; cargo clippy --all-targets -- -D warnings; cargo test --lib
.\construire.ps1          # version optimisée, exécutables copiés ici
.\essais.ps1 rapides      # scénarios sur de vraies fenêtres ; ne pas toucher la souris
```

Le dossier de compilation doit avoir un chemin court (`CARGO_TARGET_DIR`), sinon l'éditeur de liens échoue.

## Règles

- Code, commentaires et documents en français simple. Pas de titre de fenêtre dans les journaux.
- Une seule dépendance (`windows-sys`). En ajouter une demande une raison écrite dans `ARCHITECTURE.md`.
- Chaque bloc `unsafe` porte un commentaire `SAFETY`. Les fenêtres étrangères passent par `platform/window`.
- Un défaut corrigé reçoit un scénario ou un test qui échouait avant.
- Ne pas écrire « corrigé » ou « compatible » sans essai. Sinon, « non vérifié » dans `docs/COMPATIBILITY.md`.

## Interdits sur le PC de l'utilisateur

- Redémarrer ou arrêter l'Explorateur : son dock RustyFiles l'empêche de revenir seul.
- Changer les réglages du pavé tactile, créer un dépôt public, publier une version, sans accord.
- Arrêter une application que l'essai n'a pas lancée. Le banc refuse de cliquer hors de ses fenêtres.

## Essais

- Les scénarios partagent la souris et l'écran : **un seul à la fois**.
- Un groupe créé par commande n'a pas toujours le droit au premier plan. `trio()` clique donc chaque onglet.
- « GÊNÉ » : quelqu'un a utilisé la souris pendant l'essai ; le banc recommence.
- `TABSPACE_TRACE=<fichier>` écrit chaque décision, mais ralentit assez pour cacher certaines courses.
