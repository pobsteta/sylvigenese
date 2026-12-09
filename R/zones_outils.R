# Outils de tools/zones/ (mission 101), sortis du script pour être testés sans lidR ni données réelles.
# Ni valeur écologique ni règle de prepare : dates de vol, année de départ, filtre de la BD Forêt,
# contrôle du Lambert-93 des dalles. Chargé comme tout R/*.R ; tools/zones/lire_dates_vol.R le lit aussi.

# Une semaine GPS, en secondes : une « heure GPS par semaine » ne dépasse jamais cette valeur.
GPS_SEMAINE_S <- 604800

#' Dates de vol d'un échantillon de points, d'après leur heure GPS (décision de Pascal du 29/11/2026) :
#' date = 1980-01-06 UTC + (gpstime + 1e9) secondes, c'est-à-dire l'heure GPS « standard ajustée ».
#' L'en-tête des dalles annonce une heure GPS par semaine, mais les valeurs (autour de 4,2e8 s) ne tiennent
#' pas dans une semaine. Des valeurs qui y tiendraient ne donnent aucune date : refus nommé.
#' Les dates hors de `plage` (2010 à aujourd'hui par défaut) sont refusées aussi.
flight_dates_from_gpstime <- function(gpstime, plage = c(as.Date("2010-01-01"), Sys.Date())) {
  if (length(gpstime) == 0L || anyNA(gpstime)) stop("heure GPS absente ou manquante : aucune date de vol", call. = FALSE)
  if (max(gpstime) <= GPS_SEMAINE_S) {
    stop(sprintf("heure GPS dans la semaine (maximum %g s <= %g s) : aucune date de vol ne s'en déduit", max(gpstime), GPS_SEMAINE_S),
         call. = FALSE)
  }
  d <- as.Date(as.POSIXct("1980-01-06", tz = "UTC") + (gpstime + 1e9))
  if (min(d) < plage[1] || max(d) > plage[2]) {
    stop(sprintf("dates hors de %s à %s (%s à %s)", plage[1], plage[2], min(d), max(d)), call. = FALSE)
  }
  d
}

#' Résumé des dates d'une dalle : `date` = la plus RÉCENTE (celle qui porte la hauteur la plus à jour ; le
#' contrat inputs.lidar_tiles n'admet qu'une date) ; `parts` = toutes les dates avec leur part de points,
#' « AAAA-MM-JJ:xx.x% ; ... » (ordre chronologique).
summarise_flight_dates <- function(dates) {
  tab <- table(as.character(dates))
  parts <- paste(sprintf("%s:%.1f%%", names(tab), 100 * as.numeric(tab) / length(dates)), collapse = ";")
  list(date = max(dates), parts = parts, n = length(dates))
}

#' t0 : année du vol le plus récent (règle de config.yml), quelle que soit la façon dont les dates sont données.
t0_from_dates <- function(dates) {
  d <- as.Date(dates)
  if (length(d) == 0L || anyNA(d)) stop("t0 : aucune date de vol connue, il n'est pas deviné", call. = FALSE)
  as.integer(format(max(d), "%Y"))
}

#' Retire de la BD Forêt les polygones dont `code_tfv` est dans `drop_codes` (nomenclature des types de formation
#' végétale de la BD Forêt V2 de l'IGN). Rend list(kept, removed). Sans colonne code_tfv : refus nommé.
filter_bdforet_tfv <- function(bd, drop_codes) {
  if (!"code_tfv" %in% names(bd)) {
    stop("bdforet.gpkg : colonne code_tfv absente, les formations non boisées ne peuvent pas être retirées", call. = FALSE)
  }
  out <- bd$code_tfv %in% drop_codes
  list(kept = bd[!out, ], removed = bd[out, ])
}

#' Vérifie que le système de coordonnées d'une dalle a les paramètres du Lambert-93 (EPSG:2154) : projection conique
#' conforme, parallèles 44 et 49, latitude d'origine 46,5, méridien 3, fausses origines 700000 et 6600000, mètres.
#' L'ellipsoïde n'est pas comparé : GRS80 et WGS84 diffèrent de moins de 0,1 mm. Les dalles de l'IGN portent un nom de
#' datum « unnamed » mais ces paramètres. Un autre système : refus nommé, jamais forcé.
check_lambert93_params <- function(crs, label = "dalle") {
  p <- sf::st_crs(crs)$proj4string
  get <- function(k) {
    m <- regmatches(p, regexpr(sprintf("\\+%s=[^ ]+", k), p))
    if (length(m) == 0L) NA_character_ else sub(sprintf("^\\+%s=", k), "", m)
  }
  want <- c(proj = "lcc", lat_0 = 46.5, lon_0 = 3, lat_1 = 49, lat_2 = 44, x_0 = 700000, y_0 = 6600000, units = "m")
  got <- vapply(names(want), get, character(1))
  ok <- vapply(names(want), function(k) {
    if (is.na(got[[k]])) return(FALSE)
    if (k %in% c("proj", "units")) identical(got[[k]], want[[k]])
    else isTRUE(all.equal(as.numeric(got[[k]]), as.numeric(want[[k]])))
  }, logical(1))
  if (!all(ok)) {
    stop(sprintf("%s : système de coordonnées différent du Lambert-93 (paramètres %s ; trouvés : %s) : il n'est pas forcé en EPSG:2154",
                 label, paste(names(want)[!ok], collapse = ", "), p), call. = FALSE)
  }
  invisible(TRUE)
}

# ------------------------------------------------------------------ sorties de sylvostation et de typopeuplement (mission 103)

#' Correspondance des noms de fichiers de sylvostation (dossier C20/ d'une SER) vers les entrées de prepare
#' (spec §3, ligne station_gradients.tif, station_type.tif, fertilite.csv ; types.csv est lu par prepare sous ce nom).
SYLVOSTATION_FILES <- c("gradients.tif" = "station_gradients.tif", "types.tif" = "station_type.tif",
                        "types.csv" = "types.csv", "fertilite.csv" = "fertilite.csv")

#' Colonnes de types.csv au contrat inputs.station_types (contracts/tables/inputs/station_types.schema.json),
#' dans l'ordre du contrat.
STATION_TYPES_COLUMNS <- c("id", "type", "area_ha", "part_surface", "trophic", "hydric", "bioclim", "n_placettes")

#' Met types.csv de sylvostation au contrat inputs.station_types. Écart connu, MÉCANIQUE et dit : sylvostation écrit
#' `type;id;azonal;area_ha;...` alors que le contrat est `id;type;area_ha;...` (colonne `azonal` ajoutée par la mission 055 de
#' sylvostation, ordre inversé). On retire `azonal` SEULEMENT si elle ne porte aucune station azonale (toutes FALSE) :
#' sinon refus nommé avec le décompte, car la retirer perdrait une information. On remet les colonnes dans l'ordre du
#' contrat, sans toucher aux valeurs (elles restent du texte tel quel). `df` : data.frame de colonnes en texte.
#' Rend list(table, notes) ; `notes` dit chaque correction.
station_types_to_contract <- function(df) {
  notes <- character()
  manque <- setdiff(STATION_TYPES_COLUMNS, names(df))
  if (length(manque) > 0L) {
    stop(sprintf("types.csv : colonne(s) du contrat absente(s) : %s ; trouvées : %s",
                 paste(manque, collapse = ", "), paste(names(df), collapse = ", ")), call. = FALSE)
  }
  extra <- setdiff(names(df), STATION_TYPES_COLUMNS)
  for (k in extra) {
    if (identical(k, "azonal")) {
      v <- toupper(trimws(df$azonal))
      n_vide <- sum(is.na(df$azonal) | v == "")
      if (n_vide > 0L) {
        stop(sprintf("types.csv : colonne azonal : %d valeur(s) vide(s) sur %d, ni TRUE ni FALSE : refus, rien n'est deviné", n_vide, nrow(df)), call. = FALSE)
      }
      n_autre <- sum(!v %in% c("TRUE", "FALSE"))
      if (n_autre > 0L) {
        stop(sprintf("types.csv : colonne azonal : %d valeur(s) ni TRUE ni FALSE sur %d (par exemple « %s ») : refus", n_autre, nrow(df),
                     df$azonal[!v %in% c("TRUE", "FALSE")][1]), call. = FALSE)
      }
      n_az <- sum(v == "TRUE")
      if (n_az > 0L) {
        stop(sprintf("types.csv : %d type(s) azonal(aux) sur %d (colonne azonal) : la retirer perdrait l'information ; le contrat inputs.station_types n'a pas cette colonne",
                     n_az, nrow(df)), call. = FALSE)
      }
      notes <- c(notes, sprintf("colonne azonal retirée (FALSE sur les %d types) : absente du contrat inputs.station_types", nrow(df)))
    } else {
      stop(sprintf("types.csv : colonne inattendue « %s » (absente du contrat inputs.station_types) : refus, non retirée", k), call. = FALSE)
    }
  }
  if (!identical(names(df)[names(df) %in% STATION_TYPES_COLUMNS], STATION_TYPES_COLUMNS)) {
    notes <- c(notes, "colonnes remises dans l'ordre du contrat (id puis type)")
  }
  list(table = df[, STATION_TYPES_COLUMNS, drop = FALSE], notes = notes)
}

#' Écrit types.csv comme sylvostation (séparateur « ; », noms de colonnes et types entre guillemets, valeurs telles quelles).
write_station_types <- function(df, path) {
  head <- paste(sprintf("\"%s\"", names(df)), collapse = ";")
  rows <- apply(df, 1L, function(r) {
    r[["type"]] <- sprintf("\"%s\"", r[["type"]])
    paste(r, collapse = ";")
  })
  writeLines(c(head, rows), path, useBytes = TRUE)
  invisible(path)
}

#' Index de la bande de nom EXACT `name` ; refus nommé si elle manque ou si le nom est porté deux fois. Un nom voisin
#' (« hpot », « h_pot_sd ») n'est jamais pris pour elle.
band_index_by_name <- function(band_names, name = "h_pot") {
  i <- which(band_names == name)
  if (length(i) == 0L) {
    stop(sprintf("bande « %s » absente ; bandes trouvées : %s", name, paste(band_names, collapse = ", ")), call. = FALSE)
  }
  if (length(i) > 1L) stop(sprintf("bande « %s » présente %d fois", name, length(i)), call. = FALSE)
  i
}

#' Cause écrite par typopeuplement pour une hauteur potentielle vide, lue dans sa fiche de validation : la première ligne
#' qui parle de « hauteur potentielle » ou de « h_pot ». NA si la fiche manque ou n'en parle pas.
typopeuplement_h_pot_cause <- function(fiche_path) {
  if (is.null(fiche_path) || !file.exists(fiche_path)) return(NA_character_)
  l <- readLines(fiche_path, warn = FALSE, encoding = "UTF-8")
  hit <- grep("hauteur potentielle|h_pot|milieu non fourni", l, ignore.case = TRUE, value = TRUE)
  if (length(hit) == 0L) NA_character_ else sub("^[-* ]+", "", trimws(hit[1]))
}

#' Extrait la bande `h_pot` d'un raster de typopeuplement (variables.tif). Refus nommé si la bande manque ou n'a AUCUNE valeur
#' (en citant la cause de la fiche si elle existe) : h_pot n'est jamais remplacé par h_dom ni par un autre calcul.
#' Rend une couche nommée « h_pot ».
extract_h_pot_band <- function(r, fiche_path = NULL) {
  i <- band_index_by_name(names(r), "h_pot")
  b <- r[[i]]
  n_ok <- as.numeric(terra::global(b, "notNA")[1, 1])
  if (is.na(n_ok) || n_ok == 0) {
    cause <- typopeuplement_h_pot_cause(fiche_path)
    stop(sprintf("bande h_pot vide : 0 valeur sur %d pixels ; cause écrite par typopeuplement : %s ; h_pot n'est remplacé par aucun autre calcul (ni h_dom)",
                 terra::ncell(b), if (is.na(cause)) "aucune (fiche de validation absente ou muette)" else sprintf("« %s »", cause)),
         call. = FALSE)
  }
  names(b) <- "h_pot"
  b
}

#' Vérifie que l'emprise d'un raster couvre celle de la grille de la zone (`tmpl`) ; refus nommé sinon, avec l'écart.
check_raster_covers_grid <- function(r, tmpl, label = "raster", tol = 1e-6) {
  e <- as.vector(terra::ext(r)); g <- as.vector(terra::ext(tmpl))        # xmin, xmax, ymin, ymax
  ecart <- c(ouest = e[[1]] - g[[1]], est = g[[2]] - e[[2]], sud = e[[3]] - g[[3]], nord = g[[4]] - e[[4]])
  if (any(ecart > tol)) {
    stop(sprintf("%s ne couvre pas la grille de la zone : manque %s m à l'%s",
                 label, paste(sprintf("%g", ecart[ecart > tol]), collapse = " / "),
                 paste(names(ecart)[ecart > tol], collapse = " / ")), call. = FALSE)
  }
  invisible(TRUE)
}

#' Alignement d'un raster livré sur la grille de la zone (ADR 0009, mission 210) : même pas et même réseau de
#' pixels (origine décalée d'un multiple entier du pas), pour que la lecture se fasse **sans rééchantillonnage**.
#' Refus nommé du pas différent et du décalage, jamais de correction silencieuse. Rend list(ok, text) ;
#' `strict = TRUE` arrête au lieu de rendre ok = FALSE.
check_raster_same_grid <- function(r, tmpl, label = "raster", tol = 1e-6, strict = TRUE) {
  rr <- terra::res(r); rg <- terra::res(tmpl)
  fin <- function(msg) if (strict) stop(msg, call. = FALSE) else list(ok = FALSE, text = msg)
  if (any(abs(rr - rg) > tol)) {
    return(fin(sprintf("%s : pixel de %g x %g m, la grille de la zone a %g m ; lecture sans rééchantillonnage impossible (ADR 0009)",
                       label, rr[1], rr[2], rg[1])))
  }
  dx <- (terra::xmin(r) - terra::xmin(tmpl)) / rg[1]
  dy <- (terra::ymax(r) - terra::ymax(tmpl)) / rg[2]
  # écart au réseau, en m, entre -pas/2 et pas/2
  ex <- (dx - round(dx)) * rg[1]; ey <- (dy - round(dy)) * rg[2]
  if (abs(ex) > tol || abs(ey) > tol) {
    return(fin(sprintf("%s : pixels décalés de %g m (x) et %g m (y) par rapport à la grille de la zone ; lecture sans rééchantillonnage impossible (ADR 0009)",
                       label, ex, ey)))
  }
  list(ok = TRUE, text = sprintf("%s : mêmes pixels que la grille de la zone (%g m)", label, rg[1]))
}

#' Couverture d'une grille par un raster (h_pot, mission 103) : marges manquantes par côté (m, 0 si couvert), part des cellules de
#' forêt (`forest` : raster de la grille, 1 en forêt) dont le centre tombe dans l'emprise du raster, et part de celles où il porte
#' une valeur. Refus nommé SEULEMENT si le raster ne recouvre aucune cellule de la grille. Rend list(margins, share_extent,
#' share_values, text).
grid_coverage_report <- function(r, tmpl, forest) {
  e <- as.vector(terra::ext(r)); g <- as.vector(terra::ext(tmpl))
  margins <- c(ouest = max(0, e[[1]] - g[[1]]), est = max(0, g[[2]] - e[[2]]), sud = max(0, e[[3]] - g[[3]]), nord = max(0, g[[4]] - e[[4]]))
  cells <- which(terra::values(forest, mat = FALSE) == 1)
  xy <- terra::xyFromCell(forest, cells)
  inside <- xy[, 1] >= e[[1]] & xy[, 1] <= e[[2]] & xy[, 2] >= e[[3]] & xy[, 2] <= e[[4]]
  if (!any(inside) || e[[2]] <= g[[1]] || e[[1]] >= g[[2]] || e[[4]] <= g[[3]] || e[[3]] >= g[[4]]) {
    stop(sprintf("le raster ne recouvre aucune cellule de la grille (emprise x %g-%g, y %g-%g ; grille x %g-%g, y %g-%g)",
                 e[[1]], e[[2]], e[[3]], e[[4]], g[[1]], g[[2]], g[[3]], g[[4]]), call. = FALSE)
  }
  val <- terra::extract(r[[1]], xy[inside, , drop = FALSE])[, 1]
  share_extent <- sum(inside) / length(cells)
  share_values <- sum(!is.na(val)) / length(cells)
  text <- sprintf("%.1f %% des %d cellules de forêt dans l'emprise du raster, %.1f %% avec une valeur ; marges manquantes (m) : %s",
                  100 * share_extent, length(cells), 100 * share_values,
                  paste(sprintf("%s %g", names(margins), margins), collapse = ", "))
  list(margins = margins, share_extent = share_extent, share_values = share_values, text = text)
}
