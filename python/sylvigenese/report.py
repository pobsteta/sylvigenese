"""Module `report` (mission 095 ; spec §1 point 3 et §5, « Au-dessus du plafond » ; BRIEF §6, hauteur, règle 4).

Étape du BRIEF codée : §6 (« une hauteur observée supérieure au plafond de la station n'est pas corrigée : elle est
signalée dans `rapport_hauteur.html` ») et la règle « signaler plutôt que deviner » (CLAUDE.md). Il écrit les deux
rapports que la spec promet à l'utilisateur et qu'aucun autre module n'écrivait :
- `rapport_hauteur.html` (+ `rapport_hauteur_cas.csv`, la liste complète) : une ligne par cas où une hauteur dépasse le
  plafond `site_potential` de sa cellule, à t0 (hauteur observée par le MNH, `h0.tif`) et pendant la simulation
  (`hdom_au_dessus_du_plafond`, par cellule et par année, et `dh_arbre_mis_a_zero`, par arbre). Jamais corrigée ;
- `rapport_simulation.html` (+ `rapport_simulation_provisoires.csv`) : contrôles de `sim/run.json`, valeurs mises à
  zéro, signalements de `sim/flags.parquet` comptés par sorte, mentions de la simulation, part des paramètres marqués
  `provisoire` (`params/` et `config.yml`).

Entrées (lues par fichiers, aucun code d'un autre module n'est importé) : `config.yml`, `sim/run.json`,
`sim/flags.parquet`, `sim/cells/year=AAAA`, `sim/trees/year=AAAA`, `grid.tif`, `h0.tif`, `site_potential.tif`,
`params/*.parquet` et `params/*.csv`.
Sorties, à la racine de la zone, comme `rapport_biomes.html` : les quatre fichiers ci-dessus. Tout est écrit dans
`.report_en_cours/`, relu et comparé aux comptes des sorties, puis seulement mis en place ; un refus (code 2, cause
nommée) ne publie rien et laisse les rapports précédents intacts. Le rejeu rend les mêmes octets.

Ce qui manque est dit « non disponible » avec sa raison, jamais remplacé par une valeur. Une sortie de `simulate`
qui n'existe pas (par exemple `trees_dh_set_to_zero`, absent d'un `run.json` d'avant la mission 097) n'est pas
reconstituée : le recoupement est alors dit « non disponible ».
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import html
import json
import math
import os
import re
import shutil
import sys
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq
import rasterio
import yaml

from sylvigenese.common import EXIT_IMPOSSIBLE, EXIT_OK, ModuleError, call_validator, read_config

NAME = "report"
STAGING = ".report_en_cours"
NA = "non disponible"
MAX_HTML_ROWS = 2000          # lignes d'un tableau dans le HTML ; la liste complète est toujours dans le CSV
PARTITION = re.compile(r"^year=(\d{4})$")
MENTION_ECO = "valeurs techniques : trajectoire non validée écologiquement (M3a)"
KIND_CEIL = "hdom_au_dessus_du_plafond"
KIND_DH = "dh_arbre_mis_a_zero"
KIND_T0_FLAGS = (KIND_CEIL,)
PHRASE_BRIEF = ("Une hauteur observée supérieure au plafond de la station n'est pas corrigée : elle est signalée ici, "
                "car elle met en cause soit la potentialité, soit l'essence attribuée (BRIEF, hauteur, règle 4).")

# sorte de signalement -> (ce qu'elle dit, en une phrase). La liste vraie est tenue par simulate (contrat
# contracts/tables/sim/flags.schema.json) ; une sorte absente d'ici est comptée quand même et dite « non décrite ».
KIND_TEXT = {
    KIND_CEIL: "hauteur dominante d'une cellule au-dessus du plafond de sa station, non corrigée (voir rapport_hauteur.html)",
    "hdom_asymptote_korf": "hauteur dominante à l'asymptote de la courbe de Korf : elle n'avance plus",
    "classe_korf": "classe de fertilité de Korf retenue pour une cellule (règle provisoire)",
    KIND_DH: "hausse de hauteur d'un arbre négative, mise à 0 (voir rapport_hauteur.html)",
    "trouee_sans_recrue": "cellule sans hauteur dominante : aucune recrue n'y est créée (décision du 25/11/2026)",
    "trouee_hors_de_portee": "trouée qu'aucun semencier ne peut atteindre : elle reste vide (mode cohorts)",
    "semis_non_simules": "semis non simulés (mode ifn_direct)",
    "stock_initial_en_regime": "stock de semis de t0 déduit des modèles « en régime », non observé (mode cohorts, Q2)",
    "lumiere_et_ombre_seules": "survie des semis fondée sur la lumière et l'ombre seules (mode cohorts, Q3)",
    "ombre_semis_provisoire": "ombre des semis : réglages provisoires et sans source (mode cohorts)",
    "limite_survie_semis_gaudio": "survie des semis de pin sylvestre : la lumière l'explique peu (Gaudio) ; un site, une essence (mode cohorts)",
    "total_cellules_sans_arbre": "total, sur toute la simulation : couples (cellule, année) sans arbre",
    "total_recrues_cellule_vide": "total, sur toute la simulation : recrues dans une cellule vide",
    "total_ser_sans_effet": "total : prédicteurs où la SER est sans effet",
    "total_trouees_sans_recrue": "total, sur toute la simulation : couples (cellule, année) en trouée sans recrue",
    "total_trouees_hors_de_portee": "total, sur toute la simulation : trouées hors de portée",
}
# sortes dont le message, écrit une fois, est recopié tel quel (mentions de la simulation, Q2, Q3 et ombre des semis)
MENTION_KINDS = ("semis_non_simules", "stock_initial_en_regime", "lumiere_et_ombre_seules", "ombre_semis_provisoire",
                 "limite_survie_semis_gaudio")
# total_* de flags -> sorte comptée une à une dont il doit égaler le nombre de lignes
TOTAL_OF = {"total_trouees_sans_recrue": "trouee_sans_recrue", "total_trouees_hors_de_portee": "trouee_hors_de_portee"}

# clé de run.json -> (libellé, sens). L'ordre est celui du rapport.
RUN_CONTROLS = [
    ("zeroed_values", "valeurs mises à zéro", "valeurs |Q| < 1e-9 × max(Q) mises à zéro (spec §6)"),
    ("cells_at_height_ceiling", "couples (cellule, année) au plafond de hauteur",
     "hauteur dominante au plafond de hauteur ; une hauteur au-dessus est signalée, jamais corrigée"),
    ("trees_dh_set_to_zero", "couples (arbre, année) à hausse de hauteur mise à 0",
     "hausse de hauteur négative mise à 0 (spec §5) ; une ligne dh_arbre_mis_a_zero de flags.parquet chacun"),
    ("edge_disks", "disques de concurrence au bord", "couples (arbre, année) dont le disque de 15 m déborde de la grille"),
    ("mixed_cells", "cellules mêlées", "couples (cellule, année) à plusieurs essences (courbe de la plus forte surface terrière)"),
    ("recruits", "recrues", "nombre total de recrues ajoutées"),
    ("deaths", "morts", "nombre total d'arbres morts"),
    ("seedling_stock_limited", "flux de recrues borné par le stock de semis", "mode cohorts : compté, jamais comblé"),
    ("gaps_recolonised", "trouées recolonisées", "mode cohorts : cellules sans H_dom qui ont fini par recruter"),
    ("buffer_cells", "cellules de la zone tampon", "mode cohorts : source de graines seulement"),
]


def say(message: str) -> None:
    print(f"[{NAME}] {message}", file=sys.stderr)


def verdict(label: str, found, expected) -> str:
    """« égal » ou « ÉCART » pour un recoupement de comptes ; un ÉCART est aussi dit sur la sortie d'erreur
    (mission 100), sans changer le code de sortie : le rapport reste écrit, l'écart y est lisible."""
    if found is not None and expected is not None and found == expected:
        return "égal"
    say(f"ÉCART de recoupement : {label} : {found} contre {expected}")
    return "ÉCART"


def root() -> Path:
    return Path(os.environ.get("SYLVIGENESE_ROOT", "."))


def zone_dir(config: dict) -> Path:
    """Même règle que les autres modules : jeu fictif versionné, sinon data/<zone>."""
    zone = config.get("zone")
    if not zone:
        raise ModuleError("config.yml : `zone` manquante")
    if zone == "zone_fictive":
        return root() / "tests" / "fixtures" / "zone_fictive"
    return root() / "data" / zone


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fmt(value: float | None, digits: int = 2) -> str:
    """Nombre à la française (virgule) pour l'HTML ; « non disponible » si la valeur manque."""
    if value is None or (isinstance(value, float) and math.isnan(value)):
        return NA
    return f"{value:.{digits}f}".replace(".", ",")


def csv_num(value: float | None, digits: int = 3) -> str:
    return NA if value is None or (isinstance(value, float) and math.isnan(value)) else f"{value:.{digits}f}"


def percent(part: int, total: int) -> str:
    return NA if not total else f"{100.0 * part / total:.1f} %".replace(".", ",")


# ------------------------------------------------------------------ lecture des sorties
def read_run(zone: Path, config_path: Path) -> dict:
    run_path = zone / "sim" / "run.json"
    if not (zone / "sim").is_dir():
        raise ModuleError(f"{zone / 'sim'} absent : report vient après simulate (relancer make simulate)")
    if not run_path.is_file():
        raise ModuleError(f"{run_path} absent : sim/ sans run.json vient d'un run interrompu ; relancer simulate")
    code = call_validator(["simulate.run", str(run_path)])
    if code != 0:
        raise ModuleError(f"{run_path} non conforme au contrat simulate.run (validateur, code {code})")
    run = json.loads(run_path.read_text(encoding="utf-8"))
    expected = sha256_file(config_path)
    if run.get("config_sha256") != expected:
        raise ModuleError(f"l'empreinte sha256 de config.yml ({expected[:12]}…) diffère de config_sha256 de sim/run.json "
                          f"({str(run.get('config_sha256'))[:12]}…) : sim/ vient d'un autre réglage ; relancer simulate")
    return run


def read_flags(zone: Path) -> pa.Table | None:
    """sim/flags.parquet, ou None s'il n'existe pas (le rapport dit alors « non disponible », jamais « aucun »)."""
    path = zone / "sim" / "flags.parquet"
    if not path.is_file():
        return None
    code = call_validator(["simulate.flags", str(path)])
    if code != 0:
        raise ModuleError(f"{path} non conforme au contrat simulate.flags (validateur, code {code})")
    return pq.read_table(path)


def year_files(zone: Path, table: str) -> dict[int, list[Path]]:
    base = zone / "sim" / table
    found: dict[int, list[Path]] = {}
    if base.is_dir():
        for directory in sorted(base.iterdir()):
            match = PARTITION.match(directory.name)
            if match and directory.is_dir():
                found[int(match.group(1))] = sorted(directory.glob("*.parquet"))
    return found


class Grid:
    """grid.tif (cellules valides, repère) et les deux rasters de hauteur, alignés ou « non disponible »."""

    def __init__(self, zone: Path):
        path = zone / "grid.tif"
        if not path.is_file():
            raise ModuleError(f"{path} introuvable (sortie de prepare)")
        with rasterio.open(path) as src:
            self.width, self.height, self.transform = src.width, src.height, src.transform
            raw = src.read(1)
            self.valid = raw != src.nodata if src.nodata is not None else np.ones(raw.shape, bool)
        self.unavailable: dict[str, str] = {}
        self.h0 = self._layer(zone, "h0.tif")
        self.h_pot = self._layer(zone, "site_potential.tif")

    def _layer(self, zone: Path, name: str) -> np.ndarray | None:
        path = zone / name
        if not path.is_file():
            self.unavailable[name] = f"{name} absent de la zone"
            return None
        with rasterio.open(path) as src:
            if (src.width, src.height, src.transform) != (self.width, self.height, self.transform):
                raise ModuleError(f"{name} n'est pas aligné sur grid.tif")
            if src.count != 1:
                raise ModuleError(f"{name} : {src.count} bandes, une seule attendue")
            data = src.read(1).astype("float64")
            if src.nodata is not None:
                data[data == src.nodata] = np.nan
        data[~np.isfinite(data)] = np.nan
        return data

    def centre(self, cell_id: int) -> tuple[float, float]:
        row, col = divmod(cell_id, self.width)
        return (self.transform.c + (col + 0.5) * self.transform.a, self.transform.f + (row + 0.5) * self.transform.e)

    def cell_of(self, x: float, y: float) -> int | None:
        col = math.floor((x - self.transform.c) / self.transform.a)
        row = math.floor((y - self.transform.f) / self.transform.e)
        if not (0 <= col < self.width and 0 <= row < self.height):
            return None
        return row * self.width + col

    def ceiling(self, cell_id: int) -> float | None:
        if self.h_pot is None:
            return None
        value = self.h_pot[divmod(cell_id, self.width)]
        return None if math.isnan(value) else float(value)


def dominant_species(files: dict[int, list[Path]], wanted: dict[int, set[int]]) -> dict[tuple[int, int], str]:
    """(année, cellule) -> essence de plus forte surface terrière (celle de la courbe de hauteur, spec T5) ; à égalité,
    le plus petit code. Une cellule sans ligne de surface terrière positive n'a pas d'entrée."""
    out: dict[tuple[int, int], str] = {}
    for year, cells in wanted.items():
        if year not in files or not cells:
            continue
        table = pa.concat_tables([pq.read_table(f, columns=["cell_id", "species", "basal_area_m2_ha"]) for f in files[year]])
        table = table.filter(pc.is_in(table["cell_id"], pa.array(sorted(cells), type=table.schema.field("cell_id").type)))
        best: dict[int, tuple[float, str]] = {}
        for row in table.to_pylist():
            g = row["basal_area_m2_ha"]
            if g is None or not g > 0:
                continue
            cell, sp = int(row["cell_id"]), str(row["species"])
            if cell not in best or g > best[cell][0] or (g == best[cell][0] and sp < best[cell][1]):
                best[cell] = (g, sp)
        out.update({(year, cell): sp for cell, (_, sp) in best.items()})
    return out


def cells_with_height(files: dict[int, list[Path]]) -> tuple[int, int, dict[int, int]]:
    """(couples (cellule, année) avec une hauteur dominante, cellules distinctes à la première année, par année)."""
    per_year: dict[int, int] = {}
    for year, paths in files.items():
        ids: set[int] = set()
        for f in paths:
            t = pq.read_table(f, columns=["cell_id", "h_dom_m"])
            keep = t.filter(pc.is_valid(t["h_dom_m"]))
            ids.update(keep["cell_id"].to_pylist())
        per_year[year] = len(ids)
    first = per_year[min(per_year)] if per_year else 0
    return sum(per_year.values()), first, per_year


def trees_of_flags(files: dict[int, list[Path]], wanted: dict[int, set[str]]) -> dict[tuple[int, str], dict]:
    """(année, tree_id) -> ligne de sim/trees (essence, x, y, h) pour les arbres signalés."""
    out: dict[tuple[int, str], dict] = {}
    for year, ids in wanted.items():
        if year not in files:
            continue
        for f in files[year]:
            t = pq.read_table(f, columns=["tree_id", "species", "x", "y", "h"])
            t = t.filter(pc.is_in(t["tree_id"], pa.array(sorted(ids), type=pa.string())))
            for row in t.to_pylist():
                out[(year, row["tree_id"])] = row
    return out


# ------------------------------------------------------------------ rapport_hauteur
class Heights:
    """Les cas de dépassement du plafond, une liste par sorte de cas, et ce qui manque (raison par entrée)."""

    def __init__(self, zone: Path, run: dict, flags: pa.Table | None, grid: Grid):
        self.t0 = int(run["t0"])
        self.unavailable: list[tuple[str, str]] = []         # (ce qui manque, pourquoi)
        self.na_t0: str | None = None                        # raison pour laquelle les cas à t0 manquent
        self.na_flags = flags is None
        self.cases_t0: list[dict] = []
        self.cases_cells: list[dict] = []
        self.cases_trees: list[dict] = []
        self.observed_cells = 0                              # cellules avec une hauteur observée et un plafond
        cells = year_files(zone, "cells")
        trees = year_files(zone, "trees")
        if grid.unavailable:
            self.na_t0 = " ; ".join(grid.unavailable.values())
            self.unavailable.append(("cas à t0", self.na_t0))
        if not cells:
            self.unavailable.append(("essence attribuée", "sim/cells absent : aucune essence ne peut être donnée"))
        self.n_couples, self.n_cells_t0, self.cells_per_year = cells_with_height(cells)

        flag_rows = [] if flags is None else flags.to_pylist()
        ceil_rows = [r for r in flag_rows if r["kind"] == KIND_CEIL]
        dh_rows = [r for r in flag_rows if r["kind"] == KIND_DH]
        self.n_ceil_flags = len(ceil_rows)
        self.t0_flag_cells = {int(r["entity"]) for r in ceil_rows if r["year"] <= self.t0}

        wanted: dict[int, set[int]] = defaultdict(set)
        t0_cells: list[int] = []
        if self.na_t0 is None:
            both = grid.valid & np.isfinite(grid.h0) & np.isfinite(grid.h_pot)
            self.observed_cells = int(both.sum())
            t0_cells = np.flatnonzero((both & (grid.h0 > grid.h_pot)).ravel()).tolist()
            wanted[self.t0].update(t0_cells)
        for r in ceil_rows:
            if r["year"] > self.t0:
                wanted[r["year"]].add(int(r["entity"]))
        tree_ids: dict[int, set[str]] = defaultdict(set)
        for r in dh_rows:
            tree_ids[r["year"]].add(r["entity"])
        tree_lines = trees_of_flags(trees, tree_ids) if dh_rows else {}
        for (year, _), row in tree_lines.items():
            cell = grid.cell_of(row["x"], row["y"])
            if cell is not None:
                wanted[year].add(cell)
        species = dominant_species(cells, wanted)

        for cell in t0_cells:
            h, cap = float(grid.h0[divmod(cell, grid.width)]), float(grid.h_pot[divmod(cell, grid.width)])
            self.cases_t0.append(self._case("t0_mnh", cell, self.t0, species.get((self.t0, cell)), h, cap, grid))
        if flags is None:
            self.unavailable.append(("cas pendant la simulation", "sim/flags.parquet absent : rien ne dit s'il y en a"))
        for r in ceil_rows:
            if r["year"] > self.t0:
                cell = int(r["entity"])
                self.cases_cells.append(self._case("simulation_cellule", cell, r["year"], species.get((r["year"], cell)),
                                                   r["value"], grid.ceiling(cell), grid))
        missing_trees = 0
        for r in dh_rows:
            row = tree_lines.get((r["year"], r["entity"]))
            if row is None:
                missing_trees += 1
                case = self._case("simulation_arbre", None, r["year"], None, None, None, grid)
            else:
                cell = grid.cell_of(row["x"], row["y"])
                case = self._case("simulation_arbre", cell, r["year"], row["species"], row["h"],
                                  None if cell is None else grid.ceiling(cell), grid)
                if cell is None:
                    case.update({"x": row["x"], "y": row["y"]})
            case.update({"tree_id": r["entity"], "part": r["value"]})
            self.cases_trees.append(case)
        if missing_trees:
            self.unavailable.append((f"cellule, essence, hauteur et plafond de {missing_trees} arbre(s) dont la hausse a été "
                                     "mise à 0", "l'arbre n'est pas dans sim/trees de l'année du signalement"))
        no_species = sum(1 for c in self.cases_t0 + self.cases_cells if c["essence"] is None)
        if no_species:
            self.unavailable.append((f"essence attribuée de {no_species} cas de cellule",
                                     "aucune surface terrière positive dans sim/cells pour cette cellule et cette année"))

        def by_gap(c: dict) -> tuple:
            return (0 if c["ecart"] is not None else 1, -(c["ecart"] or 0.0), c["annee"], c["cell_id"] or 0)

        self.cases_t0.sort(key=by_gap)
        self.cases_cells.sort(key=by_gap)
        self.cases_trees.sort(key=lambda c: (c["annee"], c["tree_id"]))

    @staticmethod
    def _case(kind: str, cell: int | None, year: int, species: str | None, height: float | None, cap: float | None,
              grid: Grid) -> dict:
        x, y = (None, None) if cell is None else grid.centre(cell)
        gap = None if height is None or cap is None else float(height) - float(cap)
        return {"cas": kind, "cell_id": cell, "x": x, "y": y, "annee": year, "essence": species,
                "hauteur": None if height is None else float(height), "plafond": cap, "ecart": gap,
                "tree_id": "", "part": None}

    @property
    def cell_ids_in_sim(self) -> set[int]:
        return {c["cell_id"] for c in self.cases_cells}


CASE_COLUMNS = ["cas", "cell_id", "x_est", "y_nord", "annee", "essence", "tree_id", "hauteur_m", "plafond_m", "ecart_m",
                "part_f_rel_d"]


def write_cases_csv(path: Path, heights: Heights) -> int:
    n = 0
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(CASE_COLUMNS)
        for c in heights.cases_t0 + heights.cases_cells + heights.cases_trees:
            writer.writerow([c["cas"], NA if c["cell_id"] is None else c["cell_id"], csv_num(c["x"], 2), csv_num(c["y"], 2),
                             c["annee"], NA if c["essence"] is None else c["essence"], c["tree_id"],
                             csv_num(c["hauteur"]), csv_num(c["plafond"]), csv_num(c["ecart"]),
                             "" if c["part"] is None else csv_num(c["part"], 4)])
            n += 1
    return n


STYLE = ("<style>body{font-family:sans-serif;max-width:70em;margin:1em auto}table{border-collapse:collapse}"
         "td,th{border:1px solid #999;padding:2px 6px;text-align:right}td.t,th.t{text-align:left}"
         "p.na{background:#fff3cd;padding:4px 8px}</style>")


def esc(value) -> str:
    return html.escape(str(value), quote=False)


def count_span(name: str, value: int) -> str:
    """Un compte relu par la validation (data-compte) : le rapport doit rendre les comptes des sorties."""
    return f'<span data-compte="{esc(name)}">{value}</span>'


def table(headers: list[tuple[str, bool]], rows: list[list[str]]) -> str:
    """headers : (titre, aligné à gauche) ; les cellules de rows sont du HTML déjà échappé."""
    head = "".join(f'<th class="t">{esc(h)}</th>' if left else f"<th>{esc(h)}</th>" for h, left in headers)
    body = "".join("<tr>" + "".join(f'<td class="t">{c}</td>' if headers[i][1] else f"<td>{c}</td>"
                                    for i, c in enumerate(row)) + "</tr>" for row in rows)
    return f"<table><tr>{head}</tr>{body}</table>"


def html_cases(cases: list[dict], with_tree: bool) -> str:
    shown = cases[:MAX_HTML_ROWS]
    headers = [("cellule", False), ("x est (m)", False), ("y nord (m)", False), ("année", False), ("essence attribuée", True)]
    if with_tree:
        headers.append(("arbre", True))
    headers += [("hauteur (m)", False), ("plafond (m)", False), ("écart (m)", False)]
    if with_tree:
        headers.append(("part f(rel_d)", False))
    rows = []
    for c in shown:
        row = [NA if c["cell_id"] is None else str(c["cell_id"]), fmt(c["x"], 1), fmt(c["y"], 1), str(c["annee"]),
               esc(NA if c["essence"] is None else c["essence"])]
        if with_tree:
            row.append(esc(c["tree_id"]))
        row += [fmt(c["hauteur"]), fmt(c["plafond"]), fmt(c["ecart"])]
        if with_tree:
            row.append(fmt(c["part"], 4))
        rows.append(row)
    text = table(headers, rows)
    if len(cases) > len(shown):
        text += (f"<p>Le tableau montre les {len(shown)} premiers des {len(cases)} cas (écart décroissant) ; la liste "
                 "complète est dans rapport_hauteur_cas.csv.</p>")
    return text


def render_height_report(zone: Path, heights: Heights, run: dict) -> str:
    n0, nc, nt = len(heights.cases_t0), len(heights.cases_cells), len(heights.cases_trees)
    distinct = len(heights.cell_ids_in_sim)
    parts = ["<!doctype html>", '<html lang="fr"><head><meta charset="utf-8"><title>Rapport de hauteur</title>', STYLE,
             "</head><body>", "<h1>Hauteur : dépassements du plafond de la station</h1>",
             f"<p><strong>{esc(MENTION_ECO)}</strong>. Zone : {esc(zone.name)}. Release : "
             f"{esc(run.get('release', NA + ' (run.json sans release)'))}. t0 = {heights.t0}.</p>",
             f"<p>{esc(PHRASE_BRIEF)} Aucune hauteur n'est corrigée dans ce rapport ni dans la simulation.</p>",
             "<p>Le plafond est <code>site_potential.tif</code> (une bande, m). Environ 10 % des adultes appris dépassent "
             "leur hauteur potentielle par construction de <code>h_pot</code> (docs/referentiels/entrees-externes.md) : "
             "un dépassement n'est donc pas à lui seul une anomalie.</p>",
             "<h2>Résumé</h2>"]
    rows = []
    if heights.na_t0 is None:
        rows.append(["à t0, hauteur observée (MNH, h0.tif)", count_span("cas_t0", n0),
                     f"{percent(n0, heights.observed_cells)} des {heights.observed_cells} cellules à hauteur observée"])
    else:
        rows.append(["à t0, hauteur observée (MNH, h0.tif)", NA, esc(heights.na_t0)])
    if heights.na_flags:
        rows.append(["pendant la simulation, cellules (couples cellule, année)", NA, "sim/flags.parquet absent"])
        rows.append(["pendant la simulation, arbres dont la hausse a été mise à 0", NA, "sim/flags.parquet absent"])
    else:
        rows.append(["pendant la simulation, cellules (couples cellule, année)", count_span("cas_simulation_cellules", nc),
                     f"{distinct} cellule(s) distincte(s), soit {percent(distinct, heights.n_cells_t0)} des "
                     f"{heights.n_cells_t0} cellules à hauteur dominante à t0 ; {percent(nc, heights.n_couples)} des "
                     f"{heights.n_couples} couples (cellule, année) à hauteur dominante"])
        rows.append(["pendant la simulation, arbres dont la hausse a été mise à 0 (dH &lt; 0, spec §5)",
                     count_span("cas_simulation_arbres", nt), "arbres-années ; un arbre est compté chaque année où cela arrive"])
    parts.append(table([("cas", True), ("nombre", False), ("part ou précision", True)], rows))

    parts.append("<h2>Contrôles de cohérence</h2><ul>")
    if not heights.na_flags and "cells_at_height_ceiling" in run:
        egal = verdict(f"{KIND_CEIL} de flags.parquet et cells_at_height_ceiling de run.json",
                       run.get("cells_at_height_ceiling"), heights.n_ceil_flags)
        parts.append(f"<li>signalements {KIND_CEIL} de flags.parquet : {heights.n_ceil_flags} ; "
                     f"<code>cells_at_height_ceiling</code> de run.json : {esc(run.get('cells_at_height_ceiling', NA))} "
                     f"({egal}).</li>")
    if not heights.na_flags:
        if "trees_dh_set_to_zero" in run:
            egal = verdict(f"{KIND_DH} de flags.parquet et trees_dh_set_to_zero de run.json",
                           run["trees_dh_set_to_zero"], len(heights.cases_trees))
            parts.append(f"<li>signalements {KIND_DH} de flags.parquet : {len(heights.cases_trees)} ; "
                         f"<code>trees_dh_set_to_zero</code> de run.json : {esc(run['trees_dh_set_to_zero'])} ({egal}).</li>")
        else:
            parts.append(f"<li>signalements {KIND_DH} de flags.parquet : {len(heights.cases_trees)} ; "
                         f"<code>trees_dh_set_to_zero</code> de run.json : {NA} (absent de ce run.json, écrit avant la mission 097).</li>")
    if heights.na_t0 is None and not heights.na_flags:
        both = len(heights.t0_flag_cells & {c["cell_id"] for c in heights.cases_t0})
        only_h0 = n0 - both
        only_flag = len(heights.t0_flag_cells) - both
        parts.append(f"<li>à t0, cellules au-dessus du plafond selon h0.tif : {n0} ; selon le signalement de simulate "
                     f"(hauteur dominante de t0) : {len(heights.t0_flag_cells)} ; communes : {both} ; seulement h0.tif : "
                     f"{only_h0} ; seulement simulate : {only_flag}. Les deux hauteurs ne sont pas la même mesure : "
                     "h0.tif est la hauteur du MNH, simulate signale la hauteur dominante de ses arbres.</li>")
    parts.append("</ul>")

    parts.append("<h2>À t0 : hauteur observée (MNH) au-dessus du plafond</h2>")
    parts.append("<p>L'essence attribuée est celle de plus forte surface terrière de la cellule à t0 (sim/cells), à "
                 "égalité le plus petit code : c'est l'essence qui porte la courbe de hauteur dans simulate "
                 "(ADR 0008).</p>")
    if heights.na_t0 is not None:
        parts.append(f'<p class="na">{NA} : {esc(heights.na_t0)}.</p>')
    elif heights.cases_t0:
        parts.append(html_cases(heights.cases_t0, with_tree=False))
    else:
        parts.append("<p>Aucune cellule au-dessus du plafond à t0.</p>")

    parts.append("<h2>Pendant la simulation : hauteur dominante d'une cellule au-dessus du plafond</h2>")
    parts.append("<p>Une ligne par cellule et par année signalée (hauteur dominante de début d'année, "
                 "<code>hdom_au_dessus_du_plafond</code>), après t0 ; l'essence attribuée est celle de plus forte surface "
                 "terrière de la cellule cette année-là (sim/cells). Les signalements de t0 ne sont pas répétés ici : "
                 "ils sont recoupés avec h0.tif plus haut.</p>")
    if heights.na_flags:
        parts.append(f'<p class="na">{NA} : sim/flags.parquet absent.</p>')
    elif heights.cases_cells:
        by_year = Counter(c["annee"] for c in heights.cases_cells)
        parts.append("<h3>Par année</h3>")
        parts.append(table([("année", False), ("cellules signalées", False)],
                           [[str(y), str(n)] for y, n in sorted(by_year.items())]))
        parts.append("<h3>Cas</h3>")
        parts.append(html_cases(heights.cases_cells, with_tree=False))
    else:
        parts.append("<p>Aucune cellule signalée après t0.</p>")

    parts.append("<h2>Pendant la simulation : hausse de hauteur d'un arbre mise à 0</h2>")
    parts.append("<p>Règle « si dH &lt; 0 alors dH = 0 » (spec §5), sans fonction min. Une ligne par arbre et par année "
                 "(<code>dh_arbre_mis_a_zero</code>). La cellule, l'essence et la hauteur de l'arbre (fin d'année) viennent de "
                 "sim/trees ; l'écart est la hauteur de l'arbre moins le plafond de sa cellule (il peut être négatif : "
                 "c'est la hauteur dominante de la cellule qui est au-dessus du plafond, pas forcément chaque arbre).</p>")
    if heights.na_flags:
        parts.append(f'<p class="na">{NA} : sim/flags.parquet absent.</p>')
    elif heights.cases_trees:
        parts.append(html_cases(heights.cases_trees, with_tree=True))
    else:
        parts.append("<p>Aucune hausse de hauteur mise à 0 (aucun signalement dh_arbre_mis_a_zero).</p>")

    parts.append("<h2>Données non disponibles</h2>")
    if heights.unavailable:
        parts.append(table([("quoi", True), ("pourquoi", True)], [[esc(a), esc(b)] for a, b in heights.unavailable]))
    else:
        parts.append("<p>Aucune.</p>")
    parts.append("<p>Liste complète des cas : rapport_hauteur_cas.csv (cellule, centre de cellule en EPSG:2154, année, essence, "
                 "hauteur, plafond, écart).</p></body></html>")
    return "\n".join(parts)


# ------------------------------------------------------------------ rapport_simulation
def param_rows(zone: Path) -> tuple[list[dict], list[tuple[str, str]]]:
    """Lignes de params/ (fichier, essence, modèle, terme, source, provisoire) et les fichiers sans colonne provisoire."""
    rows: list[dict] = []
    without: list[tuple[str, str]] = []
    folder = zone / "params"
    if not folder.is_dir():
        return rows, [("params/", "dossier absent de la zone")]

    def truth(value) -> bool | None:
        if isinstance(value, bool):
            return value
        if value is None:
            return None
        text = str(value).strip().lower()
        return True if text in ("true", "1", "vrai") else False if text in ("false", "0", "faux") else None

    def pick(record: dict, names: tuple[str, ...]) -> str:
        for name in names:
            if record.get(name) not in (None, ""):
                return str(record[name])
        return ""

    for path in sorted(folder.iterdir()):
        if path.suffix == ".parquet":
            records = pq.read_table(path).to_pylist()
        elif path.suffix == ".csv":
            with path.open(encoding="utf-8", newline="") as stream:
                records = list(csv.DictReader(stream))
        else:
            continue
        if not records or "provisoire" not in records[0]:
            without.append((path.name, "pas de colonne `provisoire` : lignes non décomptées" if records else "fichier vide"))
            continue
        for r in records:
            flag = truth(r.get("provisoire"))
            rows.append({"fichier": path.name, "essence": pick(r, ("species", "essence", "cd_ref")),
                         "modele": pick(r, ("model", "modele", "stage")), "terme": pick(r, ("term", "terme")),
                         "source": pick(r, ("source", "source_biblio")), "provisoire": flag})
    return rows, without


def config_provisional(node, path: str = "") -> list[tuple[str, int]]:
    """Blocs de config.yml marqués `provisoire: true` : (chemin, nombre de réglages qu'ils couvrent, feuilles)."""
    found: list[tuple[str, int]] = []
    if isinstance(node, dict):
        if node.get("provisoire") is True:
            def leaves(sub) -> int:
                if isinstance(sub, dict):
                    return sum(leaves(v) for k, v in sub.items() if k not in ("provisoire", "mention"))
                return 1
            found.append((path or "(racine)", leaves(node)))
            return found
        for key, value in node.items():
            found += config_provisional(value, f"{path}.{key}" if path else str(key))
    return found


def render_simulation_report(zone: Path, run: dict, flags: pa.Table | None, config: dict, prov_rows: list[dict],
                             prov_without: list[tuple[str, str]], counts: dict[str, int]) -> str:
    parts = ["<!doctype html>", '<html lang="fr"><head><meta charset="utf-8"><title>Rapport de simulation</title>', STYLE,
             "</head><body>", "<h1>Simulation : contrôles, valeurs mises à zéro, paramètres provisoires</h1>",
             f"<p><strong>{esc(MENTION_ECO)}</strong>. Zone : {esc(zone.name)}.</p>",
             "<h2>Exécution</h2>"]
    release = run.get("release")
    rows = [["release de simulate", esc(release) if release else f"{NA} (run.json sans la clé release, écrit avant la mission 087)"]]
    for key, label in (("level", "niveau"), ("recruitment", "mode de recrutement"), ("seed", "graine"), ("t0", "année de départ t0"),
                       ("years", "années simulées"), ("threads", "fils de calcul"), ("duration_s", "durée (s)"),
                       ("config_sha256", "empreinte SHA-256 de config.yml")):
        rows.append([label, esc(run[key]) if key in run else NA + " (clé absente de run.json)"])
    peak = run.get("memory_peak_rss_bytes", "absent")
    rows.append(["mémoire estimée avant le premier pas (octets)", esc(run.get("memory_estimate_bytes", NA))])
    rows.append(["pic de mémoire résidente (octets)", NA + " (hors de Linux, ou clé absente)" if peak in (None, "absent") else esc(peak)])
    parts.append(table([("quoi", True), ("valeur", True)], rows))

    parts.append("<h2>Ce que la simulation ne simule pas</h2>")
    if "not_simulated" in run:
        parts.append("<ul>" + "".join(f"<li>{esc(x)}</li>" for x in run["not_simulated"]) + "</ul>")
    else:
        parts.append(f'<p class="na">{NA} : run.json sans la clé not_simulated (écrit en M3a, avant le mode de recrutement).</p>')

    parts.append("<h2>Contrôles de run.json</h2>")
    ctrl = []
    for key, label, meaning in RUN_CONTROLS:
        ctrl.append([esc(label), esc(run[key]) if key in run else NA + " (absent de ce run.json : mode ou version)",
                     esc(meaning), esc(key)])
    parts.append(table([("contrôle", True), ("valeur", False), ("sens", True), ("clé", True)], ctrl))
    parts.append(f"<p>Valeurs mises à zéro (<code>zeroed_values</code>) : {count_span('zeroed_values', int(run['zeroed_values']))}"
                 " (|Q| &lt; 1e-9 × max(Q), spec §6). Ce n'est pas la hausse de hauteur mise à 0, qui est comptée dans "
                 "rapport_hauteur.html.</p>")
    parts.append("<h3>Sorties de domaine des termes lisses (valeur bornée au bord des nœuds)</h3>")
    domain = run.get("domain_outputs", {})
    parts.append(table([("variable", True), ("au-dessus du dernier nœud", False), ("sous le premier nœud", False)],
                       [[esc(k), str(v["above"]), str(v["below"])] for k, v in sorted(domain.items())]))

    parts.append("<h2>Signalements de flags.parquet, par sorte</h2>")
    check_rows: list[list[str]] = []
    if flags is None:
        parts.append(f'<p class="na">{NA} : sim/flags.parquet absent.</p>')
    else:
        by_kind: dict[str, list[dict]] = defaultdict(list)
        for r in flags.to_pylist():
            by_kind[r["kind"]].append(r)
        rows = []
        for kind in sorted(by_kind):
            lines = by_kind[kind]
            years = [r["year"] for r in lines]
            rows.append([esc(kind), count_span(f"flags_{kind}", len(lines)), f"{min(years)} à {max(years)}",
                         esc(KIND_TEXT.get(kind, "sorte non décrite par ce rapport (ajoutée à simulate depuis)"))])
        if rows:
            parts.append(table([("sorte", True), ("lignes", False), ("années", False), ("sens", True)], rows))
        else:
            parts.append("<p>Aucun signalement (flags.parquet est vide).</p>")
        for kind in ("trouee_sans_recrue", "trouee_hors_de_portee", KIND_DH):
            if kind not in by_kind:
                parts.append(f"<p>{esc(kind)} : 0 ligne.</p>")
        parts.append("<h3>Mentions de la simulation (Q2, Q3, ombre des semis, limite de Gaudio)</h3>")
        mentions = [(k, by_kind[k][0]["message"]) for k in MENTION_KINDS if k in by_kind]
        if mentions:
            parts.append("<ul>" + "".join(f"<li><strong>{esc(k)}</strong> : {esc(m)}</li>" for k, m in mentions) + "</ul>")
        else:
            parts.append("<p>Aucune de ces mentions n'est écrite par ce run.</p>")
        # contrôles croisés run.json / flags.parquet
        if "cells_at_height_ceiling" in run:
            n = len(by_kind.get(KIND_CEIL, []))
            check_rows.append([esc(f"{KIND_CEIL} : lignes de flags.parquet et cells_at_height_ceiling de run.json"),
                               str(n), esc(run["cells_at_height_ceiling"]),
                               verdict(f"{KIND_CEIL} de flags.parquet et cells_at_height_ceiling de run.json",
                                       n, run["cells_at_height_ceiling"])])
        n_dh = len(by_kind.get(KIND_DH, []))
        if "trees_dh_set_to_zero" in run:
            check_rows.append([esc(f"{KIND_DH} : lignes de flags.parquet et trees_dh_set_to_zero de run.json"),
                               str(n_dh), esc(run["trees_dh_set_to_zero"]),
                               verdict(f"{KIND_DH} de flags.parquet et trees_dh_set_to_zero de run.json",
                                       n_dh, run["trees_dh_set_to_zero"])])
        else:
            check_rows.append([esc(f"{KIND_DH} : lignes de flags.parquet et trees_dh_set_to_zero de run.json"),
                               str(n_dh), NA + " (absent de ce run.json)", NA])
        for total, kind in TOTAL_OF.items():
            if total in by_kind:
                value = by_kind[total][0]["value"]
                n = len(by_kind.get(kind, []))
                check_rows.append([esc(f"{kind} : lignes et {total}"), str(n), esc(None if value is None else int(value)),
                                   verdict(f"{kind} de flags.parquet et {total}", None if value is None else int(value), n)])
        parts.append("<h3>Comptes recoupés</h3>")
        parts.append(table([("contrôle", True), ("flags.parquet", False), ("autre sortie", False), ("verdict", True)], check_rows)
                     if check_rows else "<p>Aucun recoupement possible.</p>")

    parts.append("<h2>Paramètres marqués provisoires</h2>")
    total, prov = len(prov_rows), sum(1 for r in prov_rows if r["provisoire"] is True)
    unknown = sum(1 for r in prov_rows if r["provisoire"] is None)
    share_run = run.get("provisional_share")
    parts.append(f"<p>Part des paramètres utilisés marqués provisoires, selon run.json (<code>provisional_share</code>) : "
                 f"{fmt(share_run, 3) if share_run is not None else NA}.</p>")
    parts.append(f"<p>Part des lignes de params/ marquées <code>provisoire</code> : {count_span('params_provisoires', prov)} sur "
                 f"{count_span('params_lignes', total)} ({percent(prov, total)}"
                 + (f" ; {unknown} ligne(s) sans valeur de provisoire, non comptées provisoires" if unknown else "")
                 + "). Ces deux parts ne mesurent pas la même chose : l'une compte les paramètres lus par simulate, l'autre les "
                 "lignes des fichiers de params/.</p>")
    groups: dict[tuple[str, str], list[dict]] = defaultdict(list)
    for r in prov_rows:
        groups[(r["fichier"], r["modele"])].append(r)
    rows = []
    for (fichier, modele), lines in sorted(groups.items()):
        n_prov = sum(1 for r in lines if r["provisoire"] is True)
        sources = sorted({r["source"] for r in lines if r["source"]})
        shown = ", ".join(sources[:3]) + (f" … ({len(sources)} sources)" if len(sources) > 3 else "")
        rows.append([esc(fichier), esc(modele or "—"), str(n_prov), str(len(lines)), esc(shown or "—")])
    if rows:
        parts.append(table([("fichier", True), ("modèle", True), ("lignes provisoires", False), ("lignes", False),
                            ("sources", True)], rows))
    if prov_without:
        parts.append("<h3>Fichiers de params/ non décomptés</h3>")
        parts.append(table([("fichier", True), ("pourquoi", True)], [[esc(a), esc(b)] for a, b in prov_without]))
    parts.append("<p>Liste ligne à ligne des paramètres provisoires : rapport_simulation_provisoires.csv.</p>")
    parts.append("<h3>Réglages provisoires de config.yml</h3>")
    blocks = config_provisional(config)
    if blocks:
        parts.append(table([("bloc", True), ("réglages couverts", False)], [[esc(p), str(n)] for p, n in blocks]))
        parts.append("<p>Ces réglages sont d'affichage (jamais lus par le moteur) ; ils ne sont pas dans la part ci-dessus.</p>")
    else:
        parts.append("<p>Aucun bloc de config.yml n'est marqué <code>provisoire: true</code>.</p>")
    parts.append("</body></html>")
    return "\n".join(parts)


def write_provisional_csv(path: Path, prov_rows: list[dict]) -> int:
    n = 0
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["fichier", "essence", "modele", "terme", "source"])
        for r in prov_rows:
            if r["provisoire"] is True:
                writer.writerow([r["fichier"], r["essence"], r["modele"], r["terme"], r["source"]])
                n += 1
    return n


# ------------------------------------------------------------------ validation de ce qui est écrit
def read_counts(path: Path) -> dict[str, int]:
    """Comptes `data-compte` d'un rapport relu depuis le disque."""
    text = path.read_text(encoding="utf-8")
    return {m.group(1): int(m.group(2)) for m in re.finditer(r'data-compte="([^"]+)">(\d+)<', text)}


def validate_written(staging: Path, expected: dict[str, dict[str, int]], csv_rows: dict[str, int]) -> None:
    """Le fichier existe, il est lisible, ses comptes égalent ceux des sorties (mission 095).

    Il compare les comptes écrits dans les pages (`data-compte`) aux comptes EN MÉMOIRE, ceux que `run_report` a
    calculés pour écrire ces pages : il attrape un rendu qui se trompe, pas un calcul faux en amont. Le recomptage
    indépendant, depuis les fichiers bruts (rasters, flags.parquet, sim/cells, run.json), est fait par
    `tests/post/test_report_chaine.py`."""
    for name, wanted in expected.items():
        path = staging / name
        if not path.is_file() or path.stat().st_size == 0:
            raise ModuleError(f"{name} n'a pas été écrit")
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError as error:
            raise ModuleError(f"{name} illisible : {error}") from error
        if "<html" not in text or "</html>" not in text:
            raise ModuleError(f"{name} n'est pas un document HTML complet")
        if re.search(r'(?:src|href)="https?://', text):
            raise ModuleError(f"{name} n'est pas autonome : ressource en ligne")
        got = read_counts(path)
        for key, value in wanted.items():
            if got.get(key) != value:
                raise ModuleError(f"{name} : le compte {key} vaut {got.get(key)} dans le fichier, {value} dans les sorties")
    for name, n in csv_rows.items():
        with (staging / name).open(encoding="utf-8", newline="") as stream:
            lines = sum(1 for _ in csv.reader(stream)) - 1
        if lines != n:
            raise ModuleError(f"{name} : {lines} ligne(s) écrite(s), {n} attendue(s)")


# ------------------------------------------------------------------ commande
def run_report(config_path: Path) -> list[Path]:
    config = read_config(config_path)
    code = call_validator(["config", str(config_path)])
    if code != 0:
        raise ModuleError(f"config.yml non conforme (validateur, code {code})")
    zone = zone_dir(config)
    run = read_run(zone, config_path)
    flags = read_flags(zone)
    grid = Grid(zone)
    heights = Heights(zone, run, flags, grid)
    prov_rows, prov_without = param_rows(zone)
    say(f"{len(heights.cases_t0)} cas à t0, {len(heights.cases_cells)} cellule(s)-années et {len(heights.cases_trees)} "
        f"arbre(s)-années en simulation ; {sum(1 for r in prov_rows if r['provisoire'] is True)} ligne(s) de params provisoires")

    staging = zone / STAGING
    if staging.exists():
        say(f"{staging} reste d'une exécution interrompue : effacé")
        shutil.rmtree(staging)
    staging.mkdir()
    try:
        n_cases = write_cases_csv(staging / "rapport_hauteur_cas.csv", heights)
        n_prov_csv = write_provisional_csv(staging / "rapport_simulation_provisoires.csv", prov_rows)
        (staging / "rapport_hauteur.html").write_text(render_height_report(zone, heights, run), encoding="utf-8")
        counts_flags = Counter(flags["kind"].to_pylist()) if flags is not None else Counter()
        total_prov = sum(1 for r in prov_rows if r["provisoire"] is True)
        (staging / "rapport_simulation.html").write_text(
            render_simulation_report(zone, run, flags, config, prov_rows, prov_without, dict(counts_flags)), encoding="utf-8")
        expected_h = {"cas_t0": len(heights.cases_t0)} if heights.na_t0 is None else {}
        if not heights.na_flags:
            expected_h.update({"cas_simulation_cellules": len(heights.cases_cells),
                               "cas_simulation_arbres": len(heights.cases_trees)})
        expected_s = {"zeroed_values": int(run["zeroed_values"]), "params_lignes": len(prov_rows), "params_provisoires": total_prov}
        expected_s.update({f"flags_{k}": n for k, n in counts_flags.items()})
        validate_written(staging, {"rapport_hauteur.html": expected_h, "rapport_simulation.html": expected_s},
                         {"rapport_hauteur_cas.csv": n_cases, "rapport_simulation_provisoires.csv": n_prov_csv})
        written = []
        for name in ("rapport_hauteur.html", "rapport_hauteur_cas.csv", "rapport_simulation.html",
                     "rapport_simulation_provisoires.csv"):
            os.replace(staging / name, zone / name)
            written.append(zone / name)
    finally:
        shutil.rmtree(staging, ignore_errors=True)
    return written


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog=NAME, exit_on_error=False)
    parser.add_argument("--config", default="config.yml", help="chemin de config.yml")
    try:
        options = parser.parse_args(argv)
    except (argparse.ArgumentError, SystemExit):
        return EXIT_IMPOSSIBLE
    try:
        run_report(Path(options.config))
    except ModuleError as error:
        print(f"[{NAME}] erreur : {error}", file=sys.stderr)
        return EXIT_IMPOSSIBLE
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
