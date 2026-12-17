## Mission 109 (décision de Pascal du 06/12/2026 : « Tu peux copier le code de la démo ») : l'aspect de godot-forest-demo.
## Préréglages de rendu (lecture, refus d'un préréglage inconnu ou incomplet, Compatibility), matériau du vent sur les deux
## rôles de surface (bois et feuillage) en couleur unie, ciel nuageux tout entier posé depuis config.yml, herbe qui s'écarte
## devant la caméra, et comptes d'arbres inchangés quel que soit le préréglage.
extends "res://tests/support.gd"

const RS := "res://scripts/render_settings.gd"
const CONFIG := "res://scripts/viewer_config.gd"
const ARGS := "res://scripts/viewer_args.gd"
const VIEW := "res://scripts/massif_view.gd"
const MAIN := "res://scripts/main.gd"
const GI := "res://scripts/grass_interaction.gd"


func _texte_config() -> String:
	return FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://").path_join("../config.yml"))


func _config() -> Dictionary:
	var C = need(CONFIG)
	var r: Dictionary = C.parse_text(_texte_config())
	assert_true(r["ok"], str(r["error"]))
	return r["data"]


## Le texte de config.yml dont une ligne (unique) commençant par `debut` est remplacée par `ligne`.
func _config_modifiee(debut: String, ligne: String) -> String:
	var lignes := []
	var vues := 0
	for l in _texte_config().split("\n"):
		if l.strip_edges().begins_with(debut):
			vues += 1
			lignes.append(ligne)
		else:
			lignes.append(l)
	assert_eq(vues, 1, "« %s » est unique dans config.yml" % debut)
	return "\n".join(lignes)


func _ecrire(chemin: String, octets: PackedByteArray) -> void:
	DirAccess.make_dir_recursive_absolute(chemin.get_base_dir())
	var f := FileAccess.open(chemin, FileAccess.WRITE)
	f.store_buffer(octets)
	f.close()


func _selftest(zone: String, extra: Array = []) -> Dictionary:
	var out := []
	var args := ["--headless", "--path", ProjectSettings.globalize_path("res://"), "--", "--selftest", "--zone", zone, "--x", "700250", "--y", "6500250", "--year", "2022"]
	args.append_array(extra)
	var code := OS.execute(OS.get_executable_path(), PackedStringArray(args), out, true)
	var texte := ""
	for l in out:
		texte += str(l)
	var comptes := {}
	for ligne in texte.split("\n"):
		if ligne.begins_with("SELFTEST "):
			comptes = JSON.parse_string(ligne.substr(9))
	return {"code": code, "texte": texte, "comptes": comptes}


# --- préréglages ---------------------------------------------------------------------------------------------------

func test_les_trois_prereglages_sont_lus_avec_les_memes_cles() -> void:
	var R = need(RS)
	var cfg := _config()
	var presets: Dictionary = cfg["render"]["presets"]
	assert_eq(presets.keys().size(), 3)
	for nom in ["haut", "moyen", "bas"]:
		assert_true(presets.has(nom), nom)
		var cles: Array = presets[nom].keys()
		cles.sort()
		var attendues: Array = R.PRESET_KEYS.duplicate()
		attendues.sort()
		assert_eq(cles, attendues, "préréglage %s : les clés de PRESET_KEYS, ni plus ni moins" % nom)


## Mission 277 : « haut » est la démo SAUF SDFGI, qui rend l'image presque noire sur Quadro K5100M (Vulkan, Godot 4.6.3 ;
## capture : luminance moyenne 7 sur 255 avec SDFGI, 82 sans, zone m4_charge). Ce test verrouille ce choix : le remettre
## à true doit être décidé, pas glissé.
func test_haut_est_la_demo_sans_sdfgi_et_bas_coupe_sdfgi_ssil_et_le_brouillard_volumetrique() -> void:
	var cfg := _config()
	var haut: Dictionary = cfg["render"]["presets"]["haut"]
	var bas: Dictionary = cfg["render"]["presets"]["bas"]
	assert_false(bool(haut["sdfgi"]), "haut : SDFGI coupé (image noire mesurée sur Quadro K5100M, mission 277)")
	for k in ["ssil", "ssao", "volumetric_fog", "glow", "fog", "color_correction", "auto_exposure", "sun_shafts", "shadows"]:
		assert_true(bool(haut[k]), "haut (la démo) : %s" % k)
	for k in ["sdfgi", "ssil", "volumetric_fog"]:
		assert_false(bool(bas[k]), "bas : sans %s" % k)
	# le soleil de la démo (levels/test_biomes.tscn) : directional_shadow_mode = 1, soit deux découpes
	assert_eq(int(haut["shadow_splits"]), 2)


func test_le_prereglage_vient_de_config_ou_de_quality() -> void:
	var R = need(RS)
	var render: Dictionary = _config()["render"]
	var r: Dictionary = R.resolve(render, "", "forward_plus")
	assert_true(r["ok"], str(r["error"]))
	assert_eq(r["name"], str(render["quality"]), "sans --quality : viewer.render.quality")
	assert_eq(r["message"], "")
	for nom in ["haut", "moyen", "bas"]:
		var q: Dictionary = R.resolve(render, nom, "forward_plus")
		assert_true(q["ok"])
		assert_eq(q["name"], nom)
		assert_eq(q["preset"], render["presets"][nom])


func test_un_prereglage_inconnu_est_refuse() -> void:
	var R = need(RS)
	var render: Dictionary = _config()["render"]
	var r: Dictionary = R.resolve(render, "ultra", "forward_plus")
	assert_false(r["ok"], "jamais un préréglage voisin")
	assert_string_contains(str(r["error"]), "--quality")
	assert_string_contains(str(r["error"]), "ultra")
	assert_string_contains(str(r["error"]), "haut, moyen, bas")
	var C = need(CONFIG)
	var c: Dictionary = C.parse_text(_config_modifiee("quality:", "    quality: \"ultra\""))
	assert_false(c["ok"])
	assert_string_contains(str(c["error"]), "viewer.render.quality")


func test_un_prereglage_incomplet_ou_en_trop_est_refuse() -> void:
	var C = need(CONFIG)
	var texte := _texte_config()
	assert_true(texte.contains("moyen: {sdfgi: false, ssil: false, "))
	var r: Dictionary = C.parse_text(texte.replace("moyen: {sdfgi: false, ssil: false, ", "moyen: {sdfgi: false, "))
	assert_false(r["ok"], "un préréglage sans ssil est refusé")
	assert_string_contains(str(r["error"]), "viewer.render.presets.moyen.ssil manquant")
	r = C.parse_text(texte.replace("moyen: {sdfgi: false, ", "moyen: {sdfgi: false, rtx: true, "))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "viewer.render.presets.moyen.rtx : clé inconnue")
	r = C.parse_text(texte.replace("      bas: {", "      ultra: {sdfgi: false}\n      bas: {"))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "préréglage inconnu")
	r = C.parse_text(texte.replace("      bas: {sdfgi: false, ", "      bas: {sdfgi: \"non\", "))
	assert_false(r["ok"], "un interrupteur qui n'est pas un booléen est refusé")
	assert_string_contains(str(r["error"]), "viewer.render.presets.bas.sdfgi")
	var sans := []
	for l in texte.split("\n"):
		if not l.strip_edges().begins_with("bas: {"):
			sans.append(l)
	r = C.parse_text("\n".join(sans))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "viewer.render.presets.bas manquant")


func test_une_valeur_des_rayons_hors_bornes_est_refusee_pas_bornee() -> void:
	var C = need(CONFIG)
	var r: Dictionary = C.parse_text(_config_modifiee("decay:", "      decay: 1.5"))
	assert_false(r["ok"], "la démo bornait en silence (clampf) : ici, refus nommé")
	assert_string_contains(str(r["error"]), "viewer.render.sun_shafts.decay")


func test_une_cle_d_ambiance_absente_est_nommee() -> void:
	var C = need(CONFIG)
	for debut in ["tonemap_exposure:", "compatibility_tonemap_exposure:", "volumetric_fog_density:", "cloud_opacity:", "max_radius:", "angular_distance_deg:"]:
		var lignes := []
		for l in _texte_config().split("\n"):
			if not l.strip_edges().begins_with(debut):
				lignes.append(l)
		var r: Dictionary = C.parse_text("\n".join(lignes))
		assert_false(r["ok"], debut)
		assert_string_contains(str(r["error"]), debut.trim_suffix(":") + " manquant")


func test_compatibility_prend_bas_et_dit_ce_qu_il_ne_rend_pas() -> void:
	var R = need(RS)
	var render: Dictionary = _config()["render"]
	var r: Dictionary = R.resolve(render, "haut", "gl_compatibility")
	assert_true(r["ok"])
	assert_eq(r["name"], "bas")
	assert_eq(r["requested"], "haut")
	for mot in ["Compatibility", "« bas »", "« haut »", "SSIL", "brouillard volumétrique", "rayons de soleil"]:
		assert_string_contains(str(r["message"]), mot)
	var M = need(MAIN)
	assert_eq(M.quality_text(r), r["message"], "la ligne est dite à l'écran")
	assert_eq(M.quality_text(R.resolve(render, "moyen", "forward_plus")), "Rendu : préréglage « moyen »")


func test_quality_se_lit_sur_la_ligne_de_commande() -> void:
	var A = need(ARGS)
	var base := ["--zone", "z", "--x", "1", "--y", "2", "--year", "2022"]
	var r: Dictionary = A.parse(PackedStringArray(base))
	assert_true(r["ok"])
	assert_eq(r["quality"], "", "sans --quality : config.yml décide")
	r = A.parse(PackedStringArray(base + ["--quality", "bas"]))
	assert_true(r["ok"])
	assert_eq(r["quality"], "bas")
	r = A.parse(PackedStringArray(base + ["--quality"]))
	assert_false(r["ok"])
	assert_string_contains(str(r["error"]), "--quality")


func test_un_nom_inconnu_arrete_la_vue_code_2_par_la_commande_3_par_config() -> void:
	var r := _selftest(zone_path(), ["--quality", "ultra"])
	assert_eq(r["code"], 2, r["texte"])
	assert_string_contains(r["texte"], "ultra")
	var zone := ProjectSettings.globalize_path("user://zone_quality_inconnue")
	var src := zone_path()
	for f in ["massif/index.json", "massif/2022/t_700000_6500000.json", "zone.yml"]:
		_ecrire(zone + "/" + f, FileAccess.get_file_as_bytes(src + "/" + f))
	for f in DirAccess.get_files_at(src + "/assets/trees"):
		_ecrire(zone + "/assets/trees/" + f, FileAccess.get_file_as_bytes(src + "/assets/trees/" + f))
	_ecrire(zone + "/config.yml", _config_modifiee("quality:", "    quality: \"ultra\"").to_utf8_buffer())
	var c := _selftest(zone)
	assert_eq(c["code"], 3, c["texte"])
	assert_string_contains(c["texte"], "viewer.render.quality")


func test_les_comptes_d_arbres_ne_dependent_pas_du_prereglage() -> void:
	var ref := _selftest(zone_path())
	assert_eq(ref["code"], 0, ref["texte"])
	assert_gt(int(ref["comptes"].get("trees", 0)), 0)
	for nom in ["haut", "moyen", "bas"]:
		var r := _selftest(zone_path(), ["--quality", nom])
		assert_eq(r["code"], 0, r["texte"])
		assert_eq(r["comptes"], ref["comptes"], "préréglage %s : mêmes comptes (arbres, génériques, herbe, semis)" % nom)


## Les comptes et le bandeau sont relus avant et après la pose de l'ambiance, dans le même processus, pour chaque préréglage :
## une ambiance qui toucherait aux arbres (stats, texte du bandeau) fait échouer ce test (relecture de la PR #33).
func test_l_ambiance_ne_touche_ni_aux_comptes_ni_au_bandeau() -> void:
	var R = need(RS)
	var M = need(MAIN)
	var V = need(VIEW)
	var cfg := _config()
	var idx: Dictionary = need("res://scripts/zone_reader.gd").read_index(zone_path())
	for nom in ["haut", "moyen", "bas"]:
		var view: Node3D = V.new()
		add_child_autofree(view)
		var r: Dictionary = view.setup(zone_path(), idx["data"], cfg, 700250.0, 6500250.0, 2022)
		assert_true(r["ok"], str(r["error"]))
		view.wait_for_grass()
		var avant_stats: Dictionary = view.stats.duplicate(true)
		var avant_bandeau: String = view.banner_text("t_700000_6500000")
		var main: Node = M.new()
		main.render_choice = R.resolve(cfg["render"], nom, RenderingServer.get_current_rendering_method())
		assert_true(main.render_choice["ok"], str(main.render_choice["error"]))
		assert_true(main._build_environment(view, cfg), "préréglage %s : ambiance posée" % nom)
		main.free()
		assert_not_null(view.get_node_or_null("ambiance"), "préréglage %s : l'ambiance est bien dans la vue" % nom)
		assert_eq(view.stats, avant_stats, "préréglage %s : mêmes comptes avant et après l'ambiance" % nom)
		assert_eq(view.banner_text("t_700000_6500000"), avant_bandeau, "préréglage %s : même bandeau avant et après l'ambiance" % nom)
	get_viewport().screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED


# --- nombres lus dans config.yml (relecture de la PR #33) : type et bornes du schéma, jamais float("abc") = 0 en silence ---

func _refus_nombre(debut: String, ligne: String, attendu: String) -> void:
	var C = need(CONFIG)
	var r: Dictionary = C.parse_text(_config_modifiee(debut, ligne))
	assert_false(r["ok"], "%s doit être refusé" % ligne.strip_edges())
	assert_string_contains(str(r["error"]), attendu)


func test_un_decay_qui_n_est_pas_un_nombre_est_refuse() -> void:
	_refus_nombre("decay:", "      decay: abc", "viewer.render.sun_shafts.decay = « abc » : un nombre est exigé")


func test_une_densite_de_brouillard_en_mots_est_refusee() -> void:
	_refus_nombre("fog_density:", "      fog_density: dense", "viewer.render.environment.fog_density = « dense » : un nombre est exigé")


func test_un_rayon_d_herbe_ecartee_nul_est_refuse() -> void:
	_refus_nombre("trample_radius_m:", "    trample_radius_m: 0", "viewer.grass.trample_radius_m = « 0.0 » : strictement plus de 0 exigé")


func test_une_distance_des_rayons_negative_est_refusee() -> void:
	_refus_nombre("distance_m:", "      distance_m: -5", "viewer.render.sun_shafts.distance_m = « -5.0 » : strictement plus de 0 exigé")


func test_un_entier_attendu_qui_n_en_est_pas_un_est_refuse() -> void:
	_refus_nombre("max_instances: 200000", "    max_instances: 2.5", "viewer.grass.max_instances = « 2.5 » : un nombre entier est exigé")


func test_les_refus_de_nombre_arretent_la_vue_code_3() -> void:
	var zone := ProjectSettings.globalize_path("user://zone_nombre_refuse")
	var src := zone_path()
	for f in ["massif/index.json", "massif/2022/t_700000_6500000.json", "zone.yml"]:
		_ecrire(zone + "/" + f, FileAccess.get_file_as_bytes(src + "/" + f))
	for f in DirAccess.get_files_at(src + "/assets/trees"):
		_ecrire(zone + "/assets/trees/" + f, FileAccess.get_file_as_bytes(src + "/assets/trees/" + f))
	_ecrire(zone + "/config.yml", _config_modifiee("decay:", "      decay: abc").to_utf8_buffer())
	var c := _selftest(zone)
	assert_eq(c["code"], 3, c["texte"])
	assert_string_contains(c["texte"], "viewer.render.sun_shafts.decay")


# --- ambiance --------------------------------------------------------------------------------------------------------

func test_l_environnement_suit_le_prereglage_et_les_valeurs_de_config() -> void:
	var R = need(RS)
	var render: Dictionary = _config()["render"]
	var sky: Dictionary = R.sky_material(render)
	assert_true(sky["ok"], str(sky["error"]))
	var haut: Environment = R.environment(render, render["presets"]["haut"], sky["material"], "forward_plus")
	var bas: Environment = R.environment(render, render["presets"]["bas"], sky["material"], "forward_plus")
	assert_false(haut.sdfgi_enabled, "SDFGI coupé en haut (mission 277)")
	assert_true(haut.ssil_enabled and haut.volumetric_fog_enabled)
	assert_false(bas.sdfgi_enabled or bas.ssil_enabled or bas.volumetric_fog_enabled)
	assert_eq(haut.tonemap_mode, Environment.TONE_MAPPER_AGX)
	assert_almost_eq(haut.tonemap_exposure, float(render["environment"]["tonemap_exposure"]), 1e-6)
	# mission 110, réglage de la lumière : en Compatibility, l'exposition propre à ce rendu
	var compat: Environment = R.environment(render, render["presets"]["bas"], sky["material"], R.COMPATIBILITY_METHOD)
	assert_almost_eq(compat.tonemap_exposure, float(render["environment"]["compatibility_tonemap_exposure"]), 1e-6)
	var fp_bas: Environment = R.environment(render, render["presets"]["bas"], sky["material"], "forward_plus")
	assert_almost_eq(fp_bas.tonemap_exposure, float(render["environment"]["tonemap_exposure"]), 1e-6)
	assert_almost_eq(haut.fog_depth_end, float(render["environment"]["fog_depth_end_m"]), 1e-4)
	assert_true(haut.adjustment_color_correction is Texture3D, "la LUT lut3.png est une texture 3D")
	assert_not_null(R.camera_attributes(render, render["presets"]["haut"]))
	assert_null(R.camera_attributes(render, render["presets"]["bas"]), "bas : sans exposition automatique")


func test_le_soleil_garde_notre_orientation_et_prend_la_lumiere_de_la_demo() -> void:
	var R = need(RS)
	var cfg := _config()
	var light: DirectionalLight3D = R.sun(cfg["render"], cfg["render"]["presets"]["haut"], cfg["sun"])
	assert_almost_eq(light.rotation_degrees.x, -float(cfg["sun"]["elevation_deg"]), 1e-4)
	assert_almost_eq(light.rotation_degrees.y, float(cfg["sun"]["azimuth_deg"]), 1e-4)
	assert_true(light.shadow_enabled)
	assert_eq(light.directional_shadow_mode, DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS)
	assert_almost_eq(light.light_energy, float(cfg["render"]["sun"]["energy"]), 1e-6)
	light.free()


func test_toutes_les_uniforms_du_ciel_viennent_de_config() -> void:
	var R = need(RS)
	var render: Dictionary = _config()["render"]
	var sky: Dictionary = R.sky_material(render)
	assert_true(sky["ok"], str(sky["error"]))
	var m: ShaderMaterial = sky["material"]
	for u in R.SKY_SHADER.get_shader_uniform_list():
		assert_not_null(m.get_shader_parameter(u["name"]), "uniform %s posée" % u["name"])
	assert_almost_eq(float(m.get_shader_parameter("cloud_opacity")), float(render["sky"]["cloud_opacity"]), 1e-6)


# --- vent ------------------------------------------------------------------------------------------------------------

func test_le_vent_est_pose_sur_le_bois_et_le_feuillage() -> void:
	var R = need(RS)
	var V = need(VIEW)
	var L = need("res://scripts/tree_model_loader.gd")
	var view: Node3D = V.new()
	view.cfg = _config()
	add_child_autofree(view)
	var res: Dictionary = view._load_model(ProjectSettings.globalize_path(FIXTURES + "arbre_ecorce_feuillage.glb"))
	assert_true(res["ok"], str(res["error"]))
	view.paint_model(res)
	var mo: Dictionary = view.cfg["wind"]["motion"]
	for lv in res["levels"]:
		var mesh: Mesh = lv["mesh"]
		for s in range(2):
			var m := mesh.surface_get_material(s) as ShaderMaterial
			assert_not_null(m, "surface %d : matériau du vent" % s)
			assert_eq(m.shader, R.WIND_SHADER, "tree_wind.gdshader de la démo")
			assert_true(m.get_shader_parameter("use_albedo_texture"), "mission 110 : texture d'illustration de la famille")
			assert_almost_eq(float(m.get_shader_parameter("wind_strength")), float(mo["wind_strength"]), 1e-6)
			assert_almost_eq(float(m.get_shader_parameter("height_end")), float(mo["height_end_share"]) * float(res["height_m"]), 1e-4)
			for u in R.WIND_SHADER.get_shader_uniform_list():
				if not R.WIND_UNUSED_UNIFORMS.has(str(u["name"])):
					assert_not_null(m.get_shader_parameter(u["name"]), "uniform %s posée" % u["name"])
		assert_eq(mesh.surface_get_material(0).get_shader_parameter("albedo_color"), Color(str(view.cfg["wood"]["color"])))
		assert_eq(mesh.surface_get_material(1).get_shader_parameter("albedo_color"), Color("#4f7a32"))


func test_les_variables_globales_du_vent_viennent_de_config() -> void:
	var R = need(RS)
	var wind: Dictionary = _config()["wind"]
	var posees: Dictionary = R.set_wind_globals(wind)
	assert_eq(posees.keys(), ["gnd_wind_direction", "gnd_wind_speed", "gnd_wind_strength"])
	assert_eq(posees["gnd_wind_direction"], Vector2(float(wind["direction"]["x"]), float(wind["direction"]["z"])))
	assert_almost_eq(float(posees["gnd_wind_strength"]), float(wind["strength"]), 1e-6)
	assert_almost_eq(float(posees["gnd_wind_speed"]), float(wind["speed"]), 1e-6)
	var projet := read_text("res://project.godot")
	for nom in posees:
		assert_string_contains(projet, nom + "={", "déclarée dans [shader_globals]")


func test_les_globales_du_vent_de_l_herbe_viennent_de_config() -> void:
	var R = need(RS)
	var w: Dictionary = _config()["grass"]["wind"]
	var posees: Dictionary = R.set_grass_wind_globals(_config()["grass"])
	assert_eq(posees.keys(), ["sgt_wind_direction", "sgt_wind_strength", "sgt_wind_turbulence"])
	assert_eq(posees["sgt_wind_direction"], Vector3(float(w["direction"]["x"]), float(w["direction"]["up"]), float(w["direction"]["z"])))
	assert_almost_eq(float(posees["sgt_wind_strength"]), float(w["strength"]), 1e-6)
	assert_almost_eq(float(posees["sgt_wind_turbulence"]), float(w["turbulence"]), 1e-6)
	var projet := read_text("res://project.godot")
	for nom in posees:
		var bloc := projet.split(nom + "={", true, 1)[1].split("}", true, 1)[0]
		assert_false(bloc.contains("0.15") or bloc.contains("1, 0, 0") or bloc.contains("1.0"), "%s : valeur nulle dans project.godot, la vraie vient de config.yml" % nom)


# --- herbe -----------------------------------------------------------------------------------------------------------

func test_la_fenetre_de_l_herbe_est_celle_du_shader_copie() -> void:
	var G = need(GI)
	var inc := read_text("res://shaders/grass.gdshaderinc")
	assert_string_contains(inc, "NODE_POSITION_WORLD.x / %.1f" % G.GRASS_WINDOW_M)


func test_le_disque_d_herbe_ecartee_est_centre_sur_la_camera() -> void:
	var G = need(GI)
	var img: Image = G.trample_image(64, 10.0)
	var centre := img.get_pixel(32, 32)
	var mi_rayon := img.get_pixel(32 + 6, 32)   # 6 px de 50/64 m : environ 4,7 m, la moitié du rayon
	assert_lt(centre.r8 * 256 + centre.g8, G.MAX_16_BITS / 10, "au centre : herbe couchée")
	assert_lt(centre.r8 * 256 + centre.g8, mi_rayon.r8 * 256 + mi_rayon.g8, "la valeur croît en s'éloignant de la caméra")
	var bord := img.get_pixel(0, 0)
	assert_eq(bord.r8 * 256 + bord.g8, G.MAX_16_BITS, "loin de la caméra : herbe libre")


func test_les_cadres_de_la_chaine_ont_la_forme_de_ceux_de_la_demo() -> void:
	var G = need(GI)
	var m: Image = G.motion_frame_image(16)
	var n: Image = G.normal_frame_image(16)
	for img in [m, n]:
		assert_eq(img.get_pixel(8, 8).a8, 0, "intérieur transparent")
		for p in [Vector2i(0, 0), Vector2i(15, 7), Vector2i(7, 15), Vector2i(0, 9)]:
			assert_eq(img.get_pixel(p.x, p.y).a8, 255, "bord opaque d'une pixel")
		assert_eq(img.get_pixel(1, 1).a8, 0, "une seule pixel de bord")
	assert_eq([m.get_pixel(0, 0).r8, m.get_pixel(0, 0).g8, m.get_pixel(0, 0).b8], [255, 255, 0], "motion_frame.png : (255, 255, 0)")
	assert_eq([n.get_pixel(0, 0).r8, n.get_pixel(0, 0).g8, n.get_pixel(0, 0).b8], [128, 128, 0], "normal_frame.png : (128, 128, 0)")


func test_un_effet_des_rayons_sans_erreur_n_ajoute_rien_au_bandeau_et_une_erreur_s_y_lit() -> void:
	var M = need(MAIN)
	var E = need("res://scripts/sun_shafts_compositor_effect.gd")
	var e = E.new()
	if RenderingServer.get_rendering_device() == null:
		assert_eq(e.init_error, "", "sans RenderingDevice l'effet n'est pas posé (main.gd) et ne compile rien")
	else:
		assert_eq(e.init_error, "", "le shader GLSL de la démo compile")
	assert_eq(M.shafts_text("le shader des rayons de soleil ne compile pas : x"), "Rayons de soleil non rendus : le shader des rayons de soleil ne compile pas : x")


func test_l_herbe_interactive_remplit_les_textures_globales() -> void:
	var V = need(VIEW)
	var view: Node3D = V.new()
	add_child_autofree(view)
	var cfg := _config()
	var C = need("res://scripts/zone_reader.gd")
	var idx: Dictionary = C.read_index(zone_path())
	var r: Dictionary = view.setup(zone_path(), idx["data"], cfg, 700250.0, 6500250.0, 2022)
	assert_true(r["ok"], str(r["error"]))
	view.wait_for_grass()
	var gi: Node = view.enable_grass_interaction()
	assert_eq(gi.globals["sgt_motion_texture"], gi.motion.get_texture())
	assert_eq(gi.globals["sgt_normal_displacement"], gi.displacement.get_texture())
	var mf: Texture2D = gi._motion_material.get_shader_parameter("motion_frame")
	var nf: Texture2D = (gi.displacement.get_child(0) as ColorRect).material.get_shader_parameter("normal_frame")
	assert_not_null(mf, "motion_frame posé (relecture de la PR #33 : plus de valeur transparente par défaut)")
	assert_not_null(nf, "normal_frame posé")
	assert_eq(mf.get_width(), int(cfg["grass"]["interaction_texture_px"]))
	assert_true(bool(view._grass_material.get_shader_parameter("interactive_mode")))
	assert_eq(view.stats["trees"], 4, "les comptes ne bougent pas")
