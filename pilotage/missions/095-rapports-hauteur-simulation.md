# Mission 095 — écrire `rapport_hauteur.html` et `rapport_simulation.html`, promis par la spec

## Mission

**En une phrase :** Produire les deux rapports HTML que la spec (§ parcours de l'utilisateur,
point 3) et le BRIEF (§ hauteur, règle 4) promettent et qu'aucun module n'écrit aujourd'hui :
`rapport_hauteur.html` (hauteurs au-dessus du plafond de la station, jamais corrigées) et
`rapport_simulation.html` (contrôles, valeurs mises à zéro, part des paramètres provisoires),
sur le jeu fictif (délégation de Pascal du 28/11/2026 ; manque relevé par l'orchestrateur le
29/11/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Où les écrire.** Lire `docs/spec.md` (parcours, §§ hauteur et simulate), `docs/BRIEF.md`
   (§ 4 formats, hauteur, signaler plutôt que deviner) et les ADR, puis proposer dans le rendu le
   module qui écrit chaque rapport, en respectant « les modules ne se parlent que par fichiers » :
   un rapport lit les sorties déjà écrites (`sim/run.json`, `sim/flags.parquet`, `sim/cells`,
   sorties de `biomes`, `params/`), sans importer le code d'un autre module. S'il faut une
   décision d'architecture (nouveau module ou nouvelle commande du `Makefile`), l'écrire comme
   proposition d'ADR dans le rendu, sans créer l'ADR, et choisir la forme la plus simple qui
   tienne (par exemple une commande `report` en Python à côté de `post`, appelée par la cible
   `make` de la chaîne).
2. **`rapport_hauteur.html`** : une ligne par cas où une hauteur dépasse le plafond `h_pot` de sa
   cellule — à t0 (hauteur observée, MNH) et pendant la simulation (cas où `dH` a été mis à 0,
   spec § « Au-dessus du plafond ») ; cellule, année, essence attribuée, hauteur, plafond, écart ;
   un résumé (nombre, part des cellules), et la phrase du BRIEF : la hauteur n'est pas corrigée,
   elle met en cause la potentialité ou l'essence. Si une donnée manque pour un de ces deux cas
   (par exemple aucune sortie ne garde la liste des `dH` mis à 0), le dire dans le rapport et dans
   le rendu, et proposer la sortie à ajouter, sans l'ajouter à `simulate` dans cette mission.
3. **`rapport_simulation.html`** : contrôles de `run.json`, valeurs mises à zéro (`zeroed_values`),
   signalements de `flags.parquet` comptés par sorte (dont `trouee_sans_recrue`, les mentions Q2 et
   Q3 des semis et `ombre_semis_provisoire`), et part des paramètres marqués `provisoire: true`
   (dans `params/` et `config.yml`), avec leur liste ; la release de `run.json`.
4. **Formats** : HTML autonome (sans ressource en ligne), en français ; une validation minimale
   (le fichier existe, il est lisible, ses comptes égalent ceux des sorties) ; écrits sous
   `data/<zone>/` comme les autres rapports (même dossier que `rapport_biomes.html`).

## Harnais

- **Peut :** `python/sylvigenese/` (nouveau module de rapport et ses tests), `python/tests/`,
  `Makefile` (une cible ou l'appel en fin de chaîne), `contracts/` (schéma minimal si un rapport en
  a besoin, et son test), `tests/` (test de bout en bout sur le jeu fictif), `docs/spec.md` (ligne
  qui dit quel module écrit chaque rapport).
- **Ne doit pas :** changer `simulate/` ni `R/` (si une sortie manque, le dire) ; changer un résultat
  de la chaîne ; changer `simulate/Cargo.toml` (la mission 094 y travaille) ; commiter ; pousser ;
  toucher à `pilotage/journal.md`, `.claude/`, `main`, `docs/adr/`.
- **Câblé :** la mission 094 peut encore finir ses tests dans l'arbre (`simulate/`, `bench/m5/`,
  `tests/m5/`) : ne pas toucher ces fichiers.

## Tests

- Tests unitaires du module de rapport (un cas au-dessus du plafond connu tombe dans le rapport à la
  bonne cellule et à la bonne année ; une sortie absente donne une ligne « non disponible », jamais
  une valeur inventée) ; test de bout en bout sur le jeu fictif ; `bash tools/ci/run_tests.sh python
  contrats` vert, 0 sauté.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- Pascal ouvre `rapport_hauteur.html` du jeu fictif et retrouve une cellule au-dessus du plafond,
  avec sa hauteur et son plafond.
