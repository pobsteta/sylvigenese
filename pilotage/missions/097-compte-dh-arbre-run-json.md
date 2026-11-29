# Mission 097 — écrire dans `run.json` le compte des hausses d'arbre mises à zéro

## Mission

**En une phrase :** Que `simulate` écrive dans `sim/run.json` le compte `dh_arbre_mis_a_zero`
qu'il tient déjà en interne (`simulate/src/controles.rs:107`), et que `report` le recoupe avec les
signalements de `flags.parquet`, comme il le fait pour `cells_at_height_ceiling` (ADR 0008,
conséquences ; mission 095).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. `simulate/src/sorties.rs` : une clé dans `run.json`, à côté de `cells_at_height_ceiling`, nommée
   comme les clés voisines (anglais, par exemple `trees_dh_set_to_zero`) ; documentation en tête de
   module à jour.
2. `contracts/json/run.schema.json` : la clé, **facultative** (les anciens `run.json` et les jeux
   d'essai restent valides), entier ≥ 0 ; test de contrat.
3. `python/sylvigenese/report.py` : recoupement « égal / différent » de ce compte avec les lignes
   `dh_arbre_mis_a_zero` de `flags.parquet` ; « non disponible » si la clé manque (ancien run).
4. Références versionnées : si des références de `tests/m3` ou `tests/m5` comparent `run.json`, les
   régénérer **une fois**, dire lesquelles, et montrer que seule la nouvelle clé change.

## Harnais

- **Peut :** `simulate/src/sorties.rs` (et la doc de `controles.rs`), `simulate/tests/`,
  `contracts/json/run.schema.json` et ses tests, `python/sylvigenese/report.py`,
  `python/tests/test_report.py`, `tests/post/test_report_chaine.py`, références de `tests/m3` et
  `tests/m5` si nécessaire (une fois, justifié).
- **Ne doit pas :** changer un calcul de `simulate` ni une autre sortie ; toucher
  `simulate/Cargo.toml`, `simulate/tests/fft_fige.rs`, `bench/`, `.github/`,
  `tests/m5/test_m5_stress_mortality.py` (la mission 096 y travaille) ; commiter ; pousser ; toucher
  à `pilotage/journal.md`, `.claude/`, `main`.

## Tests

- `cargo test --locked` vert ; `bash tools/ci/run_tests.sh contrats python m3` vert, 0 sauté ; le
  test de bout en bout de `report` recoupe le nouveau compte.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- `rapport_simulation.html` du jeu fictif dit « égal » pour le compte des hausses d'arbre mises à zéro.
