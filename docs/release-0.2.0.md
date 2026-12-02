# smpltrckr 0.2.0 — compte rendu de publication (02/12/2026)

Brief : `docs/briefs/BRIEF-release-0.2.0.md`.

## Résumé

1. `omarchy` fusionnée dans `main` (commit de fusion `0388a33`, avec `829f902`). Les briefs de travail sont rangés dans `docs/briefs/` (références mises à jour dans `docs/omarchy-avancement.md`).
2. Version 0.2.0 : `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` (notes en anglais), README en/fr/ja (liens v0.2.0, section « Omarchy extras »), `AGENTS.md` (état du projet).
3. Tests verts avant push : `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test` (79 + 1 réussis, 2 ignorés), `node omarchy/plugin/test-model.js` (« model tests OK »).
4. `main` et le tag `v0.2.0` sont poussés. CI `main` : succès. Release : succès, binaires x86_64 et aarch64 publiés, sommes vérifiées (`sha256sum -c` : OK).
5. Les notes de la release GitHub sont remplacées par la section 0.2.0 du changelog (`gh release edit --notes-file`).
6. `packaging/arch/PKGBUILD` en 0.2.0 avec les vraies sha256 des archives, et maintenant aussi des trois fichiers locaux (plus de `SKIP`). `makepkg -f` : toutes les sommes « Passed », paquet construit, `smpltrckr --version` → `smpltrckr 0.2.0`. Rien n'a été installé.
7. AUR : `packaging/aur/smpltrckr-bin/` (PKGBUILD, `.SRCINFO`, fichiers réels via `cp -L`) produit par `scripts/prepare-aur.sh`. Construit sans erreur dans une copie temporaire. Le nom `smpltrckr-bin` est libre sur l'AUR (requête RPC : 0 résultat). **Rien n'est poussé.**
8. Omarchy : le dépôt s'appelle maintenant `omacom/omarchy`. Les règles demandent que les idées de fonctionnalité passent par les Discussions (catégorie Suggestions), pas directement par une PR. Les entrées du menu Install installent des paquets du dépôt signé d'Omarchy : une ligne de menu ne suffit pas, il faut qu'ils acceptent d'héberger `smpltrckr-bin`.
9. Proposition rédigée (ci-dessous) et diff d'une ligne commité dans un clone local, sur la branche `smpltrckr-install-entry`. `test/shell.d/menu-test.sh` : rc=0, 125 « ok ». **Rien n'est ouvert publiquement.**
10. À signaler : la CI avertit que Node 20 est déprécié (`actions/checkout@v4`, `upload/download-artifact@v4`), comme prévu dans `AGENTS.md`. Les briefs poussés contiennent une ligne qui décrit ton installation locale, dans `docs/briefs/BRIEF-widget-titre-vumetre.md` ; elle est aussi dans l'historique, donc la supprimer du fichier ne l'effacerait pas.

## Liens publiés

- Release : https://github.com/jbheren/smpltrckr/releases/tag/v0.2.0
- Archives : `smpltrckr-v0.2.0-x86_64-linux.tar.gz` (sha256 `b646b6dd…d15c`), `smpltrckr-v0.2.0-aarch64-linux.tar.gz` (sha256 `d35fe577…3f63`)
- Run de release : https://github.com/jbheren/smpltrckr/actions/runs/46930247662
- Changelog : https://github.com/jbheren/smpltrckr/blob/main/CHANGELOG.md

## Installer le paquet localement (toi)

```sh
cd packaging/arch && makepkg -si        # depuis la racine du dépôt
```

## AUR : commandes pour toi

Prérequis : un compte AUR avec ta clé SSH publique enregistrée (https://aur.archlinux.org, « My Account »). Tu peux ajouter ton e-mail à la ligne `# Maintainer:` si tu le souhaites (c'est l'usage sur l'AUR, mais ce n'est pas obligatoire).

```sh
ssh -T aur@aur.archlinux.org                     # doit répondre avec ton nom d'utilisateur AUR
git clone ssh://aur@aur.archlinux.org/smpltrckr-bin.git ../aur-smpltrckr-bin   # depuis la racine du dépôt ; dépôt vide : avertissement normal
scripts/prepare-aur.sh                           # depuis la racine du dépôt ; régénère le dossier (déjà à jour)
cp packaging/aur/smpltrckr-bin/{PKGBUILD,.SRCINFO,smpltrckr.desktop,smpltrckr.svg,smpltrckr-256.png} ../aur-smpltrckr-bin/
cd ../aur-smpltrckr-bin
git add PKGBUILD .SRCINFO smpltrckr.desktop smpltrckr.svg smpltrckr-256.png
git commit -m "smpltrckr-bin 0.2.0"
git push origin master                           # publie le paquet
```

À chaque nouvelle version : mettre à jour `packaging/arch/PKGBUILD` (pkgver, sha256), relancer `scripts/prepare-aur.sh`, recopier, commit, push.

## Proposition à Omarchy

Le guide de contribution (`default/agents/skills/omarchy-contribute`) dirige les suggestions vers https://github.com/omacom/omarchy/discussions/categories/suggestions et demande, pour une PR, le modèle « What changes / Verification / Screenshots », une capture si la modification se voit, et une ligne de signature si le texte est écrit par une machine. Je propose donc d'ouvrir d'abord la Discussion. La PR ne vient qu'ensuite, s'ils acceptent d'héberger le paquet.

### Texte de la Discussion (Suggestions)

**Title:** Suggestion: smpltrckr, a terminal music tracker, in Install > CLI

> smpltrckr is a ProTracker-style `.mod` tracker for the terminal (GPL-3.0, Rust, Linux x86_64 and aarch64 binaries): https://github.com/jbheren/smpltrckr
>
> It already fits in with Omarchy without depending on it:
> - colours follow the current Omarchy theme (`~/.local/state/omarchy/current/theme/colors.toml`) and change with it;
> - an optional bar widget (`smpltrckr omarchy install-plugin`, then `omarchy bar put jbheren.smpltrckr`) shows the play state, the song title and a level bar in the theme's accent colour;
> - an optional menu snippet (open, open floating) for `~/.config/omarchy/extensions/omarchy-menu.jsonc`;
> - an MCP server, so a coding agent such as Claude Code can compose with you live in the open song.
>
> The suggestion: one row under Install > CLI that installs `smpltrckr-bin` (the release binary, a `.desktop` entry and icons), the same way as the other CLI entries. Since those come from Omarchy's own package repository, this only makes sense if you are willing to carry `smpltrckr-bin` there; the PKGBUILD is in the repo (`packaging/arch/`) and on the AUR as `smpltrckr-bin`. If that sounds good I can open a PR with the row and a screenshot.
>
> [capture : le widget dans la barre, `docs/media/widget-vumetre-barre.gif`, et l'éditeur]
>
> Drafted by Claude (Opus 5.5) via Claude Code, reviewed and posted by the author.

Si le paquet AUR n'est pas publié avant, retire « and on the AUR as `smpltrckr-bin` ».

### Diff (clone local, branche `smpltrckr-install-entry`, commit au nom de JB)

```diff
--- a/default/omarchy/omarchy-menu.jsonc
+++ b/default/omarchy/omarchy-menu.jsonc
@@ -351,6 +351,7 @@
   "install.cli.hunk": {"icon":"","label":"Hunk","disabled":"omarchy-pkg-present hunk","action":"omarchy-launch-floating-terminal-with-presentation omarchy-pkg-add-curated hunk"},
+  "install.cli.smpltrckr": {"icon":"󰎈","label":"smpltrckr","description":"tracker mod music chiptune","disabled":"omarchy-pkg-present smpltrckr-bin","action":"omarchy-install-app smpltrckr smpltrckr-bin"},
```

Le clone est dans le dossier temporaire de cette session ; il peut disparaître, mais la ligne ci-dessus suffit à le refaire. Pour la PR, il faudra aussi la règle polkit des paquets « curated » (`org.omarchy.pkg-add-curated.policy`, dans le paquet `omarchy`) si les mainteneurs veulent une installation sans mot de passe, comme pour les autres entrées CLI. C'est à eux d'en décider.

## Besoin de JB

| Décision | Oui | Non |
|---|---|---|
| Publier `smpltrckr-bin` sur l'AUR avec les commandes ci-dessus (toi) | ☐ | ☐ |
| Ouvrir la Discussion Omarchy avec ce texte (toi, ou moi sur ton accord) | ☐ | ☐ |
| Garder la ligne de signature « Drafted by Claude » (demandée par leur guide) | ☐ | ☐ |
| Passer les workflows à `actions/checkout@v5` et aux artefacts v5 (avertissement Node 20) | ☐ | ☐ |
| Supprimer de `docs/briefs/` la ligne sur ton installation locale (elle reste dans l'historique) | ☐ | ☐ |
| Installer le paquet local (`makepkg -si`, toi) | ☐ | ☐ |
