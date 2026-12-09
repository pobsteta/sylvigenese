"""Refige tests/m5/reference/fft_scalaire_massif.json à l'étape 7 (identités de position ; avenant du 09/12/2026 à
l'ADR 0006). À lancer depuis la racine du dépôt : python tests/m5/refiger_fft_etape7.py. Garde l'ancienne référence."""
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, "tests/m5")
import helpers_m5 as H  # noqa: E402
import test_m5_fft_chemin_fige as T  # noqa: E402

zdir, cfg = H.zone_massif(T.NOM, H.sim_massif(3, troncature=1), T._station, regeneration={"maturity_height_m": 10.0})
try:
    p = H.run_simulate(T.NOM, cfg)
    assert p.returncode == 0, H.queue(p)
    obtenu = H.H3.sim_digest(zdir, ignore_run_keys=T.IGNORES)
finally:
    H.remove_zone(T.NOM)
ref = json.loads(T.REFERENCE.read_text(encoding="utf-8"))
ref["empreintes"] = obtenu
ref["origine"]["binaire_sha256_16"] = hashlib.sha256(Path("simulate/target/release/simulate").read_bytes()).hexdigest()[:16]
ref["origine"]["texte"] = (
    "Référence refigée à l'étape 7 (mission 210, avenant du 09/12/2026 à l'ADR 0006) : l'identité d'un arbre vient de sa "
    "position (cellule, année de naissance, rang) et non d'un compteur global, donc les tirages de mortalité et les "
    "positions des recrues changent ; même chemin scalaire de la FFT, massif fictif en cohorts à 20 m, 3 ans, graine 42, "
    "1 fil, K = 1 ; zone m5_fft_chemin_fige. L'ancienne référence à 20 m (compteur) est gardée dans "
    "fft_scalaire_massif_20m_compteur_historique.json, celle à 25 m (binaire f701c8e5347366a8, mission 093) dans "
    "fft_scalaire_massif_25m_historique.json ; la preuve de lignée de bench/results/m5_fft_identite.csv porte sur la seconde."
)
T.REFERENCE.write_text(json.dumps(ref, indent=1, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
print("refigé", len(obtenu), ref["origine"]["binaire_sha256_16"])
