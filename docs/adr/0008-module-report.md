# ADR 0008 — les rapports de hauteur et de simulation sont écrits par un module `report`, distinct de `post`

- **Date :** 2026-11-29
- **Statut :** acceptée le 29/11/2026 par l'orchestrateur, par délégation de Pascal (parole du 28/11/2026,
  `pilotage/equipe.md`) ; Pascal peut la défaire
- **Proposée par :** `dev` de la mission 095

## La décision en une phrase

`rapport_hauteur.html` et `rapport_simulation.html` (spec, parcours point 3 ; BRIEF, hauteur règle 4)
sont écrits par une commande Python `report`, appelée par `make report` après `post` dans la chaîne,
qui ne lit que des fichiers déjà écrits (`sim/run.json`, `sim/flags.parquet`, `sim/cells`, `sim/trees`,
rasters de la zone, `params/`, `config.yml`) et n'importe le code d'aucun autre module.

## Contexte

Les deux rapports étaient promis par la spec et le BRIEF, et n'étaient écrits par aucun module (constat
du 29/11/2026). Le schéma des signalements et un commentaire de `tests/m5` disaient « écrit par post » :
c'était un projet, jamais codé.

## Options pesées

| Option | Pour | Contre |
|---|---|---|
| (a) dans `post` | un module de moins | `post` refuse un run en mode `cohorts` (mission 078) ; les rapports servent dans tous les modes |
| (b) dans `simulate` (Rust) | les comptes sont sous la main | HTML en Rust ; `simulate` grossit ; lisibilité du Rust (ADR 0001) |
| (c) **module `report` à part** | tous les modes ; par fichiers ; Python comme `post` | une commande de plus dans la chaîne |

## Choix retenu

Option (c). HTML autonome en français, CSV complet à côté (le HTML montre au plus 2 000 lignes par
tableau et le dit) ; relecture des comptes contre les sorties avant de publier ; une donnée absente
s'écrit « non disponible » avec la raison, jamais une valeur inventée. Pas de schéma de contrat : les
rapports sont des documents, comme `rapport_biomes.html`.

## Conséquences

- `simulate` écrit dans `run.json` le compte des hausses d'arbre mises à zéro (clé
  `trees_dh_set_to_zero`, sorte de signalement `dh_arbre_mis_a_zero`), que le rapport recoupe comme
  `cells_at_height_ceiling` (mission 097).
- **Essence attribuée** d'une cellule, dans `rapport_hauteur.html` (à t0 comme pendant la simulation) :
  celle de plus forte surface terrière, à égalité le plus petit code, c'est-à-dire l'essence qui porte la
  courbe de hauteur dans `simulate` (règle T5, `simulate/src/pas.rs`). Décision de l'orchestrateur, par
  délégation, le 29/11/2026 : l'« essence attribuée » du BRIEF (hauteur, règle 4) est celle dont la courbe
  est mise en cause par le dépassement ; le rapport le dit.
- `report` ne dépend pas de `post` : `post` refuse le mode `cohorts` (mission 078), alors que les rapports
  servent dans tous les modes. Dans `make all`, `report` est placé avant `post` (mission 100) : en mode `cohorts`, la chaîne écrit les deux rapports, puis s'arrête au refus de `post`.

## Réversibilité

Supprimer la cible `report` du `Makefile` : aucune autre sortie n'en dépend.
