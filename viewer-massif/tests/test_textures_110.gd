## Mission 110 (décision de Pascal du 06/12/2026, retour sur Q2) : textures d'illustration de l'écorce et du feuillage, une
## paire par famille (feuillus, résineux), choisie par extras.groupe du .glb ; refus nommés (chemin absent, famille sans
## texture, modèle sans groupe) ; UV des cartes tirées de leur géométrie ; maillages et comptes inchangés ; bandeau.
extends "res://tests/support.gd"

const VIEW := "res://scripts/massif_view.gd"
const CONFIG := "res://scripts/viewer_config.gd"
const TT := "res://scripts/tree_textures.gd"
const MAIN := "res://scripts/main.gd"


func _texte_config() -> String:
	return FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../config.yml"))


func _config() -> Dictionary:
	var r: Dictionary = need(CONFIG).parse_text(_texte_config())
	assert_true(r["ok"], str(r["error"]))
	return r["data"]


func _vue() -> Node3D:
	var view: Node3D = need(VIEW).new()
	view.cfg = _config()
	add_child_autofree(view)
	return view


func _materiaux(res: Dictionary, niveau: int) -> Array:
	var mesh: Mesh = res["levels"][niveau]["mesh"]
	return [mesh.surface_get_material(0), mesh.surface_get_material(1)]


func test_la_texture_suit_la_famille_du_modele() -> void:
	var view := _vue()
	var cfg: Dictionary = view.cfg
	var feuillu: Dictionary = view._load_model(zone_path() + "/assets/trees/09_mature.glb")
	var resineux: Dictionary = view._load_model(zone_path() + "/assets/trees/generique_resineux.glb")
	assert_true(feuillu["ok"] and resineux["ok"], str(feuillu["error"]) + str(resineux["error"]))
	assert_eq(feuillu["group"], "feuillu")
	assert_eq(resineux["group"], "resineux")
	view.paint_model(feuillu)
	view.paint_model(resineux)
	for pair in [[feuillu, "feuillu"], [resineux, "resineux"]]:
		for k in range(3):
			var m: Array = _materiaux(pair[0], k)
			var bois: ShaderMaterial = m[0]
			var feuille: ShaderMaterial = m[1]
			assert_eq((bois.get_shader_parameter("albedo_texture") as Texture2D).resource_path, str(cfg["wood"]["texture"][pair[1]]))
			assert_eq((bois.get_shader_parameter("normal_texture") as Texture2D).resource_path, str(cfg["wood"]["normal_texture"][pair[1]]))
			assert_true(bois.get_shader_parameter("use_triplanar"), "écorce : projection triplanaire (pas d'UV dans les .glb)")
			assert_eq((feuille.get_shader_parameter("albedo_texture") as Texture2D).resource_path, str(cfg["foliage"]["texture"][pair[1]]))
			assert_almost_eq(float(feuille.get_shader_parameter("tint_share")), float(cfg["foliage"]["tint_share"]), 1e-6)
			assert_almost_eq(float(feuille.get_shader_parameter("alpha_scissor_threshold")), float(cfg["wind"]["foliage_surface"]["alpha_scissor_threshold"]), 1e-6)
	# la couleur de l'essence reste, en modulation
	assert_eq(_materiaux(feuillu, 0)[1].get_shader_parameter("albedo_color"), Color("#4f7a32"))
	# feuillage des arbres d'essai (cône, pas des cartes) : triplanaire
	assert_true(_materiaux(feuillu, 0)[1].get_shader_parameter("use_triplanar"))
	assert_true(_materiaux(feuillu, 0)[1].get_shader_parameter("fill_transparent"), "houppier plein : rien n'est découpé")
	assert_false(_materiaux(feuillu, 0)[0].get_shader_parameter("fill_transparent"))


func test_les_uv_des_cartes_viennent_de_leur_geometrie() -> void:
	var T = need(TT)
	# deux cartes à la manière de lod.py card_mesh : (-d - up, +d - up, +d + up, -d + up), triangles (0,1,2) et (0,2,3)
	var pos := PackedVector3Array([Vector3(-1, 0, 0), Vector3(1, 0, 0), Vector3(1, 2, 0), Vector3(-1, 2, 0),
		Vector3(5, 3, -1), Vector3(5, 3, 1), Vector3(5, 4, 1), Vector3(5, 4, -1)])
	var idx := PackedInt32Array([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = pos
	arrays[Mesh.ARRAY_INDEX] = idx
	var r: Dictionary = T.card_uvs(arrays)
	assert_true(r["cards"])
	var uv: PackedVector2Array = r["uv"]
	assert_eq(uv[0], Vector2(0, 1))
	assert_eq(uv[1], Vector2(1, 1))
	assert_eq(uv[2], Vector2(1, 0))
	assert_eq(uv[3], Vector2(0, 0))
	assert_eq(uv[6], Vector2(1, 0))
	# un groupe de triangles qui n'est pas une carte : pas de cartes (triplanaire)
	arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3, 2, 3, 4])
	assert_false(T.card_uvs(arrays)["cards"])


func test_les_maillages_et_les_comptes_ne_changent_pas() -> void:
	var view := _vue()
	var res: Dictionary = view._load_model(zone_path() + "/assets/trees/09_mature.glb")
	var avant := []
	for lv in res["levels"]:
		var mesh: Mesh = lv["mesh"]
		var s := []
		for k in range(mesh.get_surface_count()):
			s.append([mesh.surface_get_arrays(k)[Mesh.ARRAY_VERTEX], mesh.surface_get_arrays(k)[Mesh.ARRAY_INDEX]])
		avant.append([s, lv["visibility_range_begin"], lv["visibility_range_end"], mesh.get_aabb()])
	view.paint_model(res)
	for k in range(3):
		var lv: Dictionary = res["levels"][k]
		var mesh: Mesh = lv["mesh"]
		assert_eq(mesh.get_surface_count(), 2)
		for s in range(2):
			assert_eq(mesh.surface_get_arrays(s)[Mesh.ARRAY_VERTEX], avant[k][0][s][0], "niveau %d, surface %d : mêmes sommets" % [k, s])
			assert_eq(mesh.surface_get_arrays(s)[Mesh.ARRAY_INDEX], avant[k][0][s][1], "niveau %d, surface %d : mêmes triangles" % [k, s])
		assert_eq(lv["visibility_range_begin"], avant[k][1])
		assert_eq(lv["visibility_range_end"], avant[k][2])
		assert_eq(mesh.get_aabb(), avant[k][3])
	# comptes de la vue entière sur la zone d'essai
	var v2: Node3D = need(VIEW).new()
	add_child_autofree(v2)
	var idx: Dictionary = need("res://scripts/zone_reader.gd").read_index(zone_path())
	var r: Dictionary = v2.setup(zone_path(), idx["data"], _config(), 700250.0, 6500250.0, 2022)
	assert_true(r["ok"], str(r["error"]))
	v2.wait_for_grass()
	assert_eq(v2.stats["trees"], 4)
	assert_eq(v2.stats["generic_trees"], 1)


func _refus(debut: String, ligne: String, attendu: String) -> void:
	var lignes := []
	var vues := 0
	for l in _texte_config().split("\n"):
		if l.strip_edges().begins_with(debut):
			vues += 1
			lignes.append(ligne)
		else:
			lignes.append(l)
	assert_eq(vues, 1, "« %s » unique dans config.yml" % debut)
	var r: Dictionary = need(CONFIG).parse_text("\n".join(lignes))
	assert_false(r["ok"], ligne)
	assert_string_contains(str(r["error"]), attendu)


func test_un_chemin_de_texture_absent_est_refuse() -> void:
	_refus("texture: {feuillu: \"res://textures/feuillage", "    texture: {feuillu: \"res://textures/absente.png\", resineux: \"res://textures/rameau_resineux.png\"}",
		"viewer.foliage.texture.feuillu = « res://textures/absente.png » : texture introuvable")


func test_une_famille_sans_texture_est_refusee() -> void:
	_refus("normal_texture:", "    normal_texture: {feuillu: \"res://textures/ecorce_feuillu_normale.jpg\"}", "viewer.wood.normal_texture.resineux manquant")


func test_un_modele_sans_groupe_est_refuse_avec_le_remede() -> void:
	var T = need(TT)
	var r: Dictionary = T.family({"species": "09", "stage": "mature"}, "09_mature.glb")
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "09_mature.glb : extras.groupe absent")
	assert_string_contains(str(r["error"]), "régénérer les assets avec sylvigenese")
	assert_false(T.family({"groupe": "conifere"}, "x.glb")["ok"])
	# par la vue : un .glb sans groupe n'est pas chargé
	var src := FileAccess.get_file_as_bytes(zone_path() + "/assets/trees/09_mature.glb")
	var n := int(src.decode_u32(12))
	var texte := src.slice(20, 20 + n).get_string_from_utf8()
	assert_true(texte.contains("\"groupe\""))
	var js := texte.replace("\"groupe\"", "\"grOupe\"").to_utf8_buffer()
	var chemin := ProjectSettings.globalize_path("user://sans_groupe.glb")
	var f := FileAccess.open(chemin, FileAccess.WRITE)
	f.store_buffer(src.slice(0, 20))
	f.store_buffer(js)
	f.store_buffer(src.slice(20 + n))
	f.close()
	var view := _vue()
	var res: Dictionary = view._load_model(chemin)
	assert_false(res["ok"])
	assert_string_contains(str(res["error"]), "extras.groupe absent")


func test_le_bandeau_dit_que_les_textures_sont_celles_de_la_famille() -> void:
	var line: String = need(TT).banner_line()
	assert_string_contains(line, "illustration")
	assert_string_contains(line, "famille")
	assert_string_contains(line, "pas celles de l'essence")
	var src := FileAccess.get_file_as_string(ProjectSettings.globalize_path(MAIN))
	assert_true(src.contains("lines.append(TreeTextures.banner_line())"), "la ligne est au bandeau du bas")
