# Tests de prepare par dalles, mode « ser » (mission 276, ADR 0011, R/prepare_tiles.R).
# Le téléchargement est remplacé par une source locale (chm_source.kind = « dossier ») : aucun réseau.

racine_t <- Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../.."))

zone_t <- function() {
  zone <- tempfile("zone_t_"); dir.create(zone)
  file.copy(file.path(racine_t, "tests", "fixtures", "zone_fictive", "inputs"), zone, recursive = TRUE)
  zone
}

# Découpe le MNH du jeu fictif (0,5 m, 1 km) en dalles mnh_<x>_<yt>.tif de `tile_m` ; `fonction`, si donnée,
# remplace les valeurs par f(x du centre du pixel) ; `iign` : emprise décalée d'un demi-pixel (convention de l'IGN).
dalles_locales <- function(tile_m, iign = FALSE, fonction = NULL, sans = character()) {
  dir <- tempfile("dalles_"); dir.create(dir)
  chm <- terra::rast(file.path(racine_t, "tests", "fixtures", "zone_fictive", "inputs", "chm.tif"))
  for (x in seq(700000, 700999, by = tile_m)) for (yt in seq(6501000, 6500001, by = -tile_m)) {
    nm <- sprintf("%.0f_%.0f", x, yt)
    if (nm %in% sans) next
    if (is.null(fonction)) {
      t <- terra::crop(chm, terra::ext(x, x + tile_m, yt - tile_m, yt))
    } else {
      t <- terra::rast(xmin = x, xmax = x + tile_m, ymin = yt - tile_m, ymax = yt, resolution = 0.5, crs = "EPSG:2154")
      terra::values(t) <- fonction(terra::xFromCell(t, seq_len(terra::ncell(t))) - if (iign) 0.25 else 0)
    }
    if (iign) terra::ext(t) <- c(x - 0.25, x + tile_m - 0.25, yt - tile_m + 0.25, yt + 0.25)
    terra::writeRaster(t, file.path(dir, sprintf("mnh_%s.tif", nm)), overwrite = TRUE)
  }
  dir
}

cfg_dalles <- function(dir, tile_m = 200, transit = tempfile("transit_")) {
  cfg <- read_config(file.path(racine_t, "config.yml"))
  cfg$prepare <- list(mode = "ser", tile_m = tile_m, transit_dir = transit,
                      chm_source = list(kind = "dossier", dir = dir))
  cfg
}

val <- function(z, f) terra::values(terra::rast(file.path(z, f)), mat = FALSE)

test_that("zone fictive : le mode par dalles redonne grille, masque, SER et h0 du mode complet", {
  z1 <- zone_t(); z2 <- zone_t()
  cfg0 <- read_config(file.path(racine_t, "config.yml"))
  suppressMessages(prepare_grid(z1, cfg0, validate = FALSE))
  dalles <- dalles_locales(200)
  cfg <- cfg_dalles(dalles)
  suppressMessages(prepare_grid(z2, cfg, validate = FALSE))
  for (f in c("grid.tif", "forest_mask.tif", "ser.tif", "h0.tif")) expect_identical(val(z1, f), val(z2, f), info = f)
  expect_identical(readLines(file.path(z1, "ser.csv")), readLines(file.path(z2, "ser.csv")))
  # le MNH brut n'est jamais conservé : le dossier de transit est vide
  expect_length(list.files(cfg$prepare$transit_dir), 0L)
  # les entrées inutiles à la SER ne sont pas produites (et pas inventées)
  expect_false(file.exists(file.path(z2, "dtm.tif")))
  expect_false(file.exists(file.path(z2, "chm_date.tif")))
})

test_that("le mode par dalles passe le vrai validateur", {
  skip_if(system2("python3", c("-c", shQuote("import pyarrow")), stdout = FALSE, stderr = FALSE) != 0,
          "pyarrow absent : le validateur ne tourne pas (la CI l'a)")
  z <- zone_t()
  ancien <- Sys.getenv("SYLVIGENESE_VALIDATE", unset = NA)
  Sys.setenv(SYLVIGENESE_VALIDATE = file.path(racine_t, "contracts", "validate"))
  on.exit(if (is.na(ancien)) Sys.unsetenv("SYLVIGENESE_VALIDATE") else Sys.setenv(SYLVIGENESE_VALIDATE = ancien))
  expect_no_error(suppressMessages(prepare_grid(z, cfg_dalles(dalles_locales(500), 500))))
})

test_that("dalles de l'IGN décalées d'un demi-pixel : chaque pixel va à la cellule qui contient son centre", {
  z <- zone_t()
  f <- function(x) (x - 700000) / 10
  cfg <- cfg_dalles(dalles_locales(200, iign = TRUE, fonction = f))
  suppressMessages(prepare_grid(z, cfg, validate = FALSE))
  h0 <- terra::rast(file.path(z, "h0.tif"))
  # centres des pixels de la cellule [x0, x0 + 20[ : x0, x0 + 0,5, ..., x0 + 19,5 (40 valeurs)
  attendu <- function(x0) unname(stats::quantile(f(x0 + 0.5 * (0:39)), 0.95, type = 7))
  for (x0 in c(700000, 700020, 700400, 700980)) {
    expect_equal(terra::extract(h0, cbind(x0 + 10, 6500500))[1, 1], attendu(x0), tolerance = 1e-5, info = as.character(x0))
  }
})

test_that("une dalle brute est effacée du transit, même quand l'agrégation échoue", {
  dalles <- dalles_locales(200)
  # une dalle décalée d'un quart de pixel : aggregate_h0 la refuse
  f <- file.path(dalles, "mnh_700000_6501000.tif")
  r <- terra::rast(f); terra::ext(r) <- c(700000.1, 700200.1, 6500800, 6501000)
  tmp <- tempfile(fileext = ".tif"); terra::writeRaster(r, tmp); file.copy(tmp, f, overwrite = TRUE)
  cfg <- cfg_dalles(dalles)
  expect_error(suppressMessages(prepare_grid(zone_t(), cfg, validate = FALSE)), "pas aligné")
  expect_length(list.files(cfg$prepare$transit_dir), 0L)
})

test_that("une dalle sans LiDAR reste sans donnée, comptée au rapport, jamais comblée ; la reprise ne retélécharge pas", {
  z <- zone_t()
  dalles <- dalles_locales(200, sans = "700200_6500800")
  cfg <- cfg_dalles(dalles)
  suppressMessages(prepare_grid(z, cfg, validate = FALSE))
  h0 <- terra::rast(file.path(z, "h0.tif"))
  dans <- terra::extract(h0, cbind(700300, 6500700))[1, 1]   # dalle manquante
  hors <- terra::extract(h0, cbind(700100, 6500700))[1, 1]   # dalle voisine
  expect_true(is.na(dans))
  expect_false(is.na(hors))
  rap <- paste(readLines(file.path(z, "rapport_prepare.html"), encoding = "UTF-8"), collapse = "\n")
  expect_match(rap, "1 sans donnée LiDAR", fixed = TRUE)
  expect_match(rap, "1 dalle(s) sans donnée LiDAR, soit 100 cellule(s)", fixed = TRUE)
  # reprise : la source disparaît, les dalles déjà agrégées ne sont pas redemandées
  avant <- val(z, "h0.tif")
  unlink(dalles, recursive = TRUE)
  suppressMessages(prepare_grid(z, cfg, validate = FALSE))
  expect_identical(val(z, "h0.tif"), avant)
  # une autre taille de dalle sur les mêmes petits rasters est refusée
  cfg$prepare$tile_m <- 500
  expect_error(suppressMessages(prepare_grid(z, cfg, validate = FALSE)), "autre grille ou d'une autre taille")
})

test_that("les réglages du bloc prepare sont tous obligatoires, sans valeur par défaut", {
  cfg <- cfg_dalles(tempdir())
  for (k in c("tile_m", "transit_dir", "chm_source")) {
    c2 <- cfg; c2$prepare[[k]] <- NULL
    expect_error(prepare_grid(zone_t(), c2, validate = FALSE), paste0("prepare\\.", k))
  }
  c3 <- cfg; c3$prepare$mode <- "autre"
  expect_error(prepare_grid(zone_t(), c3, validate = FALSE), "prepare\\.mode")
  c4 <- cfg; c4$prepare$tile_m <- 130
  expect_error(prepare_grid(zone_t(), c4, validate = FALSE), "multiple de la maille")
  c5 <- cfg; c5$prepare$chm_source <- list(kind = "dossier")
  expect_error(prepare_grid(zone_t(), c5, validate = FALSE), "chm_source\\.dir")
})
