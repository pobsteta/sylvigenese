#!/usr/bin/env bash
# Tests RAPIDES, pour le seul hook « tests_obligatoires » du plugin imperatrice (.claude/test-command-hook),
# à chaque fin de réponse avec du code non commité (mission 359). Ils ne remplacent pas la suite complète
# (.claude/test-command), exigée avant « terminé » et avant la fusion.
# Choisit d'après les fichiers non commités. Vise moins de 2 min ; budget global 270 s.
# Code 1 : un test lancé est rouge. Code 0 sinon, y compris quand rien n'a pu être vérifié :
# chaque trou est alors écrit (« non vérifié : … » ou « non couvert : … »).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

BUDGET="${SYLVIGENESE_HOOK_BUDGET:-270}"
VENV="${SYLVIGENESE_VENV:-$HOME/.venvs/sylvigenese}"
export OMP_NUM_THREADS=2 OPENBLAS_NUM_THREADS=2 CARGO_BUILD_JOBS=2 RAYON_NUM_THREADS=2 GDAL_NUM_THREADS=2
# Le code testé est celui de ce dossier, pas celui d'une installation éditable d'un autre clone.
export PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}"
# Outils hors du PATH du hook : on les prend à leur place habituelle quand ils y sont.
if [ -x "$VENV/bin/python3" ]; then PATH="$VENV/bin:$PATH"; fi
if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then PATH="$HOME/.cargo/bin:$PATH"; fi

declare -A r_tests=() py_tests=() sh_tests=()
web=0 validate=0 rust=0
uncovered=() unchecked=() failed=()

# add_existing TABLEAU FICHIER… : retient les fichiers de test qui existent ; code 1 si aucun.
add_existing() {
  local -n set_ref=$1; shift
  local f found=1
  for f in "$@"; do
    if [ -f "$f" ]; then set_ref["$f"]=1; found=0; fi
  done
  return $found
}

classify() {
  local f=$1 base name
  base=${f##*/}; name=${base%.*}
  case "$f" in
    *.md|docs/*|pilotage/*|LICENSE|.gitignore|.claude/settings.json) return ;;
  esac
  case "$f" in
    R/tests/testthat/test-*.R) add_existing r_tests "$f" || uncovered+=("$f") ;;
    R/*/*) uncovered+=("$f") ;;
    R/*.R) add_existing r_tests "R/tests/testthat/test-${name//_/-}.R" || uncovered+=("$f") ;;
    tools/c20/*.R) add_existing r_tests "R/tests/testthat/test-c20-$name.R" || uncovered+=("$f") ;;
    tools/zones/*.R) add_existing r_tests R/tests/testthat/test-zones-outils.R || uncovered+=("$f") ;;
    python/tests/test_*.py|contracts/tests/test_*.py|tests/contracts/test_*.py|tools/*/tests/test_*.py)
      add_existing py_tests "$f" || uncovered+=("$f")
      case "$f" in contracts/*|tests/contracts/*|tools/fixtures/*) validate=1 ;; esac ;;
    python/sylvigenese/assets_lib/*) add_existing py_tests python/tests/test_assets*.py || uncovered+=("$f") ;;
    python/sylvigenese/*.py)
      add_existing py_tests "python/tests/test_$name.py" "python/tests/test_${name}"_*.py || uncovered+=("$f") ;;
    viewer-web/*) web=1 ;;
    contracts/*|tests/fixtures/*|tools/fixtures/*|config.yml)
      validate=1
      case "$f" in tools/fixtures/*.py) add_existing py_tests tools/fixtures/tests/test_*"$name".py || uncovered+=("$f") ;; esac ;;
    simulate/*) rust=1 ;;
    tools/ci/tests_hook.sh|.claude/test-command-hook)
      add_existing py_tests tools/fixtures/tests/test_tests_hook.py || uncovered+=("$f") ;;
    .github/scripts/test-*.sh) add_existing sh_tests "$f" || uncovered+=("$f") ;;
    .github/scripts/*.sh) add_existing sh_tests ".github/scripts/test-$base" || uncovered+=("$f") ;;
    *) uncovered+=("$f") ;;
  esac
}

# run LIBELLÉ COMMANDE… : lance dans le temps qui reste. Un dépassement n'est pas un échec du code.
last_code=0
out="$(mktemp)"
trap 'rm -f "$out"' EXIT
run() {
  local label=$1 left=$(( BUDGET - SECONDS )) start=$SECONDS; shift
  last_code=-1
  if [ "$left" -le 0 ]; then unchecked+=("$label (budget de ${BUDGET} s épuisé)"); return; fi
  echo "== $label"
  timeout -k 10 "$left" "$@" 2>&1 | tee "$out"
  last_code=${PIPESTATUS[0]}
  echo "== $label : $(( SECONDS - start )) s, code $last_code"
  if [ "$last_code" -eq 124 ] || { [ "$last_code" -eq 137 ] && [ "$SECONDS" -ge "$BUDGET" ]; }; then
    unchecked+=("$label (interrompu : budget de ${BUDGET} s dépassé)")
    last_code=-1
  fi
}
verdict() { [ "$last_code" -le 0 ] || failed+=("$1"); }

# Raison pour laquelle Python ne peut pas servir (vide s'il le peut).
python_missing() {
  command -v python3 >/dev/null 2>&1 || { echo "python3 absent du PATH"; return; }
  python3 -c 'import pytest, yaml, numpy, pyarrow, rasterio' >/dev/null 2>&1 \
    || echo "modules Python absents (venv $VENV introuvable ou incomplet)"
}

changed=0
while IFS= read -r -d '' entry; do
  changed=1
  classify "${entry:3}"
done < <(git status --porcelain -z --no-renames --untracked-files=all)

if [ "${#r_tests[@]}" -gt 0 ]; then
  if ! command -v Rscript >/dev/null 2>&1; then
    unchecked+=("tests R (Rscript absent du PATH) : ${!r_tests[*]}")
  elif ! Rscript -e 'for (p in c("testthat","yaml","terra","sf","arrow")) if (!nzchar(system.file(package=p))) quit(status=1)' >/dev/null 2>&1; then
    unchecked+=("tests R (paquets R absents) : ${!r_tests[*]}")
  else
    for t in $(printf '%s\n' "${!r_tests[@]}" | sort); do
      run "testthat $t" Rscript -e 'library(testthat); Sys.setenv(SYLVIGENESE_ROOT = normalizePath(".")); for (f in list.files("R", pattern = "[.]R$", full.names = TRUE)) source(f); test_file(commandArgs(TRUE)[1], reporter = "summary", stop_on_failure = TRUE)' "$t"
      verdict "testthat $t"
    done
  fi
fi

if [ "${#py_tests[@]}" -gt 0 ]; then
  why=$(python_missing)
  if [ -n "$why" ]; then
    unchecked+=("pytest ($why) : ${!py_tests[*]}")
  else
    # Un fichier par session : les modules d'aide de même nom se gênent d'un dossier à l'autre.
    for t in $(printf '%s\n' "${!py_tests[@]}" | sort); do
      run "pytest $t" python3 -m pytest -q -rs -p no:cacheprovider "$t"
      if [ "$last_code" -eq 5 ]; then uncovered+=("$t (aucun test collecté)"); continue; fi
      verdict "pytest $t"
      if grep -Eaq '[0-9]+ skipped' "$out"; then unchecked+=("tests sautés dans $t"); fi
    done
  fi
fi

for t in "${!sh_tests[@]}"; do
  run "$t" sh "$t"
  verdict "$t"
done

if [ "$web" -eq 1 ]; then
  why=$(python_missing)
  if ! command -v node >/dev/null 2>&1 || ! command -v npm >/dev/null 2>&1; then
    unchecked+=("web (node ou npm absent du PATH)")
  elif [ ! -d viewer-web/node_modules ]; then
    unchecked+=("web (viewer-web/node_modules absent : npm ci dans viewer-web)")
  elif [ -n "$why" ]; then
    unchecked+=("web ($why : les tests appellent le validateur)")
  else
    run web bash tools/ci/run_tests.sh web
    verdict web
  fi
fi

if [ "$validate" -eq 1 ]; then
  why=$(python_missing)
  if [ -n "$why" ]; then
    unchecked+=("validate ($why)")
  elif ! command -v make >/dev/null 2>&1; then
    unchecked+=("validate (make absent du PATH)")
  else
    run validate bash tools/ci/run_tests.sh validate
    verdict validate
  fi
fi

# Rust : « cargo test » prend plus de 6 min ; on ne fait que compiler, et seulement si c'est déjà chaud.
if [ "$rust" -eq 1 ]; then
  uncovered+=("simulate : tests Rust non lancés")
  if ! command -v cargo >/dev/null 2>&1; then
    unchecked+=("compilation de simulate (cargo absent du PATH)")
  elif [ ! -d simulate/target ]; then
    unchecked+=("compilation de simulate (jamais compilé dans ce dossier)")
  else
    run "cargo check simulate" cargo check --offline --locked --all-targets --manifest-path simulate/Cargo.toml
    if [ "$last_code" -gt 0 ] && grep -Eaq 'offline|failed to download' "$out"; then
      unchecked+=("compilation de simulate (crates absentes hors ligne)")
    else
      verdict "cargo check simulate"
    fi
  fi
fi

echo "== tests rapides du hook (${SECONDS} s) — la suite complète reste à lancer avant « terminé »"
if [ "$changed" -eq 0 ]; then echo "aucun fichier non commité : rien à tester"; fi
for x in "${unchecked[@]}"; do echo "non vérifié : $x"; done
for x in "${uncovered[@]}"; do echo "non couvert : $x"; done
if [ "${#failed[@]}" -gt 0 ]; then
  for x in "${failed[@]}"; do echo "ÉCHEC : $x" >&2; done
  exit 1
fi
if [ "$changed" -eq 1 ] && [ $(( ${#r_tests[@]} + ${#py_tests[@]} + ${#sh_tests[@]} + web + validate + rust + ${#uncovered[@]} )) -eq 0 ]; then
  echo "documentation seule : aucun test à lancer"
fi
exit 0
