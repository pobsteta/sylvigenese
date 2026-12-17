## Textures d'illustration de l'écorce et du feuillage (BRIEF §10, apparence ; mission 110, décision de Pascal du 06/12/2026 :
## retour sur Q2). Une paire par famille, feuillus et résineux, choisie par `extras.groupe` du .glb (colonne `groupe` de
## species.csv, contrat assets.tree_model 0.2) : jamais la texture d'une essence, jamais une famille devinée. Les textures
## (ambientCG, CC0) et leurs réglages viennent de config.yml (viewer.wood, viewer.foliage) ; « illustration, non mesurée ».
##
## Les .glb n'ont pas de coordonnées de texture (POSITION et NORMAL seulement) et la vue ne les modifie pas. La forme du
## feuillage se lit dans le contrat assets.tree_model (relecture de la mission 110), jamais dans la géométrie seule :
## - modèle du générateur (`extras.feuillage.type` = « cartes_couleur_unie ») : LOD0 et LOD1 en cartes (deux quadrilatères
##   verticaux par bout de branche, assets_lib/lod.py card_mesh) ; une surface qui n'en est pas faite est un refus nommé. Chaque
##   carte (4 sommets, 2 triangles, bord bas horizontal) reçoit des UV tirées de sa géométrie : u suit le bord bas, v descend du
##   haut. Le LOD2 est la croix de plans verticaux de lod.py crown_level, dont les normales valent (0, 1, 0) : une projection
##   triplanaire y étirerait la texture en bandes ; chaque plan reçoit donc des UV dans son propre plan (u horizontal, v vertical,
##   une répétition tous les viewer.foliage.crown_triplanar_scale_m) ; un LOD2 qui n'est pas fait de plans verticaux est refusé ;
## - modèle générique (`extras.generique`) : houppier plein, texture du feuillage en projection triplanaire (coordonnées du monde).
## Houppier plein et croix du LOD2 : texture ou couleur unie selon viewer.foliage.full_crown (question posée à Pascal ;
## « texture » : les vides de la texture y prennent la couleur de l'essence, le houppier garde sa masse ; « ajoure » (mission 278) :
## les vides sont découpés par le seuil alpha, comme sur les cartes : le houppier laisse passer la lumière (SDFGI, ombres).
## L'écorce est posée par projection triplanaire dans le shader (tree_wind.gdshader), en coordonnées du monde.
extends RefCounted

const GROUPS := ["feuillu", "resineux"]
## Nombre de sommets et de triangles d'une carte (un quadrilatère).
const CARD_VERTICES := 4
const CARD_TRIANGLES := 2
## Écart toléré (m), vu d'en haut, entre un point d'un plan de la croix du LOD2 et la droite du plan (lod.py écrit des plans exacts).
const PLANE_TOLERANCE_M := 0.001
## Rendus possibles du houppier plein et de la croix du LOD2 (viewer.foliage.full_crown).
const FULL_CROWNS := ["texture", "couleur_unie", "ajoure"]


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
	if not FULL_CROWNS.has(str(root["foliage"]["full_crown"])):
		return "viewer.foliage.full_crown = « %s » inconnu (attendu : %s)" % [str(root["foliage"]["full_crown"]), ", ".join(FULL_CROWNS)]
	return ""


## Famille d'un modèle d'après ses extras : {ok, error, group}. Un modèle sans groupe (assets d'avant la mission 110) ou à
## groupe inconnu est refusé : la vue ne devine pas la famille d'une essence.
static func family(extras: Dictionary, label: String) -> Dictionary:
	var g := str(extras.get("groupe", ""))
	if GROUPS.has(g):
		return {"ok": true, "error": "", "group": g}
	var cause := "extras.groupe absent" if not extras.has("groupe") else "extras.groupe = « %s » inconnu" % g
	return {"ok": false, "group": "", "error": "%s : %s (feuillu ou resineux attendu) : la vue ne devine pas la famille de l'essence ; régénérer les assets avec sylvigenese ≥ mission 110 (contrat assets.tree_model 0.2, qui écrit extras.groupe)" % [label, cause]}


## Forme du feuillage du niveau `level` d'après le contrat : {ok, error, kind} ; kind = « cartes » (LOD0 et LOD1 d'un modèle du
## générateur), « croix » (son LOD2) ou « plein » (modèle générique). Un modèle qui n'est ni l'un ni l'autre est refusé.
static func foliage_kind(extras: Dictionary, level: int, label: String) -> Dictionary:
	if bool(extras.get("generique", false)):
		return {"ok": true, "error": "", "kind": "plein"}
	var f = extras.get("feuillage", null)
	if typeof(f) == TYPE_DICTIONARY and str(f.get("type", "")) == "cartes_couleur_unie":
		return {"ok": true, "error": "", "kind": "cartes" if level < 2 else "croix"}
	return {"ok": false, "kind": "", "error": "%s : ni extras.generique ni extras.feuillage.type « cartes_couleur_unie » : la vue ne devine pas la forme du feuillage (contrat assets.tree_model)" % label}


## UV du feuillage d'un niveau selon sa forme (foliage_kind) : {ok, error, uv} ; uv vide pour « plein » (projection triplanaire
## dans le shader). Refus nommé si la géométrie ne suit pas le contrat.
static func foliage_uvs(arrays: Array, kind: String, scale_m: float, label: String) -> Dictionary:
	if kind == "plein":
		return {"ok": true, "error": "", "uv": PackedVector2Array()}
	if kind == "cartes":
		var c := card_uvs(arrays)
		if not c["cards"]:
			return {"ok": false, "uv": PackedVector2Array(), "error": "%s : modèle du générateur dont le feuillage n'est pas fait de cartes (%d sommets, %d triangles par carte attendus ; contrat assets.tree_model, extras.feuillage.type « cartes_couleur_unie »)" % [label, CARD_VERTICES, CARD_TRIANGLES]}
		return {"ok": true, "error": "", "uv": c["uv"]}
	var p := plane_uvs(arrays, scale_m)
	if not p["planes"]:
		return {"ok": false, "uv": PackedVector2Array(), "error": "%s : LOD2 d'un modèle du générateur qui n'est pas une croix de plans verticaux (lod.py crown_level)" % label}
	return {"ok": true, "error": "", "uv": p["uv"]}


## Groupes de sommets reliés par des triangles (union-find) : {members: {racine: [sommets]}, tris: {racine: nombre}}.
static func _components(arrays: Array) -> Dictionary:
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
	return {"members": members, "tris": tris}


## UV des cartes de feuillage d'une surface (tableaux de Mesh.surface_get_arrays) : {cards, uv}. `cards` est faux si un groupe
## de triangles reliés n'est pas une carte (4 sommets, 2 triangles, bord bas horizontal).
static func card_uvs(arrays: Array) -> Dictionary:
	var pos: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var comp := _components(arrays)
	var uv := PackedVector2Array()
	uv.resize(pos.size())
	for r in comp["members"]:
		var vs: Array = comp["members"][r]
		if vs.size() != CARD_VERTICES or int(comp["tris"].get(r, 0)) != CARD_TRIANGLES:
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


## UV des plans verticaux d'une croix (LOD2) : {planes, uv}. Chaque groupe de triangles reliés doit tenir dans un plan
## vertical (ses points vus d'en haut sur une droite, à PLANE_TOLERANCE_M près) ; u suit cette droite, v descend depuis le haut du plan,
## une répétition de la texture tous les `scale_m` mètres. `planes` est faux sinon.
static func plane_uvs(arrays: Array, scale_m: float) -> Dictionary:
	var pos: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var comp := _components(arrays)
	var uv := PackedVector2Array()
	uv.resize(pos.size())
	for r in comp["members"]:
		var vs: Array = comp["members"][r]
		var a := Vector2.ZERO
		var b := Vector2.ZERO
		var far := -1.0
		for i in vs:
			for j in vs:
				var d := Vector2(pos[i].x, pos[i].z).distance_to(Vector2(pos[j].x, pos[j].z))
				if d > far:
					far = d
					a = Vector2(pos[i].x, pos[i].z)
					b = Vector2(pos[j].x, pos[j].z)
		if not far > 0.0:
			return {"planes": false, "uv": PackedVector2Array()}
		var dir := (b - a) / far
		var ymax := -INF
		for v in vs:
			ymax = maxf(ymax, pos[v].y)
		for v in vs:
			var q := Vector2(pos[v].x, pos[v].z) - a
			if absf(q.x * dir.y - q.y * dir.x) > PLANE_TOLERANCE_M:
				return {"planes": false, "uv": PackedVector2Array()}
			uv[v] = Vector2(q.dot(dir), ymax - pos[v].y) / scale_m
	return {"planes": true, "uv": uv}


static func _root(parent: PackedInt32Array, i: int) -> int:
	while parent[i] != i:
		parent[i] = parent[parent[i]]
		i = parent[i]
	return i


## Réglages du matériau d'un rôle pour une famille ; `kind` : « bois », ou la forme du feuillage (foliage_kind). Rend le
## dictionnaire `look` lu par render_settings.wind_material : texture et normale toujours chargées, `textured` dit si la texture
## est posée (houppier plein et croix : selon viewer.foliage.full_crown).
static func look(cfg: Dictionary, role: String, group: String, kind: String) -> Dictionary:
	if role == "wood":
		var w: Dictionary = cfg["wood"]
		return {"textured": true, "texture": load(str(w["texture"][group])), "normal": load(str(w["normal_texture"][group])),
			"normal_scale": float(w["normal_scale"]), "tint_share": float(w["tint_share"]), "triplanar": true,
			"triplanar_scale": float(w["triplanar_scale_m"]), "triplanar_sharpness": float(w["triplanar_sharpness"]),
			"fill_transparent": false}
	var f: Dictionary = cfg["foliage"]
	var full := kind != "cartes"
	return {"textured": not full or str(f["full_crown"]) != "couleur_unie", "texture": load(str(f["texture"][group])), "normal": null,
		"normal_scale": 0.0, "tint_share": float(f["tint_share"]), "triplanar": kind == "plein", "fill_transparent": full and str(f["full_crown"]) != "ajoure",
		"triplanar_scale": float(f["crown_triplanar_scale_m"]), "triplanar_sharpness": float(f["crown_triplanar_sharpness"])}
