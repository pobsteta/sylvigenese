# Passe 2 de C20 (mission 331) : h0 à 20 m de TOUTES les dalles de 1 km touchant le contour d'une SER,
# puis, quand le masque forestier existe, assemblage par `prepare` en mode « ser » (ADR 0011).
# Étape du BRIEF codée ici : la préparation de la grille de 20 m (h0 = percentile 95 du MNH).
#
# Pourquoi en deux temps : `prepare` exige forest_mask.gpkg (BD Forêt V2), absent pour C20. h0 ne dépend
# pas du masque (il ne sert qu'à choisir les dalles) : on agrège donc toutes les dalles du contour, avec la
# fonction de dalle de `prepare` (process_chm_tile : téléchargement, agrégation, effacement du brut,
# marqueur « sans donnée »), en dalles ENTIÈRES rangées sous <zone>/h0_tuiles/.
#
# Usage (depuis la racine du dépôt) :
#   Rscript tools/c20/passe2.R calculer   --config <zone>/config.yml --ser-zip <ser_l93.zip> --ser C20 \
#           --mount /media/pascal/data1 [--min-free-gb 50] [--limit N] [--tiles x_yt,x_yt]
#   Rscript tools/c20/passe2.R assembler  --config <zone>/config.yml   (inputs/forest_mask.gpkg et ser.gpkg)
# Le dossier de la zone est celui de config.yml. Codes de sortie : 0 fini, 2 erreur, 3 source injoignable,
# 4 disque sous le plancher, 5 point de montage absent.

# Attentes (secondes) entre deux essais d'une dalle qui échoue (réseau, IGN qui refuse) : ~6 h au total.
ATTENTES_S <- c(60, 300, 900, 1800, 3600, 3600, 3600, 3600, 3600)

arret <- function(code, msg) {
  structure(class = c("arret_passe2", "error", "condition"), list(message = msg, call = NULL, code = code))
}

lire_args <- function(args) {
  o <- list(); i <- 1L
  while (i <= length(args)) {
    if (!startsWith(args[i], "--") || i == length(args)) stop("argument inattendu : ", args[i], call. = FALSE)
    o[[substring(args[i], 3L)]] <- args[i + 1L]; i <- i + 2L
  }
  o
}

libre_go <- function(dir) {
  l <- system2("df", c("-Pk", shQuote(dir)), stdout = TRUE)
  as.numeric(strsplit(l[length(l)], "[[:space:]]+")[[1]][4]) * 1024 / 1e9
}

#' Dalles ENTIÈRES de tile_m touchant le contour, du nord au sud puis d'ouest en est.
dalles_du_contour <- function(contour, tile_m, res) {
  g <- tile_table(grid_template(sf::st_bbox(contour), res), tile_m)
  g$cx0 <- g$x; g$cx1 <- g$x + tile_m; g$cy0 <- g$yt - tile_m; g$cy1 <- g$yt
  boites <- sf::st_sfc(lapply(seq_len(nrow(g)), function(i) sf::st_polygon(list(rbind(
    c(g$cx0[i], g$cy0[i]), c(g$cx1[i], g$cy0[i]), c(g$cx1[i], g$cy1[i]), c(g$cx0[i], g$cy1[i]), c(g$cx0[i], g$cy0[i]))))),
    crs = sf::st_crs(2154))
  g[lengths(sf::st_intersects(boites, sf::st_geometry(contour))) > 0L, , drop = FALSE]
}

etat_dalle <- function(dir, nm) {
  if (file.exists(file.path(dir, paste0("h0_", nm, ".tif")))) "agregee"
  else if (file.exists(file.path(dir, paste0("sans_donnee_", nm, ".txt")))) "sans_donnee" else "a_faire"
}

#' Agrège les dalles `tiles` dans `tuiles` ; reprend celles déjà faites. `dormir` est neutralisé en test.
calculer <- function(tiles, cfgp, res, tuiles, zone_dir, min_free_gb = 50, limit = Inf,
                     dormir = Sys.sleep, attentes = ATTENTES_S) {
  dir.create(tuiles, recursive = TRUE, showWarnings = FALSE)
  unlink(list.files(cfgp$transit_dir, "^mnh_.*[.]tif$", full.names = TRUE))   # brut d'un calcul tué
  unlink(list.files(tuiles, "[.]tmp[.]tif$", full.names = TRUE))
  noms <- tile_name(tiles)
  etats <- vapply(noms, function(n) etat_dalle(tuiles, n), "")
  restantes <- which(etats == "a_faire")
  restantes <- restantes[seq_len(min(length(restantes), limit))]
  faites <- sum(etats != "a_faire"); vides <- sum(etats == "sans_donnee")
  debut <- Sys.time(); n <- 0L
  avancement <- function() {
    total <- nrow(tiles); par_dalle <- as.numeric(difftime(Sys.time(), debut, units = "secs")) / max(n, 1L)
    fin <- if (n > 0L) format(Sys.time() + par_dalle * (total - faites), "%d/%m/%Y %H:%M", tz = "Europe/Paris") else "inconnue"
    writeLines(c(sprintf("dalles : %d faites / %d à faire au total (%d sans donnée), %d restantes", faites, total, vides, total - faites),
                 sprintf("cette session : %d dalle(s), %.1f s par dalle", n, par_dalle),
                 sprintf("fin estimée (heure de Paris) : %s", fin),
                 sprintf("mis à jour : %s", format(Sys.time(), "%d/%m/%Y %H:%M:%S", tz = "Europe/Paris"))),
               file.path(zone_dir, "avancement.txt"))
  }
  avancement()
  for (i in restantes) {
    libre <- libre_go(tuiles)
    if (libre < min_free_gb) stop(arret(4L, sprintf("disque : %.0f Go libres, sous le plancher de %s Go ; calcul arrêté", libre, min_free_gb)))
    essai <- 0L
    repeat {
      t0 <- Sys.time()
      p <- tryCatch(process_chm_tile(cfgp, tiles[i, ], res, tuiles), error = function(e) e)
      if (!inherits(p, "error")) break
      essai <- essai + 1L
      if (essai > length(attentes)) stop(arret(3L, sprintf("dalle %s : échec après %d essais : %s", noms[i], essai, conditionMessage(p))))
      message(sprintf("%s dalle %s : %s ; nouvel essai dans %s s", format(Sys.time()), noms[i], conditionMessage(p), attentes[essai]))
      dormir(attentes[essai])
    }
    n <- n + 1L; faites <- faites + 1L; vides <- vides + (p$state == "sans_donnee")
    message(sprintf("%s dalle %s : %s, %.0f o bruts, %.1f s (%d/%d)", format(Sys.time()), noms[i], p$state,
                    p$raw_bytes, as.numeric(difftime(Sys.time(), t0, units = "secs")), faites, nrow(tiles)))
    avancement()
  }
  invisible(list(faites = faites, sans_donnee = vides, total = nrow(tiles)))
}

#' Range les dalles entières de `tuiles` sous <zone>/prepare_tiles/, recoupées à la grille du masque, avec la
#' clé qu'attend prepare_grid_ser : la reprise de `prepare` ne retélécharge alors aucune dalle déjà faite.
semer_prepare_tiles <- function(zone_dir, cfg, tuiles) {
  res <- cfg$grid$resolution_m; tile_m <- cfg$prepare$tile_m
  tmpl <- grid_template(sf::st_bbox(read_layer_2154(file.path(zone_dir, "inputs", "forest_mask.gpkg"), "forest_mask")), res)
  dest <- file.path(zone_dir, "prepare_tiles"); dir.create(dest, showWarnings = FALSE)
  writeLines(paste(c(terra::ext(tmpl)[1:4], res, tile_m, H0_PROBABILITY), collapse = " "), file.path(dest, "cle.txt"))
  tiles <- tile_table(tmpl, tile_m)
  for (i in seq_len(nrow(tiles))) {
    t <- tiles[i, ]; nm <- tile_name(t)
    etat <- etat_dalle(tuiles, nm)
    if (etat == "sans_donnee") file.copy(file.path(tuiles, paste0("sans_donnee_", nm, ".txt")), dest, overwrite = TRUE)
    if (etat != "agregee") next
    r <- terra::crop(terra::rast(file.path(tuiles, paste0("h0_", nm, ".tif"))), terra::ext(tile_template(t, res)))
    write_grid_raster(r, file.path(dest, paste0("h0_", nm, ".tif")), "FLT4S")
  }
  invisible(dest)
}

#' ser.gpkg (forme brute, comme tools/zones) : polygones SER entiers touchant le rectangle du contour.
ecrire_ser_gpkg <- function(ser_zip, contour, res, sortie) {
  s <- sf::st_read(file.path("/vsizip", ser_zip, "ser_l93.shp"), quiet = TRUE)
  if (is.na(sf::st_crs(s)$epsg) || sf::st_crs(s)$epsg != 2154) s <- sf::st_transform(s, 2154)
  rect <- sf::st_as_sfc(sf::st_bbox(terra::ext(grid_template(sf::st_bbox(contour), res))[c(1, 3, 2, 4)] |>
                                      stats::setNames(c("xmin", "ymin", "xmax", "ymax")), crs = sf::st_crs(2154)))
  s <- s[lengths(sf::st_intersects(s, rect)) > 0L, ]
  d <- sf::st_sf(data.frame(ser_code = as.character(s$codeser), ser_name = as.character(s$NomSER)), geometry = sf::st_geometry(s))
  dir.create(dirname(sortie), recursive = TRUE, showWarnings = FALSE)
  sf::st_write(d, sortie, layer = "ser", quiet = TRUE, delete_dsn = file.exists(sortie))
}

lire_contour <- function(ser_zip, code) {
  s <- sf::st_read(file.path("/vsizip", ser_zip, "ser_l93.shp"), quiet = TRUE)
  if (is.na(sf::st_crs(s)$epsg) || sf::st_crs(s)$epsg != 2154) s <- sf::st_transform(s, 2154)
  s <- s[s$codeser == code, ]
  if (nrow(s) == 0L) stop("SER absente du contour : ", code, call. = FALSE)
  s
}

principal <- function(args) {
  cmd <- args[1]; o <- lire_args(args[-1])
  for (f in list.files("R", pattern = "[.]R$", full.names = TRUE)) sys.source(f, globalenv())
  Sys.setenv(SYLVIGENESE_ROOT = normalizePath("."))
  zone_dir <- normalizePath(dirname(o$config), mustWork = TRUE)
  if (!is.null(o$mount)) {
    if (system2("mountpoint", c("-q", shQuote(o$mount))) != 0L || !startsWith(zone_dir, paste0(o$mount, "/"))) {
      stop(arret(5L, sprintf("%s n'est pas monté, ou la zone %s n'est pas dessous", o$mount, zone_dir)))
    }
  }
  if (call_validator(c("config", o$config)) != 0L) stop("config.yml non conforme", call. = FALSE)
  cfg <- read_config(o$config); res <- cfg$grid$resolution_m
  cfgp <- prepare_ser_settings(cfg, res)
  tuiles <- file.path(zone_dir, "h0_tuiles")
  if (identical(cmd, "assembler")) {
    semer_prepare_tiles(zone_dir, cfg, tuiles)
    prepare_grid_ser(zone_dir, cfg)   # valide chaque raster final (contracts/validate)
    return(invisible())
  }
  if (!identical(cmd, "calculer")) stop("commande : calculer ou assembler", call. = FALSE)
  options(timeout = 300)
  contour <- lire_contour(o[["ser-zip"]], o$ser)
  ser_gpkg <- file.path(zone_dir, "inputs", "ser.gpkg")
  if (!file.exists(ser_gpkg)) ecrire_ser_gpkg(o[["ser-zip"]], contour, res, ser_gpkg)
  tiles <- dalles_du_contour(contour, cfgp$tile_m, res)
  if (!is.null(o$tiles)) tiles <- tiles[match(strsplit(o$tiles, ",")[[1]], tile_name(tiles)), , drop = FALSE]
  if (anyNA(tiles$x)) stop("--tiles : dalle hors du contour", call. = FALSE)
  writeLines(sprintf("%d dalles touchent le contour %s", nrow(tiles), o$ser))
  calculer(tiles, cfgp, res, tuiles, zone_dir,
           min_free_gb = as.numeric(if (is.null(o[["min-free-gb"]])) 50 else o[["min-free-gb"]]),
           limit = if (is.null(o$limit)) Inf else as.numeric(o$limit))
}

if (sys.nframe() == 0L) {
  code <- tryCatch({ principal(commandArgs(trailingOnly = TRUE)); 0L },
                   arret_passe2 = function(e) { message("arrêt : ", conditionMessage(e)); e$code },
                   error = function(e) { message("erreur : ", conditionMessage(e)); 2L })
  quit(status = code)
}
