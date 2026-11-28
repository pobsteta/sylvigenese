#!/usr/bin/env python3
"""Réduit une SER fictive de tests/m5/ser_fictive.py à une part forestière (mission 093, 28/11/2026).

Le générateur écrit une SER forestière à 100 % (forest_mask.tif = 1 partout). Or à C20 (docs/referentiels/surfaces-ser.md)
seules 38 % des cellules sont forestières, et le moteur ne tient ni cohortes ni semis hors de la forêt : l'économie de
mémoire et de temps de la « forêt seule » n'avait été que calculée (bench/results/M5.md §4.2, §7). Ce script permet de la
mesurer, sans toucher au générateur : sur une zone déjà écrite, il

  1. remplace forest_mask.tif par un masque de la part voulue, EXACTE (round(part × N²) cellules) ;
  2. retire de cohorts_init.parquet les lignes des cellules hors forêt (le contrat les refuse), par lots,
     sans charger la table entière (mémoire bornée à toute taille) ;
  3. ajoute une phrase à la raison de zone.yml (la zone reste fictive).

Le masque est DÉTERMINISTE (aucun tirage) et en grandes taches, comme une forêt réelle et non du poivre et sel : les
cellules les plus hautes d'un champ lisse, somme de trois sinusoïdes de longueur d'onde N / 3, N / 5 et N / 7 environ
(les taches font une centaine de cellules de large à N = 1 000), sont forestières. Les
autres entrées (grid.tif, h0, ser, station) ne changent pas : le moteur ne lit que les cellules de forest_mask.tif = 1
(simulate/src/ser.rs, IndexForet). RÉGLAGE D'ESSAI, SANS VALEUR ÉCOLOGIQUE : il ne dit rien de la forme d'une vraie
forêt, seulement son poids dans le temps et la mémoire.

    python3 bench/m5/zone_foret.py --zone data/ser_fictive_2000_s8_k15_f38 --n 2000 --part 0.38
"""
from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "tests" / "m5"))

LOT = 1 << 20


def masque_foret(n: int, part: float) -> np.ndarray:
    """Masque N × N (uint16, 1 = forêt) de round(part × N²) cellules, en taches, sans tirage. Ordre des lignes : de
    haut en bas (ligne 0 au nord), comme les rasters du générateur ; cell_id = ligne × N + colonne."""
    if not 0.0 < part <= 1.0:
        raise ValueError(f"part forestière {part} hors de ]0 ; 1]")
    ii, jj = np.meshgrid(np.arange(n, dtype=np.float64), np.arange(n, dtype=np.float64), indexing="ij")
    deux_pi = 2.0 * np.pi
    champ = (np.sin(deux_pi * 3.0 * ii / n + 0.7) + np.sin(deux_pi * 5.0 * jj / n + 1.3)
             + 0.8 * np.sin(deux_pi * (2.0 * ii + 7.0 * jj) / n + 2.1))
    k = int(round(part * n * n))
    plat = champ.reshape(-1)
    # Les k plus grandes valeurs ; les égalités sont départagées par l'ordre des cellules (tri stable).
    ordre = np.argsort(-plat, kind="stable")[:k]
    masque = np.zeros(n * n, dtype=np.uint16)
    masque[ordre] = 1
    return masque.reshape(n, n)


def filtrer_cohortes(src: Path, dest: Path, masque_plat: np.ndarray) -> tuple[int, int]:
    """Copie `src` dans `dest` sans les lignes dont cell_id n'est pas forestier. Rend (lignes lues, lignes écrites)."""
    pf = pq.ParquetFile(src)
    lues = ecrites = 0
    with pq.ParquetWriter(dest, pf.schema_arrow, compression="snappy") as w:
        for lot in pf.iter_batches(batch_size=LOT):
            cell = lot.column("cell_id").to_numpy(zero_copy_only=False)
            if cell.size and (cell.min() < 0 or cell.max() >= masque_plat.size):
                raise ValueError(f"cell_id hors de la grille de {masque_plat.size} cellules dans {src}")
            garde = masque_plat[cell] == 1
            lues += cell.size
            ecrites += int(garde.sum())
            if garde.any():
                w.write_table(pa.Table.from_batches([lot]).filter(pa.array(garde)))
    return lues, ecrites


def reduire(zone: Path, n: int, part: float) -> dict:
    """Applique les trois étapes sur la zone `zone` (écrite par le générateur, N × N). Rend un résumé."""
    import ser_fictive as G
    cohortes = zone / "cohorts_init.parquet"
    if not cohortes.is_file() or not (zone / "forest_mask.tif").is_file():
        raise FileNotFoundError(f"{zone} n'est pas une zone du générateur (cohorts_init.parquet ou forest_mask.tif absent)")
    masque = masque_foret(n, part)
    G.write_raster(zone / "forest_mask.tif", [masque], G.X0_DEFAUT, G.Y0_DEFAUT, "uint16", ["value"])
    tmp = zone / "cohorts_init.parquet.tmp"
    lues, ecrites = filtrer_cohortes(cohortes, tmp, masque.reshape(-1))
    shutil.move(tmp, cohortes)
    zone_yml = zone / "zone.yml"
    texte = zone_yml.read_text(encoding="utf-8")
    ajout = f" ; part forestière réduite à {100 * part:g} % de {n} × {n} cellules (bench/m5/zone_foret.py)"
    zone_yml.write_text(texte.replace('"\n', ajout + '"\n') if 'reason: "' in texte else texte, encoding="utf-8")
    return {"cellules": n * n, "forestieres": int(masque.sum()), "lignes_lues": lues, "lignes_ecrites": ecrites}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Réduit une SER fictive à une part forestière (mission 093).")
    ap.add_argument("--zone", type=Path, required=True)
    ap.add_argument("--n", type=int, required=True, help="côté de la grille, en cellules")
    ap.add_argument("--part", type=float, required=True, help="part forestière, dans ]0 ; 1]")
    a = ap.parse_args(argv)
    if a.n < 1 or not 0.0 < a.part <= 1.0:
        print("zone_foret : N doit être au moins 1 et la part dans ]0 ; 1]", file=sys.stderr)
        return 2
    try:
        r = reduire(a.zone, a.n, a.part)
    except (FileNotFoundError, ValueError) as e:
        print(f"zone_foret : {e}", file=sys.stderr)
        return 2
    print(f"zone_foret : {r['forestieres']} cellules forestières sur {r['cellules']} "
          f"({100 * r['forestieres'] / r['cellules']:.2f} %) ; cohortes {r['lignes_lues']} -> {r['lignes_ecrites']} lignes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
