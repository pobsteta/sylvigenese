## Constantes d'affichage de la vue : bloc `viewer:` de config.yml (mission 068 ; décisions Q2 et Q4 du 26/11/2026 ; mission 077 :
## étendue, caméra, sol, soleil, textes à l'écran ; mission 085 : couleur du bois, flèche du nord, modèles nommés au bandeau ;
## mission 109 : ambiance et préréglages de rendu (viewer.render, contrôlés par render_settings.gd), vent (viewer.wind)).
## PROVISOIRE, « illustration, non mesurée » : seule l'apparence est là ; le nombre de brins suit le couvert du bloc et le
## nombre de semis suit sim/cells. Aucune valeur de repli : si config.yml est introuvable ou incomplet, la vue s'arrête
## et dit où elle a cherché. Lecteur minimal du sous-ensemble de YAML employé par ce bloc (cartes imbriquées par
## indentation, cartes en ligne `{a: b, c: d}`, nombres, booléens, chaînes entre guillemets).
extends RefCounted

const RenderSettings := preload("res://scripts/render_settings.gd")

const REQUIRED := [
	"provisoire", "mention", "view.radius_m",
	"camera.eye_height_m", "camera.fov_deg", "camera.far_m", "camera.speed_m_s", "camera.fast_factor", "camera.mouse_sensitivity", "camera.pitch_limit_rad", "camera.key_turn_rad_s",
	"ground.color", "sun.elevation_deg", "sun.azimuth_deg",
	"hud.title_font_size", "hud.title_color", "hud.state_font_size", "hud.title_outline_px", "hud.state_outline_px", "hud.outline_color", "hud.state_height_px", "hud.margin_px", "hud.top_margin_px", "hud.north_size_px", "hud.north_color", "hud.listed_models",
	"grass.radius_m", "grass.recenter_distance_m", "grass.max_instances", "grass.blade_height_m", "grass.blades_per_m2_at_full_cover", "grass.color",
	"grass.light_mode", "grass.alpha_scissor_threshold", "grass.backlight", "grass.scale_var", "grass.grass_strength", "grass.interactive_level_xz", "grass.interactive_level_y", "grass.interaction_texture_px", "grass.trample_radius_m",
	"seedlings.max_instances", "seedlings.generic_radius_over_height", "wood.color", "foliage.card_size_m", "foliage.color_by_group", "lod.fade_margin_m", "lod.chunk_m",
	"render.quality", "render.presets", "render.environment.background_energy", "render.environment.ambient_source", "render.environment.ambient_color", "render.environment.ambient_energy",
	"render.environment.ambient_sky_contribution", "render.environment.tonemap", "render.environment.tonemap_exposure", "render.environment.tonemap_white", "render.environment.agx_white", "render.environment.agx_contrast",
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
	var refus := RenderSettings.check(root)
	if refus != "":
		return {"ok": false, "error": refus, "data": {}}
	return {"ok": true, "error": "", "data": root, "source": ""}
