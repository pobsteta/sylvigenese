# Plan de l'étape 7 (mission 210) : C20 à 20 m par catalogue de dalles

Statut au 09/12/2026 : plan **validé** par l'orchestrateur (délégation de Pascal) ; **étape 7 en cours, PR #38**.
- **7a identités de position : faite** (références refigées sous avenant, historiques gardés).
- **7b catalogue : à moitié faite.** Faits et testés : découpage, convolution des graines par dalles (branchée sur les deux
  niveaux par `simulate.regeneration.tiling_cells`, qui **ne réduit pas encore la mémoire**), taille de dalle déduite d'un
  plafond, refus sous 60 Go (fonction), clé de reprise et `.done`, ordonnanceur de deux années sur disque (testé seul).
  **Mis à jour le 10/12/2026 (PR « 7b suite »)** : `ser::pas_annuel_par_dalles` (un moteur par fenêtre, pas complet dalle
  par dalle, maximum de |Q| de la grille imposé) est codé et prouvé égal à un seul tenant ; il rend les comptes, totaux et
  signalements des seuls cœurs (comparés au seul tenant) et **`simuler_et_ecrire` l'appelle au niveau SER** quand
  `tiling_cells` est donné. Reste en mémoire : l'état de toute la grille, et **en plus une copie de cet état** (`suivant = etat.clone()`), que
  `memoire::estimer_ser` n'estime pas : au niveau SER, la clé **augmente** la mémoire au lieu de la réduire.
  **Toujours non branché** : état complet des dalles sur disque (deux années), sorties par dalle, `sim/catalogue.json`,
  conservation des années de sortie, appel de `verifier_disque` au lancement, clé `simulate.tiling.memory_ceiling_gb`.
  **Pas fait non plus : le niveau massif** (cohortes, `ifn_direct` exclu) n'a ni pas annuel par dalles ni preuve d'invariance
  complète ; seule la convolution des graines y passe par dalles. À finir avant de lancer C20.
  **Écart au §6 (déclaré le 10/12/2026)** : la preuve de bout en bout du pas annuel complet (`tests/ser.rs`) tourne sur une
  grille de **8 × 6** (dalles de 3 et 5, K = 3, 4 ans), **niveau SER seul**, et compare l'état (tiges, h_dom, semis), les comptes
  entiers (sauf `valeurs_mises_a_zero`), les signalements et les totaux de recrues et de morts. La grille de 50 × 50 (dalles de 16 et 24) du §6
  ne vaut que pour la convolution des graines. Le maximum de |Q| imposé a son propre test (`tests/pas.rs`, deux mutations).
- **7c : premier morceau fait (état du niveau SER sur disque, sorties par dalle)** : `etat_dalles.rs`, `pas_annuel_par_dalles_disque`,
  `boucle_par_dalles` ; plus de copie `suivant` ; `memoire::estimer_ser_annees_par_dalles`. Mesure sur une SER fictive de
  700 × 700 (186 200 cellules forestières, 2 essences, 6 classes, 4 ans, 2 fils) : sorties identiques au seul tenant
  (2,23 M lignes de `cohorts/` à 2026, 372 400 de `cells/` ; entiers identiques, réels à 1e-15 du maximum ; recrues, morts,
  cellules mêlées identiques) ; pic de mémoire résidente de la phase des années 80,0 Mo d'un seul tenant contre 59 à 61 Mo par
  dalles de 128 (−25 %) ; pic du processus entier 145 Mo contre 131 Mo (dominé par t0). **Reste** : t0 par dalles (lecture des
  cohortes), `sim/catalogue.json`, `verifier_disque`, `memory_ceiling_gb`, test `ifn_direct`, niveau massif par dalles.
- **7c mesure sur Marsannay à 20 m : faite le 10/12/2026, sur des cohortes PROVISOIRES** (décision de Pascal du 10/12/2026 : la mesure
  porte sur la mémoire et l'identité des sorties, pas sur le réalisme des cohortes). `bench/m5/cohortes_marsannay_provisoire.py`
  (PROVISOIRE, sans valeur écologique) construit `data/marsannay_20m_ser` : rasters de Marsannay, paramètres d'essai de
  `tests/m5/ser_fictive.py` (essences 03 et 61, SER C20 et C51 « sans effet »), cohortes dérivées de l'IFN de Marsannay (forme
  diamétrale de chaque essence) et de `stand_map.tif` (facteurs déterministes) ; 26 067 cellules forestières avec cohortes (les
  cellules sans hauteur LiDAR n'en ont pas), 312 804 lignes. Mesure : `ZONE_EXISTANTE=marsannay_20m_ser T0=2025
  bench/m5/mesure_dalles.sh 0 64 3` (grille 251 × 222, dalles de 64, 3 ans, 2 fils) : sorties **identiques** au seul tenant
  (260 670 lignes de `cohorts/` à t0 et 312 804 à 2028, 52 134 et 53 288 de `cells/` ; entiers identiques, réels à 4,8e-13 du
  maximum ; recrues 39 186, morts 20 070, cellules mêlées, cellules au plafond de hauteur 1 844 identiques) ; pic de mémoire des
  années 31,9 Mo d'un seul tenant contre 21,5 Mo par dalles (−33 %) ; pic du processus 142 Mo contre 131 Mo (t0 d'un seul
  tenant) ; **estimation `estimer_ser_annees_par_dalles` 17,5 Mo contre 21,5 Mo mesurés (écart −18 % : toujours pas prudente ;
  −36 % sur la SER fictive de 700 × 700)** : aucune garde de mémoire par dalle n'est branchée tant qu'elle n'est pas recalée.
  Marsannay est trop petit (55 722 cellules) pour montrer l'échelle de C20 ; c'est une preuve d'identité sur des rasters réels.
- Écarts au plan d'origine, voir l'avenant de l'ADR 0006 : `valeurs_mises_a_zero` n'est pas invariant ; une passe de
  convolution de plus par année (maximum de |Q| de la grille) ; tolérances 1e-11 / 1e-9 / 1e-6 selon le niveau.
(Texte d'origine : proposition du `dev`, aucun code dans la PR du plan.)
Règle suivie : ADR 0006 de nemetonplateforme (calcul par catalogue de dalles, acceptée par Pascal le 08/12/2026),
catégorie **itératif**. Étiquettes : (L) lu dans le code ou dans un plan du dépôt, (E) estimé ici, (H) hypothèse.
- **Étape 8 (PR en brouillon, branche `mission/210-e8`), décision de Pascal du 11/12/2026 : `sim/etat_dalles` gardé sur erreur,
  reprise du calcul.** Fait : (1) sur erreur, l'état par dalles n'est plus effacé ; un message dit où il est ; il n'est effacé que
  quand le calcul aboutit. (2) Chaque année complète range son résultat (comptes, signalements, totaux) dans
  `etat_dalles/resultat-<année>.json`, sous une clé = `cle_de_reprise(empreinte de config.yml, version du moteur, t0, côté)` ; relancer
  le même calcul (dossier de sortie existant avec `etat_dalles`, `tiling_cells` posé) reprend après la dernière année complète, retire
  les sorties de l'année à refaire et donne les mêmes sorties qu'un calcul continu. Une autre clé, ou un état de la dernière année
  incomplet : le calcul repart de t0. **Limites** (état de la reprise 12, corrigé ensuite) : la clé n'avait d'abord pas d'empreinte des fichiers d'entrée — elle l'a depuis la reprise 13 (voir « Étape 8, suite »), calculée seulement quand `tiling_cells` est posé ; la lecture de t0 était d'un seul tenant, refaite à la reprise — elle est par dalles depuis la reprise 13 ; une coupure entre l'effacement de l'état de l'année t − 1 et l'écriture du
  résultat de t fait repartir de t0 : **corrigé le 11/12/2026** (le résultat de t est rangé avant d'effacer l'état de t − 1 ; coupure
  simulée entre les deux, mutation de l'ordre détectée).
- **Étape 8, suite (reprise 13, 11/12/2026).** *Clé unique* : la clé de reprise couvre aussi l'empreinte SHA-256 des fichiers d'entrée
  de la zone (rasters, `*.csv`, `*.yml`, `cohorts_init.parquet`, `params/`, `trees_init/` ; pas les sorties) : `entrees::empreinte_des_fichiers`
  (décision de Pascal du 11/12/2026) ; c'est la clé qu'utilisera le catalogue partagé par SER. *Lecture de t0 par dalles* : faite
  (`ser::ecrire_etat_initial_par_dalles_depuis_le_fichier`, `entrees::lire_cohortes_filtrees`) ; `cohorts_init.parquet` est relu une
  fois par dalle (temps contre mémoire) ; comptes et signalements de t0 sont ceux des seules cellules de cœur, et les signalements
  de fenêtre reprennent les `cell_id` de la grille entière (un défaut des signalements par dalles, vu à cette occasion) ; la
  reprise ne relit plus t0 (le résultat de t0 est rangé dans `resultat-<t0>.json`). Seule exception : `--inject-nan` à t0 garde la
  lecture d'un seul tenant. *Gardes du lancement* : `memory_ceiling_gb` (`simulate.tiling.memory_ceiling_gb`, Go) contre
  `estimer_ser_annees_par_dalles` **recalée prudente** (facteur 2 sur le TOTAL, fenêtre et couches de la grille — corrigé le 11/12/2026, il ne portait d'abord que sur la fenêtre, d'où une marge réelle de +1,9 % sur la SER fictive : rapports mesuré / estimé de 1,23 sur Marsannay 20 m
  et 1,55 sur la SER fictive ; calage sur deux mesures seulement, à refaire sur C20) ; `verifier_disque_pour` (place libre lue par
  `df -Pk`, sans `unsafe` ni dépendance nouvelle ; la `libc` n'expose pas `statvfs` sans la déclarer à la main, et `df` est POSIX)
  contre l'état de deux années (le plancher fixe de 60 Go de `verifier_disque` reste pour C20, il n'est pas appliqué à tout
  lancement : il bloquerait les essais et la CI). *Test `ifn_direct`* : `tuiles_retenues` rend le message de l'avertissement, testé.
- **Lien niveau massif / niveau SER : vérifié le 11/12/2026, il n'existe pas dans le code.** Le niveau massif part de
  `trees_init/*.parquet` (arbres) et ne lit aucune sortie du niveau SER (`sim/cohorts`, `sim/cells`) ; le niveau SER part de
  `cohorts_init.parquet`. Aucun module ne lit l'autre (les modules ne se parlent que par fichiers, BRIEF §4, et ce fichier-là n'existe
  pas du massif vers la SER). Conséquence : « la part d'un calcul SER qu'un autre massif de la même SER peut réutiliser » est **nulle
  aujourd'hui**. Un catalogue partagé par SER n'aurait de sens que (a) entre deux zones du **niveau SER** de la même SER, à condition
  que leurs grilles soient alignées sur une grille commune (aujourd'hui chaque zone a sa propre origine et ses `cell_id` : une dalle
  de l'une n'est pas une dalle de l'autre), ou (b) si une décision de Pascal crée le lien massif → SER (le massif lirait des
  semenciers ou des cohortes calculés au niveau SER). **Je n'ai donc pas codé la lecture du catalogue partagé** (consigne : le dire
  avant de coder) ; question posée à Pascal.
- **Étape 9 (reprise 14, 11/12/2026) : niveau massif (cohortes) par dalles, en mémoire.** Fait : `massif_dalles::pas_annuel_cohortes_par_dalles`
  (fenêtre = cœur + bande max(K, 1) ; les cellules de la bande sont **non simulées** dans la fenêtre, comme la zone tampon : sources de
  graines et de concurrence seulement ; maximum de |Q| de toute la grille imposé aux fenêtres par une première passe,
  `pas::maxima_des_arrivees`). Identités : `Cellules::identifiants_globaux` garde le `cell_id` de la grille entière pour le numéro
  d'arbre, le `tree_id` des recrues et le tirage du nombre de recrues (le §4 de ce plan avait déjà rendu l'identité indépendante d'un
  compteur global) ; les signalements de fenêtre sont remis en `cell_id` global. Comptes : seuls les arbres et cellules de cœur
  (`identifiants_globaux` posé : défaut inchangé). Branché dans `sorties::boucle` derrière `simulate.regeneration.tiling_cells`
  (mode cohorts, niveau massif) ; **le chemin sans la clé est inchangé**. Preuve : tests `ser.rs` (arbres, identités, H_dom, semis,
  comptes, signalements, 4 ans, dalles de 3 et de 4, sources inégales et seuil |Q| de 20 %) et de bout en bout (`trees/`, `cells/`,
  `run.json`, `flags.parquet`) ; mutations détectées : bande K − 1, identité locale au lieu de globale, comptage des arbres de bande,
  maximum de |Q| non imposé, bande du branchement. **Limites** : (1) l'état des arbres et des semis de toute la grille reste en
  mémoire, **la clé ne réduit donc pas encore la mémoire du massif** ; je n'ai pas écrit d'estimation « par dalles » du massif :
  sans état sur disque elle n'aurait pas d'objet, et Marsannay n'a pas de zone massif en mode cohorts à mesurer ; (2) pas d'état
  sur disque ni de reprise pour le massif : la mécanique du SER (`etat_dalles.rs`) suppose un état de taille fixe par cellule
  (tiges par classe), alors que celui des arbres est de longueur variable par cellule (numéro, identifiant, position) : il faut
  un format d'état d'arbres par dalle, des arbres qui changent de cellule d'une année à l'autre (ils restent dans la leur ici) et
  le rangement des recrues ; (3) chaque fenêtre balaie tous les arbres (à indexer par dalle avant C20) ; (4) `valeurs_mises_a_zero`
  n'est pas invariante (exception de la spec).
- **Reprise 15** : une relance sous une autre clé retire aussi `cohorts/` et `cells/` de la tentative précédente (test : relance en dalles de 4 après une coupure en dalles de 3 = calcul continu) ; la garde de lancement utilise l'estimation par dalles quand `tiling_cells` est posé (niveau SER) ; la marge de l'estimation s'applique au total (+64 % Marsannay, +29 % SER fictive) ; remise en `cell_id` global selon la sorte du signalement ; `df -Pk --` lu par la colonne de capacité ; empreinte des entrées seulement avec `tiling_cells`.
- **Reste** : état sur disque et reprise du massif ; catalogue partagé par SER (attend la réponse sur le lien) ;
  `sim/catalogue.json` ; mesure de C20.
- **Mesure après l'étape 8, Marsannay 20 m (cohortes PROVISOIRES, dalles de 64, 3 ans, 2 fils, 11/12/2026)** : sorties identiques au
  seul tenant (260 670 puis 312 804 lignes de `cohorts/`, 52 134 puis 53 288 de `cells/`, recrues 39 186, morts 20 070, cellules mêlées
  104 268, cellules au plafond 1 844 : identiques ; réels à 4,8e-13 du maximum). Pic des années 21,4 Mo (dalles) contre 32,2 Mo (seul
  tenant). **Pic du processus 131 Mo (dalles) contre 142 Mo : inchangé par rapport à avant l'étape 8** : à cette taille, il est
  dominé par le chargement des entrées (`Entrees::charger`), non par l'état de t0 ; le gain de la lecture de t0 par dalles ne se voit
  qu'à une grille où l'état de toute la grille pèse plus que ce socle (non mesuré). Estimation par dalles recalée : 33,2 Mo contre
  21,4 Mo mesurés, **+56 % (prudente)**, contre −18 % avant. *(Avec le facteur appliqué au total, corrigé ensuite : 35,0 Mo contre 21,4 Mo, +64 % sur Marsannay ; 77,2 Mo contre 59,8 Mo, +29 % sur la SER fictive de 700 × 700.)*

## 1. Le problème (L)

Plan `grille-20m.md` §4.4 : C20 à 20 m compte 74,95 M de cellules, dont 28,59 M forestières ; cas de référence de M5
(8 essences, 15 classes de diamètre, ΣA = 32) : **33,6 Go** pour **27,9 Go** utilisables ; temps 91 722 s à 4 fils.
La mémoire de `estimer_ser` (`simulate/src/memoire.rs`) suit le nombre de cellules : par cellule forestière 12 + 4·S·K + 8·ΣA
= **748 octets** ; par cellule 33 octets (couches) ; passager du pas : 16 + 8·candidates par cellule forestière (80),
17 par cellule, plus la FFT.

## 2. Ce qui couple les cellules (L)

- Au **niveau SER** (cohortes, C20), un seul couplage spatial : la pluie de graines, convolution par un noyau tronqué au disque
  de **K cellules** (K ≥ d99 / 20 m ; jusqu'à K = 10 pour 30 m d'échelle, `verifier_portee`). Rien d'autre ne sort de la cellule :
  lumière, croissance, mortalité, recrutement sont locaux.
- Au **niveau massif** (arbres), la concurrence a une portée de 15 m (1 cellule de 20 m, 3 × 3 cellules) et la dispersion
  des cohortes la portée K.

## 3. Tampon contre échange de bordures : chiffres pour C20 (E)

Dalle de 2 048 × 2 048 cellules (multiple de 512, bloc COG), n = 100 pas, K = 10 au pire, 4 dalles en parallèle.

| | Tampon portée × n | Échange de bordures à chaque pas |
|---|---|---|
| Largeur du tampon | K × n = **1 000 cellules** par côté (20 km), plus que la dalle | **K = 10 cellules** par côté |
| Cellules calculées par dalle | (2 048 + 2 000)² = 16,4 M, soit **3,9 fois** le cœur (4,2 M) | (2 048 + 20)² = 4,28 M, soit **1,02 fois** |
| Mémoire par dalle (≈ 430 octets par cellule, voir §5) | ≈ 7,0 Go ; à 4 dalles **28 Go** : ne tient pas | ≈ 1,84 Go ; à 4 dalles **7,4 Go** |
| Temps | 91 722 s × 3,9 ≈ **358 000 s (99 h)** à 4 fils | 91 722 s × 1,02 + E/S ≈ **94 000 s à 97 000 s (26 à 27 h)** |
| Ce qui s'échange | rien (chaque dalle relit l'état initial de ses voisines sur 20 km) | par pas et par côté : champ des graines de la bande de K cellules, 8 octets × candidates (≤ 8) × 2 048 × 10 ≈ 1,3 Mo ; **≈ 5 Mo par dalle et par année** |
| Disque | état initial seul | l'état de toutes les dalles est relu et réécrit à chaque année : 28,59 M × 748 octets ≈ **21 Go par année**, **2,1 To en lecture et 2,1 To en écriture** sur 100 ans, soit 1 à 2 h à 0,5 à 1 Go/s (H) |

**Choix proposé : l'échange de bordures.** Le tampon de portée × n est exclu par les chiffres : 3,9 fois la mémoire et le temps, et
un tampon plus large que la dalle. Le prix de l'échange est le disque (état de toutes les dalles à chaque année) et un ordonnancement
**par année, puis par dalle** : pour l'année t, chaque dalle (1) produit ses graines et écrit les bandes de bord, (2) lit les bandes des
voisines, convolue, recrute, avance et écrit son état de fin d'année. Cet avenant à l'ADR 0006 du dépôt est à écrire avec le code.

## 4. Identités : un compteur global à remplacer (L)

- `pas.rs:1027` : `numero = premier + rang_dans_cellule`, où `premier` est une somme de préfixes sur **toute la grille**
  (`etat::premiers_numeros`, `etat.rs` : `prochain`). Le numéro fixe l'ordre de l'état et **le tirage de mortalité**
  (`pas.rs:722`, `mortalite::meurt(graine, annee, etat.numero[rang], …)`), la **position d'une recrue** (`recrutement::position`).
- Le `tree_id` d'une recrue (`r<cellule>_<année>_<rang>`) dérive **déjà** de la position. Seul le tirage (et l'ordre de l'état)
  dépend du compteur.
- **Remplacement proposé** : l'entité du tirage devient `identité = (cell_id, année de naissance, rang dans la cellule cette
  année)` condensée en un u64 par `mix` (mêmes briques que `alea.rs`) ; l'ordre de l'état et des sorties devient l'ordre
  (cell_id, année de naissance, rang). Les arbres initiaux (`trees_init`) gardent une identité dérivée de (cell_id, rang dans la
  cellule à t0, tri par `tree_id`). `etat.prochain` et `premiers_numeros` disparaissent.
- Changement de résultat : **oui**, les tirages de mortalité des arbres changent. Les cohortes (niveau SER pur) tirent déjà par
  cellule (`NbRecrues` par `cellule`) : inchangées.

## 5. Taille des dalles déduite d'un plafond de mémoire (E)

Mémoire d'une dalle de côté T (cœur) avec bande de K : c = (T + 2K)² cellules, f = part forestière locale (≤ 1) :
`octets ≈ c × (33 + 17 + f × (748 + 80)) + 24 × c` (FFT et tableaux de convolution) ≈ **430 octets par cellule** à f = 0,38
(C20), jusqu'à 900 à f = 1. Paramètre `simulate.tiling.memory_ceiling_gb` (défaut : 70 % de `MemAvailable`) ; T = plus grand
multiple de 512 tel que `workers × octets(T) + part fixe ≤ plafond`, avec `workers` = `threads`. Pour C20 : plafond 12 Go, 4 fils
→ T = 2 048 (7,4 Go) ; **marge : 27,9 − 7,4 − part fixe ≈ 20 Go**. Une dalle sans cellule forestière n'est pas calculée.

## 6. Preuve d'invariance (E)

Petite emprise (jeu fictif 50 × 50 cellules, niveau massif avec cohortes **et** niveau SER) : calcul d'un seul tenant contre catalogue
à **deux découpages** (dalles de 16 et de 24 cellules, ne divisant pas la grille, K = 3, 5 ans).
- **Entiers et catégories** (comptes d'arbres, recrues, identités, états `alive`, flags) : identiques à l'octet près.
- **Réels de la FFT** (champ des graines reçu) : tolérance **relative 1e-11 du maximum** du champ. Justification : l'arrondi de
  la FFT croît en ε·log₂ N avec ε = 1,1e-16 et N ≤ 5 000 (tableau de dalle), soit ≈ 1,4e-15 ; la borne laisse trois ordres de grandeur.
- **Risque nommé** : un tirage `u < λ − ⌊λ⌋` peut basculer si λ bouge de 1e-11 ; le test mesure la plus petite distance
  |u − fraction(λ)| sur le jeu et exige qu'elle dépasse 1e-9 ; sinon la graine d'essai change (jamais la tolérance).
- Le test est dans `cargo test` (suite `simulate/tests/catalogue.rs`), et la clé de reprise est testée (paramètres ou version changés :
  la dalle est recalculée).

## 7. Sorties et reprise (L, E)

Une dalle finie écrit ses `cells/` et `trees/` (cœur seul) dans `sim/tuiles/<année>/<ligne>_<colonne>/`, plus un marqueur `.done` qui
contient la clé de reprise (SHA-256 des paramètres de `config.yml`, de la version du code `Cargo.toml`, de l'empreinte des entrées et
de la taille de dalle). Un index `sim/catalogue.json` assemble les dalles ; `contracts/validate` lit l'assemblage. Le contrat
`sim/` (BRIEF §4) ne change pas pour un lecteur qui passe par l'index.

## 8. Références touchées (à refiger sous un avenant, historique gardé)

| Référence | Raison |
|---|---|
| `simulate/tests/reference/resume_zone_essai.csv` | tirage de mortalité par identité, niveau massif |
| `tests/m5/reference/fft_scalaire_massif.json` | massif avec cohortes : recrues devenues arbres, identités |
| `tests/m5/reference/cohorts_comparaison_directe.json` | idem |
| `tests/m3/reference/nominal.json` (empreintes de sorties) | si ses sorties passent par des arbres numérotés ; à vérifier |
| `tests/m4`, `tests/m6` (comptes d'arbres) | à vérifier ; attendus inchangés pour les effectifs, changés pour les identités |
| `tests/m5/reference/cohorts_avant_ombre_treemig.json`, `cohorts_ombre_en_classes_084b.json` | niveau SER pur : attendues **inchangées** (preuve) |

## 9. Découpage en PR (une par étape, tests d'abord)

1. **7a Identités** : identité par position, ordre de l'état, références refigées (avenant), historique gardé.
2. **7b Catalogue** : découpage, bandes d'échange, ordonnancement par année, clé de reprise, plafond de mémoire, test d'invariance.
3. **7c Mesure** : temps et mémoire sur une zone réelle à l'échelle (Marsannay ou Couchey) et extrapolation C20 dans `bench/results/`.
   Aucune mesure réelle de C20 n'est possible ici (E).

## 10. Questions ouvertes

- Le disque de 2,1 To en lecture/écriture est-il acceptable pour C20 (E, H sur le débit) ? Alternative : garder l'état en mémoire pour
  les dalles actives et n'écrire qu'aux années retenues (11 années) ; plus rapide, plus complexe.
- `trees_init` à t0 : l'identité des arbres initiaux par (cell_id, rang) change l'ordre de leurs sorties ; accepté ?

## Fin de la mission 210 (reprise 16, 11/12/2026)

**Fait** (PR #44 et précédentes #38, #41, #42, #43) : le niveau SER (C20 à 20 m) se calcule par dalles avec `simulate.regeneration.tiling_cells` : dispersion des graines par dalles, état des arbres, h_dom et semis rangés sur disque (deux années au plus), t0 lu par dalles, sorties `cohorts/` et `cells/` par dalle, reprise après la dernière année complète (clé commune : config, version, t0, empreinte des fichiers d'entrée, côté), gardes de lancement (plafond `simulate.tiling.memory_ceiling_gb`, place libre du disque, estimation prudente par dalles), invariance prouvée contre le calcul d'un seul tenant. Le niveau massif (cohortes) passe aussi par dalles, **mais son état reste en mémoire**. **`sim/catalogue.json` par zone** (reprise 16) : index des dalles (index, emprise du cœur en cellules, côté, bande, `done`), clé, version du moteur, années écrites ; écrit au départ ou à la reprise (`complete = false`) et à la fin (`complete = true`) ; contrat `simulate.catalogue` (`contracts/json/catalogue_sim.schema.json`, entrée facultative de `contracts/catalog.yml`, car absent sans `tiling_cells`) ; test et mutation détectée. Mutations de la reprise 15 faites : remise en `cell_id` global (deux mutations) et lecture de `df` par la colonne de capacité (deux mutations) sont toutes détectées.

**Reporté à une mission à part** (décisions de Pascal du 11/12/2026) :
1. **Le catalogue PARTAGÉ par SER** (`data/ser/<SER>/<clé>/`, partage entre zones). Le niveau massif ne lit aucune sortie du niveau SER : rien ne l'impose avant ce partage.
2. **L'état des arbres du niveau massif sur disque**, avec sa reprise, l'estimation de mémoire du massif par dalles et l'indexation des arbres par dalle (chaque fenêtre balaie tous les arbres). C20 tournera d'abord au niveau SER seul.

**Pour lancer C20 au niveau SER** : (a) `config.yml` avec `simulate.level: ser`, `simulate.recruitment: cohorts`, `simulate.regeneration.tiling_cells` (multiple de 512 conseillé, `cote_de_dalle` le calcule d'après le plafond de mémoire) et, de préférence, `simulate.tiling.memory_ceiling_gb` ; (b) les entrées de t0 sous `data/<zone>/` (dont `cohorts_init.parquet`) ; **les paramètres de régénération et les cohortes initiales sont provisoires** : le résultat n'est pas validé écologiquement ; (c) au moins 60 Go de disque libre dans le dossier de sortie (garde `DISQUE_LIBRE_MINIMAL_OCTETS`, et état de deux années) ; (d) **la mesure de C20 reste à faire** (durée, pic de mémoire des années : `SIMULATE_MESURE_PIC_ANNEES`, `bench/m5/mesure_dalles.sh`) ; sur erreur ou coupure, relancer le même calcul le reprend après la dernière année complète (`sim/etat_dalles` conservé) ; (e) clippy et rustfmt n'ont jamais été lancés sur ce code (non installés dans la toolchain).

## Fin de la mission 223 (état du niveau massif sur disque, 11/12/2026)

**Fait** (`simulate/src/massif_disque.rs`) : le niveau massif (`recruitment: cohorts` avec `tiling_cells`) range l'état des arbres,
la H_dom et les semis **sur disque, dalle par dalle** (`sim/etat_dalles/<année>/<ligne>_<colonne>/arbres.bin`, deux années au plus),
comme `etat_dalles` au niveau SER.

1. **Format** : arbres de longueur variable par cellule (décalages par cellule), semis par candidate, marqueur `.done` posé en
   dernier ; relu à l'identique (test), fichier tronqué ou d'une autre clé refusé.
2. **Arbres qui changent de cellule ou de dalle** : aucun processus du modèle ne déplace un arbre ; une recrue naît dans le cœur de
   la fenêtre qui la calcule, donc dans la dalle de sa cellule ; les arbres de la bande appartiennent aux voisines. L'écriture
   refuse (code 1) un arbre hors du cœur de sa dalle, ou des arbres mal rangés (test).
3. **Reprise** : après la dernière année complète (marqueur de chaque dalle = clé unique + année ; `resultat-<année>.json` porte
   comptes et signalements). Clé unique = config, version du moteur, t0, empreinte des fichiers d'entrée, côté. Une autre clé repart de
   t0 et retire l'état et les sorties de la tentative (`trees/`, `cells/`) : rien ne se mêle (tests, dont « pas recalculé » par les dates
   des fichiers).
4. **Indexation par dalle** : une fenêtre ne lit que les fichiers des dalles qu'elle recouvre ; **le fichier de chaque dalle voisine est lu et décodé en entier** (les décalages par cellule évitent seulement de copier les cellules hors de la fenêtre). Plus de balayage de tous les arbres de la grille, mais un coût de lecture par fenêtre proportionnel à la taille des dalles voisines (test : une dalle trop loin peut manquer, une voisine non).
5. **Estimation de mémoire** : `memoire::estimer_massif_annees_par_dalles` (état initial des entrées, couches de toute la grille,
   UNE fenêtre, FFT d'une fenêtre, ×2 de marge ; **les arbres de la fenêtre et de l'état sur disque sont grossis de 20 % par an de la durée du calcul** : le nombre d'arbres croît avec les recrues, environ 20 % par an sur la grille d'essai, au lieu de rester celui de t0 ; facteur plafonné à 100) ; branchée sur `memory_ceiling_gb` (refus avant toute écriture, code 4) et sur la garde
   du disque (état de deux années). **Prudente mais pas recalée sur C20** (voir la mesure ci-dessous).
6. **Preuve** : sorties (arbres, cellules, `run.json`, `flags`) identiques au seul tenant, avec un seuil de |Q| qui compte et avec
   une reprise ; mutations détectées (voir le journal) ; mémoire des années mesurée (`bench/m5/mesure_massif_dalles.sh`).

**Limites connues** (reportées) :
- **t0 reste d'un seul tenant** : les arbres d'entrée sont lus en entier et t0 est calculé sur toute la grille avant d'être rangé par
  dalles ; la garde `memoire_disponible` compte donc encore l'estimation d'un seul tenant. Lire et calculer t0 par dalles (comme au niveau
  SER) est la suite, et la condition pour qu'une grille plus grande que la mémoire passe.
- Les couches de la grille entière (h0, potentialité, gradients…) restent en mémoire (33 à 125 octets par cellule).
- La mesure n'est pas faite sur C20 : à faire. Le maximum de |Q| imposé aux dalles n'est pas détecté par une mutation « maximum local »
  sur la zone d'essai (grille trop petite : le maximum local égale le global) ; l'invariance reste prouvée par le test à seuil 0,2.
- Les sorties du massif par dalles sont rangées dalle par dalle (`part-<dalle>-00000.parquet`), non plus en un fichier par année.

**Mesure, compléments** (grille fictive 200 × 200, 12 arbres/cellule, 2 à 3 ans) : le pic du **processus entier** baisse aussi (604 → 403 Mo) ; la **durée environ double** par dalles (4,2 s contre 7,9 à 9,5 s) : deux passes par année (le maximum de |Q| de la grille, puis le pas) et chaque fenêtre relit ses voisines. **À mesurer sur C20.**

**Sorties** : repartir de t0 retire `trees/`, `cohorts/` et `cells/` aux deux niveaux (un dossier ayant servi à l'autre niveau ne laisse rien).
