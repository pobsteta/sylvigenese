# Kanban de sylvigenese

> Cinq colonnes (fiche n° 8). Chaque carte porte l'Homme (qui), la Mission (quoi, quand,
> combien) et les Moyens (comment, où, avec qui), et renvoie à sa fiche dans
> `pilotage/missions/`. Elle note aussi depuis quel cycle de `/boucle` elle est dans sa
> colonne ; on change ce numéro chaque fois qu'elle change de colonne.
> **Une carte qui ne bouge pas est souvent la mauvaise nouvelle à dire tout de suite.**

**Dernier cycle :** 18 _(augmenté de 1 à la fin de chaque `/boucle`, même quand elle n'a
rien lancé. Une carte est immobile quand dernier cycle − N ≥ 2.)_

_Modèle de carte :_

```
- [NNN-titre](missions/NNN-titre.md) · depuis le cycle N
  - Homme : qui
  - Mission : quoi, quand, combien
  - Moyens : comment, où, avec qui
```

## Bac à sable

- M5b · référence technique `cohorts` et bascule de `config.yml` (Q4), `params/regeneration` du jeu fictif · depuis le cycle 8
- M5b · refus de post pour un massif simulé en `cohorts` (tant que le tarif n'est pas validé sur ces trajectoires) · depuis le cycle 8
- M5b · clé `external.*` pour Niinemets (non recopié) ; mise à jour de BRIEF §7.3 · depuis le cycle 8
- M5b · ombre des semis (décision de Pascal du 27/11/2026, après la passe 5) : forme de TreeMig (lumière relative en classes, seuil par essence), tolérance de Niinemets, klighs hors dépôt en contrôle sur 30 essences ; licence de TreePars à établir (zip EnviDat de 1,6 Go, compatibilité CC-BY-SA et GPL-3) ; questions n° 20 (indice foliaire ou couvert projeté) à poser · depuis le cycle 11
- M5b · mentions Q2 et Q3 : aujourd'hui en signalements de t0 (sim/flags.parquet) ; à porter au rapport de simulation quand il existera · depuis le cycle 8
- M5b · suites des questions n° 12 à 17 (journal du 26/11/2026) : limite de Gaudio dite au rapport de params/regeneration (n° 13) ; obtenir S1 de Lososová pour la dispersion (n° 17) ; contrôle de la dimension critique de Gaudio pour 52 (n° 14) ; clé external.* pour le Data Sheet et la thèse (n° 12) · depuis le cycle 9
- M6b · régénérer bench/results/m6_selftest.csv par un run complet de bench/m6/mesurer.py (scénario fictif 2022 ajouté par 091 ; le run complet exige data/m6_reel, données réelles) · depuis le cycle 17
- M6b · à l'œil de Pascal (091) : densité d'herbe, fondu entre niveaux, feuillage en aplats sur la Quadro, perches peu branchues, résolution, retour en Lambert-93 ; silhouette des semis génériques au rapport 0,25 (sans source, captures data/captures_091/) · depuis le cycle 17
- M5b · coût du noyau mesuré sur la SER fictive (082, bench/results/M5_noyau.md) : K = 20 et 60 ne changent pas le verdict de C20 ; à revoir sur la SER pilote (couronne des blocs = K cellules) · depuis le cycle 12
- Réimporter le tarif réel (facteurs du domaine, mission 076) : chez Pascal ou quand le tarif réel est ici · depuis le cycle 11

- M6b · imposteurs et LOD de densité de la démo (point 5 de 109) : rendu en texture au chargement des .glb ; mention des arbres masqués au bandeau à décider par Pascal · depuis le cycle 24
- M6b · réglage de l'ambiance sur la Quadro (voile du brouillard, surexposition sans exposition automatique, images par seconde aux trois préréglages) · depuis le cycle 24
- M6b · contrôle des couleurs #rrggbb des anciennes clés du bloc viewer (ground, hud, grass, wood) · depuis le cycle 24
- M6b · régénérer les assets des zones de Pascal (data/m6_reel, Couchey) : contrat tree_model_extras 0.2 (groupe exigé) depuis 110 · depuis le cycle 24
- M6b · faire défiler le motif de vent de l'herbe (sgt_wind_movement, immobile dans la démo comme chez nous) · depuis le cycle 24

## Validé


## Planifié

- [111-zone-marsannay](missions/111-zone-marsannay.md) · orchestrateur et Pascal · à la prochaine séance sur son PC
- [110-textures-arbres](missions/110-textures-arbres.md) · `afficheur` · relue et reprise, PR #33 prête pour Pascal
- [109-aspect-vue-massif-forest-demo](missions/109-aspect-vue-massif-forest-demo.md) · `afficheur` · relue et reprise, PR #33 prête pour Pascal

- Critère b de post (V de l'IFN sur la SER pilote, décision de Pascal) : attend les données réelles · depuis le cycle 8
- M6b (sur le PC de Pascal : aspect, images par seconde, rendu Compatibility, chemin « calé » sur le massif réel) · depuis le cycle 10
- M3b (vraisemblance de la dynamique) : attend les données réelles et Pascal


## Terminé

- [109b-zone-commune-tampon](missions/archive/109b-zone-commune-tampon.md) · clos le 2026-12-26 (mission 352) : faite sur les données, code dépassé par les ADR 0011 et 0012
- [110b-couchey-dalles-lidar-manquantes](missions/archive/110b-couchey-dalles-lidar-manquantes.md) · clos le 2026-12-26 (mission 352) : faite sur les données, code dépassé par les ADR 0011 et 0012
- [108-simulate-foret-seule](missions/108-simulate-foret-seule.md) · `dev` · PR #32
- [107-couchey-dynamics-simulate](missions/107-couchey-dynamics-simulate.md) · `dev` · PR #31
- [105-types-vegetation-ifn-etat-des-lieux](missions/105-types-vegetation-ifn-etat-des-lieux.md) · `dev` · PR #30
- [106-emprunt-essence-tarif](missions/106-emprunt-essence-tarif.md) · `dev` · PR #30
- [104-mnh-centres-ign](missions/104-mnh-centres-ign.md) · `dev` · PR #29
- [103-station-hpot-couchey](missions/103-station-hpot-couchey.md) · `dev` · PR #28

- [101-entrees-couchey](missions/101-entrees-couchey.md) · `dev` · PR #27
- [102-ifn-export-reel](missions/102-ifn-export-reel.md) · `dev` · PR #27

- [100](missions/100-mineurs-pr25.md) · depuis le cycle 18
  - Homme : `dev`
  - Mission : mineurs de la PR 25 (report atteint en cohorts, essence à t0, écart dit, Cargo.lock du banc suivi, external.py)
  - Moyens : branche claude/youthful-allen-b094t9

- [099](missions/099-limite-gaudio.md) · depuis le cycle 18
  - Homme : `dev`
  - Mission : signalement limite_survie_semis_gaudio en cohorts, recopié au rapport (question n° 13)
  - Moyens : branche claude/youthful-allen-b094t9

- [098](missions/098-bac-a-sable-m5b.md) · depuis le cycle 18
  - Homme : `dev`
  - Mission : cartes M5b faisables sans données (clés external.*, limite de Gaudio, mentions Q2 et Q3, texte proposé pour BRIEF §7.3)
  - Moyens : branche claude/youthful-allen-b094t9

- [097](missions/097-compte-dh-arbre-run-json.md) · depuis le cycle 18
  - Homme : `dev`
  - Mission : compte dh_arbre_mis_a_zero dans run.json, recoupé par report (ADR 0008)
  - Moyens : branche claude/youthful-allen-b094t9

- [096](missions/096-mineurs-pr24.md) · depuis le cycle 18
  - Homme : `dev`
  - Mission : mineurs de la PR 24 (garde de la FFT par cargo tree, processeur de la CI, banc, CSV d'identité)
  - Moyens : branche claude/youthful-allen-b094t9

- [095](missions/095-rapports-hauteur-simulation.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : rapport_hauteur.html et rapport_simulation.html, promis par la spec et non écrits
  - Moyens : branche claude/youthful-allen-b094t9

- [094](missions/094-fft-chemin-fige.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : FFT au chemin scalaire sur toutes les machines (avenant ADR 0006), test de non-régression, coût mesuré
  - Moyens : branche claude/youthful-allen-b094t9

- [093](missions/093-fft-entre-machines-banc-ser.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : identité de la FFT entre AVX, SSE et scalaire ; banc SER (forêt seule, S × K à N = 2 000)
  - Moyens : PC de Pascal, copie du dépôt

- [092](missions/092-mineurs-cycle-17.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : mineurs des PR 19 et 23 (AZERTY, taille du générique des semis, « sans source » à l'écran, build.rs)
  - Moyens : branche claude/youthful-allen-b094t9

- [091](missions/091-vue-massif-bac-a-sable.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : cartes M6b du bac à sable faisables sans données réelles (semis, essence sans young, banc 2022, clavier)
  - Moyens : PR pobsteta/sylvigenese#23, PC de Pascal (Quadro) ; relue, prête

- [090](missions/090-forme-numero-version.md) · depuis le cycle 17
  - Homme : `dev`
  - Mission : numéro des manifestes sans zéro en tête du mois (Cargo, semver), mineurs de 088 et 089, proposition de protection de branche
  - Moyens : PR pobsteta/sylvigenese#23 ; relue, prête

- [089](missions/089-controle-version-pr.md) · depuis le cycle 16
  - Homme : `dev`
  - Mission : refuser avant la fusion une PR du produit dont les manifestes ne portent pas la prochaine release ; package.json alignés
  - Moyens : PR pobsteta/sylvigenese#22 ; relue, prête

- [088](missions/088-mesure-fps-carte-graphique.md) · depuis le cycle 16
  - Homme : `dev`
  - Mission : images par seconde de la vue web mesurées par script sur la carte graphique (critère b de M4)
  - Moyens : PR pobsteta/sylvigenese#20, PC de Pascal (Quadro K5100M) ; fusionnée (2befa74)

- [087](missions/087-version-release.md) · depuis le cycle 15
  - Homme : `dev`
  - Mission : numéro de la release dans run.json et dans les manifestes, garde de release
  - Moyens : PR pobsteta/sylvigenese#19

- [086](missions/086-mineurs-cycle-13.md) · depuis le cycle 14
  - Homme : `dev`
  - Mission : mineurs du cycle 13 (signalement ombre_semis_provisoire, essences hors plage, garde et contrôles robustes)
  - Moyens : PR pobsteta/sylvigenese#18

- [083](missions/083-correspondance-niinemets-klighs.md) à [085](missions/085-troncs-bandeau-nord.md) (avec 084a, 084b, 084c) · depuis le cycle 13
  - Homme : `analyste`, `acquereur`, `dev` ×2, `afficheur`, relus par `relecteur` (2 relectures)
  - Mission : ombre des semis comparée au seuil (forme de TreeMig, tolérance de Niinemets), troncs bruns, bandeau, nord, surfaces écorce et feuillage au contrat ; captures de la vue rendues sans carte graphique
  - Moyens : PR pobsteta/sylvigenese#15, #16, #17

- [081](missions/081-mineurs-cycle-11.md) et [082](missions/082-cout-du-noyau.md) · depuis le cycle 12
  - Homme : `dev`, `analyste`, relus par `relecteur`
  - Mission : mineurs du cycle 11 ; coût du noyau à K = 3, 20 et 60 (verdict de C20 inchangé, condition du rectangle resserrée)
  - Moyens : PR pobsteta/sylvigenese#14

- [076](missions/076-reprises-mineures-post.md) à [080](missions/080-noyau-couvre-d99.md) · depuis le cycle 11
  - Homme : `dev` ×2, `afficheur`, `acquereur`, relus par `relecteur`
  - Mission : reprises de post, refus des cohortes par post, constantes d'affichage de la vue, noyau couvrant le d99, licence de TreePars (non établie)
  - Moyens : PR pobsteta/sylvigenese#13

- [067](missions/067-referentiel-generateur-godot.md) à [075](missions/075-reprises-relecture-m6a.md) · depuis le cycle 10
  - Homme : `acquereur`, `dev`, `testeur`, `afficheur`, `analyste`, `archiviste`, relus par `relecteur` (2 relectures), critiqué par `contradicteur`
  - Mission : M6a validé le 2026-11-27 (décision de Pascal) : arbres du générateur de tarif-nemeton en .glb à trois niveaux dans iTowns et dans la vue massif Godot 4.6.3, testés sans GPU en CI (import, GUT, export Linux, autotest, glTF-Validator) et rejoués hors dépôt sur 19 vrais exemplaires (tous non calés)
  - Moyens : PR pobsteta/sylvigenese#12, PR pobsteta/tarif-nemeton#7 (à fusionner par Pascal)

- [059](missions/059-referentiel-regeneration.md) à [066](missions/066-reprises-relecture-m5a.md) · depuis le cycle 9
  - Homme : `acquereur`, `dev`, `testeur`, `analyste`, relus par `relecteur` (2 relectures)
  - Mission : M5a rempli le 2026-11-26 au sens de Q5 (mesure à N = 1 000, 2 000 et 4 000, extrapolation à C20 : oui pour le temps, oui sous conditions pour la mémoire) ; semis par cohortes aux deux niveaux, dispersion par FFT, niveau SER (ADR 0006 acceptée), stress_mortality en paramètre sourcé
  - Moyens : PR pobsteta/sylvigenese#11

- [050](missions/050-constantes-tarif-nemeton.md) à [058](missions/058-quantiles-ifn.md) · depuis le cycle 8
  - Homme : `acquereur` ×2, `dev` ×6, `testeur` ×2, `afficheur`, relus par `relecteur` (2 relectures)
  - Mission : post calcule volume aérien total, biomasse et carbone aérien (tarif NEMETON v5, tarif-nemeton 4ee122c), fiche v3 dans la vue, V de l'IFN gardé, quantiles IFN 2021-2025 de G et des tiges/ha ; 176 tests post
  - Moyens : PR pobsteta/sylvigenese#10, PR pobsteta/tarif-nemeton#3 (fusionnée par Pascal)

- [042](missions/042-mode-station-25m.md) à [049](missions/049-reprises-relecture-m4a.md) · depuis le cycle 7
  - Homme : `dev` ×6, `testeur`, `afficheur`, relus par `relecteur` (2 relectures)
  - Mission : suite de M4a remplie le 2026-11-25 sur le jeu fictif (vue iTowns dans le temps, 100 000 instances comptées par l'API, images par seconde relevées) ; type de station à 25 m sans GDAL ; CI découpée en 10 jobs, 10 min au lieu de 33 à 44
  - Moyens : PR pobsteta/sylvigenese#9

- [033](missions/033-contrats-m3.md) à [041](missions/041-reprises-relecture-m3a.md) · depuis le cycle 6
  - Homme : `dev` ×6, `testeur`, relus par `relecteur` (2 allers-retours)
  - Mission : jalon M3a rempli le 2026-11-25 sur le jeu fictif, sur son critère technique (CI verte à 62a5056 ; tests/m3 178/178) ; trajectoire « technique, non validée écologiquement » (décision de Pascal)
  - Moyens : PR pobsteta/sylvigenese#8

- [031](missions/031-dynamics-reponses-pascal.md), [032](missions/032-identifiants-en-anglais.md) · depuis le cycle 6
  - Homme : `dev` ×2, `testeur` · Mission : réponses de Pascal dans dynamics ; identifiants en anglais · Moyens : PR pobsteta/sylvigenese#7 et reprises dans #8

- [028](missions/028-assets-etat-initial.md), [029](missions/029-viewer-web-etat-initial.md), [030](missions/030-tests-m4-etat-initial.md) · depuis le cycle 5
  - Homme : `dev`, `afficheur`, `testeur`, relus par `relecteur` · Mission : vue iTowns de l'état initial, fusionnée le 2026-11-25 · Moyens : PR pobsteta/sylvigenese#6

- [022](missions/022-referentiel-ifn-dynamique.md) à [027](missions/027-dettes-m1a.md) · depuis le cycle 4
  - Homme : `acquereur`, `dev` ×4, `testeur`, relus par `relecteur`
  - Mission : jalon M2a rempli le 2026-11-25 sur le jeu fictif (CI verte à 37fde55 ; tests/m2 93/93)
  - Moyens : PR pobsteta/sylvigenese#5

- [017-prepare-grille](missions/017-prepare-grille.md), [018-prepare-arbres](missions/018-prepare-arbres.md), [019-prepare-ifn](missions/019-prepare-ifn.md), [020-biomes](missions/020-biomes.md), [021-tests-m1](missions/021-tests-m1.md) · depuis le cycle 2
  - Homme : `dev` ×4, `testeur`, relues deux fois par `relecteur`, 3 allers-retours
  - Mission : jalon M1a rempli le 2026-11-24 sur le jeu fictif (test-command vert : pytest 446 + 142, Rust 29 + 7, testthat, 0 sauté, 38 fichiers conformes ; 9 min 48 s) ; fusion soumise à Pascal
  - Moyens : PR pobsteta/sylvigenese#4

- [009-contrats](missions/009-contrats.md), [010-tests-contrats](missions/010-tests-contrats.md), [011-table-essences](missions/011-table-essences.md), [012-squelette](missions/012-squelette.md), [013-jeu-fictif](missions/013-jeu-fictif.md), [014-ci](missions/014-ci.md), [015-lecteur-geotiff-rust](missions/015-lecteur-geotiff-rust.md), [016-referentiels-m0](missions/016-referentiels-m0.md) · depuis le cycle 1
  - Homme : `dev` ×5, `testeur`, `acquereur` ×2, relues par `relecteur`
  - Mission : jalon M0a rempli le 2026-11-24 (CI verte à f1246ca, test-command vert, 410 tests pytest)
  - Moyens : PR pobsteta/sylvigenese#3

- [008-contrats-entrees](missions/008-contrats-entrees.md) · depuis le cycle 0
  - Homme : `acquereur` (sonnet)
  - Mission : rendue le 2026-11-24 : docs/referentiels/entrees-externes.{md,csv} ; 13 questions, tranchées par délégation sauf la licence de tarif-nemeton
  - Moyens : clones en lecture seule

- [007-etude-godot-forest-demo](missions/007-etude-godot-forest-demo.md) · depuis le cycle 0
  - Homme : `acquereur` (sonnet)
  - Mission : rendue le 2026-11-24 : docs/referentiels/godot-forest-demo.{md,-licences.csv} ; fil du forum et page FSF non lus (réseau)
  - Moyens : clone en lecture seule

- [002-banc-python](missions/002-banc-python.md), [003-banc-r](missions/003-banc-r.md), [004-banc-rust](missions/004-banc-rust.md) · depuis le cycle 0
  - Homme : `dev` (sonnet) ×3, relecture croisée `relecteur`
  - Mission : rendues et reprises le 2026-11-24 (AM1 à AM4)
  - Moyens : bench/{python,r,rust}/
- [005-banc-mesures](missions/005-banc-mesures.md) · depuis le cycle 0
  - Homme : `analyste` (sonnet)
  - Mission : rendue le 2026-11-24, préliminaire (conteneur 4 cœurs, 16 Go) : bench/results/RESULTATS.md ; script portable pour le PC de Pascal
  - Moyens : bench/results/run_bench.sh

- [006-surfaces-ser](missions/006-surfaces-ser.md) · depuis le cycle 0
  - Homme : `acquereur` (sonnet), extraction xlsx par l'orchestrateur
  - Mission : rendue le 2026-11-24 : docs/referentiels/surfaces-ser.{md,csv} ; plus grande SER C20 (29 980 km²)
  - Moyens : tableaux IGN ts_2021-2025_ser.zip

- [001-moteurs-existants](missions/001-moteurs-existants.md) · depuis le cycle 0
  - Homme : `acquereur` (sonnet)
  - Mission : rendue le 2026-11-24 : docs/referentiels/moteurs-existants.{md,csv} ; points non vérifiés (hôtes bloqués)
  - Moyens : recherche web sourcée

## Abandonné

_Avec la raison, en une ligne._

## Livraisons

_Une ligne par cycle, ajoutée sous la précédente à la fin de chaque `/boucle`, et une
par `/bilan` : la livraison que Pascal a retenue, pour qui, et ce qu'elle apporte de plus
que la précédente du même rythme. On lance petit (fiche n° 12) : la plus petite version
qui rend déjà un service réel, un MVP, essayée tout de suite sur le terrain. Un cycle sans livraison neuve livre sa mauvaise
nouvelle, car
« une mauvaise nouvelle est une livraison sur laquelle on apprend » (Pascal) : on
l'inscrit avec ce qu'elle nous apprend._

```
- cycle N · livraison · pour qui · ce qu'elle apporte de plus que la précédente
- cycle N · mauvaise nouvelle : … · pour qui · ce qu'elle nous apprend
- bilan du AAAA-MM-JJ · livraison · pour qui · ce qu'elle apporte de plus que la précédente
- bilan du AAAA-MM-JJ · mauvaise nouvelle : … · pour qui · ce qu'elle nous apprend
```

- cycle 1 · livraison : jalon M0 (contrats et validateur, squelette des modules, jeu d'essai fictif, lecteur GeoTIFF Rust, CI) · pour Pascal · `make validate ZONE=<zone>` dit tout de suite si ses propres sorties nemeton, sylvostation et typopeuplement entrent dans la chaîne, ce que rien ne permettait avant
- cycle 6 · livraison : jalon M3a (moteur simulate en Rust : 100 ans sur le massif fictif, identité au bit près de 1 à 7 fils, contrôles et codes de sortie, non-régression sur entrées figées) · pour Pascal · la chaîne va désormais jusqu'à un futur simulé ; mauvaise nouvelle apprise en même temps : la trajectoire fictive n'est pas une forêt (G 91 → 353 m²/ha), et GDAL change ses résultats selon sa version (mission 042)
- cycle 7 · livraison : suite de M4a, la vue iTowns fait défiler les années simulées (curseur, fiche d'évolution avec la hauteur dominante face au plafond, carte de surface terrière à échelle fixe) · pour Pascal · on voit pour la première fois le futur simulé, cellule par cellule ; mauvaise nouvelle : sans carte graphique, la dernière année (402 437 arbres) ne se relève pas, le rendu réel se jugera sur le portable de Pascal (M4 b)
- cycle 8 · livraison : post calcule le volume aérien total et le carbone aérien de chaque cellule et de chaque année avec le tarif NEMETON v5, et la vue les montre, « volume partiel » compris · pour Pascal · le futur simulé se lit en m³ et en tC, sans extrapolation ; mauvaise nouvelle : avec le tarif réel, 78 % de la surface terrière du jeu fictif est hors domaine à t0, et les quantiles IFN confirment que le jeu fictif est trop dense (91 m²/ha contre une médiane de 23,6)
- cycle 9 · livraison : M5a, les semis s'installent et recolonisent les trouées par cohortes (mode cohorts, aux deux niveaux), et la SER entière se simule en espérance ; mesure et extrapolation à C20 · pour Pascal · on sait que la SER C20 tient en temps sur son PC (marge 3 à 7) et en mémoire sous quatre conditions ; mauvaise nouvelle : ces quatre conditions (essences, classes de semis, emprise, forêt seule) sont inconnues du dépôt, et le disque demande 178 à 466 Go
- cycle 10 · livraison : M6a, les arbres du générateur de tarif-nemeton entrent dans les deux vues, et la vue massif Godot s'ouvre depuis la fiche web avec herbe et semis autour de la caméra · pour Pascal · on peut regarder le futur simulé de l'intérieur, arbre par arbre, chaque stade avec son modèle ; mauvaise nouvelle : les 19 vrais exemplaires sont tous « non calés » (dimensions du jeu fictif hors plage de calage), et ni l'aspect ni la fluidité ne sont prouvés sans le PC de Pascal
- cycle 11 · livraison : reprises techniques avant M6b et M5b (simulate refuse un noyau trop court pour la dispersion d'une essence, post refuse les cohortes, la vue lit toutes ses constantes dans config.yml) · pour Pascal · moins de cas silencieux ; mauvaise nouvelle : sur données réelles, les essences à longue portée demanderont K = 20 à 60 cellules, coût non mesuré, et TreeMig ne couvre que 30 essences sur 195
- cycle 12 · livraison : coût du noyau de dispersion mesuré (bench/results/M5_noyau.md) · pour Pascal · on sait qu'un noyau large (K = 20 à 60) ne change pas le verdict de C20 sur son PC ; mauvaise nouvelle : l'emprise deux fois plus grande que la SER passe juste au-dessus de 27,9 Go dès K = 20
- cycle 13 · livraison : ombre des semis à la forme de TreeMig (seuil par essence comparé à la lumière de la cellule) et vue massif lisible (troncs bruns, bandeau, nord), avec les premières captures · pour Pascal · il voit la vue pour la première fois, et la mortalité des semis sous couvert dense a une forme publiée ; mauvaise nouvelle : seuil tiré d'une régression à ±1,1 classe, extinction et lumière unique provisoires, feuillage haché à juger sur son PC
- cycle 14 · livraison : le rapport de simulation nomme les essences dont la tolérance à l'ombre sort de la plage testée · pour Pascal · il sait quelles essences ont un seuil de lumière extrapolé ; mauvaise nouvelle : aucune, cycle de mineurs
