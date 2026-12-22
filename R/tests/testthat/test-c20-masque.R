# tools/c20/masque.R (mission 331) : millésime le plus récent, LA6 retiré, découpe au contour. Aucun réseau.
source(file.path(Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../..")), "tools", "c20", "masque.R"),
       local = TRUE, chdir = FALSE)

test_that("le dernier millésime de la BD Forêt V2 est pris, jamais la V1", {
  flux <- "BDFORET_1-0__SHP_LAMB93_D052_2019-01-01 BDFORET_2-0__SHP_LAMB93_D052_2014-04-01 BDFORET_2-0__SHP_LAMB93_D052_2017-10-04"
  expect_identical(choisir_millesime(flux, "52"), "BDFORET_2-0__SHP_LAMB93_D052_2017-10-04")
  expect_error(choisir_millesime(flux, "08"), "absente")
})

test_that("LA6 retiré, polygones découpés au contour, surfaces comptées", {
  carre <- function(x0, x1) sf::st_polygon(list(rbind(c(x0, 0), c(x1, 0), c(x1, 100), c(x0, 100), c(x0, 0))))
  bd <- sf::st_sf(ID = c("a", "b", "c", "d"), CODE_TFV = c("FF1", "FF1", "LA6", "FF0"), ESSENCE = "x",
                  geometry = sf::st_sfc(carre(0, 100), carre(150, 250), carre(0, 100), carre(400, 500), crs = 2154))
  contour <- sf::st_sf(geometry = sf::st_sfc(carre(0, 200), crs = 2154))
  m <- masquer_departement(bd, contour)
  expect_identical(sort(m$masque$id), c("a", "b"))
  expect_equal(m$comptes$retires_la6, 1)
  expect_equal(m$comptes$hors_contour, 1)
  expect_equal(c(m$comptes$ha_gardes, m$comptes$ha_hors_contour), c(1.5, 1.5))
})
