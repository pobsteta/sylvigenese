"""Mentions Q2, Q3 et ombre des semis au rapport de simulation (mission 098).

Mode `cohorts` : simulate écrit trois signalements de mention (`stock_initial_en_regime`,
`lumiere_et_ombre_seules`, `ombre_semis_provisoire`) ; `report` les recopie tels quels dans
`rapport_simulation.html`. Le jeu d'essai est celui de test_report.py (fixture `mini`).
"""

import pyarrow as pa
import pyarrow.parquet as pq

from sylvigenese import report
from test_report import FLAGS, go, mini, read  # noqa: F401  (mini est une fixture)

Q2 = "stock de semis de t0 déduit des modèles, non observé (essai Q2)"
Q3 = "survie des semis fondée sur la lumière et l'ombre seules : gibier, sous-bois et fructification ne sont pas simulés (essai Q3)"
OMBRE = "ombre des semis : réglages provisoires et sans source (essai ombre)"
GAUDIO = "survie des semis de pin sylvestre : la lumière l'explique peu (Gaudio) ; un site, une essence (essai Gaudio)"


def write_flags(mini, extra):
    rows = [(y, e, k, v, f"message de {k}") for y, e, k, v in FLAGS if k != "semis_non_simules"] + extra
    flags = [{"year": y, "entity": e, "kind": k, "message": m, "value": v} for y, e, k, v, m in rows]
    pq.write_table(pa.Table.from_pylist(flags), mini["sim"] / "flags.parquet")


def test_mentions_de_cohorts_portees_au_rapport_de_simulation(mini):
    write_flags(mini, [(2022, "mini", "stock_initial_en_regime", None, Q2),
                       (2022, "mini", "lumiere_et_ombre_seules", None, Q3),
                       (2022, "mini", "ombre_semis_provisoire", None, OMBRE)])
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert "Mentions de la simulation (Q2, Q3, ombre des semis, limite de Gaudio)" in page
    for message in (Q2, Q3, OMBRE):
        assert report.esc(message) in page
    # le sens de chaque sorte est dit dans le tableau des signalements, jamais « non décrite »
    assert "sorte non décrite" not in page


def test_sans_mention_le_rapport_le_dit_plutot_que_de_se_taire(mini):
    write_flags(mini, [])
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert "Aucune de ces mentions n'est écrite par ce run." in page
    assert "gibier, sous-bois et fructification" not in page


def test_limite_de_gaudio_portee_au_rapport_de_simulation(mini):
    write_flags(mini, [(2022, "mini", "limite_survie_semis_gaudio", None, GAUDIO)])
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert "<strong>limite_survie_semis_gaudio</strong> : " + report.esc(GAUDIO) in page
    assert "sorte non décrite" not in page
    assert "limite_survie_semis_gaudio" in report.KIND_TEXT
    assert "limite_survie_semis_gaudio" in report.MENTION_KINDS


def test_sans_pin_sylvestre_pas_de_mention_de_gaudio(mini):
    write_flags(mini, [(2022, "mini", "ombre_semis_provisoire", None, OMBRE)])
    assert go(mini) == 0
    page = read(mini, "rapport_simulation.html")
    assert "limite_survie_semis_gaudio" not in page.split("Mentions de la simulation")[1]
