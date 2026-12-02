# Brief — Widget : VU-mètre en une seule barre fine, avec retombée douce (Claude, branche omarchy)

Suite de `BRIEF-widget-titre-vumetre.md` (commit `db5ed48`).

## Ce que JB a dit (02/12/2026)
- Après l'essai dans sa barre : « OK ça fonctionne. Par contre VU-mètre pas très esthétique. »
- Parmi trois propositions (points braille fins / une seule barre fine avec retombée douce comme un VU-mètre analogique / quatre points façon LED d'activité Amiga), avec lissage et couleur d'accent du thème dans tous les cas : « 2 ».

## Mission
Remplacer le VU-mètre ASCII par voie par **une seule barre fine et horizontale** qui suit le volume global, avec **attaque rapide et retombée douce** (lissage côté widget, pas de clignotement), dans la **couleur d'accent du thème** Omarchy, discrète, de largeur fixe réservée (le titre ne bouge plus quand la barre varie), visible seulement en lecture. Rester dans le style de la barre (kit `qs.Ui`, `Style`). Respecter le mouvement réduit (`Style.duration` à 0 : barre statique ou masquée). Le champ `levels` du fichier d'état peut rester ; ajouter un niveau global si utile, documenté dans `docs/etat.md`.

Tests habituels, `cargo build --release`, `smpltrckr omarchy install-plugin`, puis `omarchy restart shell` (refusé si la session est verrouillée : le signaler). Capture : une courte vidéo de la barre pendant la lecture (par exemple `wf-recorder` sur la zone de la barre, quelques secondes, convertie en GIF léger) dans `docs/media/`, si l'écran est actif ; sinon un rendu hors écran comme la dernière fois.

Rien n'est poussé. Commits au nom de JB (`git -c user.name=jbheren -c user.email=jb@lemaitrezor.com commit`), sans ligne d'attribution.

## Livrable
Section « VU-mètre, une barre » dans `docs/omarchy-avancement.md` (résumé court, capture), commit, puis arrêt.
