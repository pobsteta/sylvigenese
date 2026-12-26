# ADR 0011 — `prepare` par dalles, mode « ser » explicite

- **Date :** 2026-12-16
- **Statut :** **acceptée (Pascal, 2026-12-16)** — décisions 6 et 7 du 2026-12-12 et voie A du 2026-12-16 ; les trois points ci-dessous sont tranchés tels qu'écrits
- **Proposée par :** `dev` de la mission 276 (passe 1 du plan `docs/plans/c20-donnees-d-entree.md`, §3 et §8)
- **Complète :** l'[ADR 0009](0009-grille-20m.md) (grille de 20 m). Ne remplace rien.

## La décision en une phrase

`prepare` sait préparer une zone **dalle par dalle** (grille, masque forestier, SER, h0), **sans jamais écrire le MNH brut au-delà de la
dalle en cours** ; ce mode n'existe que si `config.yml` le demande **explicitement** (bloc `prepare`), et le mode actuel reste inchangé.

## Contexte

- `prepare` lit le MNH d'un seul tenant : il ne tient pas à l'échelle de la SER C20 (326,4 M de cellules, 32 100 dalles de 16 Mo, 514 Go
  de MNH brut ; `docs/plans/c20-passe0.md`). Aucun disque de la machine n'a 514 Go libres (voie A de Pascal, 2026-12-16).
- Une seule chaîne, aucun script parallèle (décision 6 du 2026-12-12).

## Décision

1. **Mode explicite.** Bloc `prepare` de `config.yml` (schéma `contracts/json/config.schema.json`) : `mode: ser`, `tile_m`, `transit_dir`,
   `chm_source` (`kind: wms` ou `dossier`). **Les quatre clés sont obligatoires** : aucune n'a de valeur par défaut, une clé absente arrête
   `prepare` (message nommant la clé). **Sans le bloc, `prepare_grid()` suit le code d'avant, inchangé** (une seule ligne ajoutée en tête).
2. **Entrées inutiles à C20 facultatives, pas remplacées.** Le mode ne lit que `forest_mask.gpkg` et `ser.gpkg`. `dtm.tif`,
   `chm_date.tif`, `station_*`, `site_potential.tif`, `stand_map.tif`, polygones nemeton et `lidar_tiles.gpkg` ne sont **pas produits** ;
   le rapport le dit (section « Mode par dalles »). Aucune valeur par défaut n'est écrite à leur place. Dans ce mode, `run_prepare` ne
   fait que la grille (l'IFN, les peuplements et les arbres relèvent d'autres passes).
3. **Téléchargement, agrégation, effacement.** Pour chaque dalle de `tile_m` mètres (1 000 pour le MNH de l'IGN, alignée sur des multiples
   de `tile_m`) qui touche le masque forestier : MNH brut → dossier de transit, `aggregate_h0` (inchangée : percentile 95, demi-pixel de
   l'IGN), petit raster de dalle sous `<zone>/prepare_tiles/`, **effacement du brut** (aussi en cas d'erreur). **Le transit contient donc
   au plus une dalle brute** (16 Mo pour l'IGN) : l'espace disque de transit est borné par une dalle, plus celui des petits rasters à 20 m.
   Les dalles qui ne touchent aucun polygone du masque ne sont pas téléchargées (leur h0 reste au nodata, comptées au rapport).
4. **Mémoire bornée.** `grid.tif`, `forest_mask.tif`, `ser.tif`, `h0.tif` s'écrivent **bande de dalles par bande de dalles** (une bande
   = une rangée de dalles sur toute la largeur), jamais la grille entière en mémoire.
5. **Reprise.** Une dalle agrégée (`h0_<x>_<y>.tif`) ou marquée sans donnée (`sans_donnee_<x>_<y>.txt`) n'est **pas retéléchargée**. Une
   clé (`cle.txt` : emprise, maille, taille de dalle, probabilité) refuse de réutiliser des dalles faites pour une autre grille.
   Un raster de dalle n'apparaît qu'une fois complet (écrit sous un nom provisoire, puis renommé).
6. **Dalle sans LiDAR** (décision 7) : marquée « sans donnée », cellules au nodata, **comptée au rapport** (dalles, cellules, dont
   forestières), jamais comblée. Une erreur de réseau n'est **jamais** prise pour « sans donnée » : `prepare` s'arrête après trois essais.
7. **Masque** : BD Forêt V2 maintenue (décision 8) ; règle de la moitié de la cellule, inchangée.

## Conséquences et limites (dites, non mesurées)

- Ni durée ni mémoire mesurées à l'échelle de C20 (passe 2). Le rapport des recouvrements de polygones SER (`report_polygon_overlaps`)
  rasterise encore sur la grille entière : à mesurer en passe 2.
- `chm_date.tif` n'est pas produit : la date de levé est dans l'index WFS de l'IGN (passe suivante).
- Le téléchargement par WMS (`kind: wms`) est écrit selon `docs/plans/c20-passe0.md` §6 ; testé par les seuls tests sans réseau
  (`kind: dossier`) et par au plus trois dalles réelles en passe 1.

- **Dalle absente de l'IGN, constat du 2026-12-16** : GetMap sur une des 10 dalles manquantes de C20 (0918-6836, passe 0 §2) rend **HTTP 200 et
  une image de 16 Mo, 2000 × 2000, dont tous les pixels sont NaN** (ni −9999, ni 0, ni erreur). La détection (aucune valeur dans la dalle)
  la marque « sans donnée » ; elle n'est jamais agrégée à 0. Le seuil −9999 est gardé en filet.
- **Réponse vide passagère** : une réponse vide est **redemandée deux fois** (pause croissante) avant le marqueur ; le marqueur
  `sans_donnee_<x>_<y>.txt` est **définitif pour la reprise** (la dalle n'est pas redemandée) et dit comment la redemander (l'effacer). Il ne
  distingue pas encore « absente de l'index WFS » d'« absente du WMS » : la comparaison à l'index (qui fait foi pour la couverture) viendra avec
  `chm_date.tif`, en passe suivante.
- **Emprise du GetMap** : fonction pure `chm_wms_bbox`, testée ([X−0,25 ; X+L−0,25] × [Y−L+0,25 ; Y+0,25]) et acceptée par `aggregate_h0`.

- **Masque forestier : écart mesuré sur Couchey.** Mode par dalles contre mode complet : **22 cellules sur 88 084 (0,025 %)** diffèrent, toutes
  au ras du seuil (part de forêt exacte, calculée avec `sf`, de 48 % à 53 %). Seules 3 des 22 sont sur la première ou dernière ligne ou colonne
  d'une dalle ; rasteriser chaque dalle sur une fenêtre élargie d'une maille de 20 m de chaque côté, puis découper, en laisse encore 18 : ce n'est
  pas un effet de bord, la cause est `terra::rasterize(cover = TRUE)`, dont le sous-échantillonnage dépend de la fenêtre rasterisée (déjà dit au
  code de `forest_by_share`). Le correctif n'est donc pas gardé ; le mode complet n'est pas touché. Grille, SER et h0 sont identiques au bit près.

## Décisions de Pascal (2026-12-16) (choix de `dev`, gardés en l'état)

1. **Dalle qui ne touche aucun polygone du masque forestier** : non téléchargée, `h0` au nodata, comptée au rapport (économie sur le rectangle
   de C20). Autre choix : tout le rectangle, au prix de ~4 fois plus de dalles.
2. **`run_prepare` en mode « ser »** : ne fait que la grille (ni IFN, ni peuplements, ni arbres : autres passes).
3. **Masque** : accepter l'écart de 0,025 % aux cellules à 50 % (test borné), ou remplacer `cover = TRUE` par une part exacte par cellule (change aussi le mode complet : décision de sens, hors de cette PR).

## Réversibilité

Supprimer le bloc `prepare` de `config.yml` rend le mode complet, sans autre trace. Le mode est un fichier (`R/prepare_tiles.R`) et une ligne.

## Avenant du 2026-12-26 (mission 355) : zone tampon de dispersion

- **Statut : proposé** (le tampon de 4 cellules de 20 m pour C20 est décidé par Pascal le 2026-12-26 ; les choix ci-dessous sont ceux de `dev`, par délégation).
- **Largeur** : `simulate.regeneration.kernel_truncation_cells`, sans nouvelle clé ni valeur par défaut. Clé absente : sorties inchangées.
- **Contour** : entrée facultative `inputs/zone_contour.gpkg` (couche `zone_contour`, EPSG:2154). Rien ne le donnait jusque-là, et il n'est pas deviné (ni du masque, ni de `ser.gpkg`). Clé présente sans ce fichier : aucun tampon, le rapport le dit.
- **Sorties de la zone** (`grid`, `forest_mask`, `ser`, `h0`) : même emprise, même sens. La forêt donnée au-delà du contour n'y entre pas.
- **Tampon** : `buffer_mask.tif`, `buffer_forest_mask.tif`, `buffer_h0.tif`, sur une grille élargie (rectangle du contour + K cellules). Cellule du tampon : centre hors contour, à K × maille au plus, non forestière de la zone. Écartée : élargir `grid.tif`, que `simulate` et les autres lecteurs liraient comme des cellules de la zone.
- **Reprise** : `prepare_tiles/` et sa clé ne changent pas. Le tampon reprend une dalle de la zone de même emprise ; sinon il la range sous `prepare_tiles/tampon/` et la refait si son emprise change.
- **Limites** : `simulate` ne lit pas ces trois fichiers (sa couronne reste vide). Ni MNT, ni SER, ni cohortes pour le tampon. Le `prepare` d'un seul tenant ne l'ajoute pas. Forêt hors contour absente des données : comptée au rapport, rien d'inventé.
- **Réversibilité** : retirer le contour, relancer `prepare` ; les trois fichiers sont effacés.

