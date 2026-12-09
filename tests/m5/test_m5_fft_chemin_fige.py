"""La FFT prend le même chemin (scalaire) sur toutes les machines : mêmes octets (mission 094, avenant du 28/11/2026
à l'ADR 0006 ; preuve de la mission 093 dans bench/results/M5.md §8.1).

`rustfft` choisit AVX+FMA, SSE4.1 ou NEON à l'exécution si ses options par défaut sont compilées ; les semis
(`seedlings_ha`, `seedling_h_mean` de sim/cells, `zeroed_values` de run.json) diffèrent alors aux derniers chiffres
d'un processeur à l'autre. `simulate/Cargo.toml` prend `rustfft` et `realfft` sans options par défaut : tous les
processeurs prennent le code scalaire.

Le test relance le massif fictif en mode cohorts (mêmes réglages que bench/m5/identite_fft.py, cas « massif » : 3 ans,
noyau tronqué à 1 cellule, graine 42, 1 fil) et compare, à l'octet, les sorties de la construction du dépôt à
`reference/fft_scalaire_massif.json`. Cette référence est celle du binaire `scalaire` de la mission 093 (SHA-256 du
binaire commençant par f701c8e5347366a8, `bench/results/m5_fft_identite.csv`, ligne `scalaire`). Si ce test échoue
sur une machine et pas sur une autre, le chemin de FFT n'est plus figé (ou la libm du système diffère : `exp`, `ln`,
que l'avenant ne couvre pas). Régénérer la référence n'est licite que par une décision écrite (nouvelle ADR, avenant
ou fiche de mission : la mission 097 a ainsi inséré la clé `trees_dh_set_to_zero` dans l'empreinte de run.json).
"""
import json
import math
from pathlib import Path

import helpers_m5 as H
import ser_fictive as G

REFERENCE = Path(__file__).parent / "reference" / "fft_scalaire_massif.json"
NOM = "m5_fft_chemin_fige"
# Dit le binaire (version construite) et le calcul, pas le résultat : voir bench/m5/identite_fft.py.
IGNORES = H.IGNORE_RUN + ("release",)


def _station(zdir):
    rows = G.dynamique_rows({"recruitment_gam": {"intercept": math.log(40.0)}})["recruitment"]
    G.write_table(rows, G.DYN_SCHEMA, zdir / "params" / "recruitment.parquet")


def test_massif_cohorts_memes_octets_que_le_binaire_scalaire_de_093():
    ref = json.loads(REFERENCE.read_text(encoding="utf-8"))
    zdir, cfg = H.zone_massif(NOM, H.sim_massif(3, troncature=1), _station, regeneration={"maturity_height_m": 10.0})
    try:
        p = H.run_simulate(NOM, cfg)
        assert p.returncode == 0, H.queue(p)
        obtenu = H.H3.sim_digest(zdir, ignore_run_keys=IGNORES)
    finally:
        H.remove_zone(NOM)
    assert set(obtenu) == set(ref["empreintes"]), sorted(set(obtenu) ^ set(ref["empreintes"]))
    diff = [k for k in ref["empreintes"] if obtenu[k] != ref["empreintes"][k]]
    assert not diff, (f"{len(diff)} fichiers ne sont pas ceux du chemin scalaire : {diff} "
                      "(le chemin de la FFT n'est plus figé : voir simulate/Cargo.toml et l'avenant de l'ADR 0006)")
    # Les colonnes de semis sont bien dans ce qui est comparé (un fichier de cellules ne peut pas être vide de sens).
    assert any(k.startswith("cells/") for k in ref["empreintes"])


HISTORIQUE = Path(__file__).parent / "reference" / "fft_scalaire_massif_25m_historique.json"


def test_la_reference_a_20_m_dit_d_ou_elle_vient():
    """Avenant du 09/12/2026 à l'ADR 0006 (grille de 20 m, ADR 0009) : la référence courante est refigée à 20 m et le dit ;
    l'ancienne, à 25 m, est gardée à côté comme historique."""
    ref = json.loads(REFERENCE.read_text(encoding="utf-8"))
    assert ref["origine"]["mission"] == 210 and ref["origine"]["grille_m"] == 20
    assert HISTORIQUE.is_file() and "historique" in ref["origine"]["texte"]
    assert set(json.loads(HISTORIQUE.read_text(encoding="utf-8"))["empreintes"]) == set(ref["empreintes"])


def test_la_reference_historique_vient_du_binaire_scalaire_de_093():
    """La référence historique (25 m) dit d'où elle vient, et les SHA-256 de cells/ et trees/ sont ceux du CSV de la mission 093."""
    ref = json.loads(HISTORIQUE.read_text(encoding="utf-8"))
    assert ref["origine"]["binaire_sha256_16"] == "f701c8e5347366a8"
    csv = Path(__file__).parents[2] / "bench" / "results" / "m5_fft_identite.csv"
    lignes = [ligne.split(",") for ligne in csv.read_text(encoding="utf-8").splitlines()[1:]]
    scalaire = {l[5]: l[6] for l in lignes if l[1] == "massif" and l[2] == "scalaire"}
    parquets = {k: v for k, v in ref["empreintes"].items() if k.startswith(("cells/", "trees/"))}
    assert len(parquets) == 8
    for k, v in parquets.items():
        assert scalaire[k] == v, k
