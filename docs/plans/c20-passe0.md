# Passe 0 de la mission 228 : mesures sur C20 avant toute fabrication

> Rédigé le 12/12/2026 par `dev` (mission 228). Plan de référence : `docs/plans/c20-donnees-d-entree.md` (PR #48), §8 et §9.
> **Aucun code de production, aucune donnée de C20 produite.** Trois dalles MNH téléchargées (autorisation de Pascal, décision 3 du §9),
> rangées hors dépôt dans `/media/pascal/data1/sylvigenese-c20/passe0/` (point de montage vérifié avant d'écrire).
> Étiquettes : **(M)** mesuré ici ; **(C)** calculé à partir d'une mesure ; **(E)** estimé, non mesuré.

## 0. En bref

1. **Le rectangle de C20 compte 326,4 M de cellules à 20 m (M), soit 4,39 fois la SER (74,3 M).** Le plan attendait 2 à 3 fois. Contre le
   plafond de 24 Go de `c20-config.yml`, l'estimation du moteur sort à **25,5 Go (C)** avec `tiling_cells: 2048` (25,0 Go chez le relecteur) : au-dessus du plafond de 5 à 6 %.
   **Mais cette estimation, et la garde qui l'applique, ne voient pas le principal** : `Moteur::preparer` calcule les spectres des noyaux sur la **grille entière** et les garde,
   soit **≈ 21 Go résidents pour 8 essences candidates** (+ 5,3 à 7,9 Go passagers), avant la garde. **En l'état du moteur, aucune valeur de `tiling_cells` ne tient C20 sur 31 Go**
   (≈ 43 à 47 Go réels, §1). Le correctif est une passe à part du moteur. Décision 5 : **retour à Pascal avec ces chiffres** (question dans le message de rendu).
2. **Couverture LiDAR HD : 32 100 dalles sur 32 110 attendues (M)**, 10 manquantes (0,03 %), dont un bloc de 6 dalles contiguës ; elles seront « sans donnée » (décision 7).
3. **La date de levé est publiée par dalle** par l'IGN (service WFS public, jeu `IGNF_LIDAR-HD_METADONNEE:metadata`) : `chm_date.tif` n'a donc
   **pas** besoin des nuages de points. Le GeoTIFF du MNH ne porte aucune date.
4. **Le téléchargement est plus lourd que prévu** : 16 Mo par dalle (non compressée) au lieu de 5 à 15 Mo, et **4,7 s par dalle** en série, soit
   **514 Go et environ 42 h** pour 32 100 dalles (C, en série, sans essai de parallélisme). Le plan donnait 150 à 450 Go.

## 1. Contour et rectangle (passe 0, point 1)

Source : `ser_l93.zip` du cache de sylvostation, lu en lecture seule (rien écrit dans sylvostation), entité `codeser = 'C20'`, **8 polygones**,
EPSG:2154. Licence du contour : **non vérifiée** (reste une hypothèse du plan, voir §5).

| Mesure | Valeur | |
|---|---|---|
| Surface de l'union des 8 polygones | 29 717,6 km² | M (le référentiel `surfaces-ser.md` dit 29 980 km² : écart de 0,9 %, non expliqué ; le contour est de 2011) |
| Emprise du contour | x 696 231,1 à 984 997,2 ; y 6 525 301,8 à 6 977 348,7 | M |
| Rectangle sur la grille de 20 m (arrondi vers l'extérieur) | x 696 220 à 985 000 ; y 6 525 300 à 6 977 360 | M |
| Colonnes × lignes | 14 439 × 22 603 | M |
| **Cellules du rectangle** | **326 364 717** (130 546 km²) | M |
| **Cellules de la SER** (centre de la cellule dans le polygone) | **74 293 971** | M (le plan : 74,95 M, d'après la surface du référentiel) |
| Rectangle ÷ SER | **4,39** | C (plan : 2 à 3, E) |

Les 8 polygones sont dispersés (la SER est un arc très étiré) : 77 % du rectangle est hors SER.

### Mémoire contre le plafond de 24 Go

**A. Ce que la garde compte.** Méthode : la formule du moteur, `memoire::estimer_ser_annees_par_dalles` (`simulate/src/memoire.rs:261`), recalculée à la main (binaire non lancé).
Entrées : 326 364 717 cellules ; forêt **28,6 M** (chiffre du plan, non mesuré) ; S = 8 essences, K = 6 ; **8 essences candidates** ; Σ A = 24 (supposé, effet ± 0,1 Go) ;
bande de 4 cellules (`kernel_truncation_cells`) ; fenêtre = (côté + 8)² cellules. Le plafond est en **1 Go = 10⁹ octets** (`entrees.rs:1308`).
Le total est `(fenêtre + 33 o × cellules de la grille) × 2` : les valeurs FFT et spectrales de la fenêtre sont bornées à 4 et 2 fois ses cellules (`memoire.rs:274-275`).

| `tiling_cells` | Fenêtre (cellules) | Fenêtre (Go) | Couches de la grille (33 o × 326 M) | Total ×2, ma recomposition | Total ×2, relecteur |
|---|---|---|---|---|---|
| **2048** (`c20-config.yml`) | 4 227 136 | 1,96 | 10,77 Go | **25,5 Go** | 25,0 Go |
| 1 024 | 1 065 024 | 0,93 | 10,77 Go | 23,4 Go | 22,4 Go |
| 512 | 270 400 | 0,26 | 10,77 Go | 22,1 Go | 21,8 Go |

L'écart de 0,5 à 1 Go entre ma recomposition et celle du relecteur n'est **pas élucidé** (part de forêt de la fenêtre ou forme des fenêtres, probablement) ; les fenêtres du tableau sont celles de
ma recomposition. La conclusion ne change pas. Les 33 octets par cellule de la grille entière, doublés par la marge, font **21,5 Go à eux seuls** ; la marge ×2 est calée sur deux mesures
seulement (rapports 1,23 et 1,55, `memoire.rs:248`).

**Dépendance au nombre d'essences candidates** : chaque candidate ajoute `16 × (2 × cellules de la fenêtre)` octets, ×2 de marge : **≈ 0,27 Go à 2048** (0,07 à 1 024, 0,02 à 512). Avec 4 candidates : 24,4 Go à 2048.

**B. Ce que la garde ne compte pas (majeur).** `Moteur::preparer` (`simulate/src/ser.rs:406`) appelle `Regeneration::preparer` (`simulate/src/pas.rs:1366-1387`), qui construit un
`PlanDispersion` sur la **grille entière** et calcule, pour chaque essence candidate, le spectre de son noyau (`plan.spectre(&noyau)`, `pas.rs:1385`). Puis `par_dalles(cote)` (`pas.rs:1404`)
ne fait que **poser le découpage** : les spectres de la grille entière restent dans la structure toute la durée du calcul, alors que le mode par dalles n'en sert pas (chaque fenêtre refait
les siens : `Moteur::preparer(&f.entrees, &f.donnees)`, `ser.rs:1823-1832`). La garde, elle, ne vient qu'après (`ser.rs:1451-1460`) et ne compte que les valeurs bornées à la fenêtre.

Chiffres (vérifiés par moi, `dispersion.rs:340-354,399-439`) : FFT = `taille_rapide(14 439 + 8)` × `taille_rapide(22 603 + 8)` = **14 580 × 22 680** ; un spectre = (14 580 / 2 + 1) × 22 680 × 16 o = **2,646 Go** ;
**8 candidates : 21,2 Go résidents**. Passager pendant une convolution : 2 tableaux complexes = **5,3 Go** (7,9 Go si le tableau réel de 2,65 Go est compté, `octets_de_travail`, `dispersion.rs:430`).
Total réel probable, résidents seulement : 25,5 + 21,2 = **46,6 Go à 2048, 44,6 Go à 1 024, 43,2 Go à 512**, contre 31 Go de RAM. Calcul de ma part, **non mesuré** (le binaire n'a pas tourné sur C20).
**Conséquence : en l'état, aucune valeur de `tiling_cells` ne tient C20, et le chiffre de 22,4 Go est un minimum que la garde affiche à tort.** Je retire donc la recommandation « 512 seul » de la première version.

**C. Coût d'un plus petit côté de dalle** (rectangle 14 439 × 22 603, bande de 4) :

| `tiling_cells` | Dalles | Surcoût de bordure ((côté + 8)² / côté² − 1) | Préparations de fenêtre sur 100 ans (2 passes par année) |
|---|---|---|---|
| 2048 | 96 | 0,8 % | ≈ 19 200 |
| 1 024 | 345 | 1,6 % | ≈ 69 000 |
| 512 | 1 305 | 3,1 % | ≈ 261 000 |

Chaque préparation de fenêtre refait les spectres de ses candidates et relit les dalles voisines : petit côté = moins de mémoire, plus de temps. Il n'est pas mesuré à cette échelle.

**D. Recommandation (pour décision de Pascal ; je ne tranche pas).**
1. **Corriger d'abord le moteur** : ne pas calculer (ou ne pas garder) les spectres de la grille entière quand `tuiles_cote` est donné, ou à défaut les compter dans la garde. Passe à part, hors de cette PR.
2. **Ensuite garder le rectangle entier avec `tiling_cells: 1024`** (22,4 à 23,4 Go selon la recomposition, sous le plafond de 24 Go) et **mesurer le pic réel en passe 6** : 2,5 % de marge seulement, la marge ×2 étant elle-même peu étayée.
3. Autres options si la marge ne tient pas : relever le plafond (RAM 31 Go) ou découper la grille (décision de sens, plus lourde).

## 2. Couverture LiDAR HD de C20 (point 2)

Source : service WFS public de l'IGN (`https://data.geopf.fr/wfs/ows`, jeu `IGNF_LIDAR-HD_METADONNEE:metadata`, **lecture de l'index seulement**, sans géométrie), consulté le **12/12/2026**.
118 254 fiches dans le rectangle (528 951 pour la France), une par dalle de 1 km, clé `coordonnees_nw`, **aucun doublon**.

| Grandeur | Valeur |
|---|---|
| Dalles de 1 km touchant la SER (cellules de 1 km touchées, `ALL_TOUCHED`) | **32 110** (le plan : 29 980, surface ÷ 1 km² : les dalles de bord comptent) |
| Dalles couvertes (fiche présente) | **32 100** |
| **Manquantes** | **10** : (918, 6836), (917, 6835), (841, 6723), (840, 6721), (736–738, 6683), (736–738, 6682) en km, NW (les six dernières sont contiguës) |
| Blocs de levé (`code_mission`) | **39** |
| Dates de début de levé | du 14/04/2021 au 06/03/2026 ; par année : 2021 : 661 ; 2022 : 5 408 ; 2023 : 7 215 ; 2024 : 7 012 ; 2025 : 11 780 ; 2026 : 24 dalles |
| Fiches sans date | 0 |

Les plus gros blocs : 24LHDOD (2 392 dalles, levé 11/2024 à 04/2025), 24LHDNG (2 314), 24LHDNH (2 188), 23LHDOF (2 106), 23LHDOG (2 101), 21LHDOE (1 725).
**Où est la date.** Chaque fiche porte `date_debut_acquisition` et `date_fin_acquisition` (jour près), `code_mission` (le bloc), `date_edition` (publication) et `capteur`. Elle est
**par dalle**, donc `chm_date.tif` se fabrique à 1 km sans lire un seul point. Le GeoTIFF du MNH, lui, ne porte aucune date (métadonnées : seulement `AREA_OR_POINT=Area`).
Le levé le plus récent de C20 est celui du **06/03/2026** (bloc 26LHDOI2, 24 dalles) : c'est lui qui fixerait `t0` selon la règle de `c20-config.yml` (« année du vol le plus récent »), **donc 2026 pour 24 dalles
seulement alors que la masse des dalles est de 2025 et avant** : un point de sens à signaler à Pascal (non tranché ici, mention seule).
Les levés s'étalent sur cinq ans : la SER n'est pas un instantané.

## 3. Trois dalles MNH réelles (point 3)

Le MNH n'est pas servi comme fichier mais par **GetMap WMS-R** (`https://data.geopf.fr/wms-r`, couche `IGNF_LIDAR-HD_MNH_ELEVATION.ELEVATIONGRIDCOVERAGE.LAMB93`) : l'URL
de chaque fiche (`url_mnh`) donne l'emprise exacte d'une dalle. J'ai reconstruit l'URL de la même façon (emprise de la fiche, 2000 × 2000) pour trois dalles, prises au milieu de la liste de trois blocs de trois années.

| Dalle (NW, km) | Bloc | Levé | Taille | Durée | Occupation du sol (p95 des cellules, part > 5 m) |
|---|---|---|---|---|---|
| 0862-6951 | 24LHDOD | 30/11/2024 au 09/03/2025 | 16 000 513 o | 4,72 s | p95 12,0 m ; 9,9 % (peu boisée) |
| 0864-6813 | 23LHDOF | 09/02/2023 | 16 000 513 o | 4,75 s | p95 24,1 m ; 84,8 % (forêt) |
| 0868-6871 | 21LHDOE | 19/03/2022 | 16 000 513 o | 4,65 s | p95 0,0 m ; 2,3 % (ouvert) |

| Propriété | Mesure |
|---|---|
| Taille du fichier | **16,0 Mo**, GeoTIFF **non compressé**, bandes d'une ligne (`Block=2000x1`) : le plan disait 5 à 15 Mo (E) |
| Résolution / taille | 0,5 m, 2000 × 2000 pixels |
| Type | Float32 ; sans-donnée −9999 (aucun pixel sans donnée dans les trois dalles) ; valeurs de −0,51 à 36,5 m |
| Système | EPSG:2154 |
| Origine | x = 861 999,75 ; y = 6 951 000,25 (idem aux autres dalles : **x ≡ 999,75 et y ≡ 0,25 modulo 1 000 m**) |
| **Alignement sur la grille de 20 m** | **décalé de 0,25 m (un demi-pixel) en x et en y** : l'origine n'est pas un multiple de 20 m (reste 19,75 m en x, 0,25 m en y). Une dalle recouvre 50 × 50 cellules de 20 m exactement, mais **chaque cellule de 20 m est à cheval sur 41 × 41 pixels** (40 entiers + deux demi-pixels de bord). C'est le demi-pixel dont parle le plan ; `aggregate_h0` doit le traiter, et la mutation de la passe 1 le détectera. |
| Date de levé lisible | **non dans le fichier** ; oui dans la fiche WFS (§2) |
| Débit | ≈ 3,4 Mo/s, une requête à la fois |
| Nom de fichier | l'index WFS annonce `LHD_FXX_<X>_<Y>_MNH_O_0M50_LAMB93_IGN69.tif` (paramètre `FILENAME` de `url_mnh`, nom que j'ai gardé). Le relecteur cite `_MNH_0M50_` (sans `O`) : je n'ai pas essayé le téléchargement direct par fichier (seule autorisation : trois GetMap), donc **la différence n'est pas vérifiée** ; à regarder en passe 1. |

Les trois dalles restent sur `data1` (hors dépôt, aucune copie dans le dépôt).
**Licence** : Licence Ouverte 2.0 (Etalab), annoncée par la page `https://geoservices.ign.fr/lidarhd` et par la fiche data.gouv.fr du jeu, consultées le **12/12/2026** (contrôle par recherche de la mention dans les pages ; pas de texte juridique relu).

## 4. Écarts aux estimations du plan et estimation révisée

| Grandeur | Plan (E) | Passe 0 | Effet |
|---|---|---|---|
| Cellules de la SER | 74,95 M | **74,29 M** (M) | négligeable |
| Cellules du rectangle | 150 à 225 M | **326,4 M** (M) | **mémoire gardée 25,5 Go (au-dessus du plafond), réelle ≈ 43 à 47 Go avec les spectres de la grille entière (§1 B)** |
| Mémoire par cellule de la grille | 33 à 125 o (E) | **33 o** (couches, formule) **+ 65 o** (spectres de 8 candidates : 21,2 Go ÷ 326 M) **= 98 o** (C) | la plage du plan tombait juste, mais pas pour la raison dite : les 125 o ne sont pas dans la garde par dalles, les 65 o de spectres y sont absents |
| Dalles de 1 km | 29 980 | **32 110** attendues, **32 100** couvertes | + 7 % |
| MNH par dalle | 5 à 15 Mo | **16 Mo** non compressé (M) | hors fourchette |
| Volume téléchargé | 150 à 450 Go | **514 Go** (C) | hors fourchette (+ 14 %) |
| Durée du téléchargement | 1,5 h à plusieurs jours | **≈ 42 h en série** (C, 4,7 s/dalle) ; parallélisme non essayé, limites de débit de l'IGN non connues | passe 2 : du temps d'horloge, peu de jetons |
| Date de levé | à trouver (H) | **par dalle, dans l'index WFS** (M) | `lire_dates_vol.R` inutile pour C20 |
| Couverture | complète annoncée (H) | **99,97 %** (M) | décision 7 suffit |

Passes suivantes :
1. **Une passe de plus, sur le moteur** (E : 1 passe), **avant** la passe 6 : spectres de la grille entière non calculés (ou non gardés) en mode par dalles, ou comptés dans la garde (§1 B, D). Elle n'est pas dans cette PR ; l'orchestrateur la confie.
2. **Disque : 514 Go de MNH contre 186 Go libres sur `data1`** (C). La passe 2 **ne peut donc pas poser le MNH** : elle télécharge une dalle, l'agrège à 20 m, **efface la dalle brute**, et ne garde que les rasters à 20 m (de l'ordre de 10 Go, plan §2). Le transit se limite à quelques dalles de 16 Mo par fil. Écrit au §8 du plan.
3. Passe 1 : `prepare` par dalles doit lire **le WMS** (pas des fichiers) et sa reprise doit supporter **~42 h** de requêtes (essai de parallélisme prudent, une dizaine de requêtes à la fois au plus, sans quoi l'IGN peut brider).
4. La décision de mémoire (§1) se prend avant la passe 6 ; si `tiling_cells` change, `c20-config.yml` est la seule chose à toucher.
5. `chm_date.tif` passe de « lire les points » à « lire la fiche WFS » (plus simple ; passe 2, dalle par dalle).
6. **Question à part, non tranchée** : `t0` selon la règle de `c20-config.yml` donnerait **2026** à cause de 24 dalles, alors que la masse des dalles est de 2025 et avant (§2).

Le nombre de passes passe de 7,5 à 10 à **8,5 à 11** (E). Le §8 du plan porte une note à ce sujet.

## 5. Ce que la passe 0 n'a pas fait

- La licence du **contour SER** n'a pas été vérifiée (reste une hypothèse du plan).
- Le nombre de **cellules forestières** du rectangle n'est pas mesuré (BD Forêt n'a pas été lue) : j'ai repris les 28,6 M du plan. Si elles sont plus nombreuses, la mémoire monte (≈ 0,1 Go par million de cellules de forêt dans la fenêtre).
- Le binaire n'a pas été lancé : l'estimation de mémoire est **recalculée** (sa formule est dans le code, ses entrées sont supposées comme dit au §1) ; les 43 à 47 Go sont une somme de mes calculs (formule de la garde + spectres de `dispersion.rs`), pas une mesure de pic.
- Le parallélisme du WMS et sa limite de débit ne sont pas essayés (3 requêtes en série, seule autorisation reçue).
- Le MNH par WMS est supposé identique au fichier de téléchargement de l'IGN (même produit) ; non comparé.

## 6. Reproduire

Les mesures de §1 et §2 viennent de trois courts scripts jetables **non versionnés** (ils ne changent rien au produit ; ni test à écrire). Le principe, pour qui voudrait refaire :
1. `ogr` : filtre `codeser = 'C20'` sur `/vsizip/…/ser_l93.zip`, union, enveloppe arrondie à 20 m (`floor`/`ceil`), rastérisation par bandes de 2 000 lignes (`gdal.RasterizeLayer`) pour compter les cellules de la SER ; dalles de 1 km : même rastérisation avec `ALL_TOUCHED=TRUE`.
2. WFS : `GetFeature` sur `IGNF_LIDAR-HD_METADONNEE:metadata` avec `BBOX=45.77,2.94,49.9,6.96,urn:ogc:def:crs:EPSG::4326`, `SORTBY=coordonnees_nw`, `PROPERTYNAME=…` sans géométrie, par pages de 5 000 (25 pages, ≈ 1 min chacune) ; la clé de jointure est `coordonnees_nw` = « XXXX-YYYY » (km, coin nord-ouest).
3. GetMap : `BBOX = (X·1000 − 0,25 ; (Y−1)·1000 + 0,25 ; X·1000 + 999,75 ; Y·1000 + 0,25)`, `WIDTH=HEIGHT=2000`, `FORMAT=image/geotiff`.

## 9. Mission 233 : spectres de la grille entière retirés du mode par dalles (12/12/2026)

**Corrigé** (§1 B) : avec `simulate.regeneration.tiling_cells`, `Moteur::preparer` ne calcule plus le spectre des noyaux sur la grille entière
(`Regeneration::preparer_selon(…, sans_spectres_de_grille = true)`, `simulate/src/pas.rs`). Les noyaux (petits : (2K + 1)² valeurs) restent ; chaque fenêtre refait ses spectres,
comme avant. Un accès à un spectre absent est une erreur interne signalée (`spectre_de_grille`), jamais une valeur devinée. Sans `tiling_cells` : chemin inchangé.
La garde est donc **vraie** : plus rien de grand n'est alloué avant elle en mode par dalles. Elle compte aussi les valeurs des noyaux (`BesoinSer.valeurs_noyaux`) et
les spectres de la grille réellement gardés (`BesoinSer.spectres_gardes` : toutes les candidates d'un seul tenant, 0 par dalles ; les fenêtres en gardent une par candidate).

**Estimation recalculée pour C20** (rectangle 14 439 × 22 603 = 326 364 717 cellules, 28,6 M de forêt non mesurés, 8 candidates, S = 8, K = 6, bande 4, marge ×2 ;
test `l_estimation_compte_les_spectres_gardes_et_les_noyaux`, `simulate/tests/memoire.rs`) :

| `tiling_cells` | Estimation de la garde | Plafond 24 Go | Réel attendu (spectres de la grille en moins : −21,2 Go) |
|---|---|---|---|
| 2048 | **25,18 Go** | refusé (code 4, rien d'écrit) | — |
| 1 024 | **22,47 Go** | accepté (marge 6 %) | ≈ 22,5 Go (E, à mesurer en passe 6) |
| 512 | **21,79 Go** | accepté (marge 9 %) | ≈ 21,8 Go (E) |

Avant : même garde (25,5 / 23,4 / 22,1 Go chez moi), mais réel 43 à 47 Go. Ces estimations recoupent celles du relecteur (25,0 / 22,4 / 21,8). **Recommandation reconduite
(§1 A, E)** : `tiling_cells: 1024` ou 512. Le pic réel de C20 n'est pas mesuré (C20 non lancé).
