## Point d'entrée de la vue massif : `godot --path viewer-massif -- --zone <dossier> --x <X> --y <Y> --year <A> [--selftest]`.
## Lit les arguments, la configuration d'affichage, `massif/index.json`, bâtit la scène et affiche le bandeau de mentions.
## `--selftest` : même chargement et même ambiance (préréglage compris), sans entrée, sans bandeau ni rendu ; écrit une ligne
## `SELFTEST {json}` (blocs, arbres, génériques, brins d'herbe, semis, plafond atteint) et sort à 0. Codes de sortie :
## 2 arguments, 3 configuration, 4 zone ou année ou point, 5 modèles ou blocs. Un refus donne la cause en français (années disponibles, emprise), jamais l'année voisine.
## Mission 109 : ambiance de godot-forest-demo (render_settings.gd) au préréglage de viewer.render.quality ou de `--quality`
## (un nom inconnu : code 2 s'il vient de la ligne de commande, 3 s'il vient de config.yml) ; en Compatibility, « bas » et une
## ligne à l'écran qui dit ce qui n'est pas rendu.
extends Node

const Args := preload("res://scripts/viewer_args.gd")
const Config := preload("res://scripts/viewer_config.gd")
const Reader := preload("res://scripts/zone_reader.gd")
const View := preload("res://scripts/massif_view.gd")
const Banner := preload("res://scripts/banner.gd")
const Compass := preload("res://scripts/compass.gd")
const RenderSettings := preload("res://scripts/render_settings.gd")
const ShaftsController := preload("res://scripts/sun_shafts_controller.gd")
const TreeTextures := preload("res://scripts/tree_textures.gd")

var render_choice: Dictionary = {}
## Cause pour laquelle les rayons de soleil demandés par le préréglage ne sont pas rendus (dite au bandeau) ; vide sinon.
var shafts_error := ""


func _die(code: int, msg: String) -> void:
	printerr("viewer-massif : " + msg)
	get_tree().quit(code)


func _ready() -> void:
	var a := Args.parse(OS.get_cmdline_user_args())
	if not a["ok"]:
		_die(2, a["error"])
		return
	var cfg := Config.load_for_zone(a["zone"])
	if not cfg["ok"]:
		_die(3, cfg["error"])
		return
	render_choice = RenderSettings.resolve(cfg["data"]["render"], a["quality"], RenderingServer.get_current_rendering_method())
	if not render_choice["ok"]:
		_die(2 if a["quality"] != "" else 3, render_choice["error"])
		return
	var idx := Reader.read_index(a["zone"])
	if not idx["ok"]:
		_die(4, idx["error"])
		return
	var here := Reader.resolve(idx["data"], a["x"], a["y"], a["year"])
	if not here["ok"]:
		_die(4, here["error"])
		return
	var view: Node3D = View.new()
	view.name = "massif"
	add_child(view)
	var r: Dictionary = view.setup(a["zone"], idx["data"], cfg["data"], a["x"], a["y"], a["year"])
	if not r["ok"]:
		_die(5, r["error"])
		return
	view.wait_for_grass()
	# L'ambiance est bâtie avant la ligne SELFTEST : les comptes écrits sont ceux de la vue telle qu'elle s'affiche au préréglage
	# retenu (test_aspect_109 : mêmes comptes aux trois préréglages).
	if not _build_environment(view, cfg["data"]):
		return
	if a["selftest"]:
		var s: Dictionary = view.stats
		print("SELFTEST " + JSON.stringify({
			"blocks": s["blocks"], "trees": s["trees"], "generic_trees": s["generic_trees"], "cw_zero_trees": s["cw_zero_trees"], "non_cale_trees": s["non_cale_trees"],
			"grass_instances": s["grass_instances"], "seedlings": s["seedlings"], "seedling_generic_species": s["seedling_generic_species"], "truncated": s["truncated"], "seedlings_truncated": s["seedlings_truncated"],
		}))
		get_tree().quit(0)
		return
	_build_hud(view, a, here["block_id"], cfg["data"])


## Ambiance du préréglage retenu (render_choice) : environnement, exposition, soleil, ciel nuageux, rayons de soleil, anticrénelage,
## vent et herbe qui s'écarte devant la caméra. Toutes les valeurs viennent de config.yml (render_settings.gd).
func _build_environment(view: Node3D, cfg: Dictionary) -> bool:
	var render: Dictionary = cfg["render"]
	var preset: Dictionary = render_choice["preset"]
	var sky := RenderSettings.sky_material(render)
	if not sky["ok"]:
		_die(3, sky["error"])
		return false
	var we := WorldEnvironment.new()
	we.name = "ambiance"
	we.environment = RenderSettings.environment(render, preset, sky["material"], RenderingServer.get_current_rendering_method())
	we.camera_attributes = RenderSettings.camera_attributes(render, preset)
	view.add_child(we)
	var sun := RenderSettings.sun(render, preset, cfg["sun"])
	view.add_child(sun)
	if bool(preset["sun_shafts"]) and RenderingServer.get_rendering_device() != null:
		var shafts := Node.new()
		shafts.name = "rayons_de_soleil"
		shafts.set_script(ShaftsController)
		view.add_child(shafts)
		shafts.call("configure", we, sun, float(render["sun_shafts"]["distance_m"]), render["sun_shafts"])
		shafts_error = str(shafts.get("effect").get("init_error"))
	if RenderingServer.get_current_rendering_method() != RenderSettings.COMPATIBILITY_METHOD:   # FXAA : Forward+ et Mobile seuls (dit à l'écran)
		view.get_viewport().screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA if bool(preset["fxaa"]) else Viewport.SCREEN_SPACE_AA_DISABLED
	if bool(preset["grass_interaction"]):
		view.enable_grass_interaction()
	return true


## Étiquette de texte qui revient à la ligne : aucune ligne ne dépasse la largeur donnée par ses ancres (jamais coupée à droite).
static func wrap_label(label: Label) -> void:
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.clip_text = false


func _build_hud(view: Node3D, a: Dictionary, block_id: String, cfg: Dictionary) -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	var h: Dictionary = cfg["hud"]
	var margin := float(h["margin_px"])
	var north := float(h["north_size_px"])
	var top := Label.new()
	top.text = view.banner_text(block_id)
	wrap_label(top)
	top.anchor_right = 1.0
	top.offset_left = margin
	top.offset_right = -(north + 2.0 * margin)   # la flèche du nord occupe le coin haut droit
	top.offset_top = float(h["top_margin_px"])
	top.add_theme_font_size_override("font_size", int(h["title_font_size"]))
	top.add_theme_color_override("font_color", Color(str(h["title_color"])))
	top.add_theme_color_override("font_outline_color", Color(str(h["outline_color"])))
	top.add_theme_constant_override("outline_size", int(h["title_outline_px"]))
	layer.add_child(top)
	var compass := Control.new()
	compass.set_script(Compass)
	compass.anchor_left = 1.0
	compass.anchor_right = 1.0
	compass.offset_left = -(north + margin)
	compass.offset_right = -margin
	compass.offset_top = float(h["top_margin_px"])
	compass.offset_bottom = float(h["top_margin_px"]) + north
	compass.name = "nord"
	compass.call("configure", h, view.camera)
	layer.add_child(compass)
	var bottom := Label.new()
	bottom.name = "etat"
	wrap_label(bottom)
	bottom.add_theme_font_size_override("font_size", int(h["state_font_size"]))
	bottom.add_theme_color_override("font_outline_color", Color(str(h["outline_color"])))
	bottom.add_theme_constant_override("outline_size", int(h["state_outline_px"]))
	bottom.anchor_top = 1.0
	bottom.anchor_bottom = 1.0
	bottom.anchor_right = 1.0
	bottom.grow_vertical = Control.GROW_DIRECTION_BEGIN   # trop de lignes : le bandeau monte, il ne sort pas de l'écran
	bottom.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	bottom.offset_left = margin
	bottom.offset_right = -margin
	bottom.offset_top = -float(h["state_height_px"])
	var mention := str(cfg["mention"])
	var lines := [mention.substr(0, 1).to_upper() + mention.substr(1)]
	lines.append(quality_text(render_choice))
	lines.append(TreeTextures.banner_line())
	if shafts_error != "":
		lines.append(shafts_text(shafts_error))
	if view.stats["non_cale_trees"] > 0:
		lines.append(non_cale_text(view.non_cale_models, int(h["listed_models"])))
	if view.stats["cw_zero_trees"] > 0:
		lines.append("%d arbre(s) de largeur de houppier nulle (cw = 0) non dessiné(s)" % int(view.stats["cw_zero_trees"]))
	lines.append_array(view.notes)
	if view.seedling_message != "":
		lines.append(view.seedling_message)
	if view.grass_message != "":
		lines.append(view.grass_message)
	lines.append("Zone %s, année %d, bloc %s" % [view.zone, a["year"], block_id])
	bottom.text = "\n".join(lines)
	layer.add_child(bottom)


## Ligne d'écran du rendu : préréglage appliqué, et en Compatibility ce qui n'est pas rendu (render_settings.resolve).
static func quality_text(choice: Dictionary) -> String:
	if str(choice["message"]) != "":
		return str(choice["message"])
	return "Rendu : préréglage « %s »" % str(choice["name"])


## Ligne du bandeau quand l'effet des rayons de soleil ne peut pas dessiner (shader qui ne compile pas, pipeline absent).
static func shafts_text(error: String) -> String:
	return "Rayons de soleil non rendus : %s" % error


## « Non calé » d'après les extras `calage` des .glb chargés : arbres et modèles comptés, groupe jamais supposé. Les `listed`
## modèles qui portent le plus d'arbres sont nommés (à égalité, par nom) ; les autres sont dits « … et K autres ».
static func non_cale_text(models: Dictionary, listed: int) -> String:
	var names := models.keys()
	names.sort_custom(func(x, y): return int(models[x]) > int(models[y]) or (int(models[x]) == int(models[y]) and str(x) < str(y)))
	var total := 0
	for m in models:
		total += int(models[m])
	var text := "%d arbre(s) dépendent de %d modèle(s) non calé(s)" % [total, names.size()]
	var parts := []
	for i in range(mini(listed, names.size())):
		parts.append("%s (%d)" % [names[i], int(models[names[i]])])
	if parts.is_empty():
		return text
	text += " : " + ", ".join(parts)
	var rest := names.size() - parts.size()
	if rest > 0:
		text += " … et %d autre%s" % [rest, "s" if rest > 1 else ""]
	return text
