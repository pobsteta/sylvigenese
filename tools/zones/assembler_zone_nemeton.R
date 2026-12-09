#!/usr/bin/env Rscript
# Assemble data/<zone>/ (entrées de prepare) d'une zone réelle à partir de fichiers DÉJÀ présents
# sur le disque : un projet nemeton calculé, le cache de sylvostation (SER, IFN brut), et les dalles
# LiDAR HD que nemeton a téléchargées. Mission 101 ; mode d'emploi : tools/zones/README.md.
#
# Rien n'est téléchargé, rien n'est écrit hors de data/<zone>/ (hors dépôt) : le projet nemeton et
# le cache de sylvostation ne sont lus qu'en lecture seule. Rien n'est calculé d'écologique.
#
# Usage (depuis la racine du dépôt) :
#   Rscript tools/zones/assembler_zone_nemeton.R \
#     --zone couchey \
#     --nemeton-project <dossier des projets nemeton>/<id> \
#     --ser-zip <sylvostation>/data/cache/ser_l93.zip \
#     --ifn-dir <sylvostation>/data/cache/ifn \
#     --tarif-nemeton-dir <tarif-nemeton> \
#     [--flight-date AAAA-MM-JJ | --flight-dates dalles.csv] \
#     [--species-choice choix.csv] [--inventory inventaire.csv] \
#     [--nemeton-extdata <nemeton>/inst/extdata] [--generic exclude] \
#     [--sylvostation-dir <C20/>] [--typopeuplement-variables <variables.tif>] [--typopeuplement-fiche <fiche.md>] \
#       (la fiche, par défaut fiche_validation.md à côté de variables.tif, donne la cause d'une bande h_pot vide) \
#     [--buffer-m 1000] [--drop-tfv LA6] [--only forest_mask,ser,...] [--root .] [--force-config]
#
# Étapes, chacune validée par contracts/validate sitôt écrite :
#   inputs/chm.tif, inputs/dtm.tif   mosaïque des dalles MNH et MNT à 50 cm (GeoTIFF Float32, Deflate)
#   inputs/forest_mask.gpkg          BD Forêt V2 de l'IGN (cache nemeton), recoupée à l'emprise du LiDAR
#   inputs/ser.gpkg                  SER de l'IGN, forme brute (codeser -> ser_code), polygones entiers
#                                    qui touchent l'emprise + la zone tampon (pas de découpe : les
#                                    longueurs de frontière de la règle des alluvions restent vraies)
#   inputs/ifn/                      PLACETTE.csv, ARBRE.csv, FLORE.csv, recopiés tels quels
#   inputs/lidar_tiles.gpkg          une entité par dalle, emprise du raster ; la DATE DE VOL vient des
#                                    arguments : elle n'est pas sur le disque (en-têtes LAS = date de
#                                    traitement) et n'est jamais devinée. Sans elle : refus nommé.
#   inputs/nemeton_stands.gpkg       export_nemeton_stands() (R/export_nemeton.R) ; refus nommé si une
#                                    essence reste ambiguë
#   inputs/station_*.tif, types.csv, fertilite.csv   sorties de sylvostation (--sylvostation-dir)
#   inputs/h_pot.tif                 bande h_pot de typopeuplement (--typopeuplement-variables) ; refus nommé si vide ;
#                                    la couverture de la grille est dite, non exigée (refus si aucune cellule recouverte)
#   zone.yml, config.yml             écrits s'ils n'existent pas (ou avec --force-config)
# Une étape refusée n'arrête pas les autres ; le script rend 2 si au moins une l'a été.

args <- commandArgs(trailingOnly = TRUE)
opt <- list()
i <- 1L
flags <- c("force-config")
while (i <= length(args)) {
  a <- args[i]
  if (!startsWith(a, "--")) stop(sprintf("argument inattendu : %s", a), call. = FALSE)
  k <- substring(a, 3L)
  if (k %in% flags) { opt[[k]] <- TRUE; i <- i + 1L }
  else {
    if (i == length(args)) stop(sprintf("--%s demande une valeur", k), call. = FALSE)
    opt[[k]] <- args[i + 1L]; i <- i + 2L
  }
}
need <- function(k) {
  if (is.null(opt[[k]])) stop(sprintf("argument obligatoire manquant : --%s", k), call. = FALSE)
  path.expand(opt[[k]])
}
root <- normalizePath(path.expand(if (is.null(opt$root)) "." else opt$root), mustWork = TRUE)
setwd(root)
Sys.setenv(SYLVIGENESE_ROOT = root)
for (f in list.files("R", pattern = "[.]R$", full.names = TRUE)) source(f)

zone <- need("zone")
if (!grepl("^[a-z0-9_]+$", zone)) stop("--zone : lettres minuscules, chiffres et _ seulement", call. = FALSE)
project <- normalizePath(need("nemeton-project"), mustWork = TRUE)
ser_zip <- normalizePath(need("ser-zip"), mustWork = TRUE)
ifn_dir <- normalizePath(need("ifn-dir"), mustWork = TRUE)
tarif_dir <- need("tarif-nemeton-dir")
buffer_m <- if (is.null(opt[["buffer-m"]])) 1000 else as.numeric(opt[["buffer-m"]])
if (is.na(buffer_m) || buffer_m < 0) stop("--buffer-m : nombre de mètres positif ou nul", call. = FALSE)

zone_dir <- file.path(root, "data", zone)
inputs <- file.path(zone_dir, "inputs")
dir.create(inputs, recursive = TRUE, showWarnings = FALSE)
say <- function(...) cat(sprintf(...), "\n", sep = "")
refus <- character()       # étapes refusées, avec le motif
used_dates <- NULL         # dates de vol écrites dans lidar_tiles.gpkg (t0 en découle)

# --only a,b : une étape est choisie si son nom COMMENCE par l'un de ces mots (sans --only : toutes)
selected <- function(name) is.null(opt$only) || any(startsWith(name, strsplit(opt$only, "[, ]+")[[1]]))
step <- function(name, expr) {
  # --only a,b : ne lance que les étapes dont le nom commence par l'un de ces mots (ex. forest_mask)
  if (!selected(name)) return(invisible(TRUE))
  say("== %s", name)
  r <- tryCatch({ force(expr); TRUE }, error = function(e) {
    refus[[name]] <<- conditionMessage(e)
    say("   REFUS : %s", conditionMessage(e))
    FALSE
  })
  invisible(r)
}
valider <- function(contrat, path) validate_file(contrat, path, what = "fichier produit")

mnh_files <- sort(list.files(file.path(project, "cache", "layers", "lidar_mnh"),
                             pattern = "^LHD_.*_MNH_.*[.]tif$", full.names = TRUE))
mnt_files <- sort(list.files(file.path(project, "cache", "layers", "lidar_mnt"),
                             pattern = "^LHD_.*_MNT_.*[.]tif$", full.names = TRUE))
tile_id <- function(f) sub("^(LHD_[A-Z]+_[0-9]+_[0-9]+)_.*$", "\\1", basename(f))
if (length(mnh_files) == 0L) stop("aucune dalle MNH sous cache/layers/lidar_mnh", call. = FALSE)
if (!setequal(tile_id(mnh_files), tile_id(mnt_files))) {
  stop(sprintf("dalles MNH et MNT différentes : MNH seules %s ; MNT seules %s",
               paste(setdiff(tile_id(mnh_files), tile_id(mnt_files)), collapse = ", "),
               paste(setdiff(tile_id(mnt_files), tile_id(mnh_files)), collapse = ", ")), call. = FALSE)
}

# -- MNH et MNT : mosaïque des dalles ; le CRS des dalles IGN porte un nom de datum « unnamed »,
# la mosaïque est écrite en EPSG:2154 SI les paramètres des dalles sont ceux du Lambert-93
# (check_lambert93_params, R/zones_outils.R) ; sinon refus nommé, le système n'est pas forcé.
mosaique <- function(files, out) {
  for (f in files) check_lambert93_params(terra::crs(terra::rast(f)), label = basename(f))
  v <- terra::vrt(files)
  terra::crs(v) <- "EPSG:2154"
  terra::writeRaster(v, out, overwrite = TRUE, datatype = "FLT4S", NAflag = -9999,
                     gdal = c("COMPRESS=DEFLATE", "TILED=YES", "BLOCKXSIZE=256", "BLOCKYSIZE=256",
                              "BIGTIFF=NO"))
}
step("chm.tif (MNH 50 cm)", { mosaique(mnh_files, file.path(inputs, "chm.tif")); valider("inputs.chm", file.path(inputs, "chm.tif")) })
step("dtm.tif (MNT 50 cm)", { mosaique(mnt_files, file.path(inputs, "dtm.tif")); valider("inputs.dtm", file.path(inputs, "dtm.tif")) })

# emprise du LiDAR : union des emprises des dalles MNH
footprints <- lapply(mnh_files, function(f) {
  e <- as.vector(terra::ext(terra::rast(f)))       # xmin, xmax, ymin, ymax
  sf::st_as_sfc(sf::st_bbox(c(xmin = e[[1]], ymin = e[[3]], xmax = e[[2]], ymax = e[[4]]), crs = sf::st_crs(2154)))
})
footprints <- do.call(c, footprints)
lidar_union <- sf::st_union(footprints)

# -- masque forestier : BD Forêt V2 (cache nemeton), recoupée au LiDAR
step("forest_mask.gpkg (BD Forêt V2 de l'IGN, recoupée à l'emprise du LiDAR)", {
  bd <- read_layer_to_2154(file.path(project, "cache", "layers", "bdforet.gpkg"))
  # Formations non boisées retirées (décision de Pascal du 29/11/2026) : --drop-tfv, défaut LA6. Nomenclature
  # des types de formation végétale (TFV) de la BD Forêt V2 de l'IGN : LA6 = « Formation herbacée », hors forêt
  # (nemeton/inst/extdata/bdforet_v2_mapping.csv, colonne notes_fr). Les FF0 (forêt fermée sans couvert arboré :
  # coupe rase ou incident) sont GARDÉES : une forêt temporairement déboisée reste de la forêt au sens de l'IFN.
  drop_codes <- if (is.null(opt[["drop-tfv"]])) "LA6" else strsplit(opt[["drop-tfv"]], "[, ]+")[[1]]
  fl <- filter_bdforet_tfv(bd, drop_codes)            # refus nommé sans colonne code_tfv
  retires <- fl$removed
  say("   %d polygone(s) retiré(s) (code_tfv %s) : %s", nrow(retires), paste(drop_codes, collapse = ", "),
      if (nrow(retires) == 0L) "aucun" else paste(sprintf("%s [%s, %s]", retires$id, retires$code_tfv, retires$essence), collapse = " ; "))
  bd <- fl$kept
  keep <- intersect(c("id", "code_tfv", "essence"), names(bd))
  cut <- suppressWarnings(sf::st_intersection(bd[keep], sf::st_sf(geometry = lidar_union)))
  cut <- sf::st_collection_extract(cut, "POLYGON")
  cut <- sf::st_cast(cut, "MULTIPOLYGON", warn = FALSE)
  out <- file.path(inputs, "forest_mask.gpkg")
  if (file.exists(out)) file.remove(out)
  sf::st_write(cut, out, layer = "forest_mask", quiet = TRUE)
  say("   %d polygone(s) BD Forêt (sur %d) gardés après recoupe ; classes (code_tfv) : %s", nrow(cut), nrow(bd),
      paste(sprintf("%s x%d", names(table(cut$code_tfv)), as.integer(table(cut$code_tfv))), collapse = ", "))
  valider("inputs.forest_mask", out)
})

# -- SER : forme brute
step("ser.gpkg (SER de l'IGN, forme brute)", {
  ser <- sf::st_read(file.path("/vsizip", ser_zip, "ser_l93.shp"), quiet = TRUE)
  if (is.na(sf::st_crs(ser)$epsg) || sf::st_crs(ser)$epsg != 2154) ser <- sf::st_transform(ser, 2154)
  zone_buf <- sf::st_buffer(lidar_union, buffer_m)
  sel <- ser[lengths(sf::st_intersects(ser, zone_buf)) > 0L, ]
  if (nrow(sel) == 0L) stop("aucune SER sur l'emprise du LiDAR et sa zone tampon", call. = FALSE)
  res <- data.frame(ser_code = as.character(sel$codeser), ser_name = as.character(sel$NomSER),
                    stringsAsFactors = FALSE)
  res <- sf::st_sf(res, geometry = sf::st_geometry(sel))
  out <- file.path(inputs, "ser.gpkg")
  if (file.exists(out)) file.remove(out)
  sf::st_write(res, out, layer = "ser", quiet = TRUE)
  say("   %d polygone(s) de SER (codes %s) touchent l'emprise du LiDAR + %s m", nrow(res),
      paste(unique(res$ser_code), collapse = ", "), buffer_m)
  valider("inputs.ser", out)
})

# -- IFN brut : recopié sans changement (empreinte comparée)
step("ifn/ (IFN brut)", {
  dir.create(file.path(inputs, "ifn"), showWarnings = FALSE)
  for (f in c("PLACETTE.csv", "ARBRE.csv", "FLORE.csv")) {
    src <- file.path(ifn_dir, f)
    if (!file.exists(src)) stop(sprintf("IFN : %s absent de %s", f, ifn_dir), call. = FALSE)
    dst <- file.path(inputs, "ifn", f)
    if (!file.exists(dst) || unname(tools::md5sum(dst)) != unname(tools::md5sum(src))) {
      file.copy(src, dst, overwrite = TRUE)
    }
    if (unname(tools::md5sum(dst)) != unname(tools::md5sum(src))) stop(sprintf("copie de %s altérée", f), call. = FALSE)
  }
  # les trois fichiers sont jugés, même si le premier est refusé : le refus dit tous les écarts
  codes <- c(PLACETTE = call_validator(c("inputs.ifn_placette", file.path(inputs, "ifn", "PLACETTE.csv"))),
             ARBRE = call_validator(c("inputs.ifn_arbre", file.path(inputs, "ifn", "ARBRE.csv"))),
             FLORE = call_validator(c("inputs.ifn_flore", file.path(inputs, "ifn", "FLORE.csv"))))
  if (any(codes != 0L)) {
    stop(sprintf("IFN recopié sans changement, mais refusé par le validateur : %s (code du validateur, 3 = non conforme)",
                 paste(sprintf("%s %d", names(codes), codes)[codes != 0L], collapse = ", ")), call. = FALSE)
  }
})

# -- dalles LiDAR : date de vol exigée par le contrat, jamais devinée
step("lidar_tiles.gpkg (dalles et date de vol)", {
  ids <- tile_id(mnh_files)
  # dates : --flight-dates, sinon data/<zone>/flight_dates.csv écrit par tools/zones/lire_dates_vol.R
  # (heure GPS des points, décision de Pascal du 29/11/2026), sinon --flight-date
  fd_file <- if (!is.null(opt[["flight-dates"]])) path.expand(opt[["flight-dates"]]) else
    if (is.null(opt[["flight-date"]]) && file.exists(file.path(zone_dir, "flight_dates.csv"))) file.path(zone_dir, "flight_dates.csv")
  multi <- NULL
  dates <- if (!is.null(fd_file)) {
    d <- utils::read.csv(fd_file, colClasses = "character")
    if ("flight_dates" %in% names(d)) multi <- d$flight_dates[match(ids, d$tile)]
    if (!all(c("tile", "flight_date") %in% names(d))) stop("--flight-dates : colonnes tile et flight_date attendues", call. = FALSE)
    manque <- setdiff(ids, d$tile)
    if (length(manque) > 0L) stop(sprintf("--flight-dates : dalle(s) sans date : %s", paste(manque, collapse = ", ")), call. = FALSE)
    d$flight_date[match(ids, d$tile)]
  } else if (!is.null(opt[["flight-date"]])) {
    rep(opt[["flight-date"]], length(ids))
  } else {
    stop(sprintf("date de vol absente pour %d dalle(s) : le contrat inputs.lidar_tiles l'exige (flight_date) et elle n'est pas sur le disque (les en-têtes LAS donnent la date du traitement, pas celle du vol). Question en attente auprès de Pascal ; donner --flight-date AAAA-MM-JJ, --flight-dates dalles.csv (tile, flight_date) ou lire tools/zones/lire_dates_vol.R",
                 length(ids)), call. = FALSE)
  }
  d <- as.Date(dates, format = "%Y-%m-%d")
  if (anyNA(d)) stop("flight_date : format AAAA-MM-JJ attendu", call. = FALSE)
  used_dates <<- d                                  # sert à t0, quelle que soit la façon dont les dates sont données
  res <- sf::st_sf(tile = ids, flight_date = d, geometry = footprints)
  # une dalle à deux dates porte la plus récente (contrat : une seule date) ; toutes sont gardées ici
  if (!is.null(multi)) res$flight_dates <- multi
  out <- file.path(inputs, "lidar_tiles.gpkg")
  if (file.exists(out)) file.remove(out)
  sf::st_write(res, out, layer = "lidar_tiles", quiet = TRUE)
  valider("inputs.lidar_tiles", out)
})

# -- peuplements nemeton
step("nemeton_stands.gpkg (export_nemeton_stands)", {
  export_nemeton_stands(project, file.path(inputs, "nemeton_stands.gpkg"),
                        species_choice = if (is.null(opt[["species-choice"]])) NULL else path.expand(opt[["species-choice"]]),
                        inventory = if (is.null(opt[["inventory"]])) NULL else path.expand(opt[["inventory"]]),
                        nemeton_extdata = if (is.null(opt[["nemeton-extdata"]])) NULL else path.expand(opt[["nemeton-extdata"]]),
                        generic = if (is.null(opt[["generic"]])) "refuse" else opt[["generic"]])
})

# -- station : sorties de sylvostation (--sylvostation-dir), posées aux noms de la spec §3 (SYLVOSTATION_FILES)
grille_zone <- function() {
  mask <- file.path(inputs, "forest_mask.gpkg")
  if (!file.exists(mask)) stop("forest_mask.gpkg absent : la grille de la zone n'est pas connue (lancer l'étape forest_mask d'abord)", call. = FALSE)
  cfgf <- file.path(zone_dir, "config.yml")
  # Pas de valeur par défaut : sans config.yml la maille n'est pas connue (signaler plutôt que deviner, ADR 0009).
  if (!file.exists(cfgf)) stop(sprintf("%s absent : la maille de la grille (grid.resolution_m) n'est pas connue", cfgf), call. = FALSE)
  res <- read_config(cfgf)$grid$resolution_m
  grid_template(sf::st_bbox(sf::st_read(mask, quiet = TRUE)), res)
}
if (is.null(opt[["sylvostation-dir"]])) {
  if (selected("station")) say("== station : non demandée (--sylvostation-dir absent)")
} else step("station (sorties de sylvostation)", {
  sdir <- normalizePath(path.expand(opt[["sylvostation-dir"]]), mustWork = TRUE)
  absents <- names(SYLVOSTATION_FILES)[!file.exists(file.path(sdir, names(SYLVOSTATION_FILES)))]
  if (length(absents) > 0L) stop(sprintf("%s : fichier(s) de sylvostation absent(s) : %s", sdir, paste(absents, collapse = ", ")), call. = FALSE)
  tmpl <- grille_zone()
  # emprise : refus nommé avant toute copie
  for (f in c("gradients.tif", "types.tif")) {
    check_raster_covers_grid(terra::rast(file.path(sdir, f)), tmpl, label = f)
    say("   %s", check_raster_same_grid(terra::rast(file.path(sdir, f)), tmpl, label = f)$text)   # refus nommé : pas ou réseau différents
  }
  say("   emprise : gradients.tif et types.tif couvrent la grille de la zone (%d x %d cellules de %g m)", terra::ncol(tmpl), terra::nrow(tmpl), terra::res(tmpl)[1])
  for (f in names(SYLVOSTATION_FILES)) {
    dst <- file.path(inputs, SYLVOSTATION_FILES[[f]])
    if (f == "types.csv") {
      raw <- utils::read.table(file.path(sdir, f), sep = ";", dec = ".", header = TRUE, quote = "\"", colClasses = "character",
                               na.strings = character(0), check.names = FALSE, fileEncoding = "UTF-8", comment.char = "")
      fx <- station_types_to_contract(raw)
      for (n in fx$notes) say("   types.csv : %s", n)
      write_station_types(fx$table, dst)
    } else {
      file.copy(file.path(sdir, f), dst, overwrite = TRUE)
    }
  }
  say("   fichiers posés : %s", paste(sprintf("%s -> %s", names(SYLVOSTATION_FILES), SYLVOSTATION_FILES), collapse = " ; "))
  codes <- c(inputs.station_gradients = "station_gradients.tif", inputs.station_type = "station_type.tif",
             inputs.station_types = "types.csv", inputs.fertilite = "fertilite.csv")
  rc <- vapply(names(codes), function(k) call_validator(c(k, file.path(inputs, codes[[k]]))), integer(1))
  if (any(rc != 0L)) stop(sprintf("refusé par le validateur : %s", paste(sprintf("%s (code %d)", codes[rc != 0L], rc[rc != 0L]), collapse = ", ")), call. = FALSE)
})

# -- h_pot : bande « h_pot » de variables.tif de typopeuplement (--typopeuplement-variables)
if (is.null(opt[["typopeuplement-variables"]])) {
  if (selected("h_pot")) say("== h_pot : non demandée (--typopeuplement-variables absent)")
} else step("h_pot (typopeuplement)", {
  vf <- normalizePath(path.expand(opt[["typopeuplement-variables"]]), mustWork = TRUE)
  fiche <- if (is.null(opt[["typopeuplement-fiche"]])) file.path(dirname(vf), "fiche_validation.md") else path.expand(opt[["typopeuplement-fiche"]])
  v <- terra::rast(vf)
  say("   bandes de %s : %s", basename(vf), paste(names(v), collapse = ", "))
  b <- extract_h_pot_band(v, fiche)                       # refus nommé : bande absente ou vide
  # Couverture de h_pot : dite, non exigée (spec §3 ; R/prepare_grid.R:712-714 : prepare signale les cellules sans plafond,
  # sans rien deviner). Refus seulement si h_pot ne recouvre aucune cellule de la grille.
  tmpl <- grille_zone()
  forest <- forest_by_share(sf::st_read(file.path(inputs, "forest_mask.gpkg"), quiet = TRUE), tmpl)   # règle de sylvostation : au moins la moitié de la cellule (ADR 0009)
  cov <- grid_coverage_report(b, tmpl, forest)
  say("   %s", check_raster_same_grid(b, tmpl, label = "h_pot", strict = FALSE)$text)   # dit, non exigé : prepare rééchantillonne
  say("   couverture de h_pot : %s", cov$text)
  out <- file.path(inputs, "h_pot.tif")
  terra::writeRaster(b, out, overwrite = TRUE, datatype = "FLT4S", NAflag = -9999,
                     gdal = c("COMPRESS=DEFLATE", "TILED=YES", "BLOCKXSIZE=256", "BLOCKYSIZE=256", "BIGTIFF=NO"))
  valider("inputs.h_pot", out)
})

# -- zone.yml et config.yml
ecrire <- function(path, lines) {
  if (file.exists(path) && is.null(opt[["force-config"]])) {
    say("   %s existe déjà : gardé (--force-config pour le réécrire)", path); return(invisible())
  }
  writeLines(lines, path, useBytes = TRUE)
}
step("zone.yml et config.yml", {
  t0_year <- if (is.null(used_dates)) NULL else t0_from_dates(used_dates)
  meta <- jsonlite::fromJSON(file.path(project, "metadata.json"))
  ecrire(file.path(zone_dir, "zone.yml"), c(
    "schema_version: 1",
    "fictive: false",
    sprintf("reason: \"zone réelle : projet nemeton « %s » (id %s) ; dalles MNH et MNT LiDAR HD de l'IGN téléchargées par nemeton ; BD Forêt V2 de l'IGN (cache nemeton) ; SER de l'IGN et IFN brut (cache de sylvostation)\"",
            meta$name, meta$id)))
  ecrire(file.path(zone_dir, "config.yml"), c(
    sprintf("# Zone %s (mission 101). Conforme à contracts/json/config.schema.json.", zone),
    "schema_version: 1",
    sprintf("zone: %s", zone),
    "crs: EPSG:2154",
    "grid:",
    "  resolution_m: 20        # ADR 0009",
    "management: none",
    "external:",
    sprintf("  tarif_nemeton_dir: %s", tarif_dir),
    "",
    if (!is.null(t0_year)) c(
      "# Réglages repris de config.yml racine ; t0 = année du vol le plus récent (règle de config.yml racine),",
      "# année de la date de vol de lidar_tiles.gpkg (règle de config.yml racine).",
      "simulate:", "  level: massif", "  seed: 42", sprintf("  t0: %d", t0_year), "  years: 100", "  recruitment: ifn_direct")
    else c(
      "# Bloc `simulate` absent : t0 est l'année du vol le plus récent et aucune date de vol n'est connue.",
      "# t0: <année du vol le plus récent>   # À FIXER : ne pas deviner")))
  r <- call_validator(c("config", file.path(zone_dir, "config.yml")))
  if (!identical(r, 0L)) stop(sprintf("config.yml refusé par le validateur (code %s)", r), call. = FALSE)
})

say("")
if (length(refus) > 0L) {
  say("Assemblage terminé avec %d étape(s) refusée(s) :", length(refus))
  for (n in names(refus)) say("  - %s", n)
  quit(status = 2L)
}
say("Assemblage terminé, toutes les étapes sont conformes.")
