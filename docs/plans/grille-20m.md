# Plan — la grille de 20 m (mission 210)

> **Plan seul, aucun code modifié** (mission 210, fiche « prendre : le plan d'abord »). Rédigé le
> 08/12/2026 par `dev`. Décision de Pascal du 08/12/2026 : « on part sur une grille de 20m pour les 2
> aligné sentinel 2 ». ADR proposée : `docs/adr/0009-grille-20m.md`.
> **(E)** marque une extrapolation, jamais une mesure. Aucun chiffre de temps ou de mémoire de ce plan
> n'a été mesuré à 20 m : le code ne sait pas encore la produire.

## 0. En bref

1. **Le moteur Rust est presque prêt** : il lit déjà le pas dans `grid.tif` (`Grille.pas`) et le vérifie
   contre `config.yml` (`grille.rs:62`). Les 25 qui restent y sont des **commentaires** et des
   **valeurs de test**, pas de la logique. Les constantes en dur sont surtout **côté Python, viewer et
   contrats** (§1).
2. **La conversion des noyaux ne demande aucune valeur nouvelle** : les distances sont déjà en mètres
   (`kernel_scale_m`, d50 et d99 de Lososová et al. 2023) ; seul `kernel_truncation_cells` est en
   cellules, et un garde (`verifier_portee`) refuse déjà un K qui ne couvre pas d99 (§2).
3. **Le coût (E)** : temps ×1,5625, mémoire ×1,5625. **C20 ne tient plus dans les 27,9 Go** utilisables
   dans le cas de référence de M5 (21,5 Go à 25 m, **33,6 Go (E)** à 20 m). C'est le point que la fiche
   renvoie à Pascal (§4). Le temps, lui, tient largement.
4. **Alignement** : l'origine de `gradients.tif` de Marsannay (845 980 ; 6 691 020) est bien un multiple
   de 20, et `grid_template()` arrondit déjà sur des multiples de `res` : il manque le test (§3).
5. **Un point de sens à dire** : l'ADR 0007 de sylvostation écrit qu'une correspondance **pixel à pixel
   avec les tuiles Sentinel-2 est impossible** (tuiles UTM, grille Lambert-93). « Aligné Sentinel-2 »
   veut donc dire : même pas de 20 m, origine sur des multiples de 20 m **en Lambert-93**, **la même
   grille que sylvostation**. L'ADR 0009 le dit en une phrase.

## 1. Inventaire de tout ce qui suppose 25 m

Légende : **LIT** = lit déjà `resolution_m` ou le pas du raster ; **DUR** = porte un 25, un 625 m², un
0,0625 ha ou un nombre de cellules en dur ; **DOC** = le 25 n'est que dans un commentaire ou une
docstring ; **TEST** = valeur de test ou de fixture. Inventaire fait par lecture et `grep` du dépôt ; les
25 qui n'ont rien à voir avec la maille sont au §1.7. Les nombres d'occurrences sont ceux du `grep` (ils
comptent aussi des dates et des seuils : ils donnent un ordre de grandeur du travail de test, pas une
liste de lignes à changer).

### 1.1 Réglages et contrats

| Endroit | Statut | Ce qu'il faut |
|---|---|---|
| `config.yml:9` `resolution_m: 25` | DUR (la source) | 20 |
| `contracts/json/config.schema.json:37-39` `"const": 25` | **DUR** | `const: 20` (choix C1) ; description mise à jour |
| `config.schema.json:181` et `config.yml:42` « cellules de 25 m » (`kernel_truncation_cells`) | DOC | « cellules de `grid.resolution_m` » |
| `contracts/geotiff_profile.json` (variante grille), `contracts/json/cell_sheet.schema.json` (6 occurrences), `massif_block.schema.json:135` | DUR ou DOC | à relire une par une à l'étape 1 : lesquelles portent 25 comme **valeur permise**, lesquelles comme prose |
| `contracts/tests/helpers.py` (20 occurrences), `test_m4a_*`, `test_m6a_*`, `tests/contracts/*` | TEST | fixtures à passer à 20 |

### 1.2 R (`prepare`, `biomes`, `trees`, zones)

| Endroit | Statut | Ce qu'il faut |
|---|---|---|
| `R/prepare_grid.R:71-80` `grid_template(bbox, res)` | **LIT** `res` | déjà générique : arrondi vers l'extérieur sur des multiples de `res`, marge `eps` de 1e-6. Rien à changer, à tester (§3) |
| `R/prepare_grid.R:590-593` | **LIT** `cfg$grid$resolution_m` | rien |
| `R/prepare_grid.R:1, 20` (« grille de 25 m », « ADR 0001 ») | DOC | renvoyer à l'ADR 0009 |
| `R/prepare_grid.R:361` message « maille %s m vers %s m » | **LIT** (formaté) | rien |
| `R/ifn_station.R:323` « de 25 m » (variables `coarse_…`) | DOC à relire | si c'est la maille de la grille : « maille de la grille » ; si c'est le seuil de précision IFN, ne pas toucher |
| `R/ifn_guard.R:8, 125-132` `max_precision_m = 25` | **à NE PAS toucher** | seuil de précision de point repris de `sylvostation` (CLAUDE.md, règle IFN), pas la maille |
| `tools/zones/assembler_zone_nemeton.R`, `lire_dates_vol.R`, `README.md` | à relire | l'assembleur pose `sylvostation` et `typopeuplement` ; c'est là que le rééchantillonnage disparaît pour sylvostation (20 m = 20 m), §3 et §5 |
| `R/tests/testthat/test-prepare-grid.R` (49), `test-prepare-trees.R` (16), `test-biomes.R` (11), `test-zones-outils.R` (7) | TEST | fixtures à passer à 20 ; attention aux cas de bord qui reposaient sur « 25 = 5 × 5 » |
| H0 « **par cellule de 25 m** » (`docs/spec.md:134`), `h0.tif` | **DUR dans le texte** | `h_dom` = quadratique des **100 plus gros arbres par ha** (`hauteur.rs:39`) : la définition est par hectare, donc inchangée ; mais une cellule de 20 m (0,04 ha) en contient 4 au lieu de 6,25, et le dernier arbre compte pour une fraction. À dire au rapport (R3) |
| `docs/spec.md:212, 245`, `docs/BRIEF.md:48, 110, 217` | DOC | « grille à 25 m », « de 10 à 25 m », « 48 millions de cellules à 25 m » : renvoi à l'ADR 0009, **sans réécrire le BRIEF** (c'est le cahier des charges de Pascal) |

### 1.3 Moteur Rust (`simulate/`)

| Fichier | Statut | Détail |
|---|---|---|
| `config.rs:32` `resolution_m: u32` | **LIT** | transmis à `Grille::depuis_raster` (`entrees.rs:1142`) |
| `grille.rs:1, 62-66` | **LIT** | refuse un pixel ≠ `resolution_m` ; seul l'en-tête « à 25 m » est DOC |
| `grille.rs:97-144` | **LIT** `self.pas` | sans constante |
| `concurrence.rs:84-86` | **LIT** | refuse `pas < 15 m` : **20 ≥ 15, passe** ; le disque de 15 m tient toujours dans les 3 × 3 cellules. Docs l. 11, 60, 104 à corriger (« 25 m », « 0,0625 ha ») |
| `concurrence.rs:104-106` `aire_cellule_ha()` | **LIT** (`pas²/10 000`) | 0,04 ha ; seule la doc est fausse |
| `recrutement.rs:8, 92-96` | **LIT** (`cote = geometrie.pas`) | doc « 0,0625 ha pour 25 m » ; taux en tiges/ha/an × aire : espérance par hectare **inchangée** |
| `pas.rs:1007, 1324, 1330, 1512` | **LIT** `geometrie.pas` | `surface_cellule = pas × pas` : pas de 625 en dur |
| `sorties.rs:200`, `ser.rs:398` | **LIT** | transmettent `grille.pas` |
| `entrees.rs:30` doc « / 25 » | DOC | le code (`grille.rs:143-144`) divise par `self.pas` |
| `dispersion.rs:13` « K × 25 m » (doc), `:96-161` | **LIT** (noyau en cellules, distances en m) | voir §2 |
| autres modules (`memoire`, `semis`, `mortalite`, `alea`, `accroissement`, `hauteur`, `etat`, `release`, `validateur`, `controles`) | rien de lié à la maille | les « 25/11/2026 » sont des dates |
| **Tests** `simulate/tests/semis.rs` (24), `pas.rs` (20), `entrees.rs` (19), `non_regression.rs` (14), `ser.rs` (8), `geotiff.rs` (7), `memoire.rs` (4), `fixtures/make_fixtures_terra.R` | **TEST** | grilles de 25 m ; à paramétrer par une constante de test `PAS_M` |
| **Références figées** `tests/m3/reference/nominal.json`, références de M5 | TEST | **elles changent** (nombre de cellules, surfaces) : régénérées par leur script, jamais retouchées à la main (§5) |

Conclusion : **aucune ligne de logique du moteur n'est à réécrire pour accepter 20 m** ; il faut (a)
corriger des commentaires, (b) éprouver par des tests que rien ne suppose 25 en silence, (c) ré-exprimer K
(§2). Cette conclusion vient d'une lecture ; l'étape 4 la prouve par `cargo test` à 20 m.

### 1.4 Python (`python/sylvigenese/`)

| Endroit | Statut | Ce qu'il faut |
|---|---|---|
| `post.py:915-917` | **LIT** `grid.resolution_m` (erreur si absent) | rien |
| `assets_lib/massif.py:43` `CELL_M = 25.0` | **DUR** | lire `resolution_m` de `config.yml` ; l. 136 refuse une maille ≠ 25 : comparer au pas lu |
| `massif.py:157-158, 182-183, 231` (`n = size / CELL_M`, centres, `CELL_M² / 10 000`) | **DUR** via `CELL_M` | un bloc de 500 m compte 25 × 25 cellules à 20 m (500 / 20 entier : **le découpage en tuiles de 500 m reste valable**) |
| `massif.py:212` `"ground": {"resolution_m": 25, …}` | **DUR** | écrire le pas lu |
| `massif.py:17, 51, 160` (prose, messages « ADR 0001 ») ; `altitude.py:6`, `stages.py:12`, `cell_sheets.py:9` | DOC | « grille de 25 m » |
| `assets_lib/lod.py:41` `FOLIAGE_SHARE = 0.25` ; `post.py:25, 73` `H_REF_M = 25.0` ; `import_tarif.py:477` | **sans rapport** | budget de triangles ; hauteur de référence du tarif : ne pas toucher |
| tests : `python/tests/test_post.py` (15), `test_assets.py` (8), `test_stages.py`, `test_report.py`, `test_assets_sim.py`, `tests/m*/`, `tests/post/` | TEST | fixtures à passer à 20 |

### 1.5 Viewers (Godot, web)

| Endroit | Statut | Ce qu'il faut |
|---|---|---|
| `viewer-massif/scripts/terrain.gd:12, 31` ; `massif_view.gd:409-413, 459, 480` ; `seedlings.gd`, `grass.gd` | **LIT** `resolution_m` / `cell_size` | rien |
| `viewer-massif/scripts/banner.gd:32` `get("resolution_m", 25)` | **DUR** : **valeur par défaut silencieuse** | contraire à « signaler plutôt que deviner » : erreur nommée si la clé manque |
| `massif_view.gd:2-4` (cases de 25 m par MultiMesh) | DOC + **à vérifier** | lire si la case est la maille ou un multiple ; le `grep` ne le voit pas |
| tests GUT : `test_grass_seedlings.gd` (21), `test_affichage_config.gd`, `test_vue_config_terrain.gd`, `fixtures/make_zone_m6.py` | TEST | fixtures à 20 |
| `viewer-web/` | rien | le seul « 25 » est dans `package-lock.json` |

### 1.6 Données et fixtures

`tests/fixtures/zone_fictive` et `tools/fixtures/make_zone_fictive.py` (8), `tests/fixtures/make_exemplars_m6.py`,
`tests/m5/ser_fictive.py` : à régénérer à 20 m. Couchey déjà calculée : 289 × 196 cellules de 25 m, origine
(842 650 ; 6 689 375) ; **842 650 n'est pas un multiple de 20** : la grille change d'origine, pas
seulement de pas.

### 1.7 À ne pas confondre avec la maille

Dates « 25/11/2026 » ; `ifn_guard.R` (seuil 25 m) ; `H_REF_M = 25` ; `FOLIAGE_SHARE = 0.25` ;
`BIOMES_STAGE_BREAKS = c(0.25, …)` ; `ln(H/25)`.

## 2. Noyaux de dispersion et de concurrence : la conversion en mètres

### 2.1 Concurrence

Le disque est de **15 m** (`RAYON_DISQUE_M`, spec §6), une distance en mètres : **aucune conversion**. La
seule contrainte est que la cellule fasse au moins 15 m ; 20 m la satisfait et `GeometrieGrille::nouvelle`
la vérifie déjà.

### 2.2 Dispersion

- Le noyau est défini **en mètres** : k(r) ∝ exp(−(r / a)^b), r entre centres de cellules, a =
  `kernel_scale_m`, b = `kernel_shape`, lus dans `params/regeneration.parquet`, déduits des distances d50
  et d99 de Lososová et al. 2023 (tableau 1, p. 1488), source citée par l'ADR 0006 (choix 7). **Ces
  paramètres ne changent pas** ; on n'invente aucune distance.
- Seule la **troncature** est en cellules : `kernel_truncation_cells` = K. Pour garder la **même portée en
  mètres** : K₂₀ = ⌈K₂₅ × 25 / 20⌉ = ⌈1,25 × K₂₅⌉ (6 → 8 ; 16 → 20).
- Le garde de la mission 080 (`verifier_portee`, dispersion.rs) est exprimé en mètres (K × côté ≥ d99 pour
  chaque essence présente) : il **continue de refuser** un K trop petit sans changement. Un test le rejoue à
  20 m.
- Ce qui change malgré tout (à dire au rapport) : le noyau est échantillonné plus fin ; la part de graines
  qui tombent dans la cellule même de la source passe d'un carré de 625 m² à un carré de 400 m². La
  **quantité de graines par m² à distance donnée est la même**. Les résultats de M5 ne seront donc **pas
  identiques** à ceux de 25 m : on promet l'invariance par hectare (test, étape 4), pas l'égalité.
- K est un réglage numérique de `config.yml` (bloc `regeneration`), pas une valeur écologique ; les valeurs
  de fixtures (par ex. K = 16 dans `contracts/tests/test_m5a_contracts.py`) suivent la même règle.

### 2.3 Autres grandeurs par cellule

- **Recrutement** : taux en tiges/ha/an × aire (`aire_cellule_ha`, lue du pas) ; l'arrondi aléatoire
  garde l'espérance. Espérance par hectare inchangée, plus de bruit par cellule (aire × 0,64).
- **Semis, cohortes** : densités par ha, inchangées ; la mémoire par cellule ne change pas, le nombre de
  cellules oui (§4).
- **`h_dom`** : par hectare ; voir §1.2 et R3.

## 3. L'alignement

### 3.1 Ce que fait déjà `grid_template()`

`xmin = floor((bbox[1] + eps) / res) × res`, `xmax = ceiling((bbox[3] − eps) / res) × res`, idem en y,
puis `terra::rast(..., resolution = res)`. À `res = 20`, l'origine est **forcément** un multiple de 20 et
l'emprise englobe la bbox. **Rien à modifier dans la fonction** ; il faut (a) un test, (b) vérifier que
tous les appelants lui passent `cfg$grid$resolution_m` (seul `prepare_grid.R:590` l'appelle).

### 3.2 Le test d'alignement demandé

`R/tests/testthat/test-prepare-grid.R`, test **« la grille de sylvigenese coïncide pixel pour pixel avec
`gradients.tif` de sylvostation »** :

1. **Fixture réduite versionnée** : un raster 20 × 20 aux coordonnées exactes de `gradients.tif` de
   Marsannay (archive `marsannay-sylvostation-C20-2026-12-07`, 301 × 251 pixels, origine 845 980 ;
   6 691 020, pas 20 m, EPSG:2154), provenance écrite à côté. Le jeu complet (365 Ko) n'est pas versionné
   (CLAUDE.md : seuls les jeux réduits le sont).
2. `g <- grid_template(bbox, 20)` ; on exige `terra::compareGeom(g, gradients, crs = TRUE, ext = TRUE,
   rowcol = TRUE, res = TRUE)` **et** le même `cellFromXY` pour 100 points tirés.
3. Cas de bord : côté de la bbox exactement sur un multiple de 20 (pas de ligne en plus) ; à 1e-7 sous un
   multiple (idem, `eps`) ; décalé d'un demi-pixel (une ligne en plus).
4. Cas négatif : la même bbox à `res = 25` **ne coïncide pas** (le test montre pourquoi on change).
5. En bout de chaîne (étape 6) : `h_pot` de typopeuplement (mission 209) et `gradients.tif` lus **sans
   rééchantillonnage** ; l'assembleur constate l'égalité de géométrie et refuse, avec une erreur nommée, un
   décalage, au lieu de rééchantillonner en silence.

### 3.3 Les 180 cellules de lisière de Marsannay

À 25 m, 180 cellules de forêt n'ont pas de `h_pot` parce que leur centre tombe dans un pixel de 20 m hors
du masque forestier. Sur la même grille que sylvostation, la cellule **est** le pixel : ce défaut de centre
disparaît. **Il peut en rester** si le masque forestier de sylvigenese (BD Forêt) et celui de sylvostation
(« au moins la moitié de la cellule », ADR 0007) diffèrent : l'étape 6 **compte** ces cellules et les met
au rapport ; elle n'en corrige aucune.

## 4. Le coût

### 4.1 Base

Aucune mesure à 20 m n'est possible sans code, que cette session ne modifie pas. Base : `bench/results/M5.md`
(§3 à §5), `M5_noyau.md`, `M6.md`, mesurés **dans le conteneur** (4 cœurs, 16 Go, Xeon 2,1 GHz), pas sur le
PC de Pascal. Facteur : **1,5625 = (25 / 20)²**.

### 4.2 Ce qui suit le nombre de cellules

- **Temps** : la loi de M5 est proportionnelle au nombre de cellules ; écriture et validateur aussi (M5.md
  §4). → ×1,5625 (E).
- **Mémoire** : la formule de `estimer_ser` (vérifiée à moins de 0,7 % sur huit exécutions) est une somme de
  postes par cellule forestière ou par cellule (adultes, semis, besoins du pas annuel, couches, spectres de
  FFT) : → ×1,5625 (E). Le K de troncature n'ajoute presque rien (`M5_noyau.md` : 21,49 Go à K = 3 et 20 ;
  21,55 Go à K = 60).
- **Disque** : volume de `sim/` par année écrite ∝ cellules.

### 4.3 Couchey, Marsannay, jeu fictif (E)

| Zone | 25 m | 20 m (E) |
|---|---|---|
| Couchey | 289 × 196 = 56 644 cellules | ≈ 88 500 (même surface, ×1,5625) |
| Marsannay | emprise de 25 m déjà calculée | 301 × 251 = **75 551 cellules** (géométrie de `gradients.tif`, lue) |
| Jeu fictif, chaîne complète (`M6.md`) | **72,6 s** (prepare 25,7 ; biomes 5,8 ; trees 20,4 ; dynamics 16,3 ; simulate 4,4) | **≤ 113 s** si tout suivait les cellules (`dynamics` ne les suit pas) |

Ces zones sont de 2 à 3 ordres de grandeur sous C20 : la règle « massif test en moins de 30 minutes sur un
portable » n'est **pas menacée** (marge de l'ordre de dix sur le temps de chaîne du fictif). Je n'ai trouvé
dans `bench/` aucune mesure de la chaîne complète sur Couchey ; la mesure (temps et mémoire résidente de
`simulate`, 25 m puis 20 m) est à faire à l'étape 6 et consignée dans `bench/results/`.

### 4.4 C20, la plus grande SER (E)

C20 : 47,97 M de cellules à 25 m, dont 18,30 M forestières (M5.md §4) ; à 20 m : **74,95 M**, dont
**28,59 M forestières**.

| Grandeur (cas de référence de M5 : S = 8, Σ A = 32, forêt seule, carré) | 25 m | 20 m (E) | Cible | Verdict |
|---|---|---|---|---|
| Temps, 4 fils, 11 années écrites | 58 702 s (16,3 h) | **91 722 s (25,5 h)** | 432 000 s (5 j) | **tient**, marge 4,7 |
| Temps, 1 fil, 11 années écrites | 137 488 s (38,2 h) | **214 825 s (59,7 h)** | 432 000 s | **tient**, marge 2,0 |
| Mémoire, cas de référence | 21,5 Go | **33,6 Go** | 27,9 Go (31 Go − 10 %) | **ne tient plus** (5,7 Go au-dessus) |
| Mémoire, S = 2, forêt seule | ≈ 11,5 Go (toutes cellules) | ≈ 17,9 Go | 27,9 Go | tient |
| Mémoire, rectangle englobant 2× la SER | 27,7 Go | **43,3 Go** | 27,9 Go | ne tient pas |
| Disque, 11 années écrites | 178 à 466 Go | **278 à 728 Go** | hors cible (M5.md §4.3) | à noter |

**Verdict : la décision de 20 m tient pour le temps, pas pour la mémoire de C20 dans le cas de référence**
(8 essences, 15 classes de diamètre ; la composition de C20 est inconnue, c'est l'hypothèse du plan de M5).
Elle tient si C20 est moins riche (S = 2 : 17,9 Go) ou si la simulation passe **par blocs**. La fiche veut
que la question remonte à Pascal : elle est posée à part, dans la PR.

**Pistes, de la plus fidèle à la moins fidèle** (le `dev` en recommande une, il ne tranche pas) :
1. **Simulation par blocs** (par ex. 2 000 × 2 000 cellules, plus une couronne de K cellules : la zone
   tampon du noyau existe déjà) : la mémoire dépend du bloc, plus de la SER. Coût : un module
   d'orchestration dans `simulate` et un test d'égalité bloc / monobloc. **Recommandée** : elle règle aussi
   le cas « rectangle englobant ».
2. **Machine plus grande** pour C20 seule : hors de ce que le plan peut décider.
3. **Réduire S ou Σ A** : change les résultats écologiques, donc question de valeur pour Pascal.
4. **Garder 25 m pour C20** : casse « la même grille que sylvostation » ; à exclure sauf demande de Pascal.

## 5. Découpage du code en étapes testables

Une étape = une PR courte vers `main`, tests écrits d'abord. Commande : `.claude/test-command`
(`bash tools/ci/run_tests.sh`).

| # | Étape | Contenu | Tests qui la prouvent |
|---|---|---|---|
| **1** | **Contrats et réglage** | `config.yml` → 20 ; `config.schema.json` `const: 20` ; relecture de `geotiff_profile.json`, `cell_sheet`, `massif_block` | `contracts/tests/` : un `config` à 25 est **refusé**, message en français citant l'ADR 0009 ; un `config` à 20 passe ; fixtures de contrats à 20 |
| **2** | **Alignement (R)** | test §3.2 ; garde « géométrie identique, sinon erreur » dans l'assembleur ; docs de `prepare_grid.R` | `test-prepare-grid.R` : coïncidence pixel pour pixel, bords, cas négatif à 25 m ; `test-zones-outils.R` : refus nommé d'un décalage |
| **3** | **`prepare`, `biomes`, `trees` à 20 m** | fixtures R à 20 m ; règle de majorité pondérée rejouée ; `h0.tif` (4 arbres par cellule : signalement) | `test-prepare-grid.R`, `test-prepare-trees.R`, `test-biomes.R` ; « une cellule = 0,04 ha » (surfaces lues du pas) ; **les paramètres de `dynamics` sont identiques avant et après** (R5) |
| **4** | **`simulate` à 20 m** | tests paramétrés par `PAS_M` ; docs de `grille.rs`, `concurrence.rs`, `recrutement.rs`, `entrees.rs`, `dispersion.rs` ; K → ⌈1,25 K⌉ ; références régénérées par leur script | `cargo test` : (a) **invariance par ha** : une même forêt à 25 et à 20 m, même densité par hectare et même recrutement attendu à ε près ; (b) refus d'un pixel ≠ `resolution_m` ; (c) `verifier_portee` refuse K × 20 < d99 et accepte ⌈1,25 K₂₅⌉ ; (d) disque de 15 m dans les 3 × 3 cellules à 20 m ; (e) mémoire estimée à moins de 10 % de la résidente |
| **5** | **`assets` et viewers** | `CELL_M` lu de la config ; `resolution_m` écrit par `massif.py` ; `banner.gd` sans défaut silencieux ; cases de LOD vérifiées | `test_assets.py`, `test_assets_sim.py` à 20 m ; GUT : `test_grass_seedlings.gd`, `test_affichage_config.gd`, `test_vue_config_terrain.gd` ; un bloc sans `resolution_m` est refusé |
| **6** | **Zones réelles** | rejeu de Couchey et de Marsannay (§5.1) ; mesure de temps et de mémoire dans `bench/results/` | bout en bout sur le jeu fictif à 20 m ; Marsannay : `h_pot` et `gradients.tif` lus sans rééchantillonnage ; **cellules forestières sans plafond** (180 à 25 m) comptées au rapport |
| **7** | **Selon la décision de Pascal sur C20** | si piste 1 : simulation par blocs | égalité bloc / monobloc au bit près sur le jeu fictif ; mesure de la mémoire sur une SER fictive de 4 000 × 4 000 à 20 m |

Les étapes 1 à 3 ne touchent pas au Rust ; 4 dépend de 1 ; 5 de 4 ; 6 de toutes.

### 5.1 Ce qui doit être recalculé (zones réelles)

| Étape de la chaîne | Dépend de la grille ? | À recalculer | Coût (E) |
|---|---|---|---|
| `prepare` (grille, `forest_mask`, `h0`, `site_potential`, `dtm`, `ser`) | oui | **oui**, Couchey et Marsannay | minutes ; `h0` relit le LiDAR, l'étape la plus longue |
| posage de `sylvostation` et `typopeuplement` (assembleur) | oui | **oui** ; plus de rééchantillonnage pour sylvostation | secondes |
| `biomes`, `trees` (`cell_id`, biome par cellule) | oui | **oui** | minutes |
| `dynamics` | **non, a priori** : ajusté sur les placettes IFN floutées, sans raster fin ; à prouver (étape 3) | non | — |
| `import_tarif` | non | non | — |
| `simulate` | oui | **oui** ; mêmes graines, **résultats différents** (autre maille) | secondes à minutes sur ces zones |
| `assets`, rapports HTML | oui | **oui** | minutes (M6 : 21,7 s pour 3 années du fictif) |

Les résultats à 25 m sont **gardés** (renommés, hors dépôt) jusqu'à ce que Pascal ait vu les écarts. Couchey
attend encore ses relances `h_pot` et station (journal du 30/11/2026) : la grille de 20 m s'y **ajoute**.

## 6. Choix tranchés par le `dev` (réversibles)

| N° | Choix | Raison | Pour le défaire |
|---|---|---|---|
| **C1** | `resolution_m` : `const: 20` dans le schéma | une grille pour les deux projets ; une valeur libre laisserait un décalage silencieux avec sylvostation | remplacer la constante par un `enum` |
| **C2** | K reste en **cellules**, converti par ⌈K × 25 / 20⌉ | aucun champ de contrat nouveau ; le garde (en mètres) protège le sens | clé en mètres (`kernel_truncation_m`) par une ADR |
| **C3** | Anciens résultats à 25 m **gardés**, pas écrasés | comparaison avant décision | supprimer le dossier |
| **C4** | Pas de mesure à 20 m dans ce plan | la fiche interdit de modifier le code ; aucune extrapolation n'est présentée comme mesure | mesure à l'étape 6 |
| **C5** | « Aligné Sentinel-2 » lu comme « même grille que sylvostation » | l'ADR 0007 de sylvostation écrit que le pixel à pixel avec Sentinel-2 est impossible en Lambert-93 | — |
| **C6** | Le BRIEF n'est pas réécrit ; il reçoit un renvoi à l'ADR 0009 à l'étape 1 | le BRIEF est le cahier des charges de Pascal | — |

## 7. Risques

- **R1, mémoire de C20** (§4.4) : le seul qui met la décision en défaut ; question à Pascal.
- **R2, références figées** : `nominal.json` et celles de M5 changent ; régénération par le script
  d'origine, relue (on attend ± 56 % de cellules, pas de changement de densité par ha).
- **R3, `h_dom` plus bruitée** : 4 arbres par cellule au lieu de 6,25 pour « 100 plus gros par ha » ; à dire
  au rapport de `simulate`, pas à corriger.
- **R4, viewers** : cases de LOD et textures de sol peut-être calées sur 25 m ; l'étape 5 les lit une à une.
- **R5, `dynamics` indépendant de la grille** : affirmé par lecture, à prouver (étape 3).
- **R6, masque forestier** : BD Forêt contre « moitié de cellule » de sylvostation ; les désaccords sont
  comptés et signalés (§3.3).
