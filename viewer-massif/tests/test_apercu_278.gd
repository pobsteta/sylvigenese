## Mission 278 : lumière de la vue massif rapprochée de godot-forest-demo (ambiance et exposition de la démo, écorce teintée,
## sous-bois assombri selon le couvert, houppiers ajourés). Les valeurs viennent de config.yml ; ces tests les verrouillent.
extends "res://tests/support.gd"

const TERRAIN := "res://scripts/terrain.gd"
const VIEWER_CONFIG := "res://scripts/viewer_config.gd"


func _config() -> Dictionary:
	var texte := FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../config.yml"))
	var r: Dictionary = (load(VIEWER_CONFIG)).parse_text(texte)
	assert_true(r["ok"], str(r["error"]))
	return r["data"]


func test_ambiance_et_exposition_sont_celles_de_la_demo() -> void:
	var e: Dictionary = _config()["render"]["environment"]
	assert_almost_eq(float(e["ambient_energy"]), 2.35, 1e-6, "démo : environment.tres, ambient_light_energy")
	assert_almost_eq(float(e["tonemap_exposure"]), 1.32, 1e-6, "démo : environment.tres, tonemap_exposure")


func test_l_ecorce_est_teintee_par_la_couleur_du_bois() -> void:
	var w: Dictionary = _config()["wood"]
	assert_gt(float(w["tint_share"]), 0.0, "texture seule : troncs presque blancs mesurés (233,230,226), mission 278")


func test_le_couvert_vaut_zero_sans_arbre_et_un_sous_un_houppier_large() -> void:
	var T = need(TERRAIN)
	var xs := PackedFloat32Array([0.0, 10.0, 50.0])
	var ys := PackedFloat32Array([0.0])
	assert_eq(T.cover_grid([], xs, ys, 10.0, 2.0), PackedFloat32Array([0.0, 0.0, 0.0]))
	var grand := [{"x": 0.0, "y": 0.0, "h": 20.0, "cw": 40.0}]
	var c: PackedFloat32Array = T.cover_grid(grand, xs, ys, 10.0, 2.0)
	assert_eq(c[0], 1.0, "un houppier plus grand que le disque : couvert complet, borné à 1")
	assert_eq(c[2], 0.0, "hors du rayon : pas de couvert")


func test_le_couvert_ignore_les_arbres_trop_bas_et_les_largeurs_nulles() -> void:
	var T = need(TERRAIN)
	var xs := PackedFloat32Array([0.0])
	var ys := PackedFloat32Array([0.0])
	var bas := [{"x": 0.0, "y": 0.0, "h": 1.0, "cw": 8.0}, {"x": 0.0, "y": 0.0, "h": 20.0, "cw": 0.0}]
	assert_eq(T.cover_grid(bas, xs, ys, 10.0, 2.0)[0], 0.0)
	var moyen := [{"x": 0.0, "y": 0.0, "h": 20.0, "cw": 10.0}]   # surface 25 pi sur un disque de 100 pi : un quart
	assert_almost_eq(T.cover_grid(moyen, xs, ys, 10.0, 2.0)[0], 0.25, 1e-5)


func test_le_sol_est_plus_sombre_sous_les_houppiers() -> void:
	var T = need(TERRAIN)
	var b := read_json(zone_path() + "/massif/2022/t_700000_6500000.json")
	var sous := {"radius_m": 10.0, "min_height_m": 0.0, "darkening": 0.6}
	var tout_couvert := b.duplicate(true)
	tout_couvert["trees"] = [{"x": 0.0, "y": 500.0, "h": 20.0, "cw": 2000.0}]   # au premier sommet du maillage (nord-ouest)
	var m: ArrayMesh = T.build_mesh(tout_couvert, sous)
	var colors: PackedColorArray = m.surface_get_arrays(0)[Mesh.ARRAY_COLOR]
	assert_gt(colors.size(), 0)
	assert_almost_eq(colors[0].r, 0.4, 1e-4, "couvert complet : 1 - 0,6")
	var nu := b.duplicate(true)
	nu["trees"] = []
	var m2: ArrayMesh = T.build_mesh(nu, sous)
	assert_almost_eq((m2.surface_get_arrays(0)[Mesh.ARRAY_COLOR] as PackedColorArray)[0].r, 1.0, 1e-4, "sans arbre : sol inchangé")
	var m3: ArrayMesh = T.build_mesh(tout_couvert)
	assert_almost_eq((m3.surface_get_arrays(0)[Mesh.ARRAY_COLOR] as PackedColorArray)[0].r, 1.0, 1e-4, "sans réglage de sous-bois : sol uni")


func test_les_reglages_du_sous_bois_sont_exiges_et_bornes() -> void:
	var texte := FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../config.yml"))
	var C = need(VIEWER_CONFIG)
	assert_true(texte.contains("understory_darkening: 0.6"))
	assert_false(C.parse_text(texte.replace("    understory_darkening: 0.6", "    # retiré"))["ok"], "clé absente : la vue s'arrête")
	var r: Dictionary = C.parse_text(texte.replace("understory_darkening: 0.6", "understory_darkening: 1.5"))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "understory_darkening")
