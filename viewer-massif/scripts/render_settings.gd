## Ambiance de la vue massif (BRIEF §10, apparence ; mission 109) : lumière, ombres, ciel nuageux, brouillard, rendu des
## couleurs (AgX, LUT), vent des arbres, préréglages de qualité. Les valeurs sont celles de godot-forest-demo (GamesNotDeveloped,
## commit 623212f, CC BY 4.0 : materials/environment.tres, le soleil de levels/test_biomes.tscn, scenery/materials/
## M_layered_cloud_sky.tres et ses deux bruits, le CompositorEffect des rayons de soleil, les matériaux du bouleau), recopiées
## dans config.yml (bloc viewer.render et viewer.wind) : aucune n'est écrite ici et aucune ressource .tres de la démo n'est
## reprise. Le soleil garde notre orientation (viewer.sun). Tout est de l'affichage : « illustration, non mesurée ».
##
## Préréglages : viewer.render.presets.{haut, moyen, bas}, mêmes clés (PRESET_KEYS) ; « haut » = la démo. Le préréglage se
## choisit par viewer.render.quality ou par --quality. Le rendu Compatibility prend « bas » et dit à l'écran ce qu'il ne sait
## pas rendre. Un préréglage inconnu ou incomplet, une valeur hors bornes : erreur nommée, jamais de valeur de repli.
extends RefCounted

const SKY_SHADER := preload("res://shaders/layered_cloud_sky.gdshader")
const WIND_SHADER := preload("res://shaders/tree_wind.gdshader")

## Les trois préréglages exigés par la mission 109.
const PRESET_NAMES := ["haut", "moyen", "bas"]
## Clés d'un préréglage : interrupteurs (booléens) puis réglages chiffrés des ombres.
const PRESET_SWITCHES := ["sdfgi", "ssil", "ssao", "volumetric_fog", "fog", "glow", "color_correction", "auto_exposure", "sun_shafts", "shadows", "grass_interaction", "fxaa"]
const PRESET_KEYS := ["sdfgi", "ssil", "ssao", "volumetric_fog", "fog", "glow", "color_correction", "auto_exposure", "sun_shafts", "shadows", "grass_interaction", "fxaa", "shadow_splits", "shadow_max_distance_m"]
## Préréglage imposé au rendu Compatibility (fiche de la mission 109).
const COMPATIBILITY_PRESET := "bas"
const COMPATIBILITY_METHOD := "gl_compatibility"
## Ce que le rendu Compatibility de Godot 4.6 ne rend pas, parmi nos interrupteurs : effets du seul Forward+ (SDFGI, SSIL,
## SSAO, brouillard volumétrique), exposition automatique, anticrénelage d'écran FXAA (Godot : « Screen-space AA is only
## available when using the Forward+ or Mobile renderer ») et effets de compositeur (les rayons de soleil passent par le
## RenderingDevice, absent en Compatibility).
const COMPATIBILITY_UNSUPPORTED := {
	"sdfgi": "SDFGI (lumière indirecte)", "ssil": "SSIL (lumière indirecte d'écran)", "ssao": "SSAO (ombrage de contact)",
	"volumetric_fog": "brouillard volumétrique", "auto_exposure": "exposition automatique", "sun_shafts": "rayons de soleil",
	"fxaa": "anticrénelage FXAA",
}
## Ce que Compatibility ne rend jamais, quel que soit le préréglage : la diffusion sous la surface (SSS_STRENGTH) écrite par
## tree_wind.gdshader (Godot : « Subsurface scattering is only available when using the Forward+ renderer »).
const COMPATIBILITY_ALWAYS_LOST := ["diffusion sous la surface (SSS) du bois et du feuillage"]
const TONEMAPS := {"linear": Environment.TONE_MAPPER_LINEAR, "reinhard": Environment.TONE_MAPPER_REINHARDT, "filmic": Environment.TONE_MAPPER_FILMIC, "aces": Environment.TONE_MAPPER_ACES, "agx": Environment.TONE_MAPPER_AGX}
const AMBIENT_SOURCES := {"background": Environment.AMBIENT_SOURCE_BG, "disabled": Environment.AMBIENT_SOURCE_DISABLED, "color": Environment.AMBIENT_SOURCE_COLOR, "sky": Environment.AMBIENT_SOURCE_SKY}
const FOG_MODES := {"exponential": Environment.FOG_MODE_EXPONENTIAL, "depth": Environment.FOG_MODE_DEPTH}
const SKY_MODES := {"light_and_sky": DirectionalLight3D.SKY_MODE_LIGHT_AND_SKY, "light_only": DirectionalLight3D.SKY_MODE_LIGHT_ONLY, "sky_only": DirectionalLight3D.SKY_MODE_SKY_ONLY}
const SHADOW_SPLITS := {1: DirectionalLight3D.SHADOW_ORTHOGONAL, 2: DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS, 4: DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS}
const NOISE_TYPES := {"simplex": FastNoiseLite.TYPE_SIMPLEX, "simplex_smooth": FastNoiseLite.TYPE_SIMPLEX_SMOOTH, "cellular": FastNoiseLite.TYPE_CELLULAR, "perlin": FastNoiseLite.TYPE_PERLIN, "value_cubic": FastNoiseLite.TYPE_VALUE_CUBIC, "value": FastNoiseLite.TYPE_VALUE}
const RAMP_INTERPOLATIONS := {"linear": Gradient.GRADIENT_INTERPOLATE_LINEAR, "constant": Gradient.GRADIENT_INTERPOLATE_CONSTANT, "cubic": Gradient.GRADIENT_INTERPOLATE_CUBIC}
## Uniforms de tree_wind.gdshader que la vue ne pose pas : texture de rugosité (use_roughness_texture = false : rugosité unie
## de viewer.wind). Mission 110 : le feuillage n'a pas de normale propre ; il reçoit une normale plate (use_normal_texture faux).
const WIND_UNUSED_UNIFORMS := ["roughness_texture", "roughness_texture_channel"]
static var _flat_normal: ImageTexture


static func _enum_error(where: String, value, allowed: Dictionary) -> String:
	if allowed.has(value):
		return ""
	return "%s = « %s » inconnu (attendu : %s)" % [where, str(value), ", ".join(allowed.keys().map(func(k): return str(k)))]


static func _color_error(where: String, value) -> String:
	if typeof(value) == TYPE_STRING and str(value).begins_with("#") and Color.html_is_valid(str(value)):
		return ""
	return "%s = « %s » : une couleur #rrggbb est exigée" % [where, str(value)]


## Contrôle du bloc viewer.render (et viewer.wind) déjà présent dans `root` : chaîne vide si tout va bien, sinon la cause.
## Appelé par viewer_config.gd après le contrôle des clés exigées et des nombres (viewer_config.NUMBERS : type et bornes du
## schéma, dont celles que l'effet des rayons de soleil appliquait en silence par clampf et maxf dans la démo) : un préréglage
## incomplet ou inconnu arrête la vue (code 3).
static func check(root: Dictionary) -> String:
	var render: Dictionary = root["render"]
	var presets = render["presets"]
	if typeof(presets) != TYPE_DICTIONARY:
		return "viewer.render.presets : une carte de préréglages est exigée"
	for name in presets:
		if not PRESET_NAMES.has(str(name)):
			return "viewer.render.presets.%s : préréglage inconnu (attendus : %s)" % [name, ", ".join(PRESET_NAMES)]
	for name in PRESET_NAMES:
		if not presets.has(name):
			return "viewer.render.presets.%s manquant (trois préréglages exigés : %s)" % [name, ", ".join(PRESET_NAMES)]
		var p = presets[name]
		if typeof(p) != TYPE_DICTIONARY:
			return "viewer.render.presets.%s : une carte de réglages est exigée" % name
		for k in PRESET_KEYS:
			if not p.has(k):
				return "viewer.render.presets.%s.%s manquant (préréglage incomplet)" % [name, k]
		for k in p:
			if not PRESET_KEYS.has(str(k)):
				return "viewer.render.presets.%s.%s : clé inconnue" % [name, k]
		for k in PRESET_SWITCHES:
			if typeof(p[k]) != TYPE_BOOL:
				return "viewer.render.presets.%s.%s = « %s » : true ou false exigé" % [name, k, str(p[k])]
		if typeof(p["shadow_splits"]) != TYPE_FLOAT or float(int(p["shadow_splits"])) != float(p["shadow_splits"]) or not SHADOW_SPLITS.has(int(p["shadow_splits"])):
			return "viewer.render.presets.%s.shadow_splits = « %s » : 1, 2 ou 4 découpes" % [name, str(p["shadow_splits"])]
		if typeof(p["shadow_max_distance_m"]) != TYPE_FLOAT or not float(p["shadow_max_distance_m"]) > 0.0:
			return "viewer.render.presets.%s.shadow_max_distance_m = « %s » : un nombre strictement positif est exigé" % [name, str(p["shadow_max_distance_m"])]
	if not PRESET_NAMES.has(str(render["quality"])):
		return "viewer.render.quality = « %s » : préréglage inconnu (attendus : %s)" % [str(render["quality"]), ", ".join(PRESET_NAMES)]
	var env: Dictionary = render["environment"]
	for e in [_enum_error("viewer.render.environment.tonemap", env["tonemap"], TONEMAPS),
			_enum_error("viewer.render.environment.ambient_source", env["ambient_source"], AMBIENT_SOURCES),
			_enum_error("viewer.render.environment.fog_mode", env["fog_mode"], FOG_MODES),
			_enum_error("viewer.render.sun.sky_mode", render["sun"]["sky_mode"], SKY_MODES),
			_color_error("viewer.render.environment.ambient_color", env["ambient_color"]),
			_color_error("viewer.render.environment.fog_light_color", env["fog_light_color"]),
			_color_error("viewer.render.environment.volumetric_fog_albedo", env["volumetric_fog_albedo"]),
			_color_error("viewer.render.sun.color", render["sun"]["color"]),
			_color_error("viewer.render.sky.zenith_tint", render["sky"]["zenith_tint"]),
			_color_error("viewer.render.sky.cloud_tint", render["sky"]["cloud_tint"]),
			_color_error("viewer.render.sun_shafts.color", render["sun_shafts"]["color"])]:
		if e != "":
			return e
	for n in ["cloud_noise_a", "cloud_noise_b"]:
		var nz: Dictionary = render["sky"][n]
		for e in [_enum_error("viewer.render.sky.%s.type" % n, nz["type"], NOISE_TYPES), _enum_error("viewer.render.sky.%s.ramp_interpolation" % n, nz["ramp_interpolation"], RAMP_INTERPOLATIONS)]:
			if e != "":
				return e
	for res_key in ["panorama"]:
		if not ResourceLoader.exists(str(render["sky"][res_key])):
			return "viewer.render.sky.%s = « %s » : ressource introuvable" % [res_key, str(render["sky"][res_key])]
	if not ResourceLoader.exists(str(env["lut"])):
		return "viewer.render.environment.lut = « %s » : ressource introuvable" % str(env["lut"])
	var wind: Dictionary = root["wind"]
	for role in ["wood_surface", "foliage_surface"]:
		var e := _color_error("viewer.wind.%s.backlight" % role, wind[role]["backlight"])
		if e != "":
			return e
	if not float(wind["motion"]["height_end_share"]) > float(wind["motion"]["height_start_share"]):
		return "viewer.wind.motion : height_end_share doit dépasser height_start_share"
	return ""


## Préréglage à appliquer : {ok, error, requested, name, preset, message}. `requested` : valeur de --quality (chaîne vide
## sinon : viewer.render.quality). `method` : méthode de rendu en cours (RenderingServer.get_current_rendering_method()).
## En Compatibility, « bas » est appliqué et `message` dit ce qui n'est pas rendu ; sinon `message` est vide.
static func resolve(render: Dictionary, requested: String, method: String) -> Dictionary:
	var asked := requested if requested != "" else str(render["quality"])
	if not render["presets"].has(asked):
		var source := "--quality" if requested != "" else "viewer.render.quality"
		return {"ok": false, "error": "%s = « %s » : préréglage inconnu (attendus : %s)" % [source, asked, ", ".join(PRESET_NAMES)], "requested": asked, "name": "", "preset": {}, "message": ""}
	var name := asked
	var message := ""
	if method == COMPATIBILITY_METHOD:
		name = COMPATIBILITY_PRESET
		var lost := []
		for k in COMPATIBILITY_UNSUPPORTED:
			if bool(render["presets"][asked][k]) or bool(render["presets"][name][k]):
				lost.append(COMPATIBILITY_UNSUPPORTED[k])
		lost.append_array(COMPATIBILITY_ALWAYS_LOST)
		message = "Rendu Compatibility : préréglage « %s » appliqué (demandé : « %s ») ; non rendus : %s" % [name, asked, ", ".join(lost)]
	return {"ok": true, "error": "", "requested": asked, "name": name, "preset": render["presets"][name], "message": message}


static func _noise_texture(n: Dictionary) -> NoiseTexture2D:
	var noise := FastNoiseLite.new()
	noise.noise_type = NOISE_TYPES[n["type"]]
	noise.seed = int(n["seed"])
	noise.frequency = float(n["frequency"])
	noise.fractal_octaves = int(n["octaves"])
	var ramp := Gradient.new()
	ramp.interpolation_mode = RAMP_INTERPOLATIONS[n["ramp_interpolation"]]
	ramp.offsets = PackedFloat32Array([float(n["ramp_from"]), float(n["ramp_to"])])
	var tex := NoiseTexture2D.new()
	tex.width = int(n["width_px"])
	tex.height = int(n["height_px"])
	tex.noise = noise
	tex.color_ramp = ramp
	tex.seamless = bool(n["seamless"])
	tex.seamless_blend_skirt = float(n["seamless_blend_skirt"])
	return tex


## Vecteur de texture {u, v} de config.yml.
static func _vec2(m: Dictionary) -> Vector2:
	return Vector2(float(m["u"]), float(m["v"]))


## Matériau du ciel nuageux : toutes les uniforms de layered_cloud_sky.gdshader viennent de viewer.render.sky ; une uniform
## laissée à la valeur écrite dans le shader est une erreur (la vue ne l'utilise pas en silence). {ok, error, material}.
static func sky_material(render: Dictionary) -> Dictionary:
	var s: Dictionary = render["sky"]
	var m := ShaderMaterial.new()
	m.shader = SKY_SHADER
	var values := {
		"panorama_tex": load(str(s["panorama"])),
		"cloud_tex_a": _noise_texture(s["cloud_noise_a"]),
		"cloud_tex_b": _noise_texture(s["cloud_noise_b"]),
		"panorama_uv_offset": _vec2(s["panorama_uv_offset"]),
		"zenith_tint": Color(str(s["zenith_tint"])),
		"cloud_tint": Color(str(s["cloud_tint"])),
		"cloud_scroll_a": _vec2(s["cloud_scroll_a"]),
		"cloud_scroll_b": _vec2(s["cloud_scroll_b"]),
		"cloud_scale_a": _vec2(s["cloud_scale_a"]),
		"cloud_scale_b": _vec2(s["cloud_scale_b"]),
	}
	for k in ["panorama_energy", "panorama_zenith_fade_start", "panorama_zenith_fade_end", "cloud_density_a", "cloud_density_b",
			"cloud_softness", "cloud_opacity", "cloud_horizon_fade", "cloud_top_fade", "cloud_brightness", "cloud_plane_height",
			"cloud_plane_curve", "sun_disk_size", "sun_disk_softness", "sun_halo_size", "sun_halo_strength", "sun_cloud_occlusion",
			"sun_energy_scale"]:
		values[k] = float(s[k])
	for u in SKY_SHADER.get_shader_uniform_list():
		if not values.has(str(u["name"])):
			return {"ok": false, "error": "ciel : l'uniform « %s » de layered_cloud_sky.gdshader n'est pas posée depuis viewer.render.sky" % u["name"], "material": null}
	for k in values:
		m.set_shader_parameter(k, values[k])
	return {"ok": true, "error": "", "material": m}


## Environment de la démo (materials/environment.tres), interrupteurs du préréglage. Le ciel est passé à part (sky_material).
## `method` : méthode de rendu en cours ; en Compatibility, l'exposition du tonemap est
## viewer.render.environment.compatibility_tonemap_exposure (ce rendu sort plus clair que Forward+ à réglages égaux : mesuré
## sur zone_109, mission 110, réglage de la lumière), sinon tonemap_exposure.
static func environment(render: Dictionary, preset: Dictionary, sky_mat: ShaderMaterial, method: String) -> Environment:
	var e: Dictionary = render["environment"]
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.background_energy_multiplier = float(e["background_energy"])
	env.sky = Sky.new()
	env.sky.sky_material = sky_mat
	env.ambient_light_source = AMBIENT_SOURCES[e["ambient_source"]]
	env.ambient_light_color = Color(str(e["ambient_color"]))
	env.ambient_light_sky_contribution = float(e["ambient_sky_contribution"])
	env.ambient_light_energy = float(e["ambient_energy"])
	env.tonemap_mode = TONEMAPS[e["tonemap"]]
	env.tonemap_exposure = float(e["compatibility_tonemap_exposure"] if method == COMPATIBILITY_METHOD else e["tonemap_exposure"])
	env.tonemap_white = float(e["tonemap_white"])
	env.tonemap_agx_white = float(e["agx_white"])
	env.tonemap_agx_contrast = float(e["agx_contrast"])
	env.ssao_enabled = bool(preset["ssao"])
	env.ssao_light_affect = float(e["ssao_light_affect"])
	env.ssil_enabled = bool(preset["ssil"])
	env.sdfgi_enabled = bool(preset["sdfgi"])
	env.glow_enabled = bool(preset["glow"])
	env.glow_intensity = float(e["glow_intensity"])
	env.glow_bloom = float(e["glow_bloom"])
	env.fog_enabled = bool(preset["fog"])
	env.fog_mode = FOG_MODES[e["fog_mode"]]
	env.fog_light_color = Color(str(e["fog_light_color"]))
	env.fog_sun_scatter = float(e["fog_sun_scatter"])
	env.fog_density = float(e["fog_density"])
	env.fog_sky_affect = float(e["fog_sky_affect"])
	env.fog_depth_curve = float(e["fog_depth_curve"])
	env.fog_depth_begin = float(e["fog_depth_begin_m"])
	env.fog_depth_end = float(e["fog_depth_end_m"])
	env.volumetric_fog_enabled = bool(preset["volumetric_fog"])
	env.volumetric_fog_density = float(e["volumetric_fog_density"])
	env.volumetric_fog_albedo = Color(str(e["volumetric_fog_albedo"]))
	env.volumetric_fog_gi_inject = float(e["volumetric_fog_gi_inject"])
	env.volumetric_fog_anisotropy = float(e["volumetric_fog_anisotropy"])
	env.volumetric_fog_length = float(e["volumetric_fog_length_m"])
	env.volumetric_fog_detail_spread = float(e["volumetric_fog_detail_spread"])
	env.volumetric_fog_ambient_inject = float(e["volumetric_fog_ambient_inject"])
	env.volumetric_fog_sky_affect = float(e["volumetric_fog_sky_affect"])
	env.volumetric_fog_temporal_reprojection_amount = float(e["volumetric_fog_temporal_reprojection_amount"])
	env.adjustment_enabled = bool(preset["color_correction"])
	env.adjustment_saturation = float(e["saturation"])
	env.adjustment_color_correction = load(str(e["lut"]))
	return env


## Normale plate (0,5 ; 0,5 ; 1), posée là où il n'y a pas de normale (feuillage) : une donnée technique, pas une apparence.
static func flat_normal() -> ImageTexture:
	if _flat_normal == null:
		var img := Image.create(1, 1, false, Image.FORMAT_RGB8)
		img.fill(Color(0.5, 0.5, 1.0))
		_flat_normal = ImageTexture.create_from_image(img)
	return _flat_normal


## Exposition automatique de la démo (CameraAttributesPractical) ; null si le préréglage la coupe (attributs de Godot).
static func camera_attributes(render: Dictionary, preset: Dictionary) -> CameraAttributesPractical:
	if not bool(preset["auto_exposure"]):
		return null
	var a: Dictionary = render["auto_exposure"]
	var c := CameraAttributesPractical.new()
	c.auto_exposure_enabled = true
	c.auto_exposure_scale = float(a["scale"])
	c.auto_exposure_speed = float(a["speed"])
	c.auto_exposure_min_sensitivity = float(a["min_sensitivity"])
	c.auto_exposure_max_sensitivity = float(a["max_sensitivity"])
	return c


## Soleil de la démo (levels/test_biomes.tscn) ; orientation de viewer.sun (élévation, azimut), ombres du préréglage.
static func sun(render: Dictionary, preset: Dictionary, orientation: Dictionary) -> DirectionalLight3D:
	var s: Dictionary = render["sun"]
	var light := DirectionalLight3D.new()
	light.name = "soleil"
	light.rotation_degrees = Vector3(-float(orientation["elevation_deg"]), float(orientation["azimuth_deg"]), 0.0)
	light.light_color = Color(str(s["color"]))
	light.light_energy = float(s["energy"])
	light.light_indirect_energy = float(s["indirect_energy"])
	light.light_volumetric_fog_energy = float(s["volumetric_fog_energy"])
	light.light_angular_distance = float(s["angular_distance_deg"])
	light.sky_mode = SKY_MODES[s["sky_mode"]]
	light.shadow_enabled = bool(preset["shadows"])
	light.directional_shadow_mode = SHADOW_SPLITS[int(preset["shadow_splits"])]
	light.directional_shadow_max_distance = float(preset["shadow_max_distance_m"])
	return light


## Variables globales du vent des arbres (gnd_wind_*, déclarées dans project.godot) posées depuis viewer.wind ; rend ce qui
## est posé (nom -> valeur), le serveur de rendu sans écran ne le relit pas.
static func set_wind_globals(wind: Dictionary) -> Dictionary:
	var values := {
		"gnd_wind_direction": Vector2(float(wind["direction"]["x"]), float(wind["direction"]["z"])),
		"gnd_wind_speed": float(wind["speed"]),
		"gnd_wind_strength": float(wind["strength"]),
	}
	for k in values:
		RenderingServer.global_shader_parameter_set(k, values[k])
	return values


## Variables globales du vent de l'herbe (sgt_wind_direction, sgt_wind_strength, sgt_wind_turbulence du shader de
## SimpleGrassTextured, déclarées dans project.godot) posées depuis viewer.grass.wind ; rend ce qui est posé. sgt_wind_movement
## reste à zéro dans project.godot, comme dans la démo : un état du défilement du motif, que ni la démo ni la vue ne font avancer.
static func set_grass_wind_globals(grass: Dictionary) -> Dictionary:
	var w: Dictionary = grass["wind"]
	var values := {
		"sgt_wind_direction": Vector3(float(w["direction"]["x"]), float(w["direction"]["up"]), float(w["direction"]["z"])),
		"sgt_wind_strength": float(w["strength"]),
		"sgt_wind_turbulence": float(w["turbulence"]),
	}
	for k in values:
		RenderingServer.global_shader_parameter_set(k, values[k])
	return values


## Matériau de vent (tree_wind.gdshader) pour un rôle de surface (« wood » ou « foliage ») ; le mouvement est le même pour le
## bois et le feuillage (les cartes restent sur leurs branches) ; les hauteurs où le vent commence et atteint sa force sont
## des parts de la hauteur du modèle (`model_height_m`). Mission 110 : `look` (tree_textures.look) pose la texture
## d'illustration de la famille (écorce en triplanaire avec sa normale, feuillage par les UV des cartes ou en triplanaire) ;
## `color` (couleur de l'essence ou du bois) n'est plus qu'une modulation (part `tint_share`). Sans `look` (dictionnaire
## vide), couleur unie comme en mission 109.
static func wind_material(wind: Dictionary, role: String, color: Color, model_height_m: float, look: Dictionary) -> ShaderMaterial:
	var mo: Dictionary = wind["motion"]
	var su: Dictionary = wind["wood_surface" if role == "wood" else "foliage_surface"]
	var m := ShaderMaterial.new()
	m.shader = WIND_SHADER
	var textured := bool(look["textured"])
	m.set_shader_parameter("use_albedo_texture", textured)
	m.set_shader_parameter("use_normal_texture", textured and look["normal"] != null)
	m.set_shader_parameter("use_roughness_texture", false)
	m.set_shader_parameter("albedo_color", color)
	m.set_shader_parameter("tint_share", float(look["tint_share"]))
	m.set_shader_parameter("use_triplanar", bool(look["triplanar"]))
	m.set_shader_parameter("fill_transparent", bool(look["fill_transparent"]))
	m.set_shader_parameter("triplanar_scale", float(look["triplanar_scale"]))
	m.set_shader_parameter("triplanar_sharpness", float(look["triplanar_sharpness"]))
	m.set_shader_parameter("normal_scale", float(look["normal_scale"]))
	m.set_shader_parameter("albedo_texture", look["texture"])
	m.set_shader_parameter("normal_texture", look["normal"] if look["normal"] != null else flat_normal())
	m.set_shader_parameter("roughness", float(su["roughness"]))
	m.set_shader_parameter("metallic_specular", float(su["metallic_specular"]))
	m.set_shader_parameter("alpha_scissor_threshold", float(su["alpha_scissor_threshold"]))
	m.set_shader_parameter("backlight_color", Color(str(su["backlight"])))
	m.set_shader_parameter("sss_strength", float(su["sss_strength"]))
	m.set_shader_parameter("wind_speed", float(mo["wind_speed"]))
	m.set_shader_parameter("wind_strength", float(mo["wind_strength"]))
	m.set_shader_parameter("trunk_strength", float(mo["trunk_strength"]))
	m.set_shader_parameter("branch_frequency", float(mo["branch_frequency"]))
	m.set_shader_parameter("detail_frequency", float(mo["detail_frequency"]))
	m.set_shader_parameter("height_start", float(mo["height_start_share"]) * model_height_m)
	m.set_shader_parameter("height_end", float(mo["height_end_share"]) * model_height_m)
	return m
