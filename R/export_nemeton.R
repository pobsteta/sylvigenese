# Export des peuplements d'un projet nemeton au contrat inputs.nemeton_stands (spec §1 point 1 et §3).
#
# Étape du BRIEF codée ici : l'entrée « polygones nemeton » de l'état initial (BRIEF §4 ; spec §3,
# ligne nemeton_stands.gpkg ; spec §4 point 1, un polygone porte une seule essence). C'est la
# « petite fonction R fournie par `prepare` » de la spec §1 : nemeton rend un objet sf et n'a pas
# d'export, et les modules ne se parlent que par fichiers. Cette fonction ne charge donc PAS le
# paquet nemeton : elle lit les fichiers d'un dossier de projet nemeton (lecture seule) et écrit
# `nemeton_stands.gpkg`, couche `stands`, EPSG:2154, puis le fait valider (contrat
# inputs.nemeton_stands).
#
# Fichiers lus dans le dossier du projet :
#   data/ugs.json              les unités de gestion (UG), tableau de colonnes : `ug_id` en est la clé ;
#   data/tenements.gpkg        les tènements, champ `ug_id` ; la géométrie d'une UG est l'union des siens
#                              (en WGS 84 dans nemeton : reprojetée en EPSG:2154) ;
#   cache/layers/bdforet.gpkg  la BD Forêt V2 de l'IGN, champ `essence` (libellé), d'où vient l'essence.
#
# Essence de l'UG : règle de nemeton, reprise et citée (pas réinventée) :
#   - le libellé de l'UG est celui du polygone BD Forêt qui en recouvre la plus grande surface
#     (nemeton, R/utils.R, `enrich_parcels_bdforet()` : « dominant essence (largest area) ») ;
#   - ce libellé donne le(s) code(s) espar par la table de nemeton
#     `inst/extdata/bdforet_essence_espar.csv` (nemeton 2026.11.52, GPL-3 ; `resoudre_espar_bdforet()`),
#     recopiée dans NEMETON_BDFORET_ESPAR ci-dessous. Un libellé d'essence pure donne un code ;
#     un libellé de GROUPE (« Chênes décidus ») en donne plusieurs ; un libellé GÉNÉRIQUE
#     (« Feuillus », « Mixte », « NC »…) n'en donne aucun.
#   - Pour un groupe, nemeton prend l'essence au plus fort volume à l'hectare de l'IFN dans la SER
#     (table `ifn_volume_essence_ser.csv`). Cette partie n'est PAS reprise ici : l'export ne choisit
#     pas en silence. Une UG dont l'essence reste ambiguë (groupe, générique, libellé inconnu, aucune
#     BD Forêt) arrête l'export par l'erreur nommée « export_nemeton_essence_ambigue », qui liste les UG,
#     sauf dans les trois cas explicites ci-dessous (décision de Pascal du 29/11/2026, « On retient ») :
#       1. `nemeton_extdata` donné : un libellé de GROUPE prend l'essence que donne la règle de nemeton,
#          reprise PAR FICHIER, sans charger nemeton : `.bdforet_majoritaire()` de
#          nemeton/R/resoudre_espar_bdforet.R. Parmi les membres du groupe, l'essence au plus fort
#          `vol_ha_maille` de la SER de l'UG (nemeton/inst/extdata/ifn_volume_essence_ser.csv, niveau
#          « ser »), à défaut de sa GRECO (niveau « greco », GRECO de la SER par inst/extdata/ser.csv),
#          à défaut de la France (niveau « national ») ; à égalité ou sans volume, le premier membre listé.
#          Pour Couchey (SER C20) : 03 pour « Chênes décidus » (31,64 m3/ha, ligne 2995 du fichier de volumes,
#          contre 18,17 pour 02, ligne 2994) et 54 pour « Pin laricio, pin noir » (5,34 m3/ha, ligne 3067).
#          La SER de l'UG vient des fichiers du projet : data/ugf_ser.rds, sinon `.p2_ser` de
#          data/indicators.parquet. `source` vaut alors « bdforet_v2+regle_nemeton_<niveau> », le niveau étant celui qui a tranché
#          (ser, greco, france ou premier_membre).
#       2. `generic = "exclude"` : un libellé GÉNÉRIQUE (nemeton rend NA) sort de l'export, l'UG n'est pas
#          écrite ; ses cellules seront de la forêt hors polygone (spec §4 point 2). Les UG écartées sont
#          dites dans un message et dans un CSV (`excluded_csv` : ug_id, libellé, part de surface).
#       3. `species_choice` (ug_id, species_espar) garde la priorité sur les deux règles.
#
# Champs facultatifs du contrat (dbh_cm, height_m, density_ha, age_yr) : remplis seulement par un
# fichier `inventory` qui les porte déjà (colonnes ug_id, source, puis ceux qu'il a). Aucun n'est
# calculé ici (pas de relation D = f(H), rien d'écologique). Sans `inventory`, ils restent vides
# (NA) et `source` vaut « bdforet_v2 » : seule l'essence est connue, et elle vient de la BD Forêt.
#
# Aucune valeur écologique propre à sylvigenese : la table des libellés est celle de nemeton.

# Table des libellés BD Forêt V2 -> codes espar. Source : nemeton 2026.11.52,
# inst/extdata/bdforet_essence_espar.csv (colonnes libelle_bdforet ; membres). La clé est le libellé
# normalisé par `bdforet_label_key()` (sans accent, minuscules). Aucun membre : libellé générique.
NEMETON_BDFORET_ESPAR <- list(
  "chenes decidus"        = c("02", "03", "05", "07"),
  "chenes sempervirents"  = c("06", "08S"),
  "hetre"                 = "09",
  "chataignier"           = "10",
  "robinier"              = "14",
  "peuplier"              = c("19", "33B", "33G", "33N"),
  "pin maritime"          = "51",
  "pin sylvestre"         = "52",
  "pin laricio pin noir"  = c("53CO", "53CA", "54"),
  "pin d alep"            = "57A",
  "pin a crochets pin cembro" = c("58", "59"),
  "sapin epicea"          = c("61", "62"),
  "meleze"                = c("63", "74H", "74J"),
  "douglas"               = "64",
  "feuillus"              = character(0),
  "coniferes"             = character(0),
  "mixte"                 = character(0),
  "pins melanges"         = character(0),
  "autres pins"           = character(0),
  "autres coniferes"      = character(0),
  "autres feuillus"       = character(0),
  "nc"                    = character(0),
  "nr"                    = character(0)
)

#' Libellé BD Forêt normalisé comme le fait nemeton (`.bdforet_cle()`) : minuscules, sans accent,
#' toute ponctuation remplacée par une espace. Les accents sont ôtés par `chartr()` (et non par
#' iconv, qui dépend de la locale) ; les « é » sont des échappements pour que le fichier
#' reste lisible sous LC_ALL=C.
bdforet_label_key <- function(x) {
  x <- as.character(x)
  ok <- !is.na(x) & validUTF8(x)
  x[ok] <- enc2utf8(x[ok])
  Encoding(x[ok]) <- "UTF-8"
  x <- tolower(trimws(x))
  x <- chartr("àâäéèêëîïôöùûüç",
              "aaaeeeeiioouuuc", x)
  x <- gsub("[^a-z0-9]+", " ", x)
  trimws(x)
}

#' Erreur nommée de l'export : classe `export_nemeton_essence_ambigue` (ou `classe` donnée).
stop_export <- function(message, classe) {
  cond <- structure(class = c(classe, "error", "condition"),
                    list(message = message, call = NULL))
  stop(cond)
}

#' Lit data/ugs.json (tableau de colonnes) en data.frame ; `ug_id` obligatoire, sans doublon.
read_nemeton_ugs <- function(path) {
  check_input_file(path)
  ugs <- as.data.frame(jsonlite::fromJSON(path, simplifyVector = TRUE), stringsAsFactors = FALSE)
  if (!"ug_id" %in% names(ugs)) stop(sprintf("%s : champ ug_id absent", path), call. = FALSE)
  if (anyNA(ugs$ug_id) || any(!nzchar(ugs$ug_id))) {
    stop(sprintf("%s : ug_id vide ou manquant", path), call. = FALSE)
  }
  if (anyDuplicated(ugs$ug_id)) {
    stop(sprintf("%s : ug_id en double (%s)", path,
                 paste(unique(ugs$ug_id[duplicated(ugs$ug_id)]), collapse = ", ")), call. = FALSE)
  }
  ugs
}

#' Lit une couche vectorielle et la met en EPSG:2154. Un système de coordonnées absent est une
#' erreur : on ne devine pas qu'une couche est en WGS 84.
read_layer_to_2154 <- function(path, layer = NULL) {
  check_input_file(path)
  x <- if (is.null(layer)) sf::st_read(path, quiet = TRUE) else sf::st_read(path, layer = layer, quiet = TRUE)
  sans_crs <- function() stop(sprintf(
    "%s : système de coordonnées absent ou inutilisable, il n'est pas deviné", path), call. = FALSE)
  if (is.na(sf::st_crs(x))) sans_crs()
  # un GeoPackage sans système écrit un « Undefined Cartesian SRS » : non NA pour sf, mais sans code
  if (is.na(sf::st_crs(x)$epsg) || sf::st_crs(x)$epsg != 2154) {
    x <- tryCatch(suppressWarnings(sf::st_transform(sf::st_make_valid(x), 2154)), error = function(e) sans_crs())
  }
  sf::st_make_valid(x)
}

#' Lit un fichier d'un tableau (CSV, Parquet ou RDS) en data.frame ; les colonnes de texte restent
#' des chaînes (le zéro de tête de « 09 »).
read_table_any <- function(path) {
  check_input_file(path)
  ext <- tolower(tools::file_ext(path))
  if (ext == "csv") {
    utils::read.csv(path, colClasses = "character", encoding = "UTF-8", stringsAsFactors = FALSE)
  } else if (ext == "parquet") {
    read_parquet_tbl(path)
  } else if (ext == "rds") {
    as.data.frame(readRDS(path), stringsAsFactors = FALSE)
  } else {
    stop(sprintf("%s : format non pris en charge (csv, parquet ou rds attendu)", path), call. = FALSE)
  }
}

#' Table de la règle de nemeton, lue par fichiers dans le dossier `inst/extdata` de nemeton (lecture seule) :
#' ifn_volume_essence_ser.csv et ser.csv. Rien n'est copié dans le dépôt.
read_nemeton_rule <- function(extdata) {
  vf <- file.path(extdata, "ifn_volume_essence_ser.csv")
  sf_ <- file.path(extdata, "ser.csv")
  check_input_file(vf); check_input_file(sf_)
  vol <- utils::read.csv(vf, colClasses = "character", encoding = "UTF-8")
  vol$vol_ha_maille <- as.numeric(vol$vol_ha_maille)
  ser <- utils::read.csv2(sf_, colClasses = "character", encoding = "UTF-8")
  list(vol = vol, greco_de = stats::setNames(ser$greco, ser$code))
}

#' Règle de nemeton pour un libellé de groupe (`.bdforet_majoritaire()`) : le membre au plus fort
#' vol_ha_maille dans la SER, puis la GRECO, puis la France ; sinon le premier membre. Rend l'essence ET le
#' niveau qui a tranché (« ser », « greco », « france », « premier_membre »).
nemeton_majoritaire <- function(membres, ser, rule) {
  essais <- list()
  if (!is.na(ser) && nzchar(ser)) {
    essais$ser <- rule$vol[rule$vol$niveau == "ser" & rule$vol$ser == ser, ]
    g <- unname(rule$greco_de[ser])
    if (!is.na(g)) essais$greco <- rule$vol[rule$vol$niveau == "greco" & rule$vol$greco == g, ]
  }
  essais$france <- rule$vol[rule$vol$niveau == "national", ]
  for (niveau in names(essais)) {
    e <- essais[[niveau]]
    v <- e$vol_ha_maille[match(membres, e$espar)]
    if (any(v > 0, na.rm = TRUE)) return(list(espar = membres[which.max(replace(v, is.na(v), -Inf))], niveau = niveau))
  }
  list(espar = membres[[1]], niveau = "premier_membre")
}

#' SER de chaque UG, lue dans les fichiers du projet : data/ugf_ser.rds (ug_id, ser), sinon `.p2_ser`
#' de data/indicators.parquet. NA si aucune source.
read_nemeton_ug_ser <- function(project_dir, ug_id) {
  f <- file.path(project_dir, "data", "ugf_ser.rds")
  g <- file.path(project_dir, "data", "indicators.parquet")
  tab <- if (file.exists(f)) {
    x <- as.data.frame(readRDS(f), stringsAsFactors = FALSE); x[, c("ug_id", "ser")]
  } else if (file.exists(g)) {
    x <- read_parquet_tbl(g)
    if (all(c("ug_id", ".p2_ser") %in% names(x))) data.frame(ug_id = x$ug_id, ser = x$.p2_ser) else NULL
  }
  if (is.null(tab)) return(rep(NA_character_, length(ug_id)))
  as.character(tab$ser[match(ug_id, tab$ug_id)])
}

#' Libellé BD Forêt dominant de chaque UG, règle de nemeton reprise À L'IDENTIQUE : nemeton/R/utils.R,
#' `enrich_parcels_bdforet()`, lignes 1258-1264 : la BD Forêt est intersectée avec l'UG, puis
#' `which.max(df$..area..)` prend le libellé du plus GRAND FRAGMENT d'intersection (un fragment = un polygone
#' BD Forêt coupé par l'UG), sans additionner les fragments de même libellé ; à égalité, le premier fragment.
#' `share` = part de la surface de l'UG que couvre ce fragment. `ugs_sf` : une ligne par UG (colonne ug_id),
#' EPSG:2154. `bdforet` : sf, colonne `essence`. Rend un data.frame (ug_id, label, share) ; label NA si aucune BD Forêt.
dominant_bdforet_label <- function(ugs_sf, bdforet) {
  inter <- suppressWarnings(sf::st_intersection(bdforet["essence"], ugs_sf["ug_id"]))
  out <- data.frame(ug_id = ugs_sf$ug_id, label = NA_character_, share = NA_real_,
                    stringsAsFactors = FALSE)
  if (nrow(inter) == 0L) return(out)
  area <- as.numeric(sf::st_area(inter))
  ug_area <- stats::setNames(as.numeric(sf::st_area(ugs_sf)), ugs_sf$ug_id)
  for (u in unique(inter$ug_id)) {
    idx <- which(inter$ug_id == u & area > 0)
    if (length(idx) == 0L) next
    k <- idx[which.max(area[idx])]
    out$label[out$ug_id == u] <- as.character(inter$essence[k])
    out$share[out$ug_id == u] <- area[k] / ug_area[[u]]
  }
  out
}

#' Exporte les UG d'un projet nemeton en `nemeton_stands.gpkg` (couche `stands`, EPSG:2154).
#'
#' @param project_dir dossier du projet nemeton (lecture seule).
#' @param out chemin du `nemeton_stands.gpkg` à écrire (écrasé s'il existe).
#' @param bdforet chemin de la BD Forêt V2 ; par défaut `cache/layers/bdforet.gpkg` du projet.
#' @param species_choice facultatif : fichier CSV (ug_id, species_espar) ou data.frame, choix
#'   explicite d'une essence par UG (réponse de Pascal aux UG ambiguës). Un code hors de
#'   contracts/species.csv est refusé. Il prime sur la BD Forêt pour les UG qu'il nomme.
#' @param inventory facultatif : fichier CSV, Parquet ou RDS (ug_id, source, et parmi dbh_cm,
#'   height_m, density_ha, age_yr ceux qu'il porte). Valeurs reprises telles quelles, jamais calculées.
#' @param nemeton_extdata facultatif : dossier `inst/extdata` de nemeton (lecture seule). Donné, un libellé
#'   de groupe prend l'essence de la règle de nemeton (voir l'en-tête du fichier) ; absent, il est refusé.
#' @param generic `"refuse"` (défaut : erreur nommée) ou `"exclude"` : les UG à libellé générique ne sont pas
#'   écrites, et sont listées (message et `excluded_csv`).
#' @param excluded_csv chemin du CSV des UG écartées ; par défaut `nemeton_stands_ecartees.csv` à côté de `out`.
#' @param species_csv référentiel des essences (contracts/species.csv).
#' @param validate fait valider le fichier écrit par contracts/validate.
#' @return `out`, invisiblement. Erreur nommée `export_nemeton_essence_ambigue` si une essence reste ambiguë.
export_nemeton_stands <- function(project_dir, out, bdforet = NULL, species_choice = NULL,
                                  inventory = NULL, nemeton_extdata = NULL, generic = c("refuse", "exclude"),
                                  excluded_csv = file.path(dirname(out), "nemeton_stands_ecartees.csv"),
                                  validate = TRUE,
                                  species_csv = file.path(Sys.getenv("SYLVIGENESE_ROOT", unset = "."),
                                                          "contracts", "species.csv")) {
  generic <- match.arg(generic)
  if (!dir.exists(project_dir)) {
    stop(sprintf("projet nemeton introuvable : %s", project_dir), call. = FALSE)
  }
  if (is.null(bdforet)) bdforet <- file.path(project_dir, "cache", "layers", "bdforet.gpkg")
  known <- read_species_codes(species_csv)

  # -- UG et tènements : la géométrie d'une UG est l'union de ses tènements
  ugs <- read_nemeton_ugs(file.path(project_dir, "data", "ugs.json"))
  ten <- read_layer_to_2154(file.path(project_dir, "data", "tenements.gpkg"))
  if (!"ug_id" %in% names(ten)) stop("tenements.gpkg : champ ug_id absent", call. = FALSE)
  sans_tenement <- setdiff(ugs$ug_id, ten$ug_id)
  if (length(sans_tenement) > 0L) {
    stop(sprintf("UG sans tènement dans tenements.gpkg : %s", paste(sans_tenement, collapse = ", ")),
         call. = FALSE)
  }
  inconnues <- setdiff(unique(ten$ug_id), ugs$ug_id)
  if (length(inconnues) > 0L) {
    stop(sprintf("tenements.gpkg : ug_id absent(s) de ugs.json : %s", paste(inconnues, collapse = ", ")),
         call. = FALSE)
  }
  geom <- lapply(ugs$ug_id, function(u) sf::st_union(sf::st_geometry(ten[ten$ug_id == u, ])))
  geom <- sf::st_sfc(do.call(c, geom), crs = sf::st_crs(ten))
  geom <- sf::st_cast(sf::st_make_valid(geom), "MULTIPOLYGON", warn = FALSE)
  ugs_sf <- sf::st_sf(ug_id = ugs$ug_id, geometry = geom)

  # -- essence : libellé BD Forêt dominant, puis table de nemeton
  bd <- read_layer_to_2154(bdforet)
  if (!"essence" %in% names(bd)) stop("bdforet.gpkg : champ essence absent", call. = FALSE)
  dom <- dominant_bdforet_label(ugs_sf, bd)
  key <- bdforet_label_key(dom$label)
  members <- lapply(key, function(k) {
    if (is.na(k) || !k %in% names(NEMETON_BDFORET_ESPAR)) NULL else NEMETON_BDFORET_ESPAR[[k]]
  })
  n_members <- vapply(members, function(m) if (is.null(m)) NA_integer_ else length(m), integer(1))
  status <- ifelse(is.na(dom$label), "aucune BD Forêt sur l'UG",
            ifelse(is.na(n_members), "libellé absent de la table de nemeton",
            ifelse(n_members == 0L, "libellé générique, aucune essence",
            ifelse(n_members > 1L, "groupe d'essences", "ok"))))
  species <- ifelse(status == "ok", vapply(members, function(m) if (length(m) == 1L) m else NA_character_,
                                           character(1)), NA_character_)
  chosen <- rep(FALSE, nrow(ugs))
  by_rule <- rep(NA_character_, nrow(ugs))   # niveau de la règle de nemeton qui a tranché, sinon NA

  # -- règle de nemeton pour les groupes (explicite : `nemeton_extdata` donné)
  grp <- which(status == "groupe d'essences")
  if (!is.null(nemeton_extdata) && length(grp) > 0L) {
    rule <- read_nemeton_rule(nemeton_extdata)
    ug_ser <- read_nemeton_ug_ser(project_dir, ugs$ug_id)
    niveaux <- character(length(grp))
    for (j in seq_along(grp)) {
      r <- nemeton_majoritaire(members[[grp[j]]], ug_ser[grp[j]], rule)
      species[grp[j]] <- r$espar; niveaux[j] <- r$niveau; by_rule[grp[j]] <- r$niveau
    }
    if (anyNA(ug_ser[grp])) {
      message(sprintf("[export_nemeton] SER inconnue pour %d UG (ni data/ugf_ser.rds ni .p2_ser) : sans SER la règle ne peut trancher qu'au niveau France", sum(is.na(ug_ser[grp]))))
    }
    message(sprintf("[export_nemeton] règle de nemeton : %s ; niveau qui a tranché : %s",
                    paste(sprintf("%d x %s", as.integer(table(species[grp])), names(table(species[grp]))), collapse = ", "),
                    paste(sprintf("%d %s", as.integer(table(niveaux)), names(table(niveaux))), collapse = ", ")))
  }

  # -- choix explicite de Pascal (réponse aux UG ambiguës)
  if (!is.null(species_choice)) {
    ch <- if (is.data.frame(species_choice)) species_choice else read_table_any(species_choice)
    if (!all(c("ug_id", "species_espar") %in% names(ch))) {
      stop("species_choice : colonnes ug_id et species_espar attendues", call. = FALSE)
    }
    ch$species_espar <- as.character(ch$species_espar)
    if (anyDuplicated(ch$ug_id)) stop("species_choice : ug_id en double", call. = FALSE)
    if (length(setdiff(ch$ug_id, ugs$ug_id)) > 0L) {
      stop(sprintf("species_choice : ug_id inconnu(s) : %s",
                   paste(setdiff(ch$ug_id, ugs$ug_id), collapse = ", ")), call. = FALSE)
    }
    hors <- setdiff(ch$species_espar, known)
    if (length(hors) > 0L) {
      stop(sprintf("species_choice : essence(s) hors de contracts/species.csv : %s",
                   paste(hors, collapse = ", ")), call. = FALSE)
    }
    i <- match(ch$ug_id, ugs$ug_id)
    species[i] <- ch$species_espar
    chosen[i] <- TRUE
  }

  # -- libellés génériques : écartés seulement si l'option le demande, et dits
  excluded <- rep(FALSE, nrow(ugs))
  if (identical(generic, "exclude")) {
    excluded <- is.na(species) & status == "libellé générique, aucune essence"
    if (any(excluded)) {
      ec <- data.frame(ug_id = ugs$ug_id[excluded], libelle_bdforet = dom$label[excluded],
                       part_surface = round(dom$share[excluded], 4), stringsAsFactors = FALSE)
      dir.create(dirname(excluded_csv), recursive = TRUE, showWarnings = FALSE)
      utils::write.csv(ec, excluded_csv, row.names = FALSE, fileEncoding = "UTF-8")
      message(sprintf("[export_nemeton] %d UG écartée(s) (libellé générique, aucune essence ; leurs cellules seront de la forêt hors polygone, spec §4.2) : %s ; liste dans %s",
                      sum(excluded), paste(sprintf("%s x %d", names(table(ec$libelle_bdforet)), as.integer(table(ec$libelle_bdforet))), collapse = ", "),
                      excluded_csv))
    } else if (file.exists(excluded_csv)) file.remove(excluded_csv)
  }

  # -- refus nommé : aucune essence choisie en silence
  bad <- is.na(species) & !excluded
  if (any(bad)) {
    lines <- vapply(which(bad), function(k) {
      cand <- if (!is.null(members[[k]]) && length(members[[k]]) > 0L)
        sprintf(" ; essences possibles : %s", paste(members[[k]], collapse = ", ")) else ""
      sprintf("  %s (%s) : libellé BD Forêt « %s » sur %s de l'UG, %s%s", ugs$ug_id[k],
              if ("label" %in% names(ugs)) ugs$label[k] else "-",
              if (is.na(dom$label[k])) "aucun" else dom$label[k],
              if (is.na(dom$share[k])) "0 %" else sprintf("%.0f %%", 100 * dom$share[k]),
              status[k], cand)
    }, character(1))
    par_cas <- table(paste0("« ", ifelse(is.na(dom$label[bad]), "aucun", dom$label[bad]), " » (", status[bad], ")"))
    resume <- paste(sprintf("%d x %s", as.integer(par_cas), names(par_cas)), collapse = " ; ")
    stop_export(sprintf(
      "essence ambiguë pour %d UG sur %d (%s) : l'export ne choisit pas (spec §4 point 1, une essence par polygone). Donner species_choice (ug_id, species_espar) :\n%s",
      sum(bad), nrow(ugs), resume, paste(lines, collapse = "\n")), "export_nemeton_essence_ambigue")
  }
  mauvais <- setdiff(unique(species[!excluded]), known)
  if (length(mauvais) > 0L) {
    stop(sprintf("essence(s) hors de contracts/species.csv : %s", paste(mauvais, collapse = ", ")),
         call. = FALSE)
  }

  # -- champs facultatifs : seulement ceux d'un fichier qui les porte déjà
  stands <- data.frame(stand_id = ugs$ug_id, species_espar = species,
                       dbh_cm = NA_real_, height_m = NA_real_, density_ha = NA_real_,
                       age_yr = NA_integer_,
                       source = ifelse(chosen, "bdforet_v2+choix", ifelse(!is.na(by_rule), paste0("bdforet_v2+regle_nemeton_", by_rule), "bdforet_v2")),
                       stand_id_source = ugs$ug_id, stringsAsFactors = FALSE)
  stands <- stands[!excluded, , drop = FALSE]
  ugs_sf <- ugs_sf[!excluded, ]
  if (!is.null(inventory)) {
    inv <- read_table_any(inventory)
    if (!all(c("ug_id", "source") %in% names(inv))) {
      stop("inventory : colonnes ug_id et source attendues (d'où vient chaque valeur)", call. = FALSE)
    }
    if (anyDuplicated(inv$ug_id)) stop("inventory : ug_id en double", call. = FALSE)
    if (length(setdiff(inv$ug_id, ugs$ug_id)) > 0L) {
      stop(sprintf("inventory : ug_id inconnu(s) : %s", paste(setdiff(inv$ug_id, ugs$ug_id), collapse = ", ")),
           call. = FALSE)
    }
    i <- match(inv$ug_id, stands$stand_id)
    for (f in intersect(c("dbh_cm", "height_m", "density_ha", "age_yr"), names(inv))) {
      v <- suppressWarnings(as.numeric(inv[[f]]))
      if (any(is.na(v) & !is.na(inv[[f]]) & nzchar(as.character(inv[[f]])))) {
        stop(sprintf("inventory : valeur non numérique dans %s", f), call. = FALSE)
      }
      stands[[f]][i] <- if (f == "age_yr") as.integer(round(v)) else v
    }
    stands$source[i] <- as.character(inv$source)
    # la 1re ligne de rapport dit ce qui est repris
    message(sprintf("[export_nemeton] inventory : champs repris : %s",
                    paste(intersect(c("dbh_cm", "height_m", "density_ha", "age_yr"), names(inv)), collapse = ", ")))
  }

  res <- sf::st_sf(stands, geometry = sf::st_geometry(ugs_sf))
  dir.create(dirname(out), recursive = TRUE, showWarnings = FALSE)
  if (file.exists(out)) file.remove(out)
  sf::st_write(res, out, layer = "stands", quiet = TRUE)
  message(sprintf("[export_nemeton] %d UG écrites dans %s ; champs vides : %s", nrow(res), out,
                  paste(c("dbh_cm", "height_m", "density_ha", "age_yr")[
                    vapply(c("dbh_cm", "height_m", "density_ha", "age_yr"),
                           function(f) all(is.na(stands[[f]])), logical(1))], collapse = ", ")))
  if (validate) validate_file("inputs.nemeton_stands", out, what = "export")
  invisible(out)
}
