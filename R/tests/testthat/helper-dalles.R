# Aides des tests de prepare par dalles (et de tools/c20).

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
