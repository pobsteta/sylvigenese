# trees par dalles (mission 332, ADR 0012) : détection et houppiers du BRIEF / spec §4.3, dalle par
# dalle, à mémoire bornée. Même chaîne que prepare_trees() : seules la détection et la segmentation
# changent de découpage ; detect_trees() et segment_crowns() sont appelées telles quelles.
#
# Principe : le MNH est découpé en dalles de `trees.tile_m` mètres (comptées en cellules depuis son
# coin nord-ouest). Chaque dalle est lue avec une marge de `trees.margin_m` mètres ; les sommets et
# les houppiers sont calculés sur cette fenêtre ; un arbre n'appartient qu'à la dalle qui contient
# sa cime (la marge ne sert qu'au calcul). Ni doublon, ni manque.
#
# Limite (dite à l'ADR 0012) : la croissance de région est une concurrence de proche en proche ;
# aucune marge finie ne garantit l'identité en toute rigueur. L'identité est testée et mesurée.

#' Réglages du bloc `trees` de config.yml, ou NULL s'il est absent (mode d'un seul tenant). Tous
#' obligatoires : aucune valeur par défaut. `res` : maille du MNH (m).
trees_tile_settings <- function(cfg, res) {
  p <- cfg[["trees"]]
  if (is.null(p)) return(NULL)
  need <- function(ok, msg) if (!isTRUE(ok)) stop(paste0("config.yml : trees.", msg), call. = FALSE)
  multiple <- function(x) is.numeric(x) && length(x) == 1L && is.finite(x) && x > 0 &&
    abs(x / res - round(x / res)) < 1e-6
  min_margin <- TREES_CROWN_MAX_CR * res
  need(identical(p$mode, "tiles"),
       "mode : seule la valeur « tiles » existe (sans le bloc trees, le MNH est traité d'un seul tenant)")
  need(multiple(p$tile_m), "tile_m : côté de dalle en mètres, multiple de la maille du MNH, obligatoire")
  need(multiple(p$margin_m) && p$margin_m >= min_margin, sprintf(
    "margin_m : marge en mètres, multiple de la maille du MNH, au moins %s m (diamètre maximal d'un houppier), obligatoire",
    format(min_margin)))
  p
}

#' Sommets et houppiers du MNH `chm` (SpatRaster sur fichier) par dalles de `tile_m` avec une marge
#' de `margin_m` (m). Une dalle sans cellule forestière dans `forest` n'est pas traitée (aucun de
#' ses arbres ne serait gardé). Rend list(trees, na_cells, n_tiles, n_skipped) ; `trees` a les
#' colonnes et l'ordre du chemin d'un seul tenant : row, col, x, y, h, crown_area.
detect_trees_tiled <- function(chm, forest, tile_m, margin_m) {
  res <- terra::res(chm)[1]
  nr <- terra::nrow(chm); nc <- terra::ncol(chm)
  size <- as.integer(round(tile_m / res)); margin <- as.integer(round(margin_m / res))
  x0 <- terra::xmin(chm); y1 <- terra::ymax(chm)
  cells_ext <- function(r0, r1, c0, c1) {
    terra::ext(x0 + (c0 - 1) * res, x0 + c1 * res, y1 - r1 * res, y1 - (r0 - 1) * res)
  }
  tiles <- expand.grid(c0 = seq(1L, nc, by = size), r0 = seq(1L, nr, by = size))
  parts <- vector("list", nrow(tiles))
  na_cells <- 0
  n_skipped <- 0L
  for (i in seq_len(nrow(tiles))) {
    r0 <- tiles$r0[i]; c0 <- tiles$c0[i]
    r1 <- min(r0 + size - 1L, nr); c1 <- min(c0 + size - 1L, nc)
    core <- cells_ext(r0, r1, c0, c1)
    na_cells <- na_cells + sum(is.na(terra::values(terra::crop(chm, core), mat = FALSE)))
    in_forest <- !is.null(terra::intersect(terra::ext(forest), core)) &&
      any(terra::values(terra::crop(forest, core, snap = "out"), mat = FALSE) == 1, na.rm = TRUE)
    if (!in_forest) {
      n_skipped <- n_skipped + 1L
      next
    }
    wr0 <- max(1L, r0 - margin); wc0 <- max(1L, c0 - margin)
    window <- terra::crop(chm, cells_ext(wr0, min(nr, r1 + margin), wc0, min(nc, c1 + margin)))
    smooth <- smooth_chm(window)
    det <- detect_trees(window, smooth = smooth)
    det$crown_area <- segment_crowns(smooth, det) * res^2
    det$row <- as.integer(det$row + wr0 - 1L)
    det$col <- as.integer(det$col + wc0 - 1L)
    parts[[i]] <- det[det$row >= r0 & det$row <= r1 & det$col >= c0 & det$col <= c1, , drop = FALSE]
    rm(window, smooth, det)
    gc(verbose = FALSE)
  }
  out <- do.call(rbind, parts)
  if (is.null(out)) {
    out <- data.frame(row = integer(), col = integer(), x = numeric(), y = numeric(),
                      h = numeric(), crown_area = numeric())
  }
  # ordre et coordonnées du chemin d'un seul tenant (numéro de cellule du MNH entier)
  out <- out[order(out$row, out$col), , drop = FALSE]
  out$x <- terra::xFromCol(chm, out$col)
  out$y <- terra::yFromRow(chm, out$row)
  rownames(out) <- NULL
  list(trees = out, na_cells = na_cells, n_tiles = nrow(tiles), n_skipped = n_skipped)
}
