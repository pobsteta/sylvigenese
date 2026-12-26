# Zone tampon de prepare par dalles (mission 355, R/prepare_tampon.R). Zone fictive, contour non
# rectangulaire (en L), maille et dalles du jeu fictif ; aucun réseau.

L_contour <- rbind(c(700100, 6500100), c(700900, 6500100), c(700900, 6500500), c(700500, 6500500),
                   c(700500, 6500900), c(700100, 6500900), c(700100, 6500100))

# Zone fictive dont le masque couvre le carré `foret` et le contour est le L.
zone_tampon <- function(foret = c(700000, 6500000, 701000, 6501000), clip = FALSE, contour = TRUE) {
  z <- zone_t()
  L <- sf::st_sfc(sf::st_polygon(list(L_contour)), crs = 2154)
  f <- sf::st_as_sfc(sf::st_bbox(stats::setNames(foret, c("xmin", "ymin", "xmax", "ymax")), crs = sf::st_crs(2154)))
  if (clip) f <- sf::st_intersection(f, L)
  sf::st_write(sf::st_sf(geometry = f), file.path(z, "inputs", "forest_mask.gpkg"), layer = "forest_mask",
               delete_dsn = TRUE, quiet = TRUE)
  if (contour) sf::st_write(sf::st_sf(geometry = L), file.path(z, "inputs", "zone_contour.gpkg"),
                            layer = "zone_contour", quiet = TRUE)
  z
}

avec_k <- function(cfg, k) { cfg$simulate$regeneration$kernel_truncation_cells <- k; cfg }
prep <- function(z, cfg) suppressMessages(prepare_grid(z, cfg, validate = FALSE))
rapport <- function(z) paste(readLines(file.path(z, "rapport_prepare.html"), encoding = "UTF-8"), collapse = "\n")
sorties <- c("grid.tif", "forest_mask.tif", "ser.tif", "h0.tif")

# Distance d'un point au L et appartenance, calculées à la main (indépendamment du code).
attendu_tampon <- function(xy, k) {
  seg <- function(p, a, b) {
    d <- b - a; t <- pmin(1, pmax(0, ((p[, 1] - a[1]) * d[1] + (p[, 2] - a[2]) * d[2]) / sum(d^2)))
    sqrt((p[, 1] - a[1] - t * d[1])^2 + (p[, 2] - a[2] - t * d[2])^2)
  }
  dist <- do.call(pmin, lapply(1:6, function(i) seg(xy, L_contour[i, ], L_contour[i + 1, ])))
  x <- xy[, 1]; y <- xy[, 2]
  dedans <- x > 700100 & y > 6500100 & ((x < 700900 & y < 6500500) | (x < 700500 & y < 6500900))
  !dedans & dist <= k * 20
}

test_that("tampon de K cellules autour d'un contour en L, mesuré au contour ; K décalé d'une cellule se voit", {
  z <- zone_tampon(); dalles <- dalles_locales(200)
  k <- 4
  cfg <- avec_k(cfg_dalles(dalles), k)
  prep(z, cfg)
  b <- terra::rast(file.path(z, "buffer_mask.tif"))
  # grille élargie : rectangle du contour (ou de la zone) + K cellules
  expect_equal(as.vector(terra::ext(b)), c(xmin = 700020, xmax = 700980, ymin = 6500020, ymax = 6500980))
  xy <- terra::xyFromCell(b, seq_len(terra::ncell(b)))
  v <- val(z, "buffer_mask.tif") == 1
  expect_identical(v, attendu_tampon(xy, k))
  # mutation : K - 1 et K + 1 ne donnent pas le même tampon
  expect_false(identical(v, attendu_tampon(xy, k - 1)))
  expect_false(identical(v, attendu_tampon(xy, k + 1)))
  # l'angle rentrant du L : dans le rectangle, à plus de K cellules du contour, hors tampon
  expect_equal(terra::extract(b, cbind(700790, 6500790))[1, 1], 0)
  expect_equal(terra::extract(b, cbind(700530, 6500790))[1, 1], 1)
  # forêt du tampon et de la zone : disjointes ; h0 du tampon seulement sur sa forêt
  bf <- val(z, "buffer_forest_mask.tif"); bh <- val(z, "buffer_h0.tif")
  expect_identical(bf == 1, v)
  expect_true(all(is.na(bh[bf == 0])))
  expect_false(anyNA(bh[bf == 1]))
  fz <- terra::rast(file.path(z, "forest_mask.tif"))
  expect_equal(sum(terra::values(fz) == 1), (800 * 400 + 400 * 400) / 400)
  centres <- xy[v, ]
  expect_true(all(terra::extract(fz, centres)[, 1] %in% c(0, NA)))
  expect_match(rapport(z), "tampon de 4 cellule(s)", fixed = TRUE)
  expect_false(grepl("AUCUNE donnée de forêt", rapport(z), fixed = TRUE))
})

test_that("clé absente : sorties identiques avec ou sans contour, aucun fichier de tampon", {
  dalles <- dalles_locales(200)
  z1 <- zone_tampon(clip = TRUE, contour = FALSE); z2 <- zone_tampon(clip = TRUE)
  prep(z1, cfg_dalles(dalles)); prep(z2, cfg_dalles(dalles))
  for (f in sorties) expect_identical(val(z1, f), val(z2, f), info = f)
  expect_false(any(file.exists(file.path(z2, BUFFER_FILES))))
  expect_match(rapport(z2), "sa largeur n'est pas fixée", fixed = TRUE)
})

test_that("clé présente sans contour : rien d'ajouté, le rapport le dit", {
  z <- zone_tampon(contour = FALSE)
  prep(z, avec_k(cfg_dalles(dalles_locales(200)), 4))
  expect_false(any(file.exists(file.path(z, BUFFER_FILES))))
  expect_match(rapport(z), "zone_contour.gpkg", fixed = TRUE)
})

test_that("masque découpé au contour : le rapport le dit et compte les cellules", {
  z <- zone_tampon(clip = TRUE)
  prep(z, avec_k(cfg_dalles(dalles_locales(200)), 4))
  n <- sum(val(z, "buffer_mask.tif") == 1)
  expect_equal(sum(val(z, "buffer_forest_mask.tif")), 0)
  expect_match(rapport(z), sprintf("AUCUNE donnée de forêt au-delà ; les %d cellule(s)", n), fixed = TRUE)
})

test_that("élargir après coup : les dalles de la zone ne sont pas redemandées ; une dalle d'emprise changée est refaite", {
  dalles <- dalles_locales(200)
  z <- zone_tampon(clip = TRUE)
  prep(z, cfg_dalles(dalles))
  avant <- lapply(sorties, function(f) val(z, f))
  tuiles <- list.files(file.path(z, "prepare_tiles"), "^h0_", full.names = TRUE)
  dates <- file.mtime(tuiles)
  # la source perd les dalles de la zone : les redemander donnerait « sans donnée »
  unlink(file.path(dalles, sub("^h0_", "mnh_", basename(tuiles))))
  Sys.sleep(1.1)
  cfg <- avec_k(cfg_dalles(dalles), 4)
  # et le masque est complété au-delà du contour : la zone, elle, ne bouge pas
  file.copy(file.path(zone_tampon(), "inputs", "forest_mask.gpkg"), file.path(z, "inputs"), overwrite = TRUE)
  prep(z, cfg)
  expect_gt(sum(val(z, "buffer_forest_mask.tif")), 0)
  expect_identical(file.mtime(tuiles), dates)
  expect_identical(lapply(sorties, function(f) val(z, f)), avant)
  expect_length(list.files(file.path(z, "prepare_tiles"), "^sans_donnee_"), 0L)

  # une dalle du tampon dont l'emprise a changé est refaite, jamais reprise à tort
  dalles <- dalles_locales(200)
  t <- data.frame(x = 700000, yt = 6500200, cx0 = 700020, cx1 = 700200, cy0 = 6500020, cy1 = 6500200)
  d <- tempfile(); b <- file.path(d, "tampon"); dir.create(b, recursive = TRUE)
  cfgp <- cfg_dalles(dalles)$prepare
  expect_identical(buffer_tile_h0(cfgp, t, 20, d, b)$state, "faite")
  expect_identical(buffer_tile_h0(cfgp, t, 20, d, b)$state, "reprise")
  t$cx0 <- 700000
  p <- buffer_tile_h0(cfgp, t, 20, d, b)
  expect_identical(p$state, "faite")
  expect_equal(terra::xmin(terra::rast(p$path)), 700000)
})

test_that("le tampon passe le vrai validateur", {
  skip_if(system2("python3", c("-c", shQuote("import pyarrow")), stdout = FALSE, stderr = FALSE) != 0,
          "pyarrow absent : le validateur ne tourne pas (la CI l'a)")
  z <- zone_tampon()
  withr::local_envvar(SYLVIGENESE_VALIDATE = file.path(racine_t, "contracts", "validate"))
  expect_no_error(suppressMessages(prepare_grid(z, avec_k(cfg_dalles(dalles_locales(500), 500), 4))))
})
