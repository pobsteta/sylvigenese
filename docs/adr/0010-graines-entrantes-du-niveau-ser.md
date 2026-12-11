# ADR 0010 — graines entrantes du niveau SER vers le massif

- **Date :** 2026-12-11
- **Statut :** **proposée** (écrite par le `dev` de la mission 224 ; à valider par Pascal et l'orchestrateur avant tout code)
- **Tranchée par :** Pascal, le 2026-12-11, sur les cinq questions du plan `docs/plans/catalogue-partage-par-ser.md` (PR #46), toutes comme proposées
- **Complète :** l'[ADR 0006](0006-niveau-ser.md) (niveau SER) et l'[ADR 0009](0009-grille-20m.md) (grille de 20 m). Ne remplace rien.

## La décision en une phrase

Un massif peut, **en option**, recevoir les graines de la forêt qui l'entoure, calculées par le niveau SER, au lieu de les perdre au
bord ; l'option est absente par défaut et le comportement actuel reste inchangé **au bit près**.

## Contexte

- Le massif ne lit aucune sortie du niveau SER ; son bord est absorbant : les graines qui tombent dans la couronne de K cellules sont
  perdues et la couronne ne produit rien (`simulate/src/dispersion.rs`, « Zone tampon, bord absorbant »).
- Le partage de dalles entre zones (piste (a) du plan) ne rapporte pas de calcul évité et **n'est pas codé** (décision de Pascal).
- Le lien utile est donc : le niveau SER calcule une fois ; chaque massif de la SER lit ce dont il a besoin.

## Décision

1. **Option** `simulate.seed_inflow_from: <dossier de la zone SER>` dans la config du massif. Absente : aucun changement, résultat
   identique au bit près à celui d'avant (test de non-régression).
2. **Ce qui est lu** : seulement le fichier `sim/seed_inflow` de la zone SER (contrat `simulate.seed_inflow`, version 0.1 proposée) :
   les graines arrivant, par année et par essence, sur les cellules de la **couronne** du massif (au plus K cellules au-delà de
   `grid.tif`). Pas les cohortes dans l'emprise du massif : les arbres du massif y font foi (sinon double compte).
3. **Qui l'écrit** : le niveau SER, avec le même noyau et la même fécondité que lui (`params/regeneration`, seuil de maturité en
   hauteur de l'ADR 0006, point 11), à partir des seules cohortes **hors** de l'emprise du massif, **pour chaque année** de la durée
   (pas d'interpolation entre années d'écriture : ce serait inventer). Aucune valeur écologique nouvelle.
4. **Alignement imposé** (décision 2) : l'origine de la grille du massif est un multiple de 20 m, comme celle de la SER (ADR 0009) ;
   le moteur **refuse** (code 2, message en français nommant les deux origines) un massif dont l'origine n'est pas sur la grille de la SER.
   Pas de rééchantillonnage.
5. **Maximum de référence de la règle |Q|** (décision 3) : quand l'option est activée, le maximum de |Q| du massif est pris sur le
   champ complet, **graines entrantes comprises**. Option absente : inchangé. Les motifs de zéros du massif peuvent changer avec
   l'option ; c'est voulu et testé.
6. **Marque provisoire** (décision 4) : si les paramètres de régénération sont provisoires, `run.json` du massif le dit pour les graines
   entrantes (champ `seed_inflow` : `{from, provisional, years}`, à ajouter au schéma de `run.json` au code, version du contrat relevée).
7. **Refus plutôt que deviner** : fichier absent, année manquante pour la durée, `t0` ou version du moteur ou jeu de paramètres
   différents de ceux du massif, essence du massif absente de la SER : refus clair (code 2), jamais de valeur par défaut.
8. **Ordre** : le niveau SER d'abord, le massif ensuite. Le massif ne rétroagit pas sur la SER (ses arbres restent des cohortes dans la
   SER : à dire dans le rapport). La mesure de C20 au niveau SER précède le code (décision 5, sur le top départ de Pascal).

## Conséquences

- Nouveau contrat `simulate.seed_inflow` (schéma `contracts/tables/sim/seed_inflow.schema.json`, entrée facultative du catalogue) :
  **ajout**, aucune rupture des contrats existants.
- Pas de gain d'heures de calcul (un massif se calcule en minutes) ; gain de réalisme près des bords, surtout sur les petits massifs et les
  essences à longue dispersion (estimation, à mesurer).
- Le fichier croît avec la couronne (au plus 10 cellules de large) × années × essences : petit devant la SER ; à chiffrer après la mesure de C20.

## Ce qui reste ouvert

- L'unité exacte de `seeds` : celle du champ de graines de `simulate`, à confirmer dans le code à la première passe (pas devinée ici).
- La tolérance de comparaison des graines SER / massif sur le recouvrement des couronnes de deux massifs voisins (même noyau, FFT de
  tailles différentes : sans doute 1e-11 du maximum, comme au catalogue de dalles ; à mesurer).
