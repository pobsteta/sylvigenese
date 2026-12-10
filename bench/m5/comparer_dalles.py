#!/usr/bin/env python3
"""Compare les sorties de simulate d'un seul tenant et par dalles (mission 210, étape 7c).

    python3 bench/m5/comparer_dalles.py data/zone/sim_seul data/zone/sim --annees 2022 2026

Les lignes de `cohorts/` et `cells/` sont lues dans tous les fichiers `*.parquet` de chaque partition (par dalles : un ou
plusieurs fichiers par dalle, lignes rangées dalle par dalle), triées par (cell_id, essence, classe), puis comparées : entiers et
textes identiques, réels à 1e-9 du maximum (stems_ha : 1e-6). Rend le code 0 si tout est égal aux tolérances de docs/spec.md,
1 sinon ; imprime aussi les recrues, morts et cellules mêlées de run.json.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq


def lire(dossier: Path):
    tables = [pq.read_table(f) for f in sorted(dossier.glob("*.parquet"))]
    return pa.concat_tables(tables).to_pandas()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("seul", type=Path)
    ap.add_argument("dalles", type=Path)
    ap.add_argument("--annees", type=int, nargs="+", required=True)
    args = ap.parse_args()
    bon = True
    for quoi, cles in (("cohorts", ["cell_id", "species", "d_class"]), ("cells", ["cell_id", "species"])):
        for annee in args.annees:
            a = lire(args.seul / quoi / f"year={annee}").sort_values(cles).reset_index(drop=True)
            d = lire(args.dalles / quoi / f"year={annee}").sort_values(cles).reset_index(drop=True)
            if len(a) != len(d):
                print(f"{quoi} {annee} : {len(a)} lignes contre {len(d)}")
                bon = False
                continue
            pire = 0.0
            for c in a.columns:
                if a[c].dtype.kind in "iuOb":
                    if not (a[c] == d[c]).all():
                        print(f"{quoi} {annee} {c} : valeurs différentes")
                        bon = False
                else:
                    x, y = a[c].to_numpy(dtype=float), d[c].to_numpy(dtype=float)
                    m = max(np.nanmax(np.abs(x)) if len(x) else 1.0, 1.0)
                    ecart = float(np.nanmax(np.abs(x - y)) / m) if len(x) else 0.0
                    pire = max(pire, ecart)
                    if ecart > (1e-6 if c == "stems_ha" else 1e-9):
                        print(f"{quoi} {annee} {c} : écart relatif au maximum {ecart:.3e}")
                        bon = False
            print(f"{quoi} {annee} : {len(a)} lignes comparées, pire écart relatif {pire:.2e}")
    r1 = json.loads((args.seul / "run.json").read_text())
    r2 = json.loads((args.dalles / "run.json").read_text())
    for cle in ("recruits", "deaths", "mixed_cells", "cells_at_height_ceiling", "edge_disks", "domain_outputs"):
        egal = r1.get(cle) == r2.get(cle)
        bon = bon and egal
        print(f"{cle} : {r1.get(cle)} / {r2.get(cle)} : {'identique' if egal else 'DIFFÉRENT'}")
    print("SORTIES IDENTIQUES aux tolérances" if bon else "ÉCART")
    return 0 if bon else 1


if __name__ == "__main__":
    sys.exit(main())
