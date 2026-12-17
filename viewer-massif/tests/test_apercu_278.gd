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


## Bloc synthétique : maille de 3 x 3 cellules de 20 m ; sommets du maillage en x = 0, 10, 30, 50, 60 (les centres de cellule
## et les arêtes), y de même (nord d'abord).
func _bloc(arbres: Array) -> Dictionary:
	var z := []
	z.resize(9)
	z.fill(100.0)
	return {"ground": {"resolution_m": 20.0, "nx": 3, "ny": 3, "z": z}, "origin": {"z": 0.0}, "trees": arbres}


func _sommets() -> Array:
	return [PackedFloat32Array([0.0, 10.0, 30.0, 50.0, 60.0]), PackedFloat32Array([60.0, 50.0, 30.0, 10.0, 0.0])]


func test_le_couvert_d_un_arbre_entre_deux_sommets_est_calcule_a_la_main() -> void:
	var T = need(TERRAIN)
	var v := _sommets()
	# un arbre en (20, 20) : à 14 m de tout sommet (l'ancien calcul, disque de 10 m par sommet, ne le voyait nulle part) ;
	# houppier de 20 m : pi x 10^2 = 314,16 m2 dans une cellule de 400 m2 : 0,7854 ; cellule (1, 1) du sud-ouest
	var c: PackedFloat32Array = T.cover_grid([{"x": 20.0, "y": 20.0, "h": 20.0, "cw": 20.0}], v[0], v[1], 20.0, 3, 3, 2.0)
	var cellule := PI * 100.0 / 400.0
	assert_almost_eq(c[2 * 5 + 2], cellule / 9.0, 1e-5, "sommet au centre de la cellule : moyenne de 9 cellules")
	assert_almost_eq(c[0], cellule / 4.0, 1e-5, "coin nord-ouest : 4 cellules du bloc, dont la cellule (1, 1)")
	assert_almost_eq(c[4 * 5 + 4], cellule / 4.0, 1e-5, "coin sud-est : 4 cellules du bloc")
	assert_almost_eq(c[2 * 5 + 0], cellule / 6.0, 1e-5, "milieu de l'arête ouest : 6 cellules du bloc")
	assert_eq(T.cover_grid([], v[0], v[1], 20.0, 3, 3, 2.0)[12], 0.0, "sans arbre : pas de couvert")


func test_le_couvert_distingue_le_sud_du_nord_et_l_est_de_l_ouest() -> void:
	var T = need(TERRAIN)
	var v := _sommets()
	# arbre dans la cellule (est, sud) : x = 50, y = 10
	var c: PackedFloat32Array = T.cover_grid([{"x": 50.0, "y": 10.0, "h": 20.0, "cw": 20.0}], v[0], v[1], 20.0, 3, 3, 2.0)
	assert_almost_eq(c[4 * 5 + 4], PI * 100.0 / 400.0 / 4.0, 1e-5, "coin sud-est : la cellule de l'arbre est voisine")
	assert_eq(c[0 * 5 + 4], 0.0, "coin nord-est : deux cellules plus loin")
	assert_eq(c[4 * 5 + 0], 0.0, "coin sud-ouest : deux cellules plus loin")


func test_moyen_n_a_pas_d_exposition_automatique() -> void:
	var m: Dictionary = _config()["render"]["presets"]["moyen"]
	assert_false(bool(m["auto_exposure"]), "moyen délavé (capture de la 277, reprise 278) : exposition automatique coupée")
	assert_true(bool(_config()["render"]["presets"]["haut"]["auto_exposure"]), "haut : exposition automatique de la démo")


func test_le_couvert_d_une_cellule_est_borne_a_un_et_ignore_les_arbres_bas_ou_sans_houppier() -> void:
	var T = need(TERRAIN)
	var v := _sommets()
	var plein := [{"x": 30.0, "y": 30.0, "h": 20.0, "cw": 40.0}, {"x": 31.0, "y": 31.0, "h": 20.0, "cw": 40.0}]   # 2 x 1257 m2 : borné à 1
	assert_almost_eq(T.cover_grid(plein, v[0], v[1], 20.0, 3, 3, 2.0)[2 * 5 + 2], 1.0 / 9.0, 1e-5)
	var rien := [{"x": 30.0, "y": 30.0, "h": 1.0, "cw": 8.0}, {"x": 30.0, "y": 30.0, "h": 20.0, "cw": 0.0}]
	assert_eq(T.cover_grid(rien, v[0], v[1], 20.0, 3, 3, 2.0)[2 * 5 + 2], 0.0)


func test_le_sol_est_plus_sombre_sous_les_houppiers() -> void:
	var T = need(TERRAIN)
	var sous := {"min_height_m": 2.0, "darkening": 0.6}
	var b := _bloc([{"x": 20.0, "y": 20.0, "h": 20.0, "cw": 20.0}])
	var colors: PackedColorArray = (T.build_mesh(b, sous) as ArrayMesh).surface_get_arrays(0)[Mesh.ARRAY_COLOR]
	assert_gt(colors.size(), 0)
	assert_almost_eq(colors[0].r, 1.0 - 0.6 * PI * 100.0 / 400.0 / 4.0, 0.005, "premier sommet (couleur de sommet sur 8 bits) (coin nord-ouest) : 1 - 0,6 x couvert")
	var nu := _bloc([])
	assert_almost_eq(((T.build_mesh(nu, sous) as ArrayMesh).surface_get_arrays(0)[Mesh.ARRAY_COLOR] as PackedColorArray)[0].r, 1.0, 1e-4, "sans arbre : sol inchangé")
	assert_almost_eq(((T.build_mesh(b) as ArrayMesh).surface_get_arrays(0)[Mesh.ARRAY_COLOR] as PackedColorArray)[0].r, 1.0, 1e-4, "sans réglage de sous-bois : sol uni")


func test_les_reglages_du_sous_bois_sont_exiges_et_bornes() -> void:
	var texte := FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../config.yml"))
	var C = need(VIEWER_CONFIG)
	assert_true(texte.contains("understory_darkening: 0.6"))
	assert_false(C.parse_text(texte.replace("    understory_darkening: 0.6", "    # retiré"))["ok"], "clé absente : la vue s'arrête")
	var r: Dictionary = C.parse_text(texte.replace("understory_darkening: 0.6", "understory_darkening: 1.5"))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "understory_darkening")
