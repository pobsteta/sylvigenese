#!/usr/bin/env bash
# Courbe du nombre d'arbres vivants du niveau massif, année par année (mission 223, reprise 2) : base de la borne
# `memoire::ARBRES_PAR_CELLULE_PLAFOND` de l'estimation de mémoire par dalles.
#
#   bench/m5/courbe_arbres_massif.sh [N=30] [ANNEES=100] [DENSITES="1 3 12 30"]
#
# Pour chaque densité de départ (arbres par cellule), lance le test ignoré `mesure_de_la_memoire_du_massif` (grille fictive N × N,
# d'un seul tenant, paramètres de régénération PROVISOIRES) et écrit la courbe, son rapport au départ et sa densité maximale par
# cellule. Une seule mesure à la fois ; ne touche à rien hors du dossier temporaire du système. 30 × 30 sur 100 ans : ~10 s par densité.
set -euo pipefail
N="${1:-30}"; ANNEES="${2:-100}"; DENSITES="${3:-1 3 12 30}"
cd "$(dirname "$0")/../../simulate"
for a in $DENSITES; do
  echo "== $a arbre(s) par cellule au départ"
  MASSIF_N="$N" MASSIF_ARBRES="$a" MASSIF_COTE=0 MASSIF_ANNEES="$ANNEES" MASSIF_COURBE=1 \
    cargo test --release --test ser mesure_de_la_memoire_du_massif -- --ignored --nocapture 2>&1 | grep -E "COURBE|panicked" \
    | python3 -c "
import re, sys
n = $N * $N
for l in sys.stdin:
    if 'COURBE' not in l:
        print(l.strip()); continue
    c = [int(x) for x in re.findall(r'\d+', l.split('COURBE')[1])]
    print('années', len(c) - 1, '; départ', c[0], '; maximum', max(c), '= x%.2f ; %.1f arbres/cellule au maximum' % (max(c) / c[0], max(c) / n))
    print('courbe', c)
"
done
