# prepare par dalles, mode « ser » (mission 276, ADR 0011 ; plan docs/plans/c20-donnees-d-entree.md §3, §8).
#
# Étape du BRIEF codée ici : la préparation de la grille de 20 m (grille, masque forestier, SER,
# h0 = percentile 95 du MNH) pour une zone trop grande pour être lue d'un seul tenant (la SER C20).
# Le mode est EXPLICITE : il n'existe que si config.yml porte le bloc `prepare` (`mode: ser`) ;
# sans ce bloc, prepare_grid() fait exactement ce qu'il faisait (aucune ligne de ce fichier ne sert).
#
# Ce que fait le mode, dans l'ordre :
#   1. lit forest_mask.gpkg et ser.gpkg (seules entrées ; ni MNT, ni polygones nemeton, ni
#      dalles LiDAR, ni gradients : C20 n'en a pas besoin et aucune valeur n'est inventée à leur place) ;
#   2. découpe la grille en dalles de `prepare.tile_m` mètres (1 000 pour C20), alignées sur des
#      multiples de tile_m ;
#   3. pour chaque dalle qui touche le masque forestier : télécharge le MNH brut dans le dossier de
#      transit, agrège h0 (aggregate_h0, inchangée : demi-pixel de l'IGN compris), range le petit
#      raster de dalle sous <zone>/prepare_tiles/, EFFACE le MNH brut (même en cas d'erreur), puis
#      passe à la suivante : le MNH brut n'est jamais conservé, une seule dalle brute est sur le
#      disque à la fois ;
#   4. une dalle sans LiDAR est marquée « sans donnée » (fichier marqueur), comptée au rapport,
#      jamais comblée ; ses cellules restent au nodata ;
#   5. écrit grid.tif, forest_mask.tif, ser.tif (+ ser.csv) et h0.tif bande de dalles par bande de
#      dalles (mémoire bornée par une bande), puis valide les sorties.
# La reprise ne retélécharge pas une dalle déjà agrégée (ou déjà marquée sans donnée).

# Couche et service du MNH LiDAR HD de l'IGN (docs/plans/c20-passe0.md §3 et §6).
CHM_WMS_URL <- "https://data.geopf.fr/wms-r"
CHM_WMS_LAYER <- "IGNF_LIDAR-HD_MNH_ELEVATION.ELEVATIONGRIDCOVERAGE.LAMB93"
CHM_WMS_NODATA <- -9999

#' Réglages du bloc `prepare` : tous obligatoires, aucune valeur par défaut silencieuse.
prepare_ser_settings <- function(cfg, res) {
  p <- cfg$prepare
  need <- function(ok, msg) if (!isTRUE(ok)) stop(paste0("config.yml : prepare.", msg), call. = FALSE)
  need(identical(p$mode, "ser"), "mode : seule la valeur « ser » existe (sans le bloc prepare, le mode complet s'applique)")
  need(is.numeric(p$tile_m) && length(p$tile_m) == 1L && p$tile_m > 0 && p$tile_m %% res == 0,
       "tile_m : côté de dalle en mètres, multiple de la maille de la grille, obligatoire")
  need(is.character(p$transit_dir) && length(p$transit_dir) == 1L && nzchar(p$transit_dir),
       "transit_dir : dossier de transit du MNH brut, obligatoire")
  src <- p$chm_source
  need(is.list(src) && src$kind %in% c("wms", "dossier"),
       "chm_source.kind : « wms » (IGN) ou « dossier » (dalles locales), obligatoire")
  if (identical(src$kind, "dossier")) {
    need(is.character(src$dir) && length(src$dir) == 1L && nzchar(src$dir),
         "chm_source.dir : dossier des dalles locales mnh_<x>_<y>.tif, obligatoire avec kind « dossier »")
  }
  p
}

#' Dalles d'une grille : une ligne par dalle, nominales (x, yt = bord nord, multiples de tile_m) et
#' emprise recoupée par la grille (cx0, cx1, cy0, cy1). De l'ouest vers l'est, du nord vers le sud.
tile_table <- function(tmpl, tile_m) {
  xs <- seq(floor(terra::xmin(tmpl) / tile_m) * tile_m, terra::xmax(tmpl) - 1e-6, by = tile_m)
  ys <- seq(ceiling(terra::ymax(tmpl) / tile_m) * tile_m, terra::ymin(tmpl) + 1e-6, by = -tile_m)  # du nord au sud
  g <- expand.grid(x = xs, yt = ys, KEEP.OUT.ATTRS = FALSE)
  g <- g[order(-g$yt, g$x), , drop = FALSE]
  g$cx0 <- pmax(g$x, terra::xmin(tmpl)); g$cx1 <- pmin(g$x + tile_m, terra::xmax(tmpl))
  g$cy0 <- pmax(g$yt - tile_m, terra::ymin(tmpl)); g$cy1 <- pmin(g$yt, terra::ymax(tmpl))
  rownames(g) <- NULL
  g
}

#' Pour chaque dalle entière (x, yt, côté tile_m), les indices (croissants) des géométries qui la touchent.
tiles_near <- function(tiles, tile_m, geom) {
  boxes <- sf::st_sfc(lapply(seq_len(nrow(tiles)), function(i) {
    x <- tiles$x[i]; y <- tiles$yt[i]
    sf::st_polygon(list(rbind(c(x, y - tile_m), c(x + tile_m, y - tile_m), c(x + tile_m, y), c(x, y), c(x, y - tile_m))))
  }), crs = sf::st_crs(2154))
  lapply(sf::st_intersects(boxes, geom), sort)
}

tile_name <- function(t) sprintf("%.0f_%.0f", t$x, t$yt)

tile_template <- function(t, res) {
  terra::rast(xmin = t$cx0, xmax = t$cx1, ymin = t$cy0, ymax = t$cy1, resolution = res, crs = GRID_CRS)
}

#' Pause entre deux demandes d'une même dalle (fonction à part pour que les tests la neutralisent).
pause_wms <- function(secondes) Sys.sleep(secondes)

#' Emprise du GetMap d'une dalle (xmin, ymin, xmax, ymax), convention de l'IGN que lit aggregate_h0 : décalée
#' d'un demi-pixel de 0,25 m vers l'ouest en x et vers le nord en y : [x - 0,25 ; x + L - 0,25] x
#' [yt - L + 0,25 ; yt + 0,25] (x : bord ouest, yt : bord nord de la dalle, L : côté).
chm_wms_bbox <- function(x, yt, tile_m) c(x - 0.25, yt - tile_m + 0.25, x + tile_m - 0.25, yt + 0.25)

#' Récupère le MNH brut d'une dalle vers `dest` (dossier de transit). TRUE si fait, FALSE si la
#' source n'a pas cette dalle (sans donnée). Une erreur de réseau arrête (jamais « sans donnée »).
fetch_chm_tile <- function(src, t, tile_m, dest) {
  if (identical(src$kind, "dossier")) {
    f <- file.path(src$dir, sprintf("mnh_%s.tif", tile_name(t)))
    if (!file.exists(f)) return(FALSE)
    return(isTRUE(file.copy(f, dest, overwrite = TRUE)))
  }
  # WMS GetMap : emprise décalée d'un demi-pixel comme l'IGN (passe 0, §6), 2 pixels par mètre
  bbox <- chm_wms_bbox(t$x, t$yt, tile_m)
  url <- sprintf(paste0("%s?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetMap&LAYERS=%s&STYLES=&CRS=EPSG:2154",
                        "&BBOX=%s&WIDTH=%d&HEIGHT=%d&FORMAT=image/geotiff"),
                 CHM_WMS_URL, CHM_WMS_LAYER, paste(format(bbox, nsmall = 2, trim = TRUE), collapse = ","),
                 as.integer(tile_m * 2), as.integer(tile_m * 2))
  for (essai in 1:3) {
    ok <- tryCatch(utils::download.file(url, dest, mode = "wb", quiet = TRUE, method = "libcurl") == 0L,
                   error = function(e) FALSE, warning = function(w) FALSE)
    if (ok && file.exists(dest) && file.size(dest) > 0) return(TRUE)
    Sys.sleep(2 * essai)
  }
  stop(sprintf("dalle %s : téléchargement du MNH impossible après trois essais (%s) ; relancer prepare : les dalles déjà agrégées ne sont pas retéléchargées",
               tile_name(t), CHM_WMS_URL), call. = FALSE)
}

#' Une dalle : télécharge, agrège h0, range, efface le brut. Rend list(state, raw_bytes) avec state
#' « agregee » ou « sans_donnee ». Le MNH brut est effacé quoi qu'il arrive (on.exit).
process_chm_tile <- function(cfgp, t, res, tiles_dir) {
  nm <- tile_name(t)
  h0_path <- file.path(tiles_dir, paste0("h0_", nm, ".tif"))
  none_path <- file.path(tiles_dir, paste0("sans_donnee_", nm, ".txt"))
  if (file.exists(h0_path)) return(list(state = "agregee", raw_bytes = 0, resumed = TRUE))
  if (file.exists(none_path)) return(list(state = "sans_donnee", raw_bytes = 0, resumed = TRUE))
  dir.create(cfgp$transit_dir, recursive = TRUE, showWarnings = FALSE)
  raw <- file.path(cfgp$transit_dir, paste0("mnh_", nm, ".tif"))
  on.exit(unlink(raw), add = TRUE)
  # Une dalle absente de l'IGN reçoit du WMS une image 2000 x 2000 entièrement NaN (mesuré le 16/12/2026 sur
  # la dalle manquante 0918-6836, HTTP 200, 16 Mo) : jamais -9999 ni 0. Une réponse vide peut aussi être
  # passagère : en WMS elle est redemandée deux fois (pause croissante) avant le marqueur « sans donnée ».
  essais <- if (identical(cfgp$chm_source$kind, "wms")) 3L else 1L
  for (essai in seq_len(essais)) {
    got <- fetch_chm_tile(cfgp$chm_source, t, cfgp$tile_m, raw)
    empty <- !got
    raw_bytes <- if (got) file.size(raw) else 0
    if (got) {
      chm <- terra::rast(raw)
      # le GeoTIFF du WMS déclare « EPSG:2154 » comme nom, sans code d'autorité : on accepte les deux
      d <- terra::crs(chm, describe = TRUE)
      if (!(identical(as.character(d$code), "2154") || identical(as.character(d$name), "EPSG:2154"))) {
        stop(sprintf("dalle %s : le MNH n'est pas en EPSG:2154", nm), call. = FALSE)
      }
      terra::crs(chm) <- GRID_CRS   # même système, déclaré comme la grille (sinon compareGeom refuse)
      if (identical(cfgp$chm_source$kind, "wms")) chm <- terra::ifel(chm <= CHM_WMS_NODATA, NA, chm)
      mx <- terra::global(chm, "max", na.rm = TRUE)[1, 1]
      if (is.na(mx)) empty <- TRUE
    }
    if (!empty || essai == essais) break
    unlink(raw); pause_wms(2 * essai)
  }
  if (empty) {
    writeLines(c("MNH absent ou sans aucune valeur : dalle sans donnée (jamais comblée)",
               "pour la redemander : effacer ce fichier puis relancer prepare"), none_path)
    return(list(state = "sans_donnee", raw_bytes = raw_bytes, resumed = FALSE))
  }
  h0 <- aggregate_h0(chm, tile_template(t, res), report = NULL)
  tmp <- file.path(tiles_dir, paste0("h0_", nm, ".tmp.tif"))
  write_grid_raster(h0, tmp, "FLT4S")
  file.rename(tmp, h0_path)
  list(state = "agregee", raw_bytes = raw_bytes, resumed = FALSE)
}

#' Valeurs d'une bande de dalles (matrice lignes x colonnes), à la suite, ligne par ligne : l'ordre attendu
#' par terra::writeValues.
strip_values <- function(m) as.vector(t(m))

#' Valeurs d'un raster en matrice lignes x colonnes.
mat <- function(r) matrix(terra::values(r, mat = FALSE), nrow = terra::nrow(r), byrow = TRUE)

#' Prépare une zone par dalles (mode « ser »). Mêmes sorties que prepare_grid() pour grid.tif,
#' forest_mask.tif, ser.tif, ser.csv, h0.tif ; ni dtm, ni chm_date, ni gradients, ni stand_map.
prepare_grid_ser <- function(zone_dir, cfg, validate = TRUE, report = new_report()) {
  res <- cfg$grid$resolution_m
  cfgp <- prepare_ser_settings(cfg, res)
  inp <- function(...) file.path(zone_dir, "inputs", ...)
  out <- function(...) file.path(zone_dir, ...)
  inputs <- list(inputs.forest_mask = inp("forest_mask.gpkg"), inputs.ser = inp("ser.gpkg"))
  for (k in seq_along(inputs)) check_input_file(inputs[[k]])
  if (validate) for (k in seq_along(inputs)) validate_file(names(inputs)[k], inputs[[k]], what = "entrée")

  mask_sf <- read_layer_2154(inputs$inputs.forest_mask, "forest_mask")
  unlink(out(BUFFER_FILES))   # jamais de tampon périmé à côté d'une zone refaite
  k_buffer <- buffer_width_cells(cfg)
  contour <- NULL
  contour_path <- inp("zone_contour.gpkg")
  if (!is.null(k_buffer) && file.exists(contour_path)) {
    if (validate) validate_file("inputs.zone_contour", contour_path, what = "entrée")
    contour <- read_zone_contour(contour_path)
    mask_all <- mask_sf
    clipped <- clip_mask_to_zone(mask_all, contour)
    mask_sf <- clipped$zone   # la zone : la forêt à l'intérieur du contour
  }
  tmpl <- grid_template(sf::st_bbox(mask_sf), res)
  report_add(report, "Grille", sprintf(
    "%d colonnes x %d lignes de %s m, x de %s à %s, y de %s à %s (EPSG:2154, coin nord-ouest %s ; %s) ; mode par dalles de %s m",
    terra::ncol(tmpl), terra::nrow(tmpl), fr_num(res), fr_num(terra::xmin(tmpl), 1),
    fr_num(terra::xmax(tmpl), 1), fr_num(terra::ymin(tmpl), 1), fr_num(terra::ymax(tmpl), 1),
    fr_num(terra::xmin(tmpl), 1), fr_num(terra::ymax(tmpl), 1), fr_num(cfgp$tile_m)))
  if (is.null(k_buffer)) {
    report_add(report, "Grille", "zone tampon de dispersion non ajoutée : sa largeur n'est pas fixée dans config.yml (spec §7)")
  } else if (is.null(contour)) {
    report_add(report, "Grille", sprintf(
      "zone tampon de dispersion non ajoutée : largeur de %d cellule(s) lue dans config.yml, mais inputs/zone_contour.gpkg (contour de la zone, d'où se mesure le tampon) est absent (spec §7)",
      k_buffer))
  }
  report_add(report, "Mode par dalles", "dtm.tif, chm_date.tif, station_gradients.tif, station_type.tif, site_potential.tif, stand_map.tif : NON produits dans ce mode (entrées inutiles à la SER ; chm_date.tif viendra de l'index WFS de l'IGN, passe suivante)")

  # SER : mêmes étapes que prepare_grid, sur les polygones entiers (peu nombreux) ; la rasterisation se fait par dalle
  ser_raw <- read_layer_2154(inputs$inputs.ser, "ser")
  if (!"ser_code" %in% names(ser_raw)) stop("ser.gpkg : colonne ser_code absente", call. = FALSE)
  res_ser <- resolve_alluvium_ser(ser_raw)
  report_alluvium_attributions(report, res_ser$attributions)
  ser <- res_ser$ser
  ser_values <- ser_value_table(ser)
  has_code <- !is.na(ser_values$value)
  report_polygon_overlaps(report, ser, sprintf("polygone %d (%s)", seq_len(nrow(ser)), ser$ser_code_igns),
                          ser_values$value, tmpl, "ser.gpkg")
  ser_ok <- ser[has_code, ]
  ser_val <- ser_values$value[has_code]

  # reprise : la clé dit pour quelle grille et quelle dalle les petits rasters ont été faits
  tiles_dir <- out("prepare_tiles")
  dir.create(tiles_dir, recursive = TRUE, showWarnings = FALSE)
  key <- paste(c(terra::ext(tmpl)[1:4], res, cfgp$tile_m, H0_PROBABILITY), collapse = " ")
  key_path <- file.path(tiles_dir, "cle.txt")
  if (file.exists(key_path)) {
    if (!identical(readLines(key_path, warn = FALSE), key)) {
      stop(sprintf("%s : les dalles déjà agrégées viennent d'une autre grille ou d'une autre taille de dalle ; effacer ce dossier pour repartir de zéro", tiles_dir), call. = FALSE)
    }
  } else writeLines(key, key_path)

  tiles <- tile_table(tmpl, cfgp$tile_m)
  mask_geom <- sf::st_geometry(mask_sf)
  paths <- c(grid = out("grid.tif"), forest = out("forest_mask.tif"), ser = out("ser.tif"), h0 = out("h0.tif"))
  open_out <- function(path, datatype) {
    r <- terra::rast(tmpl)
    terra::writeStart(r, path, overwrite = TRUE, datatype = datatype,
                      NAflag = if (datatype == "INT2U") GRID_NODATA_UINT16 else GRID_NODATA_FLOAT,
                      gdal = GRID_GDAL_OPTIONS)
    r
  }
  rg <- open_out(paths[["grid"]], "INT2U"); rf <- open_out(paths[["forest"]], "INT2U")
  rs <- open_out(paths[["ser"]], "INT2U"); rh <- open_out(paths[["h0"]], "FLT4S")
  closed <- FALSE
  on.exit(if (!closed) for (r in list(rg, rf, rs, rh)) try(terra::writeStop(r), silent = TRUE), add = TRUE)

  n <- c(forest = 0, forest_diff = 0, ser_na = 0, ser_na_forest = 0, h0_na = 0, h0_na_forest = 0,
         tiles_h0 = 0, tiles_none = 0, tiles_out = 0, tiles_resumed = 0, cells_none = 0, cells_none_forest = 0)
  max_raw <- 0
  ncol_g <- terra::ncol(tmpl)
  # polygones proches de chaque dalle, cherchés en UNE fois : un appel par dalle refait l'index du masque entier
  # à chaque fois (3,3 s par dalle sur le masque de C20, mesuré le 22/12/2026)
  near_mask <- tiles_near(tiles, cfgp$tile_m, mask_geom)
  near_ser <- tiles_near(tiles, cfgp$tile_m, sf::st_geometry(ser_ok))
  for (yt in unique(tiles$yt)) {
    in_row <- which(tiles$yt == yt)
    row_tiles <- tiles[in_row, , drop = FALSE]
    nr <- round((row_tiles$cy1[1] - row_tiles$cy0[1]) / res)
    row0 <- round((terra::ymax(tmpl) - row_tiles$cy1[1]) / res) + 1L
    mF <- matrix(0, nr, ncol_g); mS <- matrix(NA_real_, nr, ncol_g); mH <- matrix(NA_real_, nr, ncol_g)
    for (i in seq_len(nrow(row_tiles))) {
      t <- row_tiles[i, ]
      tt <- tile_template(t, res)
      cols <- round((t$cx0 - terra::xmin(tmpl)) / res) + seq_len(terra::ncol(tt))
      near <- near_mask[[in_row[i]]]
      # masque forestier de la dalle
      if (length(near) > 0L) {
        mk <- mask_sf[near, ]
        forest <- forest_by_share(mk, tt)
        centre <- terra::ifel(is.na(rasterize_polygons(mk, rep(1, nrow(mk)), tt)), 0, 1)
        n[["forest_diff"]] <- n[["forest_diff"]] + sum(terra::values(forest) != terra::values(centre))
      } else forest <- terra::rast(tt, vals = 0L)
      fm <- mat(forest); mF[, cols] <- fm
      n[["forest"]] <- n[["forest"]] + sum(fm == 1)
      # SER de la dalle
      sn <- near_ser[[in_row[i]]]
      sr <- if (length(sn) > 0L) rasterize_polygons(ser_ok[sn, ], ser_val[sn], tt) else terra::rast(tt, vals = NA_real_)
      sm <- mat(sr); mS[, cols] <- sm
      n[["ser_na"]] <- n[["ser_na"]] + sum(is.na(sm)); n[["ser_na_forest"]] <- n[["ser_na_forest"]] + sum(is.na(sm) & fm == 1)
      # h0 de la dalle : téléchargement, agrégation, effacement du brut
      if (length(near) == 0L) {
        n[["tiles_out"]] <- n[["tiles_out"]] + 1
        hm <- matrix(NA_real_, nrow(fm), ncol(fm))
        n[["h0_na"]] <- n[["h0_na"]] + length(hm)
      } else {
        p <- process_chm_tile(cfgp, t, res, tiles_dir)
        max_raw <- max(max_raw, p$raw_bytes)
        n[["tiles_resumed"]] <- n[["tiles_resumed"]] + isTRUE(p$resumed)
        if (identical(p$state, "agregee")) {
          n[["tiles_h0"]] <- n[["tiles_h0"]] + 1
          hm <- mat(terra::rast(file.path(tiles_dir, paste0("h0_", tile_name(t), ".tif"))))
        } else {
          n[["tiles_none"]] <- n[["tiles_none"]] + 1
          hm <- matrix(NA_real_, nrow(fm), ncol(fm))
          n[["cells_none"]] <- n[["cells_none"]] + length(hm)
          n[["cells_none_forest"]] <- n[["cells_none_forest"]] + sum(fm == 1)
        }
        n[["h0_na"]] <- n[["h0_na"]] + sum(is.na(hm)); n[["h0_na_forest"]] <- n[["h0_na_forest"]] + sum(is.na(hm) & fm == 1)
      }
      mH[, cols] <- hm
    }
    terra::writeValues(rg, rep(1, nr * ncol_g), row0, nr)
    terra::writeValues(rf, strip_values(mF), row0, nr)
    terra::writeValues(rs, strip_values(mS), row0, nr)
    terra::writeValues(rh, strip_values(mH), row0, nr)
  }
  for (r in list(rg, rf, rs, rh)) terra::writeStop(r)
  closed <- TRUE

  report_add(report, "Grille", sprintf(
    "masque forestier : une cellule est forestière si la forêt en couvre au moins la moitié (règle de sylvostation) ; la règle du centre de cellule en aurait jugé %d autrement", n[["forest_diff"]]))
  report_add(report, "Grille", sprintf("%d cellule(s) forestière(s) sur %d", n[["forest"]], terra::ncell(tmpl)))
  if (n[["ser_na"]] > 0) report_add(report, "Cellules sans valeur", sprintf(
    "ser.tif : %d cellule(s) sans valeur (dont %d forestière(s)) ; laissées au nodata, aucune SER devinée", n[["ser_na"]], n[["ser_na_forest"]]))
  write_categories(ser_values$table$value, ser_values$table$name, out("ser.csv"),
                   extra = list(alluvium_code = ser_values$table$alluvium_code))
  report_add(report, "SER", sprintf(
    "ser.tif : %d valeur(s), une par couple distinct (SER, alluvions) ; %d d'entre elles portent un code d'alluvions (ser.csv, colonne alluvium_code)",
    nrow(ser_values$table), sum(!is.na(ser_values$table$alluvium_code))))
  report_add(report, "H0", sprintf(
    "h0.tif : percentile %s du MNH, agrégé par dalles de %s m (sans rééchantillonnage) ; PROVISOIRE, à remplacer par le h_dom de typopeuplement (spec §5)",
    fr_num(100 * H0_PROBABILITY), fr_num(cfgp$tile_m)))
  report_add(report, "H0", sprintf(
    "dalles : %d agrégée(s) (dont %d reprise(s) sans retéléchargement), %d sans donnée LiDAR, %d hors du masque forestier (non traitées) ; MNH brut jamais conservé, au plus une dalle de %s o en transit",
    n[["tiles_h0"]] , n[["tiles_resumed"]], n[["tiles_none"]], n[["tiles_out"]], fr_num(max_raw)))
  if (n[["tiles_none"]] > 0) report_add(report, "Cellules sans valeur", sprintf(
    "h0.tif : %d dalle(s) sans donnée LiDAR, soit %d cellule(s) (dont %d forestière(s)) ; laissées au nodata, jamais comblées",
    n[["tiles_none"]], n[["cells_none"]], n[["cells_none_forest"]]))
  report_add(report, "Cellules sans valeur", sprintf(
    "h0.tif : %d cellule(s) sans valeur au total (dont %d forestière(s)) ; laissées au nodata, aucune hauteur devinée",
    n[["h0_na"]], n[["h0_na_forest"]]))
  written <- c(unname(paths), out("ser.csv"))
  if (!is.null(contour)) {
    buffer_paths <- write_buffer(zone_dir, cfgp, res, tmpl, contour, k_buffer, mask_all, mask_sf,
                                 clipped$outside_m2, tiles_dir, report)
    written <- c(written, buffer_paths)
  }
  report_path <- out("rapport_prepare.html")
  write_prepare_report(report, report_path)
  written <- c(written, report_path)
  if (validate) {
    contracts <- c(grid.tif = "prepare.grid", forest_mask.tif = "prepare.forest_mask",
                   ser.tif = "prepare.ser", h0.tif = "prepare.h0")
    for (f in names(contracts)) validate_file(contracts[[f]], out(f), grid = if (f == "grid.tif") NULL else paths[["grid"]])
    validate_file("prepare.ser_categories", out("ser.csv"))
    if (!is.null(contour)) {
      validate_file("prepare.buffer_mask", buffer_paths[1], grid = buffer_paths[1])   # sa propre grille, élargie
      validate_file("prepare.buffer_forest_mask", buffer_paths[2], grid = buffer_paths[1])
      validate_file("prepare.buffer_h0", buffer_paths[3], grid = buffer_paths[1])
    }
  }
  invisible(written)
}
