"""Clés `external.*` à fichier unique (mission 098) : présente et lue, absente et non demandée, absente et demandée.

Les fichiers sont fabriqués par le test (quelques octets) ; aucune source réelle n'est lue.
"""

import copy
import hashlib
import subprocess
import sys
from pathlib import Path

import pytest
import yaml

from sylvigenese import external
from sylvigenese.common import ModuleError

ROOT = Path(__file__).resolve().parents[2]
VALIDATE = ROOT / "contracts" / "validate"
KEYS = sorted(external.EXTERNAL_FILES)


def config_with(tmp_path, key, payload=b"contenu d'essai"):
    path = tmp_path / f"{key}.bin"
    path.write_bytes(payload)
    entry = {"path": str(path), "sha256": hashlib.sha256(payload).hexdigest()}
    return {"external": {key: entry}}, path


def validate(tmp_path, external_block):
    base = yaml.safe_load((ROOT / "config.yml").read_text(encoding="utf-8"))
    base["external"] = external_block
    path = tmp_path / "config.yml"
    path.write_text(yaml.safe_dump(base), encoding="utf-8")
    return subprocess.run([sys.executable, str(VALIDATE), "config", str(path)], capture_output=True, text=True)


@pytest.mark.parametrize("key", KEYS)
def test_cle_presente_est_lue(tmp_path, key):
    config, path = config_with(tmp_path, key)
    assert external.require_external_file(config, key, "essai") == path


@pytest.mark.parametrize("key", KEYS)
def test_cle_absente_et_demandee_est_refusee_et_nommee(tmp_path, key):
    for config in ({}, {"external": None}, {"external": {"tarif_nemeton_dir": "/x"}}):
        with pytest.raises(ModuleError) as error:
            external.require_external_file(config, key, "essai")
        assert f"external.{key}" in str(error.value) and "[essai]" in str(error.value)


def test_cle_absente_et_non_demandee_ne_gene_aucun_module(tmp_path):
    # une config qui n'en porte aucune est conforme : seul un module qui la demande la refuse
    done = validate(tmp_path, {"tarif_nemeton_dir": "/hors/depot"})
    assert done.returncode == 0, done.stdout + done.stderr


@pytest.mark.parametrize("key", KEYS)
def test_fichier_manquant_est_refuse(tmp_path, key):
    config, path = config_with(tmp_path, key)
    path.unlink()
    with pytest.raises(ModuleError, match="introuvable"):
        external.require_external_file(config, key, "essai")


@pytest.mark.parametrize("key", KEYS)
def test_empreinte_differente_est_refusee_et_dite(tmp_path, key):
    config, path = config_with(tmp_path, key)
    path.write_bytes(b"autre fichier")
    with pytest.raises(ModuleError, match="empreinte SHA-256"):
        external.require_external_file(config, key, "essai")


@pytest.mark.parametrize("key", KEYS)
@pytest.mark.parametrize("bad", ["/un/chemin", ["a", "b"], 12])
def test_entree_qui_n_est_pas_un_objet_est_refusee_et_nommee(key, bad):
    with pytest.raises(ModuleError, match=rf"external\.{key} doit être un objet"):
        external.require_external_file({"external": {key: bad}}, key, "essai")


def test_bloc_external_qui_n_est_pas_un_objet_est_refuse():
    with pytest.raises(ModuleError, match="external de config.yml doit être un objet"):
        external.require_external_file({"external": ["x"]}, KEYS[0], "essai")


def test_cle_inconnue_du_code_est_refusee():
    with pytest.raises(ModuleError, match="inconnue"):
        external.require_external_file({"external": {"x": {"path": "a", "sha256": "0" * 64}}}, "x", "essai")


@pytest.mark.parametrize("key", KEYS)
def test_schema_accepte_les_trois_cles_et_le_depot_les_porte_en_commentaire(tmp_path, key):
    config, _ = config_with(tmp_path, key)
    done = validate(tmp_path, config["external"])
    assert done.returncode == 0, done.stdout + done.stderr
    assert f"{key}:" in (ROOT / "config.yml").read_text(encoding="utf-8")


@pytest.mark.parametrize("mutation", ["sans_sha256", "sans_path", "sha256_court", "sha256_majuscules", "cle_en_trop", "chaine_nue"])
def test_schema_refuse_une_entree_mal_formee(tmp_path, mutation):
    config, _ = config_with(tmp_path, "gaudio_these")
    entry = copy.deepcopy(config["external"]["gaudio_these"])
    if mutation == "sans_sha256":
        del entry["sha256"]
    elif mutation == "sans_path":
        del entry["path"]
    elif mutation == "sha256_court":
        entry["sha256"] = "abc"
    elif mutation == "sha256_majuscules":
        entry["sha256"] = entry["sha256"].upper()
    elif mutation == "cle_en_trop":
        entry["licence"] = "libre"
    else:
        entry = "/chemin/seul"
    done = validate(tmp_path, {"gaudio_these": entry})
    assert done.returncode != 0

