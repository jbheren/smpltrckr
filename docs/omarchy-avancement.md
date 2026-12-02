# Avancement : intégration Omarchy (branche `omarchy`, 01/12/2026)

Brief : `BRIEF-omarchy-etapes.md`, plan : `PLAN-omarchy.md`. Rien n'est publié : aucun push, aucun paquet AUR, aucune pull request. Rien n'a été écrit dans `~/.config` (tout a été essayé dans des dossiers temporaires).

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
