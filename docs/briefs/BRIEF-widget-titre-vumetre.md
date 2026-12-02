# Brief — Widget de barre : titre de largeur fixe qui défile, et mini VU-mètre ASCII (branche `omarchy`)

Lire `AGENTS.md`, `PLAN-omarchy.md`, `docs/omarchy-avancement.md`, `docs/etat.md`.

## Ce que JB a dit (02/12/2026, mot pour mot)
- Après l'essai du widget dans sa barre : « la largeur pour le titre n'est pas bonne. Soit on ajuste une largeur max avec le titre qui défile, soit on met une petite waveform en ASCII à côté du logo Play/Stop. »
- À la proposition de combiner les deux (titre de largeur fixe qui défile, mini VU-mètre ASCII qui ne bouge qu'en lecture, à l'arrêt seulement ■ et le titre) : « OK aussi pour titre et vumètre ».

## Constat
Dans la barre de JB, une icône voisine se superpose au début du titre (« K…ze no Uta ») : le widget ne réserve pas sa largeur. Le clic est corrigé (`35443dc`, ouvre ou ramène la fenêtre existante).

## Mission
1. Largeur du widget bornée et réservée (plus aucun chevauchement), titre qui défile doucement quand il est plus long que la place, immobile sinon. Rester dans le style de la barre Omarchy (kit `qs.Ui`, thème).
2. Mini VU-mètre ASCII (caractères ▁▂▃▄▅▆▇█ ou équivalent) à côté de ▶/■, animé seulement pendant la lecture. smpltrckr doit donc publier un niveau (par voie, ou global) assez souvent pour que ce soit vivant, sans coûter à l'audio ni écrire le disque en continu : à toi de choisir le moyen (fichier d'état plus fréquent dans `$XDG_RUNTIME_DIR`, autre canal) et de le documenter dans `docs/etat.md`. Le contrat reste en lecture seule, et le binaire reste neutre hors Omarchy.
3. Tests et contrôles habituels (`cargo fmt --check`, `clippy -D warnings`, `cargo test`, `node omarchy/plugin/test-model.js`), puis réinstaller le widget chez JB (`cargo build --release` puis `target/release/smpltrckr omarchy install-plugin` ; le binaire de `~/.local/bin/smpltrckr` est un lien vers `target/release`). Si la barre ne prend pas le nouveau code, `omarchy restart shell`. Capture d'écran de la barre (grim) en lecture et à l'arrêt.

Rien n'est poussé, aucune publication. Commits au nom de JB (`git -c user.name=jbheren -c user.email=jb@lemaitrezor.com commit`), sans ligne d'attribution (règle d'`AGENTS.md`).

## Livrable
Mise à jour de `docs/omarchy-avancement.md` (section « Titre et VU-mètre », résumé, captures dans `docs/media/`), commit, puis arrêt.
