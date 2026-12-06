# Crédits et licences de viewer-massif

Projet sous licence GPL-3 (voir le dépôt). Ce qui suit est repris d'ailleurs, avec son avis : depuis la mission 109
(décision de Pascal du 06/12/2026, « Tu peux copier le code de la démo »), du code et des ressources de godot-forest-demo
(section suivante), en plus du shader d'herbe, de la texture d'herbe, de GUT et de ses polices ; depuis la mission 110
(décision de Pascal du 06/12/2026, retour sur Q2), quatre textures ambientCG d'écorce et de feuillage (section « Textures
d'arbres »). Rien d'autre n'est copié.

## godot-forest-demo (CC BY 4.0) : ambiance, vent, herbe interactive (mission 109)

- **Œuvre :** « Godot Procedural Forest Demo », de **GamesNotDeveloped**, https://github.com/GamesNotDeveloped/godot-forest-demo,
  commit **`623212f`**, licence du dépôt **CC BY 4.0** (https://creativecommons.org/licenses/by/4.0/ ; `LICENSE` et README :
  « This work is licensed under CC BY 4.0 »). Compatibilité avec la GPL-3 : `docs/referentiels/godot-forest-demo.md` §3.
  Clone en lecture seule hors dépôt, rien exécuté de la démo.
- **Ce que la démo n'est plus :** ce fichier disait « rien d'autre n'est copié » de la démo que le shader d'herbe et sa
  texture ; ce n'est plus vrai depuis la mission 109 : la liste complète suit.
- **Fichiers copiés** (en tête de chaque fichier : auteur, titre, lien, licence, commit, et « modifié » s'il l'est) :

| Fichier de la vue | Origine dans la démo | Licence | Modifié pour sylvigenese |
|---|---|---|---|
| `shaders/layered_cloud_sky.gdshader` | `scenery/shaders/layered_cloud_sky.gdshader` | CC BY 4.0 (dépôt) | oui : `TIME` passé en argument à `sample_cloud_layer` (Compatibility ne le connaît pas hors de `sky()`), calcul inchangé |
| `shaders/tree_wind.gdshader` | `materials/tree_wind.gdshader` | CC BY 4.0 | oui (mission 110) : projection triplanaire en coordonnées du monde (écorce, et feuillage qui n'est pas en cartes) avec normales mêlées par la méthode « whiteout » ; part de la couleur de l'essence (`tint_share`) ; remplissage des vides de la texture par la couleur de l'essence (`fill_transparent`, houppiers pleins). Le vent est inchangé. Liste en tête du fichier. (Mission 109 : non modifié, `use_albedo_texture = false`.) |
| `shaders/grass_motion1.gdshader`, `grass_motion2`, `grass_normal`, `grass_blur1`, `grass_blur2` | `grass/shaders/motion1`, `motion2`, `normal`, `blur1`, `blur2` | MIT, IcterusGames (avis et texte MIT gardés) | non (renommés avec le préfixe `grass_`) |
| `scripts/sun_shafts_compositor_effect.gd` | `scenery/SunShaftsCompositorEffect.gd` | CC BY 4.0 (dépôt) | oui : ni `@tool` ni `class_name` ; aucune valeur par défaut (tout vient de `config.yml`, par `configure`, ajoutée) ; bornes silencieuses (`clampf`, `maxf`) retirées au profit d'un refus nommé (`viewer_config.gd`, bornes du schéma) ; position du soleil posée par `set_sun` (ajoutée), qui démarre à `Vector2.ZERO` et non à (0,5 ; 0,5) ; calque de mise au point retiré ; échec de compilation gardé dans `init_error` et dit au bandeau ; shader GLSL inchangé (`SAMPLE_COUNT = 40` compris) ; liste complète en tête du fichier |
| `scripts/sun_shafts_controller.gd` | `scenery/SunShaftsController.gd` | CC BY 4.0 (dépôt) | oui : ni `@tool` ni `class_name` ; `configure(world_environment, light, distance_m, shafts)` au lieu des chemins de nœuds exportés ; distance sans valeur par défaut ; effet installé une fois dans `configure` (appels à `_ensure_effect_installed()` retirés de `_enter_tree`, `_ready` et `_update_effect`, sans changement de rendu : rien d'autre ne touche au compositeur) ; `_refresh_effect`, `_get_active_camera` et `_get_active_viewport_size` (éditeur) supprimées ; liste complète en tête du fichier |
| `textures/lut3.png` (+ `.import` : texture 3D, 33 tranches) | `lut/lut3.png` | CC BY 4.0 (README : « Created with Krita by GamesNotDeveloped ») | non (sha256 `ade4c9750563fe1875fb1a70cb7b19cd591c9e178f59219f081666583e134bdd`) |
| `textures/wind_pattern.png` | `grass/wind_pattern.png` | CC BY 4.0 (dépôt) ; origine propre non dite (voir plus bas) | non (sha256 `ec9e8ff17938c2a565846e9b667fc58336f944c677cbab816194af690fd1971a`) |
| `textures/autumn_field_puresky_1k.exr` | `textures/autumn_field_puresky_2k.exr` | CC0 (Poly Haven, voir plus bas) | oui : réduit de 2048 x 1024 à 1024 x 512 (Lanczos, demi-flottants), 1,0 Mo au lieu de 22,5 Mo (sha256 `701ef1ac4e88cc176fea45f77fd4dab7910a95ad44336bcbc2f07df30fbbba6a`) |

- Les images ne peuvent pas porter d'en-tête : leur attribution est ce tableau.
- **Valeurs reprises sans copier de fichier** (recopiées dans `config.yml`, blocs `viewer.render`, `viewer.wind` et
  `viewer.grass`, et appliquées par `scripts/render_settings.gd` ; aucune ressource `.tres` de la démo n'est reprise) :
  `materials/environment.tres` (AgX, SSAO, SSIL, SDFGI, glow, brouillard de profondeur et volumétrique, saturation, LUT),
  l'exposition automatique et le `DirectionalLight3D` de `levels/test_biomes.tscn` (couleur, énergie, angle, ombres en
  `directional_shadow_mode = 1`, soit deux découpes, distance 200 m), les rayons de soleil du même fichier,
  `scenery/materials/M_layered_cloud_sky.tres`, `cloud_noise_a.tres` et `cloud_noise_b.tres`, les matériaux du bouleau
  (`objects/birch-tree-1/textures/Material.002.tres` et `Leaves.tres` : aspect et vent ; le modèle n'est pas repris),
  `grass/grass.tres` (matériau de l'herbe, **en partie** : voir le point suivant), les globales `gnd_wind_*` et `sgt_wind_direction`,
  `sgt_wind_strength`, `sgt_wind_turbulence` de `project.godot` (dans `viewer.wind` et `viewer.grass.wind` ; `project.godot` de
  la vue les déclare à zéro et la vue les pose au démarrage). Les couleurs sont arrondies à 8 bits.
- **Valeurs réglées après coup (mission 110, réglage de la lumière demandé par Pascal) :** la démo est une petite scène ;
  sur un massif, l'écorce et le feuillage texturés sortaient délavés. Changés dans `config.yml`, chaque fois avec la valeur
  de la démo en commentaire : `ambient_energy` (2,35 → 1,2), `tonemap_exposure` (1,32 → 1,5), `fog_density` (0,0885 → 0,5),
  `fog_depth_curve` (0,33 → 1,0), `fog_depth_end_m` (570,3 → 1000), `volumetric_fog_density` (0,015 → 0,005),
  `auto_exposure.scale` (0,33 → 0,25). `compatibility_tonemap_exposure` (0,85) n'existe pas dans la démo.
- **`grass/grass.tres` : reprise partielle.** Repris : `light_mode`, `alpha_scissor_threshold`, `backlight`, `scale_var`,
  `grass_strength`, `interactive_level_xz`, `interactive_level_y` (bloc `viewer.grass`). Non repris :
  - `optimization_by_distance = true` (avec `optimization_level` 7, `optimization_dist_min` 10, `optimization_dist_max` 50) :
    le shader éclaircit alors l'herbe avec la distance ; la densité des brins doit suivre le couvert de la cellule (fiche de
    la mission 109), elle ne doit pas baisser selon la place de la caméra. La vue laisse le défaut du shader (`false`) ;
  - `albedo = Color(0.754, 0.754, 0.754)`, gris qui teinte la texture d'herbe : la vue garde `viewer.grass.color`
    (`#5b7f3a`, mission 072). Les deux ne s'ajoutent pas : prendre l'albedo de la démo changerait la couleur de l'herbe à
    l'écran, question laissée à Pascal ;
  - `scale_h` et `grass_size_y` (1,0 dans la démo) : la vue les tire de `viewer.grass.blade_height_m` (mission 072) ;
  - déjà en place avant la mission 109 : `texture_albedo` (`grassbushcc008.png`, copié à la mission 072) et `texture_frames` ;
    `normal_scale`, `metallic`, `roughness`, `specular`, `scale_w` : valeurs égales aux défauts du shader, non posées.
- **`motion_frame` et `normal_frame`** (cadres des passes `grass_motion1` et `grass_blur2`) : la démo a `grass/motion_frame.png`
  et `grass/normal_frame.png` (512 x 512, bord d'une pixel opaque, (255, 255, 0) et (128, 128, 0), intérieur transparent)
  mais ne les branche nulle part. La vue ne les copie pas : `scripts/grass_interaction.gd` fabrique des cadres de même forme
  à la taille de la chaîne (`viewer.grass.interaction_texture_px`) et les pose explicitement ; sans eux, le shader prenait sa
  valeur par défaut transparente (aucun cadre).
- **Écrit pour sylvigenese (pas une copie) :** `scripts/render_settings.gd`, `scripts/grass_interaction.gd` (la démo ne fait pas
  tourner la chaîne d'interaction de l'herbe : ses trois textures sont des images fixes ; ici la chaîne tourne, et le disque
  autour de la caméra remplace `distance.gdshader`, qui demande un corps de joueur et une carte des hauteurs).
- **Provenance, écrite telle quelle, sans la trancher :**
  - `addons/gnd_biomes/plugin.cfg` déclare `author="OpenAI"` (rien n'est copié de `gnd_biomes` à la mission 109 : ses imposteurs
    et son « LOD de densité » ne sont pas repris, voir plus bas) ;
  - `scenery/SunShafts*` et `scenery/shaders/layered_cloud_sky.gdshader` n'ont pas d'avis propre : ils sont couverts par la
    licence du dépôt, mais leur origine n'est pas dite ;
  - `grass/wind_pattern.png` n'a pas d'avis propre ; le README dit, tel quel : « Grass texture and shadres [sic] are taken
    from SimpleGrassTextured asset from IcterusGames (MIT licensed) », sans nommer ce fichier ni l'attribuer à SimpleGrassTextured
    (IcterusGames, MIT) sans nommer ce fichier : couvert par la licence du dépôt, origine non établie ;
  - panorama : Poly Haven, « Autumn Field (Pure Sky) », **CC0** selon le README de la démo ; **vérifié le 06/12/2026** sur
    https://polyhaven.com/a/autumn_field_puresky (champ `license` = https://creativecommons.org/publicdomain/zero/1.0/,
    « CC0 1.0 Universal - public domain dedication, no attribution required ») ; auteurs selon l'API de Poly Haven
    (`api.polyhaven.com/info/autumn_field_puresky`) : Sergej Majboroda (original), Jarod Guest (version ciel seul). CC0
    n'exige pas de crédit : il est donné quand même.
- **Non repris :** la musique (licence Pixabay, non libre), `addons/uniplayer`, `addons/debug_menu`, les modèles Sketchfab
  (ce ne sont pas nos essences ; décision Q2), `addons/gnd_biomes` (imposteurs et LOD de densité : laissés, voir le rendu de
  la mission 109), `grass/shaders/distance.gdshader` et `position.gdshader` (corps de joueur, absent ici), les variantes du
  shader d'herbe, `grass/normal.png` et `motion.png` (images fixes, remplacées par la chaîne qui tourne), `motion_frame.png` et
  `normal_frame.png` (fabriqués à la même forme, voir plus haut), `grass.mesh`,
  `scenery/TerrainPatch3D.gd`, la texture de sol `Ground020` et le reste.

## Textures d'arbres : ambientCG (CC0), mission 110

Ces textures servent d'illustration et sont **communes à une famille** (feuillus, résineux). Ce ne sont pas les textures de
l'essence simulée : le bandeau le dit. Les fichiers sont choisis par `extras.groupe` du .glb et réglés dans `config.yml`
(`viewer.wood`, `viewer.foliage`).

- **Licence, lue le 06/12/2026 :**
  - la page de chaque texture (ci-dessous) dit « All assets are released under the Creative Commons CC0 license » ;
  - la page https://docs.ambientcg.com/license dit « All ambientCG assets are provided under the Creative Commons CC0 1.0
    Universal License » (https://creativecommons.org/publicdomain/zero/1.0/).
  - CC0 n'exige pas de crédit, il est donné quand même.
- **Auteur :** Lennart Demes (ambientCG), d'après l'Impressum de https://docs.ambientcg.com/legal.
- **Téléchargement :** archives `1K-PNG` de l'API `https://ambientcg.com/api/v2/full_json`, le 06/12/2026, hors dépôt.
- **Choix :** aucune texture étiquetée d'une essence n'est prise. Ont été écartées : Bark012 (étiquetée chêne), Bark014
  (étiquetée sapin) et PineNeedles001 (« pine », aiguilles brunes).

| Fichier de la vue | Texture ambientCG (page, date de publication) | Fichier source et son sha256 | Modification | sha256 de la copie |
|---|---|---|---|---|
| `textures/ecorce_feuillu_couleur.jpg` | Bark006, https://ambientcg.com/a/Bark006 (29/03/2019, étiquettes « brown dark ») | `Bark006_1K-PNG_Color.png`, `7975a2fd47657046aa810de582f3200d56445d87689acb253e6d0e09aa8e4bb0` | réencodée en JPEG, qualité 90, 1024 x 1024 | `640305ff68f740bd3aac21986281ab9e1462bb4181aeda2742069fe7c66a98a3` |
| `textures/ecorce_feuillu_normale.jpg` | Bark006 | `Bark006_1K-PNG_NormalGL.png` (16 bits), `486f6352db5e604d31d2f77ad73c5125175144db2ca8baf7329b662eb2821c9b` | passée à 8 bits, JPEG qualité 95 | `8c48fd3df644595f0396e32b93280de712c6f8304c93d1402bddc60e85cd6171` |
| `textures/ecorce_resineux_couleur.jpg` | Bark004, https://ambientcg.com/a/Bark004 (07/04/2018, étiquettes « light smooth tree ») | `Bark004_1K-PNG_Color.png`, `d9d01dee9ac81a470e9e5462065d39221704d2c0b07e86bbb45f7a5697337896` | JPEG qualité 90 | `44936c15f30e4e4213ec9d631984a2a25a4c43b2e97ed4541e2648feb445649b` |
| `textures/ecorce_resineux_normale.jpg` | Bark004 | `Bark004_1K-PNG_NormalGL.png` (16 bits), `df1f4e2649c2960f06024bc466bfb7d5b497812a2787389efe0ef68d36d31177` | 8 bits, JPEG qualité 95 | `ec60aa9af5f7b1426df4d24972dc772822ca40e0ed5f0c714ce28440aa52c505` |
| `textures/feuillage_feuillu.png` | LeafSet005, https://ambientcg.com/a/LeafSet005 (13/11/2018, étiquettes « branch leaf stick ») | `LeafSet005_1K-PNG_Color.png`, `6dd0879443f1d94b24a6a4d20af374f9500003a6bcca8a3540e9fad2fb94d5ed` ; `LeafSet005_1K-PNG_Opacity.png`, `221add1e7e59617dbf6d1341ed46609604039bc79ceda3e06c7049a8441baea7` | couleur et opacité réunies en RGBA, 1024 x 512 | `4403def791b67c14fbc3ccb1c4412bd8a8bab2a8dc93ea115397e6377749267c` |
| `textures/rameau_resineux.png` | LeafSet019, https://ambientcg.com/a/LeafSet019 (18/10/2020, étiquettes « atlas needles » ; la page dit que ce n'est pas tout à fait un jeu de feuilles) | `LeafSet019_1K-PNG_Color.png`, `c65827e13bb755d5c3045e190b1547e2c12748c2e992376db5f0008a6c6c4b80` ; `LeafSet019_1K-PNG_Opacity.png`, `46611bdd548ba04c96c99bc0387f96b9947f45c2d6600e5abd55047d600a526b` | couleur et opacité réunies en RGBA, 1024 x 1024 | `2d82fcbecdf586b00f904dbdf2420039c95cf6c426c9460e33427722b34fd936` |

- **Archives source** (sha256) :
  - `Bark004_1K-PNG.zip` : `b6dae37dfc67c0fb05dfb637efd5143cd08ac163135b0e0426ffb31d9b693f55`
  - `Bark006_1K-PNG.zip` : `52d36edf761a3041d2f7b2edbbaa2840b6742a33aa4902a38b44d96b5ae5a31d`
  - `LeafSet005_1K-PNG.zip` : `2fd4437ff0d04676df9d708944d87e10699c3e9d5717f388f901295774ac94e0`
  - `LeafSet019_1K-PNG.zip` : `f98aadf62c982965ae1b6c26919448e3c98b7ed06cf91c349c83f18a7a9fb054`
- **Poids ajouté :** 4 134 240 octets (environ 4,1 Mo), sans compter les `.import`.
- **Fichiers `.import` :** mipmaps activées ; `compress/normal_map = 1` pour les deux normales.

## Shader d'herbe : SimpleGrassTextured (MIT)

- **Auteur :** IcterusGames, « Copyright (c) 2023 IcterusGames », licence **MIT**. Projet amont : `IcterusGames/SimpleGrassTextured`.
- **Source de la copie :** `GamesNotDeveloped/godot-forest-demo`, commit **`623212f`** (clone superficiel du 26/11/2026, lu seulement, rien exécuté).
- **Fichiers copiés tels quels** (avis de copyright et texte MIT gardés en tête de chaque fichier) :
  `shaders/grass.gdshader` et `shaders/grass.gdshaderinc` (origine : `grass/shaders/` de la démonstration).
- **Uniforms globaux** (`sgt_*`) : déclarés dans `project.godot` (`[shader_globals]`) ; textures neutres posées au
  démarrage par `scripts/massif_view.gd`, motif de vent `textures/wind_pattern.png` (mission 109), mouvement et normales
  remplis par `scripts/grass_interaction.gd` quand le préréglage le demande.
- **Non repris à la mission 072 :** les autres shaders, `normal.png`, `motion.png`, `wind_pattern.png`, `grass.mesh` et le
  reste de la démonstration. Depuis la mission 109, les shaders de mouvement, de normales et de flou et `wind_pattern.png`
  sont copiés (section précédente). Le maillage du brin (`blade_mesh`) et la texture de normales plate restent fabriqués par
  la vue.

## Texture d'herbe : grassbushcc008.png (CC0)

- **Auteur :** FabinhoSC, « Stylized Grass and Bush Textures », OpenGameArt, licence **CC0** (domaine public). **Preuve,
  lue le 26/11/2026 :** page `https://opengameart.org/content/stylized-grass-and-bush-textures-0`, champ « License(s) » =
  « CC0 » (`http://creativecommons.org/publicdomain/zero/1.0/`) et mention « Copyright/Attribution Notice » : « They are in
  the public domain (CC0). » La page liste `grassbushcc008.png`. (Copie de la page hors dépôt, `data/sources/m6a/` ; l'URL
  et la phrase ci-dessus suffisent à la refaire.) Fichier : `textures/grassbushcc008.png`
  (sha256 `b09c287f65e5c2ced9aeec591674241d5cf846619c26dababfaba81a1fe29982`), copié de la démonstration au même commit `623212f`.

## Tests : GUT 9.6.1 (MIT)

- **GUT** (Godot Unit Test), de Butch Wesley, **MIT**, version 9.6.1, dépôt `bitwes/Gut`, commit
  `c80954f47bed74a0a2c471d472c0389f98e0a8f6`. Copié tel quel dans `addons/gut/`, avec son `LICENSE.md` : l'agent ne peut pas
  le télécharger, et les tests doivent tourner partout. Passer à une version de Godot 4.7 demande GUT 9.7.1 (décision à part).
- **Polices de GUT** (`addons/gut/fonts/`, 12 fichiers `.ttf`, 3 familles en 4 graisses, avec leurs `.import`), sous **SIL Open
  Font License 1.1** (OFL), texte dans `addons/gut/fonts/OFL.txt` ; licence lue dans la table de noms de chaque famille
  (26/11/2026) :
  - **Anonymous Pro** : « Copyright (c) 2009, Mark Simonson », nom réservé « Anonymous Pro » (c'est l'avis qui ouvre `OFL.txt`) ;
  - **Courier Prime** : « Copyright 2015 The Courier Prime Project Authors » (`quoteunquoteapps/CourierPrime`) ;
  - **Lobster Two** : « Copyright (c) 2011, Pablo Impallari », nom réservé « Lobster ».
  `OFL.txt` ne porte que l'avis d'Anonymous Pro : les deux autres avis ne sont lus que dans les polices. Les polices ne sont
  ni modifiées ni vendues seules ; la vue ne les utilise pas (elles servent à l'interface de GUT).

## Moteur : Godot 4.6.3-stable (MIT)

- « Copyright (c) 2014-present Godot Engine contributors », « Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur ». Le
  binaire exporté embarque des composants tiers avec leurs propres avis (`COPYRIGHT.txt` du dépôt Godot) : à joindre à la
  première livraison d'un binaire (mission 073, export).
