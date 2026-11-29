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
