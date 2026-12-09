# Extracted from test-prepare-trees.R:613

# prequel ----------------------------------------------------------------------
racine <- Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../.."))
zone_fictive <- file.path(racine, "tests", "fixtures", "zone_fictive")
mnh_synthetique <- function(arbres, taille = 40, res = 0.5) {
  r <- terra::rast(xmin = 700000, xmax = 700000 + taille, ymin = 6500000,
                   ymax = 6500000 + taille, resolution = res, crs = "EPSG:2154")
  xy <- terra::xyFromCell(r, seq_len(terra::ncell(r)))
  v <- numeric(terra::ncell(r))
  for (i in seq_len(nrow(arbres))) {
    d2 <- ((xy[, 1] - arbres$x[i])^2 + (xy[, 2] - arbres$y[i])^2) / arbres$r[i]^2
    v <- pmax(v, ifelse(d2 < 1, arbres$h[i] * (1 - d2), 0))
  }
  terra::setValues(r, v)
}
mnh_plateaux <- function(blocs, nl = 60, nc = 60) {
  r <- terra::rast(nrows = nl, ncols = nc, xmin = 700000, xmax = 700000 + nc / 2,
                   ymin = 6500000, ymax = 6500000 + nl / 2, crs = "EPSG:2154")
  m <- matrix(0, nl, nc)
  for (k in seq_len(nrow(blocs))) {
    m[blocs$l1[k]:blocs$l2[k], blocs$c1[k]:blocs$c2[k]] <- blocs$h[k]
  }
  terra::setValues(r, as.vector(t(m)))
}
coef_essai <- data.frame(species = c("09", "62", "64"), a = c(0.10, 0.20, 0.30),
                         b = c(1.12, 1.08, NA), c = c(0.20, NA, 0.10), stringsAsFactors = FALSE)
ecrire_biome <- function(dir, id, composition) {
  lignes <- c(sprintf("id: %s", id), "provisoire: true", "strates:", "  arboree:", "    composition:",
              sprintf("      \"%s\": %s", names(composition), composition))
  writeLines(lignes, file.path(dir, paste0(id, ".yml")))
}
config_depot <- file.path(racine, "config.yml")
avec_racine <- function(racine_tmp, code) {
  ancienne_racine <- Sys.getenv("SYLVIGENESE_ROOT", unset = NA)
  ancien_validateur <- Sys.getenv("SYLVIGENESE_VALIDATE", unset = NA)
  Sys.setenv(SYLVIGENESE_ROOT = racine_tmp,
             SYLVIGENESE_VALIDATE = file.path(racine, "contracts", "validate"))
  on.exit({
    if (is.na(ancienne_racine)) Sys.unsetenv("SYLVIGENESE_ROOT") else Sys.setenv(SYLVIGENESE_ROOT = ancienne_racine)
    if (is.na(ancien_validateur)) Sys.unsetenv("SYLVIGENESE_VALIDATE") else Sys.setenv(SYLVIGENESE_VALIDATE = ancien_validateur)
  }, add = TRUE)
  force(code)
}
zone_de <- function(racine_tmp) file.path(racine_tmp, "tests", "fixtures", "zone_fictive")
nouvelle_racine <- function() {
  r <- tempfile("racine_")
  zone <- zone_de(r)
  dir.create(zone, recursive = TRUE)
  file.copy(file.path(zone_fictive, c("inputs", "params")), zone, recursive = TRUE)
  file.copy(file.path(racine, "biomes"), r, recursive = TRUE)
  dir.create(file.path(r, "contracts"))
  file.copy(file.path(racine, "contracts", "species.csv"), file.path(r, "contracts"))
  r
}
lancer_avec_messages <- function(f, ...) {
  msgs <- character()
  status <- withCallingHandlers(
    f(...),
    message = function(m) { msgs <<- c(msgs, conditionMessage(m)); invokeRestart("muffleMessage") })
  list(status = status, messages = msgs)
}
chaine <- local({
  cache <- NULL
  function() {
    if (!is.null(cache)) return(cache)
    r <- nouvelle_racine()
    zone <- zone_de(r)
    res <- avec_racine(r, {
      sp <- lancer_avec_messages(run_prepare, config_depot)
      sb <- lancer_avec_messages(run_biomes, config_depot)
      chm <- terra::rast(file.path(zone, "inputs", "chm.tif"))
      terra::writeRaster(terra::crop(chm, terra::ext(700300, 700700, 6500400, 6500600)),
                         file.path(zone, "inputs", "chm.tif"), overwrite = TRUE,
                         datatype = "FLT4S", NAflag = -9999)
      st <- lancer_avec_messages(run_trees, config_depot)
      list(prepare = sp$status, biomes = sb$status, trees = st$status, messages = st$messages)
    })
    cache <<- c(list(racine = r, zone = zone), res)
    cache
  }
})
variante <- function(modif = function(zone) NULL) {
  base <- chaine()
  r <- tempfile("variante_")
  dir.create(r)
  file.copy(list.files(base$racine, full.names = TRUE), r, recursive = TRUE)
  zone <- zone_de(r)
  modif(zone)
  list(racine = r, zone = zone)
}
lire_arbres <- function(zone) {
  read_parquet_tbl(file.path(zone, "trees_init", "trees.parquet"))
}
lire_rapport <- function(zone) {
  paste(readLines(file.path(zone, "rapport_arbres.html"), encoding = "UTF-8"), collapse = "\n")
}
changer_allometrie <- function(zone, modif) {
  f <- file.path(zone, "params", "allometry.parquet")
  rows <- read_parquet_tbl(f)
  arrow::write_parquet(modif(rows), f)
}

# test -------------------------------------------------------------------------
v <- variante(function(zone) {
    unlink(file.path(zone, c("trees_init", "rapport_arbres.html")), recursive = TRUE)
    f <- file.path(zone, "inputs", "nemeton_stands.gpkg")
    s <- sf::st_read(f, layer = "stands", quiet = TRUE)
    doublon <- s[s$stand_id == "S03", ]
    doublon$stand_id <- "S03b"
    doublon$species_espar <- "61"
    sf::st_write(rbind(doublon, s), f, layer = "stands", delete_layer = TRUE, quiet = TRUE)
  })
avec_racine(v$racine, suppressMessages(prepare_trees(
    v$zone, cfg = list(), validate = FALSE, biomes_dir = file.path(v$racine, "biomes"),
    species_csv = file.path(v$racine, "contracts", "species.csv"))))
