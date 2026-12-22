# tools/c20/passe2.R (mission 331) : calcul de h0 par dalles entières, reprise, attentes, puis assemblage
# par prepare_grid_ser sans retéléchargement. Source locale de dalles : aucun réseau.
source(file.path(Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../..")), "tools", "c20", "passe2.R"), local = TRUE)

contour_t <- function(x0, y0, x1, y1) sf::st_sf(geometry = sf::st_as_sfc(sf::st_bbox(
  c(xmin = x0, ymin = y0, xmax = x1, ymax = y1), crs = sf::st_crs(2154))))

test_that("les dalles du contour sont entières et seules celles qui le touchent sont prises", {
  d <- dalles_du_contour(contour_t(700100, 6500100, 700300, 6500300), 200, 20)
  expect_setequal(tile_name(d), c("700000_6500200", "700200_6500200", "700000_6500400", "700200_6500400"))
  expect_true(all(d$cx1 - d$cx0 == 200 & d$cy1 - d$cy0 == 200))
})

test_that("calcul, reprise, puis assemblage identique à prepare seul et sans retéléchargement", {
  z1 <- zone_t(); z2 <- zone_t(); tuiles <- tempfile("tuiles_")
  dalles <- dalles_locales(200, sans = "700200_6500600")
  cfg <- cfg_dalles(dalles)
  suppressMessages(prepare_grid(z1, cfg, validate = FALSE))
  tiles <- dalles_du_contour(contour_t(700000, 6500000, 701000, 6501000), 200, 20)
  res <- suppressMessages(calculer(tiles, cfg$prepare, 20, tuiles, z2, min_free_gb = 0, limit = 3))
  expect_equal(res$faites, 3)
  res <- suppressMessages(calculer(tiles, cfg$prepare, 20, tuiles, z2, min_free_gb = 0))
  expect_equal(c(res$faites, res$total), c(nrow(tiles), nrow(tiles)))
  expect_equal(res$sans_donnee, 1)
  expect_match(readLines(file.path(z2, "avancement.txt"))[1], sprintf("%d faites", nrow(tiles)))
  expect_length(list.files(cfg$prepare$transit_dir), 0L)
  semer_prepare_tiles(z2, cfg, tuiles)
  cfg$prepare$chm_source$dir <- tempfile("vide_")   # toute dalle redemandée serait « sans donnée »
  suppressMessages(prepare_grid(z2, cfg, validate = FALSE))
  expect_identical(val(z1, "h0.tif"), val(z2, "h0.tif"))
})

test_that("source en panne : attentes puis arrêt (code 3), jamais « sans donnée » ; disque plein : code 4", {
  cfg <- cfg_dalles(dalles_locales(500), 500); z <- zone_t(); tuiles <- tempfile("tuiles_")
  tiles <- dalles_du_contour(contour_t(700000, 6500000, 700400, 6500400), 500, 20)
  remplacer("fetch_chm_tile", function(...) stop("IGN refuse"))
  dormi <- numeric()
  e <- tryCatch(suppressMessages(calculer(tiles, cfg$prepare, 20, tuiles, z, min_free_gb = 0,
                                          dormir = function(s) dormi <<- c(dormi, s), attentes = c(1, 2))),
                arret_passe2 = function(e) e)
  expect_equal(e$code, 3L)
  expect_equal(dormi, c(1, 2))
  expect_length(list.files(tuiles), 0L)
  e <- tryCatch(calculer(tiles, cfg$prepare, 20, tuiles, z, min_free_gb = 1e9), arret_passe2 = function(e) e)
  expect_equal(e$code, 4L)
})

test_that("lancer.sh : un seul cœur, nice 15, 6 Go, plancher de 50 Go, journal dans la zone", {
  z <- tempfile("zone_"); dir.create(z); zip <- tempfile(); file.create(zip)
  racine <- Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../.."))
  s <- system2("bash", c(shQuote(file.path(racine, "tools", "c20", "lancer.sh")), shQuote(z), shQuote(zip), "--dry-run"), stdout = TRUE)
  s <- gsub("\\", "", s, fixed = TRUE)
  for (m in c("--unit=c20-passe2", "MemoryMax=6G", "AllowedCPUs=0", "Nice=15", "taskset -c 0", "--min-free-gb 50",
              "journal_calcul.log")) expect_true(grepl(m, s, fixed = TRUE), info = m)
})
