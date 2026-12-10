# ADR 0006 — le niveau SER : des cohortes d'adultes en classes de diamètre fixes, en f32, sur les cellules forestières

- **Date :** 2026-11-26
- **Statut :** acceptée le 26/11/2026 par l'orchestrateur, par délégation de Pascal (choix 12 confirmé par Pascal le même jour) ; Pascal peut la défaire
- **Proposée par :** `dev` de la mission 060 (plan `docs/plans/m5a.md`, §3 et §4, choix T1, T2, T4, T7 et T8)
- **Tranchée par :** — (en attente)

## La décision en une phrase

Au niveau SER, il n'y a pas d'arbres individuels : chaque cellule **forestière** porte, par essence,
un vecteur de **K classes de diamètre fixes** (densités de tiges en **f32**, dernière classe ouverte),
qu'on fait avancer en **espérance** (sans tirage) par une matrice de transfert entre classes ; les
semis sont des cohortes à part, et la dispersion des graines se fait par FFT. Les formats sont fixés
par les contrats `cohorts_init`, `sim.cohorts`, `params/regeneration`, `config` (blocs `ser` et
`regeneration`) et `run` (mission 060).

## Contexte

- Le BRIEF §3 pose les cohortes au niveau SER « sans leur forme » ; aucune ADR n'en décide. Le BRIEF §11
  attend « une SER fictive simulée ; recrutement calé sur le modèle IFN » ; la spec §11 chiffre la mesure
  (N = 1 000, 2 000, 4 000) et l'estimation de mémoire à moins de 10 % de la mémoire résidente.
- Le modèle d'accroissement de l'IFN prend `bal`, la surface terrière des arbres plus gros que l'arbre
  considéré (`dynamics_params`, variable `bal`). Le niveau SER doit donc en garder une trace.
- Décisions de Pascal du 26/11/2026 : Q1 (passage à la futaie : flux du modèle IFN sous couvert, borné
  par le stock de semis), Q2 (stock initial de semis « en régime », déduit, provisoire), Q3 (lumière et
  ombre seules ; gibier, sous-bois et fructification non simulés), Q4 (deux modes, `ifn_direct` et
  `cohorts`, même module de semis pour les deux niveaux), Q5 (clôture sur la mesure, l'extrapolation et
  l'estimation de mémoire).
- Décisions de l'orchestrateur du 26/11/2026 (par délégation), prises au fil des missions 062 et 063 et
  rattrapées ici par la mission 066 : voir les choix 11 à 16.
- Cible du projet : la SER C20 (48 millions de cellules de 25 m, N équivalent ≈ 6 930) en 5 jours et
  31 Go sur le PC de Pascal (28 Go utilisables).

## Options pesées : la forme des adultes (T1)

| Option | Pour | Contre |
|---|---|---|
| (a) **Une cohorte moyenne par essence** : 2 valeurs (tiges, d moyen) | mémoire minimale (≈ 8 octets par essence et cellule) | `bal` n'existe plus : il faudrait l'inventer (ce que le projet s'interdit) ; la distribution des diamètres, donc la mortalité et le passage, est perdue |
| (b) **Classes de diamètre fixes, K par essence** (**proposée**) | `bal` exact à la résolution d'une classe ; mémoire connue d'avance (4 × S × K octets par cellule forestière) ; transfert entre classes simple (matrice d'Usher) ; état initial lisible (`cohorts_init`) | largeur et nombre des classes sont des réglages qui changent les résultats (erreur de discrétisation à dire au rapport) ; mémoire élevée à C20 (voir Conséquences) |
| (c) **Liste de cohortes de longueur variable** | fidèle à la structure réelle | mémoire imprévisible, donc estimation à 10 % invérifiable ; écriture et identité entre fils plus fragiles |

## Choix retenus

1. **Classes fixes.** Le rang `d_class` de 0 à K − 1 (K = `simulate.ser.diameter_classes`) ; la classe
   k couvre [d_min + k·w, d_min + (k + 1)·w[ cm avec d_min = 7,48 cm (C13 = 0,235 m, seuil du modèle de
   recrutement) et w = `simulate.ser.diameter_class_width_cm` ; la dernière classe est ouverte.
   Largeur et nombre sont dans `config.yml`, jamais dans le code.
2. **Transfert entre classes.** Une fraction Δd / w de la classe passe à la suivante (Δd : accroissement
   du modèle IFN pris au centre de la classe) ; les tiges sont conservées dans le transfert, la mortalité
   les retire, le recrutement les ajoute à la classe 0.
3. **f32.** Les densités sont en f32 (la moitié de la mémoire de f64) ; les sommes (surface terrière,
   `bal`, flux) sont faites en f64. Le contrat `sim.cohorts` est de type nombre : il accepte f32.
4. **Cellules forestières seules.** Une cellule non forestière n'a ni classes ni ligne dans
   `cohorts_init` ni dans `sim.cohorts`. Le moteur indexe les cellules forestières de façon dense.
5. **Espérances, sans tirage (T4).** L'accroissement, la mortalité (N × p) et le passage sont calculés
   en espérance au niveau SER : une classe est une densité, un tirage ajouterait du bruit sans
   information, et le test du calage de Q1 est ainsi exact. Au niveau massif, la mort tirée et l'arrondi
   aléatoire des recrues sont gardés (décision de Pascal du 25/11/2026).
6. **Semis.** Cohortes de semis par cellule et essence (densité, hauteur) aux deux niveaux ; état initial
   « en régime » (Q2) ; survie par la lumière sous couvert et la tolérance à l'ombre seules (Q3, forme
   précisée au choix 13) ; passage à 7,5 cm calé sur le flux IFN, borné par le stock (Q1) ; le manque est
   compté (`seedling_stock_limited`). Le stock initial est l'état stationnaire de la dynamique des classes
   annuelles à la survie de la cellule (reprise de la mission 062), signalé au rapport comme déduit des
   modèles et non observé.
7. **Dispersion (T2).** FFT réelle, essence par essence, sur toute la grille, zone tampon comprise
   (largeur du noyau tronqué, `simulate.regeneration.kernel_truncation_cells`) ; la zone tampon est source
   de graines seulement, son bord est absorbant (spec §7). Le noyau est normalisé (somme 1 à 1e-12).
   Forme du noyau fixée au contrat `params/regeneration` : exponentielle-puissance
   k(r) ∝ exp(−(r / a)^b), a et b étant des paramètres par essence, **sans valeur dans le contrat**. Les
   valeurs se dérivent des deux distances de la classe de dispersion de l'essence dans Lososová et al.
   2023 (tableau 1, p. 1488 : d50 et d99, distances contenant 50 % et 99 % des graines) : en deux
   dimensions, la part des graines tombées à moins de r est P(2 / b, (r / a)^b) (gamma incomplète
   régularisée), et a, b résolvent P(2 / b, (d50 / a)^b) = 0,5 et P(2 / b, (d99 / a)^b) = 0,99 (décision de
   l'orchestrateur du 26/11/2026, mission 062). Cette dérivation est marquée `provisoire` avec la classe et
   les deux distances en source ; une essence sans classe lue n'a pas de noyau (code 2).
   **K couvre d99** (décision de Pascal du 27/11/2026, mission 080) : `simulate` refuse (code 2, message
   nommé avec l'essence, son d99 et le K demandé), aux deux niveaux, un `kernel_truncation_cells` tel que
   K × pas < d99 (pas = 20 m, ADR 0009) pour une essence présente, d99 étant recalculé exactement de `kernel_scale_m` et
   `kernel_shape` (rayon où P(2 / b, (r / a)^b) = 0,99) ; la renormalisation ne déplace ainsi au plus que 1 %
   des graines. Aucun terme de plus au contrat.
   Convolution directe écartée : environ 4 jours à C20 pour 8 essences.
8. **Règle |Q| (T3).** Mise à zéro symétrique de |Q| < `zero_threshold` × max|Q| par (essence, année),
   comptée dans `zeroed_values` ; une valeur négative au-delà du seuil arrête le moteur (code 3).
9. **Sorties (T8).** Pas de `sim/trees` au niveau SER. `sim/cells` et `sim/cohorts` sont écrits à t0,
   tous les `simulate.ser.write_step` ans et à la dernière année ; les autres années n'existent pas et
   ne sont jamais interpolées. À N = 4 000, une année de `sim/cells` fait environ 50 millions de lignes.
10. **Mémoire (T7).** `run.json` porte `memory_estimate_max_bytes` (la plus grande estimation faite
    avant les pas) et `memory_peak_rss_bytes` (`VmHWM`, `null` hors de Linux, jamais deviné). L'estimation
    est une formule fermée (classes, semis, couches f64, tampons de FFT, tampon d'écriture) plus une part
    fixe du programme mesurée et écrite avec sa mesure.

11. **Maturité en hauteur (mission 062).** Un arbre est semencier quand sa hauteur atteint
    `maturity_height_m`, comme le paramètre de hauteur de maturité de TreeMig (éq. 13, p. 9 de
    TreeMigDocu_251218_Model.pdf). Le terme `maturity_d130_cm` de la version 0.1 du contrat est retiré, sans
    conversion du diamètre en hauteur (une conversion serait une dérivation non sourcée) : contrat en 0.2.
12. **Refus de `ifn_direct` au niveau SER (mission 063).** Le niveau SER avance des espérances sans tirage (choix 5), alors que
    le recrutement direct du modèle IFN (`ifn_direct`) arrondit au hasard des arbres entiers : `simulate.recruitment:
    ifn_direct` avec `level: ser` est refusé, code 2 ; motif confirmé par Pascal le 26/11/2026 : à cette échelle il n'y a pas d'arbres suivis un par un, donc rien à quoi appliquer un recrutement d'arbres entiers ; `ifn_direct` reste au massif, avec la référence de M3a (Q4). Le niveau SER n'a que le mode `cohorts`.
13. **Survie des semis, forme de TreeMig (mission 062, terme ajouté en 066, ombre reprise en 084b, comparaison directe
    en 084c).** Lumière relative de la cellule l = exp(−k × couvert projeté), k = `light_extinction_coef`
    (provisoire) ; le couvert projeté (surface des houppiers projetés sur surface de la cellule) tient la place de
    l'indice foliaire de TreeMig (décision de Pascal du 27/11/2026, provisoire, dite au rapport). Seuil de lumière
    par essence : la tolérance de Niinemets et Valladares 2006 (`shade_tolerance`, 0 à 5) donne klighs par la droite
    de la mission 083, klighs = borné entre `klighs_min` et `klighs_max` de `klighs_intercept` +
    `klighs_per_shade_tolerance` × N (provisoire, erreur ± 1,1 classe, **non testée hors N de 1,5 à 4,6** :
    extrapolation dite au rapport, `docs/referentiels/regeneration.md` §15), puis la loi de TreeMig (TreeMigDocu
    p. 14, après l'éq. 29) : seuil = `light_threshold_high_slope` × klighs + `light_threshold_high_intercept` si
    klighs ≥ `light_threshold_klighs_break`, sinon max(0, `light_threshold_low_slope` × (klighs −
    `light_threshold_low_klighs_origin`)). **Comparaison directe (décision de Pascal du 27/11/2026, qui remplace la
    répartition sur dix classes de 084b)** : part de la cellule sous le seuil = 1 si l < seuil, 0 sinon ; l = seuil :
    0 (TreeMig, éq. 39 p. 16 : « l_up < seuil » est strict ; pour une lumière unique l_low = l_up = l, et la
    fraction de l'éq. 39 serait 0 / 0) ; mortalité de stress = `stress_mortality` × part (éq. 40) ; survie
    s = max(0, `seedling_survival_full_light_yr` − mortalité de stress) (éq. 37). **Il n'y a plus de classes de
    lumière** : TreeMig répartit la lumière d'une cellule sur dix classes par une loi (normale de l'indice foliaire)
    que le dépôt n'a pas, et n'imprime pas leurs bornes ; avec une lumière unique par cellule, ranger l dans des
    classes de largeur égale inventée aurait fait dépendre le résultat de ces bornes (et de la fraction de la
    classe coupée) sans source. Les classes de TreeMig reviendront avec une répartition sourcée de la lumière dans
    la cellule. `light_class_count` est retiré du contrat (version 0.5) : plus exigé, et refusé par son nom
    (« terme retiré », code 2) s'il est fourni. Les neuf termes (constantes de la correspondance, de la loi, bornes
    de klighs) sont des termes de `params/regeneration` (contrat 0.5), cherchés comme les autres à l'essence, au
    groupe, puis dans `toutes_essences` : aucun dans le code, absent = code 2 ; `klighs_min` > `klighs_max`,
    seuil hors de 0 à 1 = code 2. `stress_mortality` (0,184, éq. 40) est un terme du contrat depuis la version 0.3
    (décision de Pascal du 26/11/2026). Mode `cohorts` : `flags.parquet` porte aussi le signalement
    `ombre_semis_provisoire` (renommé en mission 086 : il n'y a plus de classes), qui dit : plus de classes, extinction provisoire,
    couvert projeté à la place de l'indice foliaire, une seule lumière par cellule, comparaison directe, klighs
    dérivé de Niinemets à ± 1,1 classe et non testé hors de la plage de N testée (termes `klighs_tested_n_min` et
    `klighs_tested_n_max`, contrat 0.6, sourcés sur regeneration.md §15.2) : le message nomme les essences présentes hors
    de cette plage. Les résultats `cohorts` ont changé avec
    084b (`tests/m5/reference/cohorts_ombre_en_classes_084b.json`) puis avec 084c (nouvelle référence
    `tests/m5/reference/cohorts_comparaison_directe.json`) ; `ifn_direct` est inchangé
    (`tests/m3/reference/nominal.json`).
14. **Essences candidates prises dans `cohorts_init` (mission 063).** Au niveau SER, les essences simulées
    sont celles de `cohorts_init` ; parmi elles, sont candidates au recrutement celles qui ont les quatre jeux
    de paramètres (T6). Une essence qui n'a que des lignes propres dans `params/` sans cohorte dans la SER
    n'est pas candidate : sans adulte, elle n'aurait ni semenciers ni graines.
15. **Validateur sobre (mission 063).** Au niveau SER, `simulate` appelle le validateur avec le pool mémoire
    d'Arrow du système et un seul fil de calcul : environ 140 Mio au lieu de 240 à 270 Mio à N = 1 000, pour
    10 à 20 % de durée en plus, sans effet sur ses verdicts. Le validateur est un enfant de `simulate` : sa
    mémoire compte dans la mémoire résidente mesurée.
16. **`malloc_trim` (mission 063).** Après l'écriture de t0 et de chaque année écrite, `simulate` appelle
    `malloc_trim(0)` de la glibc (seul bloc `unsafe`, commenté, Linux et glibc seulement) pour rendre au
    système la mémoire libérée : sans lui, la mémoire résidente dépasse l'estimation d'environ 40 Mio à
    N = 1 000. Sans effet sur les résultats ; hors de la glibc, l'estimation peut être sous la mémoire
    résidente.

## Conséquences

- **Mémoire à C20 (risque n° 1, plan §6).** 4 octets × S × K par cellule forestière : avec S = 8 essences
  et K = 15 classes, 480 octets par cellule, soit environ 23 Go si les 48 millions de cellules étaient
  toutes forestières, pour 28 Go utilisables. Le taux de boisement de C20 est de 38 % (`docs/referentiels/surfaces-ser.csv` : 11 440 km² de
  surface boisée sur 29 980 km²), soit environ 18,3 millions de cellules forestières et, à 480 octets,
  environ 8,8 Go pour les seules classes ; environ 21,5 Go au total estimés (cas de référence S = 8, K = 15,
  Σ A = 32, cellules forestières seules, carré : `bench/results/M5.md` §4 ; la mesure et l'extrapolation sont dans `bench/results/M5.md`). Les
  leviers, chiffrés par la mission F (064) : moins de classes, essences regroupées, cellules forestières
  seules (déjà retenu), découpage de la SER en blocs. Un verdict négatif est porté à Pascal avant M5b
  (Q5).
- **Deux chemins de recrutement** (`ifn_direct`, `cohorts`) à tester tous les deux ; `nominal.json` de
  M3a reste la référence de `ifn_direct`, `cohorts` aura la sienne, « technique, non validée
  écologiquement ».
- **Rétrocompatibilité.** `recruitment` n'est pas imposé par le schéma de `config.yml` (les configs de
  M3a restent conformes) : c'est `simulate` qui s'arrête (code 2) sans lui. Les clés de `run.json` propres
  à M5a ne sont exigées que si `recruitment` y figure ; un `run.json` de M3a reste conforme.
- **Ce que le validateur ne contrôle pas** (règles entre fichiers, tenues par les tests et le moteur) :
  `d_class` < K ; `cell_id` dans la grille et forestier ; colonnes de semis de `sim/cells` présentes si et
  seulement si `run.json` dit `cohorts` ; années de `sim/cohorts` = suite de `write_step` ; termes de
  `params/regeneration` lus par le moteur présents pour chaque essence (code 2 sinon).
- **`post` et `assets`** ne lisent pas le niveau SER : ils le refusent (code 2) jusqu'à M5b.
- La mention « gibier, sous-bois et fructification non simulés » est écrite dans `run.json`
  (`not_simulated`), le rapport et la fiche ; la mention « semis non simulés » ne l'est plus en mode
  `cohorts`. En mode `cohorts`, `sim/flags.parquet` porte aussi, à t0, `stock_initial_en_regime` (Q2) et
  `lumiere_et_ombre_seules` (Q3) ; la note de l'index des tuiles (`assets`) dit les semis simulés, techniques
  et non validés, et non « semis non simulés » (mission 066).

## Réversibilité

Changer K ou w : `config.yml` seul. Changer la forme des classes (option c) : nouveau contrat
`sim.cohorts`, donc nouvelle ADR. Revenir au niveau massif seul : `simulate.level: massif` n'est pas
touché.

## Avenant du 28/11/2026 : la FFT prend le même chemin sur toutes les machines

- **Constat (mission 093, `bench/results/M5.md` §8.1).** `rustfft` 6.4.1 choisit à l'exécution AVX+FMA,
  SSE4.1, NEON ou un code scalaire selon le processeur, y compris par `realfft`. Les trois chemins
  essayés donnent des octets différents dans `sim/cells` (`seedlings_ha`, `seedling_h_mean`, écart relatif
  au plus 4e-15 en SER et 1,7e-10 dans le massif) et dans `zeroed_values` de `run.json`. L'identité au bit
  près ne tenait donc qu'à machine égale.
- **Décision (orchestrateur, par délégation de Pascal du 28/11/2026).** `rustfft` et `realfft` sont pris
  sans leurs options par défaut (`default-features = false`) : toutes les machines prennent le code
  scalaire. La FFT seule est plus lente de × 1,03 à × 1,28 (`bench/m5/noyau_fft`, mission 094) ; le
  coût de bout en bout n'est pas distinguable à ces tailles (§8.1). Un test de non-régression compare
  les empreintes des sorties de la construction du dépôt à celles d'une référence (mission 094).
- **Ce que ça ne couvre pas.** Les fonctions mathématiques de la bibliothèque système (`exp`, `ln`) peuvent
  encore différer d'un système à l'autre ; la promesse est « mêmes octets à système égal, quel que soit le
  processeur x86-64, pour la FFT ». ARM (NEON) n'est pas mesuré : le chemin scalaire y est le même code,
  c'est une déduction, pas une mesure. La CI (x86-64) passe le test d'identité ; le modèle de son
  processeur est à écrire dans le journal du job (mission 096).
- **Réversibilité.** Rétablir les options par défaut rend les chemins vectoriels ; les sorties de référence
  changeraient alors aux derniers chiffres des semis.

## Avenant du 09/12/2026 : la référence du chemin figé de la FFT est refigée à 20 m

- **Constat (mission 210, ADR 0009).** La grille de simulation passe de 25 m à 20 m. Le massif fictif n'a plus les
  mêmes cellules : les empreintes de `tests/m5/reference/fft_scalaire_massif.json`, prises à 25 m avec le binaire
  `scalaire` de la mission 093 (SHA-256 commençant par f701c8e5347366a8), ne peuvent plus être celles du dépôt.
- **Décision (orchestrateur, par délégation de Pascal, 09/12/2026 ; Pascal avait posé la question le même jour).**
  La référence est refigée à 20 m : même chemin scalaire de la FFT, mêmes réglages (massif fictif en cohorts, 3 ans,
  graine 42, 1 fil, K = 1), nouvelle origine (mission 210, `grille_m: 20`, SHA-256 du binaire qui l'a produite). L'ancienne
  référence est gardée dans `fft_scalaire_massif_25m_historique.json`, marquée comme historique ; la preuve de lignée
  de `bench/results/m5_fft_identite.csv` (mission 093, 25 m) porte sur elle et reste vraie. Le test de lignée vérifie
  l'historique ; un test dit l'origine de la référence courante. Le contrat de la FFT (même chemin sur toutes les
  machines) est inchangé ; les noyaux d'essai du massif sont adaptés (échelle 3,0 m, d99 = 19,9 m couvert par K = 1).
- **Réversibilité.** Revenir à 25 m (ADR 0009) : remettre l'historique en référence courante.

### Complément du 09/12/2026 : la référence de la zone d'essai de `simulate`

La même décision (orchestrateur, par délégation de Pascal, 09/12/2026) couvre `simulate/tests/reference/resume_zone_essai.csv`,
résumé par année et essence de la zone d'essai de 8 × 6 cellules, passée de 25 m à 20 m. Seul le jeu d'entrée change (maille,
positions des 600 arbres) ; le moteur n'est pas modifié. L'ancienne référence est gardée dans
`resume_zone_essai_25m_historique.csv`. Réversibilité : remettre l'historique en référence courante et `PAS = 25.0`.

## Avenant du 09/12/2026 : identités de position et échange de bordures pour C20 (étape 7, mission 210)

Plan : `docs/plans/c20-catalogue-de-dalles.md` (validé par l'orchestrateur, par délégation de Pascal). Règle de référence :
ADR 0006 de nemetonplateforme (calcul par catalogue de dalles).

- **Identités dérivées de la position.** L'identité d'un arbre n'est plus un compteur global mais
  `identite(cellule, année de naissance, rang)` (`alea::identite`, mélange SplitMix). Arbres initiaux : année 0, rang dans la
  cellule après tri par (cellule, `tree_id`) ; recrues : année du pas, rang dans la cellule. Un découpage en dalles redonne donc
  les mêmes identités, donc les mêmes tirages. Les cohortes du niveau SER tiraient déjà par cellule : inchangées.
- **Effet sur les résultats.** Seul le niveau massif (arbres) change : tirages de mortalité et positions des recrues. Les
  références du niveau SER pur (`ser_nominale` de `cohorts_comparaison_directe.json`, `cohorts_avant_ombre_treemig.json`,
  `cohorts_ombre_en_classes_084b.json`) n'ont pas bougé : c'est la preuve. **Quatre références sont refigées**, chacune avec
  son ancienne version gardée à côté (historique « 20 m, compteur ») et son empreinte SHA-256 figée par un test :
  1. `simulate/tests/reference/resume_zone_essai.csv` → `resume_zone_essai_20m_compteur_historique.csv`
     (`resume_zone_essai.origine.json`, `tests/m5/test_resume_zone_essai_lignee.py`) ;
  2. `tests/m5/reference/fft_scalaire_massif.json` → `fft_scalaire_massif_20m_compteur_historique.json` ;
  3. la partie `massif_cohorts` de `tests/m5/reference/cohorts_comparaison_directe.json` (17 fichiers sur 18 changent ;
     `ser_nominale` inchangée) → `cohorts_comparaison_directe_20m_compteur_historique.json` ;
  4. `tests/m3/reference/nominal.json` (la référence de M3a, empreinte reportée dans `tests/m5/test_m5_modes.py`) →
     `nominal_20m_compteur_historique.json`.
  Les empreintes des trois dernières historiques sont figées par `tests/m5/test_references_etape7_lignee.py`. Décision :
  refigeage par l'orchestrateur, par délégation de Pascal, le 09/12/2026. Réversibilité : remettre chaque historique en
  référence et l'ancien compteur d'identités.
- **Échange de bordures par disque (décision de l'orchestrateur, par délégation de Pascal) : choix d'architecture, en
  partie seulement codé.** Le choix : deux années d'état à la fois sur disque (t et t+1, environ 42 Go) ; l'état de t−1
  supprimé dès que t+1 est complet et marqué `.done` ; les années retenues pour les sorties (`cells/`, `trees/` du cœur)
  conservées ; avant de lancer, au moins 60 Go libres, sinon arrêt avec un message clair. **Ce qui est codé** (étape 7b,
  `simulate/src/catalogue.rs`, testé par `simulate/tests/catalogue.rs`) : la convolution des graines par dalles, branchée sur
  les deux niveaux par la clé facultative `simulate.regeneration.tiling_cells` (qui, à ce stade, **ne réduit pas la
  mémoire** et, au niveau SER, **l'augmente** d'une copie de l'état de toute la grille, `suivant = etat.clone()`, que
  `memoire::estimer_ser` n'estime pas) ; **le pas annuel complet dalle par dalle** (`ser::pas_annuel_par_dalles` : un moteur par fenêtre cœur + bande,
  maximum de |Q| de la grille imposé, état de toute la grille en mémoire), prouvé égal au calcul d'un seul tenant au
  **niveau SER** (tiges f32 1e-6 relatif, h_dom 1e-9, semis 1e-9 du maximum ; comptes entiers, signalements et totaux
  de recrues et de morts des seuls cœurs ; la mutation de la bande à K−1 et celle du masque de cœur sont détectées), refusé
  si la bande est inférieure à K, et **appelé par `simuler_et_ecrire` au niveau SER** quand `tiling_cells` est donné (le
  niveau massif n'est **pas** fait) ; l'ordonnanceur de deux années sur disque avec suppression de t−1 après `.done` de
  t+1 et reprise, qui n'est exercé que par ses tests et n'écrit pas l'état complet des dalles, **pas branché sur
  `simuler_et_ecrire`**. **Ce qui ne l'est pas encore** : le pas par dalles du niveau massif (cohortes) ; l'ordonnanceur
  sur disque de la simulation complète ; l'arrêt sous
  60 Go libres au lancement (la fonction `verifier_disque` existe, aucun lancement ne l'appelle) ; la conservation des années
  retenues pour les sorties quand t−1 est supprimé ; l'état complet (tiges, semis, h_dom) par dalle ; l'index
  `sim/catalogue.json` ; la clé `simulate.tiling.memory_ceiling_gb`. L'étape 7b est à finir avant tout lancement de C20.
- **Limite mémoire des sessions.** Les essais de cette étape sont faits sous une limite de mémoire de session (14 Go) ;
  tout besoin supérieur sera dit ici et dans la PR, non contourné.

### Complément du 09/12/2026 : ce que le calcul par dalles garantit à l'octet, et ce qu'il ne garantit pas (étape 7b)

- **Exception à « entiers à l'octet près » : `valeurs_mises_a_zero` n'est pas invariant.** Ce compte de `run.json` compte le bruit
  de la FFT (±1e-17) dans les cellules où la valeur exacte est nulle ; ce bruit change avec la taille du tableau de la FFT, donc
  avec le découpage (92 contre 90 dans l'essai de `simulate/tests/catalogue.rs`). Ce qui est invariant, et prouvé : le **motif**
  des zéros de la règle |Q|, l'occupation et l'état entier ; les réels, à 1e-11 du maximum pour le champ de graines.
  `valeurs_mises_a_zero` est donc un diagnostic, exclu de la preuve d'invariance. **Décision de l'orchestrateur, par
  délégation de Pascal, le 2026-12-09, à confirmer par Pascal au bilan.** Les tolérances sont chiffrées dans la spec du
  moteur (`docs/spec.md`, « Calcul par dalles », règle 10 de l'ADR 0006 de la plateforme). Elles diffèrent selon le niveau :
  1e-11 du maximum pour le champ de graines (une convolution), mais 1e-6 relatif pour les tiges en f32 et 1e-9 du maximum
  pour les semis du test de bout en bout (`simulate/tests/ser.rs`), parce que ces sorties passent par le f32 et cumulent
  cinq années.
- **Le maximum de |Q| est celui de toute la grille.** `mettre_a_zero` met à zéro les valeurs sous `seuil × max|Q|` : avec un
  maximum propre à chaque dalle, le seuil serait différent. Le maximum de la grille (maximum des maxima des dalles, qui ne dépend
  pas de l'ordre) doit être connu avant de mettre à zéro, donc **une passe de convolution de plus par année et par essence
  candidate** (ou les champs reçus gardés sur disque entre les deux passes). À C20, c'est le prix de la reproductibilité.
- **Limite mémoire des sessions de travail** : les essais de cette étape tournent sous 14 Go ; aucun test n'en a eu besoin de plus.
  Un test ou un calcul qui en demanderait davantage serait dit ici et dans la PR, non contourné.

### Complément du 10/12/2026 : l'état du niveau SER sur disque (étape 7c, premier morceau)

Avec `simulate.regeneration.tiling_cells`, au niveau SER, l'état (tiges, h_dom, semis) est rangé sur disque par dalle
(`simulate/src/etat_dalles.rs` : un fichier par cœur de dalle et par année, écriture atomique, marqueur `.done`) ; deux années
au plus sont présentes, t − 1 étant supprimée quand t est complète ; la copie `suivant = etat.clone()` n'existe plus. Les
sorties `cohorts/` et `cells/` sont écrites par dalle (cœur seulement, `cell_id` de la grille entière), dans des fichiers
`part-<dalle>-<n>.parquet` (aucun plafond de fichiers par dalle ; une partition sans ligne reçoit un fichier vide `part-00000.parquet`) : **les lignes d'une partition sont donc rangées dalle par dalle, non plus dans l'ordre des
`cell_id`** (les lecteurs de partition par dossier ne sont pas touchés ; un lecteur qui supposerait l'ordre des `cell_id` devra
trier). **Limite connue** : la lecture des cohortes de t0 reste d'un seul tenant, donc le pic de mémoire du processus est celui de
t0 ; seul le pic de la phase des années baisse (mesure : plan §7c). Preuve : le test de bout en bout de `simuler_et_ecrire`
(`tests/ser.rs`) passe par ce chemin ; mesure sur une SER fictive de 700 × 700 dans le plan.

Mesure du pic de mémoire des années : la variable d'environnement `SIMULATE_MESURE_PIC_ANNEES` remet `VmHWM` à zéro après t0
(`bench/m5/mesure_dalles.sh`) ; **sans elle, rien n'est remis à zéro**, `memory_peak_rss_bytes` de `run.json` reste le pic de tout
le processus (contrat `run.schema.json`, critère M5a), avec ou sans `tiling_cells`.

`bench/m5/mesure_dalles.sh` refait la mesure (SER fictive de 700 × 700, dalles de 128, 4 ans) : sorties identiques au seul tenant
(2,23 M lignes de `cohorts/`), pic des années 80,2 Mo d'un seul tenant contre 59,8 Mo par dalles. **L'estimation
`memoire::estimer_ser_annees_par_dalles` (38,6 Mo) est en dessous du pic mesuré (écart −36 %) : elle n'est pas prudente** (elle ne
compte ni la reconstruction du moteur de chaque fenêtre à chaque passe, ni les tampons d'écriture des sorties par dalle) ; elle n'est
que journalisée sur stderr, jamais utilisée comme garde ; à recaler avant d'en faire une.
