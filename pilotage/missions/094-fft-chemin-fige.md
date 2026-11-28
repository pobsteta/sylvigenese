# Mission 094 — la FFT prend le chemin scalaire sur toutes les machines

## Mission

**En une phrase :** Prendre `rustfft` et `realfft` sans leurs options par défaut dans
`simulate/Cargo.toml`, pour que la dispersion par FFT donne les mêmes octets quel que soit le
processeur, et le prouver par un test (avenant du 28/11/2026 à l'ADR 0006, mission 093).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. `simulate/Cargo.toml` : `rustfft = { version = "=6.4.1", default-features = false }` et
   `realfft = { version = "=3.5.1", default-features = false }` ; `Cargo.lock` suit (`--offline`
   si possible) ; vérifier par `cargo tree -e features` qu'aucune feature `avx`, `sse` ou `neon`
   ne revient par un autre chemin.
2. **Test de non-régression** : les sorties du massif fictif en `cohorts` sont, à l'octet, celles du
   binaire `scalaire` de la mission 093 (empreintes de `bench/results/m5_fft_identite.csv`, ligne
   `scalaire`). Si les références versionnées de `tests/m3` ou `tests/m5` changent (semis), les
   régénérer **une fois**, dire lesquelles et pourquoi, et montrer que seuls `cells/` (colonnes de
   semis) et `zeroed_values` changent.
3. **Coût** : relancer `bench/m5/noyau_fft` (part de la FFT seule) avant et après, une fois, et
   écrire le chiffre dans `bench/results/M5.md` §8.1 (« coût du chemin scalaire »).
4. **Docs** : la documentation en tête de `simulate/src/dispersion.rs` dit le chemin figé et renvoie
   à l'avenant de l'ADR 0006.

## Harnais

- **Peut :** `simulate/Cargo.toml`, `simulate/Cargo.lock`, `simulate/src/dispersion.rs` (doc
  seulement), `simulate/tests/`, références versionnées des tests de m3 et m5 si elles changent
  (une fois, justifié), `bench/m5/`, `bench/results/M5.md`.
- **Ne doit pas :** changer un calcul de `simulate` autre que le chemin de la FFT ; changer
  `contracts/` ; changer le numéro des manifestes ; commiter ; pousser ; toucher à
  `pilotage/journal.md`, `.claude/`, `main`, `docs/adr/`.

## Tests

- `cargo test --locked` vert ; `bash tools/ci/run_tests.sh rust m3 m5` vert, 0 sauté ; le nouveau
  test d'identité au chemin scalaire.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu, sauf les références de semis régénérées une fois et dites.

## Échantillon terrain

- Le SHA-256 de `cells/year=2025` du massif fictif est le même sur le PC de Pascal et en CI.
