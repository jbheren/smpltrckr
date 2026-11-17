# Plan — smpltrckr comme plugin Omarchy (sans cesser d'être un programme Linux ordinaire)

Préparé le 17/11/2026 par le planner, à la demande de JB : « préparer l'implémentation de smpltrckr en tant que plugin omarchy. Attention je veux que ça puisse continuer de fonctionner sur un linux classique, et plus tard sur mac ou windows. »
Rien n'est implémenté. Ce document propose un découpage et des décisions à prendre ; il complète `PLAN.md` (§ « Publication comme plugin Omarchy ») et `AGENTS.md` (« Omarchy plugin », « macOS », « Windows »).

## 1. Ce qui existe déjà (relevé dans le code le 17/11)
- **Thème** : `src/tui/theme.rs` lit `~/.local/state/omarchy/current/theme/colors.toml` quand il existe, recharge au changement de thème, et retombe sur les couleurs classiques sinon (`--theme omarchy|classic`). C'est déjà le bon modèle : **Omarchy détecté à l'exécution, jamais exigé**.
- **Mode « live »** : l'éditeur ouvert écoute un socket local (`$XDG_RUNTIME_DIR/smpltrckr.sock`, sinon `smpltrckr-$USER.sock` dans le dossier temporaire) ; le serveur MCP s'y connecte.
- **Distribution** : binaires Linux x86_64 et ARM64 publiés sur GitHub (v0.1.0), GPL-3.0, Rust (Ratatui, cpal, rmcp).

## 2. Ce que « plugin Omarchy » peut vouloir dire (d'après la documentation d'Omarchy installée)
Omarchy distingue plusieurs niveaux d'intégration ; on peut les prendre un par un.

| Niveau | Ce que c'est dans Omarchy | Pour smpltrckr | Marche hors d'Omarchy ? |
|---|---|---|---|
| **N1 Paquet** | Les apps tierces s'installent par un paquet (`omarchy-install-app '<nom>' <paquet>` appelle `omarchy-pkg-add`) | Paquet AUR `smpltrckr-bin` (binaire de la release GitHub) et éventuellement `smpltrckr` (compilé) | Oui : tout Arch ; ailleurs l'archive de release et `cargo install` restent |
| **N2 Lanceur** | Une TUI a une entrée `.desktop` ; Omarchy la lance par `xdg-terminal-exec --app-id=TUI.tile` ou `TUI.float` (`omarchy-tui-install`) | Le paquet installe un `.desktop` **générique** (`Terminal=true`) et une icône hicolor ; sous Omarchy, l'utilisateur peut créer l'entrée « à la Omarchy » avec `omarchy-tui-install smpltrckr smpltrckr tile <icône>` (documenté dans le README) | Oui : `.desktop` standard |
| **N3 Menu Omarchy** | Le menu se complète en JSONC (`~/.config/omarchy/extensions/omarchy-menu.jsonc` : `icon`, `label`, `action`, `when`) | Un extrait prêt à coller (ouvrir smpltrckr, ouvrir le dernier morceau, rendre en WAV), plus tard une proposition d'ajout au menu « Installer » d'Omarchy (pull request en amont) | Sans objet ailleurs, sans effet de bord |
| **N4 Plugin du shell** | Plugins Quickshell en QML sous `~/.config/omarchy/plugins/<id>/` avec `manifest.json` (`bar-widget`, `panel`, `overlay`, `service`), rechargés à chaud | Un **widget de barre** `jbheren.smpltrckr` : morceau en cours, lecture ou arrêt, activité de l'agent ; un clic ouvre ou met au premier plan smpltrckr | Sans objet ailleurs ; le binaire ne dépend pas du widget |
| **N5 Crochets** | `~/.config/omarchy/hooks/theme-set.d`, `font-set.d` | Inutiles : le thème est déjà suivi par lecture de `colors.toml` | — |

Le « vrai » plugin Omarchy au sens de la documentation, c'est le **N4**. Les N1 à N3 rendent smpltrckr installable et lançable comme une app d'Omarchy ; ils sont utiles partout.

## 3. Règle d'architecture : un cœur, des couches facultatives
- **Le binaire `smpltrckr` ne contient rien de spécifique à Omarchy**, sinon des détections à l'exécution (comme le thème aujourd'hui). Aucune dépendance de compilation à Omarchy.
- **Tout ce qui est Omarchy vit à côté** : `packaging/arch/` (PKGBUILD AUR), `packaging/desktop/` (`.desktop` générique, icônes), `omarchy/menu.jsonc` (extrait), `omarchy/plugin/` (QML et `manifest.json` du widget).
- **Un contrat d'état stable pour les couches extérieures** (N4 et plus tard d'autres systèmes) : l'éditeur publie son état (titre, position, lecture, dernière action de l'agent) par le canal local déjà là. Deux options à trancher : (a) une commande `status` sur le socket live, qui répond en JSON ; (b) un petit fichier JSON dans le dossier d'exécution, réécrit à chaque changement, que le QML lit avec un `FileView` de Quickshell. (b) est plus simple côté QML et portable ; (a) évite un fichier.
- **Installation du widget** : un paquet ne doit pas écrire dans `~/.config`. Soit une sous-commande `smpltrckr omarchy install-plugin` qui copie `omarchy/plugin/` dans `~/.config/omarchy/plugins/jbheren.smpltrckr/`, soit l'installation manuelle documentée. Le widget suit les règles d'Omarchy : texte en `Text.PlainText` (les titres de morceau viennent de fichiers), traductions en `i18n/*.json` (au moins `en` et `fr`, plus `ja` puisque le README existe en japonais), durées par `Style.duration`.

## 4. Portabilité (macOS, Windows plus tard)
- **Chemins** : passer les emplacements (socket, état, réglages) par une seule fonction, avec le crate `directories` (XDG sous Linux, `~/Library/...` sous macOS, `%APPDATA%` sous Windows), au lieu de chemins XDG écrits en dur. Le socket actuel tombe déjà sur le dossier temporaire hors XDG.
- **Transport live** : socket Unix sous Linux et macOS ; sous Windows, tube nommé ou HTTP local avec jeton (déjà noté dans `AGENTS.md`). Le contrat d'état du § 3 doit passer par la même abstraction.
- **Son** : cpal couvre ALSA/PipeWire, CoreAudio, WASAPI ; rien de spécifique à Omarchy.
- **Clavier** : la touche Option et l'AZERTY Mac (déjà noté).
- **Paquets** : AUR pour Arch et Omarchy ; plus tard un tap Homebrew pour macOS et winget ou Scoop pour Windows ; les binaires de release restent la base commune (le workflow `release.yml` ajoute macOS et Windows le moment venu).

## 5. Étapes proposées (une à la fois, chacune avec sa fin)
1. **Chemins et contrat d'état** dans le cœur (`directories`, fonction unique ; commande `status` ou fichier d'état), sans rien d'Omarchy. *Fin* : tests, rien ne change pour l'utilisateur Linux, le contrat est documenté dans `docs/`.
2. **N1 + N2** : `packaging/arch/PKGBUILD` (`smpltrckr-bin` depuis la release), `.desktop` générique, icônes ; README : installation AUR et commande `omarchy-tui-install`. *Fin* : `makepkg` propre en local, l'app apparaît dans le lanceur Omarchy (SUPER + ESPACE) et dans un autre environnement de bureau. **Publication AUR : décision de JB.**
3. **N3** : `omarchy/menu.jsonc` documenté. *Fin* : l'entrée apparaît dans le menu Omarchy après copie.
4. **N4** : widget de barre `jbheren.smpltrckr` (QML, manifeste, i18n), lu depuis le contrat d'état ; sous-commande d'installation. *Fin* : le widget suit lecture et arrêt en direct, change avec le thème, survit au rechargement du shell ; aucune régression sans Omarchy.
5. **Plus tard** : pull request à Omarchy pour proposer smpltrckr dans le menu « Installer » (décision de JB) ; portages macOS et Windows (§ 4).

## 6. Décisions pour JB (oui / non)
1. Publier un paquet AUR `smpltrckr-bin` (binaire de release) ? Et un `smpltrckr` compilé ?
2. Faire le widget de barre (N4) ? Si oui : afficher le titre et l'état de lecture, l'activité de l'agent, des boutons lecture et arrêt ?
3. Contrat d'état par fichier JSON (option b, plus simple) plutôt que par commande sur le socket (option a) ?
4. Proposer plus tard smpltrckr au menu « Installer » d'Omarchy (pull request publique) ?

## 7. Risques
- Le QML du shell tourne sans bac à sable dans un processus permanent : un titre de morceau piégé ne doit jamais être interprété (texte brut obligatoire), et le widget ne lance jamais de commande construite avec des données du fichier d'état.
- Le format des plugins d'Omarchy évolue vite (version installée lue le 17/11) : épingler la version testée dans le manifeste et le README.
- Un paquet AUR et une pull request en amont sont publics : rien ne part sans l'accord de JB (règle d'`AGENTS.md`).
