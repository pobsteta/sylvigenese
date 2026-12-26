# prepare par dalles : la zone tampon de dispersion (mission 355 ; spec §7, avenant à l'ADR 0011).
#
# Étape du BRIEF codée ici : autour de la zone, une couronne de la largeur du noyau de dispersion
# (simulate.regeneration.kernel_truncation_cells cellules, soit K x la maille), dont les cellules ne
# sont que des SOURCES de graines. La couronne se mesure au CONTOUR de la zone
# (inputs/zone_contour.gpkg), pas aux bords du rectangle de la grille.
#
# Les sorties de la zone (grid, forest_mask, ser, h0) ne changent ni d'emprise ni de sens. Le tampon
# va dans trois fichiers à part, sur une grille élargie (rectangle du contour + K cellules) :
#   buffer_mask.tif         1 = cellule du tampon (centre hors contour, à K x maille au plus du
#                           contour, et non forestière de la zone), 0 sinon ;
#   buffer_forest_mask.tif  1 = cellule du tampon forestière, 0 sinon ;
#   buffer_h0.tif           h0 des cellules forestières du tampon, nodata ailleurs.

BUFFER_FILES <- c("buffer_mask.tif", "buffer_forest_mask.tif", "buffer_h0.tif")

#' Largeur du tampon en cellules, lue dans config.yml ; NULL si la clé est absente (aucun défaut).
buffer_width_cells <- function(cfg) {
  k <- cfg$simulate$regeneration$kernel_truncation_cells
  if (is.null(k)) return(NULL)
  if (!(is.numeric(k) && length(k) == 1L && k >= 1 && k %% 1 == 0)) {
    stop("config.yml : simulate.regeneration.kernel_truncation_cells : entier d'au moins 1 attendu", call. = FALSE)
  }
  as.integer(k)
}

#' Contour de la zone : union des polygones de inputs/zone_contour.gpkg.
read_zone_contour <- function(path) {
  sf::st_union(sf::st_make_valid(sf::st_geometry(read_layer_2154(path, "zone_contour"))))
}

#' Le contour en tronçons de 50 segments au plus, découpés une fois : chaque recherche passe par
#' l'index spatial et non par le contour entier (des milliers de km pour une SER).
contour_pieces <- function(contour) {
  rings <- sf::st_cast(sf::st_cast(sf::st_boundary(contour), "MULTILINESTRING"), "LINESTRING")
  pieces <- unlist(lapply(rings, function(l) {
    m <- unclass(l)
    lapply(seq(1L, nrow(m) - 1L, by = 50L), function(i) sf::st_linestring(m[i:min(i + 50L, nrow(m)), , drop = FALSE]))
  }), recursive = FALSE)
  sf::st_sfc(pieces, crs = sf::st_crs(contour))
}

#' Masque forestier restreint à la zone : les polygones à l'intérieur du contour sont gardés tels
#' quels, ceux qui le coupent sont découpés, les autres écartés. `outside_m2` : surface de forêt
#' donnée au-delà du contour.
clip_mask_to_zone <- function(mask_sf, contour) {
  g <- sf::st_geometry(mask_sf)
  cross <- lengths(sf::st_intersects(g, contour_pieces(contour))) > 0L
  inside <- seq_along(g) %in% unlist(sf::st_intersects(contour, g))   # contour en premier : géométrie préparée
  keep <- !cross & inside
  cut <- sf::st_intersection(sf::st_make_valid(g[cross]), contour)
  if (length(cut) > 0L) {
    mixed <- sf::st_geometry_type(cut) == "GEOMETRYCOLLECTION"
    if (any(mixed)) cut <- c(cut[!mixed], sf::st_collection_extract(cut[mixed], "POLYGON"))
    cut <- cut[sf::st_dimension(cut) == 2L]
  }
  zone <- c(g[keep], cut)
  if (length(zone) == 0L) stop("aucune forêt à l'intérieur du contour de la zone (inputs/zone_contour.gpkg)", call. = FALSE)
  list(zone = sf::st_sf(geometry = zone),
       outside_m2 = max(0, sum(as.numeric(sf::st_area(g))) - sum(as.numeric(sf::st_area(zone)))))
}

#' Grille élargie : le rectangle du contour (et de la zone) plus K cellules de chaque côté.
buffer_template <- function(tmpl, contour, k, res) {
  b <- as.numeric(sf::st_bbox(contour))   # xmin, ymin, xmax, ymax
  c_t <- grid_template(b, res)
  terra::rast(xmin = min(terra::xmin(c_t), terra::xmin(tmpl)) - k * res,
              xmax = max(terra::xmax(c_t), terra::xmax(tmpl)) + k * res,
              ymin = min(terra::ymin(c_t), terra::ymin(tmpl)) - k * res,
              ymax = max(terra::ymax(c_t), terra::ymax(tmpl)) + k * res,
              resolution = res, crs = GRID_CRS)
}

#' Cellules du tampon d'une dalle (vecteur logique, ordre de terra::values), avant retrait de la
#' forêt de la zone : centre hors du contour et à `width` mètres au plus d'un des tronçons `near`.
buffer_cells_of_tile <- function(tt, contour, near, width) {
  xy <- as.data.frame(terra::xyFromCell(tt, seq_len(terra::ncell(tt))))
  pts <- sf::st_geometry(sf::st_as_sf(xy, coords = c("x", "y"), crs = 2154))
  inside <- seq_along(pts) %in% unlist(sf::st_intersects(contour, pts))
  !inside & lengths(sf::st_is_within_distance(pts, near, dist = width)) > 0L
}

#' h0 d'une dalle pour le tampon : reprend la dalle de la zone si son emprise est la même ; sinon
#' la dalle du tampon (refaite si son emprise a changé), sous prepare_tiles/tampon/.
buffer_tile_h0 <- function(cfgp, t, res, tiles_dir, buffer_dir) {
  nm <- tile_name(t)
  tt <- tile_template(t, res)
  same <- function(f) file.exists(f) && isTRUE(all.equal(as.vector(terra::ext(terra::rast(f))), as.vector(terra::ext(tt))))
  zone_h0 <- file.path(tiles_dir, paste0("h0_", nm, ".tif"))
  if (same(zone_h0)) return(list(path = zone_h0, state = "zone", raw_bytes = 0))
  if (file.exists(file.path(tiles_dir, paste0("sans_donnee_", nm, ".txt")))) {
    return(list(path = NULL, state = "sans_donnee", raw_bytes = 0))
  }
  own <- file.path(buffer_dir, paste0("h0_", nm, ".tif"))
  if (file.exists(own) && !same(own)) unlink(own)
  p <- process_chm_tile(cfgp, t, res, buffer_dir)
  list(path = if (p$state == "agregee") own else NULL,
       state = if (p$state != "agregee") "sans_donnee" else if (isTRUE(p$resumed)) "reprise" else "faite",
       raw_bytes = p$raw_bytes)
}

#' Écrit les trois fichiers du tampon. `mask_all` : masque non découpé ; `mask_zone` : découpé.
write_buffer <- function(zone_dir, cfgp, res, tmpl, contour, k, mask_all, mask_zone, outside_m2,
                         tiles_dir, report) {
  big <- buffer_template(tmpl, contour, k, res)
  buffer_dir <- file.path(tiles_dir, "tampon")
  dir.create(buffer_dir, recursive = TRUE, showWarnings = FALSE)
  key <- paste(res, cfgp$tile_m, H0_PROBABILITY)
  key_path <- file.path(buffer_dir, "cle.txt")
  if (file.exists(key_path) && !identical(readLines(key_path, warn = FALSE), key)) {
    stop(sprintf("%s : dalles faites pour une autre maille ou taille de dalle ; effacer ce dossier", buffer_dir), call. = FALSE)
  }
  writeLines(key, key_path)

  paths <- file.path(zone_dir, BUFFER_FILES)
  open_out <- function(path, datatype) {
    r <- terra::rast(big)
    terra::writeStart(r, path, overwrite = TRUE, datatype = datatype,
                      NAflag = if (datatype == "INT2U") GRID_NODATA_UINT16 else GRID_NODATA_FLOAT,
                      gdal = GRID_GDAL_OPTIONS)
    r
  }
  rb <- open_out(paths[1], "INT2U"); rf <- open_out(paths[2], "INT2U"); rh <- open_out(paths[3], "FLT4S")
  closed <- FALSE
  on.exit(if (!closed) for (r in list(rb, rf, rh)) try(terra::writeStop(r), silent = TRUE), add = TRUE)

  tiles <- tile_table(big, cfgp$tile_m)
  pieces <- contour_pieces(contour)
  # tronçons à K cellules au plus de chaque dalle ; une dalle sans tronçon n'a aucune cellule de tampon
  boxes <- sf::st_sfc(lapply(seq_len(nrow(tiles)), function(i) {
    x <- tiles$x[i] + c(-k * res, cfgp$tile_m + k * res); y <- tiles$yt[i] + c(-cfgp$tile_m - k * res, k * res)
    sf::st_polygon(list(cbind(x[c(1, 2, 2, 1, 1)], y[c(1, 1, 2, 2, 1)])))
  }), crs = sf::st_crs(2154))
  near_contour <- sf::st_intersects(boxes, pieces)
  near_all <- tiles_near(tiles, cfgp$tile_m, sf::st_geometry(mask_all))
  near_zone <- tiles_near(tiles, cfgp$tile_m, sf::st_geometry(mask_zone))
  n <- c(cells = 0, forest = 0, h0_na = 0, zone = 0, faite = 0, reprise = 0, sans_donnee = 0)
  ncol_g <- terra::ncol(big)
  for (yt in unique(tiles$yt)) {
    in_row <- which(tiles$yt == yt)
    nr <- round((tiles$cy1[in_row[1]] - tiles$cy0[in_row[1]]) / res)
    row0 <- round((terra::ymax(big) - tiles$cy1[in_row[1]]) / res) + 1L
    mB <- matrix(0, nr, ncol_g); mF <- matrix(0, nr, ncol_g); mH <- matrix(NA_real_, nr, ncol_g)
    for (i in in_row) {
      t <- tiles[i, ]
      tt <- tile_template(t, res)
      cols <- round((t$cx0 - terra::xmin(big)) / res) + seq_len(terra::ncol(tt))
      if (length(near_contour[[i]]) == 0L) next
      b <- buffer_cells_of_tile(tt, contour, pieces[near_contour[[i]]], k * res)
      if (!any(b)) next
      forest_of <- function(m, near) {
        if (length(near) == 0L) return(rep(FALSE, length(b)))
        terra::values(forest_by_share(m[near, ], tt), mat = FALSE) == 1
      }
      b <- b & !forest_of(mask_zone, near_zone[[i]])
      f <- b & forest_of(mask_all, near_all[[i]])
      as_m <- function(v) matrix(v, nrow = terra::nrow(tt), byrow = TRUE)
      mB[, cols] <- as_m(as.numeric(b)); mF[, cols] <- as_m(as.numeric(f))
      n[["cells"]] <- n[["cells"]] + sum(b); n[["forest"]] <- n[["forest"]] + sum(f)
      if (!any(f)) next   # aucune source de graines possible : pas de MNH à demander
      p <- buffer_tile_h0(cfgp, t, res, tiles_dir, buffer_dir)
      n[[p$state]] <- n[[p$state]] + 1
      h <- if (is.null(p$path)) rep(NA_real_, length(f)) else terra::values(terra::rast(p$path), mat = FALSE)
      h[!f] <- NA_real_
      mH[, cols] <- as_m(h)
      n[["h0_na"]] <- n[["h0_na"]] + sum(is.na(h) & f)
    }
    terra::writeValues(rb, strip_values(mB), row0, nr)
    terra::writeValues(rf, strip_values(mF), row0, nr)
    terra::writeValues(rh, strip_values(mH), row0, nr)
  }
  for (r in list(rb, rf, rh)) terra::writeStop(r)
  closed <- TRUE

  report_add(report, "Zone tampon", sprintf(
    "tampon de %d cellule(s) (%s m) au-delà du contour de la zone : %d cellule(s), dont %d forestière(s) ; sources de graines seulement, rangées à part (%s), sur une grille de %d colonnes x %d lignes, x de %s à %s, y de %s à %s",
    k, fr_num(k * res), n[["cells"]], n[["forest"]], paste(BUFFER_FILES, collapse = ", "),
    terra::ncol(big), terra::nrow(big), fr_num(terra::xmin(big), 1), fr_num(terra::xmax(big), 1),
    fr_num(terra::ymin(big), 1), fr_num(terra::ymax(big), 1)))
  report_add(report, "Zone tampon", sprintf(
    "%d cellule(s) du tampon sans forêt connue : le masque ne permet pas de distinguer « hors forêt » de « sans donnée » ; rien n'est inventé",
    n[["cells"]] - n[["forest"]]))
  if (outside_m2 < res^2) report_add(report, "Zone tampon", sprintf(
    "le masque forestier s'arrête au contour : AUCUNE donnée de forêt au-delà ; les %d cellule(s) du tampon n'envoient pas de graines venues de l'extérieur (compléter inputs/forest_mask.gpkg)",
    n[["cells"]]))
  report_add(report, "Zone tampon", sprintf(
    "h0 du tampon : %d dalle(s) reprise(s) de la zone, %d faite(s), %d reprise(s) du tampon, %d sans donnée LiDAR ; %d cellule(s) forestière(s) sans h0",
    n[["zone"]], n[["faite"]], n[["reprise"]], n[["sans_donnee"]], n[["h0_na"]]))
  report_add(report, "Zone tampon", "simulate ne lit pas encore ces fichiers : sa couronne reste vide d'arbres (simulate/src/dispersion.rs)")
  paths
}
