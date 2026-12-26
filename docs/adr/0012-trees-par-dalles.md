# ADR 0012 — `trees` par dalles, mode « tiles » explicite

- **Date :** 2026-12-22
- **Statut :** **acceptée** (Pascal, 2026-12-26, « termine les points de sylvigenese », journal de nemetonplateforme) ; proposée par `dev`, mission 332, par délégation de Pascal du 2026-11-18
- **Complète :** l'[ADR 0011](0011-prepare-par-dalles-mode-ser.md). Ne remplace rien.

## La décision en une phrase

`trees` sait détecter les arbres et segmenter les houppiers **dalle par dalle avec une marge**, si `config.yml` le demande par un bloc
`trees` ; sans ce bloc, le code d'avant est inchangé.

```yaml
trees:
  mode: tiles
  tile_m: 1000
  margin_m: 50
```

Les trois clés sont obligatoires (aucune valeur par défaut).

## Contexte

`trees` lisait le MNH d'un seul tenant : sur Couchey entière à 20 m (116 M de cellules), 7,3 Go, session tuée par systemd-oomd
(mission 279).

## Décision

1. Dalles comptées en cellules depuis le coin nord-ouest du MNH. Chacune est lue avec `margin_m` de recouvrement ; `detect_trees()` et
   `segment_crowns()` sont appelées telles quelles sur la fenêtre.
2. Un arbre n'appartient qu'à la dalle qui contient sa cime : ni doublon, ni manque. `tree_id`, coordonnées et ordre sont ceux du MNH entier.
3. Marge refusée sous 12 m (diamètre maximal d'un houppier, `max_cr` = 24 cellules de 0,5 m), ce qui couvre aussi la plus grande fenêtre
   de maximum local (5,6 m) et la médiane 3 x 3. **Valeur conseillée : 50 m.**
4. Une dalle sans cellule forestière n'est pas traitée (aucun de ses arbres ne serait gardé) ; le rapport le dit.

## Limite

La croissance de région est une concurrence de proche en proche : un houppier dépend de ses voisins, qui dépendent des leurs. **Aucune
marge finie ne garantit l'identité en toute rigueur** ; elle est testée sur des MNH fictifs et mesurée (journal de la mission 332), pas
démontrée. Le masque forestier, les polygones nemeton, la liste des arbres et l'écriture restent d'un seul tenant : la mémoire croît
encore avec le nombre d'arbres. L'écart au bord sud (`simulate/src/grille.rs`) n'est pas touché.

## Réversibilité

Supprimer le bloc `trees` de `config.yml` rend le traitement d'un seul tenant.
