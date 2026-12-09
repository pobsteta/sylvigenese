"""Lignée des trois références refigées à l'étape 7 de la mission 210 (identités de position ; avenant du 09/12/2026 à
l'ADR 0006), sur le modèle de test_resume_zone_essai_lignee.py (qui couvre la quatrième, resume_zone_essai.csv).

Pour chacune, l'historique à 20 m « à compteur » est gardé intact : son empreinte SHA-256 est inscrite ici ; il est distinct
de la référence courante. Seul le niveau massif change (tirages de mortalité et positions des recrues) : les références du
niveau SER pur ne sont pas dans cette liste, elles n'ont pas bougé."""
import hashlib
import json
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]

# (référence courante, historique gardé, SHA-256 de l'historique)
REFERENCES = [
    ("tests/m5/reference/fft_scalaire_massif.json",
     "tests/m5/reference/fft_scalaire_massif_20m_compteur_historique.json",
     "ab997b8f3f4e390409d47fd10ba90ab43d10f3af37c4c7cd0e377a69692b66ec"),
    ("tests/m5/reference/cohorts_comparaison_directe.json",
     "tests/m5/reference/cohorts_comparaison_directe_20m_compteur_historique.json",
     "b675ffb9e3a3f3aedfacebc87e55628d547914b3471040aa813157657e1cf311"),
    ("tests/m3/reference/nominal.json",
     "tests/m3/reference/nominal_20m_compteur_historique.json",
     "b142cd24c821fce92c496767dac28cc9fe67d5f9399cd5d45353697f7d4fe90f"),
]


def test_les_historiques_a_compteur_sont_intacts_et_distincts_des_references_courantes():
    for courante, historique, sha in REFERENCES:
        h = RACINE / historique
        assert h.is_file(), f"{historique} absent"
        assert hashlib.sha256(h.read_bytes()).hexdigest() == sha, f"{historique} a été modifié"
        assert h.read_bytes() != (RACINE / courante).read_bytes(), f"{courante} n'a pas changé : refigeage sans objet"


def test_les_historiques_sont_lisibles_et_ont_la_meme_forme_que_la_reference_courante():
    for courante, historique, _ in REFERENCES:
        a = json.loads((RACINE / courante).read_text(encoding="utf-8"))
        b = json.loads((RACINE / historique).read_text(encoding="utf-8"))
        assert set(a) == set(b), (courante, sorted(set(a) ^ set(b)))


def test_la_reference_du_massif_en_cohorts_dit_son_origine_a_l_etape_7():
    a = json.loads((RACINE / REFERENCES[0][0]).read_text(encoding="utf-8"))
    assert a["origine"]["mission"] == 210 and "étape 7" in a["origine"]["texte"]
    assert "fft_scalaire_massif_20m_compteur_historique.json" in a["origine"]["texte"]
    b = json.loads((RACINE / REFERENCES[1][0]).read_text(encoding="utf-8"))
    assert "étape 7" in b["_provenance"] and "cohorts_comparaison_directe_20m_compteur_historique.json" in b["_provenance"]
