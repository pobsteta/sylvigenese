# ADR 0011 — `prepare` par dalles, mode « ser » explicite

- **Date :** 2026-12-16
- **Statut :** **proposée** (décisions 6 et 7 de Pascal du 2026-12-12 et voie A du 2026-12-16 ; à confirmer par Pascal à la relecture de la PR)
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
   Un rasters de dalle n'apparaît qu'une fois complet (écrit sous un nom provisoire, puis renommé).
6. **Dalle sans LiDAR** (décision 7) : marquée « sans donnée », cellules au nodata, **comptée au rapport** (dalles, cellules, dont
   forestières), jamais comblée. Une erreur de réseau n'est **jamais** prise pour « sans donnée » : `prepare` s'arrête après trois essais.
7. **Masque** : BD Forêt V2 maintenue (décision 8) ; règle de la moitié de la cellule, inchangée.

## Conséquences et limites (dites, non mesurées)

- Ni durée ni mémoire mesurées à l'échelle de C20 (passe 2). Le rapport des recouvrements de polygones SER (`report_polygon_overlaps`)
  rasterise encore sur la grille entière : à mesurer en passe 2.
- `chm_date.tif` n'est pas produit : la date de levé est dans l'index WFS de l'IGN (passe suivante).
- Le téléchargement par WMS (`kind: wms`) est écrit selon `docs/plans/c20-passe0.md` §6 ; testé par les seuls tests sans réseau
  (`kind: dossier`) et par au plus trois dalles réelles en passe 1.

## Réversibilité

Supprimer le bloc `prepare` de `config.yml` rend le mode complet, sans autre trace. Le mode est un fichier (`R/prepare_tiles.R`) et une ligne.
