# Mission 107 — Couchey : l'essence IFN 332G et le « sans donnée » hors forêt dans simulate

## Mission

**En une phrase :** Lever deux arrêts de format de la chaîne sur Couchey, sans rien inventer.
- **L'essence 332G :** l'ajouter au référentiel d'après sa définition dans l'export de l'IFN.
- **Le « sans donnée » des cellules non forestières :** `simulate` doit l'accepter. Il le refuse
  toujours sur une cellule forestière.

Décision de l'orchestrateur par délégation, du 30/11/2026 : adaptations de format, non écologiques.

**Pourquoi** (mission 106, journaux `couchey_dynamics_106.log` et `couchey_simulate_106.log` dans le
scratchpad) :
- `make dynamics` s'arrête (code 2) : « ifn/trees.parquet : essence (species) hors du référentiel
  contracts/species.csv : 332G ».
  - `docs/referentiels/species.md:53` disait 332G absent de `metadonnees.csv`, donc non repris.
  - L'export complet `export_dataifn_2005_2025` le définit pourtant : `metadonnees.csv` l. 4974,
    `ESPAR;332G;Peuplier;-;` (et l. 4452, unité `ESPAR0`).
- `make simulate` s'arrête (code 2) : « h0.tif : bande 1 : 438 cellule(s) de la grille sans donnée
  (première : cell_id 0) ». Ce sont la 1re colonne et la 1re ligne, hors de l'emprise du MNH, et
  aucune n'est forestière.
  - `simulate/src/entrees.rs:12` refuse tout « sans donnée » dans une cellule de la grille. Sur
    une zone réelle, c'est intenable : la station de sylvostation et `h_pot` sont sans valeur hors
    forêt, par construction.
  - `prepare` sur Couchey en compte hors forêt : `station_gradients` 10 293, `station_type` 9 365,
    `site_potential` 11 557.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **332G.**
   - Ajouter la ligne à `contracts/species.csv` :
     - `espar` = 332G ;
     - nom latin : seulement ce que la source permet ;
     - `groupe` feuillu ;
     - source = `metadonnees.csv` l. 4974.
   - Le libellé de l'IFN est « Peuplier », sans espèce. Ne pas choisir une espèce. Si le contrat
     exige un nom latin d'espèce, prendre le genre (*Populus*) s'il est accepté, et le dire.
     Sinon : refus, et question pour l'orchestrateur.
   - Ajouter une note datée au §7 de `docs/referentiels/species.md`, sans rien effacer.
   - Vérifier ensuite comment `dynamics` traite une essence sans paramètres propres (repli sur le
     groupe ?) et le dire.
2. **simulate (Rust).**
   - Les rasters de la grille (`h0`, `chm_date`, `site_potential`, `station_gradients`, `ser`)
     acceptent le « sans donnée » sur une cellule **non forestière** de `forest_mask.tif`. Sur une
     cellule **forestière**, le refus reste, avec le message actuel, le nombre de cellules et la
     première.
   - Une cellule non forestière n'est jamais simulée : vérifier qu'aucune valeur n'y est lue. Le
     dire.
   - Une ligne du journal de `simulate` compte les cellules non forestières sans donnée, par
     fichier.
   - Mettre à jour la doc du module (`entrees.rs:8-35`), en français, avec renvoi à cette mission.
   - **Lisibilité du Rust** (ADR 0001) : pas de macro maison, pas de générique avancé.
3. **Tests.**
   - `cargo test` :
     - « sans donnée » hors forêt accepté ;
     - « sans donnée » en forêt refusé ;
     - le jeu fictif inchangé.
   - `pytest contracts/tests` : la ligne 332G est conforme.
   - Le jeu fictif et les références m2, m3 et m5 (s'il y a lieu) doivent rester inchangés au
     bit près.
4. **Contrôle réel.** Lancer `make dynamics`, puis `make simulate CONFIG=data/couchey/config.yml`,
   journaux dans le scratchpad.
   - Le rouge attendu ensuite est le « sans donnée » **en forêt** : `site_potential` sur 22 612
     cellules, `station_gradients` sur 5 254. Ce manque relève de Pascal, qui doit relancer
     typopeuplement et sylvostation sur l'emprise de la zone.
   - Citer chaque arrêt.

## Harnais

- **Peut :**
  - `contracts/species.csv` et son contrat ;
  - `docs/referentiels/species.md` (note datée) ;
  - `simulate/src/` et ses tests ;
  - lancer la chaîne sur Couchey.
- **Ne doit pas :**
  - deviner une espèce de peuplier ;
  - remplir une cellule ;
  - toucher à `python/sylvigenese/import_tarif.py`, `python/tests/test_import_tarif.py` et
    `contracts/json/config.schema.json` (mission 106 en cours) ;
  - toucher à `pilotage/`, `.claude/`, `config.yml` racine ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi ;
  - télécharger.
- **Câblé :** les tests au premier plan.
