# Passe 0 de la mission 228 : mesures sur C20 avant toute fabrication

> Rédigé le 12/12/2026 par `dev` (mission 228). Plan de référence : `docs/plans/c20-donnees-d-entree.md` (PR #48), §8 et §9.
> **Aucun code de production, aucune donnée de C20 produite.** Trois dalles MNH téléchargées (autorisation de Pascal, décision 3 du §9),
> rangées hors dépôt dans `/media/pascal/data1/sylvigenese-c20/passe0/` (point de montage vérifié avant d'écrire).
> Étiquettes : **(M)** mesuré ici ; **(C)** calculé à partir d'une mesure ; **(E)** estimé, non mesuré.

## 0. En bref

1. **Le rectangle de C20 compte 326,4 M de cellules à 20 m (M), soit 4,39 fois la SER (74,3 M).** Le plan attendait 2 à 3 fois. Contre le
   plafond de 24 Go de `c20-config.yml`, l'estimation du moteur sort à **25,5 Go (C)** avec `tiling_cells: 2048` : **au-dessus du plafond
   de 6 %**. C'est le cas prévu par la décision 5 : **retour à Pascal avec le chiffre** (question posée dans le message de rendu ; rien n'est tranché ici).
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

Méthode : la formule du moteur, `memoire::estimer_ser_annees_par_dalles` (`simulate/src/memoire.rs:261`), recalculée à la main (je n'ai pas lancé le binaire :
la garde réelle est celle de la passe 6). Entrées : 326 364 717 cellules ; forêt **28,6 M** (chiffre du plan, 38 % de la SER ; non mesuré ici) ; S = 8, K = 6 ;
Σ A = 24 (valeur supposée ; l'effet de 8 à 40 est de ± 0,1 Go) ; bande de 4 cellules (`kernel_truncation_cells`). Le plafond est en **1 Go = 10⁹ octets**
(`entrees.rs:1308`).

| `tiling_cells` | Fenêtre | Couches de la grille (33 o × 326 M) | Total ×2 (marge `MARGE_PAR_DALLES`) | Contre 24 Go |
|---|---|---|---|---|
| **2048** (valeur actuelle de `c20-config.yml`) | 1,96 Go | 10,77 Go | **25,5 Go** | **dépasse de 1,5 Go (6 %)** |
| 1 024 | 0,93 Go | 10,77 Go | 23,4 Go | passe de justesse (2,5 %) |
| 512 | 0,26 Go | 10,77 Go | 22,1 Go | passe (8 %) |

À retenir : les 33 octets par cellule de la grille entière, doublés par la marge, font **21,5 Go à eux seuls** ; la taille de dalle ne joue que sur le reste. La marge ×2 est
calée sur deux mesures seulement (rapports 1,23 et 1,55, voir `memoire.rs:248`) : l'estimation est **prudente**, non mesurée sur C20. En SER seule (sans les cellules hors SER) ce serait 4,9 Go.
Les options, pour la décision de Pascal : (a) garder le rectangle et réduire `tiling_cells` (réglage de `config.yml`, réversible, mais la marge reste de 2,5 % à 1 024) ; (b) relever le plafond
(RAM de 31 Go : possible mais la marge sur le reste de la machine fond) ; (c) découper la grille (décision de sens, plus lourde). **Je recommande (a) avec 512**, mais ce n'est pas à moi de trancher.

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

Les trois dalles restent sur `data1` (hors dépôt, aucune copie dans le dépôt).
**Licence** : Licence Ouverte 2.0 (Etalab), annoncée par la page `https://geoservices.ign.fr/lidarhd` et par la fiche data.gouv.fr du jeu, consultées le **12/12/2026** (contrôle par recherche de la mention dans les pages ; pas de texte juridique relu).

## 4. Écarts aux estimations du plan et estimation révisée

| Grandeur | Plan (E) | Passe 0 | Effet |
|---|---|---|---|
| Cellules de la SER | 74,95 M | **74,29 M** (M) | négligeable |
| Cellules du rectangle | 150 à 225 M | **326,4 M** (M) | **mémoire 25,5 Go : au-dessus du plafond** |
| Dalles de 1 km | 29 980 | **32 110** attendues, **32 100** couvertes | + 7 % |
| MNH par dalle | 5 à 15 Mo | **16 Mo** non compressé (M) | hors fourchette |
| Volume téléchargé | 150 à 450 Go | **514 Go** (C) | hors fourchette (+ 14 %) |
| Durée du téléchargement | 1,5 h à plusieurs jours | **≈ 42 h en série** (C, 4,7 s/dalle) ; parallélisme non essayé, limites de débit de l'IGN non connues | passe 2 : du temps d'horloge, peu de jetons |
| Date de levé | à trouver (H) | **par dalle, dans l'index WFS** (M) | `lire_dates_vol.R` inutile pour C20 |
| Couverture | complète annoncée (H) | **99,97 %** (M) | décision 7 suffit |

Passes suivantes : **le nombre de passes du plan ne change pas** (7,5 à 10). Ce qui change : (1) passe 1, `prepare` par dalles doit lire **le WMS** (pas des fichiers) et sa chaîne de reprise
doit supporter **~42 h** de requêtes (essai de parallélisme à faire avec prudence, une dizaine de requêtes à la fois au plus, sans quoi l'IGN peut brider) ; (2) la décision de mémoire du §1 est à prendre
**avant** la passe 6, et si `tiling_cells` change, `c20-config.yml` est la seule chose à toucher ; (3) la fabrication de `chm_date.tif` passe de « lire les points » à « lire la fiche WFS » (plus simple, hors de la passe 1 : la passe 2 la fait par dalle).
Le §8 du plan porte une note à ce sujet.

## 5. Ce que la passe 0 n'a pas fait

- La licence du **contour SER** n'a pas été vérifiée (reste une hypothèse du plan).
- Le nombre de **cellules forestières** du rectangle n'est pas mesuré (BD Forêt n'a pas été lue) : j'ai repris les 28,6 M du plan. Si elles sont plus nombreuses, la mémoire monte (≈ 0,1 Go par million de cellules de forêt dans la fenêtre).
- Le binaire n'a pas été lancé : l'estimation de mémoire est **recalculée** (sa formule est dans le code, ses entrées sont supposées comme dit au §1).
- Le parallélisme du WMS et sa limite de débit ne sont pas essayés (3 requêtes en série, seule autorisation reçue).
- Le MNH par WMS est supposé identique au fichier de téléchargement de l'IGN (même produit) ; non comparé.

## 6. Reproduire

Les mesures de §1 et §2 viennent de trois courts scripts jetables **non versionnés** (ils ne changent rien au produit ; ni test à écrire). Le principe, pour qui voudrait refaire :
1. `ogr` : filtre `codeser = 'C20'` sur `/vsizip/…/ser_l93.zip`, union, enveloppe arrondie à 20 m (`floor`/`ceil`), rastérisation par bandes de 2 000 lignes (`gdal.RasterizeLayer`) pour compter les cellules de la SER ; dalles de 1 km : même rastérisation avec `ALL_TOUCHED=TRUE`.
2. WFS : `GetFeature` sur `IGNF_LIDAR-HD_METADONNEE:metadata` avec `BBOX=45.77,2.94,49.9,6.96,urn:ogc:def:crs:EPSG::4326`, `SORTBY=coordonnees_nw`, `PROPERTYNAME=…` sans géométrie, par pages de 5 000 (25 pages, ≈ 1 min chacune) ; la clé de jointure est `coordonnees_nw` = « XXXX-YYYY » (km, coin nord-ouest).
3. GetMap : `BBOX = (X·1000 − 0,25 ; (Y−1)·1000 + 0,25 ; X·1000 + 999,75 ; Y·1000 + 0,25)`, `WIDTH=HEIGHT=2000`, `FORMAT=image/geotiff`.
