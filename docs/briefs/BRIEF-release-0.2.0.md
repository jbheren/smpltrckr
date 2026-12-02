# Brief — smpltrckr 0.2.0 : fusion, release GitHub, paquet ; AUR et Omarchy en préparation seulement (Claude)

## Ce que JB a dit (02/12/2026, mot pour mot)
Après la liste des actions publiques (1. fusion de la branche omarchy dans main, version 0.2.0, push sur GitHub et tag v0.2.0 qui publie la release ; 2. PKGBUILD 0.2.0, installé ensuite par JB ; 3. paquet AUR préparé sans publier ; 4. proposition à Omarchy préparée sans l'ouvrir) : « je confirme, les commits sont faits en mon nom ».

## Étapes autorisées
1. **Fusion** : `omarchy` dans `main` (avec le commit local `829f902`). Lire `AGENTS.md` et `PLAN-omarchy.md` (§ 6). Ranger les briefs de travail selon l'usage du dépôt.
2. **Version 0.2.0** : `Cargo.toml`, notes de version en anglais (fichier d'état, widget de barre Omarchy, menu, paquet Arch, chemins centralisés), README en/fr/ja mis à jour.
3. Tests : `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `node omarchy/plugin/test-model.js`.
4. **Publication GitHub** : `git push origin main`, tag `v0.2.0`, push du tag ; suivre la CI de release (`gh run watch`) jusqu'aux binaires x86_64 et aarch64.
5. **PKGBUILD** `packaging/arch/` en 0.2.0 avec les sha256 réels des archives publiées ; vérifier par `makepkg` ; commit et push. Ne pas installer.
6. **AUR, préparation seulement** : dossier `smpltrckr-bin` prêt (PKGBUILD, `.SRCINFO`, fichiers copiés avec `cp -L`), commandes exactes pour JB. **Ne rien pousser vers l'AUR.**
7. **Omarchy, préparation seulement** : lire les règles de contribution de basecamp/omarchy et la façon dont le menu « Install » est construit ; rédiger la proposition (texte en anglais, diff dans un fork local). **Ne rien ouvrir publiquement.**

Commits au nom de JB : `git -c user.name=jbheren -c user.email=jb@lemaitrezor.com commit`, sans ligne d'attribution.

## Livrable
`docs/release-0.2.0.md` : résumé de 10 lignes, liens publiés, commandes AUR pour JB, texte de la proposition à Omarchy, « Besoin de JB ». Commit et push avec le reste, puis arrêt.
