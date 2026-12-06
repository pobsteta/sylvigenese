# Tests GUT de viewer-massif (mission 069)

Tests d'acceptation de M6a, écrits **sans lire** les scripts de la vue (mission 072) : ils appellent l'interface ci-dessous. Un script ou une fonction absents font **échouer** le test (rouge), jamais sauter. **Godot n'est pas installé dans l'environnement qui les a écrits** : ils ne tournent qu'en CI (mission 073). Ils visent GUT 9.6.1 (`extends GutTest`, `assert_eq`, `assert_almost_eq`, `assert_string_contains`, `fail_test`…) et Godot 4.6.3.

Lancer (depuis `viewer-massif/`) : `godot --headless -s addons/gut/gut_cmdln.gd -gdir=res://tests -gexit`. `tests/fixtures/` porte un `.gdignore` : l'importeur ne voit pas les `.glb` d'essai (les tests les lisent par chemin absolu).

## Interface exigée de la vue (`res://scripts/`)

Toute fonction est `static` (appelée sur le script chargé), sauf `RequestGate` (instance). Tout résultat « avec erreur possible » est un `Dictionary` `{ok: bool, error: String, ...}` ; **`error` est en français et nomme la cause**.

| Script | Fonction | Rend |
|---|---|---|
| `viewer_args.gd` | `parse(args: PackedStringArray)` : `--zone <dossier> --x <X> --y <Y> --year <A>` (+ `--selftest`, + `--quality <nom>`, mission 109) | `{ok, error, zone, x: float, y: float, year: int, selftest: bool, quality: String}` (`quality` vide sans `--quality`) ; option manquante, valeur non numérique ou option inconnue : `ok = false`, `error` nomme l'option |
| `frame.gd` | `block_to_godot(x, y, z)` ; `godot_to_block(v: Vector3)` ; `lambert_to_godot(X, Y, Z, origin: Dictionary{x,y,z})` ; `godot_to_lambert(v, origin)` | `Vector3` ; bloc : x est, y nord, z haut (relatifs à l'origine du bloc) ; Godot : `(x, z, -y)` |
| `zone_reader.gd` | `read_index(zone_dir)` ; `read_block(chemin)` ; `resolve(index, x, y, year)` ; `blocks_around(index, year, x, y, radius_m)` | `{ok, error, data}` ; `resolve` : `{ok, error, block_id, file}` (année absente : `error` donne les années ; point hors emprise : `error` donne l'emprise ; jamais l'année voisine) ; `blocks_around` : `Array` de `block_id` |
| `tree_model_loader.gd` | `load_glb(chemin_absolu, fov_deg)` (champ de vision de `viewer.camera.fov_deg`, sans valeur par défaut, mission 077) | `{ok, error, extras: Dictionary, levels: [3 x {mesh: Mesh, triangles: int, visibility_range_begin: float, visibility_range_end: float}]}` ; 0 = sans fin pour `end` du dernier niveau |
| `grass.gd` | `positions(zone, cell_id, cx, cy, cell_size, herb_cover, params)` ; `build(zone, cells, cell_size, params)` | `PackedVector2Array` (x est, y nord, relatifs au bloc) ; `build` : `{positions, truncated: bool, message: String}` ; `params` : `blades_per_m2_at_full_cover`, `max_instances` (clés de `config.yml` `viewer.grass`) |
| `seedlings.gd` | `count(zone, cell_id, species, seedlings_ha, cell_area_ha)` | `int`, arrondi aléatoire à espérance exacte, déterministe |
| `seedlings.gd` | `scale(is_generic, h_mean_m, model_height_m, radius_over_height)`, `generic_note(radius_over_height)` | `Vector3` (r, h, r) pour un générique, uniforme sinon ; ligne d'écran |
| `camera_fly.gd` | `move_direction(held)`, `turned(yaw, pitch, held, rate_rad_s, pitch_limit, delta)` | direction `Vector3` ; `Vector2(lacet, tangage)` borné |
| `request_gate.gd` | `new()`, `next_id() -> int`, `accept(id) -> bool` | seule la dernière requête est acceptée |
| `render_settings.gd` (mission 109) | `check(viewer)` ; `resolve(render, requested, method)` ; `environment(render, preset, sky, method)` (`method` exigé : Compatibility prend `compatibility_tonemap_exposure`, mission 110) ; `sun(render, preset, orientation)` ; `sky_material(render)` ; `camera_attributes(render, preset)` ; `wind_material(wind, role, color, model_height_m, look)` (`look` exigé, de `tree_textures.look`, mission 110) ; `flat_normal()` ; `set_wind_globals(wind)` | `check` : `""` ou la cause ; `resolve` : `{ok, error, requested, name, preset, message}` (Compatibility : « bas » et `message` dit ce qui n'est pas rendu) ; `sky_material` : `{ok, error, material}` (toute uniform du ciel posée depuis config.yml) ; `set_wind_globals` : les valeurs posées |
| `tree_textures.gd` (mission 110) | `check(viewer)` ; `family(extras, label)` ; `foliage_kind(extras, level, label)` ; `foliage_uvs(arrays, kind, scale_m, label)` ; `card_uvs(arrays)` ; `plane_uvs(arrays, scale_m)` ; `look(cfg, role, group, kind)` ; `banner_line()` | `family` : `{ok, error, group}` (sans `extras.groupe` : refus et remède) ; `foliage_kind` : `{ok, error, kind}`, `kind` = `cartes` (LOD0 et LOD1 d'un modèle du générateur, `extras.feuillage.type` « cartes_couleur_unie »), `croix` (son LOD2) ou `plein` (générique) : la forme vient du contrat, jamais de la géométrie seule ; `foliage_uvs` : `{ok, error, uv}` (refus nommé si la géométrie ne suit pas le contrat) ; `card_uvs` : `{cards, uv}` ; `plane_uvs` : `{planes, uv}` ; `look` : réglages du matériau (`textured` selon `viewer.foliage.full_crown` pour `plein` et `croix`) |
| `grass_interaction.gd` (mission 109) | `trample_image(size_px, radius_m)` ; instance : `configure(camera, grass)` | `Image` codée sur 16 bits (0 sous la caméra) ; `globals` : textures posées dans `sgt_motion_texture` et `sgt_normal_displacement` |
| `banner.gd` | `text(block: Dictionary, index: Dictionary)` | `String` : « provisoire », « semis non simulés » (si `seedlings_simulated` faux), « générique » et leur nombre, « stade de l'arbre », « 25 m » |

`--selftest` : voir `test_selftest.gd` (ligne `SELFTEST {json}` : `blocks`, `trees`, `generic_trees`, `grass_instances`, `seedlings`, `truncated`).

Autres exigences relues par les tests : `project.godot` déclare `[shader_globals]` pour chaque `global uniform` des `.gdshader` ; le shader d'herbe garde l'avis de copyright d'IcterusGames (MIT) ; `CREDITS.md` cite IcterusGames, `623212f` et GUT.

## Fixtures

`tests/fixtures/make_zone_m6.py` écrit `zone_m6/` (un bloc de 500 m, 4 arbres aux extrémités nord, sud, est, ouest, 3 `.glb` d'arbres synthétiques écrits à la main, plus `09_young.glb` (modèle des semis)) et `zone_m6_sans_herbe/`. Valeurs synthétiques, aucune écologique. Les fichiers versionnés sont ceux du script ; ils sont conformes aux contrats `assets.massif_index`, `assets.massif_block` et `assets.tree_model`.

Si `SYLVIGENESE_M6_TREES_DIR` pointe vers `data/<zone>/assets/trees/`, les `.glb` produits par `assets` passent par les mêmes contrôles de chargement.

`zone_m6_stade_manquant/` (mission 075) : la même zone avec un hêtre jeune (`09`, stade `young`) dont l'essence n'a des exemplaires qu'aux stades `mature` et `old` ; l'index dit `generique_feuillu.glb` pour ce couple (`stage_models`). `test_repli_generique_et_echelle.gd` s'en sert, et construit dans `user://` les zones fautives (couple absent de l'index, `stage_models` absent, `cw` nul).

**Forme du feuillage (mission 110, relecture).** Les modèles d'exemplaire des zones d'essai et `arbre_ecorce_feuillage.glb` déclarent `extras.feuillage.type` « cartes_couleur_unie », comme ceux du générateur : `make_zone_m6.py` leur donne donc un feuillage en cartes (quadrilatères de 4 sommets et 2 triangles, bord bas horizontal) aux niveaux 0 et 1 et une croix de deux plans verticaux au niveau 2, à la place du cône d'avant (tronc, hauteur, boîte englobante et extras inchangés). Les génériques gardent leur houppier plein.

`tests/fixtures/generateur/` (mission 110, relecture) : `09_mature.glb` et `61_old.glb`, écrits par `make_generateur.py` avec les outils d'`assets` (`models.ModelRegistry` sur `tests/fixtures/exemplars_m6` et `glb.model_bytes`), conformes au contrat `assets.tree_model` ; `test_textures_110.gd` y vérifie les UV des vraies cartes et de la vraie croix de plans (lod.py `crown_level`). À régénérer si `assets_lib` ou les exemplaires d'essai changent.

`tests/fixtures/arbre_ecorce_feuillage.glb` (mission 085) : un arbre à deux primitives par niveau, matériaux `arbre_ecorce` et `arbre_feuillage`, comme ceux de `assets` ; `test_bois_bandeau_nord.gd` s'en sert pour les couleurs du bois et du feuillage, et teste le bandeau (lignes courtes, à la ligne) et la flèche du nord (convention : `scripts/compass.gd`).

**Surfaces des `.glb` (mission 084c).** Contrat `assets.tree_model` : chaque niveau porte deux primitives, la première au matériau dont le nom se termine par `_ecorce`, la seconde par `_feuillage`. Le chargeur (`tree_model_loader.gd`) refuse, par une erreur nommée, tout modèle dont un niveau n'est pas ainsi : aucun rôle (bois, feuillage) n'est deviné, aucun modèle n'y échappe. Les `.glb` des zones d'essai écrits par `make_zone_m6.py` suivent donc la règle (matériaux `<fichier>_ecorce` et `<fichier>_feuillage`) ; `test_bois_bandeau_nord.gd` prouve les refus (matériau mal nommé, primitive sans matériau, ordre inversé). Les triangles d'un niveau sont ceux de toutes ses primitives.
