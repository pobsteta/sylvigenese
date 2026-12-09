"""Refige la partie `massif_cohorts` de tests/m5/reference/cohorts_comparaison_directe.json à l'étape 7 (identités de
position ; avenant du 09/12/2026 à l'ADR 0006). La partie `ser_nominale` ne change pas (niveau SER pur, preuve : le test
reste vert). À lancer depuis la racine du dépôt : python tests/m5/refiger_cohorts_etape7.py."""
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, "tests/m5")
import conftest as C  # noqa: E402
import helpers_m5 as H  # noqa: E402

REF = Path("tests/m5/reference/cohorts_comparaison_directe.json")
nom = "m5_massif_cohorts"
zdir, cfg = H.zone_massif(nom, H.sim_massif(8, troncature=1), C._recrutement_de_station,
                          regeneration={"maturity_height_m": 10.0})
try:
    p = H.run_simulate(nom, cfg)
    assert p.returncode == 0, H.queue(p)
    base = zdir / "sim"
    nouveau = {str(f.relative_to(base)): hashlib.sha256(f.read_bytes()).hexdigest()
               for f in sorted(base.rglob("*.parquet")) if f.name != "flags.parquet"}
finally:
    H.remove_zone(nom)
ref = json.loads(REF.read_text(encoding="utf-8"))
changes = sorted(k for k in nouveau if ref["massif_cohorts"].get(k) != nouveau[k])
ref["massif_cohorts"] = nouveau
ref["_provenance"] = (
    "Massif refigé à l'étape 7 (mission 210, avenant du 09/12/2026 à l'ADR 0006) : l'identité d'un arbre vient de sa "
    "position (cellule, année de naissance, rang), donc les tirages de mortalité et les positions des recrues changent ; "
    f"fichiers du massif changés : {len(changes)} sur {len(nouveau)} ; ser_nominale inchangée (niveau SER pur). "
    "L'ancienne référence (20 m, compteur) est gardée dans cohorts_comparaison_directe_20m_compteur_historique.json. "
    "Provenance antérieure : " + ref["_provenance"]
)
REF.write_text(json.dumps(ref, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print("refigé", len(changes), "changés sur", len(nouveau))
