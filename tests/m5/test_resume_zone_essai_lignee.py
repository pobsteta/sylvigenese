"""Lignée de la référence de la zone d'essai de `simulate` (avenant du 09/12/2026 à l'ADR 0006, grille de 20 m, ADR 0009).

Sur le modèle de test_m5_fft_chemin_fige.py : la référence courante dit d'où elle vient, l'historique à 25 m est gardé
intact (empreinte inscrite), et les deux ont les mêmes clés (année, essence) : seul le jeu d'entrée a changé."""
import hashlib
import json
from pathlib import Path

REF = Path(__file__).resolve().parents[2] / "simulate" / "tests" / "reference"


def _cles(chemin):
    lignes = chemin.read_text(encoding="utf-8").splitlines()
    return lignes[0], [tuple(ligne.split(",")[:2]) for ligne in lignes[1:]]


def _origine():
    return json.loads((REF / "resume_zone_essai.origine.json").read_text(encoding="utf-8"))["origine"]


def test_la_reference_courante_dit_son_origine_a_20_m():
    o = _origine()
    assert o["mission"] == 210 and o["grille_m"] == 20
    assert "0006-niveau-ser" in o["avenant"] and "historique" in o["texte"]


def test_l_historique_a_25_m_est_intact_et_distinct_de_la_reference_courante():
    o = _origine()
    historique = REF / o["historique"]
    assert hashlib.sha256(historique.read_bytes()).hexdigest() == o["historique_sha256"]
    assert historique.read_bytes() != (REF / "resume_zone_essai.csv").read_bytes()


def test_les_deux_references_ont_les_memes_annees_et_essences():
    entete, cles = _cles(REF / "resume_zone_essai.csv")
    entete_h, cles_h = _cles(REF / "resume_zone_essai_25m_historique.csv")
    assert entete == entete_h and cles == cles_h


def test_l_historique_a_20_m_a_compteur_est_intact_et_distinct_de_la_reference_courante():
    o = _origine()
    historique = REF / o["historique_20m_compteur"]
    assert hashlib.sha256(historique.read_bytes()).hexdigest() == o["historique_20m_compteur_sha256"]
    assert historique.read_bytes() != (REF / "resume_zone_essai.csv").read_bytes()
    entete, cles = _cles(REF / "resume_zone_essai.csv")
    entete_h, cles_h = _cles(historique)
    assert entete == entete_h and cles == cles_h
