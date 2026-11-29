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
