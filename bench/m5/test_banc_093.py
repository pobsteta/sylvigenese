"""Tests des scripts de banc de la mission 093 : bench/m5/identite_fft.py, bench/m5/zone_foret.py et les options
--part-foret et SIMULATE_BIN de bench/m5/mesurer.sh.

    pytest bench/m5/test_banc_093.py

Les essais qui lancent le moteur utilisent le binaire de SIMULATE_BIN s'il est donné, sinon celui de
simulate/target/release/simulate ; un binaire absent est un échec, jamais un « skip » (règle de tests/m5). Les
zones d'essai sont sous data/ (hors dépôt) et effacées après chaque essai."""
from __future__ import annotations

import csv
import os
import stat
import subprocess
import sys
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest
import rasterio

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "bench" / "m5"))
sys.path.insert(0, str(RACINE / "tests" / "m5"))

import identite_fft as I  # noqa: E402
import zone_foret as F  # noqa: E402
import ser_fictive as G  # noqa: E402

BINAIRE = Path(os.environ.get("SIMULATE_BIN") or RACINE / "simulate" / "target" / "release" / "simulate")


# ------------------------------------------------------------------ zone_foret
def test_masque_foret_a_la_part_exacte_et_sans_tirage():
    for n, part in [(12, 0.38), (50, 0.5), (97, 0.1), (200, 0.38), (7, 1.0)]:
        m = F.masque_foret(n, part)
        assert m.shape == (n, n) and m.dtype == np.uint16
        assert int(m.sum()) == int(round(part * n * n)), (n, part)
        assert set(np.unique(m)) <= {0, 1}
        assert np.array_equal(m, F.masque_foret(n, part)), "le masque doit être déterministe"


def test_masque_foret_en_taches_et_non_en_poivre_et_sel():
    m = F.masque_foret(200, 0.38)
    voisins_egaux = (m[:, 1:] == m[:, :-1]).mean()
    assert voisins_egaux > 0.95, f"masque trop morcelé : {voisins_egaux:.3f} de voisins égaux"
    assert 0 < m.sum() < m.size


@pytest.mark.parametrize("part", [0.0, -0.1, 1.5])
def test_masque_foret_refuse_une_part_hors_de_zero_un(part):
    with pytest.raises(ValueError):
        F.masque_foret(10, part)


def test_reduire_garde_les_cohortes_des_cellules_forestieres_seulement():
    n = 12
    zdir = RACINE / "data" / "bench_093_test_foret"
    try:
        G.generer(zdir, n, 1)
        avant = pq.read_table(zdir / "cohorts_init.parquet")
        r = F.reduire(zdir, n, 0.38)
        with rasterio.open(zdir / "forest_mask.tif") as s:
            masque = s.read(1)
            assert s.crs.to_epsg() == 2154 and s.dtypes[0] == "uint16"
        assert int(masque.sum()) == r["forestieres"] == int(round(0.38 * n * n))
        apres = pq.read_table(zdir / "cohorts_init.parquet")
        assert apres.schema == avant.schema
        cell = np.asarray(apres.column("cell_id"))
        assert set(cell.tolist()) == set(np.flatnonzero(masque.reshape(-1) == 1).tolist())
        par_cellule = avant.num_rows // (n * n)
        assert apres.num_rows == r["lignes_ecrites"] == r["forestieres"] * par_cellule
        assert r["lignes_lues"] == avant.num_rows
        # une ligne gardée est identique à celle d'avant (aucune valeur changée)
        gardees = avant.filter(pa.array(masque.reshape(-1)[np.asarray(avant.column("cell_id"))] == 1))
        assert gardees.equals(apres)
        assert "part forestière réduite à 38 %" in (zdir / "zone.yml").read_text(encoding="utf-8")
        assert not (zdir / "cohorts_init.parquet.tmp").exists()
    finally:
        subprocess.run(["rm", "-rf", str(zdir)])


def test_reduire_refuse_un_dossier_qui_n_est_pas_une_zone(tmp_path):
    p = subprocess.run([sys.executable, str(RACINE / "bench/m5/zone_foret.py"), "--zone", str(tmp_path), "--n", "4",
                        "--part", "0.5"], capture_output=True, text=True)
    assert p.returncode == 2 and "zone_foret" in p.stderr
    p = subprocess.run([sys.executable, str(RACINE / "bench/m5/zone_foret.py"), "--zone", str(tmp_path), "--n", "4",
                        "--part", "2"], capture_output=True, text=True)
    assert p.returncode == 2


def test_le_moteur_simule_une_zone_a_part_forestiere():
    """Le moteur accepte la zone réduite : seules les cellules forestières portent des cohortes, et la sortie n'en
    écrit pas ailleurs (la part du banc n'est pas une illusion du générateur)."""
    assert BINAIRE.is_file(), f"{BINAIRE} absent : compiler simulate en release ou donner SIMULATE_BIN"
    n, nom = 20, "bench_093_test_moteur_foret"
    zdir = RACINE / "data" / nom
    try:
        G.generer(zdir, n, 1)
        r = F.reduire(zdir, n, 0.4)
        cfg = _config(zdir, nom, annees=2)
        p = subprocess.run([str(BINAIRE), "--config", str(cfg)], cwd=RACINE, capture_output=True, text=True)
        assert p.returncode == 0, p.stderr[-1500:]
        masque = F.masque_foret(n, 0.4).reshape(-1)
        t = pq.read_table(zdir / "sim" / "cohorts")
        cell = np.unique(np.asarray(t.column("cell_id")))
        assert set(cell.tolist()) <= set(np.flatnonzero(masque == 1).tolist())
        assert len(cell) == r["forestieres"]
    finally:
        subprocess.run(["rm", "-rf", str(zdir)])


def _config(zdir: Path, nom: str, annees: int) -> Path:
    import helpers_m5 as H
    cfg = H.write_config(zdir, nom, H.sim_ser(annees, write_step=annees))
    return cfg


# ------------------------------------------------------------------ identite_fft : fonctions
def test_lire_binaire():
    assert I.lire_binaire("avx=/a/b") == ("avx", Path("/a/b"), {})
    assert I.lire_binaire("x=/a/b;A=1;B=2=3") == ("x", Path("/a/b"), {"A": "1", "B": "2=3"})
    for mauvais in ["sans_egal", "=chemin", "nom=", "nom=/a;sansegal"]:
        with pytest.raises(ValueError):
            I.lire_binaire(mauvais)


def _ecrire_sim(sim: Path, valeur: float, duree: float = 1.0, zeroed: int = 5):
    (sim / "cells" / "year=2023").mkdir(parents=True)
    pq.write_table(pa.table({"cell_id": pa.array([0, 1, 2], pa.int64()),
                             "seedlings_ha": pa.array([1.0, valeur, 3.0], pa.float64()),
                             "n": pa.array([1, 2, 3], pa.int64())}), sim / "cells" / "year=2023" / "part.parquet")
    (sim / "run.json").write_text(
        f'{{"threads": 1, "duration_s": {duree}, "memory_peak_rss_bytes": 7, "config_sha256": "x", '
        f'"zeroed_values": {zeroed}}}', encoding="utf-8")


def test_empreintes_ignorent_les_champs_de_calcul_de_run_json(tmp_path):
    _ecrire_sim(tmp_path / "a", 2.0, duree=1.0)
    _ecrire_sim(tmp_path / "b", 2.0, duree=99.0)
    _ecrire_sim(tmp_path / "c", 2.0, zeroed=6)
    a, b, c = (I.empreintes_sim(tmp_path / x) for x in "abc")
    assert I.identique(I.comparer(a, b))
    assert I.comparer(a, c)["differents"] == ["run.json"]


def test_comparer_dit_fichiers_differents_et_absents(tmp_path):
    _ecrire_sim(tmp_path / "a", 2.0)
    _ecrire_sim(tmp_path / "b", 2.0000000000000004)
    (tmp_path / "b" / "en_plus.txt").write_text("x")
    cmp = I.comparer(I.empreintes_sim(tmp_path / "a"), I.empreintes_sim(tmp_path / "b"))
    assert cmp["differents"] == ["cells/year=2023/part.parquet"]
    assert cmp["seulement_autre"] == ["en_plus.txt"] and cmp["seulement_ref"] == []
    assert not I.identique(cmp)


def test_ecart_numerique_compte_les_valeurs_et_mesure_l_ecart(tmp_path):
    _ecrire_sim(tmp_path / "a", 2.0)
    _ecrire_sim(tmp_path / "b", 2.5)
    f = "cells/year=2023/part.parquet"
    res = {e["colonne"]: e for e in I.ecart_numerique(tmp_path / "a" / f, tmp_path / "b" / f)}
    assert set(res) == {"seedlings_ha"}, "seules les colonnes flottantes sont comparées"
    e = res["seedlings_ha"]
    assert e["differentes"] == 1 and e["ecart_abs_max"] == pytest.approx(0.5) and e["ecart_rel_max"] == pytest.approx(0.2)
    zero = I.ecart_numerique(tmp_path / "a" / f, tmp_path / "a" / f)
    assert zero[0]["differentes"] == 0 and zero[0]["ecart_abs_max"] == 0.0


def test_ecart_numerique_voit_un_ecart_d_un_seul_bit(tmp_path):
    _ecrire_sim(tmp_path / "a", 2.0)
    _ecrire_sim(tmp_path / "b", float(np.nextafter(2.0, 3.0)))
    f = "cells/year=2023/part.parquet"
    e = I.ecart_numerique(tmp_path / "a" / f, tmp_path / "b" / f)[0]
    assert e["differentes"] == 1 and 0 < e["ecart_rel_max"] < 3e-16


# ------------------------------------------------------------------ identite_fft : ligne de commande
def _faux_binaire(chemin: Path, valeur: float):
    """Un « simulate » de poche : écrit sim/ à côté de la config, avec `valeur` dans une colonne flottante."""
    modele = chemin.parent / (chemin.name + "_modele")
    _ecrire_sim(modele, valeur)
    chemin.write_text(f'#!/bin/sh\nd="$(dirname "$2")"\nmkdir -p "$d/sim"\ncp -r "{modele}"/. "$d/sim/"\n', encoding="utf-8")
    chemin.chmod(chemin.stat().st_mode | stat.S_IXUSR)
    return chemin


def _lancer(args):
    return subprocess.run([sys.executable, str(RACINE / "bench/m5/identite_fft.py"), *args], capture_output=True,
                          text=True, cwd=RACINE)


def test_identite_code_0_si_tout_est_identique_et_1_sinon(tmp_path):
    a = _faux_binaire(tmp_path / "a", 2.0)
    b = _faux_binaire(tmp_path / "b", 2.0)
    c = _faux_binaire(tmp_path / "c", float(np.nextafter(2.0, 3.0)))
    sortie, ecarts = tmp_path / "id.csv", tmp_path / "ec.csv"
    base = ["--cas", "ser12", "--annees", "1", "--sortie", str(sortie), "--ecarts", str(ecarts)]
    # ser12 n'est pas un cas connu : la liste de cas est refusée (code 2)
    p = _lancer(["--binaire", f"a={a}", *base])
    assert p.returncode == 2 and "inconnus" in p.stderr
    base[1] = "ser40"
    p = _lancer(["--binaire", f"a={a}", "--binaire", f"b={b}", *base])
    assert p.returncode == 0, p.stdout + p.stderr
    assert "IDENTIQUE" in p.stdout and "DIFFÉRENT" not in p.stdout
    lignes = list(csv.DictReader(sortie.open(encoding="utf-8")))
    assert {r["binaire"] for r in lignes} == {"a", "b"} and all(len(r["sha256"]) == 64 for r in lignes)
    assert [r for r in lignes if r["binaire"] == "a" and r["fichier"].endswith(".parquet")][0]["sha256"] == \
        [r for r in lignes if r["binaire"] == "b" and r["fichier"].endswith(".parquet")][0]["sha256"]
    p = _lancer(["--binaire", f"a={a}", "--binaire", f"c={c}", *base])
    assert p.returncode == 1, p.stdout + p.stderr
    assert "DIFFÉRENT" in p.stdout
    e = list(csv.DictReader(ecarts.open(encoding="utf-8")))
    assert [r for r in e if r["colonne"] == "seedlings_ha" and r["binaire"] == "c#1"][0]["differentes"] == "1"


def test_identite_refuse_les_options_invalides(tmp_path):
    a = _faux_binaire(tmp_path / "a", 2.0)
    assert _lancer(["--binaire", "pas_de_chemin"]).returncode == 2
    assert _lancer(["--binaire", f"a={tmp_path / 'absent'}"]).returncode == 2
    assert _lancer(["--binaire", f"a={a}", "--binaire", f"a={a}"]).returncode == 2
    assert _lancer(["--binaire", f"a={a}", "--annees", "0"]).returncode == 2


def test_identite_sur_le_moteur_reel_deux_fois_le_meme_binaire():
    """Témoin : le même binaire, deux exécutions, mêmes octets (sans cela, la comparaison entre chemins vectoriels
    ne voudrait rien dire)."""
    assert BINAIRE.is_file(), f"{BINAIRE} absent : compiler simulate en release ou donner SIMULATE_BIN"
    sortie = RACINE / "data" / "bench_093_test_id.csv"
    ecarts = RACINE / "data" / "bench_093_test_ec.csv"
    for f in (sortie, ecarts):
        f.unlink(missing_ok=True)
    try:
        p = _lancer(["--binaire", f"un={BINAIRE}", "--binaire", f"deux={BINAIRE}", "--cas", "ser40", "--annees", "2",
                     "--sortie", str(sortie), "--ecarts", str(ecarts)])
        assert p.returncode == 0, p.stdout + p.stderr
        assert "IDENTIQUE" in p.stdout
    finally:
        for f in (sortie, ecarts):
            f.unlink(missing_ok=True)


# ------------------------------------------------------------------ mesurer.sh
def _mesurer(tmp_path, *args, env=None):
    return subprocess.run(["bash", str(RACINE / "bench" / "m5" / "mesurer.sh"), "--n", "12", "--fils", "1",
                           "--annees", "1", *args], cwd=RACINE, capture_output=True, text=True,
                          env={**os.environ, **(env or {})}, timeout=1200)


@pytest.mark.parametrize("part", ["0", "1.5", "x", "-0.2"])
def test_mesurer_refuse_une_part_foret_hors_plage(tmp_path, part):
    p = _mesurer(tmp_path, "--part-foret", part, "--sortie", str(tmp_path / "m_foret.csv"))
    assert p.returncode == 2 and "mesurer.sh" in p.stderr and "--part-foret" in p.stderr
    assert not (tmp_path / "m_foret.csv").exists()


def test_mesurer_refuse_un_csv_sans_foret_dans_son_nom_avec_part_foret(tmp_path):
    p = _mesurer(tmp_path, "--part-foret", "0.5", "--sortie", str(tmp_path / "m.csv"))
    assert p.returncode == 2 and "foret" in p.stderr
    assert not (tmp_path / "m.csv").exists()


def test_mesurer_refuse_un_simulate_bin_absent(tmp_path):
    p = _mesurer(tmp_path, "--sortie", str(tmp_path / "m.csv"), env={"SIMULATE_BIN": str(tmp_path / "rien")})
    assert p.returncode == 2 and "SIMULATE_BIN" in p.stderr


def test_mesurer_part_foret_sur_le_moteur_reel(tmp_path):
    assert BINAIRE.is_file(), f"{BINAIRE} absent : compiler simulate en release ou donner SIMULATE_BIN"
    zone = RACINE / "data" / "ser_fictive_12_f50"
    try:
        p = _mesurer(tmp_path, "--part-foret", "0.5", "--sortie", str(tmp_path / "m_foret.csv"),
                     env={"SIMULATE_BIN": str(BINAIRE)})
        assert p.returncode == 0, p.stdout[-1500:] + p.stderr[-1500:]
        assert zone.is_dir() and not (RACINE / "data" / "ser_fictive_12").exists()
        with rasterio.open(zone / "forest_mask.tif") as s:
            assert int(s.read(1).sum()) == 72
        rows = list(csv.reader((tmp_path / "m_foret.csv").read_text(encoding="utf-8").splitlines()))
        assert len(rows) == 2 and rows[1][2] == "12" and rows[1][-2:] == ["2", "6"]
    finally:
        subprocess.run(["rm", "-rf", str(zone)])
