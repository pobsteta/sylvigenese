## Mission 110 (décision de Pascal du 06/12/2026, retour sur Q2) : textures d'illustration de l'écorce et du feuillage, une
## paire par famille (feuillus, résineux), choisie par extras.groupe du .glb ; refus nommés (chemin absent, famille sans
## texture, modèle sans groupe) ; UV des cartes tirées de leur géométrie ; maillages et comptes inchangés ; bandeau.
## Relecture : forme du feuillage lue dans le contrat (cartes, croix du LOD2, houppier plein), essayée sur de vrais .glb du
## générateur ; refus d'un modèle du générateur sans cartes ; houppier plein selon viewer.foliage.full_crown.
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
	# la forme du feuillage vient du contrat : modèle d'exemplaire (feuillage.type « cartes_couleur_unie ») -> cartes aux niveaux
	# 0 et 1 (UV, découpe), croix au niveau 2 (UV des plans, rien de découpé) ; générique -> houppier plein en triplanaire
	for k in [0, 1]:
		assert_false(_materiaux(feuillu, k)[1].get_shader_parameter("use_triplanar"), "cartes : UV")
		assert_false(_materiaux(feuillu, k)[1].get_shader_parameter("fill_transparent"), "cartes : découpées")
	assert_false(_materiaux(feuillu, 2)[1].get_shader_parameter("use_triplanar"), "croix : UV dans chaque plan")
	assert_false(_materiaux(feuillu, 2)[1].get_shader_parameter("fill_transparent"), "croix ajourée (mission 278) : vides découpés")
	for k in range(3):
		assert_true(_materiaux(resineux, k)[1].get_shader_parameter("use_triplanar"), "générique : houppier plein en triplanaire")
		assert_false(_materiaux(resineux, k)[1].get_shader_parameter("fill_transparent"), "houppier ajouré (mission 278) : vides découpés")
	assert_false(_materiaux(feuillu, 0)[0].get_shader_parameter("fill_transparent"))


## Réécrit un .glb avec un bloc JSON modifié (longueurs du bloc et du fichier recalculées) ; rend le chemin écrit.
func _glb_modifie(src_path: String, avant: String, apres: String, nom: String) -> String:
	var src := FileAccess.get_file_as_bytes(src_path)
	var n := int(src.decode_u32(12))
	var texte := src.slice(20, 20 + n).get_string_from_utf8()
	assert_true(texte.contains(avant), "« %s » dans le JSON de %s" % [avant, src_path.get_file()])
	var js := texte.replace(avant, apres).to_utf8_buffer()
	while js.size() % 4 != 0:
		js.append(32)
	var rest := src.slice(20 + n)
	var head := PackedByteArray()
	head.resize(20)
	head.encode_u32(0, src.decode_u32(0))
	head.encode_u32(4, src.decode_u32(4))
	head.encode_u32(8, 20 + js.size() + rest.size())
	head.encode_u32(12, js.size())
	head.encode_u32(16, src.decode_u32(16))
	var chemin := ProjectSettings.globalize_path("user://" + nom)
	var f := FileAccess.open(chemin, FileAccess.WRITE)
	f.store_buffer(head)
	f.store_buffer(js)
	f.store_buffer(rest)
	f.close()
	return chemin


func test_un_vrai_modele_du_generateur_cartes_puis_croix_projetee_dans_ses_plans() -> void:
	# .glb écrits par les outils d'assets (tests/fixtures/make_generateur.py), conformes au contrat assets.tree_model
	var view := _vue()
	for nom in ["09_mature.glb", "61_old.glb"]:
		var res: Dictionary = view._load_model(ProjectSettings.globalize_path(FIXTURES + "generateur/" + nom))
		assert_true(res["ok"], str(res["error"]))
		assert_eq([res["levels"][0]["foliage_kind"], res["levels"][1]["foliage_kind"], res["levels"][2]["foliage_kind"]], ["cartes", "cartes", "croix"])
		view.paint_model(res)
		for k in range(3):
			var mesh: Mesh = res["levels"][k]["mesh"]
			var arrays := mesh.surface_get_arrays(1)
			var uv: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV]
			var pos: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
			assert_eq(uv.size(), pos.size(), "%s niveau %d : une UV par sommet" % [nom, k])
			if k < 2:
				for t in uv:
					assert_true(t.x >= -1e-4 and t.x <= 1.0001 and t.y >= -1e-4 and t.y <= 1.0001, "carte : UV dans [0, 1]")
		# croix : dans chaque plan, v suit la hauteur (pas de bandes) : deux sommets d'un même plan à hauteurs différentes ont des v
		# différents, d'écart égal à la différence de hauteur sur l'échelle de la texture
		var a2: Array = (res["levels"][2]["mesh"] as Mesh).surface_get_arrays(1)
		var p2: PackedVector3Array = a2[Mesh.ARRAY_VERTEX]
		var u2: PackedVector2Array = a2[Mesh.ARRAY_TEX_UV]
		var scale := float(view.cfg["foliage"]["crown_triplanar_scale_m"])
		var i2: PackedInt32Array = a2[Mesh.ARRAY_INDEX]
		var a := i2[0]
		var b := i2[1]
		var c := i2[2]
		for pair in [[a, b], [b, c], [a, c]]:
			assert_almost_eq(u2[pair[0]].y - u2[pair[1]].y, (p2[pair[1]].y - p2[pair[0]].y) / scale, 1e-3, "%s : v suit la hauteur du plan" % nom)
			var horiz := Vector2(p2[pair[0]].x - p2[pair[1]].x, p2[pair[0]].z - p2[pair[1]].z).length()
			assert_almost_eq(absf(u2[pair[0]].x - u2[pair[1]].x), horiz / scale, 1e-3, "%s : u suit le plan" % nom)


func test_un_modele_du_generateur_sans_cartes_est_refuse() -> void:
	var view := _vue()
	# un générique (houppier plein) déclaré modèle du générateur : son LOD0 n'est pas fait de cartes
	var chemin := _glb_modifie(zone_path() + "/assets/trees/generique_resineux.glb", "\"generique\":true",
		"\"generique\":false,\"feuillage\":{\"type\":\"cartes_couleur_unie\",\"couleur\":\"#2f5a3a\"}", "faux_generateur.glb")
	var res: Dictionary = view._load_model(chemin)
	assert_false(res["ok"])
	assert_string_contains(str(res["error"]), "faux_generateur.glb, niveau 0 : modèle du générateur dont le feuillage n'est pas fait de cartes")
	# ni générique ni feuillage déclaré : la forme n'est pas devinée
	var sans := _glb_modifie(zone_path() + "/assets/trees/generique_resineux.glb", "\"generique\":true", "\"generique\":false", "sans_forme.glb")
	var r2: Dictionary = view._load_model(sans)
	assert_false(r2["ok"])
	assert_string_contains(str(r2["error"]), "la vue ne devine pas la forme du feuillage")


func test_une_croix_qui_n_est_pas_faite_de_plans_verticaux_est_refusee() -> void:
	var T = need(TT)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	# un plan vertical (suivant x) puis un plan penché
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3(0, 0, 0), Vector3(2, 0, 0), Vector3(1, 3, 0)])
	arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2])
	var r: Dictionary = T.foliage_uvs(arrays, "croix", 2.0, "x.glb, niveau 2")
	assert_true(r["ok"], str(r["error"]))
	assert_eq(r["uv"][2], Vector2(0.5, 0.0))
	assert_eq(r["uv"][0], Vector2(0.0, 1.5))
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3(0, 0, 0), Vector3(2, 0, 0), Vector3(1, 3, 1)])
	var r2: Dictionary = T.foliage_uvs(arrays, "croix", 2.0, "x.glb, niveau 2")
	assert_false(r2["ok"])
	assert_string_contains(str(r2["error"]), "n'est pas une croix de plans verticaux")


func test_le_houppier_plein_suit_viewer_foliage_full_crown() -> void:
	var T = need(TT)
	var cfg := _config()
	assert_eq(str(cfg["foliage"]["full_crown"]), "ajoure", "mission 278 : houppier ajouré (« texture » : choix du 06/12/2026, houppier plein)")
	for kind in ["plein", "croix"]:
		var l: Dictionary = T.look(cfg, "foliage", "feuillu", kind)
		assert_true(l["textured"])
		assert_false(l["fill_transparent"], "%s ajouré : les vides de la texture sont découpés, pas remplis" % kind)
	cfg["foliage"]["full_crown"] = "texture"
	for kind in ["plein", "croix"]:
		assert_true(T.look(cfg, "foliage", "feuillu", kind)["fill_transparent"], "%s plein : les vides prennent la couleur de l'essence" % kind)
	assert_false(T.look(cfg, "foliage", "feuillu", "cartes")["fill_transparent"])
	cfg["foliage"]["full_crown"] = "couleur_unie"
	for kind in ["plein", "croix"]:
		assert_false(T.look(cfg, "foliage", "feuillu", kind)["textured"], "%s : couleur unie" % kind)
	assert_true(T.look(cfg, "foliage", "feuillu", "cartes")["textured"], "les cartes gardent leur texture")
	_refus("full_crown:", "    full_crown: \"bandes\"", "viewer.foliage.full_crown = « bandes » inconnu")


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
	# chaque arbre compté est dessiné une fois par niveau de détail : la somme des instances des MultiMesh d'arbres d'un niveau
	# égale stats["trees"] (un modèle dont les MultiMesh ne seraient pas créés, générique compris, ferait échouer ce test)
	var per_level := [0, 0, 0]
	var generic_seen := 0
	for n in v2.find_children("arbres_*", "MultiMeshInstance3D", true, false):
		var mi := n as MultiMeshInstance3D
		var k := int(str(mi.name).right(1))
		per_level[k] += mi.multimesh.instance_count
		if str(mi.name).contains("generique"):
			generic_seen += mi.multimesh.instance_count
	for k in range(3):
		assert_eq(per_level[k], v2.stats["trees"], "niveau %d : une instance par arbre compté" % k)
	assert_eq(generic_seen, 3 * v2.stats["generic_trees"], "les génériques sont dessinés aux trois niveaux")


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
