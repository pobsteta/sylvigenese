"""Procédure de lancement de C20 (mission 223, reprise 3 ; docs/plans/c20-catalogue-de-dalles.md) : le config de
docs/plans/c20-config.yml, instancié sur une petite SER fictive, est valide et va à son terme avec la commande de la
procédure (depuis la racine du dépôt) ; le plancher de 60 Go libres du niveau SER par dalles vient du chargement des entrées
(`--disque-libre` simule la place libre : le plancher lu est refusé à 1 Mo, 59 Go ; accepté à 61 Go)."""
import json
import re

import helpers_m5 as H

MODELE = H.ROOT / "docs" / "plans" / "c20-config.yml"


def _config_c20(zdir, nom):
    texte = MODELE.read_text(encoding="utf-8")
    for avant, apres in [("<zone C20>", nom), ("<t0>", str(H.T0)), ("threads: 8", "threads: 1"),
                         ("tiling_cells: 2048 ", "tiling_cells: 16 "), ("years: 100 ", "years: 1 "), ("write_step: 10 ", "write_step: 1 ")]:
        assert avant in texte, avant
        texte = texte.replace(avant, apres)
    assert not re.search(r"<[^>]+>", texte.replace("<ce fichier>", "")), "marque à remplacer restante"
    cfg = zdir / "config_c20.yml"
    cfg.write_text(texte, encoding="utf-8")
    return cfg


def test_le_config_de_c20_est_valide_et_la_procedure_va_a_son_terme_sur_une_petite_zone():
    zdir, _ = H.zone_ser("m5_c20_procedure", 24, None)
    cfg = _config_c20(zdir, "m5_c20_procedure")
    v = H.run_validate("config", str(cfg))
    assert v.returncode == 0, H.queue(v)
    r = H.run_simulate("m5_c20_procedure", cfg, "--disque-libre", str(61_000_000_000))
    assert r.returncode == 0, H.queue(r)
    index = json.loads((zdir / "sim" / "catalogue.json").read_text(encoding="utf-8"))
    assert index["complete"] is True and index["tile_cells"] == 16
    assert not (zdir / "sim" / "etat_dalles").exists()


def test_le_plancher_de_60_go_du_niveau_ser_par_dalles_est_celui_du_chargement():
    zdir, _ = H.zone_ser("m5_c20_plancher", 24, None)
    cfg = _config_c20(zdir, "m5_c20_plancher")
    for libre in (1_000_000, 59_000_000_000):
        r = H.run_simulate("m5_c20_plancher", cfg, "--disque-libre", str(libre))
        assert r.returncode == 4, H.queue(r)
        assert "60 Go" in r.stderr and "rien n'est lancé" in r.stderr, H.queue(r)
        assert not (zdir / "sim").exists(), "sim/ existe après un refus"
