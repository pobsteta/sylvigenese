"""report (mission 095), de bout en bout sur le jeu fictif : `make report` après la chaîne et simulate sur 5 ans (zone
`post_base` de conftest.py), puis les deux rapports comparés à un recalcul écrit ici depuis les fichiers bruts
(rasters, sim/flags.parquet, sim/cells, sim/run.json), sans lire le code de report.

Cas connu du jeu fictif (tests/fixtures/zone_fictive/README.md) : le peuplement S03 (essence 62, 36 m) est au-dessus de
son plafond ; son centre (500 ; 750 m locaux) est la cellule 420 (ligne 10, colonne 20 de 40). Le plafond est lu dans
site_potential.tif de la zone (celui de la chaîne, pas le h_pot unique des entrées).
"""
import csv
import json
import re

import numpy as np
import pyarrow.compute as pc
import pyarrow.parquet as pq
import rasterio

import helpers_post as P

H = P.H
NA = "non disponible"


def make_report(base) -> None:
    if "report" not in base:
        base["report"] = H.run_make("report", zone=base["name"], config=base["config"])
    assert base["report"].returncode == 0, f"make report en échec :\n{P.queue(base['report'])}"


def lignes(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def raster(zdir, name):
    with rasterio.open(zdir / name) as src:
        data = src.read(1).astype("float64")
        if src.nodata is not None:
            data[data == src.nodata] = np.nan
        return data, src


def test_les_quatre_fichiers_sont_ecrits_a_la_racine_de_la_zone(base, base_dir):
    make_report(base)
    for name in ("rapport_hauteur.html", "rapport_hauteur_cas.csv", "rapport_simulation.html",
                 "rapport_simulation_provisoires.csv"):
        assert (base_dir / name).is_file() and (base_dir / name).stat().st_size > 0, name
    for name in ("rapport_hauteur.html", "rapport_simulation.html"):
        brut = (base_dir / name).read_text(encoding="utf-8")
        assert "<html" in brut and "</html>" in brut and not re.search(r'(?:src|href)="https?://', brut), name


def test_cas_a_t0_egaux_au_recalcul_depuis_les_rasters(base, base_dir):
    make_report(base)
    h0, src = raster(base_dir, "h0.tif")
    cap, _ = raster(base_dir, "site_potential.tif")
    grid, gsrc = raster(base_dir, "grid.tif")
    over = np.isfinite(h0) & np.isfinite(cap) & np.isfinite(grid) & (h0 > cap)
    attendu = set(np.flatnonzero(over.ravel()).tolist())
    cas = {int(c["cell_id"]): c for c in lignes(base_dir / "rapport_hauteur_cas.csv") if c["cas"] == "t0_mnh"}
    assert set(cas) == attendu and attendu, "les cellules au-dessus du plafond à t0 diffèrent du recalcul"
    assert 420 in cas, "la cellule du centre de S03 (62, 36 m) doit être au-dessus du plafond"
    c = cas[420]
    assert c["annee"] == "2022"
    assert abs(float(c["plafond_m"]) - cap.ravel()[420]) < 1e-3 and abs(float(c["hauteur_m"]) - h0.ravel()[420]) < 1e-3
    assert float(c["hauteur_m"]) > float(c["plafond_m"])
    assert abs(float(c["ecart_m"]) - (float(c["hauteur_m"]) - float(c["plafond_m"]))) < 2e-3
    assert c["essence"] != NA
    page = (base_dir / "rapport_hauteur.html").read_text(encoding="utf-8")
    assert f'<span data-compte="cas_t0">{len(attendu)}</span>' in page


def test_cas_de_simulation_egaux_aux_signalements_et_a_run_json(base, base_dir):
    make_report(base)
    flags = pq.read_table(base_dir / "sim" / "flags.parquet").to_pylist()
    run = json.loads((base_dir / "sim" / "run.json").read_text(encoding="utf-8"))
    t0 = run["t0"]
    plafond = [f for f in flags if f["kind"] == "hdom_au_dessus_du_plafond"]
    assert len(plafond) == run["cells_at_height_ceiling"], "simulate : signalements et compte de run.json diffèrent"
    attendu = {(int(f["entity"]), f["year"]): f["value"] for f in plafond if f["year"] > t0}
    sim = {(int(c["cell_id"]), int(c["annee"])): c for c in lignes(base_dir / "rapport_hauteur_cas.csv")
           if c["cas"] == "simulation_cellule"}
    assert set(sim) == set(attendu) and attendu
    for key, valeur in attendu.items():
        assert abs(float(sim[key]["hauteur_m"]) - valeur) < 1e-3
        assert float(sim[key]["ecart_m"]) > 0, "un cas signalé est strictement au-dessus de son plafond"
    dh = [f for f in flags if f["kind"] == "dh_arbre_mis_a_zero"]
    arbres = [c for c in lignes(base_dir / "rapport_hauteur_cas.csv") if c["cas"] == "simulation_arbre"]
    assert len(arbres) == len(dh)
    assert len(dh) == run["trees_dh_set_to_zero"], "simulate : signalements et compte de run.json diffèrent (mission 097)"
    page = (base_dir / "rapport_hauteur.html").read_text(encoding="utf-8")
    assert f'<span data-compte="cas_simulation_cellules">{len(attendu)}</span>' in page
    assert f'<span data-compte="cas_simulation_arbres">{len(dh)}</span>' in page
    assert "(égal)" in page
    assert f"<code>trees_dh_set_to_zero</code> de run.json : {run['trees_dh_set_to_zero']} (égal)" in page
    assert "dh_arbre_mis_a_zero : lignes de flags.parquet et trees_dh_set_to_zero de run.json" in (
        base_dir / "rapport_simulation.html").read_text(encoding="utf-8")


def test_les_hauteurs_ne_sont_pas_corrigees_par_report(base, base_dir):
    make_report(base)
    # les sorties lues sont celles de simulate : report n'écrit ni sim/ ni les rasters
    assert P.hashes(base_dir) == base["entrees_apres"], "report a modifié une entrée ou une sortie de simulate"


def test_rapport_de_simulation_rend_les_comptes_de_run_json_et_de_flags(base, base_dir):
    make_report(base)
    page = (base_dir / "rapport_simulation.html").read_text(encoding="utf-8")
    run = json.loads((base_dir / "sim" / "run.json").read_text(encoding="utf-8"))
    assert f'<span data-compte="zeroed_values">{run["zeroed_values"]}</span>' in page
    flags = pq.read_table(base_dir / "sim" / "flags.parquet")
    for kind in sorted(set(flags["kind"].to_pylist())):
        n = pc.sum(pc.equal(flags["kind"], kind).cast("int64")).as_py()
        assert f'<span data-compte="flags_{kind}">{n}</span>' in page, kind
    assert run["release"] in page
    assert "provisoire" in page and "trouee_sans_recrue" in page


def test_part_provisoire_recalculee_depuis_params(base, base_dir):
    make_report(base)
    total = prov = 0
    for path in sorted((base_dir / "params").glob("*.parquet")):
        lignes_p = pq.read_table(path).to_pylist()
        if lignes_p and "provisoire" in lignes_p[0]:
            total += len(lignes_p)
            prov += sum(1 for r in lignes_p if r["provisoire"] is True)
    for path in sorted((base_dir / "params").glob("*.csv")):
        rows = lignes(path)
        if rows and "provisoire" in rows[0]:
            total += len(rows)
            prov += sum(1 for r in rows if r["provisoire"].strip().lower() == "true")
    page = (base_dir / "rapport_simulation.html").read_text(encoding="utf-8")
    assert f'<span data-compte="params_lignes">{total}</span>' in page and total > 0
    assert f'<span data-compte="params_provisoires">{prov}</span>' in page
    assert len(lignes(base_dir / "rapport_simulation_provisoires.csv")) == prov


def test_rejeu_identique(base, base_dir):
    make_report(base)
    noms = ("rapport_hauteur.html", "rapport_hauteur_cas.csv", "rapport_simulation.html", "rapport_simulation_provisoires.csv")
    avant = {n: (base_dir / n).read_bytes() for n in noms}
    second = H.run_make("report", zone=base["name"], config=base["config"])
    assert second.returncode == 0, P.queue(second)
    assert {n: (base_dir / n).read_bytes() for n in noms} == avant
