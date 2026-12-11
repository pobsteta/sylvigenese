# Plan de la mission 224 : un calcul fait dans une SER sert aux autres zones ou massifs de la même SER

> Plan seul, **aucun code** dans cette PR (fiche de la mission 224, décision de Pascal du 11/12/2026 : « on part sur (c) »).
> Étiquettes : (L) lu dans le code ou dans un plan du dépôt, (E) estimé ici, (H) hypothèse.
> Les coûts sont en « passes de 3 $ » (une passe = une session de `dev` au budget de 3 $), les gains en heures de calcul sur C20.
> Sources : `docs/plans/c20-catalogue-de-dalles.md`, `docs/adr/0006-niveau-ser.md` et son avenant, `docs/adr/0009-grille-20m.md`,
> `simulate/src/{catalogue,dispersion,entrees,grille,massif_dalles}.rs`.

## 0. En bref

1. **(a) Grille commune par SER, tel que posé, ne rapporte presque rien et se heurte à deux obstacles de fond** (§2) : le résultat
   d'une dalle dépend du maximum |Q| de **toute la grille** de la zone, et, au fil des années, de l'état des dalles voisines sur K × n
   cellules. Deux zones d'étendues différentes ne donnent donc pas les mêmes dalles, même sur le recouvrement. Les dalles ne se
   partagent à l'identique que si les deux zones sont **la même SER entière** : on retombe sur le calcul unique de la SER.
2. **(b) Lien massif vers SER est la seule des deux pistes qui répond à l'idée de Pascal**, mais elle ne rapporte pas des heures de calcul
   (un massif se calcule en minutes) : elle rapporte **les graines qui viennent de l'extérieur du massif**, aujourd'hui perdues
   (bord absorbant, `dispersion.rs:36-43`) (§3). C'est un gain de réalisme, pas de temps.
3. **Recommandation** (§5) : ne pas coder (a) ; coder (b) **réduit aux graines entrantes** sur la couronne de K cellules du massif, en
   deux temps (contrat et ADR d'abord, puis code), **si** Pascal tranche trois questions de sens (§6).

## 1. Ce qui existe (L)

- Chaque zone range son `sim/catalogue.json` (PR #44 fusionnée) : index des dalles, clé, version du moteur, années écrites. Un index
  **par zone**, sans partage.
- La clé de reprise (`catalogue.rs:342`, `entrees::empreinte_des_fichiers`) est le SHA-256 de `config.yml`, de la version du moteur, de
  **tous** les fichiers d'entrée de la zone (rasters, csv, yml, `cohorts_init.parquet`, `params/`, `trees_init/`) et du côté de
  dalle ; t0 y entre par `config.yml`. Deux zones différentes ont donc toujours deux clés différentes, même si une dalle de l'une est identique à une dalle de l'autre.
- Chaque zone a sa grille : `origine_x`, `origine_y`, `cell_id = ligne × largeur + colonne` (`grille.rs:7-12`). Une dalle de l'une n'est
  pas une dalle de l'autre.
- Le niveau massif part de `trees_init/` et **ne lit aucune sortie du niveau SER** (vérifié à la reprise 13 de la mission 210).
- C20 au niveau SER : environ 26 à 27 h à 4 fils (E, plan de la mission 210, §3), non mesuré. Un massif est petit : 55 722 cellules pour
  Marsannay ; jeu fictif 100 ans en 164,8 s (L, journal du 09/12/2026) ; la préparation de Marsannay prend 20 min (L).

## 2. Piste (a) : grille commune par SER

### 2.1 Ce que ça change

- **Grille** : une origine par SER (fixée dans `config.yml` ou calculée de l'emprise de la SER), `cell_id` global à la SER. Toute zone
  du niveau SER est alignée sur cette origine (au multiple de 20 m près, ADR 0009).
- **Rangement** : `data/ser/<SER>/<clé>/` avec les dalles `<ligne>_<colonne>/` (le nom est déjà celui des dalles de
  `etat_dalles`) ; `sim/catalogue.json` de zone devient un **index qui pointe** vers les dalles partagées.
- **Clé par dalle** (et non par zone) : config, version, t0, côté, **empreinte des seules entrées de la fenêtre** de la dalle, et ce dont
  la dalle dépend en vérité (§2.2). Il faut fixer l'empreinte *par fenêtre* : lire les rasters et `cohorts_init` par fenêtre pour les
  hacher (aujourd'hui l'empreinte lit les fichiers entiers).
- **Calcul** : cherche d'abord les dalles faites pour la même clé, ne calcule que les manquantes ; `sim/etat_dalles` reste effacé quand
  le calcul aboutit (fiche).
- Fichiers touchés : `grille.rs`, `entrees.rs`, `catalogue.rs`, `etat_dalles.rs`, `ser.rs`, `catalogue_sim.schema.json`,
  `config.schema.json` (origine de SER), tests. **ADR** : un avenant à l'ADR 0006 du dépôt (grille et clé), et une décision à poser à
  l'ADR 0009 (grille de 20 m alignée sur la SER).

### 2.2 Obstacles de fond (L, déduits du code)

1. **Le maximum |Q| est celui de toute la grille.** La règle |Q| met à zéro les valeurs inférieures à `seuil × max|Q|`, maximum pris sur
   la grille entière (`dispersion.rs:614`, `mettre_a_zero`), et le plan de la mission 210 impose ce maximum aux dalles par une première
   passe. Une dalle d'une zone plus petite voit un autre maximum : son motif de zéros diffère. **Deux zones d'emprises différentes ne
   partagent pas leurs dalles à l'identique**, même sur le recouvrement.
2. **Le bord de la zone est absorbant.** Les graines au-delà du bord sont perdues (`dispersion.rs:36-43`) : les dalles proches du bord
   d'une zone diffèrent de celles de la même zone vue d'une zone plus large.
3. **La dépendance s'étend avec les années.** À chaque année, la dalle lit la bande de K cellules de ses voisines ; sur n années, son état
   dépend de toutes les cellules à moins de K × n (1 000 cellules, soit 20 km, pour K = 10 et n = 100 : E). La clé exacte d'une dalle à
   l'année t couvre cet entourage. Sur C20 (38 % de forêt, plan de la mission 210), l'entourage de presque toute dalle contient le bord de
   la SER.
4. **t0 d'une zone est un fichier de la zone** (`cohorts_init.parquet`) : deux zones qui se recouvrent n'ont de dalles communes que si
   leurs cohortes initiales y sont **identiques** (même préparation, même IFN, mêmes versions).

Conséquence : le partage est exact seulement si la clé de chaque dalle porte l'entourage de K × n **et** le maximum de la grille. Pour
que ce soit vrai de deux zones, il faut que leurs calculs portent sur la même grille entière, c'est-à-dire **la SER entière**. Les
zones « partielles » de niveau SER (un sous-ensemble de C20) seraient alors des **extraits d'un calcul unique de la SER**, pas des
calculs à part qui se recouvrent. On peut le faire, mais ce n'est plus un partage de dalles : c'est « calculer la SER une fois, lire
des extraits ».

### 2.3 Ce que ça rapporte

- **Calculs évités** (E) : un second calcul niveau SER de la **même** SER, avec les mêmes entrées, ne refait rien : c'est déjà le cas
  par la reprise et la clé de zone (un dossier de sortie existant). Pour une zone **différente** (autre emprise) : **rien d'identique**
  (§2.2, obstacles 1 à 3). Pour un autre scénario (autre `config.yml`) : rien (clé différente, voulu).
- **Ordre de grandeur** : au plus **26 à 27 h sur C20 par recalcul évité** (E), et seulement dans le cas où la reprise le fait déjà.
  Gain propre à (a) : **de l'ordre de zéro heure** aujourd'hui, car il n'y a qu'une SER cible (C20) et une zone de niveau SER par SER.
- **Massifs** : aucun (le massif ne lit pas le niveau SER, §1).

### 2.4 Coût (E)

4 à 5 passes : grille de SER et alignement (1), clé par dalle avec entourage et empreinte par fenêtre (1 à 2), recherche et réutilisation
de dalles dans `data/ser/` (1), tests (deux zones qui se chevauchent, clé différente, mutations) et avenant d'ADR (1). Plus une décision
sur le maximum |Q| (§6, question 3) sans laquelle le test « la seconde zone égale un calcul complet » est faux par construction.

## 3. Piste (b) : le massif lit le niveau SER

### 3.1 Ce que le massif lirait

- **Pas des cohortes entières, pas des « semenciers » comme objet** : les sorties du niveau SER sont des **densités par cellule, essence et
  classe de diamètre** (`sim/cohorts`) et des totaux par cellule (`sim/cells`) (L, ADR 0006). Il n'y a pas de fichier de semenciers.
- **Ce qui manque au massif aujourd'hui** (L, `dispersion.rs:36-43`) : les graines qui viennent de la forêt **hors du massif**. Elles sont
  perdues à la couronne, et la couronne ne produit rien. Ce défaut est une approximation du modèle, déjà dite dans la spec.
- **Proposition (corrigée à la reprise 2, option (i))** : le massif reçoit, pour chaque année et chaque essence, la **PRODUCTION de graines
  des cellules de la couronne** de K cellules (au-delà de `grid.tif`), calculée par le niveau SER avec la même fécondité que lui et
  **sans noyau**. Le massif la traite comme source de graines de la couronne, qu'il **convolue lui-même avec ses propres sources** (même
  noyau) ; le maximum de |Q| porte sur le champ complet (décision 3). Rien d'autre du niveau SER n'entre : pas les cohortes dans
  l'emprise du massif (les arbres du massif y font foi, sinon double compte).
- **Pourquoi (i) et non (ii).** (ii) aurait transporté les graines **arrivant** sur la couronne (noyau déjà appliqué par le niveau SER).
  Rejeté : (1) rien ne germe dans la couronne, qui est « source de graines seulement » (spec §7, `dispersion.rs:42-44`) : des graines
  arrivées sur elle ne servent à rien ; (2) pour les faire servir, il faudrait les ajouter comme source et le massif leur appliquerait le
  noyau une **seconde fois** ; (3) (i) est la lecture littérale de la spec (la couronne est source) et laisse le noyau au seul moteur du
  massif, donc un seul code de dispersion ; (4) la production d'une cellule ne dépend pas de la forme du massif : deux massifs voisins lisent
  la même valeur sur le recouvrement de leurs couronnes, **égalité exacte** (aucune FFT dans le fichier).
- **Sans inventer de valeur écologique** : oui, **si** le champ est calculé par le **même noyau et la même fécondité** (`params/regeneration`,
  seuil de maturité en hauteur de l'ADR 0006, point 11) que ceux du niveau SER ; aucun coefficient nouveau. Le risque est ailleurs : les
  cohortes (espérances en classes de diamètre) et les arbres (individus) n'ont pas la même loi de fécondité si les paramètres sont
  provisoires (`provisoire: true`) : le champ hérite de ce caractère provisoire (à marquer dans `run.json`).

### 3.2 Ce qu'il faut changer

- **Contrat** (nouveau, BRIEF §4 : les modules ne se parlent que par fichiers) : `sim/seed_inflow` du niveau SER, ou un fichier
  `seed_inflow/<massif>.parquet` (année, essence, `cell_id` de la couronne, densité de graines), avec son schéma dans `contracts/` et son
  validateur en fin de module. **ADR** nouvelle : « graines entrantes du niveau SER vers le massif ».
- **Grille** : la couronne du massif doit tomber sur des cellules du niveau SER. L'alignement sur des multiples de 20 m est **déjà assuré**
  par l'ADR 0009 et `R/prepare_grid.R:69` (`grid_template`) ; le refus (décision 2) reste une **garde** contre une grille qui ne
  viendrait pas de `prepare`. C'est une forme minimale de (a), sans partage de dalles.
- **Niveau SER** : écrire, **pour chaque année** et sur les seules cellules de la couronne de chaque massif demandé, la **production
  de graines** (aujourd'hui `sim/cohorts` n'est écrit qu'à t0, tous les `write_step` ans et à la dernière année : interpoler les années
  manquantes reviendrait à inventer). Le niveau SER la calcule par année sur les cellules de couronne, avec sa fécondité, sans noyau : un
  calcul de plus dans sa boucle, mais très petit (K cellules de large) et sans convolution.
- **Niveau massif** : lire la production de la couronne à l'année, l'ajouter aux sources de graines **avant** la convolution (le noyau du massif
  s'applique une seule fois), puis la règle |Q| (le maximum |Q| est celui du champ complet, graines entrantes comprises). Refus clair (code 2) si le fichier
  manque pour une année de la durée ou si la clé ne correspond pas (même t0, même scénario, même version) : **signaler plutôt que deviner**.
- **Ordre de calcul** : le niveau SER d'abord, le massif ensuite. Le massif ne rétroagit pas sur la SER (les arbres du massif restent
  comptés comme cohortes dans la SER : acceptable, à dire).
- Fichiers touchés : `config.schema.json` (option `simulate.seed_inflow_from`), `simulate/src/{dispersion,massif_dalles,sorties,ser}.rs`,
  `contracts/` (schéma, catalogue), ADR, tests.

### 3.3 Ce que ça rapporte

- **Calculs évités** (E) : **aucune heure de calcul** : le massif (minutes) ne gagne pas de temps, et le niveau SER (26 à 27 h) n'est
  **pas** accéléré, il est **consommé** (au lieu d'être refait à une autre échelle).
- **Zones et massifs concernés** : tout massif entouré de forêt dans la SER ; les graines manquantes se concentrent sur la couronne,
  soit au plus K = 10 cellules (200 m) de large : l'effet est surtout sensible dans une bande d'une dizaine de cellules et sur les
  essences à longue dispersion (E, à mesurer ; H : plus fort sur un petit massif, où la couronne pèse plus dans la surface).
- **Valeur** : la simulation du massif cesse de sous-estimer la régénération près de ses bords, et le modèle respecte l'idée de Pascal du
  11/12/2026 (« ce calcul peut servir pour un autre massif ») dans son sens utile : un calcul de SER sert à tous les massifs de la SER
  sans être refait.

### 3.4 Coût (E)

3 à 5 passes : contrat, ADR et alignement de la grille (1) ; niveau SER écrit les graines de couronne par année (1) ; niveau massif les
lit et les ajoute, avec refus clair (1) ; tests (deux massifs voisins de la même SER reçoivent les mêmes graines extérieures là où leurs
couronnes se recouvrent ; sans fichier : refus ; clé différente : refus ; massif isolé sans lien : résultat **inchangé** au bit près
aujourd'hui) et mutations (1) ; reprise de relecture (1). La mesure sur C20 (26 à 27 h de calcul) reste une action de Pascal.

## 4. Pas de (a) et (b) ensemble

(b) a besoin d'une SER **calculée une fois, en entier** et lue par plusieurs massifs ; c'est exactement la condition qui rend (a) exact
(§2.2). (a) sans (b) ne profite à personne : aucun massif ne lit les dalles. Les deux ne s'opposent donc pas ; (b) rend (a) utile, mais
(a) n'est qu'un détail de rangement qui n'a de valeur que si (b) existe.

## 5. Recommandation

**Faire (b), réduit aux graines entrantes sur la couronne, et laisser (a) de côté.**

- (a) rapporte environ zéro heure et demande une clé par dalle avec un entourage de K × n : cher et fragile (§2.2).
- (b) ne fait pas gagner de temps mais corrige un défaut du modèle (graines perdues au bord), avec les mêmes paramètres (aucune valeur
  écologique nouvelle), et c'est le seul lien qui réponde à la phrase de Pascal.
- (b) est à faire **après** une SER mesurée : tant que C20 n'a pas tourné entièrement (non mesuré, plan de la mission 210), il n'y a pas
  de calcul de SER à réutiliser. Le contrat et l'ADR peuvent être écrits avant ; le code, après la mesure de C20.
- Variante la plus prudente et réversible : **ne rien changer au résultat par défaut** ; l'option `simulate.seed_inflow_from` absente =
  comportement actuel, bit pour bit.

## 6. Questions de sens pour Pascal (à poser **une par une**, dans cet ordre)

1. **Faut-il que le massif reçoive les graines de la forêt qui l'entoure (calculées par le niveau SER), au lieu de les perdre au bord ?**
   Proposition de l'IA : oui, en option, absente par défaut. Si non, la mission 224 s'arrête là (rien à coder, (a) ne rapporte rien).
2. **L'origine de la grille d'un massif doit-elle être alignée sur celle de la SER (multiple de 20 m), ou accepte-t-on un rééchantillonnage
   des graines entrantes ?** Proposition : alignement imposé (refus sinon) ; le rééchantillonnage fait un choix de sens sur la répartition
   des graines dans une cellule.
3. **Le maximum |Q| du massif doit-il inclure les graines entrantes, ou rester celui des seuls arbres du massif ?** Proposition : inclure
   (la règle |Q| vise le bruit de la FFT : le maximum doit porter sur le champ complet) ; ce choix change les motifs de zéros du massif
   (le test d'invariance l'écrit).
4. **Les paramètres de régénération étant provisoires, le champ de graines entrantes doit-il porter la marque « provisoire » dans
   `run.json` ?** Proposition : oui, par héritage, sans autre traitement.
5. **Le calcul de la SER (26 à 27 h sur C20, non mesuré) est-il lancé par Pascal, avant le code de (b) ?** Proposition : oui ; sans mesure,
   la taille du fichier de graines par année et la durée ne sont que des estimations.

## 7. Ce qui n'est pas dit ici

- Aucune mesure : toutes les durées sont des estimations (E) tirées du plan de la mission 210 ; l'effet des graines entrantes sur un
  massif réel n'est pas chiffré (à mesurer sur Marsannay avec un niveau SER calculé : aujourd'hui sans `cohorts_init.parquet` réel, les
  cohortes de Marsannay sont **provisoires**, journal du 10/12/2026).
- La part des essences à longue dispersion dans les massifs cibles n'est pas connue (H).
- Le massif ne rétroagit pas sur la SER (§3.2) : à dire à Pascal si deux massifs voisins se calculent à tour de rôle.

## Décisions de Pascal du 11/12/2026

Pascal a répondu aux cinq questions du §6, **toutes comme proposées** (transmis par l'orchestrateur, reprise 1 de la mission 224) :

1. **Oui** : le massif reçoit les graines de la forêt qui l'entoure, calculées par le niveau SER ; option `simulate.seed_inflow_from`,
   absente par défaut, comportement actuel inchangé au bit près ; **la piste (a) n'est pas codée**.
2. **Alignement imposé** de l'origine du massif sur celle de la SER (multiple de 20 m) ; refus clair sinon ; pas de rééchantillonnage.
3. **Le maximum de référence de la règle |Q| du massif inclut les graines entrantes** quand l'option est activée.
4. **Marque « provisoire »** dans `run.json` du massif pour les graines entrantes quand les paramètres de régénération le sont.
5. **La mesure de C20 au niveau SER est lancée avant le code**, sur le top départ de Pascal.

Écrits dans cette passe, sans code moteur : l'[ADR 0010](../adr/0010-graines-entrantes-du-niveau-ser.md) (proposée) et le contrat
`simulate.seed_inflow` (`contracts/tables/sim/seed_inflow.schema.json`, `catalog.yml`, README, cas conforme et cas fautif). Suite des
contrats : 1164 tests verts.

## Découpage du code à venir (après la mesure de C20)

Chaque passe est testable seule et laisse la suite verte. Estimation : une passe = 3 $ (E).

| Passe | Contenu | Tests (écrits d'abord) |
|---|---|---|
| **P0** (Pascal) | Mesure de C20 au niveau SER : durée, pic de mémoire des années, taille de `sim/` | `bench/m5/mesure_dalles.sh` ; chiffres dans le plan ; sert à dimensionner P2 |
| **P1** Config et garde d'alignement | `simulate.seed_inflow_from` dans `config.schema.json` et `config.rs` ; lecture de l'origine de la SER ; refus si l'origine du massif n'est pas sur la grille de la SER ; `run.json` : schéma du champ `seed_inflow`, version relevée | contrats : config avec et sans l'option, origine décalée de 10 m refusée avec message ; **non-régression : option absente, sorties identiques au bit près** (zone d'essai, références existantes inchangées) |
| **P2** Écriture par le niveau SER | `seed_inflow` : pour chaque massif demandé, **production de graines** par année et par essence des cellules de sa couronne, à partir des cohortes de ces cellules ; même fécondité, **sans noyau** ; marque `provisional` ; validateur appelé en fin de module ; unité de `seeds` fixée et écrite dans l'ADR | contrat conforme ; production d'une cellule = calcul à la main sur une petite SER, **égalité attendue** (aucune FFT) ; cohortes **dans** l'emprise du massif non écrites (mutation : les écrire fait échouer) ; paramètres provisoires donnent `provisional = true` |
| **P3** Lecture par le massif | production de la couronne ajoutée aux sources de graines **avant** la convolution du massif (noyau appliqué une fois) ; maximum de |Q| pris sur le champ complet ; refus (code 2) : fichier absent, année manquante, `t0` / version / jeu de paramètres différents | oracle : **calcul à la main sur une petite grille** (massif de quelques cellules, couronne de K = 1 à 2, noyau simple), avec égalité attendue des arrivées ; seuil de |Q| qui compte (mutation : maximum du massif seul détecté) ; mutation : noyau appliqué deux fois détectée ; chaque refus testé |
| **P4** Dalles et reprise | l'option avec `tiling_cells` : la clé de reprise couvre l'empreinte du fichier de graines entrantes ; une autre clé repart de t0 (rien ne se mêle) ; fenêtre qui touche la couronne | invariance dalles / d'un seul tenant avec l'option ; clé différente = rien de réutilisé ; reprise après coupure identique à un calcul continu |
| **P5** Deux massifs et bilan | deux massifs voisins de la même SER : ils reçoivent la **même production** là où leurs couronnes se recouvrent ; rapport et README ; mesure sur Marsannay si une SER réelle existe (sinon cohortes provisoires, dit) | test des deux massifs, **égalité exacte sans tolérance FFT** ; mutation : alignement décalé ; mention « provisoire » dans le rapport ; mesure chiffrée ou « non faite » dit |

Les P1 à P3 se font dans cet ordre ; P4 et P5 après. P1 peut précéder la mesure de C20 (sans calcul lourd) ; P2 en dépend pour la taille.

**Reprise 2 (relecture de la PR #46).** Le contrat transporte la production de graines de la couronne, non plus des graines arrivées (option (i), tranchée par l'orchestrateur, conforme à la spec §7) ; voir §3.1.
