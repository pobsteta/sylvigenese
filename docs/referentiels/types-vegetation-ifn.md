# Types de végétation tirés de l'IFN : état des lieux avant tout calcul (mission 105)

- **Propriétaire :** Pascal
- **Date de l'état des lieux :** 2026-11-30 (ajout seul : une version ultérieure s'ajoute, ne remplace pas)
- **Mission redite :** établir, sur l'export réel de l'IFN et sur les sorties de sylvostation, ce que chaque fichier fournit pour construire les types de végétation de `biomes` (strates arborée, arbustive, herbacée ; sol ; nom par le code d'habitat `HAB`, puis par un code EUNIS ; **EUNIS écarté par Pascal le 30/11/2026, voir §5**). **Aucun type n'est calculé ici** : on lit, on compte, on propose un plan chiffré.
- **Décision éclairée :** l'approche nationale retenue par Pascal le 30/11/2026 (valeurs : placettes IFN de la GRECO ; clé de station : celle de sylvostation, seuils par GRECO ; nom : `HAB` de l'IFN rattaché en plus à EUNIS ; **EUNIS écarté le 30/11/2026, §5 : code CORINE seul**). Le catalogue `biomes/*.yml` ne porte que les 16 types inventés du jeu fictif ; sur Couchey, 33 128 cellules de forêt n'ont aucun type (journal, 30/11/2026).

## Sources lues et conventions de comptage

| # | Source | Ce qui y a été lu |
|---|---|---|
| S1 | Export IFN `export_dataifn_2005_2025.zip` (cache de sylvostation), daté du 2026-10-07 : `PLACETTE`, `ARBRE`, `COUVERT`, `FLORE`, `BOIS_MORT`, `HABITAT`, `ECOLOGIE`, `espar-cdref13.csv`, `metadonnees.csv`, notices `IGN_DB_doc_*.pdf` | tous les comptes ci-dessous ; les n° de ligne sont ceux de `metadonnees.csv` de cet export |
| S2 | Sorties de sylvostation sur C20 (recopiées pour la session ; journal, 30/11/2026) : `types.csv`, `effectifs_calibration.csv`, `etat_de_preuve.csv`, `fusions_types.csv`, `legende_types.csv`, `fertilite.csv`, `especes_indicatrices.csv`, `cle_terrain.csv`, etc. | point 2 et 3 |
| S3 | Code de sylvostation, lecture seule : `<sylvostation>/R/typologie.R`, `R/placettes.R`, `R/sorties.R`, `_targets.R` | point 2 |
| S4 | Sorties de typopeuplement sur Couchey (v2) : `correspondance_types.csv`, `parts_types.csv`, `fiche_validation.md` | type de peuplement (point 1) |
| S5 | Dépôt : `biomes/*.yml`, `contracts/json/biome.schema.json`, `contracts/catalog.yml`, `R/biomes.R`, `data/couchey/` | point 6 |

**Conventions.** *C20* = lignes de `PLACETTE` dont `SER` = C20 ; *GRECO C* = lignes dont `GRECO` = C (C20 en fait partie, avec C11, C12, C30, C41, C42, C51, C52). Une **placette** = un `IDP` distinct (il est gardé à la 2e visite) : C20 compte 10 487 placettes (10 482 de 1re visite), GRECO C 21 044 (21 033 de 1re visite). Un **relevé** = un couple (`CAMPAGNE`, `IDP`) ; `PLACETTE` compte 18 348 relevés en C20 et 36 702 en GRECO C, un par visite (`effectifs_calibration.csv` de sylvostation donne bien 36 702 pour la GRECO). Toutes les tables se joignent à `PLACETTE` par (`CAMPAGNE`, `IDP`) sans ligne orpheline (ARBRE, COUVERT, FLORE, BOIS_MORT, HABITAT, ECOLOGIE : 0 ligne sans placette). Les comptes sont ceux de l'export brut, sans filtre, sauf mention.

**Ce que l'export ne fournit pas :** les coordonnées de `PLACETTE` sont floutées (précision d'environ 700 m). Rien de ce document ne croise une placette avec un raster fin ; la classe de station d'une placette doit venir de ses propres relevés (règle du projet).

## Résumé

1. **Strate arborée** : complète sur 10 089 placettes de C20 (arbres vivants de 1re visite), essence par arbre, `C13`, `V` ; tiges/ha calculables par le poids du cercle (IMOT, `ifn-placettes.md` §1), mais le poids `W` de l'export s'écarte de ce poids pour 10,8 % des arbres vivants de C20 : choix à faire.
2. **Strates arbustive et herbacée** : la flore (`FLORE`) a une espèce et une abondance, **sans strate** ; l'export ne donne pas le port des espèces. Le couvert par strate est dans `ECOLOGIE` (`LIGN1`, `LIGN2`, `HERB`, `MOUSSE`, en dixièmes), sans composition.
3. **Sol** : humus (`HUMUS`, classification Jabiol) et type de sol (`TSOL`) sur 10 447 placettes de C20 ; bois mort au sol (transect de 12 m) sur 6 646 placettes de C20, mais **absence de ligne = absence de pièce ou transect non fait : l'export ne le dit pas**.
4. **Station par placette : sylvostation ne l'écrit pas** (seulement les effectifs par type, GRECO C). Il faut lui faire écrire deux fichiers (point 2).
5. **Effectifs** : 4 698 placettes de C20 et 8 478 de GRECO C sont « retenues » (règle de sylvostation : relevé en saison, sans incident). Le croisement station × peuplement × stade **ne peut pas être compté aujourd'hui** (point 3).
6. **HAB** : 8 300 placettes de C20 (79,1 %) ont un habitat, tous de 2013 et après ; 46 codes distincts dont 11 sur au moins 30 placettes ; un seul (`41.13J`) en porte 65 %.
7. **Contrat** : `biome.schema.json` refuse tout champ en plus (`additionalProperties: false`) ; l'ajout de `habitat` et `effectif` demande une version du schéma (point 6).

## 1. Ce que fournit l'export IFN

Colonnes : sens cité de `metadonnees.csv` (n° de ligne de la définition) ; campagnes où le champ est renseigné (premières et dernières campagnes avec au moins une valeur) ; placettes (`IDP` distincts, toutes visites) de C20 et de GRECO C où il est renseigné.

### 1.1 Strate arborée

| Champ (table) | Sens (`metadonnees.csv`) | Campagnes | C20 | GRECO C |
|---|---|---|---|---|
| `ESPAR` (ARBRE) | « Code identifiant de l'espèce arborée » (l. 65 ; modalités `ESPAR1`, l. 4491 et suivantes) | 2005-2025 | 10 154 | 20 237 |
| `VEGET` (ARBRE) | état de végétation 1re visite (l. 175) | 2005-2025 | 10 150 | 20 220 |
| `C13` (ARBRE) | circonférence à 1,30 m, en **m** (l. 35, unité l. 208) | 2005-2025 | 10 154 | 20 236 |
| `HTOT` (ARBRE) | hauteur totale en m (l. 78) | 2005-2025 | 10 147 | 20 223 |
| `W` (ARBRE) | « Rapport de la surface d'extension de deuxième phase du point à la surface de la placette de mesure de l'arbre » (l. 180) | 2005-2025 | 10 093 | 20 050 |
| `V` (ARBRE) | volume tige en m3 (l. 174) | 2005-2025 | 10 093 | 20 047 |
| `AGE13` (ARBRE) | âge à 1,30 m, carotte ou verticilles (l. 26) | 2006-2025 | 9 281 | 18 404 |
| `ESPAR_C`, `TCA`, `TCL`, `STRATE` (COUVERT) | couvert absolu et libre par espèce et par strate recensable (R) ou non (NR) (l. 67, 155, 157, 153) | 2006-2025 | 9 806 | 19 477 |

Constats (C20, arbres **vivants** de 1re visite : `VEGET` = 0, ou `Z` = « vif accidenté », l. 6199 ; 116 335 arbres sur 10 089 placettes) :

- **Essence et circonférence** : présentes pour tous (0 sans `ESPAR`, 0 sans `C13`). 84 essences distinctes. Quatre en tête, par somme des poids : charme (11, 30 %), hêtre (09, 13 %), chêne sessile (03, 11 %), érable champêtre (21C, 6 %) (parts calculées sur les arbres dont `W` égale le poids du cercle, ci-dessous).
- **Tiges/ha, deux voies.** (a) *Poids du cercle*, par classe de circonférence (IMOT 2025, `ifn-placettes.md` §1 : 6 m, 9 m, 15 m ; 88,4, 39,3 et 14,1 tiges/ha par tige). (b) *`W` de l'export*. Sur les 116 335 arbres, `W` est égal au poids du cercle (à 1 % près) pour **103 641 (89,1 %)** ; différent pour **12 582 (10,8 %)** (presque tous au-dessus : facteur 2 pour 1 422 arbres, 3 pour 311, mais aussi 1,17 et 1,33 pour 877) ; vide pour 112. Les documents lus n'expliquent pas ces facteurs (la notice `IGN_DB_doc_arbre.pdf` ne les donne pas) ; `ifn-dynamique.md` §11 a déjà relevé l'écart au niveau national (246 366 arbres). Au niveau du relevé : sur 10 089 relevés avec arbre vivant, **8 050 ont tous leurs arbres à `W` = poids du cercle**, 2 039 en ont au moins un qui s'en écarte. *Aucune des deux voies n'est choisie ici* : à décider (question 3).
- **Hauteur `HTOT`** : mesurée sur tous les arbres en 2005, puis de moins en moins (78 % des arbres vivants en 2009, 44 % en 2014, 53 % en 2024) : 39 724 arbres vivants de C20 n'ont pas de hauteur. Placettes avec au moins 3 arbres mesurés : 9 457 (1re visite), au moins 5 : 7 850.
- **2e visite** : 76 171 lignes d'arbre en C20 ; `ESPAR` renseigné sur 3 261 seulement (la 2e visite ne répète pas l'essence ; cf. `ifn-dynamique.md` §11). La composition se lit donc **sur la 1re visite**.
- **Couvert (COUVERT)** : `STRATE` = R (recensable, placette de 25 m) 2006-2025 ; `NR` (non recensable, placette de 15 m) **seulement 2006-2014** (« à partir de 2015, la strate non recensable ne fait plus l'objet [...] du taux de couvert via TCL et TCA ; l'information est remplacée par `ABOND` de `FLORE` », `IGN_DB_doc_couvert.pdf` p. 2). C20 : 4 590 relevés avec NR, 9 705 avec R. `TCA` 0 signifie « présent à moins de 5 % ». `P1525` (2006-2015) puis `P7ARES` (2016-2025) : présence sur la couronne ou sur 15 m. Les codes `ESPAR_C` incluent des ligneux non recensables (jeunes arbres et arbustes de la liste ESPAR : noisetier 31, cornouiller mâle 39...). `espar-cdref13.csv` n'a pas les codes 02, 03, 04, 05, 09 (chênes, hêtre) ni 29AF ; leurs noms scientifiques sont dans `ESPAR1` de `metadonnees.csv` (l. 4491 et suivantes).

### 1.2 Strates arbustive et herbacée

| Champ (table) | Sens (`metadonnees.csv`) | Campagnes | C20 | GRECO C |
|---|---|---|---|---|
| `CD_REF` (FLORE) | taxon de référence TAXREF v13 (l. 40) | 2005-2025 | 10 445 | 20 725 |
| `ABOND` (FLORE) | « Indicateur d'abondance-dominance [...] taux de surface couverte par une espèce végétale sur la placette de relevé floristique de 15 m de rayon (700 m²) » (l. 20) | 2005-2025 | 10 445 | 20 725 |
| `LIGN1` (ECOLOGIE) | couvert des ligneux bas (< 2 m), en dixièmes, 700 m² (l. 91) | 2005-2025 | 10 446 | 20 722 |
| `LIGN2` (ECOLOGIE) | couvert des ligneux hauts (> 2 m), en dixièmes (l. 92) | 2005-2025 | 10 446 | 20 722 |
| `HERB` (ECOLOGIE) | couvert des herbacées **et muscinales**, en dixièmes (l. 76) | 2005-2025 | 10 447 | 20 728 |
| `MOUSSE` (ECOLOGIE) | couvert des bryophytes, en dixièmes (l. 97) | 2010-2025 | 7 860 | 15 636 |

- **Échelle d'`ABOND`** (l. 428-432) : 1 = recouvrement < 5 % et présence faible ; 2 = < 25 % et présence nette ; 3 = 25-50 % ; 4 = 50-75 % ; 5 = ≥ 75 %. En C20 : 127 677 lignes à 1, 116 425 à 2, 19 135 à 3, 5 878 à 4, 2 623 à 5. Classes, pas des pourcentages : le passage à un couvert (un choix de valeur par classe) n'est pas dans l'export.
- **Pas de strate dans `FLORE`.** Une ligne = (relevé, taxon, abondance). Pour séparer arbustes et herbacées il faut **une source du port de chaque espèce**, qui n'est ni dans l'export ni dans TAXREF (colonnes lues dans l'en-tête de TAXREF v18 du cache de sylvostation : aucune forme biologique) ni dans le tableau de Tichý et al. 2023 du cache (colonnes `L`, `T`, `M`, `R`, `N`, `S` : valeurs d'Ellenberg, pas de port). Source à désigner par Pascal (question 4) ; sans elle, on ne distingue que : (i) les taxons de la liste ESPAR (91 des 1 097 taxons de C20, 74 845 des 271 738 lignes), arbres et quelques arbustes ; (ii) le reste, non classé.
- **Flore en C20** : 1 097 taxons, 10 445 relevés, 26 taxons par relevé en médiane (de 1 à 83). 606 taxons sont présents dans au moins 5 relevés, 422 dans au moins 15. La flore n'est relevée qu'**en 1re visite** (10 439 relevés de 1re visite, 6 de 2e en C20 ; notice `IGN_DB_doc_flore.pdf`).
- **Couvert par strate sans composition** : `LIGN1`, `LIGN2`, `HERB` sont renseignés sur 10 446-10 447 placettes de C20 (modalités 0 à 10, dixièmes). C'est la source directe du `couvert` des strates arbustive et herbacée du contrat (valeur de 0 à 1 par dixième), à l'exception de `HERB` qui **mêle herbacées et mousses** (l. 76).
- **Composition arbustive** : de 2006 à 2014, les ligneux non recensables ont leur couvert par espèce dans `COUVERT` (NR) ; **à partir de 2015, seul `ABOND` de `FLORE`** les porte, sans strate.

### 1.3 Sol et bois mort

| Champ (table) | Sens (`metadonnees.csv`) | Campagnes | C20 | GRECO C |
|---|---|---|---|---|
| `HUMUS` (ECOLOGIE) | type d'humus, classification de Jabiol (l. 79 ; unité `HUMUS` 2005-2021, `HUMUS22` 2022- : l. 273-274, modalités l. 5175-5217) | 2005-2025 | 10 447 | 20 728 |
| `TSOL` (ECOLOGIE) | type de sol, Duchaufour (l. 168) | 2005-2025 | 10 442 | 20 718 |
| `TEXT1`, `PROF1`, `ROCHE`, `PGLEY` | texture, profondeur, roche-mère, gley (l. 159, 135, 144, 128) | 2005-2025 | 7 129 ; 2 282 ; 10 447 ; 4 287 | 15 434 ; 8 010 ; 20 728 ; 8 710 |
| `ESPAR_BM`, `DBM`, `DECOMP`, `FREPLI` (BOIS_MORT) | essence, diamètre au point d'intersection du transect (l. 48), état de décomposition 1 à 5 (l. 53), facteur de repli (l. 70) | 2008-2025 | 6 646 | 13 300 |

- **Litière** : le contrat `biome` a `sol.litiere` (texte libre). `HUMUS` en donne une valeur codée par relevé : en C20, mésomull (40) 5 730 relevés, eumull (50) 1 301, mull carbonaté épais (45) 1 189, oligomull (31) 1 025, mull carbonaté (55) 565, dysmull (30) 177... Deux unités (2021- / 2022-) : mêmes codes pour les principaux, libellés ajoutés en 2022 (peyromoder 29, peyromull 49...).
- **Bois mort : transect de 12 m, azimut aléatoire, diamètre minimal de 3 cm** (notice `IGN_DB_doc_bois_mort.pdf`, p. 1). Une ligne par pièce intersectant le transect ; **aucune ligne pour un transect sans pièce, et aucun indicateur « transect levé »**. En C20, parmi les 8 839 placettes de 1re visite de 2008 et après, 6 645 ont au moins une pièce (75 %) ; la part varie de 68 % (2011, 2014) à 85 % (2023, 2024). Aucune ligne avant 2008.
- **Le volume par hectare est-il calculable sans rien deviner ? Non, pas tel quel.** (i) Le passage des diamètres d'intersection à un volume par hectare demande la formule d'échantillonnage par transect (type Van Wagner) : **elle n'est pas dans les notices lues** ; seuls la longueur du transect (12 m) et le doublement du poids dans le repli (`FREPLI` = 1 : 334 lignes sur 29 827 en C20) y sont. (ii) L'unité de `DBM` est contradictoire : la notice dit « en cm », `metadonnees.csv` (l. 230) dit « M » (mètre), les valeurs vont de 0,03 à 0,82 en C20 (médiane 0,04) : lues en mètres. (iii) Une placette sans pièce vaut 0 m³/ha **si** le transect a été fait : non établi par l'export. Le volume du bois mort **sur pied et des chablis** est à part, dans `ARBRE` (`VEGET` = 5, `C`, `A` ; `V` renseigné) : 8 546 arbres sur 3 374 placettes de C20 en 1re visite (dont 7 488 avec `V`).
- **Pour décider** (question 5) : citer la formule et la prendre comme règle écrite, ou ne reporter que des fréquences (présence, diamètre moyen, décomposition médiane) sans volume.

### 1.4 Stade du peuplement

Le stade de `biomes` est tiré de `h / h_pot` (`young`, `pole`, `mature`, `old` ; seuils provisoires 0,25 / 0,60 / 0,90 dans `biomes/stades/stage_breaks.yml`). `h_pot` vient de typopeuplement, **appris sur le relief fin** ; il ne peut pas être lu à la position d'une placette IFN floutée (règle des 700 m). Champs de l'IFN utilisables :

| Champ | Sens | Campagnes | C20 (placettes 1re visite) |
|---|---|---|---|
| `HTOT` des arbres vivants | hauteur par arbre ; à combiner en hauteur dominante | 2005-2025 | ≥ 3 mesures : 9 457 ; ≥ 5 : 7 850 |
| `AGE13` (ARBRE) | âge à 1,30 m de 1 ou 2 arbres par placette (jamais 3) | 2006-2025 | 9 280 placettes ; médiane 75 ans, maximum 941 (valeur aberrante à contrôler) |
| `CAM` (PLACETTE) | classe d'âge du sous-peuplement équienne (l. 38 ; 20 classes en 2005-2007, 7 classes dès 2008) | 2005-2025 | 322 seulement |
| `SFO` (PLACETTE) | structure forestière : 1 futaie régulière, 2 futaie irrégulière, 3 mélange futaie-taillis, 4 taillis, 0 pas de structure (l. 5818-5826) | 2005-2013 | 4 745 (1 : 2 597 ; 3 : 1 922 ; 4 : 144 ; 2 : 47 ; 0 : 35) |
| `SVER` (PLACETTE) | structure verticale, 25 m de rayon (l. 154 ; modalités l. 5836-5842) | 2014-2025 | 5 623 (5 « régulière haute avec sous-étage » : 3 209 ; 6 « sans sous-étage » : 1 395 ; 4 « irrégulière » : 708 ; 2 « futaie régulière basse » : 192 ; 3 : 115) |
| `TCAT10` (PLACETTE) | couvert total des arbres en dixièmes (l. 156) | 2017-2025 | 4 277 (dont 3 292 à 10/10) |

- **Compatibilité avec le stade de `biomes`.** Le même rapport `h / h_pot` n'est pas reproductible à la placette. Trois voies, à ne pas choisir ici : (a) hauteur dominante de la placette (de `HTOT`) rapportée à un plafond tiré **des placettes IFN de la même classe de station** (comme le percentile 95 provisoire de la spec §5, mais sur les relevés, pas sur le MNH) ; (b) âge (`AGE13`, `CAM`) converti par une courbe : demande une source ; (c) `SVER` / `SFO`, qui disent la structure, pas le stade. Les seuils 0,25 / 0,60 / 0,90 sont **provisoires, sans source** : tout stade IFN aurait la même fragilité.
- **Cohérence entre sources de hauteur** : `biomes` compare une hauteur de MNH (H0 du pixel de 25 m) à un plafond de relief ; l'IFN donne une hauteur d'arbre mesurée au sol. Ce sont deux mesures de nature différente, à rapprocher avant de partager des seuils.

### 1.5 Type de peuplement

- **`stand_map` ne contient pas de type de peuplement.** `data/couchey/stand_map.csv` est la table (valeur, nom) des 29 unités de gestion de nemeton (`ug_...`) ; `stands.parquet` porte leur essence. Le type de peuplement de `biomes` est aujourd'hui **une seule valeur provisoire** (`futaie_fictive`, `R/biomes.R`, `BIOMES_TYPOPEUPLEMENT`) parce qu'aucune entrée ne le fournit.
- **Ce que produit typopeuplement** (v2 sur Couchey, fiche de validation) : 12 codes = composition (`FEU`, `CON`, `MIX`, `NC`) × structure (`FO` forêt ouverte, `SANS` fermée sans sous-étage, `AVEC` fermée avec sous-étage), avec les seuils de la méthodologie IFN 2023 cités par la fiche : forêt ouverte à partir de 10 % de couvert, fermée 40 %, sous-étage 25 %, composition 75 %. Il écrit `types.tif` et `correspondance_types.csv`, que `prepare` ne lit pas encore.
- **Ce que l'IFN permet à la placette** : la structure par `SVER` (5 et 6 = avec ou sans sous-étage) de 2014 à 2025 (5 623 placettes de C20), ou `SFO` de 2005 à 2013 (4 745) ; le couvert total par `TCAT10` (2017-) ou par `COUVERT` (`TCA` par espèce, 2006-) ; la composition feuillu / conifère par `ESPAR` pondérée (`C13`, poids) ou par `TCA`. **Reconstituer les 12 codes de typopeuplement sur les placettes est donc faisable**, mais c'est un calcul de type (mission suivante) : il demande de fixer la grandeur sur laquelle porte le seuil de 75 % (surface terrière, couvert, tiges) ; la fiche de typopeuplement cite la page, pas la grandeur (non relu ici dans le document IFN).
- **Écart de nomenclature** : `SVER` et `SFO` décrivent le régime et la structure verticale ; ce n'est pas la nomenclature `FO / SANS / AVEC` de typopeuplement. Un rapprochement est une décision (question 2 des questions ci-dessous).

## 2. La clé de station par placette

**Sylvostation n'écrit ni la classe de station (`T?-H?-B?`) ni les gradients des placettes IFN.**

Ce que les sorties de C20 contiennent (S2) : `types.csv` (20 types ; colonnes `type`, `id`, `azonal`, `area_ha`, `part_surface`, `trophic`, `hydric`, `bioclim`, `n_placettes`), `effectifs_calibration.csv`, `fusions_types.csv`, `legende_types.csv`, `fertilite.csv`, `especes_indicatrices.csv`, `cle_terrain.csv`, `etat_de_preuve.csv`, `validation_stats.csv`, `gradients.tif`, `types.tif`. `types.gpkg` n'a que la couche `types` (polygones). **Aucun fichier ne donne un type par placette** ; seule la colonne `n_placettes` de `types.csv` compte les placettes par type.

Ce que le code sait faire (S3) : il calcule bien, en mémoire, la classe de chaque placette :

- `placettes_greco` (`_targets.R:806`) : `greco_plot_values()` donne `trophic` (prédiction hors sac du modèle), `hydric` (-Istress calculé sans relief fin) et `bioclim` (`R/typologie.R:189`) ;
- `thresholds` (`_targets.R:808`) : `greco_thresholds()` = quartiles de ces valeurs sur toutes les placettes de la GRECO, minimum 100 placettes (`R/typologie.R:89-117`) ;
- `plot_types_final` (`_targets.R:852`) : `data.frame(id_placette, type)`, avec les fusions de types rares rejouées (`apply_merges()`) ; `id_placette` = `CAMPAGNE_IDP` (`R/placettes.R:92`).

Mais `plot_types_final` **n'entre pas dans la liste `outputs`** (`_targets.R:974-984`). `seuils_types` (bornes par gradient, `thresholds_table()`) y est, donc le code actuel écrit `seuils_types.csv` : **l'archive de C20 déposée le 30/11/2026 n'en contient pas** (aucun fichier `seuil*`) ; à vérifier si la version qui l'a produite ne l'écrivait pas encore, ou si le fichier n'a pas été copié.

**Ce qu'il faudrait ajouter à sylvostation (sans y toucher) :**
1. `placettes_types.csv` : `id_placette` (`CAMPAGNE_IDP`), `trophic`, `hydric`, `bioclim`, les trois classes, `type` avant fusion et `type` final (`plot_types_final`), `retenu` (relevé en saison, sans incident) et `sylvostation_version`. À écrire pour **toute la GRECO**, pas seulement la SER (les valeurs de l'IFN viennent de la GRECO ; les seuils aussi).
2. `seuils_types.csv` dans l'archive (déjà prévu par le code).
3. Un cas à éclaircir (non vérifiable sans relancer) : `types.csv` compte 8 429 placettes (somme de `n_placettes`), alors que la prédiction trophique hors sac n'existe que pour 7 866 placettes (`effectifs_calibration.csv`, « apprentissage trophique ») ; 8 429 est l'effectif de l'apprentissage hydrique. La façon dont les 563 autres reçoivent un type n'est pas lisible dans les sorties : à demander au mainteneur de sylvostation.

Rappel de la règle de garde : la classe d'une placette vient de ses relevés (flore, climat de maille de 700 m, lithologie en disque de 700 m), jamais d'un raster fin ; c'est ce que fait sylvostation (`assert_no_fine_extract_on_ifn()`).

## 3. Les effectifs

### 3.1 Ce qu'on peut compter aujourd'hui

Relevés de 1re visite, avant filtre, puis « retenus » au sens de sylvostation (relevé `ECOLOGIE`, mois de `DATEECO` de 4 à 9, aucun incident récent : `NINCID` de 1 à 5 ou `INCID` ≥ 1 ; `R/placettes.R:141-182`). Mon compte retrouve celui de sylvostation à 3 près : 8 478 relevés retenus en GRECO C contre 8 481 dans `effectifs_calibration.csv` (les 7 relevés de 2e visite dans `ECOLOGIE` de C20 expliquent l'écart).

| Ensemble | C20 | GRECO C |
|---|---|---|
| Placettes de 1re visite | 10 482 | 21 033 |
| avec relevé `ECOLOGIE` | 10 440 | 20 706 |
| **retenues** (saison, sans incident) | **4 698** | **8 478** |
| retenues avec arbre vivant | 4 504 | 8 063 |
| retenues avec flore | 4 697 | 8 477 |
| retenues avec couvert recensable | 4 295 | 7 735 |
| retenues avec arbre, flore et couvert recensable | 4 194 | 7 533 |
| … et habitat `HAB` (placette, 1re visite seulement) | 2 340 | 4 219 |
| … et `SVER` (structure, 2014-) | 2 208 | 4 004 |
| retenues avec bois mort (≥ 1 pièce) | 2 832 | 5 185 |
| retenues avec ≥ 3 hauteurs mesurées | 4 227 | 7 538 |

Le filtre « en saison » écarte plus de la moitié des relevés (C20 : 10 440 → 4 698). Il vient de sylvostation (relevé floristique) et sert la flore ; pour la strate arborée et le sol seuls, le filtre n'est pas nécessaire (question 6).

**Stations, GRECO C seulement** (`types.csv`, somme 8 429 placettes, 20 types après fusions) : de 15 placettes (`T3-H2-B1`) à 2 416 (`T4-H3-B1`) ; 10 types ont au moins 100 placettes, 17 au moins 30, 20 au moins 15. Détail : `T1-H1-B1` 149 ; `T1-H1-B2` 311 ; `T1-H2-B1` 45 ; `T1-H2-B2` 50 ; `T1-H3-B1` 2 244 ; `T1-H3-B2` 1 120 ; `T2-H1-B1` 37 ; `T2-H1-B2` 53 ; `T2-H3-B1` 245 ; `T3-H1-B1` 16 ; `T3-H1-B2` 29 ; `T3-H2-B1` 15 ; `T3-H3-B1` 179 ; `T3-H3-B2` 48 ; `T4-H1-B1` 218 ; `T4-H1-B2` 247 ; `T4-H2-B1` 77 ; `T4-H2-B2` 47 ; `T4-H3-B1` 2 416 ; `T4-H3-B2` 883. Trois types sont sous 30 (`T3-H1-B1`, `T3-H1-B2`, `T3-H2-B1`).

### 3.2 Ce qu'on ne peut pas compter encore

- **Station × peuplement × stade** : impossible, faute de la classe par placette (point 2). Ni en C20 ni en GRECO C.
- **Ordre de grandeur** : 20 stations × 12 types de typopeuplement × 4 stades = 960 cases possibles ; 7 533 placettes retenues en GRECO C (4 194 en C20) font en moyenne 7,8 (4,4) placettes par case. La répartition réelle est très inégale (deux types de station portent à eux seuls 55 % des 8 429 placettes ; à l'IFN, la hêtraie-chênaie `41.13J` seule 65 % des habitats de C20), donc beaucoup de cases seraient sous tout seuil raisonnable.
- Sans la classe par placette, on ne peut pas non plus savoir de combien de cases du catalogue de Couchey on peut remplir (9 733 cellules sans type du rapport `biomes` : combinaisons hors catalogue).

### 3.3 Seuil minimal de placettes (proposition, non fixée)

C'est une question pour Pascal (question 1). Repères existants, tous **provisoires** :
- sylvostation fusionne un type qui compte moins de 15 placettes ou moins de 1 % de la surface (`merge_rare`, `R/typologie.R:321`, `n_min` = 15) ;
- `greco_thresholds()` exige 100 placettes par gradient ; `essence_min_placettes` = 15 ; `ru_min_placettes` = 5 (`R/config.R`).
La proposition de l'IA : **15 placettes par type (station × peuplement × stade)** pour afficher le type sans mise en garde, **30** pour le marquer « solide », en dessous : repli sur le niveau supérieur (même station et même peuplement, tous stades confondus ; puis même station) et **dit dans le rapport**, jamais comblé par une valeur inventée. Les valeurs 15 et 30 n'ont pas de source : elles reprennent 15 de sylvostation ; 30 est un ordre de grandeur courant, à confirmer.

## 4. Les codes d'habitat

- **Structure.** `HAB` est un texte : code CORINE Biotopes à nombre décimal (41.13, 41.111…) suivi d'un suffixe de 1 ou 2 lettres propre à l'IFN. Sur les 60 633 lignes de France, 56 222 ont un seul suffixe (`41.13J`), 1 347 deux lettres (`41.13PC`), 3 012 aucun (`41.16`), 52 un autre format (`44.A1`, `41.F11`, `41.F12`). En C20 : 8 556 lignes à une lettre, 133 sans lettre, 61 à deux lettres, 0 autre. Tous les codes rencontrés ont un libellé dans `metadonnees.csv` (169 codes `HAB`, l. 4995-5163).
- **Libellés** : `metadonnees.csv`, l. 4995 et suivantes, au format « code - libellé abrégé (libellé abrégé) ; libellé long » (par exemple l. 5011 : `41.13J` « HÊT.-CHÊN. NEUTRO. MÉDIOEUROP. À ASPÉRULE ODORANTE »).
- **Disponibilité.** L'unité `HAB` est déclarée « 2011 - » (l. 268) ; dans les faits, les placettes avec habitat commencent en **2011 en GRECO B seulement** (49 lignes en 2011, 660 en 2012), puis **2013 pour A, B, C et D** (3 480 lignes), et la notice dit que seules sont publiées les GRECO dont la clé de détermination l'est : A, B, C, D, E, H (`IGN_DB_doc_habitat.pdf` p. 1). **C20 : première donnée en 2013.**
- **Placettes avec habitat** (placettes `IDP` distinctes, toutes visites) : **C20 8 300 sur 10 487 (79,1 %)** ; GRECO C 16 212 sur 21 044 (77,0 %). Parmi les placettes de 1re visite de C20 levées en 2013 ou après (6 198), 5 797 ont un habitat (93,5 %) ; celles levées avant 2013 (4 284 en 1re visite de 2005 à 2012) n'en ont un que si elles ont été revues à partir de 2013 (2 591 lignes d'habitat de 2e visite en C20).
- **Plusieurs habitats par placette.** `HAB` est « présent au centre de la placette » (20 ares, rayon de 25 m) ; un ou deux autres peuvent suivre (notice p. 1). Le fichier ne dit pas lequel est le central : la distinction passe par `OBSHAB` (l. 5312-5317 : 1 linéaire sur 7 ares, 2 linéaire sur 20 ares, 3 ponctuel, **4 homogène sur 20 ares, 5 homogène sur 7 ares**, 6 hétérogène). En C20 : 7 871 placettes à un seul habitat, 408 à deux, 21 à trois ; **8 049 placettes ont exactement un habitat d'`OBSHAB` 4 ou 5**, aucune n'en a deux ; 183 des 429 placettes à plusieurs habitats en ont un homogène. La notice dit qu'un habitat « homogène sur 7 ares » permet de rattacher le relevé floristique et les mesures de l'arbre à l'habitat : c'est la règle de rattachement à garder.
- **Doute `QUALHAB`** (l. 5561-5570) : 1 « aucun doute » (6 876 lignes de C20), 2 flore insuffisante (872), 3 flore hétérogène (123), 4 écologie discordante (31), 5 étage douteux (46), 6 zone climatique douteuse (84), 7 milieu complexe ou perturbé (368), F « aucun doute - flore » (8), H doute hêtre (157), X autre doute (154), vide (31). 1 866 lignes de C20 sur 8 750 portent un doute (hors 1 et F).
- **Effectifs en C20** (habitat homogène unique, `OBSHAB` 4 ou 5 : 8 049 placettes) : 46 codes ; **11 codes ont au moins 30 placettes**, 14 au moins 15, 20 au moins 10. En tête : `41.13J` 5 228 (65 %), `41.16E` 911, `41.13B` 713, `41.27D` 443, `41.71B` 166, `41.24B` 164, `41.24D` 50, `41.24G` 46, `41.22A` 45, `41.27S` 39, `41.111` 38. Les 11 codes ≥ 30 couvrent 7 843 des 8 049 placettes. En GRECO C : 75 codes ; 27 ≥ 30, 37 ≥ 15 ; 15 489 placettes homogènes uniques.
- **Le suffixe de lettre correspond-il à un code CORINE parent publié ? Pas établi ici.** Sur les 169 codes `HAB` de `metadonnees.csv`, 149 portent une lettre ; pour 32 d'entre eux seulement le code sans la lettre (par exemple `41.13` pour `41.13J`) figure lui-même dans la liste de l'IFN. Pour tous les autres, le code parent n'apparaît dans aucun fichier de l'export. En C20 : 41 codes à lettre sur 53, dont 12 ont leur parent dans la liste de l'IFN. Que ce parent soit un code CORINE Biotopes publié ne peut se vérifier qu'avec la liste CORINE ou HabRef, **non disponibles ici** (aucun fichier HabRef, EUNIS ou CORINE sur la machine) ; la lettre ne doit donc **pas** être supprimée par programme pour obtenir un code CORINE.
- **Piste pour établir le code CORINE publié** : la notice `IGN_DB_doc_habitat.pdf` (p. 1) dit que des résultats « à un niveau d'habitats regroupé (nomenclature Corine Biotopes, [...]) sont téléchargeables et visualisables pour toutes les GRECO » sur `inventIF.ign.fr/habitats/`. L'IGN publierait donc lui-même le passage de ses codes à lettre vers CORINE. Non consulté (pas d'accès web) ; à vérifier avant toute règle de rattachement.


## 5. Le rattachement à EUNIS : écarté

Le 30/11/2026, Pascal a écarté le rattachement à EUNIS : « dans ce cas on conserve que le code CORINE ». HabRef n'est donc pas à télécharger ; le point 4 devient le cœur du nom des types.

## 6. Le contrat proposé

Contrat actuel (S5) : `contracts/json/biome.schema.json` (version 0.1), un fichier `biomes/*.yml` par biome ; propriétés de premier niveau permises : `id`, `provisoire`, `condition` (`station`, `typopeuplement`, `stade`), `strates` (`arboree`, `arbustive`, `herbacee`, `sol`), `sources`. **`additionalProperties: false` partout** : un champ en plus est refusé tant que le schéma n'est pas modifié.

**Champs à ajouter (proposition, schéma non modifié ici) :**

```yaml
# biomes/<id>.yml : en plus des clés actuelles
habitat:                      # nouveau, optionnel au premier niveau (code HAB / CORINE seulement)
  hab_ifn:                    # codes HAB de l'IFN des placettes du type, du plus fréquent au moins fréquent
    - {code: "<HAB>", placettes: <entier>}      # code HAB brut de l'IFN, lettre comprise
  libelle_ifn: "<texte>"      # libellé du code le plus fréquent (metadonnees.csv, ligne citée dans sources)
effectif:                     # nouveau, optionnel au premier niveau
  placettes: <entier>         # placettes IFN de la GRECO ayant servi aux valeurs du type
  placettes_ser: <entier>     # dont placettes de la SER
  seuil_placettes: <entier>   # seuil retenu par Pascal (question 1)
  niveau: station_peuplement_stade | station_peuplement | station   # niveau de repli éventuel
sources:                      # existant : citer les fichiers IFN et la version de sylvostation
```

Place dans le contrat :
- `habitat` et `effectif` au premier niveau de `biome.schema.json` (à côté de `strates`), hors de `condition` : l'habitat **nomme** le type, il ne le définit pas (la clé reste station × peuplement × stade, `R/biomes.R` n'y change rien) ;
- `condition.station` reste le nom de `station_type.csv` (par exemple `T1-H3-B1`) ; `condition.typopeuplement` prendrait les 12 codes de typopeuplement si la question 2 est tranchée ainsi ;
- `strates.arboree.composition` accepte déjà les codes `ESPAR` (motif `^[0-9]{2}[A-Z0-9]{0,3}$`, qui admet `20G`, `12V`, `23AB`, `49AM`) ; `tiges_ha` aussi ;
- **`arbustive.composition` et `herbacee.composition` exigent des clés `^[a-z][a-z0-9_]*$`** : un `CD_REF` numérique (79734) est refusé. Il faut une convention (par exemple `cdref_79734`) ou le nom scientifique en minuscules avec soulignés : à décider ; le schéma n'a pas à changer pour cela ;
- `sol.litiere` (texte) : le libellé d'humus (par exemple « mésomull ») ; `sol.bois_mort_m3_ha` : sous réserve de la question 5 ;
- l'énumération `stage` (contracts/json/enums/stage.json) et `stage_breaks.yml` sont inchangés ;
- le schéma passe de la version 0.1 à 0.2 (`x-schema-version`), avec les tests de `contracts/tests/` à compléter (motif du code `HAB` : `^[0-9]{2}\.[0-9]+[A-Za-z]{0,2}$`, hors `44.A1` et `41.F11`/`41.F12` à prévoir), et la liste `catalog.yml` (entrée `biomes.biome`, `schema: json/biome.schema.json`) inchangée.

## 7. Questions à poser à Pascal (une par une)

1. **Seuil de placettes** : 15 par type pour l'afficher, 30 pour le marquer solide, repli dit en dessous ? (point 3.3)
2. **Type de peuplement** : reconstituer sur les placettes IFN les 12 codes de typopeuplement (`FEU/CON/MIX/NC` × `FO/SANS/AVEC`), avec ses seuils, pour que le nom du type de peuplement soit le même côté carte et côté placettes ? (point 1.5)
3. **Poids des arbres** : tiges/ha par le poids du cercle (IMOT) ou par le `W` de l'export, qui diffère sur 10,8 % des arbres vivants de C20 ? (point 1.1)
4. **Port des espèces de la flore** : quelle source pour séparer arbustes et herbacées (aucune dans l'export, TAXREF ou Tichý) ? (point 1.2)
5. **Bois mort** : citer la formule d'échantillonnage par transect et en tirer un volume, ou ne garder que des fréquences, sachant que « pas de ligne » ne dit pas « transect fait » ? (point 1.3)
6. **Filtre « en saison »** (mois 4 à 9) : le garder pour les placettes de toutes les strates, ou seulement pour la flore (il retire plus de la moitié des relevés) ? (point 3.1)

Question de la mission : le **seuil de placettes** est la question 1. Le téléchargement d'HabRef n'est plus à poser (EUNIS écarté).

## 8. Ce qui n'est pas fait, et les limites

- **Aucun type n'est calculé** ; les comptes de 3.1 sont des comptes de lignes et de relevés, pas des classes.
- **Non lu** : la documentation de l'IFN 2023 citée par typopeuplement (pages 10, 28, 32) ; `IGN_DB_doc_arbre.pdf` n'a pas été relue en entier pour `W`.
- **Non vérifié** : la liste CORINE Biotopes publiée (aucun fichier, pas d'accès web).
- **Ecarts relevés, non traités** : (i) unité de `DBM` (notice « cm » contre métadonnées « m ») ; (ii) un âge `AGE13` de 941 ans ; (iii) 12 582 `W` hors poids du cercle (C20) ; (iv) `espar-cdref13.csv` sans les codes de chêne et de hêtre ; (v) archive C20 de sylvostation sans `seuils_types.csv` ; (vi) 8 429 placettes typées contre 7 866 prédictions trophiques ; (vii) `HAB` déclaré depuis 2011 mais présent en C20 depuis 2013.
- **Comptage** : fait sur l'export du 2026-10-07 ; les scripts (R, `data.table`) ne sont pas versionnés ; leur définition est celle des « conventions » ci-dessus (jointure `CAMPAGNE` + `IDP`, `SER` = C20, `GRECO` = C).
