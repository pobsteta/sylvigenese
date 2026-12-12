# Plan de la mission 225 : fabriquer les données d'entrée de la SER C20 entière à 20 m

> Plan seul, **aucun code, aucun téléchargement, aucune écriture hors du dépôt** (fiche de la mission 225, décision de Pascal du
> 12/12/2026). Rédigé le 12/12/2026 par `dev`.
> Étiquettes : **(L)** lu dans le code, un plan ou un référentiel du dépôt ; **(E)** estimé ici, jamais mesuré ; **(H)** hypothèse à
> vérifier. Les coûts sont en « passes de 3 $ » (une passe = une session de `dev` au budget de 3 $).
> Sources : `docs/plans/c20-catalogue-de-dalles.md` (« Lancer C20 au niveau SER »), `docs/plans/c20-config.yml`,
> `docs/plans/grille-20m.md`, `docs/adr/0006-niveau-ser.md`, `docs/adr/0009-grille-20m.md`, `docs/referentiels/surfaces-ser.md`,
> `R/prepare_grid.R`, `tools/zones/README.md`, `simulate/src/entrees.rs`, `bench/results/grille_20m_prepare.csv`,
> `bench/m5/cohortes_marsannay_provisoire.py`, `tests/m5/ser_fictive.py`, `pilotage/journal.md`.

## 0. En bref

1. **Le moteur lit sept rasters, un `ser.csv`, des paramètres et des cohortes ; il ne lit ni `dtm.tif`, ni `trees_init.parquet`** (L :
   `entrees.rs:1247-1340`). Le goulot de `trees` (mission 213, MNH entier) n'est donc **pas sur le chemin de C20 au niveau SER**.
2. **Aucune chaîne du dépôt ne tient à l'échelle de C20, et deux entrées n'ont aucune chaîne** :
   - `prepare` (R) lit le MNH et le masque d'un seul tenant, exige des entrées inutiles à C20 (`dtm.tif`, polygones nemeton,
     `lidar_tiles.gpkg`) et a coûté 956 s et 6,4 Go pour 88 084 cellules (L, `grille_20m_prepare.csv`) : extrapolé à 75 M cellules, de
     l'ordre de **9 jours** (E, linéaire ; la part fixe de ces 956 s n'est pas mesurée) et la mémoire n'est pas extrapolable. Il faut un
     **découpage par dalle de 1 km** (§3).
   - **`cohorts_init.parquet` réel et `params/regeneration.parquet` réel n'ont aucune chaîne** : `prepare` « l'écrira (M5b) » (L,
     contrat `prepare.cohorts_init`), je n'en ai trouvé aucune dans `R/`, `python/` ni `tools/` (recherche par `grep`). Seuls existent
     des générateurs d'essai (§5, §6).
3. **Trois entrées dépendent d'autres projets de Pascal** (`site_potential.tif` : typopeuplement ; `station_gradients.tif` :
   sylvostation ; `params/` : IFN brut et tarif-nemeton hors dépôt). Je ne les produis pas, je dis ce qu'il faut demander.
4. **Tout ce qui est écologique est provisoire** tant que les cohortes et la régénération réelles (voie B) ne sont pas faites. **Décision de Pascal du 12/12/2026 (§9)** : une
   **première mesure de durée et de mémoire sur entrées provisoires**, marquée comme telle partout, **sans lecture écologique** (§9, décision 1).
5. **Ordre de grandeur de la préparation** : 7,5 à 10 passes de 3 $ (**22,5 à 30 $**, E) pour les entrées provisoires, hors cohortes réelles
   (mission à part, non chiffrée). Détail au §8.

## 1. Emprise exacte de C20

| Point | Valeur | Étiquette |
|---|---|---|
| Nom | **C20 « Plateaux calcaires du Nord-Est »** | L (`surfaces-ser.md:34`) |
| Surface | 29 980 km², taux de boisement 38 % (11 440 km² de forêt, IC ± 38 000 ha) | L |
| Cellules à 20 m | 29 980 km² ÷ 400 m² = **74,95 M** ; forestières 28,6 M (38 %) | L (fiche) / calcul |
| Source du contour | polygones SER de l'IGN/IFN, `ser_l93.zip` du cache de sylvostation (Lambert-93, **polygones entiers**, sans découpe, règle de `tools/zones/README.md`) | L ; fichier non rouvert ici |
| Emprise du `grid.tif` | **rectangle englobant** du contour, arrondi vers l'extérieur sur des multiples de 20 m (`grid_template`, L). **Non calculée** : le contour n'est pas dans le dépôt. | — |

**Point à ne pas manquer** : les 75 M cellules sont celles de **la SER**. Le `grid.tif` est un rectangle ; C20 est un arc étroit
(les départements concernés sont à tirer du contour, non lu ici) : le rectangle compte sans doute **2 à 3 fois plus de
cellules** (E, 150 à 225 M), dont une majorité hors SER (valeur `ser.tif` d'une autre SER, ou sans donnée). Conséquence : le moteur lit
chaque raster d'un seul tenant (`lire_raster`, L, `entrees.rs:1278`), et l'estimation compte 33 à 125 octets par cellule de grille pour
ces couches (L, plan 223) : **9 Go pour 75 M cellules, jusqu'à 28 Go pour 225 M** (E). Cette part peut dépasser le plafond de 24 Go
de `c20-config.yml`. **La première chose à faire (passe 0) est de calculer le rectangle** ; si le surcoût est réel, c'est une décision de
sens (découper C20 en deux grilles ? mettre les cellules hors SER hors grille ? voir décision 5 du §9 : sous le plafond de 24 Go, rectangle entier gardé, cellules hors SER inertes ; au-delà, retour à Pascal avec le chiffre).

**Où ranger** (proposition, rien écrit) : les entrées finales tiennent en **17 à 26 Go** (E, §2) et la sortie d'une année de C20 est
bien plus lourde ; le moteur écrit `sim/` à côté des entrées, dans `data/<zone>/`, avec un plancher de 60 Go libres (L). `/` a 71 Go
libres : **trop juste**. Je propose **`/media/pascal/data1/sylvigenese/c20/`** (186 Go libres), relié par `data/c20` (lien symbolique, `data/`
est hors dépôt). Le montage de `data1` n'est pas permanent : le script de lancement doit refuser (code explicite) si le point de montage est absent, sinon un
`data/c20` vide sur `/` serait créé en silence. Les téléchargements bruts (§3) ne s'y accumulent pas : ils sont traités puis effacés dalle par dalle.

## 2. Inventaire, entrée par entrée

Format : source ; chaîne qui la produit ; tient-elle à l'échelle ; choix de sens. Les volumes sont ceux du fichier **final** compressé,
sur 75 M cellules (150 à 225 M si le rectangle est plus grand, E).

| # | Entrée | Source (millésime, licence) | Chaîne existante | À l'échelle de C20 ? | Taille finale (E) |
|---|---|---|---|---|---|
| 1 | `grid.tif` | contour SER (IGN/IFN, `ser_l93.zip`, licence **non citée par le README de `tools/zones` (H : Licence Ouverte, à vérifier en passe 0)**) | `grid_template` + `write_grid_raster` (L, `prepare_grid.R:71,639`) | **oui** (une fonction de `terra`, pas de lecture de données) ; mais appelée dans `prepare_grid` qui exige tout le reste | < 1 Go |
| 2 | `forest_mask.tif` | **BD Forêt V2** de l'IGN, recoupée, sans la TFV `LA6` (décision de Pascal du 29/11/2026, L README) ; (un masque dérivé du MNH n'est **pas** proposé : il contredirait cette décision, décision 8 du §9, écarté) | `prepare_grid` à partir de `forest_mask.gpkg` | **non en l'état** : un seul GeoPackage pour plusieurs départements (nombre à tirer du contour), rasterisation d'un coup. Par dalle : oui | < 0,5 Go |
| 3 | `h0.tif` | **MNH LiDAR HD** de l'IGN à 50 cm (Licence Ouverte 2.0, H : à confirmer), percentile 95 par cellule de 20 m (PROVISOIRE, L spec §5) | `aggregate_h0` (L, `prepare_grid.R:405`) | **non en l'état** (voir §3) ; **oui par dalle** | 1 à 2 Go |
| 4 | `chm_date.tif` | date de vol par dalle | `lire_dates_vol.R` : **lit les points** des LAZ (0,5 %, `lidR`) (L README) | **non** : exigerait de télécharger les nuages de points de C20 (centaines de Go, E). **À remplacer par la date que l'IGN publie avec les dalles** (H, à vérifier en passe 0 : index des blocs LiDAR HD) | < 0,2 Go |
| 5 | `site_potential.tif` | **typopeuplement**, bande `h_pot` de `variables.tif` (projet de Pascal ; prototype « non validé », RMSE 3,33 m sur Couchey, L journal 30/11) | `tools/zones` étape `h_pot` (L) ; la bande n'est **jamais remplacée** par un autre calcul (L README) | dépend de typopeuplement sur C20, **hors dépôt** | 1 à 2 Go |
| 6 | `station_gradients.tif` (F, R, T) | **sylvostation**, qui travaille sur C20 à 20 m, même grille (ADR 0009, L) | étape `station` : copie, contrôle d'emprise, validation (L README) | **oui** si sylvostation a déjà une couche C20 entière (H, à demander) ; sinon dépend de son calcul | 2 à 4 Go (3 bandes Float32) |
| 7 | `ser.tif` + `ser.csv` | polygones SER (idem 1) | `prepare_grid` (alluvions, spec §7) | oui par dalle | < 0,5 Go |
| 8 | `zone.yml` | à écrire | `assembler_zone_nemeton.R` l'écrit s'il n'existe pas | trivial | < 1 Ko |
| 9 | `params/` (`growth`, `mortality`, `recruitment`, `height_curve`, `allometry`) | **IFN brut** (C20 : 10 487 placettes, 116 335 arbres vivants de 1re visite, L `types-vegetation-ifn.md`), Licence Ouverte ; `tarif-nemeton` | `dynamics` (R, `mgcv`) + `import_tarif` (L Makefile) | **oui** : la taille est celle de l'IFN, pas de la grille ; durée non mesurée à cette échelle (E : minutes à quelques heures) | < 10 Mo |
| 10 | `params/regeneration.parquet` | Lososová et al. 2023 (CC BY, **lue**), Niinemets et Valladares 2006 (sans licence : **lue, non recopiable**), Frontiers (feuille de données), Gaudio (thèse) (L `regeneration.md`) | **aucune** (le contrat existe, `regeneration.schema.json`) ; `tests/m5/ser_fictive.py` fabrique une table d'essai | — | < 1 Mo |
| 11 | `cohorts_init.parquet` | à construire (§5) | **aucune** pour C20 ; `bench/m5/cohortes_marsannay_provisoire.py` fait du provisoire à Marsannay | **non en l'état** (voir §5) | **7 à 16 Go** (E, §5) |

Total des fichiers finaux : **de l'ordre de 17 à 26 Go** (E, cohortes comprises : ~10 Go de rasters, 7 à 16 Go de cohortes), à comparer au pic de mémoire de lecture du moteur (§1).

## 3. Rasters 3 à 7 : de la dalle de 1 km au rectangle de C20

**Ce qui ne tient pas** : `prepare_grid` lit `chm.tif` d'un seul tenant (`read_raster_2154`, L `:682`), puis `crop` + `extend` à la grille
entière avant d'agréger (L `:446`) ; le MNH de C20 compte **1,2 × 10¹¹ pixels de 50 cm** sur la SER (29 980 km² × 4 M px/km², calcul), **4,6 × 10¹⁰** en
forêt seule. Aucune mémoire de portable n'y tient d'un seul tenant, et le chemin n'a jamais été mesuré au-delà de Couchey (35 km²).

**Chemin retenu (décision 6 du §9, Pascal, 12/12/2026) : `prepare` lui-même devient capable de travailler par dalles, une seule chaîne, aucun script parallèle ; une ADR est à écrire en passe 1.** Code en passes 1 et 2. `prepare` fait alors, pour chaque dalle
de 1 km du MNH IGN (les dalles sont alignées sur des multiples de 1 km ; 1 km = 50 cellules de 20 m exactement, E : à vérifier sur la dalle
réelle, l'IGN décale le pixel d'un demi-pixel, déjà géré par `aggregate_h0`) : (a) télécharge le MNH de la dalle ; (b) agrège h0 (percentile 95) ;
(c) efface le brut ; (d) écrit un petit fichier de dalle ; puis assemble en un raster final (`gdalbuildvrt` puis `gdal_translate`, formats
ouverts, logiciels libres). Reprise par dalle (un marqueur, comme `.done` du moteur). **Réutilise** `aggregate_h0`, `write_grid_raster` et la
validation `contracts/validate`. **Ce choix coûte plus qu'un script à côté** : il modifie `prepare_grid`, dont les tests (`test-prepare-grid.R` : 49 attentes, `test-prepare-trees.R`, etc., L plan 20 m) doivent rester verts à l'identique sur les petites zones (une zone d'une seule dalle doit redonner les mêmes fichiers qu'aujourd'hui, au bit près), et il doit rendre facultatives les entrées inutiles à C20 (`dtm.tif`, polygones nemeton, `lidar_tiles.gpkg`) **sans valeur par défaut silencieuse** : l'ADR dit comment (mode « SER » explicite dans `config.yml`). Estimation (E) : passe 1 de 2 à 3 passes au lieu de 1 à 2.

| Grandeur | Estimation (E, jamais mesurée) | Base |
|---|---|---|
| Dalles de 1 km | 29 980 (SER entière) ; « forêt seule » ~11 440 : **l'économie est une hypothèse, probablement surestimée** (38 % de forêt fragmentée : la plupart des dalles de 1 km en touchent une part) | surface ÷ 1 km² |
| MNH IGN par dalle (50 cm, Float32, compressé) | 5 à 15 Mo | **hypothèse** : à mesurer sur 3 dalles en passe 0 |
| Volume téléchargé | **150 à 450 Go** (SER) ; 57 à 170 Go (forêt seule, borne basse peu probable, voir ci-dessus) | produit |
| Temps de téléchargement | 1,5 h (170 Go à 30 Mo/s) à plusieurs jours si l'IGN bride | **hypothèse** de débit ; non testé |
| Temps de calcul par dalle (agrégation P95 de 4 M pixels) | 0,2 à 1 s | **hypothèse** ; Couchey ne donne pas ce chiffre (956 s pour tout `prepare`) |
| Pic de mémoire | < 1 Go par fil | une dalle à la fois |
| Disque des intermédiaires | **< 5 Go** (une dalle brute à la fois par fil, effacée) ; les 150 à 450 Go ne sont **jamais** posés | par construction |

Licence : le MNH LiDAR HD est diffusé par l'IGN sous Licence Ouverte (H, **à citer avec sa date de consultation en passe 0**, jamais
recopié dans le dépôt). **Couverture** : le LiDAR HD de C20 est-il complet ? (H : l'IGN annonçait la France entière pour 2026 ; une dalle
manquante reste **signalée**, jamais comblée, règle de « Signaler plutôt que deviner ».) C'est un point de la passe 0, car une SER à moitié
couverte change le sens de la mesure.

Lien avec la règle IFN : rien dans ce chemin ne croise une placette IFN avec un raster fin (L : aucun point IFN en entrée) ; la garde `assert_no_fine_extract_on_ifn()` n'est
pas sollicitée.

## 4. `site_potential.tif` et `station_gradients.tif` : ce qui vient des autres projets

C'est **l'action de Pascal**, pas un travail de ce dépôt : lancer typopeuplement et sylvostation sur C20 entière à 20 m, même grille que
le §1 (origine multiple de 20 m, EPSG:2154). L'assembleur sait ensuite poser leurs sorties (étapes `h_pot` et `station`, L) en vérifiant
l'emprise : **l'emprise doit couvrir le rectangle du §1**, faute de quoi l'étape refuse (L). Deux risques à dire d'avance :

1. **h_pot partiel** : l'étape `h_pot` accepte une couverture partielle et la dit ; le moteur compte les cellules forestières sans plafond. À l'échelle de C20, une
   couverture trouée devient un compte de millions de cellules signalées, pas un refus (L README) : à regarder avant de lancer la mesure.
2. **Prototype non validé** : le `h_pot` de Couchey était « appris sur le relief seul, RMSE 3,33 m, non validé » (L journal 30/11). Pour C20, **le statut de
   la couche est celui que typopeuplement déclare** ; il est recopié dans `zone.yml`/le rapport, jamais embelli.

**Décision 4 du §9 (Pascal, 12/12/2026)** : ces deux couches **n'existent pas** sur C20 entière (sorties complètes de sylvostation : D11 seulement). Ce sont **deux missions à part** (sylvostation sur C20, typopeuplement sur C20), ouvertes par l'orchestrateur **après la passe 0**, plan d'abord ; leur coût n'est pas dans ce plan. La passe 3 du §8 en dépend.

## 5. `cohorts_init.parquet` : le point de sens principal

**Contrat** (L) : par cellule forestière, essence (code espar), classe de diamètre (K = 6 classes de 5 cm, L `c20-config.yml`), `stems_ha`,
`source` non vide. L'état des semis n'y est pas : il est déduit à t0 « en régime » par le moteur (L, décision Q2 du 26/11).

**Volume** : en voie A (S = 8 essences **partout**, K = 6 classes de `c20-config.yml`), 8 × 6 = 48 lignes par cellule × 28,6 M cellules forestières
≈ **1,37 milliard de lignes** (calcul ; si une classe sans tige est omise, moins). En mémoire d'état du moteur : 4 × 8 × 6 = 192 octets par cellule, soit 5,5 Go
(formule de l'ADR 0006, **dont les valeurs sont S = 8, K = 15, 480 octets par cellule** ; K = 6 vient de `c20-config.yml`, le calcul à K = 6 est le mien). En Parquet compressé :
**7 à 16 Go** (E, 5 à 12 octets par ligne, hypothèse à mesurer). Une voie B (2 à 4 essences par cellule, H) donnerait 3 à 4 fois moins. **Le fichier ne se construit pas en mémoire** : il faut un écrivain par groupes de lignes, **par dalle de
2 048 cellules** (la taille de lecture du moteur, L), sinon pyarrow ne tient pas. `bench/m5/cohortes_marsannay_provisoire.py` construit tout en
mémoire pour 56 000 cellules (L) : **ne tient pas tel quel** à C20. **Réutilisable en passe 5** : `bench/m5/zone_foret.py` (L) traite `cohorts_init.parquet` **par lots, mémoire bornée à toute taille** ; son schéma de lecture et d'écriture par lots sert de modèle à l'écrivain.

**D'où viennent les cohortes ?** Trois voies, et Pascal a choisi la voie A le 12/12/2026 (décision 1 du §9) :

| Voie | Principe | Coût de passe | Valeur écologique | Compatible avec les règles |
|---|---|---|---|---|
| **A. Générateur d'essai à l'échelle** | extension du script de Marsannay : S essences, K classes, densités déterministes (aucune donnée de C20 que les rasters) | 1 passe | **aucune** (marqué `provisoire`, source écrite dans chaque ligne) | oui : « valeur provisoire marquée » ; **ne mesure que durée et mémoire** |
| **B. Fondée sur l'IFN par type de végétation** | spec §4.2 et point 7 : composition et structure tirées du **type de végétation** et du stade, d'après les **distributions IFN par type** (jamais une placette posée sur une cellule) | **plusieurs passes, mission à part** (non chiffrée) | réelle, sous réserve de la qualité des types | oui si les distributions sont des **statistiques par type**, pas des extraits fins |
| **C. Hybride** | A pour la première mesure, B ensuite, **mêmes noms de fichiers** | A + B | A d'abord, B après | oui |

**Blocage de B (L journal 30/11 et 105)** : sylvostation n'écrit pas la classe de station **par placette** (calculée en mémoire) ; le croisement
station × peuplement × stade « ne peut pas être compté aujourd'hui » ; la source des **types de végétation réels de C20** est **reportée à l'ouverture de la mission des cohortes réelles** (décision 2 du §9)
(le catalogue `biomes/*.yml` ne porte que 16 types fictifs). B n'est donc **pas prête** : c'est une mission à ouvrir (hors de ce plan), pas une passe de préparation.

**Choix de S pour la mesure (A)** : le temps et la mémoire dépendent du nombre d'essences S (4 × S × K octets par cellule, L ADR 0006). Prendre S = 2 comme à Marsannay
**sous-estimerait** la mémoire d'un facteur 4. **Décidé : S = 8 et K = 6** (S = 8 de l'ADR 0006, L ; K = 6 de `c20-config.yml`, L), avec les huit essences les plus
fréquentes de C20 **dans l'IFN** (un décompte par essence, pas une valeur écologique ; liste à dire, source citée).

## 6. `params/regeneration.parquet`

- **Contrat** : `regeneration.schema.json` (L). **Aucune chaîne ne l'écrit** pour des essences réelles (§0).
- **Sources** (L `regeneration.md`) : la dispersion de **Lososová** est **lue et reprenable** (CC BY, sept classes) ; **Niinemets** (tolérance à
  l'ombre) est **lue mais non recopiable** (aucune licence) : elle ne peut entrer que par la clé `external.niinemets_annex_a` (chemin + sha256 hors dépôt, L `config.yml`) ; la fécondité, la maturité et la survie
  des semis : statuts `publié`, `manquant` ou `absent` selon la ligne. **Je n'ai pas relu ces fiches ligne à ligne** : un tableau des essences retenues (S = 8) contre le statut de chaque grandeur est à produire en passe 5.
- **Pour la mesure** : une table `provisoire: true` construite avec le générateur d'essai (`tests/m5/ser_fictive.py`, `regeneration_rows`, L) pour les S essences, avec **la dispersion de
  Lososová** là où elle est lue et reprenable. Le temps de calcul dépend du **demi-noyau** `kernel_truncation_cells` (4 dans `c20-config.yml`, « valeur du banc ») et du seuil, pas de
  l'écologie des valeurs.
- **Ce que la mesure ne dira pas** : rien sur la plausibilité écologique de la régénération de C20.

## 7. Où la chaîne casse à l'échelle, en résumé

| Étape | Mémoire | Durée | Disque | Verdict |
|---|---|---|---|---|
| `prepare` entier | non extrapolable (6,4 Go pour 35 km², L) | ~9 jours (E, linéaire) | — | **ne tient pas** |
| `trees` | > 20 Go sur un MNH entier (L, mission 213) | — | — | **hors du chemin SER** |
| MNH par dalle de 1 km | < 1 Go par fil (E) | heures (téléchargement, E) | < 5 Go de transit (E) | **tient** si le débit tient |
| `dynamics` | petite (IFN) | minutes à heures (E) | négligeable | tient |
| `cohorts_init` | écrivain par dalle requis | heures (E) | 7 à 16 Go (E) | **à coder** (voie A) |
| Lecture par le moteur | 9 à 28 Go selon le rectangle (E, §1) | — | — | **à vérifier avant la mesure** |

## 8. Passes de 3 $ et coûts

> **Mise à jour après la passe 0 et sa reprise 1 (12/12/2026, `docs/plans/c20-passe0.md`).** Chiffres qui bougent : rectangle **326,4 M** de cellules (§1 attendait 150 à 225 M) ; mémoire gardée **25,5 Go contre 24 Go**, et **réelle ≈ 43 à 47 Go** car `Moteur::preparer` garde les spectres des noyaux de la grille entière (≈ 21 Go pour 8 candidates, non vus par la garde) : **une passe de plus, sur le moteur, avant la passe 6** (total **8,5 à 11 passes**, E) ; **32 100 dalles** couvertes sur 32 110 ; MNH de **16 Mo** par dalle, **514 Go** et **≈ 42 h** de téléchargement en série par WMS ; **disque : 514 Go > 186 Go libres sur `data1`**, donc la passe 2 télécharge, agrège à 20 m et **efface dalle par dalle**, ne gardant que les rasters à 20 m ; la date de levé est **par dalle dans l'index WFS** (`lire_dates_vol.R` inutile pour C20). Recommandation : corriger d'abord le moteur, puis rectangle entier à `tiling_cells: 1024` et mesure du pic en passe 6.

Le coût d'une passe est celui qu'ont eu les passes de ce projet (3 $ par passe d'agent, L : consigne de la fiche) ; **le nombre de passes est mon estimation**, pas une mesure.

| Passe | Contenu | Dépend de | Coût (E) |
|---|---|---|---|
| **0** | **Lire** le contour SER dans le cache de sylvostation (lecture seule, déjà sur le disque) ; calculer le rectangle et le nombre de cellules ; **télécharger** et mesurer 3 dalles MNH réelles (taille, date, alignement) ; vérifier la couverture LiDAR HD de C20 ; trouver où l'IGN publie la date de levé | décision 3 (trois dalles MNH, rangées sur `/media/pascal/data1`, **montage à vérifier** avant d'écrire) | 1 passe |
| **1** | **ADR** (`prepare` par dalles, une seule chaîne, mode « SER » explicite) ; `prepare` par dalles : grille, masque, SER, h0 ; dalle sans donnée marquée « sans donnée » et comptée au rapport (décision 7) ; tests : zone fictive et Couchey identiques à aujourd'hui, **mutation** : décalage d'un demi-pixel détecté | passe 0 | **2 à 3 passes** |
| **2** | Lancement sur C20 (heures de calcul, peu de jetons) : surveiller, reprendre, valider chaque raster avec `contracts/validate` | passe 1 ; `data1` monté | 1 passe |
| **3** | Poser `site_potential` et `station_gradients` (assembleur), contrôle d'emprise et de couverture | **missions à part** sylvostation C20 et typopeuplement C20 (hors total) | 0,5 à 1 passe |
| **4** | `dynamics` + `import_tarif` sur l'IFN de C20 (S essences) | accès à l'IFN brut | 1 passe |
| **5** | `regeneration.parquet` provisoire + `cohorts_init.parquet` voie A (écrivain par dalle, S = 8, K = 6), avec tests de volume et de conformité | passes 2 et 4 | 1 à 2 passes |
| **6** | Validation d'ensemble : `contracts/validate` sur la zone, estimation de mémoire du moteur (garde), `zone.yml`, `config_c20.yml` ; lancement **non fait** (top départ de Pascal) | toutes | 1 passe |

**Total : 7,5 à 10 passes, soit 22,5 à 30 $ (E)**, passe 3 comprise mais **sans** les deux missions dont elle dépend. Aucune de ces passes ne lance la mesure de C20 (la décision du 11/12/2026 la réserve au top départ de Pascal). **Hors périmètre** : la voie B des cohortes (mission à part, non chiffrée).

## 9. Décisions de Pascal du 12/12/2026 et recommandation

Les cinq questions posées par la première version de ce plan sont **tranchées** par Pascal le 12/12/2026 (plus les trois mineurs de la relecture). Rien n'est à lui redemander.

| N° | Décision (Pascal, 2026-12-12) | Effet sur le plan |
|---|---|---|
| 1 | **Oui** : voie A. Cohortes initiales et régénération **provisoires** (S = 8 essences les plus fréquentes de C20 dans l'IFN, K = 6), marquées `provisoire`, pour une **mesure de durée et de mémoire seulement**. | §5, §6, passe 5 |
| 2 | Source des types de végétation : **reportée** à l'ouverture de la mission des cohortes réelles (voie B). | §5 ; voie B hors total |
| 3 | **Oui** : la passe 0 peut télécharger **trois dalles MNH LiDAR HD** de l'IGN, rangées sur `/media/pascal/data1` (**montage à vérifier**). Le contour SER est lu dans le cache de sylvostation. | passe 0 |
| 4 | sylvostation et typopeuplement **n'existent pas** sur C20 entière (sorties complètes de sylvostation : D11 seulement) : **deux missions à part**, ouvertes par l'orchestrateur après la passe 0, plan d'abord. | §4 ; passe 3 en dépend |
| 5 | Le rectangle est mesuré en passe 0. **Sous le plafond de 24 Go** : `grid.tif` rectangulaire entier, cellules hors SER inertes. **Au-delà** : retour à Pascal avec le chiffre. | §1 |
| 6 | Architecture : **`prepare` rendu capable de travailler par dalles** (une seule chaîne), **pas** de script parallèle. **ADR à écrire en passe 1.** | §3, passes 1 et 2 |
| 7 | LiDAR HD partiel : les cellules sont **gardées, marquées « sans donnée », non calculées, comptées au rapport**. | passe 1 |
| 8 | Masque : **BD Forêt V2 maintenue** (décision du 29/11/2026) ; masque dérivé du MNH **écarté**. | §2 |

**Ordre recommandé** : passe 0 ; en parallèle, l'orchestrateur ouvre les deux missions sylvostation et typopeuplement (les plus longues) ; passes 1 et 2 ; passes 4 et 5 ; passe 3 quand les
deux missions ont rendu ; passe 6. La voie A répond à la seule question que la mesure peut trancher (C20 tient-elle dans 31 Go et 5 jours ?) sans prétendre à un résultat écologique, et se
remplace plus tard sans toucher au moteur (mêmes noms de fichiers).

**Question restante** : aucune. Un retour à Pascal est prévu à un seul endroit : un rectangle de C20 au-delà du plafond de 24 Go (décision 5).

## 10. Ce que ce plan ne dit pas

- Aucune valeur n'a été mesurée : les débits, la taille des dalles, la durée de l'agrégation et la taille de `cohorts_init` sont des **estimations** (E) ou des **hypothèses** (H).
- Je n'ai relu ni le code des écrivains Parquet existants, ni les fiches de `regeneration.csv` ligne à ligne.
- La licence du MNH LiDAR HD et la couverture de C20 sont à confirmer en passe 0 : je ne les ai pas rouvertes.
- `dynamics` et `import_tarif` n'ont jamais tourné sur l'IFN d'une SER entière (L : seul Marsannay/Couchey) : durée et mémoire non connues.
