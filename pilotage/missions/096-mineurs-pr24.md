# Mission 096 — mineurs de la relecture de la PR 24

## Mission

**En une phrase :** Solder les mineurs relevés par le relecteur sur la PR 24 (missions 092 à 094),
sans changer un résultat de la chaîne (délégation de Pascal du 28/11/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Garde de la FFT** (`simulate/tests/fft_fige.rs`) : en plus de la ligne du `Cargo.toml`,
   interroger les features réellement résolues (`cargo tree -e features -i rustfft` et `-i realfft`,
   ou `cargo metadata --offline`) et échouer si `avx`, `sse` ou `neon` y apparaît (par une entrée
   `[features]` ou par unification venue d'une autre dépendance). Si appeler cargo depuis un test
   est trop fragile en CI, le dire et proposer la forme retenue.
2. **Processeur de la CI** : dans le job `m5` de `.github/workflows/ci.yml`, écrire le modèle du
   processeur (`lscpu`, ligne « Model name », et les drapeaux avx, avx2, fma, sse4_1) dans le journal
   et dans le résumé du job.
3. **Banc** : `bench/m5/mesurer.sh` — avec `SIMULATE_BIN`, la colonne `commit` ne doit plus laisser
   croire que le binaire vient du HEAD (colonne du binaire, par exemple son SHA-256 court, ou refus
   sans commit donné) ; `bench/results/M5.md` : une seule borne d'accélération de 1 à 4 fils (l. ~310
   et ~509) ; `bench/m5/noyau_fft/Cargo.lock` remis à jour pour que `--locked` passe.
4. **CSV d'identité** : `bench/results/m5_fft_identite.csv` (456 Ko) — garder les lignes qui diffèrent
   et une ligne témoin par cas et par binaire, si `identite_fft.py` et ses tests le permettent sans
   perdre la preuve ; sinon le dire.
5. **Mise en forme** : docstring de `tests/m5/test_m5_stress_mortality.py:67` repliée.

## Harnais

- **Peut :** `simulate/tests/fft_fige.rs`, `.github/workflows/ci.yml` (job `m5`, étapes de journal
  seulement), `bench/m5/`, `bench/results/M5.md` et ses CSV, `tests/m5/test_m5_stress_mortality.py`
  (docstring seulement).
- **Ne doit pas :** changer un calcul ni une sortie ; toucher `simulate/src`, `simulate/Cargo.toml`,
  `docs/adr/`, `python/`, `Makefile`, `contracts/`, `docs/spec.md` (la mission 095 y travaille) ;
  commiter ; pousser ; toucher à `pilotage/journal.md`, `.claude/`, `main`.

## Tests

- `cargo test --locked` dans `simulate` vert ; tests de `bench/m5/` verts ; le YAML relu ;
  `bash tools/ci/run_tests.sh m5` seulement si `identite_fft.py` change.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- Le résumé du job `m5` de la prochaine PR nomme le processeur de la CI.
