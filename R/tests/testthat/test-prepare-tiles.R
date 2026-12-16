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
      # les centres vrais sont ceux de l'emprise décalée : x - 0,25 et y + 0,25 par rapport à l'emprise posée ici
      cel <- seq_len(terra::ncell(t))
      terra::values(t) <- fonction(terra::xFromCell(t, cel) - if (iign) 0.25 else 0,
                                   terra::yFromCell(t, cel) + if (iign) 0.25 else 0)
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

# Cellules (ordre de terra::values) des dalles dont un h0 de dalle existe sous prepare_tiles/
tuile_traitee <- function(z, tm, h2) {
  g <- terra::rast(file.path(z, "h0.tif"))
  xy <- terra::xyFromCell(g, seq_len(terra::ncell(g)))
  nom <- paste0("h0_", sprintf("%.0f_%.0f", floor(xy[, 1] / tm) * tm, ceiling(xy[, 2] / tm) * tm), ".tif")
  nom %in% list.files(file.path(z, "prepare_tiles"), "^h0_.*[.]tif$")
}

# Remplace une fonction de l'environnement global (où R/*.R est lu) le temps du test (local_mocked_bindings veut un paquet).
remplacer <- function(nom, f, env = globalenv(), cadre = parent.frame()) {
  ancien <- get(nom, envir = env); assign(nom, f, envir = env)
  withr::defer(assign(nom, ancien, envir = env), envir = cadre)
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

test_that("dalles de l'IGN décalées d'un demi-pixel : chaque pixel va à la cellule qui contient son centre (x et y)", {
  z <- zone_t()
  f <- function(x, y) (x - 700000) / 10 + (y - 6500000) / 7
  cfg <- cfg_dalles(dalles_locales(200, iign = TRUE, fonction = f))
  suppressMessages(prepare_grid(z, cfg, validate = FALSE))
  h0 <- terra::rast(file.path(z, "h0.tif"))
  # centres de la cellule [x0, x0 + 20[ x ]y0, y0 + 20] : x0 + 0,5 k (k = 0..39), y0 + 0,5 k (k = 1..40) ;
  # un centre sur une limite va vers l'est en x et vers le sud en y
  attendu <- function(x0, y0) {
    g <- expand.grid(x = x0 + 0.5 * (0:39), y = y0 + 0.5 * (1:40))
    unname(stats::quantile(f(g$x, g$y), 0.95, type = 7))
  }
  for (p in list(c(700000, 6500000), c(700020, 6500100), c(700400, 6500500), c(700980, 6500980))) {
    expect_equal(terra::extract(h0, cbind(p[1] + 10, p[2] + 10))[1, 1], attendu(p[1], p[2]),
                 tolerance = 1e-5, info = paste(p, collapse = " "))
  }
})

test_that("emprise du GetMap : décalée d'un demi-pixel comme aggregate_h0 la lit", {
  b <- chm_wms_bbox(862000, 6951000, 1000)
  expect_equal(b, c(861999.75, 6950000.25, 862999.75, 6951000.25))   # xmin, ymin, xmax, ymax
  # la même emprise, posée sur une grille de 20 m, est acceptée comme décalage d'un demi-pixel
  r <- terra::rast(xmin = b[1], xmax = b[3], ymin = b[2], ymax = b[4], resolution = 0.5, crs = GRID_CRS)
  terra::values(r) <- 1
  tmpl <- terra::rast(xmin = 862000, xmax = 863000, ymin = 6950000, ymax = 6951000, resolution = 20, crs = GRID_CRS)
  expect_no_error(h <- aggregate_h0(r, tmpl))
  expect_true(all(terra::values(h) == 1))
})

test_that("une réponse WMS toute NaN (dalle absente de l'IGN) est une dalle sans donnée, jamais agrégée à 0", {
  dalles <- dalles_locales(200)
  f <- file.path(dalles, "mnh_700200_6500800.tif")
  r <- terra::rast(f); terra::values(r) <- NaN
  tmp <- tempfile(fileext = ".tif"); terra::writeRaster(r, tmp); file.copy(tmp, f, overwrite = TRUE)
  z <- zone_t()
  suppressMessages(prepare_grid(z, cfg_dalles(dalles), validate = FALSE))
  expect_true(is.na(terra::extract(terra::rast(file.path(z, "h0.tif")), cbind(700300, 6500700))[1, 1]))
  expect_true(file.exists(file.path(z, "prepare_tiles", "sans_donnee_700200_6500800.txt")))
})

test_that("WMS : une réponse vide est redemandée ; trois réponses vides font une dalle sans donnée", {
  t <- data.frame(x = 700000, yt = 6501000, cx0 = 700000, cx1 = 700200, cy0 = 6500800, cy1 = 6501000)
  reponse <- function(dest, valeur) {
    r <- terra::rast(xmin = 699999.75, xmax = 700199.75, ymin = 6500800.25, ymax = 6501000.25, resolution = 0.5, crs = "EPSG:2154")
    terra::values(r) <- valeur; terra::writeRaster(r, dest, overwrite = TRUE); TRUE
  }
  cfgp <- function() list(tile_m = 200, transit_dir = tempfile("transit_"), chm_source = list(kind = "wms"))
  appels <- 0
  remplacer("pause_wms", function(secondes) NULL)
  # NaN puis valide : agrégée
  remplacer("fetch_chm_tile", function(src, t, tile_m, dest) { appels <<- appels + 1; reponse(dest, if (appels == 1) NaN else 7) })
  td <- tempfile("tuiles_"); dir.create(td)
  expect_identical(process_chm_tile(cfgp(), t, 20, td)$state, "agregee")
  expect_equal(appels, 2)
  expect_true(file.exists(file.path(td, "h0_700000_6501000.tif")))
  # trois NaN : marqueur
  appels <- 0
  remplacer("fetch_chm_tile", function(src, t, tile_m, dest) { appels <<- appels + 1; reponse(dest, NaN) })
  td2 <- tempfile("tuiles_"); dir.create(td2)
  expect_identical(process_chm_tile(cfgp(), t, 20, td2)$state, "sans_donnee")
  expect_equal(appels, 3)
  expect_true(file.exists(file.path(td2, "sans_donnee_700000_6501000.txt")))
  expect_false(file.exists(file.path(td2, "h0_700000_6501000.tif")))
})

test_that("Couchey (données hors dépôt) : le mode par dalles redonne le mode complet", {
  src <- Sys.getenv("SYLVIGENESE_COUCHEY", unset = file.path(racine_t, "data", "couchey", "inputs"))
  skip_if(!all(file.exists(file.path(src, c("chm.tif", "forest_mask.gpkg", "ser.gpkg")))),
          paste0("données de Couchey absentes (", src, ") : hors dépôt, selon la convention du projet ; variable SYLVIGENESE_COUCHEY pour un autre emplacement"))
  z1 <- tempfile("couchey1_"); z2 <- tempfile("couchey2_")
  # mode complet : toutes les entrées de Couchey, par lien (lecture seule ; prepare n'écrit que sous la zone)
  dir.create(z1); file.symlink(normalizePath(src), file.path(z1, "inputs"))
  dir.create(file.path(z2, "inputs"), recursive = TRUE)
  file.copy(file.path(src, c("forest_mask.gpkg", "ser.gpkg")), file.path(z2, "inputs"))
  chm <- terra::rast(file.path(src, "chm.tif"))
  tuiles <- tempfile("dalles_couchey_"); dir.create(tuiles)
  transit <- tempfile("transit_")
  on.exit(unlink(c(z1, z2, tuiles, transit), recursive = TRUE), add = TRUE)
  tm <- 1000
  e <- terra::ext(chm)
  # le MNH de Couchey est dans la convention de l'IGN (décalé d'un demi-pixel) : les dalles le sont aussi
  for (x in seq(floor(e$xmin / tm) * tm, e$xmax - 1e-6, by = tm)) for (yt in seq(ceiling(e$ymax / tm) * tm, e$ymin + 1e-6, by = -tm)) {
    d <- terra::ext(max(x - 0.25, e$xmin), min(x + tm - 0.25, e$xmax), max(yt - tm + 0.25, e$ymin), min(yt + 0.25, e$ymax))
    if (d$xmin >= d$xmax || d$ymin >= d$ymax) next
    terra::writeRaster(terra::crop(chm, d), file.path(tuiles, sprintf("mnh_%.0f_%.0f.tif", x, yt)))
  }
  cfg0 <- read_config(file.path(racine_t, "config.yml"))
  suppressMessages(prepare_grid(z1, cfg0, validate = FALSE))
  suppressMessages(prepare_grid(z2, cfg_dalles(tuiles, tm, transit), validate = FALSE))
  # grille et SER : identiques au bit près
  for (f in c("grid.tif", "ser.tif")) expect_identical(val(z1, f), val(z2, f), info = f)
  # masque : terra::rasterize(cover = TRUE) sous-échantillonne selon la fenêtre ; seules des cellules au ras du seuil
  # de 50 % peuvent changer (mesuré sur Couchey : 22 cellules sur 88 084, parts exactes de 48 % à 53 %)
  m1 <- val(z1, "forest_mask.tif"); m2 <- val(z2, "forest_mask.tif")
  diff <- which(m1 != m2)
  expect_lt(length(diff), 0.001 * length(m1))
  if (length(diff) > 0L) {
    g <- terra::rast(file.path(z1, "forest_mask.tif"))
    u <- sf::st_union(sf::st_geometry(read_layer_2154(file.path(src, "forest_mask.gpkg"), "forest_mask")))
    for (k in diff) {
      xy <- terra::xyFromCell(g, k)
      box <- sf::st_as_sfc(sf::st_bbox(c(xmin = xy[1] - 10, ymin = xy[2] - 10, xmax = xy[1] + 10, ymax = xy[2] + 10), crs = sf::st_crs(2154)))
      share <- as.numeric(sf::st_area(sf::st_intersection(box, u))) / 400
      expect_true(share > 0.45 && share < 0.55, info = paste("cellule", k, "part exacte", share))
    }
  }
  # aucune dalle sans donnée ; h0 : identique sur toutes les cellules des dalles traitées (NaN compris) ; une cellule sans h0
  # dans le mode par dalles est hors de toute dalle qui touche le masque
  expect_length(list.files(file.path(z2, "prepare_tiles"), "^sans_donnee_"), 0L)
  h1 <- val(z1, "h0.tif"); h2 <- val(z2, "h0.tif")
  traitee <- tuile_traitee(z2, tm, h2)
  expect_true(any(traitee))
  expect_identical(h1[traitee], h2[traitee])
  expect_true(all(m2[!traitee] == 0))
  expect_length(list.files(transit), 0L)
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
