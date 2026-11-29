# Mission 099 — dire la limite de Gaudio sur la survie des semis de pin sylvestre

## Mission

**En une phrase :** Que `simulate` écrive, en mode `cohorts`, un signalement
`limite_survie_semis_gaudio` à t0 (une ligne, comme `ombre_semis_provisoire`), et que
`rapport_simulation.html` le recopie parmi les mentions, pour dire la limite décidée par Pascal le
26/11/2026 (question n° 13) : la lumière explique peu la survie des semis de pin sylvestre (Gaudio) ;
végétation concurrente et attaques biotiques dominent ; un site, une essence ; pas de terme de
sous-bois (voie 1 de la mission 098, retenue par l'orchestrateur le 29/11/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. `simulate/src/sorties.rs` : la sorte `limite_survie_semis_gaudio` et son message, écrits à t0 en
   mode `cohorts` seulement, sur le modèle de `ombre_semis_provisoire` (`sorties.rs:123`, `760`,
   `837`) ; le message cite la source (thèse de Gaudio, référence de `docs/referentiels/regeneration.md`)
   et dit « un site, une essence ». Écrit **seulement si le pin sylvestre (code de
   `contracts/species.csv`) a des semis dans le run** ; sinon rien (dire le choix dans la doc).
2. Le contrat des signalements s'il énumère les sortes : la sorte ajoutée ; test.
3. `python/sylvigenese/report.py` : la sorte dans `MENTION_KINDS` et `KIND_TEXT` ;
   `python/tests/test_report_mentions.py` : un cas de plus.
4. Références : `tests/m5` en mode `cohorts` gagnent peut-être une ligne de `flags` ; régénérer
   **une fois**, dire lesquelles, montrer que seule cette ligne change.

## Harnais

- **Peut :** `simulate/src/sorties.rs` (et la doc de `semis.rs` si elle liste les sortes),
  `simulate/tests/`, `contracts/` (énumération des sortes et ses tests),
  `python/sylvigenese/report.py`, `python/tests/test_report_mentions.py`, références de `tests/m5`
  (une fois, justifié).
- **Ne doit pas :** changer un calcul de `simulate` ; toucher `simulate/Cargo.toml`, `bench/`,
  `.github/`, `config.yml` ; ajouter une valeur écologique ; commiter ; pousser ; toucher à
  `pilotage/journal.md`, `.claude/`, `main`.

## Tests

- `cargo test --locked` vert ; `bash tools/ci/run_tests.sh contrats python m5` vert, 0 sauté
  (une section par commande si besoin, **au premier plan**).

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- `rapport_simulation.html` d'un run `cohorts` avec du pin sylvestre porte la mention de Gaudio.
