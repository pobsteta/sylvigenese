# ADR 0009 — la grille de simulation passe de 25 m à 20 m, celle de sylvostation

- **Date :** 2026-12-08
- **Statut :** **acceptée** par Pascal le 2026-12-20 (journal de nemetonplateforme) ; décision de sens de Pascal du 08/12/2026
- **Note du 2026-12-20 :** la mémoire de C20 (33,6 Go estimés contre 27,9 utilisables, voir Conséquences) se traite par la **simulation par dalles** (missions 223 et 228 de nemetonplateforme) ; la mesure réelle se fera pendant la passe 2 de C20.
- **Proposée par :** `dev` de la mission 210 (plan `docs/plans/grille-20m.md`)
- **Tranchée par :** Pascal, le 2026-12-08 : « on part sur une grille de 20m pour les 2 aligné sentinel 2 » ; **le coût mémoire de C20 reste à trancher par Pascal** (voir Conséquences)
- **Remplace :** la maille de 25 m de l'[ADR 0001](0001-moteur-de-simulation.md) et la grille unique de 25 m de l'[ADR 0002](0002-contrats-et-formats.md). Elles gardent tout le reste (Rust ; contrats et formats).

## La décision en une phrase

La grille de simulation de sylvigenese a des cellules de **20 m**, en **EPSG:2154**, avec l'origine
(xmin, ymax) sur des **multiples de 20 m** : c'est **la grille de sylvostation** (ADR 0007 de
sylvostation), et `config.yml` la fixe (`grid.resolution_m: 20`).

## Contexte

- À Marsannay-la-Côte (mission 197), la carte de station de sylvostation est livrée en 20 m alors que
  sylvigenese travaille en 25 m : 180 cellules de forêt de 25 m n'ont pas de plafond `h_pot`, toutes en
  lisière, parce que leur centre tombe dans un pixel de 20 m hors du masque forestier. `simulate` et
  `assets` refusent une cellule de forêt sans donnée.
- Les deux projets partagent désormais une grille : les sorties de sylvostation et de typopeuplement se
  lisent sans rééchantillonnage.
- **Ce que « aligné Sentinel-2 » veut dire.** L'ADR 0007 de sylvostation écrit qu'un pixel à pixel avec les
  tuiles Sentinel-2 (UTM) est impossible en Lambert-93. L'alignement retenu est donc : même pas de 20 m
  que les bandes à 20 m, origine sur des multiples de 20 m, **même grille que sylvostation**. Rien de
  plus n'est promis.
- La grille de 26,6 m de l'ONF (carte SRGS, ADR 0005 de typopeuplement) n'est pas concernée.

## Options pesées

| Option | Pour | Contre |
|---|---|---|
| (a) **20 m, grille de sylvostation** (retenue par Pascal) | pas de rééchantillonnage ni de trou en lisière ; une seule grille pour les deux projets | 1,5625 fois plus de cellules ; mémoire de C20 (voir Conséquences) |
| (b) 25 m, rééchantillonner sylvostation | rien à changer dans sylvigenese | c'est la cause du défaut ; une couche rééchantillonnée de plus à expliquer |
| (c) 20 m seulement hors C20 | tient en mémoire | deux grilles dans le projet ; contredit « une seule grille » |

## Conséquences

- **Ce qui change.** `grid.resolution_m` vaut 20 (le schéma de `config` l'impose : un `config` à 25 est
  refusé) ; la surface par cellule vaut 400 m² (0,04 ha) ; `grid_template()` arrondit l'emprise à des
  multiples de 20 m ; `kernel_truncation_cells` se convertit par ⌈K × 25 / 20⌉ pour garder la même portée
  en mètres (les distances d50 et d99 de Lososová et al. 2023 sont déjà en mètres et ne changent pas ; le
  garde de portée de la mission 080 continue de refuser un K qui ne couvre pas d99).
- **Ce qui ne change pas.** Le disque de concurrence de 15 m (20 m ≥ 15 m) ; les taux par hectare ; les
  paramètres de dynamique ; les tuiles de 500 m du viewer (500 / 20 = 25).
- **Les résultats changent** : les références figées (`nominal.json`, M5) sont régénérées ; on garantit
  l'invariance par hectare (test), pas l'égalité avec 25 m. `h_dom` (100 plus gros arbres par hectare)
  repose sur 4 arbres par cellule au lieu de 6,25 : plus de bruit, dit au rapport.
- **Coût (E, extrapolation de `bench/results/M5.md`, aucune mesure à 20 m)** : temps et mémoire × 1,5625.
  Temps de C20 : 91 722 s à 4 fils (cible 432 000 s) : **tient**. **Mémoire de C20 dans le cas de référence
  de M5 (8 essences, 15 classes) : 33,6 Go (E) contre 21,5 Go à 25 m, pour 27,9 Go utilisables : ne tient
  plus.** Pistes dans le plan §4.4 (simulation par blocs recommandée) ; **la décision revient à Pascal**.
  Le massif test (Couchey, Marsannay : 10⁵ cellules) reste très en dessous de 30 minutes (E, à mesurer à
  l'étape 6 du plan).
- **Reprise.** Couchey et Marsannay se recalculent de `prepare` à `assets` (plan §5.1) ; les résultats à
  25 m sont gardés pour comparaison.

## Règle du masque forestier (étape 6)

Une cellule de 20 m est forestière si la forêt en couvre **au moins la moitié** (`min_share` = 0,5),
comme dans sylvostation, et non plus si son centre tombe dans un polygone forestier. Le code est
`forest_by_share()` (`R/commun.R`), utilisé par `prepare_grid` et par l'assembleur de zone. Le rapport
de `prepare_grid` dit la règle et compte les cellules que la règle du centre aurait jugées autrement.

## Réversibilité

Le pas est un paramètre de `config.yml` lu partout (c'est l'objet du plan) : revenir à 25 m est un
changement de configuration et de fixtures, pas de logique. Le schéma `const: 20` se desserre en `enum`.

## À valider

1. Par l'orchestrateur : cette ADR et le plan.
2. Par Pascal : le coût mémoire de C20 (la décision de 20 m est la sienne, le dépassement est un fait
   nouveau).
