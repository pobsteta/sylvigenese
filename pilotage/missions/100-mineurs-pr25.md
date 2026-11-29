# Mission 100 — mineurs de la relecture de la PR 25

## Mission

**En une phrase :** Solder les mineurs relevés sur la PR 25 (missions 095 à 098, ADR 0008), dont le
plus important : en mode `cohorts`, `make all` s'arrête au refus de `post` et n'atteint jamais
`report`, alors que les rapports servent dans tous les modes (délégation de Pascal du 28/11/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **`report` dans la chaîne en mode `cohorts`** (`Makefile:21`, ADR 0008 « Conséquences ») : la cible
   `report` ne dépend que des sorties de `simulate` et de la zone ; dans `make all`, la placer avant
   `post`, ou faire en sorte que le refus de `post` en `cohorts` n'empêche pas `report` (choisir la
   forme la plus simple, la dire) ; `post` garde son refus. Test : en `cohorts`, la chaîne écrit les
   deux rapports.
2. **Règle de l'essence attribuée** dite aussi pour les cas à t0 dans `rapport_hauteur.html`
   (aujourd'hui seulement en section simulation, `report.py:507-508`), conforme à l'ADR 0008.
3. **Écart de recoupement** : un ÉCART écrit dans un rapport est aussi dit sur la sortie d'erreur
   (`say()`), sans changer le code de sortie ; test.
4. **`validate_written`** (`report.py:~799`) : dire dans sa documentation qu'il compare aux comptes en
   mémoire, et que le recomptage depuis les fichiers bruts est fait par `tests/post/test_report_chaine.py`.
5. **Référence m5** `tests/m5/reference/fft_scalaire_massif.json` : le champ `origine` dit aussi
   l'insertion de la clé `trees_dh_set_to_zero` par la mission 097 ; la docstring de
   `tests/m5/test_m5_fft_chemin_fige.py:13` dit qu'une régénération demande une décision écrite (ADR,
   avenant **ou fiche de mission**).
6. **`external.py:47`** : une entrée qui n'est pas un objet donne `ModuleError` (code 2) nommée, pas une
   `AttributeError` ; test.
7. **`bench/m5/noyau_fft/Cargo.lock`** : l'ajouter à la liste des fichiers suivis par
   `.github/scripts/manifestes-version.sh` et mis à jour par `aligner-version.sh` (version de
   `simulate` dans le lock du banc), pour qu'il ne se périme plus à chaque release ; tests des
   scripts ; le remettre à jour ici.
8. **Titre de la section des mentions** du rapport de simulation : y nommer aussi la limite de Gaudio
   (mission 099), en mettant à jour le test qui exige l'ancien titre.

## Harnais

- **Peut :** `Makefile`, `python/sylvigenese/report.py`, `python/sylvigenese/external.py`,
  `python/tests/`, `tests/post/test_report_chaine.py`, `tests/m5/reference/fft_scalaire_massif.json`
  (champ `origine` seulement), `tests/m5/test_m5_fft_chemin_fige.py` (docstring),
  `.github/scripts/` (scripts de version et leurs tests), `bench/m5/noyau_fft/Cargo.lock`,
  `docs/adr/0008-module-report.md` (seulement si la forme du point 1 change ce qu'elle dit).
- **Ne doit pas :** changer un calcul ni une sortie de `simulate` ; toucher `simulate/`, `contracts/`,
  `config.yml` ; commiter ; pousser ; toucher à `pilotage/journal.md`, `.claude/`, `main`.

## Tests

- `bash tools/ci/run_tests.sh python`, puis `post`, puis `m5` (une section par commande, au premier
  plan) verts, 0 sauté ; `bash .github/scripts/test-version-calendaire.sh` vert.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- `make all` sur une zone en mode `cohorts` écrit `rapport_simulation.html` avec les mentions des semis.
