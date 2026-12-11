#!/usr/bin/env bash
# Mesure de la mémoire des années du niveau massif (mission 223) : d'un seul tenant contre `tiling_cells`, sur une grille fictive
# de N × N cellules à A arbres par cellule (test ignoré `mesure_de_la_memoire_du_massif`, simulate/tests/ser.rs).
#
#   bench/m5/mesure_massif_dalles.sh [N=400] [ARBRES=12] [COTE=128] [ANNEES=3]
#
# Chaque cas tourne dans son propre processus, avec SIMULATE_MESURE_PIC_ANNEES=1 : le pic de mémoire résidente (VmHWM) est remis à
# zéro après t0 puis écrit sur stderr en fin d'années. t0 reste d'un seul tenant (limite connue) : seul le pic des années baisse.
# Ne touche à rien hors du dossier temporaire du système ; au plus 2 fils.
set -euo pipefail
N="${1:-400}"; A="${2:-12}"; COTE="${3:-128}"; ANNEES="${4:-3}"
cd "$(dirname "$0")/../../simulate"
cargo test --release --test ser --no-run 2>/dev/null
for c in 0 "$COTE"; do
  echo "== côté de dalle : $c (0 = d'un seul tenant)"
  MASSIF_N="$N" MASSIF_ARBRES="$A" MASSIF_COTE="$c" MASSIF_ANNEES="$ANNEES" SIMULATE_MESURE_PIC_ANNEES=1 \
    cargo test --release --test ser mesure_de_la_memoire_du_massif -- --ignored --nocapture --test-threads=1 2>&1 \
    | grep -E "MESURE|pic de mémoire|estimation prudente|erreur|panicked" || true
done
