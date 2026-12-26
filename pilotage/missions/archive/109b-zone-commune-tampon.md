> **Clos le 2026-12-26 (mission 352).** Le travail est fait sur les données de Couchey (`data/couchey/zone.yml` : contour de la commune + tampon de 1000 m ; `inputs/aoi.gpkg`, couche `aoi_commune_tampon` ; `cache/lidar_hd/` : 34 dalles MNH et 34 MNT, `SOURCES.md` de la mission 110). Le code (options `--commune-buffer-m` et `--lidar-extra-dir`) n'a jamais rejoint main : dépassé par `prepare` par dalles (ADR 0011) et `trees` par dalles (ADR 0012).

> **Reprise de branche (mission 344, 2026-12-23).** Fiche écrite sur la branche claude/youthful-allen-b094t9 (commits 1b8a0e0 et 45ba09a, 01/12/2026) sous le numéro 109, pris dans main par une autre mission. Rangée ici sous « 109b » ; contenu recopié tel quel. À trancher par Pascal : dépassée par 210, 225, 276 et 279 ?

# Mission 109 — aligner la zone d'une commune sur « commune + tampon » (Couchey : 1 km)

## Mission

**En une phrase :** Donner à l'assembleur de zone une emprise « contour de commune + tampon ».
- Le masque forestier est découpé sur cette emprise, et donc la grille aussi.
- Ainsi sylvigenese, sylvostation et typopeuplement travaillent sur la même zone.
- Premier usage : Couchey, tampon de 1 km.

Décision de Pascal du 01/12/2026 : « aligne sur commune + 1 km ».

**Pourquoi :**
- **Aujourd'hui :** la grille de Couchey est le rectangle des dalles LiDAR du projet nemeton.
- **Les autres outils :** sylvostation (v2) et typopeuplement travaillent sur commune + 1 km.
- **L'écart :**
  - sur les 33 128 cellules de forêt de la grille, 4 589 sont hors du tampon ;
  - elles n'ont ni station ni `h_pot`, et `simulate` les refuse ;
  - mesuré par l'orchestrateur avec le contour lu dans `variables.tif` de typopeuplement (journal, 01/12/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Source du contour (sur le disque, rien à télécharger)**
   - Le projet nemeton a `data/commune.gpkg` : une entité, `code` 21200, `nom` Couchey, en EPSG:4326.
   - sylvostation et typopeuplement ont pris le contour **Admin Express COG carto** de l'IGN (fiche de validation de
     typopeuplement ; `commune.csv` de sylvostation, `tampon_m` 1000).
   - Comparer les deux, sans rien télécharger :
     - le contour de nemeton reprojeté en EPSG:2154 ;
     - le contour lu dans les sorties de C20 du scratchpad : l'emprise non vide de `couvert_absolu` de `variables.tif`
       (typopeuplement), et celle de `types.tif` (sylvostation, tampon compris).
   - Chiffrer l'écart : surface en plus et en moins, distance de Hausdorff.
   - S'il dépasse une maille de 25 m, le dire et s'arrêter sur ce point avant d'aller plus loin. C'est une question pour
     l'orchestrateur.
2. **Assembleur (`tools/zones/assembler_zone_nemeton.R`)**
   - Nouvelle option `--commune-buffer-m <m>` :
     - lit `data/commune.gpkg` du projet nemeton (une seule entité, sinon refus nommé) ;
     - la reprojette en EPSG:2154 ;
     - la tamponne ;
     - découpe le masque forestier sur ce polygone.
   - La grille en découle par `prepare`, qui part de l'emprise du masque.
   - Le reste des étapes est inchangé ; les dalles MNH et MNT restent lues en entier.
   - Écrire l'emprise utilisée dans `data/<zone>/inputs/aoi.gpkg`, avec la source et le tampon.
   - Écrire aussi l'emprise dans `zone.yml` (champ `reason` ou un champ dédié s'il existe ; ne pas changer de contrat sans
     le dire).
   - Le dire dans le journal de l'assembleur : surface, cellules de forêt avant et après.
3. **Fonction testée**
   - Dans `R/zones_outils.R` : le découpage du masque par un polygone tamponné.
   - Tests dans `R/tests/testthat/test-zones-outils.R` :
     - polygone simple ;
     - tampon nul ;
     - refus si le contour a plusieurs entités ;
     - refus si l'intersection est vide.
4. **Couchey**
   - Relancer l'étape `forest_mask` avec `--commune-buffer-m 1000` et `--drop-tfv LA6` (comme avant).
   - Relancer `make prepare`, `biomes`, `trees` et `simulate` avec `CONFIG=data/couchey/config.yml`, journaux dans le
     scratchpad.
   - Citer :
     - les nouvelles dimensions de la grille et les cellules de forêt ;
     - les cellules de forêt sans `h_pot` (le `h_pot` actuel ne couvre que la commune : rouge attendu jusqu'à la relance
       de Pascal avec le tampon de 1 km) ;
     - les cellules de forêt sans station (attendu : environ 3 505, les trous de la carte v2) ;
     - l'arrêt de chaque module.
   - Garder une copie des entrées actuelles dans le scratchpad avant de réécrire.
5. Mettre à jour `tools/zones/README.md`.

## Harnais

- **Peut :**
  - `tools/zones/` ;
  - `R/zones_outils.R` et ses tests ;
  - écrire sous `data/couchey/` et dans le scratchpad ;
  - lire le projet nemeton, sans rien y écrire.
- **Ne doit pas :**
  - télécharger ;
  - écrire dans le projet nemeton ou dans les archives de Pascal ;
  - toucher à `pilotage/`, `.claude/`, au `config.yml` racine ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi ;
  - inventer.
- **Câblé :** tests au premier plan, en lots de moins de 590 s ; jamais d'attente d'une tâche de fond.
