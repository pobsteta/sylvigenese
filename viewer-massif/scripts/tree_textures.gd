## Textures d'illustration de l'écorce et du feuillage (BRIEF §10, apparence ; mission 110, décision de Pascal du 06/12/2026 :
## retour sur Q2). Une paire par famille, feuillus et résineux, choisie par `extras.groupe` du .glb (colonne `groupe` de
## species.csv, contrat assets.tree_model 0.2) : jamais la texture d'une essence, jamais une famille devinée. Les textures
## (ambientCG, CC0) et leurs réglages viennent de config.yml (viewer.wood, viewer.foliage) ; « illustration, non mesurée ».
##
## Les .glb n'ont pas de coordonnées de texture (POSITION et NORMAL seulement) et la vue ne les modifie pas :
## - l'écorce est posée par projection triplanaire dans le shader (tree_wind.gdshader), en coordonnées du monde ;
## - les cartes de feuillage (deux quadrilatères verticaux par bout de branche, assets_lib/lod.py card_mesh) reçoivent des UV
##   calculées ici d'après leur géométrie : chaque carte est un groupe de 4 sommets reliés par 2 triangles ; u suit le bord
##   horizontal, v descend du haut de la carte. Un feuillage qui n'est pas fait de cartes (houppier plein des modèles
##   génériques et des arbres d'essai) reçoit la texture du feuillage en projection triplanaire, sans découpe : les vides de
##   la texture y prennent la couleur de l'essence (le houppier garde sa masse).
extends RefCounted

const GROUPS := ["feuillu", "resineux"]
## Nombre de sommets et de triangles d'une carte (un quadrilatère).
const CARD_VERTICES := 4
const CARD_TRIANGLES := 2


## Ligne du bandeau : ce que montrent l'écorce et le feuillage.
static func banner_line() -> String:
	return "Écorce et feuillage : textures d'illustration communes à la famille (feuillus, résineux), pas celles de l'essence"


## Contrôle des textures de config.yml (`root` = bloc viewer, clés exigées déjà présentes) : chaîne vide, ou la cause.
static func check(root: Dictionary) -> String:
	for role in [["wood", "texture"], ["wood", "normal_texture"], ["foliage", "texture"]]:
		var m = root[role[0]][role[1]]
		if typeof(m) != TYPE_DICTIONARY:
			return "viewer.%s.%s : une carte {feuillu, resineux} est exigée" % role
		for k in m:
			if not GROUPS.has(str(k)):
				return "viewer.%s.%s.%s : famille inconnue (attendues : %s)" % [role[0], role[1], k, ", ".join(GROUPS)]
		for g in GROUPS:
			if not m.has(g):
				return "viewer.%s.%s.%s manquant : la famille %s n'a pas de texture" % [role[0], role[1], g, g]
			if typeof(m[g]) != TYPE_STRING or not ResourceLoader.exists(str(m[g])):
				return "viewer.%s.%s.%s = « %s » : texture introuvable" % [role[0], role[1], g, str(m[g])]
	return ""


## Famille d'un modèle d'après ses extras : {ok, error, group}. Un modèle sans groupe (assets d'avant la mission 110) ou à
## groupe inconnu est refusé : la vue ne devine pas la famille d'une essence.
static func family(extras: Dictionary, label: String) -> Dictionary:
	var g := str(extras.get("groupe", ""))
	if GROUPS.has(g):
		return {"ok": true, "error": "", "group": g}
	var cause := "extras.groupe absent" if not extras.has("groupe") else "extras.groupe = « %s » inconnu" % g
	return {"ok": false, "group": "", "error": "%s : %s (feuillu ou resineux attendu) : la vue ne devine pas la famille de l'essence ; régénérer les assets avec sylvigenese ≥ mission 110 (contrat assets.tree_model 0.2, qui écrit extras.groupe)" % [label, cause]}


## UV des cartes de feuillage d'une surface (tableaux de Mesh.surface_get_arrays) : {cards, uv}. `cards` est faux si un groupe
## de triangles reliés n'est pas une carte (4 sommets, 2 triangles, bord vertical) : le feuillage n'est pas fait de cartes.
static func card_uvs(arrays: Array) -> Dictionary:
	var pos: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var idx: PackedInt32Array = arrays[Mesh.ARRAY_INDEX] if arrays[Mesh.ARRAY_INDEX] != null else PackedInt32Array()
	var n := pos.size()
	if idx.is_empty():
		idx.resize(n)
		for i in range(n):
			idx[i] = i
	var parent := PackedInt32Array()
	parent.resize(n)
	for i in range(n):
		parent[i] = i
	for t in range(0, idx.size(), 3):
		for e in [1, 2]:
			var a := _root(parent, idx[t])
			var b := _root(parent, idx[t + e])
			if a != b:
				parent[b] = a
	var members := {}
	var tris := {}
	for i in range(n):
		var r := _root(parent, i)
		if not members.has(r):
			members[r] = []
		members[r].append(i)
	for t in range(0, idx.size(), 3):
		var r := _root(parent, idx[t])
		tris[r] = int(tris.get(r, 0)) + 1
	var uv := PackedVector2Array()
	uv.resize(n)
	for r in members:
		var vs: Array = members[r]
		if vs.size() != CARD_VERTICES or int(tris.get(r, 0)) != CARD_TRIANGLES:
			return {"cards": false, "uv": PackedVector2Array()}
		var ymin := INF
		var ymax := -INF
		for v in vs:
			ymin = minf(ymin, pos[v].y)
			ymax = maxf(ymax, pos[v].y)
		var low := []
		for v in vs:
			if is_equal_approx(pos[v].y, ymin):
				low.append(v)
		if low.size() != 2 or not ymax > ymin:
			return {"cards": false, "uv": PackedVector2Array()}
		var across: Vector3 = pos[low[1]] - pos[low[0]]
		var width := across.length()
		if not width > 0.0:
			return {"cards": false, "uv": PackedVector2Array()}
		across /= width
		for v in vs:
			var u := (pos[v] - pos[low[0]]).dot(across) / width
			uv[v] = Vector2(u, (ymax - pos[v].y) / (ymax - ymin))
	return {"cards": true, "uv": uv}


static func _root(parent: PackedInt32Array, i: int) -> int:
	while parent[i] != i:
		parent[i] = parent[parent[i]]
		i = parent[i]
	return i


## Réglages du matériau texturé d'un rôle (« wood » ou « foliage ») pour une famille ; `cards` : feuillage en cartes (UV) ou
## non (projection triplanaire). Rend le dictionnaire `look` lu par render_settings.wind_material.
static func look(cfg: Dictionary, role: String, group: String, cards: bool) -> Dictionary:
	if role == "wood":
		var w: Dictionary = cfg["wood"]
		return {"texture": load(str(w["texture"][group])), "normal": load(str(w["normal_texture"][group])),
			"normal_scale": float(w["normal_scale"]), "tint_share": float(w["tint_share"]), "triplanar": true,
			"triplanar_scale": float(w["triplanar_scale_m"]), "triplanar_sharpness": float(w["triplanar_sharpness"]),
			"fill_transparent": false}
	var f: Dictionary = cfg["foliage"]
	return {"texture": load(str(f["texture"][group])), "normal": null, "normal_scale": 0.0, "tint_share": float(f["tint_share"]),
		"triplanar": not cards, "fill_transparent": not cards, "triplanar_scale": float(f["crown_triplanar_scale_m"]), "triplanar_sharpness": float(f["crown_triplanar_sharpness"])}
