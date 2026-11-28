#!/usr/bin/env python3
"""Identité des sorties de simulate entre instructions vectorielles de rustfft (mission 093, 28/11/2026).

`rustfft` choisit, à l'exécution, le chemin AVX (avec FMA), SSE4.1 ou le code scalaire (`FftPlanner::new`,
rustfft 6.4.1, src/plan.rs). Ce script lance plusieurs binaires de `simulate`, construits avec des options de
`rustfft` différentes (la construction est faite à part, dans une copie du dépôt : voir bench/results/M5.md §8), sur
les mêmes zones fictives en mode cohorts, et compare octet par octet le contenu de `sim/` :
SHA-256 de chaque fichier ; `run.json` comparé sans les champs qui disent le calcul (fils, durée, mémoire,
empreinte de la config, version construite `release`) et non le résultat. Si des fichiers diffèrent, il mesure l'écart numérique des colonnes
flottantes (écart absolu et relatif maximal, nombre de valeurs différentes).

    python3 bench/m5/identite_fft.py --binaire avx=/chemin/simulate_avx --binaire scalaire=/chemin/simulate_scalaire \\
        [--binaire sse_env=/chemin/simulate_defaut;RUST_STD_DETECT_UNSTABLE=-avx] \\
        [--cas massif ser40 ser94 ser121 ser200 ser1000] [--annees 3] [--repetitions 1] [--garder] \\
        [--sortie bench/results/m5_fft_identite.csv] [--ecarts bench/results/m5_fft_ecarts.csv]

La première --binaire est la référence. Une même --binaire donnée deux fois sous deux noms (ou --repetitions 2) sert
de témoin : deux exécutions du même binaire doivent être identiques entre elles. Code de sortie : 0 si tout est
identique à la référence, 1 sinon (la différence est un résultat, pas une panne), 2 si une exécution échoue ou si
les options sont invalides.

Réglages d'essai, sans valeur écologique : ceux des tests de tests/m5 (graine 42, noyau tronqué à 3 cellules au
niveau SER, 1 cellule au massif, 1 fil). Le générateur et les aides sont ceux de tests/m5, lus et non modifiés.
Les zones sont sous data/bench_fft_<cas> (hors dépôt) et effacées après la série, sauf avec --garder.
"""
from __future__ import annotations

import argparse
import csv
import datetime
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "tests" / "m5"))

CHAMPS_RUN_IGNORES = ("threads", "duration_s", "memory_estimate_bytes", "memory_estimate_max_bytes",
                      "memory_peak_rss_bytes", "config_sha256", "release")
CAS_SER = {"ser40": 40, "ser94": 94, "ser121": 121, "ser200": 200, "ser1000": 1000}
CAS_DEFAUT = ["massif", *CAS_SER]


def lire_binaire(texte: str) -> tuple[str, Path, dict]:
    """`nom=chemin` ou `nom=chemin;VAR=valeur;VAR2=valeur2` : le nom, le binaire, l'environnement ajouté."""
    if "=" not in texte:
        raise ValueError(f"--binaire « {texte} » : attendu nom=chemin[;VAR=valeur]")
    nom, reste = texte.split("=", 1)
    morceaux = reste.split(";")
    env = {}
    for m in morceaux[1:]:
        if "=" not in m:
            raise ValueError(f"--binaire « {texte} » : « {m} » n'est pas VAR=valeur")
        k, v = m.split("=", 1)
        env[k] = v
    if not nom or not morceaux[0]:
        raise ValueError(f"--binaire « {texte} » : nom ou chemin vide")
    return nom, Path(morceaux[0]), env


def empreintes_sim(sim: Path) -> dict[str, str]:
    """SHA-256 de chaque fichier de sim/ (clé : chemin relatif). run.json : SHA-256 de ses champs de résultat
    seulement, triés."""
    out = {}
    for p in sorted(sim.rglob("*")):
        if not p.is_file():
            continue
        rel = str(p.relative_to(sim))
        if rel == "run.json":
            j = json.loads(p.read_text(encoding="utf-8"))
            utile = json.dumps({k: v for k, v in j.items() if k not in CHAMPS_RUN_IGNORES}, sort_keys=True)
            out[rel] = hashlib.sha256(utile.encode("utf-8")).hexdigest()
        else:
            out[rel] = hashlib.sha256(p.read_bytes()).hexdigest()
    return out


def comparer(ref: dict[str, str], autre: dict[str, str]) -> dict:
    """Fichiers seulement d'un côté et fichiers aux octets différents."""
    return {"seulement_ref": sorted(set(ref) - set(autre)), "seulement_autre": sorted(set(autre) - set(ref)),
            "differents": sorted(k for k in set(ref) & set(autre) if ref[k] != autre[k])}


def identique(cmp: dict) -> bool:
    return not (cmp["seulement_ref"] or cmp["seulement_autre"] or cmp["differents"])


def ecart_numerique(fichier_a: Path, fichier_b: Path) -> list[dict]:
    """Pour chaque colonne flottante d'un fichier Parquet présent des deux côtés : nombre de valeurs différentes (au
    bit près, NaN compris comme égaux), écart absolu maximal, écart relatif maximal (|a − b| / max(|a|, |b|))."""
    import numpy as np
    import pyarrow as pa
    import pyarrow.parquet as pq

    ta, tb = pq.read_table(fichier_a), pq.read_table(fichier_b)
    if ta.num_rows != tb.num_rows or ta.schema.names != tb.schema.names:
        return [{"colonne": "(forme)", "lignes": f"{ta.num_rows} / {tb.num_rows}", "differentes": -1,
                 "ecart_abs_max": float("nan"), "ecart_rel_max": float("nan")}]
    res = []
    for nom in ta.schema.names:
        if not pa.types.is_floating(ta.schema.field(nom).type):
            continue
        a = ta[nom].to_numpy(zero_copy_only=False)
        b = tb[nom].to_numpy(zero_copy_only=False)
        bits = np.float64 if a.dtype.itemsize == 8 else np.float32
        diff_bits = a.astype(bits).view(np.uint64 if bits is np.float64 else np.uint32) != \
            b.astype(bits).view(np.uint64 if bits is np.float64 else np.uint32)
        n = int(diff_bits.sum())
        if n == 0:
            res.append({"colonne": nom, "lignes": ta.num_rows, "differentes": 0, "ecart_abs_max": 0.0,
                        "ecart_rel_max": 0.0})
            continue
        d = np.abs(a[diff_bits].astype(np.float64) - b[diff_bits].astype(np.float64))
        m = np.maximum(np.abs(a[diff_bits]), np.abs(b[diff_bits])).astype(np.float64)
        rel = np.where(m > 0, d / np.where(m > 0, m, 1.0), 0.0)
        res.append({"colonne": nom, "lignes": ta.num_rows, "differentes": n, "ecart_abs_max": float(d.max()),
                    "ecart_rel_max": float(rel.max())})
    return res


def preparer_cas(cas: str, annees: int):
    """Bâtit la zone du cas (générateur et aides de tests/m5) et rend (dossier de zone, config)."""
    import helpers_m5 as H
    nom = f"bench_fft_{cas}"
    H.remove_zone(nom)
    if cas == "massif":
        import math
        import ser_fictive as G

        def station(zdir):
            rows = G.dynamique_rows({"recruitment_gam": {"intercept": math.log(40.0)}})["recruitment"]
            G.write_table(rows, G.DYN_SCHEMA, zdir / "params" / "recruitment.parquet")

        return H.zone_massif(nom, H.sim_massif(annees, troncature=1), station,
                             regeneration={"maturity_height_m": 10.0})
    return H.zone_ser(nom, CAS_SER[cas], H.sim_ser(annees, write_step=annees))


def lancer(binaire: Path, env_ajoute: dict, cfg: Path, zdir: Path, copie: Path) -> float:
    """Lance simulate, copie sim/ sous `copie`, rend la durée écoulée. Lève RuntimeError si l'exécution échoue."""
    import os
    import time
    env = {**os.environ, **env_ajoute}
    sim = zdir / "sim"
    shutil.rmtree(sim, ignore_errors=True)
    t = time.time()
    p = subprocess.run([str(binaire), "--config", str(cfg)], cwd=RACINE, capture_output=True, text=True, env=env)
    duree = time.time() - t
    if p.returncode != 0:
        raise RuntimeError(f"{binaire} a échoué (code {p.returncode}) : {p.stderr[-500:]}")
    shutil.rmtree(copie, ignore_errors=True)
    shutil.copytree(sim, copie)
    return duree


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Identité des sorties de simulate entre binaires (mission 093).")
    ap.add_argument("--binaire", action="append", required=True, metavar="nom=chemin[;VAR=valeur]")
    ap.add_argument("--cas", nargs="+", default=CAS_DEFAUT)
    ap.add_argument("--annees", type=int, default=3)
    ap.add_argument("--repetitions", type=int, default=1)
    ap.add_argument("--garder", action="store_true", help="garde les zones et les copies de sim/ sous data/")
    ap.add_argument("--sortie", type=Path, default=RACINE / "bench" / "results" / "m5_fft_identite.csv")
    ap.add_argument("--ecarts", type=Path, default=RACINE / "bench" / "results" / "m5_fft_ecarts.csv")
    a = ap.parse_args(argv)
    try:
        binaires = [lire_binaire(b) for b in a.binaire]
    except ValueError as e:
        print(f"identite_fft : {e}", file=sys.stderr)
        return 2
    noms = [b[0] for b in binaires]
    if len(set(noms)) != len(noms):
        print("identite_fft : deux binaires portent le même nom", file=sys.stderr)
        return 2
    for nom, chemin, _ in binaires:
        if not chemin.is_file():
            print(f"identite_fft : binaire « {nom} » absent : {chemin}", file=sys.stderr)
            return 2
    inconnus = [c for c in a.cas if c != "massif" and c not in CAS_SER]
    if inconnus or a.annees < 1 or a.repetitions < 1:
        print(f"identite_fft : cas inconnus {inconnus} ou --annees / --repetitions invalides", file=sys.stderr)
        return 2

    aujourdhui = datetime.date.today().isoformat()
    a.sortie.parent.mkdir(parents=True, exist_ok=True)
    nouveau = not a.sortie.exists()
    nouveau_e = not a.ecarts.exists()
    tout_identique = True
    with open(a.sortie, "a", newline="", encoding="utf-8") as fs, \
            open(a.ecarts, "a", newline="", encoding="utf-8") as fe:
        ws, we = csv.writer(fs), csv.writer(fe)
        if nouveau:
            ws.writerow(["date", "cas", "binaire", "repetition", "duree_s", "fichier", "sha256"])
        if nouveau_e:
            we.writerow(["date", "cas", "reference", "binaire", "fichier", "colonne", "lignes", "differentes",
                         "ecart_abs_max", "ecart_rel_max"])
        for cas in a.cas:
            zdir, cfg = preparer_cas(cas, a.annees)
            racine_copies = zdir.parent / f"bench_fft_copies_{cas}"
            digests: dict[tuple[str, int], dict] = {}
            try:
                for nom, chemin, env in binaires:
                    for r in range(1, a.repetitions + 1):
                        copie = racine_copies / f"{nom}_{r}"
                        duree = lancer(chemin, env, cfg, zdir, copie)
                        d = empreintes_sim(copie)
                        digests[(nom, r)] = d
                        for f, h in d.items():
                            ws.writerow([aujourdhui, cas, nom, r, f"{duree:.2f}", f, h])
                        print(f"== {cas} · {nom} #{r} : {len(d)} fichiers, {duree:.1f} s")
                ref = (noms[0], 1)
                for cle, d in digests.items():
                    if cle == ref:
                        continue
                    cmp = comparer(digests[ref], d)
                    ok = identique(cmp)
                    tout_identique &= ok
                    print(f"   {cle[0]} #{cle[1]} contre {ref[0]} : "
                          + ("IDENTIQUE" if ok else f"DIFFÉRENT ({len(cmp['differents'])} fichiers, "
                             f"{len(cmp['seulement_ref']) + len(cmp['seulement_autre'])} absents d'un côté)"))
                    for f in cmp["differents"]:
                        if f.endswith(".parquet"):
                            for e in ecart_numerique(racine_copies / f"{ref[0]}_{ref[1]}" / f,
                                                     racine_copies / f"{cle[0]}_{cle[1]}" / f):
                                we.writerow([aujourdhui, cas, ref[0], f"{cle[0]}#{cle[1]}", f, e["colonne"],
                                             e["lignes"], e["differentes"], f"{e['ecart_abs_max']:.3e}",
                                             f"{e['ecart_rel_max']:.3e}"])
            except RuntimeError as e:
                print(f"identite_fft : {e}", file=sys.stderr)
                return 2
            finally:
                if not a.garder:
                    shutil.rmtree(racine_copies, ignore_errors=True)
                    shutil.rmtree(zdir, ignore_errors=True)
    print("== verdict : " + ("toutes les sorties sont identiques à la référence" if tout_identique
                              else "au moins une sortie diffère de la référence"))
    return 0 if tout_identique else 1


if __name__ == "__main__":
    sys.exit(main())
