"""Tests unitaires de `report` (mission 095) : rapport_hauteur.html et rapport_simulation.html sur une mini-zone écrite ici.

Toutes les valeurs sont écrites à la main dans ce fichier (aucune ne vient de simulate ni d'une source écologique) : un
cas au-dessus du plafond connu doit tomber dans le rapport à la bonne cellule, la bonne année, avec la bonne hauteur et
le bon plafond ; une sortie absente donne « non disponible », jamais une valeur. Le validateur appelé est le vrai.
La racine du projet (SYLVIGENESE_ROOT) est un dossier temporaire : le dépôt n'est jamais écrit.
Coordonnées : EPSG:2154, x vers l'est puis y vers le nord, en mètres ; cell_id = ligne × 3 + colonne depuis le coin nord-ouest.
"""

import csv
import hashlib
import json
import re
import shutil
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest
import rasterio
import yaml
from rasterio.transform import from_origin

from sylvigenese import report
from sylvigenese.common import ModuleError

ROOT = Path(__file__).resolve().parents[2]
X0, Y0, RES = 700_000.0, 6_501_000.0, 25.0     # coin nord-ouest de la grille de 3 colonnes × 2 lignes
CAP = 20.0                                      # plafond de toutes les cellules sauf la 2 (30 m)
H0 = np.array([[25.0, 18.0, 28.0], [-9999.0, 22.0, 20.0]])     # cellule 5 : hauteur = plafond (pas un dépassement)
CAPS = np.array([[CAP, CAP, 30.0], [CAP, CAP, CAP]])
FLAGS = [  # (année, entité, sorte, valeur)
    (2022, "0", "hdom_au_dessus_du_plafond", 25.0), (2022, "4", "hdom_au_dessus_du_plafond", 22.0),
    (2023, "0", "hdom_au_dessus_du_plafond", 24.5), (2023, "1", "hdom_au_dessus_du_plafond", 21.0),
    (2023, "A", "dh_arbre_mis_a_zero", 0.8), (2023, "Z", "dh_arbre_mis_a_zero", 0.5),
    (2023, "2", "trouee_sans_recrue", 0.0), (2022, "mini", "semis_non_simules", None),
    (2023, "mini", "total_trouees_sans_recrue", 1.0),
]


def centre(cell: int) -> tuple[float, float]:
    row, col = divmod(cell, 3)
    return X0 + (col + 0.5) * RES, Y0 - (row + 0.5) * RES


def write_raster(path: Path, data: np.ndarray, dtype: str, nodata) -> None:
    with rasterio.open(path, "w", driver="GTiff", width=3, height=2, count=1, dtype=dtype, crs="EPSG:2154", nodata=nodata,
                       transform=from_origin(X0, Y0, RES, RES)) as dst:
        dst.write(data.astype(dtype), 1)


def cell_rows(year: int) -> list[dict]:
    rows = {  # (cellule, essence, surface terrière m2/ha)
        2022: [(0, "09", 10.0), (0, "61", 20.0), (4, "62", 15.0), (1, "09", 5.0), (2, "09", 7.0)],
        2023: [(0, "09", 12.0), (0, "61", 12.0), (1, "09", 5.0), (4, "62", 15.0)],   # cellule 0 : égalité, le plus petit code
    }[year]
    return [{"cell_id": c, "year": year, "species": sp, "basal_area_m2_ha": g, "h_dom_m": 20.0} for c, sp, g in rows]


@pytest.fixture
def mini(tmp_path, monkeypatch):
    root = tmp_path / "racine"
    zone = root / "data" / "zone_essai"
    (zone / "params").mkdir(parents=True)
    write_raster(zone / "grid.tif", np.array([[0, 1, 2], [65535, 4, 5]]), "uint16", 65535)
    write_raster(zone / "h0.tif", H0, "float32", -9999.0)
    write_raster(zone / "site_potential.tif", CAPS, "float32", -9999.0)
    config = tmp_path / "config.yml"
    content = yaml.safe_load((ROOT / "config.yml").read_text(encoding="utf-8"))
    content["zone"] = "zone_essai"
    content["simulate"] = {"level": "massif", "seed": 1, "t0": 2022, "years": 1}
    config.write_text(yaml.safe_dump(content), encoding="utf-8")
    sim = zone / "sim"
    for year in (2022, 2023):
        (sim / "cells" / f"year={year}").mkdir(parents=True)
        pq.write_table(pa.Table.from_pylist(cell_rows(year)), sim / "cells" / f"year={year}" / "part-00000.parquet")
        x, y = centre(0)
        trees = [{"tree_id": "A", "species": "61", "x": x, "y": y, "h": 24.0, "status": "alive"}]
        (sim / "trees" / f"year={year}").mkdir(parents=True)
        pq.write_table(pa.Table.from_pylist(trees), sim / "trees" / f"year={year}" / "part-00000.parquet")
    flags = [{"year": y, "entity": e, "kind": k, "message": f"message de {k}", "value": v} for y, e, k, v in FLAGS]
    pq.write_table(pa.Table.from_pylist(flags), sim / "flags.parquet")
    run = {"schema_version": 1, "release": "v2026.11.21", "level": "massif", "seed": 1, "t0": 2022, "years": 1, "threads": 1,
           "memory_estimate_bytes": 1000, "duration_s": 0.5, "config_sha256": hashlib.sha256(config.read_bytes()).hexdigest(),
           "zeroed_values": 7, "provisional_share": 1.0, "domain_outputs": {"d130": {"below": 2, "above": 3}},
           "cells_at_height_ceiling": 4, "trees_dh_set_to_zero": 2, "edge_disks": 0, "mixed_cells": 1, "recruits": 5,
           "deaths": 2}
    (sim / "run.json").write_text(json.dumps(run), encoding="utf-8")
    pq.write_table(pa.Table.from_pylist([
        {"species": "09", "species_group": "", "model": "growth_gam", "term": "intercept", "value": 1.0, "provisoire": True,
         "source": "essai"},
        {"species": "09", "species_group": "", "model": "growth_gam", "term": "k", "value": 2.0, "provisoire": False,
         "source": "essai"}]), zone / "params" / "allometry.parquet")
    monkeypatch.chdir(ROOT)
    monkeypatch.setenv("SYLVIGENESE_ROOT", str(root))
    monkeypatch.delenv("SYLVIGENESE_VALIDATE", raising=False)
    return {"zone": zone, "config": config, "sim": sim, "run": run}


def go(mini) -> int:
    return report.main(["--config", str(mini["config"])])


def read(mini, name: str) -> str:
    return (mini["zone"] / name).read_text(encoding="utf-8")


def cases(mini) -> list[dict]:
    with (mini["zone"] / "rapport_hauteur_cas.csv").open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def test_cas_a_t0_a_la_bonne_cellule_avec_sa_hauteur_et_son_plafond(mini):
    assert go(mini) == 0
    t0 = {c["cell_id"]: c for c in cases(mini) if c["cas"] == "t0_mnh"}
    assert set(t0) == {"0", "4"}, "cellule 5 : hauteur égale au plafond, cellule 3 sans grille : jamais signalées"
    assert (t0["0"]["annee"], t0["0"]["essence"], t0["0"]["hauteur_m"], t0["0"]["plafond_m"], t0["0"]["ecart_m"]) == \
           ("2022", "61", "25.000", "20.000", "5.000")
    assert (t0["4"]["essence"], t0["4"]["ecart_m"]) == ("62", "2.000")
    assert (float(t0["0"]["x_est"]), float(t0["0"]["y_nord"])) == centre(0)
    page = read(mini, "rapport_hauteur.html")
    assert '<span data-compte="cas_t0">2</span>' in page
    assert '<tr><td>0</td><td>700012,5</td><td>6500987,5</td><td>2022</td><td class="t">61</td><td>25,00</td><td>20,00</td><td>5,00</td></tr>' in page


def test_cas_de_simulation_a_la_bonne_cellule_et_a_la_bonne_annee(mini):
    assert go(mini) == 0
    sim = [c for c in cases(mini) if c["cas"] == "simulation_cellule"]
    assert {(c["cell_id"], c["annee"]) for c in sim} == {("0", "2023"), ("1", "2023")}, "les signalements de t0 ne sont pas répétés"
    a = next(c for c in sim if c["cell_id"] == "0")
    assert (a["hauteur_m"], a["plafond_m"], a["ecart_m"], a["essence"]) == ("24.500", "20.000", "4.500", "09"), \
        "égalité de surface terrière : le plus petit code d'essence"
    assert next(c for c in sim if c["cell_id"] == "1")["ecart_m"] == "1.000"
    page = read(mini, "rapport_hauteur.html")
    assert '<span data-compte="cas_simulation_cellules">2</span>' in page


def test_hausse_d_arbre_mise_a_zero_retrouve_sa_cellule_et_celle_qui_manque_est_dite(mini):
    assert go(mini) == 0
    trees = {c["tree_id"]: c for c in cases(mini) if c["cas"] == "simulation_arbre"}
    a = trees["A"]
    assert (a["cell_id"], a["annee"], a["essence"], a["hauteur_m"], a["plafond_m"], a["ecart_m"], a["part_f_rel_d"]) == \
           ("0", "2023", "61", "24.000", "20.000", "4.000", "0.8000")
    z = trees["Z"]
    assert z["cell_id"] == z["essence"] == z["hauteur_m"] == z["plafond_m"] == z["ecart_m"] == "non disponible"
    page = read(mini, "rapport_hauteur.html")
    assert "non disponible" in page and "n'est pas dans sim/trees de l'année du signalement" in page


def test_phrase_du_brief_et_hauteur_jamais_corrigee(mini):
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    assert "n'est pas corrigée" in page and "met en cause soit la potentialité, soit l'essence attribuée" in page
    assert "http://" not in page and "https://" not in page, "HTML autonome"


def test_controle_croise_avec_run_json_dit_ecart_quand_il_y_en_a(mini, capsys):
    assert go(mini) == 0
    assert "(égal)" in read(mini, "rapport_hauteur.html")
    assert "ÉCART" not in capsys.readouterr().err, "aucun écart : rien à dire sur la sortie d'erreur"
    run = dict(mini["run"], cells_at_height_ceiling=9)
    (mini["sim"] / "run.json").write_text(json.dumps(run), encoding="utf-8")
    assert go(mini) == 0, "un écart ne change pas le code de sortie"
    assert "(ÉCART)" in read(mini, "rapport_hauteur.html")
    err = capsys.readouterr().err
    assert "ÉCART de recoupement" in err and "cells_at_height_ceiling" in err and "9" in err
    assert "[report]" in err


def test_essence_attribuee_dite_a_t0_comme_en_simulation(mini):
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    t0_section = page.split("À t0 : hauteur observée (MNH) au-dessus du plafond</h2>")[1].split("<h2>")[0]
    assert "plus forte surface terrière" in t0_section and "plus petit code" in t0_section


def test_compte_des_hausses_mises_a_zero_recoupe_avec_flags(mini):
    assert go(mini) == 0
    assert "<code>trees_dh_set_to_zero</code> de run.json : 2 (égal)" in read(mini, "rapport_hauteur.html")
    sim = read(mini, "rapport_simulation.html")
    assert "dh_arbre_mis_a_zero : lignes de flags.parquet et trees_dh_set_to_zero de run.json" in sim
    run = dict(mini["run"], trees_dh_set_to_zero=5)
    (mini["sim"] / "run.json").write_text(json.dumps(run), encoding="utf-8")
    assert go(mini) == 0
    assert "<code>trees_dh_set_to_zero</code> de run.json : 5 (ÉCART)" in read(mini, "rapport_hauteur.html")
    assert "ÉCART" in read(mini, "rapport_simulation.html")


def test_ancien_run_json_sans_le_compte_des_hausses_dit_non_disponible(mini):
    run = {k: v for k, v in mini["run"].items() if k != "trees_dh_set_to_zero"}
    (mini["sim"] / "run.json").write_text(json.dumps(run), encoding="utf-8")
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    assert "<code>trees_dh_set_to_zero</code> de run.json : non disponible" in page
    assert "trees_dh_set_to_zero de run.json" in read(mini, "rapport_simulation.html")
    assert "non disponible (absent de ce run.json)" in read(mini, "rapport_simulation.html")


def test_sans_flags_aucun_chiffre_invente(mini):
    (mini["sim"] / "flags.parquet").unlink()
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    assert "sim/flags.parquet absent" in page and 'data-compte="cas_simulation_cellules"' not in page
    assert [c for c in cases(mini) if c["cas"] != "t0_mnh"] == []
    assert "non disponible" in read(mini, "rapport_simulation.html")


def test_sans_h0_les_cas_a_t0_sont_non_disponibles(mini):
    (mini["zone"] / "h0.tif").unlink()
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    assert "h0.tif absent de la zone" in page and 'data-compte="cas_t0"' not in page
    assert [c for c in cases(mini) if c["cas"] == "t0_mnh"] == []


def test_sans_sim_cells_pas_d_essence_inventee(mini):
    shutil.rmtree(mini["sim"] / "cells")
    assert go(mini) == 0
    assert {c["essence"] for c in cases(mini) if c["cas"] != "simulation_arbre"} == {"non disponible"}
    assert "sim/cells absent" in read(mini, "rapport_hauteur.html")


def test_rapport_de_simulation_compte_chaque_sorte_et_les_valeurs_a_zero(mini):
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert '<span data-compte="zeroed_values">7</span>' in page
    assert '<span data-compte="flags_hdom_au_dessus_du_plafond">4</span>' in page
    assert '<span data-compte="flags_dh_arbre_mis_a_zero">2</span>' in page
    assert "v2026.11.21" in page and "message de semis_non_simules" in page
    assert "<li>trouee_sans_recrue : 1 ligne" not in page
    assert "cells_at_height_ceiling" in page and "trouee_sans_recrue : lignes et total_trouees_sans_recrue" in page


def test_rapport_de_simulation_sans_release_le_dit(mini):
    run = {k: v for k, v in mini["run"].items() if k != "release"}
    (mini["sim"] / "run.json").write_text(json.dumps(run), encoding="utf-8")
    assert go(mini) == 0
    assert "non disponible (run.json sans la clé release" in read(mini, "rapport_simulation.html")


def test_part_des_parametres_provisoires_et_leur_liste(mini):
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert '<span data-compte="params_provisoires">1</span>' in page and '<span data-compte="params_lignes">2</span>' in page
    assert "50,0 %" in page
    with (mini["zone"] / "rapport_simulation_provisoires.csv").open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    assert rows == [{"fichier": "allometry.parquet", "essence": "09", "modele": "growth_gam", "terme": "intercept",
                     "source": "essai"}]
    assert "assets.models" in page, "config.yml : les blocs provisoire: true sont listés"


def test_fichier_de_params_sans_colonne_provisoire_est_dit_non_decompte(mini):
    (mini["zone"] / "params" / "autre.csv").write_text("a,b\n1,2\n", encoding="utf-8")
    assert go(mini) == 0
    assert "pas de colonne `provisoire`" in read(mini, "rapport_simulation.html")


def test_rejeu_identique_a_l_octet_pres(mini):
    assert go(mini) == 0
    names = ("rapport_hauteur.html", "rapport_hauteur_cas.csv", "rapport_simulation.html", "rapport_simulation_provisoires.csv")
    first = {n: (mini["zone"] / n).read_bytes() for n in names}
    assert go(mini) == 0
    assert {n: (mini["zone"] / n).read_bytes() for n in names} == first
    assert not (mini["zone"] / report.STAGING).exists()


def test_sans_sim_refus_code_2_et_rien_publie(mini):
    shutil.rmtree(mini["sim"])
    assert go(mini) == 2
    assert not (mini["zone"] / "rapport_hauteur.html").exists()


def test_config_d_un_autre_run_refusee_et_rapports_precedents_intacts(mini):
    assert go(mini) == 0
    before = (mini["zone"] / "rapport_hauteur.html").read_bytes()
    mini["config"].write_text(mini["config"].read_text(encoding="utf-8") + "\n# modifié\n", encoding="utf-8")
    with pytest.raises(ModuleError, match="sha256"):
        report.run_report(mini["config"])
    assert go(mini) == 2
    assert (mini["zone"] / "rapport_hauteur.html").read_bytes() == before


def test_validation_refuse_un_compte_qui_differe(tmp_path):
    (tmp_path / "rapport_hauteur.html").write_text(
        '<html><body><span data-compte="cas_t0">3</span></body></html>', encoding="utf-8")
    with pytest.raises(ModuleError, match="cas_t0 vaut 3"):
        report.validate_written(tmp_path, {"rapport_hauteur.html": {"cas_t0": 2}}, {})
    with pytest.raises(ModuleError, match="ressource en ligne|n'a pas été écrit"):
        (tmp_path / "x.html").write_text('<html><img src="https://exemple.org/a.png"></html>', encoding="utf-8")
        report.validate_written(tmp_path, {"x.html": {}}, {})


def test_plus_de_lignes_que_le_plafond_html_la_liste_complete_reste_dans_le_csv(mini, monkeypatch):
    monkeypatch.setattr(report, "MAX_HTML_ROWS", 1)
    assert go(mini) == 0
    page = read(mini, "rapport_hauteur.html")
    assert re.search(r"montre les 1 premiers des 2 cas", page)
    assert len([c for c in cases(mini) if c["cas"] == "t0_mnh"]) == 2
