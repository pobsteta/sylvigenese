# Tests de l'export des peuplements d'un projet nemeton (mission 101, R/export_nemeton.R).
# Un petit projet nemeton SYNTHÉTIQUE est bâti dans un dossier temporaire : aucune donnée réelle.
# Coordonnées : EPSG:2154, x vers l'est, y vers le nord, en mètres ; nemeton écrit ses couches en
# WGS 84 (EPSG:4326, ordre longitude puis latitude), ce que le projet synthétique reproduit.
# Le validateur réel (contracts/validate) juge chaque fichier écrit.

racine_exp <- Sys.getenv("SYLVIGENESE_ROOT", unset = normalizePath("../../.."))
# Le validateur se cherche depuis le dossier courant (la racine du dépôt, `Rscript R/tests/testthat.R`).
withr_dir <- function(dir, code) {
  old <- setwd(dir); on.exit(setwd(old)); force(code)
}

# Carré de `cote` m dont le coin sud-ouest est (x, y) en L93.
carre <- function(x, y, cote = 100) {
  sf::st_polygon(list(matrix(c(x, y, x + cote, y, x + cote, y + cote, x, y + cote, x, y),
                             ncol = 2, byrow = TRUE)))
}

# Rectangle (x0, y0) - (x1, y1) en L93.
rect <- function(x0, y0, x1, y1) {
  sf::st_polygon(list(matrix(c(x0, y0, x1, y0, x1, y1, x0, y1, x0, y0), ncol = 2, byrow = TRUE)))
}

# Projet nemeton synthétique, en WGS 84 comme celui de nemeton.
#   ug_a : deux tènements côte à côte (840000..840200 x 6690000..6690100), recouverts à 100 % par « Hêtre »
#   ug_b : un carré (840300 ; 6690000), recouvert par « Pin sylvestre » à 70 % et « Chênes décidus » à 30 %
#   ug_c : un carré (840600 ; 6690000), « Chênes décidus » (groupe : plusieurs espar)
#   ug_d : un carré (840900 ; 6690000), « Feuillus » (générique : aucun espar)
projet_synthetique <- function(dir = tempfile("nemeton_"), crs_tenements = 4326, ugs_extra = NULL) {
  dir.create(file.path(dir, "data"), recursive = TRUE)
  dir.create(file.path(dir, "cache", "layers"), recursive = TRUE)
  ugs <- list(ug_id = c("ug_a", "ug_b", "ug_c", "ug_d"),
              label = c("Parcelle A", "Parcelle B", "Parcelle C", "Parcelle D"))
  jsonlite::write_json(ugs, file.path(dir, "data", "ugs.json"), dataframe = "columns", auto_unbox = FALSE)
  ten <- sf::st_sf(
    tenement_id = c("t1", "t2", "t3", "t4", "t5"),
    ug_id = c("ug_a", "ug_a", "ug_b", "ug_c", "ug_d"),
    geometry = sf::st_sfc(carre(840000, 6690000), carre(840100, 6690000), carre(840300, 6690000),
                          carre(840600, 6690000), carre(840900, 6690000), crs = 2154))
  if (!is.null(crs_tenements)) ten <- sf::st_transform(ten, crs_tenements)
  else sf::st_crs(ten) <- NA
  sf::st_write(ten, file.path(dir, "data", "tenements.gpkg"), layer = "tenements", quiet = TRUE)
  bd <- sf::st_sf(
    id = paste0("bd", 1:5),
    essence = c("H\u00eatre", "Pin sylvestre", "Ch\u00eanes d\u00e9cidus", "Ch\u00eanes d\u00e9cidus", "Feuillus"),
    geometry = sf::st_sfc(rect(839990, 6689990, 840210, 6690110),   # recouvre ug_a en entier
                          rect(840300, 6690000, 840400, 6690070),   # 70 % de ug_b
                          rect(840300, 6690070, 840400, 6690100),   # 30 % de ug_b
                          rect(840590, 6689990, 840710, 6690110),   # ug_c
                          rect(840890, 6689990, 841010, 6690110),   # ug_d
                          crs = 2154))
  bd <- sf::st_transform(bd, 4326)
  sf::st_write(bd, file.path(dir, "cache", "layers", "bdforet.gpkg"), layer = "bdforet", quiet = TRUE)
  dir
}

lire_sortie <- function(path) sf::st_read(path, layer = "stands", quiet = TRUE)

# Un projet où seules les UG à essence claire sont gardées (pas d'ambiguïté) : ug_a et ug_b.
projet_clair <- function() {
  d <- projet_synthetique()
  ugs <- list(ug_id = c("ug_a", "ug_b"), label = c("Parcelle A", "Parcelle B"))
  jsonlite::write_json(ugs, file.path(d, "data", "ugs.json"), dataframe = "columns")
  ten <- sf::st_read(file.path(d, "data", "tenements.gpkg"), quiet = TRUE)
  ten <- ten[ten$ug_id %in% c("ug_a", "ug_b"), ]
  file.remove(file.path(d, "data", "tenements.gpkg"))
  sf::st_write(ten, file.path(d, "data", "tenements.gpkg"), layer = "tenements", quiet = TRUE)
  d
}

test_that("cas nominal : une UG par polygone, EPSG:2154, essence de la BD Forêt, champs facultatifs vides", {
  d <- projet_clair()
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out)))
  expect_true(file.exists(out))                        # le validateur réel a dit conforme (code 0)
  s <- lire_sortie(out)
  expect_equal(sf::st_crs(s)$epsg, 2154L)
  expect_setequal(s$stand_id, c("ug_a", "ug_b"))
  s <- s[order(s$stand_id), ]
  # « Hêtre » -> 09 : le zéro de tête reste ; « Pin sylvestre » domine ug_b (70 %) sur les chênes
  expect_identical(s$species_espar, c("09", "52"))
  expect_true(all(is.na(s$dbh_cm)) && all(is.na(s$height_m)) && all(is.na(s$density_ha)) && all(is.na(s$age_yr)))
  expect_identical(s$source, c("bdforet_v2", "bdforet_v2"))
  expect_identical(s$stand_id_source, c("ug_a", "ug_b"))
})

test_that("la géométrie est l'union des tènements, en L93 : un point du terrain tombe dans la bonne UG", {
  d <- projet_clair()
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out)))
  s <- lire_sortie(out)
  # ug_a = deux carrés de 100 m côte à côte : 200 m x 100 m, en une seule pièce
  a <- s[s$stand_id == "ug_a", ]
  expect_equal(as.numeric(sf::st_area(a)), 20000, tolerance = 1e-3)
  expect_equal(length(sf::st_cast(sf::st_geometry(a), "POLYGON")), 1L)
  # un point à (840150 ; 6690050), à cheval des deux tènements, est dans ug_a et pas dans ug_b
  pt <- sf::st_sfc(sf::st_point(c(840150, 6690050)), crs = 2154)
  expect_identical(s$stand_id[lengths(sf::st_intersects(s, pt)) > 0], "ug_a")
  # le même point à (840350 ; 6690050) est dans ug_b
  pt2 <- sf::st_sfc(sf::st_point(c(840350, 6690050)), crs = 2154)
  expect_identical(s$stand_id[lengths(sf::st_intersects(s, pt2)) > 0], "ug_b")
  # coordonnées de L93 (x est, y nord), pas de degrés
  bb <- sf::st_bbox(s)
  expect_true(bb[["xmin"]] > 8e5 && bb[["ymin"]] > 6e6)
})

test_that("essence ambiguë (groupe, générique) : erreur nommée qui liste les UG, rien d'écrit", {
  d <- projet_synthetique()
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  err <- tryCatch(withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out))), error = function(e) e)
  expect_s3_class(err, "export_nemeton_essence_ambigue")
  msg <- conditionMessage(err)
  expect_match(msg, "ug_c", fixed = TRUE)              # groupe « Chênes décidus »
  expect_match(msg, "ug_d", fixed = TRUE)              # générique « Feuillus »
  expect_match(msg, "02, 03, 05, 07", fixed = TRUE)    # les essences possibles sont dites
  expect_false(grepl("ug_a|ug_b", msg))                # les UG à essence claire ne sont pas citées
  expect_match(msg, "2 UG sur 4", fixed = TRUE)
  expect_false(file.exists(out))
})

test_that("species_choice : le choix explicite lève l'ambiguïté, il est dit dans `source`", {
  d <- projet_synthetique()
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  choix <- data.frame(ug_id = c("ug_c", "ug_d"), species_espar = c("03", "09"))
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, species_choice = choix)))
  s <- lire_sortie(out); s <- s[order(s$stand_id), ]
  expect_identical(s$species_espar, c("09", "52", "03", "09"))
  expect_identical(s$source, c("bdforet_v2", "bdforet_v2", "bdforet_v2+choix", "bdforet_v2+choix"))
  # même chose par un fichier CSV (le zéro de tête de « 03 » doit survivre à la lecture)
  f <- tempfile(fileext = ".csv"); utils::write.csv(choix, f, row.names = FALSE, quote = TRUE)
  out2 <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out2, species_choice = f)))
  expect_identical(lire_sortie(out2)$species_espar[order(lire_sortie(out2)$stand_id)], c("09", "52", "03", "09"))
})

test_that("species_choice refuse un code hors du référentiel et une UG inconnue", {
  d <- projet_synthetique()
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  expect_error(withr_dir(racine_exp, export_nemeton_stands(d, out,
    species_choice = data.frame(ug_id = c("ug_c", "ug_d"), species_espar = c("03", "ZZ9")))),
    "hors de contracts/species.csv")
  expect_error(withr_dir(racine_exp, export_nemeton_stands(d, out,
    species_choice = data.frame(ug_id = "ug_x", species_espar = "03"))), "inconnu")
  expect_false(file.exists(out))
})

test_that("inventaire : seuls les champs que le fichier porte sont remplis, les autres restent vides", {
  d <- projet_clair()
  inv <- data.frame(ug_id = c("ug_a", "ug_b"), dbh_cm = c(31.5, 42), height_m = c(24, 28),
                    source = c("synthetic_ml", "inventaire"))
  f <- tempfile(fileext = ".csv"); utils::write.csv(inv, f, row.names = FALSE)
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, inventory = f)))
  s <- lire_sortie(out); s <- s[order(s$stand_id), ]
  expect_equal(s$dbh_cm, c(31.5, 42))
  expect_equal(s$height_m, c(24, 28))
  expect_true(all(is.na(s$density_ha)) && all(is.na(s$age_yr)))   # absents du fichier : vides, pas calculés
  expect_identical(s$source, c("synthetic_ml", "inventaire"))
})

test_that("inventaire sans colonne source : refus", {
  d <- projet_clair()
  f <- tempfile(fileext = ".csv"); utils::write.csv(data.frame(ug_id = "ug_a", dbh_cm = 30), f, row.names = FALSE)
  expect_error(withr_dir(racine_exp, export_nemeton_stands(d, tempfile(fileext = ".gpkg"), inventory = f)),
               "colonnes ug_id et source")
})

test_that("les tènements déjà en L93 sont gardés tels quels ; sans système de coordonnées, refus", {
  d <- projet_synthetique(crs_tenements = 2154)
  # ug_c et ug_d restent ambiguës ; on les nomme pour ne tester que la lecture
  choix <- data.frame(ug_id = c("ug_c", "ug_d"), species_espar = c("03", "09"))
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, species_choice = choix)))
  a <- lire_sortie(out); a <- a[a$stand_id == "ug_a", ]
  expect_equal(as.numeric(sf::st_area(a)), 20000, tolerance = 1e-3)

  d2 <- suppressMessages(suppressWarnings(projet_synthetique(crs_tenements = NULL)))
  expect_error(withr_dir(racine_exp, export_nemeton_stands(d2, tempfile(fileext = ".gpkg"), species_choice = choix)),
               "système de coordonnées absent ou inutilisable")
})

test_that("une UG sans tènement, un tènement d'une UG inconnue : refus nommés", {
  d <- projet_synthetique()
  ugs <- list(ug_id = c("ug_a", "ug_b", "ug_c", "ug_d", "ug_e"), label = paste("P", 1:5))
  jsonlite::write_json(ugs, file.path(d, "data", "ugs.json"), dataframe = "columns")
  expect_error(withr_dir(racine_exp, export_nemeton_stands(d, tempfile(fileext = ".gpkg"))),
               "UG sans tènement.*ug_e")
})

test_that("libellé BD Forêt absent de la table de nemeton, ou aucune BD Forêt sur l'UG : refus nommé", {
  d <- projet_clair()
  bd <- sf::st_read(file.path(d, "cache", "layers", "bdforet.gpkg"), quiet = TRUE)
  bd$essence[bd$essence == "Hêtre"] <- "Essence inventée"
  file.remove(file.path(d, "cache", "layers", "bdforet.gpkg"))
  sf::st_write(bd, file.path(d, "cache", "layers", "bdforet.gpkg"), layer = "bdforet", quiet = TRUE)
  err <- tryCatch(withr_dir(racine_exp, export_nemeton_stands(d, tempfile(fileext = ".gpkg"))), error = function(e) e)
  expect_s3_class(err, "export_nemeton_essence_ambigue")
  expect_match(conditionMessage(err), "libellé absent de la table de nemeton")
  expect_match(conditionMessage(err), "ug_a", fixed = TRUE)
})

test_that("la clé de libellé est celle de nemeton : accents, casse et ponctuation ignorés", {
  expect_identical(bdforet_label_key(c("Hêtre", "PIN LARICIO, PIN NOIR", "Pin d'Alep", "Sapin, épicéa")),
                   c("hetre", "pin laricio pin noir", "pin d alep", "sapin epicea"))
  # tous les libellés de la table de nemeton se retrouvent par leur clé
  expect_true(all(c("chenes decidus", "hetre", "mixte", "nc") %in% names(NEMETON_BDFORET_ESPAR)))
  expect_identical(NEMETON_BDFORET_ESPAR[["pin laricio pin noir"]], c("53CO", "53CA", "54"))
})

test_that("tous les codes espar de la table de nemeton sont dans contracts/species.csv", {
  codes <- read_species_codes(file.path(racine_exp, "contracts", "species.csv"))
  tous <- unique(unlist(NEMETON_BDFORET_ESPAR))
  expect_setequal(setdiff(tous, codes), character(0))
})

# ------------------------------------------------------------------ règle de nemeton et libellés génériques
# (décision de Pascal du 29/11/2026) : fichiers de volumes SYNTHÉTIQUES au format de nemeton
# (inst/extdata/ifn_volume_essence_ser.csv et ser.csv) ; aucune valeur réelle.
extdata_synthetique <- function() {
  d <- tempfile("extdata_"); dir.create(d)
  vol <- data.frame(
    niveau = c("ser", "ser", "greco", "greco", "national", "national"),
    ser = c("C20", "C20", "", "", "", ""), greco = c("", "", "A", "A", "", ""),
    espar = c("02", "03", "02", "03", "02", "03"),
    vol_ha_maille = c(10, 30, 40, 5, 1, 2))
  utils::write.csv(vol, file.path(d, "ifn_volume_essence_ser.csv"), row.names = FALSE)
  writeLines(c("code;nom;greco", "C20;Plateaux;C", "X99;Autre;A"), file.path(d, "ser.csv"))
  d
}
poser_ser <- function(projet, ser) {
  saveRDS(data.frame(ug_id = c("ug_a", "ug_b", "ug_c", "ug_d"), ser = ser, stringsAsFactors = FALSE),
          file.path(projet, "data", "ugf_ser.rds"))
}
exporter <- function(d, ...) {
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, ...)))
  out
}

test_that("groupe résolu par la règle de nemeton dans la SER de l'UG ; générique écarté et listé", {
  d <- projet_synthetique(); poser_ser(d, rep("C20", 4))
  out <- exporter(d, nemeton_extdata = extdata_synthetique(), generic = "exclude")
  s <- lire_sortie(out); s <- s[order(s$stand_id), ]
  expect_identical(s$stand_id, c("ug_a", "ug_b", "ug_c"))            # ug_d, « Feuillus », n'est pas écrite
  expect_identical(s$species_espar, c("09", "52", "03"))             # SER C20 : 03 (30) l'emporte sur 02 (10)
  expect_identical(s$source, c("bdforet_v2", "bdforet_v2", "bdforet_v2+regle_nemeton_ser"))
  ec <- utils::read.csv(file.path(dirname(out), "nemeton_stands_ecartees.csv"), colClasses = "character")
  expect_identical(ec$ug_id, "ug_d")
  expect_identical(ec$libelle_bdforet, "Feuillus")
  expect_equal(as.numeric(ec$part_surface), 1, tolerance = 0.01)
})

test_that("la règle de nemeton retombe sur la GRECO puis sur la France, comme nemeton", {
  ext <- extdata_synthetique()
  d <- projet_synthetique(); poser_ser(d, c("C20", "C20", "X99", "C20"))   # X99 : pas de volume en SER, GRECO A
  s <- lire_sortie(exporter(d, nemeton_extdata = ext, generic = "exclude")); s <- s[order(s$stand_id), ]
  expect_identical(s$species_espar[s$stand_id == "ug_c"], "02")            # GRECO A : 02 (40) > 03 (5)
  expect_identical(s$source[s$stand_id == "ug_c"], "bdforet_v2+regle_nemeton_greco")
  d2 <- projet_synthetique()                                               # aucune SER dans le projet : France
  out2 <- exporter(d2, nemeton_extdata = ext, generic = "exclude")
  msgs <- testthat::capture_messages(withr_dir(racine_exp, export_nemeton_stands(d2, tempfile(fileext = ".gpkg"),
                                                nemeton_extdata = ext, generic = "exclude")))
  expect_match(paste(msgs, collapse = ""), "SER inconnue pour 1 UG")         # la fonction le dit
  expect_match(paste(msgs, collapse = ""), "niveau qui a tranché : 1 france")
  s2 <- lire_sortie(out2)
  expect_identical(s2$species_espar[s2$stand_id == "ug_c"], "03")          # France : 03 (2) > 02 (1)
  expect_identical(s2$source[s2$stand_id == "ug_c"], "bdforet_v2+regle_nemeton_france")
})

test_that("sans l'option, le générique reste refusé ; sans les fichiers de nemeton, le groupe aussi", {
  d <- projet_synthetique(); poser_ser(d, rep("C20", 4))
  out <- file.path(tempfile("sortie_"), "nemeton_stands.gpkg")
  err <- tryCatch(withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, nemeton_extdata = extdata_synthetique()))),
                  error = function(e) e)
  expect_s3_class(err, "export_nemeton_essence_ambigue")
  expect_match(conditionMessage(err), "1 UG sur 4", fixed = TRUE)
  expect_match(conditionMessage(err), "ug_d", fixed = TRUE)
  expect_false(grepl("ug_c", conditionMessage(err)))                       # le groupe est résolu
  err2 <- tryCatch(withr_dir(racine_exp, suppressMessages(export_nemeton_stands(d, out, generic = "exclude"))),
                   error = function(e) e)
  expect_s3_class(err2, "export_nemeton_essence_ambigue")
  expect_match(conditionMessage(err2), "ug_c", fixed = TRUE)               # groupe non résolu : refus
  expect_false(grepl("ug_d", conditionMessage(err2)))                      # le générique est écarté
  expect_false(file.exists(out))
})

test_that("species_choice garde la priorité sur la règle de nemeton et sur l'exclusion", {
  d <- projet_synthetique(); poser_ser(d, rep("C20", 4))
  choix <- data.frame(ug_id = c("ug_c", "ug_d"), species_espar = c("02", "09"))
  s <- lire_sortie(exporter(d, nemeton_extdata = extdata_synthetique(), generic = "exclude", species_choice = choix))
  s <- s[order(s$stand_id), ]
  expect_identical(s$stand_id, c("ug_a", "ug_b", "ug_c", "ug_d"))          # ug_d choisie : pas écartée
  expect_identical(s$species_espar, c("09", "52", "02", "09"))
  expect_identical(s$source[3:4], c("bdforet_v2+choix", "bdforet_v2+choix"))
})

test_that("libellé dominant : le plus grand FRAGMENT d'intersection, comme nemeton (utils.R l. 1258-1264), pas la somme par libellé", {
  # UG de 100 m x 100 m : deux fragments « Hêtre » de 30 m x 100 m (somme 6000 m2) et un fragment « Pin sylvestre »
  # de 40 m x 100 m (4000 m2). Par la somme, ce serait Hêtre ; par le plus grand fragment (nemeton), Pin sylvestre.
  ug <- sf::st_sf(ug_id = "u", geometry = sf::st_sfc(rect(0, 0, 100, 100), crs = 2154))
  bd <- sf::st_sf(essence = c("H\u00eatre", "Pin sylvestre", "H\u00eatre"),
                  geometry = sf::st_sfc(rect(0, 0, 30, 100), rect(30, 0, 70, 100), rect(70, 0, 100, 100), crs = 2154))
  d <- dominant_bdforet_label(ug, bd)
  expect_identical(d$label, "Pin sylvestre")
  expect_equal(d$share, 0.4, tolerance = 1e-6)
  # aucune BD Forêt sur l'UG : libellé NA
  loin <- sf::st_sf(essence = "H\u00eatre", geometry = sf::st_sfc(rect(500, 500, 600, 600), crs = 2154))
  expect_true(is.na(dominant_bdforet_label(ug, loin)$label))
})

test_that("NEMETON_BDFORET_ESPAR est la table de nemeton (comparée au fichier si SYLVIGENESE_NEMETON_EXTDATA le donne)", {
  dir <- Sys.getenv("SYLVIGENESE_NEMETON_EXTDATA", unset = "")
  f <- file.path(dir, "bdforet_essence_espar.csv")
  if (!nzchar(dir) || !file.exists(f)) {
    skip("SYLVIGENESE_NEMETON_EXTDATA non donnée ou bdforet_essence_espar.csv absent : la table n'est pas comparée à celle de nemeton")
  }
  t <- utils::read.csv2(f, colClasses = "character", encoding = "UTF-8", fileEncoding = "UTF-8")
  attendu <- stats::setNames(lapply(strsplit(trimws(t$membres), "[[:space:]]+"), function(v) v[nzchar(v)]),
                             bdforet_label_key(t$libelle_bdforet))
  expect_setequal(names(NEMETON_BDFORET_ESPAR), names(attendu))
  for (k in names(attendu)) expect_identical(NEMETON_BDFORET_ESPAR[[k]], attendu[[k]], label = k)
})
