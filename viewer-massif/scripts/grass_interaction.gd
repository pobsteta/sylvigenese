## Herbe qui s'écarte devant la caméra (BRIEF §10, apparence ; mission 109). Remplit les textures globales du shader d'herbe
## de SimpleGrassTextured (IcterusGames, MIT) : `sgt_motion_texture` (temps écoulé depuis le passage, codé sur 16 bits dans
## rouge et vert) et `sgt_normal_displacement` (direction et force de l'écartement), à partir des shaders de la chaîne de
## SimpleGrassTextured copiés de godot-forest-demo (commit 623212f) : grass_motion1 (mémoire du passage, qui s'efface),
## grass_motion2 (copie de l'image précédente), grass_normal (pente -> direction), grass_blur1 et grass_blur2 (flou).
## Chaque passe est un SubViewport à un rectangle plein écran.
##
## Adaptation à sylvigenese (ce fichier n'est pas une copie) : la démo ne fait pas tourner cette chaîne (ses textures
## sont trois images fixes et sgt_player_position reste à 1 000 000) ; il n'y a pas de corps de joueur ici. La première passe
## de SimpleGrassTextured (distance.gdshader : profondeur d'un corps rendue d'en haut, comparée à une carte des hauteurs) est
## remplacée par un disque autour de la caméra, de rayon viewer.grass.trample_radius_m : l'herbe s'écarte autour du point
## où se tient la caméra, comme devant les pas d'un marcheur. Rien d'écologique : affichage seul, « illustration, non mesurée ».
extends Node

const MOTION1 := preload("res://shaders/grass_motion1.gdshader")
const MOTION2 := preload("res://shaders/grass_motion2.gdshader")
const NORMAL := preload("res://shaders/grass_normal.gdshader")
const BLUR1 := preload("res://shaders/grass_blur1.gdshader")
const BLUR2 := preload("res://shaders/grass_blur2.gdshader")
## Côté (m) de la fenêtre des textures d'interaction : fixé par le shader d'herbe copié (grass.gdshaderinc,
## « NODE_POSITION_WORLD.x / 50.0 »), une convention du shader et non un réglage d'apparence.
const GRASS_WINDOW_M := 50.0
## Plus grande valeur codée sur 16 bits (rouge x 256 + vert) par les shaders de SimpleGrassTextured.
const MAX_16_BITS := 65535
## Plus grande valeur d'une composante de couleur sur 8 bits.
const MAX_8_BITS := 255.0

var camera: Camera3D
var motion: SubViewport
var displacement: SubViewport
var _motion_material: ShaderMaterial
## Textures globales posées par `configure` (nom -> texture), pour les relire sans serveur de rendu.
var globals := {}
var _last := Vector3.INF


## Image de départ de la chaîne : distance au centre de la fenêtre (la caméra), en part du rayon, codée sur 16 bits comme
## l'écrit distance.gdshader (0 au centre : herbe couchée ; 65535 au-delà du rayon : herbe libre).
static func trample_image(size_px: int, radius_m: float) -> Image:
	var img := Image.create(size_px, size_px, false, Image.FORMAT_RGB8)
	var half := float(size_px) / 2.0
	for j in range(size_px):
		for i in range(size_px):
			var d := Vector2(float(i) + 0.5 - half, float(j) + 0.5 - half).length() / float(size_px) * GRASS_WINDOW_M
			var v := int(round(clampf(d / radius_m, 0, 1) * MAX_16_BITS))
			var hi := v / 256
			img.set_pixel(i, j, Color(float(hi) / MAX_8_BITS, float(v - hi * 256) / MAX_8_BITS, 0.0))
	return img


## Cadre d'une pixel de large, transparent à l'intérieur : la même forme que motion_frame.png et normal_frame.png de la démo
## (512 x 512, bord d'une pixel), que motion1 et blur2 posent par-dessus leur résultat pour que rien ne traîne au bord de la
## fenêtre. La démo ne les branche nulle part ; ici ils sont fabriqués à la taille de la chaîne et posés.
static func _hollow(img: Image) -> Image:
	img.fill_rect(Rect2i(1, 1, img.get_width() - 2, img.get_height() - 2), Color.TRANSPARENT)
	return img


## Cadre de motion_frame : bord à la plus grande valeur sur 16 bits (rouge et vert pleins), soit « herbe libre ».
static func motion_frame_image(size_px: int) -> Image:
	var img := Image.create(size_px, size_px, false, Image.FORMAT_RGBA8)
	img.fill(Color.YELLOW)
	return _hollow(img)


## Cadre de normal_frame : bord à la normale neutre (pas d'écartement), (128, 128, 0) comme normal_frame.png de la démo.
static func normal_frame_image(size_px: int) -> Image:
	var img := Image.create(size_px, size_px, false, Image.FORMAT_RGBA8)
	img.fill(Color.from_rgba8(128, 128, 0))
	return _hollow(img)


func _pass(name_: String, shader: Shader, size_px: int) -> SubViewport:
	var vp := SubViewport.new()
	vp.name = name_
	vp.size = Vector2i(size_px, size_px)
	vp.disable_3d = true
	vp.transparent_bg = false
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var rect := ColorRect.new()
	rect.size = Vector2(size_px, size_px)
	var m := ShaderMaterial.new()
	m.shader = shader
	rect.material = m
	vp.add_child(rect)
	add_child(vp)
	return vp


static func _mat(vp: SubViewport) -> ShaderMaterial:
	return (vp.get_child(0) as ColorRect).material as ShaderMaterial


## Bâtit la chaîne et pose les deux textures globales. `grass` : viewer.grass de config.yml.
func configure(cam: Camera3D, grass: Dictionary) -> void:
	camera = cam
	var n := int(grass["interaction_texture_px"])
	var start := ImageTexture.create_from_image(trample_image(n, float(grass["trample_radius_m"])))
	motion = _pass("mouvement", MOTION1, n)
	var previous := _pass("mouvement_precedent", MOTION2, n)
	var normal := _pass("normales", NORMAL, n)
	var blur1 := _pass("flou_1", BLUR1, n)
	displacement = _pass("flou_2", BLUR2, n)
	_motion_material = _mat(motion)
	_motion_material.set_shader_parameter("cur_depth", start)
	_motion_material.set_shader_parameter("prev_depth", previous.get_texture())
	_mat(previous).set_shader_parameter("prev_depth", motion.get_texture())
	_mat(normal).set_shader_parameter("depth_texture", motion.get_texture())
	_mat(blur1).set_shader_parameter("normal_texture", normal.get_texture())
	_mat(displacement).set_shader_parameter("normal_texture", blur1.get_texture())
	_motion_material.set_shader_parameter("motion_frame", ImageTexture.create_from_image(motion_frame_image(n)))
	_mat(displacement).set_shader_parameter("normal_frame", ImageTexture.create_from_image(normal_frame_image(n)))
	globals = {"sgt_motion_texture": motion.get_texture(), "sgt_normal_displacement": displacement.get_texture()}
	for k in globals:
		RenderingServer.global_shader_parameter_set(k, globals[k])


func _process(delta: float) -> void:
	if camera == null:
		return
	var p := camera.global_position / GRASS_WINDOW_M
	var mov := Vector3.ZERO if _last == Vector3.INF else p - _last
	_last = p
	_motion_material.set_shader_parameter("delta", delta)
	RenderingServer.global_shader_parameter_set("sgt_player_position", p)
	RenderingServer.global_shader_parameter_set("sgt_player_mov", mov)
