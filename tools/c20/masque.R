# Masque forestier de C20 (mission 331, reprise 1) : inputs/forest_mask.gpkg à partir de la BD Forêt V2 de
# l'IGN, comme tools/zones (LA6 retiré, décision de Pascal du 29/11/2026), découpé au contour de la SER.
# Étape du BRIEF codée ici : la définition de la forêt (spec §3). Téléchargement autorisé par Pascal le 22/12/2026.
# Usage (depuis la racine du dépôt) :
#   Rscript tools/c20/masque.R --zone-dir <zone> --ser-zip <ser_l93.zip> --ser C20 --departements 08,10,...
# Brut dans <zone>/transit/, effacé après chaque département. Sorties : inputs/forest_mask.gpkg,
# L'extraction 7z utilise le paquet py7zr du python du système (/usr/bin/python3), pas celui du venv du validateur.
# inputs/forest_mask_source.csv (une ligne par département : fichier, millésime, comptes, surfaces).
BDFORET_URL <- "https://data.geopf.fr/telechargement/resource/BDFORET"

#' Dernier millésime de la BD Forêt V2 parmi les titres du flux Atom d'un département.
choisir_millesime <- function(flux, dep) {
  motif <- sprintf("BDFORET_2-0__SHP_LAMB93_D0%s_[0-9]{4}-[0-9]{2}-[0-9]{2}", dep)
  noms <- unlist(regmatches(flux, gregexpr(motif, flux)))
  if (length(noms) == 0L) stop("BD Forêt V2 absente du catalogue pour le département ", dep, call. = FALSE)
  max(noms)
}

#' LA6 retiré puis découpe au contour. Rend le masque (colonnes id, code_tfv, essence) et les comptes.
masquer_departement <- function(bd, contour) {
  names(bd) <- ifelse(names(bd) == attr(bd, "sf_column"), names(bd), tolower(names(bd)))
  fl <- filter_bdforet_tfv(bd, "LA6")
  g <- sf::st_make_valid(fl$kept[intersect(c("id", "code_tfv", "essence"), names(fl$kept))])
  ha <- function(x) sum(as.numeric(sf::st_area(x))) / 1e4
  # le contour en premier : sa géométrie préparée sert à tous les polygones (bien plus rapide que l'inverse)
  touche <- seq_len(nrow(g)) %in% sf::st_intersects(contour, g)[[1]]
  dedans <- seq_len(nrow(g)) %in% sf::st_covers(contour, g)[[1]]
  bord <- touche & !dedans
  coupe <- g[dedans, ]
  if (any(bord)) coupe <- rbind(coupe, suppressWarnings(sf::st_intersection(g[bord, ], sf::st_geometry(contour))))
  coupe <- coupe[as.numeric(sf::st_area(coupe)) > 0, ]
  if (nrow(coupe) > 0L) coupe <- sf::st_cast(suppressWarnings(sf::st_collection_extract(coupe, "POLYGON")), "MULTIPOLYGON", warn = FALSE)
  list(masque = coupe,
       comptes = data.frame(polygones_bruts = nrow(bd), retires_la6 = nrow(fl$removed), hors_contour = sum(!dedans & !bord),
                            coupes_au_bord = sum(bord), gardes = nrow(coupe), ha_sans_la6 = ha(g), ha_gardes = ha(coupe),
                            ha_hors_contour = ha(g) - ha(coupe)))
}

telecharger <- function(url, dest, essais = 3L) {
  for (i in seq_len(essais)) {
    ok <- tryCatch(utils::download.file(url, dest, mode = "wb", quiet = TRUE, method = "libcurl") == 0L,
                   error = function(e) FALSE, warning = function(w) FALSE)
    if (ok) return(invisible())
    Sys.sleep(30 * i)
  }
  stop("téléchargement impossible : ", url, call. = FALSE)
}

masque_principal <- function(args) {
  for (f in c(list.files("R", pattern = "[.]R$", full.names = TRUE), "tools/c20/passe2.R")) sys.source(f, globalenv())
  o <- lire_args(args)
  Sys.setenv(SYLVIGENESE_ROOT = normalizePath("."))
  options(timeout = 900)
  contour <- sf::st_sf(geometry = sf::st_union(sf::st_make_valid(sf::st_geometry(lire_contour(o[["ser-zip"]], o$ser)))))
  zone <- normalizePath(o[["zone-dir"]], mustWork = TRUE)
  transit <- file.path(zone, "transit", "bdforet")   # sous-dossier : la passe 2 n'efface que mnh_*.tif
  sortie <- file.path(zone, "inputs", "forest_mask.gpkg")
  tmp <- file.path(zone, "inputs", "forest_mask.tmp.gpkg")
  unlink(c(tmp, transit), recursive = TRUE); dir.create(transit, recursive = TRUE)
  sources <- NULL
  for (dep in strsplit(o$departements, ",")[[1]]) {
    flux <- file.path(transit, "flux.xml")
    telecharger(sprintf("%s?zone=D0%s&limit=50", BDFORET_URL, dep), flux)
    nom <- choisir_millesime(paste(readLines(flux, warn = FALSE), collapse = "\n"), dep)
    archive <- file.path(transit, paste0(nom, ".7z"))
    telecharger(sprintf("%s/%s/%s.7z", sub("/resource/", "/download/", BDFORET_URL), nom, nom), archive)
    octets <- file.size(archive)
    if (system2("/usr/bin/python3", c("-I", "-m", "py7zr", "x", shQuote(archive), shQuote(file.path(transit, dep)))) != 0L) {
      stop("archive illisible : ", nom, call. = FALSE)
    }
    shp <- list.files(file.path(transit, dep), "^FORMATION_VEGETALE[.]shp$", recursive = TRUE, full.names = TRUE, ignore.case = TRUE)
    if (length(shp) != 1L) stop(nom, " : couche FORMATION_VEGETALE absente ou en double", call. = FALSE)
    m <- masquer_departement(read_layer_to_2154(shp), contour)
    if (nrow(m$masque) > 0L) sf::st_write(m$masque, tmp, layer = "forest_mask", append = file.exists(tmp), quiet = TRUE)
    sources <- rbind(sources, cbind(departement = dep, fichier = nom, millesime = sub(".*_", "", nom), octets = octets,
                                    consulte_le = format(Sys.Date()), m$comptes))
    unlink(c(archive, file.path(transit, dep)), recursive = TRUE)
    message(sprintf("%s : %d polygones gardés sur %d, %.0f ha", nom, m$comptes$gardes, m$comptes$polygones_bruts, m$comptes$ha_gardes))
  }
  unlink(transit, recursive = TRUE)
  unlink(sortie); file.rename(tmp, sortie)
  utils::write.csv(sources, file.path(zone, "inputs", "forest_mask_source.csv"), row.names = FALSE)
  validate_file("inputs.forest_mask", sortie, what = "entrée")
  message(sprintf("total : %d polygones, %.0f ha gardés, %.0f ha hors contour", sum(sources$gardes), sum(sources$ha_gardes), sum(sources$ha_hors_contour)))
}

if (sys.nframe() == 0L) masque_principal(commandArgs(trailingOnly = TRUE))
