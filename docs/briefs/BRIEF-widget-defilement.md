# Brief — Widget : le titre défile dans sa zone pendant la lecture (Claude, branche omarchy)

Suite de `BRIEF-widget-vumetre-2.md` (commit `2eca47e`).

## Ce que JB a dit (02/12/2026, mot pour mot)
« C'est beaucoup mieux, ce serait plus sympa si on avait un défilement du titre dans la zone. »

## Constat
Aujourd'hui le titre ne défile que s'il dépasse la largeur maximale (160 px) ; « Kaze no Uta » est plus court, donc immobile.

## Mission
Pendant la **lecture**, le titre **défile en continu** dans une zone de largeur fixe, à la manière d'un afficheur d'autoradio ou de lecteur de modules : boucle sans saut (titre, séparateur discret, titre), vitesse calme et lisible, fondu ou coupe nette aux bords selon ce qui rend le mieux dans la barre. À l'**arrêt**, titre immobile (tronqué par « … » s'il est long). Zone de largeur fixe et réservée, éventuellement plus étroite que 160 px si c'est plus élégant (réglable par `maxWidth`). Mouvement réduit : pas de défilement. La barre de niveau reste telle quelle.

Tests habituels, `cargo build --release`, `smpltrckr omarchy install-plugin`, `omarchy restart shell` (le signaler si la session est verrouillée), petite vidéo GIF de la barre en lecture dans `docs/media/`.

Rien n'est poussé. Commits au nom de JB (`git -c user.name=jbheren -c user.email=jb@lemaitrezor.com commit`), sans ligne d'attribution.

## Livrable
Section « Titre qui défile en lecture » dans `docs/omarchy-avancement.md`, commit, puis arrêt.
