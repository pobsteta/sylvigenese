## Terrain d'un bloc (plan T6) : la MNT de la grille de simulation (20 m, ADR 0009 ; `ground.resolution_m`) (`ground.z`, altitudes NGF-IGN69 aux centres de cellule, ligne 0 au
## nord), PAS le LiDAR à 1 m : le sol est lisse (dit à l'écran). Les hauteurs rendues sont relatives à l'origine du bloc.
extends RefCounted

const Frame := preload("res://scripts/frame.gd")


## Altitude (m, relative à origin.z) au point (x, y) du bloc : interpolation bilinéaire entre centres de cellule, valeur du
## bord au-delà du premier et du dernier centre.
static func height_at(block: Dictionary, x: float, y: float) -> float:
	var g: Dictionary = block["ground"]
	var res := float(g["resolution_m"])
	var nx := int(g["nx"])
	var ny := int(g["ny"])
	var fx := clampf(x / res - 0.5, 0.0, float(nx - 1))
	var fy := clampf((float(ny) * res - y) / res - 0.5, 0.0, float(ny - 1))
	var j0 := mini(int(floor(fx)), nx - 2)
	var i0 := mini(int(floor(fy)), ny - 2)
	var tx := fx - float(j0)
	var ty := fy - float(i0)
	var z: Array = g["z"]
	var a: float = lerpf(float(z[i0 * nx + j0]), float(z[i0 * nx + j0 + 1]), tx)
	var b: float = lerpf(float(z[(i0 + 1) * nx + j0]), float(z[(i0 + 1) * nx + j0 + 1]), tx)
	return lerpf(a, b, ty) - float(block["origin"]["z"])


## Couvert des houppiers en chaque sommet du maillage (mission 278, sous-bois selon le couvert). Par cellule de la maille du
## bloc (ground.resolution_m, nx x ny) : surface des houppiers pi (cw/2)^2 des arbres de hauteur >= `min_height_m` dont le pied
## tombe dans la cellule, divisée par la surface de la cellule, bornée à 1 ; un arbre n'est compté que dans sa cellule (sa
## cellule est calculée directement : coût en O(nombre d'arbres)). Le sommet prend la moyenne des cellules voisines (3 x 3
## autour de la cellule du sommet). Les sommets d'arête du bloc ne voient pas le bloc voisin : la moyenne n'y porte que sur
## les cellules du bloc, une bande plus claire est possible aux jointures (laissé en l'état : illustration). Rien n'est écrit
## dans les résultats. Rend un tableau [r * xs.size() + c], r et c comme dans build_mesh.
static func cover_grid(trees: Array, xs: PackedFloat32Array, ys: PackedFloat32Array, res: float, nx: int, ny: int, min_height_m: float) -> PackedFloat32Array:
	var cells := PackedFloat32Array()
	cells.resize(nx * ny)
	for t in trees:
		if float(t["h"]) < min_height_m or float(t["cw"]) <= 0.0:
			continue
		var jx := clampi(floori(float(t["x"]) / res), 0, nx - 1)
		var iy := clampi(floori(float(t["y"]) / res), 0, ny - 1)
		cells[iy * nx + jx] += PI * pow(float(t["cw"]) / 2.0, 2.0) / (res * res)
	for k in range(cells.size()):
		cells[k] = minf(cells[k], 1.0)
	var out := PackedFloat32Array()
	out.resize(xs.size() * ys.size())
	for r in range(ys.size()):
		var cy := clampi(floori(ys[r] / res), 0, ny - 1)
		for c in range(xs.size()):
			var cx := clampi(floori(xs[c] / res), 0, nx - 1)
			var sum := 0.0
			var n := 0
			for dy in range(maxi(cy - 1, 0), mini(cy + 1, ny - 1) + 1):
				for dx in range(maxi(cx - 1, 0), mini(cx + 1, nx - 1) + 1):
					sum += cells[dy * nx + dx]
					n += 1
			out[r * xs.size() + c] = sum / float(n)
	return out


## Maillage du terrain en coordonnées de Godot (repère T6), relatif à l'origine du bloc ; les bords sont prolongés jusqu'à
## l'arête du bloc pour que deux blocs voisins se touchent. `understory` ({min_height_m, darkening}, vide : sol
## uni) : la couleur de sommet vaut 1 - darkening x couvert, le sol s'assombrit sous les houppiers (mission 278).
static func build_mesh(block: Dictionary, understory: Dictionary = {}) -> ArrayMesh:
	var g: Dictionary = block["ground"]
	var res := float(g["resolution_m"])
	var nx := int(g["nx"])
	var ny := int(g["ny"])
	var xs := PackedFloat32Array([0.0])
	for j in range(nx):
		xs.append((float(j) + 0.5) * res)
	xs.append(float(nx) * res)
	var ys := PackedFloat32Array([float(ny) * res])
	for i in range(ny):
		ys.append(float(ny) * res - (float(i) + 0.5) * res)
	ys.append(0.0)
	var cover := PackedFloat32Array()
	if not understory.is_empty():
		cover = cover_grid(block["trees"], xs, ys, res, nx, ny, float(understory["min_height_m"]))
	var dark := float(understory["darkening"]) if not understory.is_empty() else 0.0
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for r in range(ys.size() - 1):
		for c in range(xs.size() - 1):
			var p00 := Frame.block_to_godot(xs[c], ys[r], height_at(block, xs[c], ys[r]))
			var p10 := Frame.block_to_godot(xs[c + 1], ys[r], height_at(block, xs[c + 1], ys[r]))
			var p01 := Frame.block_to_godot(xs[c], ys[r + 1], height_at(block, xs[c], ys[r + 1]))
			var p11 := Frame.block_to_godot(xs[c + 1], ys[r + 1], height_at(block, xs[c + 1], ys[r + 1]))
			var idx := [r * xs.size() + c, r * xs.size() + c + 1, (r + 1) * xs.size() + c + 1, r * xs.size() + c, (r + 1) * xs.size() + c + 1, (r + 1) * xs.size() + c]
			var pts := [p00, p10, p11, p00, p11, p01]
			for k in range(6):
				var f := 1.0 - dark * (cover[idx[k]] if cover.size() > 0 else 0.0)
				st.set_color(Color(f, f, f))
				st.add_vertex(pts[k])
	st.generate_normals()
	return st.commit()
