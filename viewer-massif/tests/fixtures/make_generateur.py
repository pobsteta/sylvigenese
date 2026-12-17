#!/usr/bin/env python3
"""Modèles d'arbres du GÉNÉRATEUR pour les tests GUT de viewer-massif (relecture de la mission 110).

Écrit `generateur/09_mature.glb` (hêtre, feuillu, calé) et `generateur/61_old.glb` (sapin, résineux, non calé) avec les
outils du dépôt, exactement comme `assets` : `models.ModelRegistry` sur les exemplaires d'essai versionnés
(tests/fixtures/exemplars_m6, contrat assets.exemplars) et le config.yml du dépôt, puis `glb.model_bytes`. Rien n'est écrit à
la main : la vue y est jugée sur de vraies cartes (LOD0, LOD1) et sur la vraie croix de plans du LOD2 (lod.py crown_level).
Aucune valeur écologique ; les exemplaires sont synthétiques.

Usage (depuis la racine du dépôt) : PYTHONPATH=python .venv/bin/python viewer-massif/tests/fixtures/make_generateur.py
"""
import copy
from pathlib import Path

from sylvigenese import common
from sylvigenese.assets_lib import glb, models

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
STEMS = ("09_mature", "61_old")

if __name__ == "__main__":
    config = copy.deepcopy(common.read_config(ROOT / "config.yml"))
    config["assets"]["models"]["exemplars_dir"] = str(ROOT / "tests" / "fixtures" / "exemplars_m6")
    registry = models.ModelRegistry.from_config(config, ROOT)
    out = HERE / "generateur"
    out.mkdir(exist_ok=True)
    for stem in STEMS:
        (out / f"{stem}.glb").write_bytes(glb.model_bytes(registry.model(stem), registry.settings.screencoverage))
    print("ok")
