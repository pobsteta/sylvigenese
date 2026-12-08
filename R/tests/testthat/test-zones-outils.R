# Tests des outils de tools/zones (mission 101, R/zones_outils.R) : sans lidR ni données réelles.

test_that("heure GPS standard ajustée -> date : 1980-01-06 + (t + 1e9) s", {
  # 2025-01-24 12:00 UTC en heure GPS standard ajustée : secondes depuis 1980-01-06, moins 1e9
  t24 <- as.numeric(difftime(as.POSIXct("2025-01-24 12:00:00", tz = "UTC"), as.POSIXct("1980-01-06", tz = "UTC"), units = "secs")) - 1e9
  expect_true(t24 > 4e8 && t24 < 5e8)                       # l'ordre de grandeur des dalles réelles (4,2e8 s)
  expect_identical(flight_dates_from_gpstime(c(t24, t24 + 100)), rep(as.Date("2025-01-24"), 2))
  # un jour plus tôt : 14 jours avant le 24 donne le 10 ; 10 jours avant, le 14
  expect_identical(flight_dates_from_gpstime(t24 - 10 * 86400), as.Date("2025-01-14"))
})

test_that("une heure GPS tenue dans une semaine ne donne aucune date : refus nommé", {
  expect_error(flight_dates_from_gpstime(c(10, 500000, 604800)), "heure GPS dans la semaine")
  expect_error(flight_dates_from_gpstime(numeric(0)), "heure GPS absente")
  expect_error(flight_dates_from_gpstime(c(1e8, NA)), "heure GPS absente")
})

test_that("des dates hors de la plage sont refusées", {
  t2005 <- as.numeric(difftime(as.POSIXct("2005-06-01", tz = "UTC"), as.POSIXct("1980-01-06", tz = "UTC"), units = "secs")) - 1e9
  # 2005 + 2e9 s tombe en 2068 : hors plage
  expect_error(flight_dates_from_gpstime(t2005 + 2e9), "dates hors de")
})

test_that("dalle à deux dates : la plus récente, avec la part de points de chacune", {
  d <- as.Date(c(rep("2025-01-14", 1), rep("2025-01-24", 9)))
  r <- summarise_flight_dates(d)
  expect_identical(r$date, as.Date("2025-01-24"))
  expect_identical(r$parts, "2025-01-14:10.0%;2025-01-24:90.0%")
  expect_identical(r$n, 10L)
  # une seule date
  expect_identical(summarise_flight_dates(rep(as.Date("2025-01-24"), 4))$parts, "2025-01-24:100.0%")
})

test_that("t0 : année du vol le plus récent, quelle que soit la source des dates", {
  expect_identical(t0_from_dates(as.Date(c("2021-07-01", "2022-07-01"))), 2022L)
  expect_identical(t0_from_dates(c("2024-12-31", "2025-01-24")), 2025L)         # dates données en texte (--flight-date)
  expect_identical(t0_from_dates(as.Date("2025-01-14")), 2025L)
  expect_error(t0_from_dates(as.Date(character(0))), "t0 : aucune date")
})

test_that("--drop-tfv : les codes demandés sont retirés, les autres gardés (FF0 comprises), et dits", {
  bd <- sf::st_sf(id = paste0("p", 1:5), code_tfv = c("FF1-09-09", "LA6", "FF0", "LA6", "LA4"),
                  geometry = sf::st_sfc(lapply(1:5, function(i) sf::st_point(c(i, i))), crs = 2154))
  r <- filter_bdforet_tfv(bd, "LA6")
  expect_identical(r$removed$id, c("p2", "p4"))
  expect_identical(r$kept$id, c("p1", "p3", "p5"))                                 # FF0 (p3) gardée
  r2 <- filter_bdforet_tfv(bd, c("LA6", "LA4"))
  expect_identical(r2$removed$id, c("p2", "p4", "p5"))
  expect_identical(nrow(filter_bdforet_tfv(bd, character(0))$removed), 0L)
})

test_that("sans colonne code_tfv : refus nommé", {
  bd <- sf::st_sf(id = "p1", geometry = sf::st_sfc(sf::st_point(c(1, 1)), crs = 2154))
  expect_error(filter_bdforet_tfv(bd, "LA6"), "colonne code_tfv absente")
})

test_that("paramètres du Lambert-93 : EPSG:2154 passe, une dalle en Lambert II étendu est refusée sans être forcée", {
  expect_true(check_lambert93_params(sf::st_crs(2154)))
  # même projection avec un nom de datum et un ellipsoïde WGS84, comme les dalles IGN : accepté
  wgs <- sf::st_crs("+proj=lcc +lat_0=46.5 +lon_0=3 +lat_1=49 +lat_2=44 +x_0=700000 +y_0=6600000 +ellps=WGS84 +units=m +no_defs")
  expect_true(check_lambert93_params(wgs))
  expect_error(check_lambert93_params(sf::st_crs(27572), label = "dalle_x"), "dalle_x : système de coordonnées différent du Lambert-93")
  expect_error(check_lambert93_params(sf::st_crs(4326)), "différent du Lambert-93")
})

# ------------------------------------------------------------------ station et h_pot (mission 103)

test_that("correspondance des noms de sylvostation vers les entrées de prepare (spec §3)", {
  expect_identical(unname(SYLVOSTATION_FILES[c("gradients.tif", "types.tif", "types.csv", "fertilite.csv")]),
                   c("station_gradients.tif", "station_type.tif", "types.csv", "fertilite.csv"))
  expect_length(SYLVOSTATION_FILES, 4L)
})

types_sylvostation <- function(azonal = c("FALSE", "FALSE")) {
  data.frame(type = c("T1-H1-B1", "T1-H1-B2"), id = c("1", "2"), azonal = azonal, area_ha = c("47.96", "121.6"),
             part_surface = c("0.0192218285586033", "0.0487359122753579"), trophic = c("5.69", "5.65"),
             hydric = c("-61.2", "-62.0"), bioclim = c("0.0857", "0.708"), n_placettes = c("149", "311"),
             stringsAsFactors = FALSE)
}

test_that("types.csv de sylvostation : colonne azonal (toute FALSE) retirée et ordre du contrat, dits ; valeurs intactes", {
  r <- station_types_to_contract(types_sylvostation())
  expect_identical(names(r$table), STATION_TYPES_COLUMNS)
  expect_identical(r$table$part_surface, c("0.0192218285586033", "0.0487359122753579"))   # texte tel quel
  expect_match(paste(r$notes, collapse = " "), "azonal retirée")
  expect_match(paste(r$notes, collapse = " "), "ordre du contrat")
  # sans azonal et déjà dans l'ordre : rien à dire
  ok <- types_sylvostation()[, c("id", "type", "area_ha", "part_surface", "trophic", "hydric", "bioclim", "n_placettes")]
  expect_length(station_types_to_contract(ok)$notes, 0L)
})

test_that("types.csv : une station azonale, une colonne inconnue ou une colonne manquante : refus nommé", {
  expect_error(station_types_to_contract(types_sylvostation(c("FALSE", "TRUE"))), "1 type\\(s\\) azonal\\(aux\\) sur 2")
  d <- types_sylvostation(); d$surprise <- "x"
  expect_error(station_types_to_contract(d), "colonne inattendue « surprise »")
  d2 <- types_sylvostation(); d2$hydric <- NULL
  expect_error(station_types_to_contract(d2), "absente\\(s\\) : hydric")
})

test_that("write_station_types : séparateur « ; », type entre guillemets, valeurs telles quelles", {
  f <- tempfile(fileext = ".csv")
  write_station_types(station_types_to_contract(types_sylvostation())$table, f)
  l <- readLines(f)
  expect_identical(l[1], '"id";"type";"area_ha";"part_surface";"trophic";"hydric";"bioclim";"n_placettes"')
  expect_identical(l[2], '1;"T1-H1-B1";47.96;0.0192218285586033;5.69;-61.2;0.0857;149')
})

test_that("choix de la bande h_pot par son nom exact : « hpot » et « h_pot_sd » ne sont jamais prises", {
  expect_identical(band_index_by_name(c("h_dom", "h_pot", "hpot", "h_pot_sd"), "h_pot"), 2L)
  expect_error(band_index_by_name(c("h_dom", "hpot", "h_pot_sd"), "h_pot"), "bande « h_pot » absente")
  expect_error(band_index_by_name(c("h_pot", "h_pot"), "h_pot"), "présente 2 fois")
})

raster_variables <- function(h_pot_vals) {
  r <- terra::rast(nrows = 4, ncols = 4, xmin = 700000, xmax = 700100, ymin = 6500000, ymax = 6500100, crs = "EPSG:2154", nlyrs = 3)
  names(r) <- c("h_dom", "h_pot", "hpot")
  terra::values(r) <- cbind(rep(20, 16), h_pot_vals, rep(NA_real_, 16))
  r
}

test_that("bande h_pot vide : refus nommé avec la cause de la fiche ; h_dom n'est jamais prise à sa place", {
  fiche <- tempfile(fileext = ".md")
  writeLines(c("# Fiche", "- Aucune validation", "- Hauteur potentielle vide et signalée partout (milieu non fourni) : rapport_h neutralisé"), fiche)
  err <- tryCatch(extract_h_pot_band(raster_variables(rep(NA_real_, 16)), fiche), error = function(e) e)
  expect_s3_class(err, "error")
  expect_match(conditionMessage(err), "bande h_pot vide : 0 valeur sur 16 pixels")
  expect_match(conditionMessage(err), "Hauteur potentielle vide et signalée partout (milieu non fourni)", fixed = TRUE)
  expect_match(conditionMessage(err), "ni h_dom")
  # fiche absente : le dit
  expect_error(extract_h_pot_band(raster_variables(rep(NA_real_, 16)), NULL), "aucune \\(fiche de validation absente ou muette\\)")
})

test_that("bande h_pot renseignée : extraite, nommée h_pot, valeurs de h_pot et non de h_dom", {
  b <- extract_h_pot_band(raster_variables(seq(10, 25, length.out = 16)))
  expect_identical(names(b), "h_pot")
  expect_equal(terra::global(b, "max")[1, 1], 25)
  expect_equal(terra::global(b, "min")[1, 1], 10)                 # h_dom vaut 20 partout : on lit bien h_pot
  # une seule valeur suffit : la bande n'est pas vide
  one <- rep(NA_real_, 16); one[3] <- 12
  expect_equal(terra::global(extract_h_pot_band(raster_variables(one)), "notNA")[1, 1], 1)
})

test_that("station : un raster qui ne couvre pas la grille reste refusé (contrôle strict), avec l'écart", {
  grille <- terra::rast(xmin = 700000, xmax = 700100, ymin = 6500000, ymax = 6500100, resolution = 25, crs = "EPSG:2154")
  large <- terra::rast(xmin = 699900, xmax = 700200, ymin = 6499900, ymax = 6500200, resolution = 25, crs = "EPSG:2154")
  expect_true(check_raster_covers_grid(large, grille))
  expect_true(check_raster_covers_grid(grille, grille))
  court <- terra::rast(xmin = 700000, xmax = 700060, ymin = 6500000, ymax = 6500100, resolution = 20, crs = "EPSG:2154")
  expect_error(check_raster_covers_grid(court, grille, label = "gradients.tif"), "gradients.tif ne couvre pas la grille de la zone : manque 40 m à l'est")
})

test_that("h_pot : couverture partielle dite (part des cellules de forêt, marges), non refusée ; aucune cellule recouverte : refus", {
  grille <- terra::rast(xmin = 700000, xmax = 700100, ymin = 6500000, ymax = 6500100, resolution = 25, crs = "EPSG:2154")
  foret <- terra::setValues(grille, 1)                                    # 16 cellules de forêt
  moitie <- terra::rast(xmin = 700000, xmax = 700050, ymin = 6500000, ymax = 6500100, resolution = 25, crs = "EPSG:2154")
  terra::values(moitie) <- 15
  cov <- grid_coverage_report(moitie, grille, foret)
  expect_equal(cov$share_extent, 0.5)
  expect_equal(cov$share_values, 0.5)
  expect_equal(unname(cov$margins), c(0, 50, 0, 0))                      # manque 50 m à l'est
  expect_match(cov$text, "50.0 % des 16 cellules de forêt")
  expect_match(cov$text, "est 50")
  # emprise couverte mais valeurs absentes sur une partie : la part avec valeur le dit
  trous <- terra::setValues(grille, c(rep(NA_real_, 4), rep(10, 12)))
  expect_equal(grid_coverage_report(trous, grille, foret)$share_values, 0.75)
  # couverture complète
  expect_equal(grid_coverage_report(grille, grille, foret)$share_extent, 1)
  # aucune cellule recouverte : refus nommé
  loin <- terra::rast(xmin = 800000, xmax = 800100, ymin = 6500000, ymax = 6500100, resolution = 25, crs = "EPSG:2154")
  expect_error(grid_coverage_report(loin, grille, foret), "ne recouvre aucune cellule de la grille")
})

test_that("types.csv : une cellule azonal vide dit « valeur vide », pas « type azonal »", {
  d <- types_sylvostation(c("FALSE", ""))
  expect_error(station_types_to_contract(d), "1 valeur\\(s\\) vide\\(s\\) sur 2")
  err <- tryCatch(station_types_to_contract(d), error = function(e) conditionMessage(e))
  expect_false(grepl("azonal\\(aux\\)", err))
  expect_error(station_types_to_contract(types_sylvostation(c("FALSE", "peut-etre"))), "ni TRUE ni FALSE")
})

# ------------------------------------------------------------------ alignement sur la grille (ADR 0009, mission 210)

test_that("check_raster_same_grid : mêmes pixels acceptés, pas différent et décalage refusés par un message nommé", {
  tmpl <- terra::rast(xmin = 845980, xmax = 846980, ymin = 6690020, ymax = 6691020, resolution = 20, crs = "EPSG:2154")
  meme <- terra::rast(xmin = 845900, xmax = 847000, ymin = 6690000, ymax = 6691100, resolution = 20, crs = "EPSG:2154")
  expect_true(check_raster_same_grid(meme, tmpl, "gradients.tif")$ok)
  decale <- terra::rast(xmin = 845990, xmax = 846990, ymin = 6690020, ymax = 6691020, resolution = 20, crs = "EPSG:2154")
  expect_error(check_raster_same_grid(decale, tmpl, "gradients.tif"), "gradients.tif : pixels décalés de 10 m \\(x\\)")
  v25 <- terra::rast(xmin = 845980, xmax = 846980, ymin = 6690020, ymax = 6691020, resolution = 25, crs = "EPSG:2154")
  expect_error(check_raster_same_grid(v25, tmpl, "types.tif"), "types.tif : pixel de 25 x 25 m, la grille de la zone a 20 m")
  r <- check_raster_same_grid(decale, tmpl, "h_pot", strict = FALSE)
  expect_false(r$ok)
  expect_match(r$text, "h_pot : pixels décalés")
})
