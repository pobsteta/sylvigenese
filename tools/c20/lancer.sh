#!/usr/bin/env bash
# Lance (ou reprend : même commande) le calcul détaché de h0 pour C20 (mission 331, tools/c20/passe2.R).
# Usage : bash <code>/tools/c20/lancer.sh <dossier de la zone> <ser_l93.zip> [--dry-run]
# <code> est une copie du dépôt (R/, tools/c20/, contracts/) ; <zone>/venv/bin, s'il existe, donne le python
# du validateur. Un cœur (0), nice 15, 6 Go au plus ; reprise automatique 30 min après une panne (code 3, OOM).
set -euo pipefail
zone=$(realpath "$1"); zip=$(realpath "$2")
code=$(cd "$(dirname "$0")/../.." && pwd)
mount=${C20_MOUNT:-/media/pascal/data1}
cmd=(systemd-run --user --unit=c20-passe2 --collect
  --property=MemoryMax=6G --property=AllowedCPUs=0 --property=Nice=15
  --property=Restart=on-failure --property=RestartSec=1800 --property="RestartPreventExitStatus=2 4"
  --property="WorkingDirectory=$code"
  --property="StandardOutput=append:$zone/journal_calcul.log" --property="StandardError=append:$zone/journal_calcul.log"
  --setenv="PATH=$zone/venv/bin:/usr/local/bin:/usr/bin:/bin"
  taskset -c 0 "$(command -v Rscript)" tools/c20/passe2.R calculer
  --config "$zone/config.yml" --ser-zip "$zip" --ser C20 --mount "$mount" --min-free-gb 50)
if [ "${3:-}" = "--dry-run" ]; then printf '%q ' "${cmd[@]}"; echo; exit 0; fi
mountpoint -q "$mount" || { echo "$mount n'est pas monté" >&2; exit 5; }
"${cmd[@]}"
