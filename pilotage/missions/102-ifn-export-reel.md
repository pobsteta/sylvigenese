# Mission 102 — accepter l'export réel de l'IFN (dates ISO, lignes de 2e visite) sans rien deviner

## Mission

**En une phrase :** Rendre les contrats `inputs.ifn_placette`, `inputs.ifn_arbre` et
`R/prepare_ifn.R` fidèles à l'export réel de l'IGN (`export_dataifn_2005_2025`), refusé
aujourd'hui sur Couchey. Décision de l'orchestrateur par délégation, du 29/11/2026 : c'est une
adaptation de format, non écologique.

**Pourquoi :** la mission 101 a recopié sans modification l'IFN brut du cache de sylvostation
dans `data/couchey/inputs/ifn/`. `make prepare CONFIG=data/couchey/config.yml` s'arrête là
(code 2) pour deux raisons :
- `PLACETTE.csv` : `DATEPOINT` est en ISO (`2005-06-29`), alors que le contrat et
  `R/prepare_ifn.R:204-213` attendent `JJ/MM/AAAA`, d'après la documentation de l'IGN ;
- `ARBRE.csv` : `ESPAR` est vide sur 881 676 lignes sur 2 517 332, `VEGET` vide sur 875 004 et
  `Z` sur 2 770. L'hypothèse à vérifier : ce sont les lignes de 2e visite, dont l'essence et
  l'état de 1re visite sont sur la ligne de 1re visite (`IDP`, `A`), et l'état revu est dans
  `VEGET5`. Voir `docs/referentiels/ifn-dynamique.md` §1 et §2.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Lire avant d'écrire** : sur le vrai fichier (lecture seule), établir à quoi correspondent les
   lignes à `ESPAR` vide, à `VEGET` vide et à `VEGET = Z` :
   - la campagne ;
   - la série d'IDP ;
   - la présence d'une ligne de 1re visite de même (`IDP`, `A`) ;
   - `VEGET5` renseigné ou non.

   Citer la documentation de l'IGN (`docs/referentiels/ifn-dynamique.md` et ses sources). Si
   `Z` n'est documenté nulle part, le dire et le compter : ne pas lui donner de sens.
2. **Dates** : accepter `AAAA-MM-JJ` en plus de `JJ/MM/AAAA`. Une date impossible reste refusée
   (code 2), et une colonne de formats mêlés est dite.
3. **Arbres** : le contrat admet `ESPAR` et `VEGET` vides **seulement** dans le cas établi au
   point 1, par exemple une ligne de 2e visite appariée. `prepare_ifn` reprend l'essence de la
   ligne de 1re visite appariée. Une ligne à `ESPAR` vide sans appariement est comptée et dite
   dans le rapport ; elle est écartée de l'ajustement, jamais complétée d'une essence devinée.
   Le recrutement (2e visite sans 1re) garde son `ESPAR`, à vérifier.
4. **Tests** :
   - `testthat` et cas de `contracts/tests` : date ISO, date impossible, ligne de 2e visite
     appariée, ligne à `ESPAR` vide sans appariement ;
   - le jeu fictif inchangé au bit près (`tools/fixtures`), sauf à dire pourquoi ;
   - les références de `tests/m2` et `tests/m3` inchangées.
5. **Contrôle réel** : `make prepare CONFIG=data/couchey/config.yml` ne s'arrête plus sur l'IFN.
   Il s'arrête ensuite sur `nemeton_stands.gpkg` (essences en attente de Pascal) ou sur les
   entrées de sylvostation. Citer le message.

## Harnais

- **Peut :**
  - `contracts/tables/inputs/ifn_placette.schema.json` et `ifn_arbre.schema.json`, et leurs cas
    de test ;
  - `R/prepare_ifn.R` et ses tests ;
  - `docs/referentiels/ifn-dynamique.md` (ajout daté, rien d'effacé).
- **Ne doit pas :**
  - modifier `data/couchey/inputs/ifn/` (lecture seule), ni le cache de sylvostation ;
  - télécharger ;
  - inventer une essence ou un état ;
  - toucher à `config.yml` racine, à `pilotage/`, à `.claude/` ;
  - commiter, pousser ;
  - ajouter au suivi les PDF non suivis ou `python/sylvigenese.egg-info/`.
- **Câblé :** les tests au premier plan.

## Tests

- `Rscript R/tests/testthat.R`, `python3 -m pytest contracts/tests -q`, `cargo test` si le jeu
  fictif change : verts.

## Dépend de / rouge attendu jusqu'à

- Mission 101 (data/couchey assemblé). Rouge attendu ensuite : les entrées de sylvostation et
  typopeuplement sur C20 (Pascal), et les essences des UG (question à Pascal).
