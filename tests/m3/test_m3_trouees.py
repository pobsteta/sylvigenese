"""M3a, trouées (décision de Pascal, 25/11/2026) : pas de recrue dans une cellule tant que sa hauteur dominante est
nulle ; le fait est compté et signalé ; la recolonisation des trouées viendra en M5 par les cohortes.

MISSION 108 (décision de Pascal du 30/11/2026) : seules les cellules forestières de forest_mask.tif sont simulées.
La trouée du jeu fictif est hors forêt : elle n'est plus simulée, ni signalée (aucun signalement
trouee_sans_recrue, pas de total) ; la règle de la trouée en forêt reste couverte par les tests Rust de simulate (pas.rs).

Le jeu fictif porte une trouée : 62 cellules dont h0.tif vaut 0, sans aucun arbre à t0 (S03, spec §5). Sans arbre,
sa H_dom n'avance pas (aucune essence ne la fait grandir) : elle reste nulle sur les 100 ans, donc aucune recrue ne
doit y naître, quelle que soit l'année. Le contrôle positif (des recrues naissent ailleurs, dans des cellules de
hauteur non nulle) est dans test_m3_chaine.py (« il y a des recrues ») et repris ici pour que le test discrimine.

Signalement : la sorte est tenue par simulate et DOCUMENTÉE dans contracts/tables/sim/flags.schema.json (champ
`kind`). Le test ne suppose aucun nom : il exige un signalement dont la sorte figure dans cette documentation et
dont le message dit en français qu'une recrue a été refusée parce que la hauteur dominante est nulle (mots « recrue »
et « trouée » ou « hauteur dominante »), et un décompte : soit une ligne par cellule en cause (toutes les cellules de
la trouée), soit un total (une valeur au moins égale au nombre de cellules de la trouée)."""
import json

import numpy as np
import pyarrow.parquet as pq
import pytest

import helpers_m3 as H

T0 = H.SIM_NOMINAL["t0"]
ANNEES = H.SIM_NOMINAL["years"]
SCHEMA_FLAGS = H.ROOT / "contracts" / "tables" / "sim" / "flags.schema.json"


@pytest.fixture(scope="module")
def trouee(grid):
    """cell_id des cellules à hauteur dominante nulle au départ (h0.tif = 0)."""
    h0 = grid.raster("h0")
    lig, col = np.nonzero(h0 == 0)
    ids = set((lig * grid.ncols + col).tolist())
    assert len(ids) >= 50, f"le jeu fictif n'a plus de trouée à h0 = 0 ({len(ids)} cellules)"
    return ids


def _cellule_de_recrue(tree_id: str) -> int:
    return int(H.RE_RECRUE.match(tree_id).group(1))


def test_la_trouee_est_sans_arbre_au_depart(init, grid, trouee):
    """Précondition : aucun arbre initial dans la trouée, sinon « H_dom nulle » ne dirait rien de ses arbres."""
    cid = set(grid.cell_id(init["x"], init["y"]).tolist())
    assert not (cid & trouee), f"{len(cid & trouee)} cellules de la trouée portent des arbres à t0"


def test_aucune_recrue_ne_nait_dans_une_cellule_de_hauteur_dominante_nulle(arbres, trouee):
    rec = np.unique(arbres["tree_id"][H.commence_par(arbres["tree_id"], "r")]).tolist()
    assert len(rec) > 100, "précondition : le jeu fictif doit recruter ailleurs que dans la trouée"
    en_trouee = [t for t in rec if _cellule_de_recrue(t) in trouee]
    assert not en_trouee, f"{len(en_trouee)} recrues nées dans la trouée (H_dom = 0), par exemple {en_trouee[:3]}"
    cellules = {_cellule_de_recrue(t) for t in rec}
    assert len(cellules) > 100, f"recrutement sur seulement {len(cellules)} cellules : test peu discriminant"


def test_aucun_arbre_ne_pousse_dans_la_trouee(arbres, grid, trouee):
    """Position des arbres de toutes les années (x est, y nord) : aucun dans une cellule de la trouée."""
    cid = grid.cell_id(arbres["x"], arbres["y"])
    dedans = np.isin(cid, np.array(sorted(trouee)))
    assert not dedans.any(), f"{int(dedans.sum())} lignes d'arbres dans la trouée, par exemple {arbres['tree_id'][dedans][:3].tolist()}"


@pytest.mark.parametrize("annee", [T0, T0 + 1, T0 + 50, T0 + ANNEES])
def test_les_cellules_de_la_trouee_restent_sans_tige(chaine, trouee, annee):
    c = H.read_year(chaine["dir"], "cells", annee)
    dedans = np.isin(c["cell_id"], np.array(sorted(trouee)))
    assert not (c["stems_ha"][dedans] > 0).any(), f"des tiges dans la trouée en {annee}"
    assert not (c["basal_area_m2_ha"][dedans] > 0).any(), f"de la surface terrière dans la trouée en {annee}"


def _sortes_documentees() -> str:
    schema = json.loads(SCHEMA_FLAGS.read_text(encoding="utf-8"))
    return next(f["description"] for f in schema["fields"] if f["name"] == "kind")


def test_la_trouee_hors_foret_n_est_plus_simulee_donc_pas_signalee(chaine, trouee, grid):
    """Mission 108 : la trouée du jeu fictif (h0 = 0) est hors de forest_mask.tif. Aucun signalement
    `trouee_sans_recrue` ni total ne la concerne ; la sorte reste documentée dans flags.schema.json."""
    t = H.Tab.from_arrow(pq.read_table(chaine["dir"] / "sim" / "flags.parquet"))
    doc = _sortes_documentees()
    for k in ("trouee_sans_recrue", "total_trouees_sans_recrue"):
        assert k in doc, f"sorte {k} non documentée dans flags.schema.json (champ kind)"
    foret = (grid.raster("forest_mask") == 1).ravel()
    assert not foret[sorted(trouee)].any(), "précondition : la trouée du jeu fictif est hors forêt"
    par = t.where(t["kind"] == "trouee_sans_recrue")
    dedans = [e for e in par["entity"].tolist() if str(e) in {str(c) for c in trouee}]
    assert not dedans, f"{len(dedans)} signalements de trouée sur des cellules hors forêt, ex. {dedans[:3]}"
    assert len(par) == 0, f"{len(par)} trouées signalées alors que le jeu n'a pas de cellule forestière à H_dom nulle"
    assert len(t.where(t["kind"] == "total_trouees_sans_recrue")) == 0


