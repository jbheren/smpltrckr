# Avancement : intégration Omarchy (branche `omarchy`, 01/12/2026)

Brief : `docs/briefs/BRIEF-omarchy-etapes.md`, plan : `PLAN-omarchy.md`. Rien n'est publié : aucun push, aucun paquet AUR, aucune pull request. Rien n'a été écrit dans `~/.config` (tout a été essayé dans des dossiers temporaires).

## Résumé

1. Étape 1 faite : `src/paths.rs` (crate `directories`) centralise le socket et le fichier d'état ; l'éditeur publie `smpltrckr-state.json` (option b, JSON), documenté dans `docs/etat.md`.
2. Étape 2 faite : `packaging/arch/PKGBUILD` (`smpltrckr-bin` 0.1.0 depuis la release), `.desktop` générique, icônes SVG et PNG 256, README en/fr/ja.
3. Étape 3 faite : `omarchy/menu.jsonc`, lu sans erreur par le propre analyseur d'Omarchy.
4. Étape 4 en prototype : widget QML `jbheren.smpltrckr`, sous-commande `smpltrckr omarchy install-plugin`. Il n'a pas été chargé dans le vrai shell (voir « Reste »).
5. Le binaire reste neutre : aucun comportement Omarchy sauf le fichier d'état (désactivable : `SMPLTRCKR_STATE=off`) et la sous-commande facultative.
6. Tests : `cargo fmt --check`, `clippy -D warnings`, `cargo test` verts (78 + corpus 1) ; `node omarchy/plugin/test-model.js` vert.
7. Une dépendance ajoutée : `directories` (et `serde_json`, déjà présent via rmcp). Réseau utilisé pour `cargo add` (installation locale seulement).
8. Écart avec `AGENTS.md` : les commits n'ont pas de ligne `Co-Authored-By` (règle du dépôt : « No Co-Authored-By: Claude line »), alors que la consigne de la session en demandait une.

## Étape 1 : chemins et contrat d'état (commit `03dc2bc`, complété par le suivant)

Option b prise (fichier JSON), comme le plan le propose. Les chemins : `SMPLTRCKR_STATE`, sinon `$XDG_RUNTIME_DIR/smpltrckr-state.json`, sinon le dossier temporaire. Le chemin du socket est inchangé sous Linux (`mcp::socket_path` renvoie à `paths::socket_path`).

Vérifications (pty, `SMPLTRCKR_STATE` et `SMPLTRCKR_SOCKET` dans un dossier temporaire) :

```
idle: {"version":1,...,"title":"Kaze no Uta","playing":false,"row":0,"bpm":125,"speed":6,"agents":0,...}
play: {... "playing":true,"row":13,"bpm":100 ...}
exists after quit: False
```

## Étape 2 : paquet et lanceur

```
cd packaging/arch && makepkg -f          (dans une copie : les .desktop/.svg/.png sont des liens vers ../desktop/)
==> Finished making: smpltrckr-bin 0.1.0-1
pacman -Qlp : /usr/bin/smpltrckr, /usr/share/applications/smpltrckr.desktop,
              icons/hicolor/{scalable,256x256}/apps/smpltrckr.{svg,png}, licenses, doc
desktop-file-validate packaging/desktop/smpltrckr.desktop  -> OK
```

Les sommes sha256 du PKGBUILD sont celles des `.sha256` de la release v0.1.0 (x86_64 vérifiée par `sha256sum`). Dépendances : `alsa-lib glibc gcc-libs` (vérifié avec `ldd`). Non vérifié : l'apparition dans le lanceur (SUPER + ESPACE), car cela demande d'installer le paquet (`sudo`).

## Étape 3 : menu

`omarchy/menu.jsonc` : un sous-menu `smpltrckr` (ouvrir, ouvrir flottant), actions fixes, `when: command -v smpltrckr`. Contrôle : `MenuModel.readMenuJsonc` d'Omarchy (sous node) renvoie les 3 lignes attendues. Non fait : la copie dans `~/.config/omarchy/extensions/omarchy-menu.jsonc`. « Ouvrir le dernier morceau » et « rendre en WAV » ne sont pas faits : smpltrckr ne retient pas le dernier morceau.

## Étape 4 : widget (prototype)

Fichiers : `omarchy/plugin/{manifest.json,BarWidget.qml,Model.js,i18n/*.json,test-model.js}`. Il lit le fichier d'état une fois par seconde, affiche ▶ ou ■ et le titre, une infobulle (titre, lecture, agents), s'éclaire quand l'agent agit, se cache quand le fichier manque ou a plus de 6 s. Le clic lance la commande fixe `omarchy-launch-or-focus-tui --app-id=smpltrckr smpltrckr edit`. Risques du § 7 du plan : texte brut (`Text.PlainText` dans `BarIconButton`, titre nettoyé et borné par `Model.js`), aucune commande construite avec le fichier (test de titre piégé dans `test-model.js`).

```
node omarchy/plugin/test-model.js          -> model tests OK
omarchy plugin validate <dossier installé>  -> rc=0
smpltrckr omarchy install-plugin --dir /tmp/.../plugdir -> 6 fichiers copiés
```

Le fichier d'état réel d'une session (pty) passé dans `Model.parseState` : `visible:true, playing:true, row:13`, puis rafraîchi par le battement de 2 s.

## Reste

- Charger le widget dans le vrai shell : `smpltrckr omarchy install-plugin`, puis `omarchy bar put jbheren.smpltrckr`, et vérifier le rendu, le thème, le rechargement du shell. `qmllint` ne résout pas les modules `qs.*` ici : seule la syntaxe est contrôlée. Le rendu du libellé dans `BarIconButton` (`labelText`) et la propriété `active` sont lus dans les sources d'Omarchy, pas observés.
- Voir si l'apparition dans le lanceur et l'installation du paquet se passent bien (demande `sudo`).
- Le widget lit le fichier par sondage (1 s), faute d'avoir pu tester un `watchChanges` sur remplacement par `rename`.
- Pas de boutons lecture/arrêt (le contrat est en lecture seule).
- Version du shell Omarchy testée : celle installée le 01/12/2026 (non épinglée dans le README, à faire).
- Windows : `src/state.rs` utilise `std::os::unix` (comme le socket déjà).

## Besoin de JB

- [ ] Confirmer l'option b (fichier JSON) pour le contrat d'état (§ 6.3 du plan).
- [ ] Autoriser l'essai du widget dans ton shell (`smpltrckr omarchy install-plugin`, ajout à la barre), ou le faire toi-même.
- [ ] Publier `smpltrckr-bin` sur l'AUR ? (§ 6.1, rien n'est parti)
- [ ] Garder le widget (§ 6.2) avec ce périmètre : titre, lecture, agent, clic pour ouvrir ?
- [ ] Ajouter ou non la ligne `Co-Authored-By` demandée par la session malgré la règle d'`AGENTS.md` ?
- [ ] Proposer plus tard le menu « Installer » d'Omarchy (pull request publique, § 6.4) ?

## Titre et VU-mètre (02/12/2026)

Brief : `docs/briefs/BRIEF-widget-titre-vumetre.md`.

### Résumé

1. Chevauchement corrigé : le widget ne passe plus par `BarIconButton`, dont la largeur est fixée à celle d'une icône (`fixedWidth: slotSize`) alors que le libellé déborde, d'où l'icône voisine posée sur « K…ze no Uta ». Il s'appuie sur `WidgetButton` (clic, infobulle, enfoncement) avec une largeur calculée et réservée.
2. Titre borné à 160 px (réglable : `"maxWidth"` dans l'entrée du widget de `shell.json`, comme `omarchy.active-window`). Plus long, il défile en boucle à 30 px/s après 2,5 s de pause, avec une seconde copie pour éviter le saut ; plus court, il reste immobile. En mouvement réduit (`Style.duration` à 0), il est coupé par « … ».
3. VU-mètre : un caractère `▁▂▃▄▅▆▇█` par voie (8 caractères au plus, voies regroupées au-delà), à côté de ▶, seulement en lecture. À l'arrêt : ■ et le titre.
4. Canal : champ `levels` (0 à 8 par voie) ajouté au fichier d'état existant, réécrit toutes les 100 ms en lecture (200 ms sinon). `$XDG_RUNTIME_DIR` est en mémoire (tmpfs) : aucune écriture disque. Les niveaux sont lus par le fil de l'interface dans le moniteur sans verrou : rien n'est demandé au fil audio. Format toujours en version 1 (champ ajouté, ignoré par un lecteur qui ne le connaît pas). Documenté dans `docs/etat.md`.
5. Le widget lit le fichier 10 fois par seconde en lecture, 1 fois sinon.
6. Contrôles verts ; widget réinstallé chez JB et rechargé à chaud par le shell, sans erreur dans son journal.
7. **Captures grim non faites** : les deux écrans étaient en veille (DPMS off) puis verrouillés ; grim attend une image et bloque. À la place, rendu hors écran du vrai `BarWidget.qml` dans une copie du shell Omarchy (`QT_QPA_PLATFORM=offscreen`, `grabToImage`), ci-dessous.
8. L'éditeur ouvert chez JB (pid 2142316, lancé avant la mise à jour) tourne encore avec l'ancien binaire : il ne publie pas `levels`. Le VU-mètre n'apparaîtra qu'après avoir relancé smpltrckr.

### Vérifications

```
cargo fmt --check                          -> OK
cargo clippy --all-targets -- -D warnings  -> OK
cargo test                                 -> 79 passed (+ corpus 1)
node omarchy/plugin/test-model.js          -> model tests OK (VU, bornes, valeurs hostiles)
smpltrckr omarchy install-plugin ; omarchy plugin validate  -> rc=0
journal du shell : « Local plugin changed, reloading: jbheren.smpltrckr », aucune erreur
```

Fichier d'état en pty (`SMPLTRCKR_STATE` et `SMPLTRCKR_SOCKET` dans un dossier temporaire, release, `kaze-no-uta.mod`) :

```
Kaze no Uta True 13 [0, 0, 8, 0]
Kaze no Uta True 14 [0, 0, 7, 0]
Kaze no Uta True 15 [0, 0, 0, 0]
distinct writes over ~1.5 s of sampling: 10
stop: False []
exists after quit: False
```

Répartition des niveaux sur 4 s de `caribmem.mod` (corpus) : `0:72 1:1 2:8 3:17 4:14 5:14 6:6 7:12 8:16` (la voie 2 est muette dans ce passage).

Rendu hors écran (×2 ; de haut en bas : arrêt, lecture, titre long en lecture capté en plein défilement, titre long à l'arrêt ; les blocs gris sont des voisins, plus recouverts) :

![widget hors écran](media/widget-titre-vumetre-horsecran.png)

### Reste

- Captures grim de la vraie barre en lecture et à l'arrêt : à faire écran allumé, après avoir relancé l'éditeur.
- Barre verticale : seul ▶/■ s'affiche (pas de titre ni de VU), non essayé.

### Besoin de JB

- [ ] Relancer smpltrckr (nouveau binaire) puis, écran déverrouillé, me laisser prendre les deux captures grim (ou les prendre : `grim -g "$(slurp)" docs/media/barre-lecture.png`).
- [ ] La largeur de 160 px te va-t-elle ? Sinon `"maxWidth"` dans `shell.json`, ou je change la valeur par défaut.

## VU-mètre, une barre (02/12/2026)

Brief : `docs/briefs/BRIEF-widget-vumetre-2.md` (choix 2 de JB : une seule barre fine, retombée douce).

### Résumé

1. Le VU-mètre ASCII par voie est remplacé par **une barre fine horizontale** (28 × 3 px à l'échelle du thème, bouts arrondis) dans la **couleur d'accent du thème** (`Commons.Color.accent`, suit le thème à chaud), sur un rail de la même couleur à 20 % d'opacité.
2. **Largeur fixe réservée** : seul le remplissage varie, le titre ne bouge plus pendant la lecture. La barre n'apparaît qu'en lecture ; à l'arrêt, ■ et le titre (le widget se resserre une fois, en douceur).
3. **Balistique côté widget** (`Model.ballistics`, testée sous node) : attaque rapide (constante de 20 ms, pic atteint en moins de 100 ms) et retombée régulière (pleine échelle en 1,2 s), calculées à chaque image (`FrameAnimation`, arrêtée quand la barre est au repos). Le fichier arrive 10 fois par seconde : plus de saut ni de clignotement.
4. **Mouvement réduit** (`Style.duration` à 0) : barre masquée, ▶ seul.
5. **Fichier d'état** : nouveau champ `level` (mixage complet, 0 à 100, même échelle racine que `levels`), toujours en version 1 ; `levels` reste. Un éditeur plus ancien sans `level` : le widget prend la voie la plus forte. Documenté dans `docs/etat.md`.
6. Shell redémarré (`omarchy restart shell`, session non verrouillée), aucune erreur du widget dans son journal. Capture faite dans la vraie barre.

### Vérifications

```
cargo fmt --check                          -> OK
cargo clippy --all-targets -- -D warnings  -> OK
cargo test                                 -> 79 passed (+ corpus 1)
node omarchy/plugin/test-model.js          -> model tests OK (niveau, valeurs hostiles, balistique)
cargo build --release ; smpltrckr omarchy install-plugin ; omarchy plugin validate  -> rc=0
omarchy restart shell                      -> rc=0
```

Fichier d'état en pty (release, `caribmem.mod`, 5 s) : 44 écritures distinctes, `level` réparti `0:5 10:1 20:7 30:10 40:8 50:3 60:5 80:5` (par dizaine) ; à l'arrêt `level` 0 et `levels` vide ; fichier supprimé à la sortie.

Barre réelle (grim sur la zone du widget, ~20 images/s pendant 7 s de `kaze-no-uta.mod` puis l'arrêt) : sur les 35 px physiques de la barre, le remplissage monte jusqu'à 16 px d'une image à l'autre et redescend de 1 à 2 px par image.

![barre en lecture puis à l'arrêt](media/widget-vumetre-barre.gif)

### Reste

- Kaze no Uta est calme : la barre plafonne vers les deux tiers. Si JB la veut plus remplie, relever l'échelle de `level_percent` (une ligne).
- `wf-recorder` n'est pas installé : capture faite avec grim image par image (`sudo pacman -S wf-recorder` si on veut de vraies vidéos plus tard).

### Besoin de JB

- [ ] L'allure te va-t-elle (épaisseur 3 px, largeur 28 px, rail à 20 %) ?
- [ ] Retombée : 1,2 s pour la pleine échelle, ou plus lente / plus rapide ?

## Titre qui défile en lecture (02/12/2026)

Brief : `docs/briefs/BRIEF-widget-defilement.md` (« ce serait plus sympa si on avait un défilement du titre dans la zone »).

### Résumé

1. **En lecture**, le titre défile en continu dans une **zone fixe et réservée**, comme un afficheur d'autoradio : `titre · titre · …`, sans saut (le motif est répété autant de fois qu'il faut pour couvrir la zone, `Model.marqueeCopies`, testée sous node). Point séparateur à 35 % d'opacité, petite pause de 1,2 s au départ de la lecture, puis environ 28 px/s, décalage arrondi au pixel pour garder un texte net.
2. **Bords : coupe nette.** J'ai d'abord écrit un fondu (masque `MultiEffect`), mais je n'ai pas pu le voir : le rendu hors écran ne dessine pas les effets shader et Quickshell plante en Vulkan sans écran. Je ne livre pas ce que je n'ai pas vu, donc coupe nette, qui rend proprement (voir la capture).
3. **À l'arrêt**, titre immobile, en entier s'il tient, sinon coupé par « … ». La zone ne prend alors que la largeur du titre ; elle s'élargit en douceur au lancement, en même temps que la barre de niveau apparaît.
4. **Largeur par défaut ramenée de 160 à 120 px** (réglable par `maxWidth` dans `shell.json`) : sur 160 px, un titre court répété faisait une longue bande.
5. **Mouvement réduit** (`Style.duration` à 0) : pas de défilement, titre immobile comme à l'arrêt. Barre de niveau inchangée.

### Vérifications

```
cargo fmt --check                          -> OK
cargo clippy --all-targets -- -D warnings  -> OK
cargo test                                 -> 79 passed (+ corpus 1)
node omarchy/plugin/test-model.js          -> model tests OK (dont marqueeCopies)
cargo build --release ; smpltrckr omarchy install-plugin ; omarchy plugin validate  -> rc=0, copie installée identique aux sources
omarchy restart shell                      -> refusé : « Refusing to restart Omarchy shell while the session is locked. » (écrans en veille)
```

Rendu hors écran du vrai `BarWidget.qml` dans une copie du shell Omarchy (`QT_QPA_PLATFORM=offscreen`, `grabToImage` à 20 images/s, ×2), avec un faux fichier d'état : « Kaze no Uta » à l'arrêt, 9,5 s de lecture, puis l'arrêt.

![titre qui défile en lecture](media/widget-titre-defilement.gif)

Titre long, même rendu : en lecture il défile (« …nes du Port de Bre… », puis « …est (remix des aby… »), à l'arrêt « Les Sirènes du Po… ».

### Reste

- Le widget installé n'est pas encore chargé par le vrai shell (session verrouillée) : `omarchy restart shell` une fois déverrouillé.
- Pas de capture de la vraie barre : écrans éteints.

### Besoin de JB

- [ ] Déverrouiller, puis `omarchy restart shell` (ou me le laisser faire) et lancer une lecture.
- [ ] Coupe nette aux bords : ça te va, ou j'essaie le fondu écran allumé ?
- [ ] 120 px et 28 px/s : ça te va ?
