# Mission 106 — emprunt déclaré des coefficients d'une essence à une autre dans import_tarif (54 ← 52)

## Mission

**En une phrase :** Permettre à `import_tarif` d'écrire pour une essence sans coefficients ceux d'une
autre essence. L'emprunt est **déclaré dans la config de la zone** et dit dans le rapport. Premier
usage : pin noir (54) ← pin sylvestre (52), sur Couchey.

**Pourquoi :** `make trees CONFIG=data/couchey/config.yml` s'arrête (code 2) :
« essence 54 : aucun coefficient d'allométrie (a, b) pour le modèle etage_b dans
params/allometry.parquet ; d130 non calculable pour 2706 arbre(s) ». Le tarif de tarif-nemeton
couvre 13 essences, sans 54 (4 UG « Pin laricio, pin noir »).

Décision de Pascal du 30/11/2026 : « oui emprunter pin sylvestre ».

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Clé de config.** Ajouter une clé de config, par exemple `import_tarif.borrow: {"54": "52"}`,
   au contrat `config` (`contracts/`). Elle dit, pour chaque essence cible, l'essence dont elle
   reprend les coefficients :
   - les deux codes doivent exister dans `contracts/species.csv` ;
   - la cible ne doit pas avoir déjà de coefficients : sinon refus nommé, jamais d'écrasement ;
   - pas de chaîne d'emprunts.
2. **Ce que fait `python/sylvigenese/import_tarif.py`.**
   - Il recopie **tous** les modèles de la source pour la cible : `etage_b`, `hcb`, `cw`, et le
     tarif de volume s'il y en a un.
   - Chaque ligne garde sa valeur et prend une source qui dit l'emprunt :
     « emprunté à 52 (Pinus sylvestris), décision de Pascal du 30/11/2026, à vérifier ».
   - Une ligne de rapport par essence empruntée.
   - Le `provisoire` reste vrai.
3. **Config de Couchey.** Ajouter la clé dans `data/couchey/config.yml` (hors dépôt), avec un
   commentaire daté.
4. **Tests.** `python/tests/test_import_tarif.py` doit couvrir :
   - un emprunt écrit, avec la source dite ;
   - le refus d'une cible qui a déjà des coefficients ;
   - le refus d'un code inconnu ;
   - le refus d'une chaîne ;
   - sans la clé, sortie identique au bit près.

   Le jeu fictif et les références m2 et m3 ne doivent pas changer.
5. **Contrôle réel.**
   - `make import_tarif` puis `make trees CONFIG=data/couchey/config.yml`. `trees` relance
     `prepare` : prévoir 15 min, timeout 1 800 000, sortie dans le scratchpad
     (`couchey_trees_106.log`).
   - Citer la fin, ou le message de l'arrêt suivant.
   - Aller ensuite aussi loin que possible (`make dynamics`, `simulate`, …), sans rien corriger
     hors mission. Citer chaque arrêt.

   Rappel : `biomes` ne donne encore aucun type de végétation réel. C'est attendu, et la
   mission 105 est en cours là-dessus.

## Harnais

- **Peut :**
  - `python/sylvigenese/import_tarif.py` et ses tests ;
  - le contrat `config` ;
  - `config.yml` racine, en commentaire documentaire seulement si le contrat l'exige ;
  - `data/couchey/config.yml`.
- **Ne doit pas :**
  - modifier tarif-nemeton ;
  - inventer un coefficient ;
  - toucher à `pilotage/`, `.claude/`, `biomes/` ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi ;
  - ajouter au suivi les PDF non suivis ou `python/sylvigenese.egg-info/`.
- **Câblé :** tests au premier plan.

## Tests

- `python3 -m pytest python/tests contracts/tests -q` et `Rscript R/tests/testthat.R` si un fichier
  R change : verts.
