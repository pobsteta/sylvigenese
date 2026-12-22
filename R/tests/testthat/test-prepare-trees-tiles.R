# Tests de trees par dalles (mission 332, ADR 0012, R/prepare_trees_tiles.R). Critère : par dalles,
# les mêmes arbres (mêmes attributs, même ordre) que le MNH traité d'un seul tenant.
# MNH synthétique de 120 m x 120 m à 0,5 m, grille forestière de 20 m, EPSG:2154.

mnh_cones <- function(arbres, taille = 120, res = 0.5) {
  r <- terra::rast(xmin = 700000, xmax = 700000 + taille, ymin = 6500000,
                   ymax = 6500000 + taille, resolution = res, crs = "EPSG:2154")
  xy <- terra::xyFromCell(r, seq_len(terra::ncell(r)))
  v <- numeric(terra::ncell(r))
  for (i in seq_len(nrow(arbres))) {
    d2 <- ((xy[, 1] - arbres$x[i])^2 + (xy[, 2] - arbres$y[i])^2) / arbres$r[i]^2
    v <- pmax(v, ifelse(d2 < 1, arbres$h[i] * (1 - d2), 0))
  }
  f <- tempfile(fileext = ".tif")
  terra::writeRaster(terra::setValues(r, v), f, datatype = "FLT4S", NAflag = -9999)
  terra::rast(f)
}

# Grille forestière de 20 m sur les mêmes 120 m : 1 partout, sauf dans `sans_foret(x, y)`.
grille_foret <- function(sans_foret = function(x, y) rep(FALSE, length(x))) {
  r <- terra::rast(xmin = 700000, xmax = 700120, ymin = 6500000, ymax = 6500120,
                   resolution = 20, crs = "EPSG:2154")
  xy <- terra::xyFromCell(r, seq_len(terra::ncell(r)))
  terra::setValues(r, ifelse(sans_foret(xy[, 1], xy[, 2]), 0, 1))
}

# Peuplement serré (houppiers en concurrence), tirage à graine fixe ; un arbre posé exactement sur
# le coin des dalles de 40 m (700040 ; 6500080) pour le cas à cheval.
peuplement <- function() {
  set.seed(332)
  g <- expand.grid(x = seq(4, 116, by = 7), y = seq(4, 116, by = 7))
  a <- data.frame(x = 700000 + g$x + runif(nrow(g), -2, 2), y = 6500000 + g$y + runif(nrow(g), -2, 2),
                  h = runif(nrow(g), 9, 30), r = runif(nrow(g), 3, 6))
  a <- a[abs(a$x - 700040) > 6 | abs(a$y - 6500080) > 6, ]
  rbind(a, data.frame(x = 700040, y = 6500080, h = 33, r = 5))
}

d_un_tenant <- function(chm) {
  smooth <- smooth_chm(chm)
  d <- detect_trees(chm, smooth = smooth)
  d$crown_area <- segment_crowns(smooth, d) * terra::res(chm)[1]^2
  d[, c("row", "col", "x", "y", "h", "crown_area")]
}

test_that("par dalles : les mêmes arbres et les mêmes houppiers que d'un seul tenant", {
  chm <- mnh_cones(peuplement())
  attendu <- d_un_tenant(chm)
  expect_gt(nrow(attendu), 150)
  t <- detect_trees_tiled(chm, grille_foret(), tile_m = 40, margin_m = 20)
  expect_equal(t$n_tiles, 9L)
  expect_equal(t$trees, attendu, tolerance = 0, ignore_attr = TRUE)
  expect_equal(t$na_cells, 0)
})

test_that("un arbre à cheval sur quatre dalles est compté une seule fois", {
  chm <- mnh_cones(peuplement())
  a <- detect_trees_tiled(chm, grille_foret(), tile_m = 40, margin_m = 20)$trees
  coin <- a[abs(a$x - 700040) < 2 & abs(a$y - 6500080) < 2, ]
  expect_equal(nrow(coin), 1L)
  expect_equal(anyDuplicated(a[, c("row", "col")]), 0L)
})

test_that("mutation : sans marge, l'identité est perdue (le test voit les bords)", {
  chm <- mnh_cones(peuplement())
  sans_marge <- detect_trees_tiled(chm, grille_foret(), tile_m = 40, margin_m = 0)$trees
  expect_false(isTRUE(all.equal(sans_marge, d_un_tenant(chm), tolerance = 0, check.attributes = FALSE)))
})

test_that("une dalle sans forêt n'est pas traitée ; les arbres des autres dalles sont inchangés", {
  chm <- mnh_cones(peuplement())
  est <- function(x, y) x > 700080 & y < 6500040      # la dalle sud-est entière
  t <- detect_trees_tiled(chm, grille_foret(est), tile_m = 40, margin_m = 20)
  expect_equal(t$n_skipped, 1L)
  attendu <- d_un_tenant(chm)
  attendu <- attendu[!est(attendu$x, attendu$y), ]
  expect_equal(t$trees, attendu, tolerance = 0, ignore_attr = TRUE)
  vide <- detect_trees_tiled(chm, grille_foret(function(x, y) rep(TRUE, length(x))), 40, 20)
  expect_equal(nrow(vide$trees), 0L)
  expect_equal(vide$n_skipped, 9L)
})

test_that("le bloc trees : absent = un seul tenant ; incomplet ou marge trop petite : refus", {
  expect_null(trees_tile_settings(list(), 0.5))
  ok <- list(mode = "tiles", tile_m = 1000, margin_m = 50)
  expect_equal(trees_tile_settings(list(trees = ok), 0.5), ok)
  refus <- function(p, motif) expect_error(trees_tile_settings(list(trees = p), 0.5), motif)
  refus(modifyList(ok, list(mode = "autre")), "trees\\.mode")
  refus(ok[c("mode", "margin_m")], "trees\\.tile_m")
  refus(ok[c("mode", "tile_m")], "trees\\.margin_m")
  refus(modifyList(ok, list(margin_m = 11.5)), "trees\\.margin_m")
  refus(modifyList(ok, list(tile_m = 100.3)), "trees\\.tile_m")
})
