#!/usr/bin/env python3
"""Cohortes de départ PROVISOIRES de Marsannay 20 m pour la mesure 7c (mission 210, décision de Pascal du 10/12/2026).

*** PROVISOIRE : SANS VALEUR ÉCOLOGIQUE. *** La mesure 7c porte sur la mémoire et l'identité des sorties d'un seul tenant et
par dalles, pas sur le réalisme des cohortes. Ce script ne remplace aucun module de préparation des cohortes.

Il construit une zone de niveau SER `data/marsannay_20m_ser` à partir de `data/marsannay_20m` :
  - les rasters de Marsannay (grid, forest_mask, h0, chm_date, ser, site_potential, station_gradients) sont copiés ;
  - `ser.csv` est celui de Marsannay (C20, C51) : les paramètres d'essai n'ont pas d'effet pour ces SER (comptés en
    « SER sans effet », signalement attendu, pas une erreur) ;
  - `params/` est celui d'une SER fictive générée par tests/m5/ser_fictive.py (paramètres d'essai, deux essences 03 et 61,
    `provisoire: true`, aucune valeur écologique) ;
  - `cohorts_init.parquet` : pour chaque cellule forestière de `forest_mask.tif`, les cohortes des deux essences d'essai
    (codes IFN 03 et 61, présents dans `data/marsannay_20m/ifn/trees.parquet`), avec
      * la forme de la distribution diamétrale de chaque essence tirée des arbres IFN de cette essence (poids `weight_ha`,
        classes de 5 cm, 6 classes, les diamètres au-delà de 30 cm versés dans la dernière classe) ;
      * l'effectif par hectare de la cellule : 600 tiges/ha × un facteur de peuplement (de `stand_map.tif`, déterministe : 0,6 à
        1,4 selon le numéro de peuplement) × un facteur de cellule (0,8 à 1,2, déterministe) ; la part de la première essence
        varie de 0,2 à 0,8 selon le peuplement. Les facteurs ne sont là que pour que le champ ne soit pas uniforme.

    python3 bench/m5/cohortes_marsannay_provisoire.py [--zone data/marsannay_20m] [--sortie data/marsannay_20m_ser]
"""
from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq
import rasterio

RACINE = Path(__file__).resolve().parents[2]
ESSENCES = ("03", "61")
LARGEUR_CLASSE_CM, CLASSES = 5.0, 6
RASTERS = ("grid.tif", "forest_mask.tif", "h0.tif", "chm_date.tif", "ser.tif", "site_potential.tif", "station_gradients.tif")
SOURCE = "PROVISOIRE : dérivé de l'IFN de Marsannay (forme) et de stand_map.tif (facteurs), sans valeur écologique (bench/m5/cohortes_marsannay_provisoire.py)"


def facteur(valeurs: np.ndarray, bas: float, haut: float, sel: int) -> np.ndarray:
    """Facteur déterministe dans [bas ; haut] d'un entier (hachage multiplicatif, sans tirage aléatoire)."""
    h = (valeurs.astype(np.uint64) * np.uint64(2654435761) + np.uint64(sel * 40503)) % np.uint64(1000)
    return bas + (haut - bas) * (h.astype(np.float64) / 999.0)


def forme_ifn(trees: "pq.Table", espece: str) -> np.ndarray:
    t = trees.filter(pc.equal(trees["species"], espece)).to_pandas()
    t = t[(t["d130"] > 0) & (t["weight_ha"] > 0)]  # diamètres ou poids nuls ou négatifs écartés (provisoire)
    classe = np.minimum((t["d130"].to_numpy() // LARGEUR_CLASSE_CM).astype(int), CLASSES - 1)
    forme = np.bincount(classe, weights=t["weight_ha"].to_numpy(), minlength=CLASSES)
    if forme.sum() <= 0:
        raise SystemExit(f"cohortes_marsannay_provisoire : aucun arbre IFN d'essence {espece}")
    return forme / forme.sum()


def main() -> int:
    ap = argparse.ArgumentParser(description="Cohortes provisoires de Marsannay pour la mesure 7c (PROVISOIRE).")
    ap.add_argument("--zone", type=Path, default=RACINE / "data" / "marsannay_20m")
    ap.add_argument("--sortie", type=Path, default=RACINE / "data" / "marsannay_20m_ser")
    args = ap.parse_args()
    zone, sortie = args.zone, args.sortie
    if sortie.exists():
        marque = sortie / "zone.yml"
        if not (marque.is_file() and "PROVISOIRE (mission 210" in marque.read_text(encoding="utf-8")):
            raise SystemExit(f"cohortes_marsannay_provisoire : {sortie} existe et n'est pas une zone provisoire produite par ce script, refusé (rien n'est effacé)")
        shutil.rmtree(sortie)
    sortie.mkdir(parents=True)
    for nom in RASTERS:
        shutil.copy(zone / nom, sortie / nom)
    shutil.copy(zone / "ser.csv", sortie / "ser.csv")
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(
            [sys.executable, str(RACINE / "tests" / "m5" / "ser_fictive.py"), "--n", "16", "--sortie", str(Path(tmp) / "z")],
            check=True, stdout=subprocess.DEVNULL,
        )
        shutil.copytree(Path(tmp) / "z" / "params", sortie / "params")
    (sortie / "zone.yml").write_text(
        "schema_version: 1\nfictive: true\nreason: \"PROVISOIRE (mission 210, mesure 7c) : rasters de Marsannay, paramètres d'essai de "
        "tests/m5/ser_fictive.py, cohortes dérivées de l'IFN par bench/m5/cohortes_marsannay_provisoire.py ; aucune valeur écologique\"\n",
        encoding="utf-8",
    )
    with rasterio.open(zone / "forest_mask.tif") as r:
        masque = r.read(1)
    with rasterio.open(zone / "stand_map.tif") as r:
        peuplements = r.read(1)
    hauteur, largeur = masque.shape
    trees = pq.read_table(zone / "ifn" / "trees.parquet", columns=["species", "d130", "weight_ha"])
    formes = {e: forme_ifn(trees, e) for e in ESSENCES}
    with rasterio.open(zone / "h0.tif") as r:
        h0 = r.read(1).ravel().astype(np.float64)
    # Cellules forestières sans hauteur LiDAR (h0 nul ou absent) : trouées, sans cohorte (le moteur refuse des arbres sous H_dom = 0).
    cellules = np.flatnonzero((masque.ravel() == 1) & np.isfinite(h0) & (h0 > 0))
    peup = peuplements.ravel()[cellules].astype(np.int64)
    total = 600.0 * facteur(peup, 0.6, 1.4, 1) * facteur(cellules, 0.8, 1.2, 2)
    part0 = facteur(peup, 0.2, 0.8, 3)
    cell_id, espece, d_class, tiges = [], [], [], []
    for i, essence in enumerate(ESSENCES):
        part = part0 if i == 0 else 1.0 - part0
        for k in range(CLASSES):
            cell_id.append(cellules)
            espece.append(np.full(len(cellules), essence))
            d_class.append(np.full(len(cellules), k))
            tiges.append(total * part * formes[essence][k])
    table = pa.table({
        "cell_id": pa.array(np.concatenate(cell_id), pa.int64()),
        "species": pa.array(np.concatenate(espece), pa.string()),
        "d_class": pa.array(np.concatenate(d_class), pa.int64()),
        "stems_ha": pa.array(np.concatenate(tiges), pa.float64()),
        "source": pa.array([SOURCE] * (len(cellules) * len(ESSENCES) * CLASSES), pa.string()),
    })
    table = table.take(pc.sort_indices(table, sort_keys=[("cell_id", "ascending"), ("species", "ascending"), ("d_class", "ascending")]))
    pq.write_table(table, sortie / "cohorts_init.parquet")
    print(f"PROVISOIRE : {len(cellules)} cellules forestières sur {largeur * hauteur}, {table.num_rows} lignes de cohortes -> {sortie}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
