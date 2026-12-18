# viewer-massif : la vue massif (Godot 4.6)

Consultation immersive d'un bloc de massif (BRIEF §10, M6a). Elle lit `massif/index.json` et `massif/<année>/<bloc>.json`
(contrat `assets.massif_block`, version 2) et les `.glb` de `assets/trees/` de la zone, **par fichiers** : elle ne lit ni
`sim/` ni Parquet.

## Lancer

    godot --path viewer-massif -- --zone data/<zone> --x <X> --y <Y> --year <A>

`X` et `Y` en EPSG:2154 (mètres). Repli si Vulkan manque : ajouter `--rendering-method gl_compatibility` avant `--` (la
preuve visuelle du repli est M6b). Commandes : souris (clic pour la capturer, Échap pour la rendre), Maj pour aller vite, flèches pour tourner la tête
sans souris (vitesse `viewer.camera.key_turn_rad_s`). Le clavier est lu par **position physique** de la touche
(`Input.is_physical_key_pressed`, positions d'un clavier QWERTY) et non par le caractère inscrit : les touches changent donc
de lettre selon la disposition, pas de place.

| Action | Clavier QWERTY | Clavier AZERTY |
|---|---|---|
| Avancer | W | Z |
| Reculer | S | S |
| Gauche | A | Q |
| Droite | D | D |
| Monter | E | E |
| Descendre | Q | **A** |

Sur AZERTY, « Q » va donc à gauche et c'est « A » qui descend (la touche à la place du Q des QWERTY).

`--quality <haut|moyen|bas>` (mission 109) choisit le préréglage de rendu ; sans lui, c'est `viewer.render.quality` de
`config.yml`. Un nom inconnu arrête la vue (code 2 s'il vient de la commande, 3 s'il vient de `config.yml`). En Compatibility, la
vue prend « bas » et dit à l'écran ce qu'elle ne sait pas rendre.

`--selftest` (même commande) : charge la zone et pose l'ambiance du préréglage, sans rendu, écrit une ligne `SELFTEST {json}`
et sort à 0. Sortie non nulle avec la cause en français : 2 arguments, 3 `config.yml` (clé manquante, nombre illisible ou hors
des bornes du schéma), 4 zone, année ou point (années disponibles, emprise), 5 modèles ou blocs.

`config.yml` (bloc `viewer`, constantes d'affichage provisoires « illustration, non mesurée ») est cherché dans la zone, à
deux niveaux au-dessus de la zone (`data/<zone>/../../`), dans le dossier courant, à côté de `viewer-massif/`, à côté de
l'exécutable. Sans lui la vue s'arrête : aucune valeur de repli. Toutes les constantes d'affichage y sont (rayon des blocs
voisins, caméra, sol, soleil, textes, herbe, case de 25 m) ; aucune n'est écrite dans les scripts, et
`contracts/tests/test_m6b_affichage.py` échoue si un littéral de ce genre revient (mission 077).

## Dessiner les vrais arbres du générateur sur une zone (mission 279)

Sans exemplaires, `assets` dessine tous les arbres par un modèle générique (cône ou ellipsoïde). Pour la vue avec les vrais
arbres du générateur de tarif-nemeton (tronc, branches, houppier en cartes, trois niveaux de détail) sur une zone :

1. Déclarer le dossier des exemplaires `<essence>_<stade>.parquet` dans la **configuration de la zone**
   (`data/<zone>/config.yml`, hors dépôt), pas dans le `config.yml` du dépôt, qui ne porte aucun chemin propre à la machine :

        assets:
          year_step: 1
          models:
            provisoire: true
            exemplars_dir: /chemin/vers/exemplaires      # contrat assets.exemplars
            triangle_budgets: {lod0: 20000, lod1: 2000, lod2: 200}
            screencoverage: [0.30, 0.05, 0.005]   # obligatoire : trois nombres de ]0 ; 1] strictement décroissants

2. `make assets CONFIG=data/<zone>/config.yml` (la zone doit être à 20 m, ADR 0009, et avoir `sim/`).
3. `godot --path viewer-massif -- --zone $PWD/data/<zone> --x X --y Y --year A` (la première fois dans un worktree, lancer
   `godot --headless --path viewer-massif --import`). **Attention : la vue lit d'abord le `config.yml` de la ZONE s'il existe**
   (`data/<zone>/config.yml`, `viewer_config.gd`), et seulement ensuite celui du dépôt (voir plus haut, « config.yml (bloc `viewer`) »).
   Si la zone a son `config.yml`, c'est son bloc `viewer` qui règle l'image : il faut donc y avoir le bloc `viewer` complet
   (une clé absente arrête la vue, code 3), pas seulement le bloc `assets`.

`assets` écrit le nombre d'arbres dessinés par un modèle générique (« essence ou stade sans exemplaire », Q3) et `massif/index.json`
(`models`, `notes`) dit lesquels : une essence sans exemplaire du générateur (ex. pin noir, 54) ou un stade absent (ex. épicéa
mature) reste en générique, jamais emprunté à une voisine. Le mode « alias » de `index.json` n'est pas un emprunt : la
correspondance est déclarée par `tarif_nemeton_code` dans `contracts/species.csv` (ex. 02 et 03 → `Quercus_spec`, donc le chêne
sessile 03 est dessiné par le modèle 02). Un exemplaire manquant se fabrique avec
`tarif-nemeton/code/synth_export_exemplaires.py` à partir des D et H médians de la simulation ; `tools/rejouer_exemplaires_reels`
vérifie qu'un dossier d'exemplaires construit des `.glb` conformes et identiques d'une écriture à l'autre.

## Ce qu'on voit

- Repère : x est, y haut, z = -nord (le nord est devant). Terrain : MNT de la grille de simulation (20 m), lisse (pas le LiDAR).
- Arbres : un `MultiMeshInstance3D` par bloc, case de 25 m, modèle et niveau de détail (`visibility_range`). Niveaux lus
  dans `MSFT_lod` et `extras.MSFT_screencoverage` du `.glb` (Godot ne lit pas `MSFT_lod`).
- Herbe et semis autour de la caméra, recentrés au-delà de `viewer.grass.recenter_distance_m`, calculés dans un fil ; densité
  tirée du couvert de la cellule et des semis du bloc ; plafond d'instances dit à l'écran quand il tronque.
- Semis dessinés par un modèle générique : le bloc ne donne aucune largeur de houppier pour un semis ; le générique (1 m de haut,
  1 m de rayon) est mis à l'échelle (r, h, r) avec r = h x `viewer.seedlings.generic_radius_over_height` (0,25 : valeur
  d'illustration **sans source**, provisoire) et l'écran le dit (« semis génériques : largeur non connue, rayon = 0,25 x la
  hauteur (illustration, non mesurée, sans source) »). Un semis du générateur garde sa forme (échelle uniforme h / hauteur du modèle). Une essence à semis sans modèle
  `young` n'est pas dessinée : l'index (`notes`) et l'écran le disent.
- Bandeau : provisoire, semis non simulés, modèles génériques, stade de l'arbre, sol à la maille du bloc (`ground.resolution_m`).
- Ambiance (mission 109, reprise de godot-forest-demo, CC BY 4.0 : `CREDITS.md`) : soleil à ombres portées (deux découpes,
  orientation de `viewer.sun`), rendu des couleurs AgX et table de couleurs `lut3.png`, ombrage de contact (SSAO), lumière
  indirecte (SSIL, SDFGI), halo (glow), brouillard de profondeur et volumétrique, exposition automatique, ciel nuageux en
  couches sur le panorama « Autumn Field (Pure Sky) » de Poly Haven, rayons de soleil. Trois préréglages (`viewer.render.presets`) :
  `haut` (la démo, avec SDFGI : coupé en mission 277 car l'image sortait presque noire, rétabli en mission 278 après le rapprochement de la lumière sur celle de la démo ; la cause n'était pas le GPU), `moyen` (sans SDFGI ni SSIL), `bas` (ni SDFGI, ni SSIL, ni SSAO, ni brouillard volumétrique, ni exposition
  automatique, ni rayons, herbe sans écartement). La ligne « Rendu : préréglage … » du bas de l'écran dit celui qui est appliqué.
- Vent : les arbres (bois et feuillage, même mouvement) bougent par le shader `tree_wind` de la démo ; réglages `viewer.wind`.
- Écorce et feuillage (mission 110, retour sur Q2) : textures CC0 d'ambientCG, communes à une famille (feuillus, résineux) et non
  propres à l'essence, choisies par `extras.groupe` du .glb (contrat assets.tree_model 0.2 ; un modèle sans groupe est refusé).
  Réglages `viewer.wood` (l'écorce : texture seule, décision de Pascal du 06/12/2026) et `viewer.foliage` (la couleur de l'essence
  teinte la texture, `tint_share`). L'écorce est projetée en triplanaire. La forme du feuillage se lit dans le contrat
  assets.tree_model, jamais dans la géométrie seule : un modèle du générateur (`extras.feuillage.type` « cartes_couleur_unie »)
  a des cartes aux niveaux 0 et 1, qui reçoivent des UV tirées de leur géométrie (un niveau qui n'en est pas fait est refusé,
  message nommé), et au niveau 2 une croix de plans verticaux, texturée dans chaque plan (ses normales (0, 1, 0) étireraient
  une projection triplanaire en bandes) ; un modèle générique a un houppier plein, texturé en triplanaire. Houppier plein et
  croix : texture ou couleur unie selon `viewer.foliage.full_crown` (« texture » : choix de l'orchestrateur par délégation de
  Pascal, 06/12/2026) ; leurs vides prennent la couleur de l'essence. Le bandeau le dit. Crédits : `CREDITS.md`. L'herbe ondule (motif `wind_pattern.png`) et s'écarte autour de la caméra
  (`scripts/grass_interaction.gd`, préréglages haut et moyen). Rien de cela ne change les comptes d'arbres, d'herbe ou de semis.

## Tests

    godot --headless --path viewer-massif --import
    godot --headless --path viewer-massif -s addons/gut/gut_cmdln.gd -gdir=res://tests -gexit

Licences et provenances : `CREDITS.md`.
