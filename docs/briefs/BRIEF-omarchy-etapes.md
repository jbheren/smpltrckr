# Brief — Intégration Omarchy, étapes du plan (Claude, branche `omarchy`)

Lire `AGENTS.md`, `CLAUDE.md`, puis `PLAN-omarchy.md` (le plan du 17/11).

## L'intention
JB, 01/12 : « s'il te reste du quota après toutes ces tâches et avant le reset, tu peux travailler sur smpltrckr, dans une branche séparée, nous avions listé les étapes suivantes. »

## Mission
Avancer les étapes du § 5 dans l'ordre, une à la fois, chacune jusqu'à sa « Fin » (tests verts, rien ne change pour un utilisateur Linux sans Omarchy) : 1. chemins et contrat d'état (prendre l'option b du plan, fichier JSON, et le dire), 2. PKGBUILD local, `.desktop`, icônes, 3. menu Omarchy, puis 4. le widget de barre si le temps le permet, en prototype. Un commit par étape, sur la branche `omarchy` seulement. S'arrêter proprement là où le quota s'épuise, avec l'état noté.

Les quatre décisions du § 6 restent à JB : **aucun push, aucune publication AUR, aucune pull request**, rien de public. Respecter les risques du § 7 (texte brut dans le widget, aucune commande construite avec les données du fichier d'état).

## Livrable
`docs/omarchy-avancement.md` : résumé de 10 lignes, ce qui est fait étape par étape avec les commandes de vérification et leur sortie, ce qui reste, « Besoin de JB ». Commit, puis arrêt.
