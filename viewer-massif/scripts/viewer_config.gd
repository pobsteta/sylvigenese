## Constantes d'affichage de la vue : bloc `viewer:` de config.yml (mission 068 ; décisions Q2 et Q4 du 26/11/2026 ; mission 077 :
## étendue, caméra, sol, soleil, textes à l'écran ; mission 085 : couleur du bois, flèche du nord, modèles nommés au bandeau ;
## mission 109 : ambiance et préréglages de rendu (viewer.render, contrôlés par render_settings.gd), vent (viewer.wind)).
## PROVISOIRE, « illustration, non mesurée » : seule l'apparence est là ; le nombre de brins suit le couvert du bloc et le
## nombre de semis suit sim/cells. Aucune valeur de repli : si config.yml est introuvable ou incomplet, la vue s'arrête
## et dit où elle a cherché. Lecteur minimal du sous-ensemble de YAML employé par ce bloc (cartes imbriquées par
## indentation, cartes en ligne `{a: b, c: d}`, nombres, booléens, chaînes entre guillemets).
extends RefCounted

const RenderSettings := preload("res://scripts/render_settings.gd")
const TreeTextures := preload("res://scripts/tree_textures.gd")

const REQUIRED := [
	"provisoire", "mention", "view.radius_m",
	"camera.eye_height_m", "camera.fov_deg", "camera.far_m", "camera.speed_m_s", "camera.fast_factor", "camera.mouse_sensitivity", "camera.pitch_limit_rad", "camera.key_turn_rad_s",
	"ground.color", "ground.understory_radius_m", "ground.understory_min_height_m", "ground.understory_darkening", "sun.elevation_deg", "sun.azimuth_deg",
	"hud.title_font_size", "hud.title_color", "hud.state_font_size", "hud.title_outline_px", "hud.state_outline_px", "hud.outline_color", "hud.state_height_px", "hud.margin_px", "hud.top_margin_px", "hud.north_size_px", "hud.north_color", "hud.listed_models",
	"grass.radius_m", "grass.recenter_distance_m", "grass.max_instances", "grass.blade_height_m", "grass.blades_per_m2_at_full_cover", "grass.color",
	"grass.light_mode", "grass.alpha_scissor_threshold", "grass.backlight", "grass.scale_var", "grass.grass_strength", "grass.interactive_level_xz", "grass.interactive_level_y", "grass.interaction_texture_px", "grass.trample_radius_m", "grass.wind.direction.x", "grass.wind.direction.up", "grass.wind.direction.z", "grass.wind.strength", "grass.wind.turbulence",
	"seedlings.max_instances", "seedlings.generic_radius_over_height", "wood.color", "wood.texture.feuillu", "wood.texture.resineux", "wood.normal_texture.feuillu", "wood.normal_texture.resineux", "wood.normal_scale", "wood.tint_share", "wood.triplanar_scale_m", "wood.triplanar_sharpness", "foliage.card_size_m", "foliage.color_by_group", "foliage.texture.feuillu", "foliage.texture.resineux", "foliage.tint_share", "foliage.crown_triplanar_scale_m", "foliage.crown_triplanar_sharpness", "foliage.full_crown", "lod.fade_margin_m", "lod.chunk_m",
	"render.quality", "render.presets", "render.environment.background_energy", "render.environment.ambient_source", "render.environment.ambient_color", "render.environment.ambient_energy",
	"render.environment.ambient_sky_contribution", "render.environment.tonemap", "render.environment.tonemap_exposure", "render.environment.compatibility_tonemap_exposure", "render.environment.tonemap_white", "render.environment.agx_white", "render.environment.agx_contrast",
	"render.environment.ssao_light_affect", "render.environment.glow_intensity", "render.environment.glow_bloom", "render.environment.fog_mode", "render.environment.fog_light_color", "render.environment.fog_sun_scatter",
	"render.environment.fog_density", "render.environment.fog_sky_affect", "render.environment.fog_depth_curve", "render.environment.fog_depth_begin_m", "render.environment.fog_depth_end_m", "render.environment.volumetric_fog_density",
	"render.environment.volumetric_fog_albedo", "render.environment.volumetric_fog_gi_inject", "render.environment.volumetric_fog_anisotropy", "render.environment.volumetric_fog_length_m", "render.environment.volumetric_fog_detail_spread", "render.environment.volumetric_fog_ambient_inject",
	"render.environment.volumetric_fog_sky_affect", "render.environment.volumetric_fog_temporal_reprojection_amount", "render.environment.saturation", "render.environment.lut", "render.auto_exposure.scale", "render.auto_exposure.speed",
	"render.auto_exposure.min_sensitivity", "render.auto_exposure.max_sensitivity", "render.sun.color", "render.sun.energy", "render.sun.indirect_energy", "render.sun.volumetric_fog_energy",
	"render.sun.angular_distance_deg", "render.sun.sky_mode", "render.sky.panorama", "render.sky.panorama_uv_offset.u", "render.sky.panorama_uv_offset.v", "render.sky.panorama_energy",
	"render.sky.panorama_zenith_fade_start", "render.sky.panorama_zenith_fade_end", "render.sky.zenith_tint", "render.sky.cloud_scroll_a.u", "render.sky.cloud_scroll_a.v", "render.sky.cloud_scroll_b.u",
	"render.sky.cloud_scroll_b.v", "render.sky.cloud_scale_a.u", "render.sky.cloud_scale_a.v", "render.sky.cloud_scale_b.u", "render.sky.cloud_scale_b.v", "render.sky.cloud_density_a",
	"render.sky.cloud_density_b", "render.sky.cloud_softness", "render.sky.cloud_opacity", "render.sky.cloud_horizon_fade", "render.sky.cloud_top_fade", "render.sky.cloud_brightness",
	"render.sky.cloud_tint", "render.sky.cloud_plane_height", "render.sky.cloud_plane_curve", "render.sky.sun_disk_size", "render.sky.sun_disk_softness", "render.sky.sun_halo_size",
	"render.sky.sun_halo_strength", "render.sky.sun_cloud_occlusion", "render.sky.sun_energy_scale", "render.sky.cloud_noise_a.type", "render.sky.cloud_noise_a.seed", "render.sky.cloud_noise_a.frequency",
	"render.sky.cloud_noise_a.octaves", "render.sky.cloud_noise_a.width_px", "render.sky.cloud_noise_a.height_px", "render.sky.cloud_noise_a.seamless", "render.sky.cloud_noise_a.seamless_blend_skirt", "render.sky.cloud_noise_a.ramp_interpolation",
	"render.sky.cloud_noise_a.ramp_from", "render.sky.cloud_noise_a.ramp_to", "render.sky.cloud_noise_b.type", "render.sky.cloud_noise_b.seed", "render.sky.cloud_noise_b.frequency", "render.sky.cloud_noise_b.octaves",
	"render.sky.cloud_noise_b.width_px", "render.sky.cloud_noise_b.height_px", "render.sky.cloud_noise_b.seamless", "render.sky.cloud_noise_b.seamless_blend_skirt", "render.sky.cloud_noise_b.ramp_interpolation", "render.sky.cloud_noise_b.ramp_from",
	"render.sky.cloud_noise_b.ramp_to", "render.sun_shafts.color", "render.sun_shafts.density", "render.sun_shafts.bright_threshold", "render.sun_shafts.weight", "render.sun_shafts.decay",
	"render.sun_shafts.exposure", "render.sun_shafts.max_radius", "render.sun_shafts.distance_m", "wind.direction.x", "wind.direction.z", "wind.speed",
	"wind.strength", "wind.motion.wind_speed", "wind.motion.wind_strength", "wind.motion.trunk_strength", "wind.motion.branch_frequency", "wind.motion.detail_frequency",
	"wind.motion.height_start_share", "wind.motion.height_end_share", "wind.wood_surface.roughness", "wind.wood_surface.metallic_specular", "wind.wood_surface.alpha_scissor_threshold", "wind.wood_surface.backlight",
	"wind.wood_surface.sss_strength", "wind.foliage_surface.roughness", "wind.foliage_surface.metallic_specular", "wind.foliage_surface.alpha_scissor_threshold", "wind.foliage_surface.backlight", "wind.foliage_surface.sss_strength"]


## Nombres du bloc viewer : type et bornes, les mêmes que contracts/json/config.schema.json (contracts/tests/test_m6b_affichage.py
## vérifie que la table et le schéma disent la même chose). Une valeur qui n'est pas un nombre (« abc » lu comme chaîne, que
## float() changerait en 0 sans rien dire), un entier attendu qui n'en est pas un, une valeur hors bornes : refus nommé, code 3.
## Les préréglages (render.presets) sont contrôlés par render_settings.gd.
const NUMBERS := {
	"view.radius_m": {"type": "number", "exclusiveMinimum": 0},
	"camera.eye_height_m": {"type": "number", "exclusiveMinimum": 0},
	"camera.fov_deg": {"type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 180},
	"camera.far_m": {"type": "number", "exclusiveMinimum": 0},
	"camera.speed_m_s": {"type": "number", "exclusiveMinimum": 0},
	"camera.fast_factor": {"type": "number", "exclusiveMinimum": 0},
	"camera.mouse_sensitivity": {"type": "number", "exclusiveMinimum": 0},
	"camera.pitch_limit_rad": {"type": "number", "exclusiveMinimum": 0, "maximum": 1.5707963},
	"camera.key_turn_rad_s": {"type": "number", "exclusiveMinimum": 0},
	"sun.elevation_deg": {"type": "number", "minimum": 0, "maximum": 90},
	"sun.azimuth_deg": {"type": "number"},
	"ground.understory_radius_m": {"type": "number", "exclusiveMinimum": 0},
	"ground.understory_min_height_m": {"type": "number", "minimum": 0},
	"ground.understory_darkening": {"type": "number", "minimum": 0, "maximum": 1},
	"hud.title_font_size": {"type": "integer", "minimum": 1},
	"hud.state_font_size": {"type": "integer", "minimum": 1},
	"hud.title_outline_px": {"type": "integer", "minimum": 0},
	"hud.state_outline_px": {"type": "integer", "minimum": 0},
	"hud.state_height_px": {"type": "integer", "minimum": 1},
	"hud.margin_px": {"type": "integer", "minimum": 0},
	"hud.top_margin_px": {"type": "integer", "minimum": 0},
	"hud.north_size_px": {"type": "integer", "minimum": 1},
	"hud.listed_models": {"type": "integer", "minimum": 0},
	"grass.radius_m": {"type": "number", "exclusiveMinimum": 0},
	"grass.recenter_distance_m": {"type": "number", "exclusiveMinimum": 0},
	"grass.max_instances": {"type": "integer", "minimum": 1},
	"grass.blade_height_m": {"type": "number", "exclusiveMinimum": 0},
	"grass.blades_per_m2_at_full_cover": {"type": "number", "exclusiveMinimum": 0},
	"grass.light_mode": {"type": "integer", "minimum": 0},
	"grass.alpha_scissor_threshold": {"type": "number", "minimum": 0, "maximum": 1},
	"grass.scale_var": {"type": "number", "minimum": -1, "maximum": 1},
	"grass.grass_strength": {"type": "number", "minimum": 0, "maximum": 1},
	"grass.interactive_level_xz": {"type": "number", "minimum": 0},
	"grass.interactive_level_y": {"type": "number", "minimum": 0},
	"grass.interaction_texture_px": {"type": "integer", "minimum": 8},
	"grass.trample_radius_m": {"type": "number", "exclusiveMinimum": 0},
	"grass.wind.direction.x": {"type": "number"},
	"grass.wind.direction.up": {"type": "number"},
	"grass.wind.direction.z": {"type": "number"},
	"grass.wind.strength": {"type": "number", "minimum": 0},
	"grass.wind.turbulence": {"type": "number", "minimum": 0},
	"seedlings.max_instances": {"type": "integer", "minimum": 1},
	"seedlings.generic_radius_over_height": {"type": "number", "exclusiveMinimum": 0},
	"wood.normal_scale": {"type": "number", "minimum": 0},
	"wood.tint_share": {"type": "number", "minimum": 0, "maximum": 1},
	"wood.triplanar_scale_m": {"type": "number", "exclusiveMinimum": 0},
	"wood.triplanar_sharpness": {"type": "number", "minimum": 1},
	"foliage.card_size_m": {"type": "number", "exclusiveMinimum": 0},
	"foliage.tint_share": {"type": "number", "minimum": 0, "maximum": 1},
	"foliage.crown_triplanar_scale_m": {"type": "number", "exclusiveMinimum": 0},
	"foliage.crown_triplanar_sharpness": {"type": "number", "minimum": 1},
	"lod.fade_margin_m": {"type": "number", "minimum": 0},
	"lod.chunk_m": {"type": "number", "exclusiveMinimum": 0},
	"render.environment.background_energy": {"type": "number", "minimum": 0},
	"render.environment.ambient_energy": {"type": "number", "minimum": 0},
	"render.environment.ambient_sky_contribution": {"type": "number", "minimum": 0},
	"render.environment.tonemap_exposure": {"type": "number", "minimum": 0},
	"render.environment.compatibility_tonemap_exposure": {"type": "number", "minimum": 0},
	"render.environment.tonemap_white": {"type": "number", "minimum": 0},
	"render.environment.agx_white": {"type": "number", "minimum": 0},
	"render.environment.agx_contrast": {"type": "number", "minimum": 0},
	"render.environment.ssao_light_affect": {"type": "number", "minimum": 0},
	"render.environment.glow_intensity": {"type": "number", "minimum": 0},
	"render.environment.glow_bloom": {"type": "number", "minimum": 0},
	"render.environment.fog_sun_scatter": {"type": "number", "minimum": 0},
	"render.environment.fog_density": {"type": "number", "minimum": 0},
	"render.environment.fog_sky_affect": {"type": "number", "minimum": 0},
	"render.environment.fog_depth_curve": {"type": "number", "minimum": 0},
	"render.environment.fog_depth_begin_m": {"type": "number", "minimum": 0},
	"render.environment.fog_depth_end_m": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_density": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_gi_inject": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_anisotropy": {"type": "number", "minimum": -1, "maximum": 1},
	"render.environment.volumetric_fog_length_m": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_detail_spread": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_ambient_inject": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_sky_affect": {"type": "number", "minimum": 0},
	"render.environment.volumetric_fog_temporal_reprojection_amount": {"type": "number", "minimum": 0},
	"render.environment.saturation": {"type": "number", "minimum": 0},
	"render.auto_exposure.scale": {"type": "number", "minimum": 0},
	"render.auto_exposure.speed": {"type": "number", "minimum": 0},
	"render.auto_exposure.min_sensitivity": {"type": "number", "minimum": 0},
	"render.auto_exposure.max_sensitivity": {"type": "number", "minimum": 0},
	"render.sun.energy": {"type": "number", "minimum": 0},
	"render.sun.indirect_energy": {"type": "number", "minimum": 0},
	"render.sun.volumetric_fog_energy": {"type": "number", "minimum": 0},
	"render.sun.angular_distance_deg": {"type": "number", "minimum": 0},
	"render.sky.panorama_uv_offset.u": {"type": "number"},
	"render.sky.panorama_uv_offset.v": {"type": "number"},
	"render.sky.panorama_energy": {"type": "number", "minimum": 0},
	"render.sky.panorama_zenith_fade_start": {"type": "number", "minimum": 0},
	"render.sky.panorama_zenith_fade_end": {"type": "number", "minimum": 0},
	"render.sky.cloud_scroll_a.u": {"type": "number"},
	"render.sky.cloud_scroll_a.v": {"type": "number"},
	"render.sky.cloud_scroll_b.u": {"type": "number"},
	"render.sky.cloud_scroll_b.v": {"type": "number"},
	"render.sky.cloud_scale_a.u": {"type": "number"},
	"render.sky.cloud_scale_a.v": {"type": "number"},
	"render.sky.cloud_scale_b.u": {"type": "number"},
	"render.sky.cloud_scale_b.v": {"type": "number"},
	"render.sky.cloud_density_a": {"type": "number", "minimum": 0},
	"render.sky.cloud_density_b": {"type": "number", "minimum": 0},
	"render.sky.cloud_softness": {"type": "number", "minimum": 0},
	"render.sky.cloud_opacity": {"type": "number", "minimum": 0},
	"render.sky.cloud_horizon_fade": {"type": "number", "minimum": 0},
	"render.sky.cloud_top_fade": {"type": "number", "minimum": 0},
	"render.sky.cloud_brightness": {"type": "number", "minimum": 0},
	"render.sky.cloud_plane_height": {"type": "number", "minimum": 0},
	"render.sky.cloud_plane_curve": {"type": "number", "minimum": 0},
	"render.sky.sun_disk_size": {"type": "number", "minimum": 0},
	"render.sky.sun_disk_softness": {"type": "number", "minimum": 0},
	"render.sky.sun_halo_size": {"type": "number", "minimum": 0},
	"render.sky.sun_halo_strength": {"type": "number", "minimum": 0},
	"render.sky.sun_cloud_occlusion": {"type": "number", "minimum": 0},
	"render.sky.sun_energy_scale": {"type": "number", "minimum": 0},
	"render.sky.cloud_noise_a.seed": {"type": "integer"},
	"render.sky.cloud_noise_a.frequency": {"type": "number", "exclusiveMinimum": 0},
	"render.sky.cloud_noise_a.octaves": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_a.width_px": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_a.height_px": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_a.seamless_blend_skirt": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sky.cloud_noise_a.ramp_from": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sky.cloud_noise_a.ramp_to": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sky.cloud_noise_b.seed": {"type": "integer"},
	"render.sky.cloud_noise_b.frequency": {"type": "number", "exclusiveMinimum": 0},
	"render.sky.cloud_noise_b.octaves": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_b.width_px": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_b.height_px": {"type": "integer", "minimum": 1},
	"render.sky.cloud_noise_b.seamless_blend_skirt": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sky.cloud_noise_b.ramp_from": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sky.cloud_noise_b.ramp_to": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sun_shafts.density": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sun_shafts.bright_threshold": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sun_shafts.weight": {"type": "number", "minimum": 0},
	"render.sun_shafts.decay": {"type": "number", "minimum": 0, "maximum": 1},
	"render.sun_shafts.exposure": {"type": "number", "minimum": 0},
	"render.sun_shafts.max_radius": {"type": "number", "minimum": 0},
	"render.sun_shafts.distance_m": {"type": "number", "exclusiveMinimum": 0},
	"wind.direction.x": {"type": "number"},
	"wind.direction.z": {"type": "number"},
	"wind.speed": {"type": "number", "minimum": 0},
	"wind.strength": {"type": "number", "minimum": 0},
	"wind.motion.wind_speed": {"type": "number", "minimum": 0},
	"wind.motion.wind_strength": {"type": "number", "minimum": 0},
	"wind.motion.trunk_strength": {"type": "number", "minimum": 0},
	"wind.motion.branch_frequency": {"type": "number", "exclusiveMinimum": 0},
	"wind.motion.detail_frequency": {"type": "number", "exclusiveMinimum": 0},
	"wind.motion.height_start_share": {"type": "number"},
	"wind.motion.height_end_share": {"type": "number"},
	"wind.wood_surface.roughness": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.wood_surface.metallic_specular": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.wood_surface.alpha_scissor_threshold": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.wood_surface.sss_strength": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.foliage_surface.roughness": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.foliage_surface.metallic_specular": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.foliage_surface.alpha_scissor_threshold": {"type": "number", "minimum": 0, "maximum": 1},
	"wind.foliage_surface.sss_strength": {"type": "number", "minimum": 0, "maximum": 1}
}


static func candidates(zone_dir: String) -> Array:
	var out := [zone_dir.path_join("config.yml"), zone_dir.path_join("../../config.yml"), "config.yml"]
	out.append(ProjectSettings.globalize_path("res://").path_join("../config.yml"))
	out.append(OS.get_executable_path().get_base_dir().path_join("config.yml"))
	return out


static func load_for_zone(zone_dir: String) -> Dictionary:
	var tried := []
	for p in candidates(zone_dir):
		if FileAccess.file_exists(p):
			var r := parse_text(FileAccess.get_file_as_string(p))
			if not r["ok"]:
				r["error"] = "%s : %s" % [p, r["error"]]
			else:
				r["source"] = p
			return r
		tried.append(p)
	return {"ok": false, "error": "config.yml introuvable (bloc viewer des constantes d'affichage) ; cherché dans : " + ", ".join(tried), "data": {}}


## Valeur sans le commentaire de fin de ligne (« # … » hors des guillemets) : `20000   # plafond` vaut `20000`.
static func _strip_comment(s: String) -> String:
	var quoted := false
	for i in range(s.length()):
		var c := s.substr(i, 1)
		if c == "\"":
			quoted = not quoted
		elif c == "#" and not quoted:
			return s.substr(0, i).strip_edges()
	return s.strip_edges()


static func _scalar(s: String) -> Variant:
	s = s.strip_edges()
	if s.length() >= 2 and s.begins_with("\"") and s.ends_with("\""):
		return s.substr(1, s.length() - 2)
	if s == "true":
		return true
	if s == "false":
		return false
	if s.is_valid_float():
		return float(s)
	return s


static func _inline_map(s: String) -> Dictionary:
	var out := {}
	for part in s.substr(1, s.length() - 2).split(","):
		var kv := part.split(":", true, 1)
		if kv.size() == 2:
			out[kv[0].strip_edges()] = _scalar(kv[1])
	return out


static func parse_text(text: String) -> Dictionary:
	var lines := text.split("\n")
	var start := -1
	for i in range(lines.size()):
		if lines[i].begins_with("viewer:"):
			start = i
			break
	if start < 0:
		return {"ok": false, "error": "bloc « viewer: » absent", "data": {}}
	var root := {}
	var stack := [{"indent": -1, "map": root}]
	for i in range(start + 1, lines.size()):
		var raw := lines[i]
		var stripped := raw.strip_edges()
		if stripped == "" or stripped.begins_with("#"):
			continue
		var indent := raw.length() - raw.lstrip(" ").length()
		if indent == 0:
			break
		while stack.size() > 1 and stack[-1]["indent"] >= indent:
			stack.pop_back()
		var kv := stripped.split(":", true, 1)
		if kv.size() != 2:
			return {"ok": false, "error": "ligne illisible dans le bloc viewer : " + stripped, "data": {}}
		var key := kv[0].strip_edges()
		var val := _strip_comment(kv[1])
		var cur: Dictionary = stack[-1]["map"]
		if val == "":
			var sub := {}
			cur[key] = sub
			stack.append({"indent": indent, "map": sub})
		elif val.begins_with("{") and val.ends_with("}"):
			cur[key] = _inline_map(val)
		else:
			cur[key] = _scalar(val)
	for path in REQUIRED:
		var node = root
		for part in path.split("."):
			if typeof(node) != TYPE_DICTIONARY or not node.has(part):
				return {"ok": false, "error": "viewer.%s manquant" % path, "data": {}}
			node = node[part]
	var refus := check_numbers(root)
	if refus != "":
		return {"ok": false, "error": refus, "data": {}}
	refus = RenderSettings.check(root)
	if refus != "":
		return {"ok": false, "error": refus, "data": {}}
	refus = TreeTextures.check(root)
	if refus != "":
		return {"ok": false, "error": refus, "data": {}}
	return {"ok": true, "error": "", "data": root, "source": ""}


## Contrôle des nombres de NUMBERS dans `root` (bloc viewer déjà lu, clés exigées présentes) : chaîne vide, ou la première cause.
static func check_numbers(root: Dictionary) -> String:
	for path in NUMBERS:
		var node = root
		for part in path.split("."):
			node = node[part]
		var rule: Dictionary = NUMBERS[path]
		var where := "viewer.%s = « %s »" % [path, str(node)]
		if typeof(node) != TYPE_FLOAT:
			return "%s : un nombre est exigé" % where
		var v := float(node)
		if rule["type"] == "integer" and float(int(v)) != v:
			return "%s : un nombre entier est exigé" % where
		if rule.has("minimum") and not v >= float(rule["minimum"]):
			return "%s : au moins %s exigé" % [where, str(rule["minimum"])]
		if rule.has("exclusiveMinimum") and not v > float(rule["exclusiveMinimum"]):
			return "%s : strictement plus de %s exigé" % [where, str(rule["exclusiveMinimum"])]
		if rule.has("maximum") and not v <= float(rule["maximum"]):
			return "%s : au plus %s exigé" % [where, str(rule["maximum"])]
		if rule.has("exclusiveMaximum") and not v < float(rule["exclusiveMaximum"]):
			return "%s : strictement moins de %s exigé" % [where, str(rule["exclusiveMaximum"])]
	return ""
