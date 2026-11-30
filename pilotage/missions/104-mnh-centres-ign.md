# Mission 104 — agréger le MNH du LiDAR HD de l'IGN, dont les pixels sont centrés sur les multiples de 0,5 m

## Mission

**En une phrase :** Faire accepter par `aggregate_h0()` (`R/prepare_grid.R:392-425`) un MNH dont
l'origine est décalée d'**exactement un demi-pixel** de la grille. C'est la convention des dalles
LiDAR HD de l'IGN : origine en 842 999,75, centres de pixels en 843 000,0, 843 000,5, …

Chaque pixel est rangé dans la cellule de 25 m qui contient son centre, sans rééchantillonnage ni
changement de valeur. Décision de l'orchestrateur par délégation, du 30/11/2026 : adaptation de
format, non écologique.

**Pourquoi :** `make prepare CONFIG=data/couchey/config.yml` s'arrête maintenant (code 2) sur :
« le MNH n'est pas aligné sur la grille (origine décalée d'une fraction de cellule) ; il n'est
jamais rééchantillonné ».

- Dalle brute `LHD_FXX_0843_6686_MNH_0M50_LAMB93_IGN69.tif` : origine (842 999,75 ; 6 686 000,25),
  maille 0,5 m, `AREA_OR_POINT=Area`. `data/couchey/inputs/chm.tif` et `dtm.tif` ont la même
  origine.
- Grille de Couchey : 278 × 161 cellules de 25 m, x de 842 975 à 849 925, y de 6 685 000 à 6 689 025.
- Une cellule [842 975 ; 843 000[ contient exactement 50 centres de pixels (842 975,0 … 842 999,5),
  donc 50 × 50 = 2 500 pixels par cellule. L'affectation par le centre est exacte, sans part de
  pixel.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **`aggregate_h0()`** :
   - décalage entier de pixels : inchangé ;
   - décalage d'exactement un demi-pixel sur x et sur y (tolérance 1e-6 pixel) : chaque pixel va à
     la cellule qui contient son centre. Le percentile 95 se calcule sur ces pixels ; aucune valeur
     n'est interpolée ;
   - décalage mixte (un demi-pixel sur un seul axe) ou autre fraction : même décision, ou refus ;
     choisir et le dire. Toute autre fraction reste refusée, avec le message actuel ;
   - le cas du demi-pixel est dit dans le rapport : une ligne « affectation par le centre du
     pixel, convention de l'IGN » avec le décalage en mètres.
2. **Le même problème ailleurs** : chercher les autres contrôles d'alignement qui buteraient sur
   le même décalage, sans rien en changer d'office :
   - `R/biomes.R:132` ;
   - `trees` et tout ce qui lit `chm.tif` ou `dtm.tif` à 0,5 m.

   Les lister. `dtm.tif` est déjà rééchantillonné par moyenne (sa source est plus fine que la
   grille) : ne pas y toucher.
3. **Spec** : `docs/spec.md` §3, ligne `chm.tif`. Ajouter une note datée du 30/11/2026 : la
   convention de l'IGN et l'affectation par le centre (ajout, rien d'effacé).
4. **Tests** (`R/tests/testthat/`) :
   - un MNH synthétique décalé d'un demi-pixel, dont on connaît le percentile par cellule ;
   - le décalage entier, toujours vert ;
   - une autre fraction, comme 0,3 pixel : refus ;
   - le jeu fictif inchangé au bit près (`tools/fixtures`) ;
   - les références de `tests/m2` et `tests/m3` inchangées.
5. **Contrôle réel** : relancer `make prepare CONFIG=data/couchey/config.yml` (environ 6 min). Il
   doit dépasser le MNH. Citer le message de l'arrêt suivant, ou la fin et les lignes du rapport
   sur `h_pot`. `h_pot.tif` n'a de valeur que sur 31,7 % des cellules de forêt : l'emprise est
   celle de la commune, la grille a 1 km de tampon. Ces cellules doivent être signalées, non
   bouchées.

## Harnais

- **Peut :**
  - `R/prepare_grid.R` et ses tests ;
  - `docs/spec.md` (note datée) ;
  - lire `data/couchey/`, le scratchpad, les dalles du projet nemeton (lecture seule).
- **Ne doit pas :**
  - rééchantillonner ou réécrire `chm.tif` ;
  - décaler la grille ;
  - modifier `data/couchey/inputs/` ;
  - télécharger ;
  - toucher à `config.yml` racine, à `pilotage/`, à `.claude/` ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi ;
  - ajouter au suivi les PDF non suivis ou `python/sylvigenese.egg-info/`.
- **Câblé :** les tests au premier plan.

## Tests

- `Rscript R/tests/testthat.R` (environ 10 min), `python3 -m pytest contracts/tests -q`. Verts.

## Dépend de / rouge attendu jusqu'à

- Mission 103 (`h_pot.tif` posé le 30/11/2026, typopeuplement v2 de Pascal). Rouge attendu
  ensuite : inconnu, à citer.
