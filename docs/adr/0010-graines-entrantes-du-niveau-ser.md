# ADR 0010 — graines entrantes du niveau SER vers le massif

- **Date :** 2026-12-11
- **Statut :** **acceptée** par Pascal le 2026-12-20 (journal de nemetonplateforme) ; code en 5 passes P1 à P5, budget de 15 $ accordé le même jour
- **Proposée par :** `dev` de la mission 224 (plan `docs/plans/catalogue-partage-par-ser.md`, PR #46) ; option (i) de la relecture, tranchée par l'orchestrateur (reprise 2)
- **Tranchée par :** Pascal, le 2026-12-11, sur les cinq questions du plan, toutes comme proposées (décisions 1 à 5 ci-dessous)
- **Complète :** l'[ADR 0006](0006-niveau-ser.md) (niveau SER) et l'[ADR 0009](0009-grille-20m.md) (grille de 20 m). Ne remplace rien.

## La décision en une phrase

Un massif peut, **en option**, recevoir la **production de graines** de la forêt qui l'entoure, calculée par le niveau SER, au lieu de
perdre ce que la forêt voisine aurait semé ; l'option est absente par défaut et le comportement actuel reste inchangé **au bit près**.

## Contexte

- Le massif ne lit aucune sortie du niveau SER ; son bord est absorbant et sa couronne de K cellules est une **source de graines seulement** :
  rien n'y germe, et elle ne produit rien, faute d'arbres hors de `grid.tif` (spec §7 ; `simulate/src/dispersion.rs:36-44`).
- Le partage de dalles entre zones (piste (a) du plan) ne rapporte pas de calcul évité et **n'est pas codé** (décision de Pascal).

## Options pesées

Détail au plan, §2 et §3. En bref :
- **(a) Grille commune par SER, dalles partagées** : environ zéro heure gagnée, clé par dalle avec entourage de K × n cellules ; non retenue.
- **(b) Lien massif vers SER**, retenue, avec deux formes : **(i)** transporter la **production** des cellules de couronne (retenue, conforme
  à la spec §7 : la couronne est source ; le noyau reste au seul massif ; égalité exacte entre massifs voisins) ; **(ii)** transporter
  les graines **arrivées** sur la couronne (rejetée : rien n'y germe, et le massif appliquerait le noyau une seconde fois).

## Décision

1. **Option** `simulate.seed_inflow_from: <dossier de la zone SER>` dans la config du massif. Absente : aucun changement, résultat
   identique au bit près à celui d'avant (test de non-régression). *(Décision 1 de Pascal.)*
2. **Ce qui est lu** : seulement `sim/seed_inflow` de la zone SER (contrat `simulate.seed_inflow`, version 0.1 proposée) : la **production**
   de graines, par année et par essence, des cellules de la couronne du massif (au plus K cellules au-delà de `grid.tif`). Pas les
   cohortes dans l'emprise du massif : les arbres du massif y font foi (sinon double compte).
3. **Qui l'écrit** : le niveau SER, avec la même fécondité que lui (`params/regeneration`, seuil de maturité en hauteur de l'ADR 0006,
   point 11), **sans noyau**, pour **chaque année** de la durée (pas d'interpolation entre années d'écriture : ce serait inventer).
   Aucune valeur écologique nouvelle.
4. **Ce que fait le massif** : il ajoute cette production à ses sources de graines **avant** sa convolution ; le noyau s'applique une
   seule fois, avec les sources du massif.
5. **Alignement imposé** : l'origine de la grille du massif est un multiple de 20 m, comme celle de la SER ; le moteur **refuse** (code 2,
   message en français nommant les deux origines) un massif dont l'origine n'est pas sur la grille de la SER. Pas de rééchantillonnage.
   *(Décision 2 de Pascal.)* L'alignement est déjà assuré par l'ADR 0009 et `R/prepare_grid.R:69` ; le refus est une garde.
6. **Maximum de référence de la règle |Q|** : quand l'option est activée, il est pris sur le champ complet, **graines entrantes comprises**.
   Option absente : inchangé. Les motifs de zéros du massif peuvent changer avec l'option ; c'est voulu et testé. *(Décision 3 de Pascal.)*
7. **Marque provisoire** : si les paramètres de régénération sont provisoires, `run.json` du massif le dit pour les graines entrantes.
   *(Décision 4 de Pascal.)* **Nommage technique proposé** (pas une décision de Pascal) : champ `seed_inflow` de `run.json`, de la forme
   `{from, provisional, years}` ; à ajouter au schéma de `run.json` au code, version du contrat relevée.
8. **Ordre** : le niveau SER d'abord, le massif ensuite ; la mesure de C20 au niveau SER précède le code. *(Décision 5 de Pascal.)*

## Conséquences

- Nouveau contrat `simulate.seed_inflow` (schéma `contracts/tables/sim/seed_inflow.schema.json`, entrée facultative du catalogue) :
  **ajout**, aucune rupture des contrats existants.
- Pas de gain d'heures de calcul (un massif se calcule en minutes) ; gain de réalisme près des bords, surtout sur les petits massifs et
  les essences à longue dispersion (estimation, à mesurer).
- Deux massifs voisins lisent la même production sur le recouvrement de leurs couronnes : égalité exacte, sans tolérance FFT.
- Le fichier croît avec la couronne (au plus 10 cellules de large) × années × essences : petit devant la SER ; à chiffrer après la mesure de C20.
- **À signaler à Pascal** : le massif **ne rétroagit pas** sur la SER. Ses arbres restent des cohortes dans le calcul de la SER, et ses
  effets sur la forêt voisine ne remontent pas ; c'est une conséquence du sens unique SER vers massif, à dire dans le rapport.

## Réversibilité

Fort bonne : l'option est absente par défaut ; la retirer de `config.yml` rend le comportement d'avant, au bit près. Le contrat est
facultatif (`required: false`) ; supprimer le fichier, l'entrée du catalogue et le code de lecture n'affecte aucune autre sortie.

## Questions ouvertes (non tranchées par Pascal)

- **Essence du massif absente de la SER** : refuser (code 2) ou admettre zéro graine ? Le fichier ne distingue **pas** « absente de la
  SER » de « zéro graine » (une ligne n'existe que pour une production positive). Proposition de l'IA : décider avec la liste des essences
  du niveau SER (`cohorts_init`), pas avec le fichier ; à poser à Pascal avant le code (P3).
- **Refus sur `t0`, version du moteur ou jeu de paramètres différents** entre la SER et le massif : proposition de l'IA, à confirmer.
- **Unité exacte de `seeds`** : celle du champ de graines de `simulate`, à confirmer dans le code à la première passe (pas devinée ici).
