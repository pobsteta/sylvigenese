#!/usr/bin/env bash
# Mesure du calcul par dalles du niveau SER (mission 210, étape 7c) : d'un seul tenant contre `tiling_cells`, sur une SER
# fictive. Refait la mesure de la PR #42 :
#
#   bench/m5/mesure_dalles.sh [N=700] [COTE=128] [ANNEES=4]
#
# 1. génère une SER fictive de N × N cellules, réduite à 38 % de forêt (tests/m5/ser_fictive.py, bench/m5/zone_foret.py) ;
# 2. lance simulate (binaire de simulate/target/release, à compiler d'abord) d'un seul tenant puis avec tiling_cells = COTE, avec
#    SIMULATE_MESURE_PIC_ANNEES=1 (pic de mémoire des seules années, VmHWM remis à zéro après t0) ;
# 3. compare les sorties (bench/m5/comparer_dalles.py) ;
# 4. confronte l'estimation de mémoire des années (memoire::estimer_ser_annees_par_dalles, écrite sur stderr) au pic mesuré.
#
# Zone existante : ZONE_EXISTANTE=marsannay_20m_ser T0=2025 bench/m5/mesure_dalles.sh 0 64 3 (data/<zone> déjà prête, par exemple
# produite par bench/m5/cohortes_marsannay_provisoire.py ; N est alors ignoré ; T0 = année de départ de la zone).
# **Disque** : le niveau SER par dalles refuse de partir sous 60 Go libres (plancher de C20, `catalogue::DISQUE_LIBRE_MINIMAL_OCTETS`) ;
# sur un disque plus petit, définir DISQUE_LIBRE_SIMULE=<octets> (option d'essai `--disque-libre` : place libre simulée ; jamais le plancher de C20).
# Écrit sous data/zone_dalles_N (hors dépôt) ; au plus 2 fils ; mémoire : quelques centaines de Mo pour N = 700.
set -euo pipefail
N="${1:-700}"; COTE="${2:-128}"; ANNEES="${3:-4}"
cd "$(dirname "$0")/../.."
BIN="simulate/target/release/simulate"
[ -x "$BIN" ] || { echo "mesure_dalles.sh : compiler d'abord (cd simulate && cargo build --release)" >&2; exit 2; }
T0="${T0:-2022}"
if [ -n "${ZONE_EXISTANTE:-}" ]; then
  ZONE="$ZONE_EXISTANTE"
  # Garde : le script efface data/<zone>/sim ; il refuse une zone dont zone.yml n'est pas marqué fictive: true.
  grep -qE '^fictive:[[:space:]]*true' "data/$ZONE/zone.yml" 2>/dev/null \
    || { echo "mesure_dalles.sh : data/$ZONE/zone.yml absent ou non marqué fictive: true, zone refusée (rien n'est effacé)" >&2; exit 2; }
else
  ZONE="zone_dalles_$N"
  rm -rf "data/$ZONE"
  python3 tests/m5/ser_fictive.py --n "$N" --sortie "data/$ZONE" > /dev/null
  python3 bench/m5/zone_foret.py --zone "data/$ZONE" --n "$N" --part 0.38 > /dev/null
fi
rm -rf "data/$ZONE/sim" "data/$ZONE/sim_seul" "data/$ZONE/sim_dalles"
python3 - "$ZONE" "$ANNEES" "$COTE" "$T0" <<'PY'
import re, sys, yaml
zone, annees, cote, t0 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
texte = open("config.yml", encoding="utf-8").read()
texte = re.sub(r"(?m)^zone:\s*\S+", f"zone: {zone}", texte)
texte = re.sub(r"(?m)^simulate:\n(?:[ \t#][^\n]*\n?|\n(?=[ \t]))*", "", texte)
for nom, tuile in (("seul", None), ("dalles", cote)):
    regen = {"kernel_truncation_cells": 4, "zero_threshold": 1e-9}
    if tuile:
        regen["tiling_cells"] = tuile
    bloc = {"level": "ser", "seed": 42, "t0": t0, "years": annees, "threads": 2, "recruitment": "cohorts",
            "regeneration": regen, "ser": {"diameter_class_width_cm": 5.0, "diameter_classes": 6, "write_step": annees}}
    sortie = texte.rstrip("\n") + "\n\n" + yaml.safe_dump({"simulate": bloc}, sort_keys=False)
    open(f"data/{zone}/config_{nom}.yml", "w", encoding="utf-8").write(sortie)
PY
for nom in seul dalles; do
  rm -rf "data/$ZONE/sim"
  SIMULATE_MESURE_PIC_ANNEES=1 /usr/bin/time -v "$BIN" --config "data/$ZONE/config_$nom.yml" ${DISQUE_LIBRE_SIMULE:+--disque-libre "$DISQUE_LIBRE_SIMULE"} 2> "data/$ZONE/stderr_$nom.txt" > /dev/null
  mv "data/$ZONE/sim" "data/$ZONE/sim_$nom"
done
mv "data/$ZONE/sim_dalles" "data/$ZONE/sim"
TN=$((T0 + ANNEES))
python3 bench/m5/comparer_dalles.py "data/$ZONE/sim_seul" "data/$ZONE/sim" --annees "$T0" "$TN"
for nom in seul dalles; do
  pic=$(grep -o "pic de mémoire résidente des années : [0-9]*" "data/$ZONE/stderr_$nom.txt" | grep -o "[0-9]*$")
  total=$(grep "Maximum resident set size" "data/$ZONE/stderr_$nom.txt" | grep -o "[0-9]*$")
  echo "$nom : pic des années ${pic} octets ; pic du processus $((total * 1024)) octets"
done
estime=$(grep -o "estimation des années [0-9]*" "data/$ZONE/stderr_dalles.txt" | grep -o "[0-9]*$")
mesure=$(grep -o "pic de mémoire résidente des années : [0-9]*" "data/$ZONE/stderr_dalles.txt" | grep -o "[0-9]*$")
python3 -c "e,m=$estime,$mesure; print(f'estimation des années par dalles {e} octets contre pic mesuré {m} : écart {(e-m)/m:+.0%} (positif : estimation prudente)')"
