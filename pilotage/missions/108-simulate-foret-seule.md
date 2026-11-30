# Mission 108 — simulate ne simule que les cellules forestières

## Mission

**En une phrase :** `simulate` retire de la grille simulée **toute** cellule non forestière de
`forest_mask.tif`, qu'elle ait ses données ou non. Seule la forêt est simulée.

Décision de Pascal du 30/11/2026, en réponse à la proposition de l'orchestrateur : « je valide ta
proposition ». La spec simule des peuplements forestiers, pas l'enfrichement des champs.

**Pourquoi :** la PR #31 (mission 107) retire déjà une cellule non forestière quand elle est sans
donnée. Une cellule non forestière **avec** ses données reste simulée : un champ à `h_dom = 0`
devient alors une « trouée » ouverte au recrutement (`pas.rs:1668`, relecture de la PR #31, m3).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Code.** Dans `preparer_couches` (`simulate/src/entrees.rs`), seul lieu du retrait : toute
   cellule non forestière passe `grille.valide` à faux.
   - Le compte du journal distingue deux cas : « non forestières retirées : N, dont M sans
     donnée (par fichier) ».
   - Une cellule forestière sans donnée reste refusée, sans changement.
   - Le masque absent au niveau massif garde son comportement : il est dit, et toute la grille
     est traitée comme forestière.
   - Lisibilité du Rust (ADR 0001) ; doc française du module mise à jour, avec renvoi à cette
     mission.
2. **Trees.** Un arbre de `trees_init` dans une cellule non forestière est maintenant refusé par
   `Grille::cellule_de`. Vérifier si `prepare` ou `trees` peuvent en produire :
   - sur le jeu fictif ;
   - sur Couchey (`data/couchey/trees_init/trees.parquet`).
   S'il y en a, **ne pas arrêter la simulation sans le dire**. Écarter ces arbres avec un compte
   au journal, ou bien les refuser, mais choisir et le dire. Cette règle n'est pas écologique,
   elle découle de la décision. S'il y a un doute, remonter la question à l'orchestrateur.
3. **Références du jeu fictif.** Elles changent (cellules à 0 dans le masque).
   - Les régénérer **par les outils prévus** (voir l'historique de `tests/m3`, `tests/m5` et
     `simulate/tests/non_regression`, et `regen` dans les missions précédentes).
   - Pour chaque référence changée, dire **ce qui change et pourquoi** : nombre de cellules
     simulées avant et après, effet sur les sorties agrégées.
   - Aucune autre différence n'est admise : toute différence hors des cellules non forestières
     est un défaut.
4. **Tests.**
   - Une cellule non forestière avec données est retirée. Vérifier `valide` faux, la sortie en
     NaN et le compte du journal.
   - Une mutation qui garde ces cellules doit casser le test.
   - La cellule forestière sans donnée reste refusée.
   - `cargo test` entier (`integration` compris, au premier plan, en lots si besoin), pytest des
     sections m2 à m6 touchées : tout vert.
5. **Spec.** Dans `docs/spec.md`, au paragraphe de `simulate` ou au §4 qui convient : une note
   datée du 30/11/2026, « seules les cellules forestières de `forest_mask.tif` sont simulées
   (décision de Pascal) », sans rien effacer.

## Harnais

- **Peut :**
  - `simulate/src/`, `simulate/tests/` ;
  - les références des tests (`tests/m*`, `simulate/tests/`), par leurs outils de régénération ;
  - `docs/spec.md` (note datée).
- **Ne doit pas :**
  - toucher à `R/`, sauf si le point 2 l'exige, et alors le dire d'abord ;
  - toucher à `pilotage/`, `.claude/`, `config.yml` racine ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi ;
  - inventer une valeur.
- **Câblé :** les tests au premier plan ; jamais d'attente d'une tâche de fond.
