> **Clos le 2026-12-26 (mission 352).** Le travail est fait sur les données de Couchey (`data/couchey/zone.yml` : contour de la commune + tampon de 1000 m ; `inputs/aoi.gpkg`, couche `aoi_commune_tampon` ; `cache/lidar_hd/` : 34 dalles MNH et 34 MNT, `SOURCES.md` de la mission 110). Le code (options `--commune-buffer-m` et `--lidar-extra-dir`) n'a jamais rejoint main : dépassé par `prepare` par dalles (ADR 0011) et `trees` par dalles (ADR 0012).

> **Reprise de branche (mission 344, 2026-12-23).** Fiche écrite sur la branche claude/youthful-allen-b094t9 (commits 1b8a0e0 et 45ba09a, 01/12/2026) sous le numéro 110, pris dans main par une autre mission. Rangée ici sous « 110b » ; contenu recopié tel quel. À trancher par Pascal : dépassée par 210, 225, 276 et 279 ?

# Mission 110 — télécharger les dalles LiDAR HD manquantes de Couchey (commune + 1 km)

## Mission

**En une phrase :** Télécharger depuis la Géoplateforme de l'IGN les dalles LiDAR HD (MNH, MNT) qui manquent pour couvrir
« commune de Couchey + 1 km », ainsi que de quoi dater leur vol. Puis les faire lire par l'assembleur, pour que la zone de
la mission 109 n'ait plus de bande sans LiDAR.

Décision de Pascal du 01/12/2026 : « télécharger les dalles ». Le téléchargement est autorisé pour cette mission.

**Pourquoi :** les dalles du projet nemeton couvrent x 843 000 à 850 000 et y 6 685 000 à 6 689 000. « Commune + 1 km »
couvre 3 965 ha, dont 1 598 ha sans LiDAR (est et sud). Il y a 1 837 cellules de forêt sur 30 341, d'après la mission
109.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Liste des dalles**
   - Calculer les dalles de 1 km de la nomenclature IGN (`LHD_FXX_<x km>_<y km>`) qui intersectent l'emprise de la
     mission 109 (`data/couchey/inputs/aoi.gpkg`) et qui ne sont pas dans le cache du projet nemeton.
   - Avant tout téléchargement, dire leur nombre et leur volume estimé.
2. **Source et licence**
   - Trouver l'adresse officielle des produits sur la Géoplateforme : MNH 0,5 m, MNT 0,5 m, et nuage COPC ou index de
     métadonnées.
   - Repères :
     - la fiche de validation de typopeuplement (scratchpad, `drive_couchey/typo_v2/livrables/fiche_validation.md`) cite
       le service WMS-Raster `https://data.geopf.fr/wms-r` et l'index `IGNF_LIDAR-HD_METADONNEE:metadata` (WFS
       data.geopf.fr) ;
     - nemeton : `R/ign_diagnostic.R:50` (`https://data.geopf.fr/telechargement/download/LIDAR-HD/MNT/…`).
   - Licence : Licence Ouverte 2.0 d'après des pages tierces, non confirmée sur la page de l'IGN. La relever telle quelle.
3. **Téléchargement**
   - Tout va dans `data/couchey/cache/lidar_hd/{mnh,mnt,nuage}/`, hors dépôt. **Jamais dans le projet nemeton.**
   - Garder les noms IGN.
   - Vérifier chaque fichier : taille non nulle, lisible, CRS Lambert-93, origine en x,75 comme les autres dalles.
   - Écrire un `SOURCES.md` à côté : URL, date de téléchargement, licence relevée.
   - Sans en-tête personnel : user-agent générique, pas d'adresse.
4. **Date de vol**
   - Si l'index de métadonnées de l'IGN donne une date d'acquisition par dalle, la prendre et la citer.
   - Sinon, télécharger le nuage COPC des seules dalles nécessaires et lire l'heure GPS avec
     `tools/zones/lire_dates_vol.R` (règle de la mission 101 : `date = 1980-01-06 + (gpstime + 1e9) s`).
   - Compléter `data/couchey/flight_dates.csv`.
5. **Assembleur**
   - Nouvelle option `--lidar-extra-dir <dossier>` (sous-dossiers `mnh/`, `mnt/`), lue en plus des dalles du projet
     nemeton.
   - Mêmes contrôles que pour les dalles de nemeton : couples MNH/MNT, paramètres Lambert-93.
   - Une dalle en double entre les deux sources est refusée, avec son nom.
   - Tests dans `R/tests/testthat/test-zones-outils.R` (fusion de deux listes de dalles, doublon refusé).
6. **Couchey**
   - Relancer l'assembleur (MNH, MNT, `lidar_tiles`, `forest_mask` avec `--commune-buffer-m 1000`), puis `make prepare`,
     `biomes`, `trees`, `simulate`.
   - Citer :
     - la part de « commune + 1 km » encore sans LiDAR (attendu : 0) ;
     - les cellules de forêt ;
     - les cellules sans `h_pot` ou sans station ;
     - l'arrêt de chaque module.
7. Mettre à jour `tools/zones/README.md`.

## Harnais

- **Peut :**
  - télécharger depuis `data.geopf.fr` les seules dalles LiDAR HD de la liste du point 1 ;
  - `tools/zones/` ;
  - `R/zones_outils.R` et ses tests ;
  - écrire sous `data/couchey/` et dans le scratchpad.
- **Ne doit pas :**
  - télécharger autre chose ;
  - écrire dans le projet nemeton ;
  - mettre une donnée téléchargée dans le dépôt ;
  - toucher à `pilotage/`, `.claude/`, `config.yml` racine ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi.
- **Câblé :** tests au premier plan, lots de moins de 590 s ; un téléchargement long se fait par dalle, au premier plan.

## Dépend de

- Mission 109 (`aoi.gpkg`, option `--commune-buffer-m`).
