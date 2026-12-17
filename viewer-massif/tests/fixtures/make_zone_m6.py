#!/usr/bin/env python3
"""Zone d'essai SYNTHÉTIQUE des tests GUT de viewer-massif (mission 069). Écrit, à côté de ce script :

  zone_m6/              un bloc de 500 m (t_700000_6500000, 2022), quatre arbres aux extrémités nord, sud, est, ouest
                        (coordonnées asymétriques x != y), couvert herbacé 0,3 ; assets/trees/ : quatre .glb (09_young.glb
                        n'est dessiné par aucun arbre : c'est le modèle des semis du hêtre)
  zone_m6_sans_herbe/   la même, couvert herbacé et arbustif nuls (l'herbe d'une cellule à couvert nul est vide)
  zone_m6_stade_manquant/  la même plus un hêtre « young » : le hêtre (09) a des exemplaires aux stades mature et old
                        seulement, son stade young est dessiné par generique_feuillu.glb (mission 075, repli par stade)

Les .glb sont écrits ici, à la main (struct), INDÉPENDAMMENT de assets : des arbres géométriques (un tronc, une cime
penchée vers l'est et le NORD du générateur, donc vers +x et -z de glTF y-up), trois niveaux de détail par MSFT_lod, et deux primitives par niveau (matériaux `<fichier>_ecorce` puis `<fichier>_feuillage`,
contrat assets.tree_model, mission 084c).
Aucune valeur n'est écologique ; tout est marqué synthétique et provisoire. Un modèle GÉNÉRIQUE mesure 1 m de haut
et 1 m de rayon de houppier, comme ceux de `assets` (models.generic_model) : la vue les met à l'échelle (r, h, r). Le sol est un plan incliné
(z = 340 + 0,04 x + 0,10 y, relatif à l'origine du bloc) : l'interpolation bilinéaire y est exacte.

Écrit aussi `arbre_ecorce_feuillage.glb` (mission 085) : un arbre à deux primitives (écorce, feuillage), pour les tests de couleur.
Mission 110 : les modèles des exemplaires portent `extras.groupe` (contrat assets.tree_model 0.2) ; le hêtre (09) est
« feuillu » dans species.csv.
Mission 110 (relecture) : la vue lit la forme du feuillage dans le contrat ; les modèles des exemplaires (et
`arbre_ecorce_feuillage.glb`), qui déclarent `extras.feuillage.type` « cartes_couleur_unie », ont donc un feuillage en cartes
aux niveaux 0 et 1 et en croix de deux plans verticaux au niveau 2 (comme lod.py), à la place du cône ; tronc, H_REF, boîte
englobante et extras inchangés. Les génériques gardent leur houppier plein.

Usage : python3 make_zone_m6.py
"""
import json
import struct
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ORIGIN = {"x": 700000.0, "y": 6500000.0, "z": 340.0}
H_REF = 12.0
STAGE_OF = {"09": ("mature", "old"), "62": ("mature",)}
TREES = [  # tree_id, espèce, stade, x, y (relatifs à l'origine du bloc), h
    ("n01", "09", "mature", 260.0, 470.0, 12.0),
    ("s01", "09", "old", 240.0, 30.0, 12.0),
    ("e01", "62", "mature", 475.0, 230.0, 12.0),
    ("w01", "09", "mature", 25.0, 270.0, 12.0),
]


def sol(x, y):
    return 0.04 * x + 0.10 * y


def ring(y, r, n=6, cx=0.0, cz=0.0):
    return [(cx + r * np.cos(2 * np.pi * k / n), y, cz + r * np.sin(2 * np.pi * k / n)) for k in range(n)]


def mesh_tree(sides, with_crown=True):
    """Tronc (prisme) de y = 0 à 4 m, cime (cône) de 4 à H_REF penchée vers +x et -z (nord du générateur)."""
    pos, idx = [], []

    def tube(rings):
        base = len(pos)
        for r in rings:
            pos.extend(r)
        n = len(rings[0])
        for a in range(len(rings) - 1):
            for k in range(n):
                p, q = base + a * n + k, base + a * n + (k + 1) % n
                pos_next = n
                idx.extend([p, q, p + pos_next, q, q + pos_next, p + pos_next])
    tube([ring(0.0, 0.25, sides), ring(4.0, 0.2, sides)])
    if with_crown:
        top = len(pos)
        pos.append((2.0, H_REF, -2.0))               # sommet décalé : est (+x) et nord (-z)
        tube([ring(4.0, 2.0, sides, 1.0, -1.0), ring(4.001, 2.0, sides, 1.0, -1.0)])
        # fermer vers le sommet
        base = len(pos) - sides
        for k in range(sides):
            idx.extend([base + k, base + (k + 1) % sides, top])
    return np.array(pos, dtype="<f4"), np.array(idx, dtype="<u4")


GENERIC_SCALE = np.array([0.5, 1.0 / H_REF, 0.5], dtype="<f4")     # cime de 2 m de rayon et 12 m de haut -> 1 m et 1 m


def two_surfaces(sides):
    """Les deux surfaces d'un niveau, comme celles de `assets` (lod.py BARK puis FOLIAGE) : le tronc seul (écorce), puis la
    cime seule (feuillage : la cime sans les deux anneaux du tronc)."""
    bark = mesh_tree(sides, False)
    pos, idx = mesh_tree(sides, True)
    keep = np.arange(len(pos)) >= sides * 2
    remap = np.cumsum(keep) - 1
    tri = idx.reshape(-1, 3)
    tri = tri[keep[tri].all(axis=1)]
    return [bark, (pos[keep], remap[tri].reshape(-1).astype("<u4"))]


APEX = np.array([2.0, H_REF, -2.0])   # sommet de la cime (mesh_tree)
TOP_HALF_WIDTH_M = 0.05                # demi-largeur du haut d'une carte ou d'un plan, au sommet (le haut garde son étendue)


def _quads(quads):
    """Quadrilatères séparés (4 sommets, triangles (0, 1, 2) et (0, 2, 3), comme lod.py card_mesh) : (positions, indices)."""
    pos = np.array([v for q in quads for v in q], dtype="<f4")
    idx = np.array([4 * k + i for k in range(len(quads)) for i in (0, 1, 2, 0, 2, 3)], dtype="<u4")
    return pos, idx


def card_foliage(sides):
    """Feuillage en CARTES (contrat assets.tree_model, extras.feuillage.type « cartes_couleur_unie » ; mission 110, relecture) :
    une carte par côté de l'ancien cône, bord bas horizontal sur la corde entre deux points du cercle de base, haut au sommet.
    Mêmes extrémités que l'ancien cône (cercle de base et sommet) : même boîte englobante."""
    base = np.array(ring(4.0, 2.0, sides, 1.0, -1.0))
    quads = []
    for k in range(sides):
        b1, b2 = base[k], base[(k + 1) % sides]
        d = (b2 - b1) / np.linalg.norm(b2 - b1)
        quads.append([b1, b2, APEX + TOP_HALF_WIDTH_M * d, APEX - TOP_HALF_WIDTH_M * d])
    return _quads(quads)


def cross_foliage(sides):
    """LOD2 en CROIX de deux plans verticaux (comme lod.py crown_level), sur la boîte englobante de l'ancien cône de `sides`
    côtés : un plan suivant x (à z = -1, axe de la cime), un plan suivant z (à x = 1)."""
    base = np.array(ring(4.0, 2.0, sides, 1.0, -1.0))
    (x0, z0), (x1, z1) = base[:, [0, 2]].min(axis=0), base[:, [0, 2]].max(axis=0)
    w = TOP_HALF_WIDTH_M
    plane_x = [[x0, 4.0, -1.0], [x1, 4.0, -1.0], [APEX[0] + w, H_REF, -1.0], [APEX[0] - w, H_REF, -1.0]]
    plane_z = [[1.0, 4.0, z0], [1.0, 4.0, z1], [1.0, H_REF, APEX[2] + w], [1.0, H_REF, APEX[2] - w]]
    return _quads([plane_x, plane_z])


def exemplar_levels():
    """Les trois niveaux d'un modèle d'exemplaire : le tronc de mesh_tree, des cartes aux niveaux 0 et 1, une croix au niveau 2."""
    return [[mesh_tree(6, False), card_foliage(6)], [mesh_tree(4, False), card_foliage(4)], [mesh_tree(3, False), cross_foliage(3)]]


def write_model(path, stem, levels, extras, generator):
    """Écrit un .glb de trois niveaux (`levels` : trois listes de deux surfaces) selon le contrat assets.tree_model : deux
    primitives par niveau, la première au matériau `<stem>_ecorce`, la seconde au matériau `<stem>_feuillage` (mission 084c ;
    models.py de assets écrit `<fichier>_<primitive>`). Jamais une primitive sans matériau nommé."""
    buf = bytearray()
    views, accs, meshes = [], [], []
    for surfaces in levels:
        prims = []
        for material, (pos, idx) in enumerate(surfaces):
            for arr, target, comp, typ in ((pos, 34962, 5126, "VEC3"), (idx, 34963, 5125, "SCALAR")):
                off = len(buf)
                buf.extend(arr.tobytes())
                while len(buf) % 4:
                    buf.append(0)
                views.append({"buffer": 0, "byteOffset": off, "byteLength": arr.nbytes, "target": target})
                acc = {"bufferView": len(views) - 1, "componentType": comp, "count": int(arr.size // (3 if typ == "VEC3" else 1)),
                       "type": typ}
                if typ == "VEC3":
                    acc["min"], acc["max"] = pos.min(axis=0).tolist(), pos.max(axis=0).tolist()
                accs.append(acc)
            prims.append({"attributes": {"POSITION": len(accs) - 2}, "indices": len(accs) - 1, "material": material, "mode": 4})
        meshes.append({"primitives": prims})
    gltf = {
        "asset": {"version": "2.0", "generator": generator},
        "extensionsUsed": ["MSFT_lod"], "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "extensions": {"MSFT_lod": {"ids": [1, 2]}}, "extras": {"MSFT_screencoverage": [0.30, 0.05, 0.005]}},
                  {"mesh": 1}, {"mesh": 2}],
        "materials": [{"name": f"{stem}_{role}", "doubleSided": True, "pbrMetallicRoughness": {"baseColorFactor": [0.5, 0.5, 0.5, 1.0]}}
                      for role in ("ecorce", "feuillage")],
        "meshes": meshes, "accessors": accs, "bufferViews": views, "buffers": [{"byteLength": len(buf)}],
        "extras": extras,
    }
    js = json.dumps(gltf, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = bytes(buf) + b"\0" * (-len(buf) % 4)
    total = 12 + 8 + len(js) + 8 + len(body)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(struct.pack("<III", 0x46546C67, 2, total) + struct.pack("<II", len(js), 0x4E4F534A) + js
                     + struct.pack("<II", len(body), 0x004E4942) + body)


def write_glb(path, species, stage, generic=None):
    """`generic` : None (modèle d'un exemplaire) ou le groupe (`feuillu`, `resineux`) d'un modèle générique de 1 m x 1 m."""
    if generic:   # houppier plein (cône), comme models.generic_model
        levels = [[((pos * GENERIC_SCALE).astype("<f4"), idx) for pos, idx in surfaces]
                  for surfaces in [two_surfaces(6), two_surfaces(4), two_surfaces(3)]]
    else:         # modèle du générateur : cartes, puis croix au LOD2 (contrat ; mission 110, relecture)
        levels = exemplar_levels()
    extras = ({"generique": True, "groupe": generic, "provisoire": True, "synthetique": True} if generic else
              {"species": species, "stage": stage, "source_commit": "0000000",
               "essence_generateur": "Fagus_sylvatica", "groupe": "feuillu", "D_cm": 30.0, "H_m": H_REF, "hbh_m": 6.0, "Rh_m": 3.0,
               "b_cible": 1.0, "graine": 1, "H_ref_m": H_REF, "rayon_houppier_ref_m": 2.0,
               "provisoire": True, "synthetique": True,
               "feuillage": {"type": "cartes_couleur_unie", "couleur": "#4f7a32"}})
    write_model(path, path.stem, levels, extras, "make_zone_m6.py (fixture synthetique, mission 069 ; deux surfaces, mission 084c)")


def write_two_surface_glb(path):
    """Un arbre à DEUX primitives par niveau, comme ceux de `assets` : « arbre_ecorce » (le tronc) puis « arbre_feuillage »
    (la cime), deux matériaux nommés (mission 085 : le bois et le feuillage prennent des couleurs distinctes)."""
    extras = {"species": "09", "stage": "mature", "groupe": "feuillu", "provisoire": True, "synthetique": True,
              "feuillage": {"type": "cartes_couleur_unie", "couleur": "#4f7a32"}}
    write_model(path, "arbre", exemplar_levels(), extras,
                "make_zone_m6.py (fixture synthetique, mission 085)")


def write_zone(name, herb, shrub, missing_stage=False):
    zone = HERE / name
    files = [("09", "mature", None), ("09", "old", None), ("62", "mature", "resineux")]
    trees = list(TREES)
    stage_models = [{"species": "09", "stage": "mature", "file": "09_mature.glb", "kind": "own"},
                    {"species": "09", "stage": "old", "file": "09_old.glb", "kind": "own"},
                    {"species": "62", "stage": "mature", "file": "generique_resineux.glb", "kind": "generic"}]
    if not missing_stage:   # le modèle des semis (stade young) du hêtre : un exemplaire, dit par l'index comme tout autre
        files.append(("09", "young", None))
        stage_models.insert(2, {"species": "09", "stage": "young", "file": "09_young.glb", "kind": "own"})
    if missing_stage:   # un hêtre jeune : pas d'exemplaire 09_young, le générique feuillu le dessine (kind generic dans l'index)
        files.append(("09", "young", "feuillu"))
        trees.append(("y01", "09", "young", 100.0, 100.0, 3.0))
        stage_models.insert(2, {"species": "09", "stage": "young", "file": "generique_feuillu.glb", "kind": "generic"})
    for sp, st, gen in files:
        stem = f"generique_{gen}" if gen else f"{sp}_{st}"
        write_glb(zone / "assets" / "trees" / (stem + ".glb"), sp, st, generic=gen)
    n, pas = 25, 20.0   # grille de 20 m (ADR 0009) : 25 cellules par bloc de 500 m
    ground = [340.0 + sol(pas / 2 + pas * c, 500.0 - pas / 2 - pas * r) for r in range(n) for c in range(n)]   # ligne 0 au nord
    cells = [{"cell_id": r * n + c, "x": pas / 2 + pas * c, "y": 500.0 - pas / 2 - pas * r, "biome": "type_frais_futaie_fictive_mature",
              "biome_provisoire": True, "herb_cover": herb, "shrub_cover": shrub} for r in range(n) for c in range(n)]
    block = {
        "schema_version": 2, "block_id": "t_700000_6500000", "year": 2022, "crs": "EPSG:2154", "vertical_datum": "NGF-IGN69",
        "origin": ORIGIN,
        "trees": [{"tree_id": i, "species": sp, "stage": st, "x": x, "y": y, "z": sol(x, y), "h": h, "d130": 30.0, "hcb": 5.0, "cw": 4.0}
                  for i, sp, st, x, y, h in trees],
        "ground": {"resolution_m": int(pas), "nx": n, "ny": n, "z": ground},
        "cells": cells, "seedlings_simulated": False,
        "mentions": ["trajectoire technique, non validée écologiquement", "jeu fictif : valeurs synthétiques",
                     "modèle générique employé pour l'essence 62 (aucun exemplaire)",
                     "gibier, sous-bois et fructification non simulés"]
                    + (["essence 09 : stade young sans exemplaire, modèle générique feuillu"] if missing_stage else []),
        "provisoire": True,
    }
    index = {
        "schema_version": 1, "zone": name, "fictive": True, "crs": "EPSG:2154", "vertical_datum": "NGF-IGN69", "source": "trees_init",
        "block_size_m": 500, "provisoire": True,
        "notes": ["trajectoire technique, non validée écologiquement", "jeu fictif : valeurs synthétiques",
                  "%d arbre(s) dessiné(s) par un modèle générique" % (2 if missing_stage else 1)],
        "models": [{"species": "09", "model": "09", "kind": "own"}, {"species": "62", "model": "generique_resineux", "kind": "generic"}],
        "stage_models": stage_models,
        "years": [{"year": 2022, "trees": len(trees), "trees_by_kind": {"own": 3, "alias": 0, "generic": len(trees) - 3},
                   "blocks": [{"block_id": "t_700000_6500000", "file": "2022/t_700000_6500000.json",
                               "sw": {"x": 700000.0, "y": 6500000.0}, "size_m": 500, "trees": len(trees)}]}],
    }
    (zone / "massif" / "2022").mkdir(parents=True, exist_ok=True)
    (zone / "massif" / "index.json").write_text(json.dumps(index, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    (zone / "massif" / "2022" / "t_700000_6500000.json").write_text(json.dumps(block, separators=(",", ":"), ensure_ascii=False) + "\n", encoding="utf-8")
    (zone / "zone.yml").write_text("schema_version: 1\nfictive: true\nreason: zone d'essai synthétique des tests GUT de M6a (mission 069)\n", encoding="utf-8")


if __name__ == "__main__":
    write_zone("zone_m6", 0.3, 0.15)
    write_zone("zone_m6_sans_herbe", 0.0, 0.0)
    write_zone("zone_m6_stade_manquant", 0.3, 0.15, missing_stage=True)
    write_two_surface_glb(HERE / "arbre_ecorce_feuillage.glb")
    print("ok")
