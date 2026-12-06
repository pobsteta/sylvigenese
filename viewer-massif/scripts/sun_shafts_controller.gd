## Pilote des rayons de soleil : pose l'effet de compositeur (sun_shafts_compositor_effect.gd) sur le WorldEnvironment et lui
## donne, à chaque image, la position du soleil à l'écran. BRIEF §10 (vue massif, apparence ; mission 109).
##
## Copié de « Godot Procedural Forest Demo » de GamesNotDeveloped (https://github.com/GamesNotDeveloped/godot-forest-demo),
## fichier scenery/SunShaftsController.gd, commit 623212f, licence du dépôt CC BY 4.0
## (https://creativecommons.org/licenses/by/4.0/). Le fichier ne porte aucun avis propre et la démo ne dit pas son origine.
## MODIFIÉ pour sylvigenese (liste complète, relecture de la PR #33) :
## - ni @tool ni class_name ;
## - les chemins de nœuds exportés (world_environment_path, directional_light_path) et la distance exportée (10000 par défaut)
##   sont remplacés par `configure(world_environment: WorldEnvironment, light: DirectionalLight3D, distance_m: float,
##   shafts: Dictionary)` : la vue bâtit ses nœuds dans le code, la distance vient de viewer.render.sun_shafts.distance_m sans
##   valeur par défaut, et `shafts` (viewer.render.sun_shafts) est passé à l'effet par son `configure` ;
## - l'effet est installé une seule fois, dans `configure` : les appels à _ensure_effect_installed() de _enter_tree, de _ready
##   et de _update_effect (à chaque image) sont retirés. Dans la démo, ils réinstallaient l'effet si l'éditeur avait changé le
##   compositeur ; ici rien d'autre ne touche au compositeur du WorldEnvironment après `configure`, et le rendu ne change pas ;
## - _refresh_effect (appelée par les setters exportés) et _get_active_camera, _get_active_viewport_size (caméra et taille de
##   la vue de l'éditeur) sont supprimées : la caméra et la taille sont celles de get_viewport() ;
## - la position du soleil est donnée à l'effet par `set_sun(uv, visible)` (ajoutée à l'effet) et non par `effect.set(...)` ;
##   quand le soleil est caché, la position passée est Vector2.ZERO (la démo laissait la dernière position, sans effet à
##   l'écran puisque l'effet ne dessine rien quand sun_visible est faux).
## Attribution et provenance : viewer-massif/CREDITS.md.
extends Node

const SUN_SHAFTS_EFFECT_SCRIPT := preload("res://scripts/sun_shafts_compositor_effect.gd")

var _world_environment: WorldEnvironment
var _light: DirectionalLight3D
var _distance: float
var effect: CompositorEffect


## Nœuds et distance (m) à laquelle le soleil est projeté devant la caméra pour trouver sa place à l'écran.
func configure(world_environment: WorldEnvironment, light: DirectionalLight3D, distance_m: float, shafts: Dictionary) -> void:
	_world_environment = world_environment
	_light = light
	_distance = distance_m
	_ensure_effect_installed()
	effect.call("configure", shafts)


func _ready() -> void:
	set_process(true)


func _process(_delta: float) -> void:
	_update_effect()


func _ensure_effect_installed() -> void:
	if _world_environment == null:
		return
	var compositor := _world_environment.compositor
	if compositor == null:
		compositor = Compositor.new()
		_world_environment.compositor = compositor
	var effects: Array[CompositorEffect] = compositor.compositor_effects
	effects = effects.filter(func(item: CompositorEffect) -> bool: return item != null)
	var existing_effect: CompositorEffect = null
	for item in effects:
		if item != null and item.get_script() == SUN_SHAFTS_EFFECT_SCRIPT:
			existing_effect = item
			break
	if existing_effect != null:
		effect = existing_effect
		compositor.compositor_effects = effects
		return
	if effect == null or effect.get_script() != SUN_SHAFTS_EFFECT_SCRIPT:
		effect = SUN_SHAFTS_EFFECT_SCRIPT.new()
	if not effects.has(effect):
		effects.append(effect)
		compositor.compositor_effects = effects


func _update_effect() -> void:
	if effect == null:
		return
	if _light == null:
		effect.call("set_sun", Vector2.ZERO, false)
		return
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		effect.call("set_sun", Vector2.ZERO, false)
		return
	var viewport_size := get_viewport().get_visible_rect().size
	if viewport_size.x <= 0.0 or viewport_size.y <= 0.0:
		effect.call("set_sun", Vector2.ZERO, false)
		return

	var sun_dir := _light.global_transform.basis.z.normalized()
	var sun_world_position := camera.global_position + (sun_dir * _distance)
	if camera.is_position_behind(sun_world_position):
		effect.call("set_sun", Vector2.ZERO, false)
		return

	var screen_position := camera.unproject_position(sun_world_position)
	effect.call("set_sun", Vector2(screen_position.x / viewport_size.x, screen_position.y / viewport_size.y), true)
