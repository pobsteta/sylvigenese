#!/usr/bin/env Rscript
# Date de vol de chaque dalle LiDAR HD, lue dans l'heure GPS des points (décision de Pascal du
# 29/11/2026). Mission 101. Les en-têtes LAS ne donnent que la date du traitement, jamais celle du vol.
#
# Méthode : un échantillon aléatoire de points (fraction 0,005, graine fixe) par dalle, lu avec lidR
# (`readLAS(select = "t", filter = "-keep_random_fraction 0.005 1")`), puis
#   date = 1980-01-06 UTC + (gpstime + 1e9) secondes   (heure GPS « standard ajustée »).
# ÉCART À DIRE : l'en-tête annonce une heure GPS par semaine (Global Encoding, GPS Time Type FALSE),
# mais les valeurs (autour de 4,2e8 s) ne tiennent pas dans une semaine (604 800 s) : l'heure est
# standard ajustée. Une dalle dont les valeurs tiendraient dans une semaine est REFUSÉE (pas de date).
#
# Sortie : un CSV (tile, flight_date, flight_dates, n_points), une ligne par dalle.
#   flight_date  la date la plus RÉCENTE de la dalle (celle qui porte la hauteur la plus à jour) ;
#   flight_dates toutes les dates vues avec leur part de points, « AAAA-MM-JJ:xx.x% ; ... ».
# Relançable : les dalles déjà au CSV sont gardées (--force pour tout relire). --max-seconds N arrête
# proprement après N secondes (relancer pour finir).
#
# Usage : Rscript tools/zones/lire_dates_vol.R --lidar-dir <dossier des .copc.laz> --out <fichier.csv>
#         [--fraction 0.005] [--seed 1] [--max-seconds 500] [--force]
# Les calculs de dates sont dans R/zones_outils.R (testés sans lidR ni données).
script_dir <- dirname(sub("^--file=", "", grep("^--file=", commandArgs(FALSE), value = TRUE)[1]))
source(file.path(script_dir, "..", "..", "R", "zones_outils.R"))
args <- commandArgs(trailingOnly = TRUE); opt <- list(); i <- 1L
while (i <= length(args)) {
  k <- sub("^--", "", args[i])
  if (k == "force") { opt$force <- TRUE; i <- i + 1L } else { opt[[k]] <- args[i + 1L]; i <- i + 2L }
}
for (k in c("lidar-dir", "out")) if (is.null(opt[[k]])) stop(sprintf("--%s obligatoire", k), call. = FALSE)
frac <- if (is.null(opt$fraction)) "0.005" else opt$fraction
seed <- if (is.null(opt$seed)) "1" else opt$seed
budget <- if (is.null(opt[["max-seconds"]])) Inf else as.numeric(opt[["max-seconds"]])
files <- sort(list.files(path.expand(opt[["lidar-dir"]]), pattern = "^LHD_.*_PTS_.*[.]laz$", full.names = TRUE))
if (length(files) == 0L) stop("aucune dalle .laz", call. = FALSE)
tile_of <- function(f) sub("^(LHD_[A-Z]+_[0-9]+_[0-9]+)_.*$", "\\1", basename(f))
out <- path.expand(opt$out)
done <- if (file.exists(out) && is.null(opt$force)) utils::read.csv(out, colClasses = "character") else NULL
cat("Écart dit : en-tête = heure GPS par semaine, valeurs = heure GPS standard ajustée (> 604 800 s).\n")
t0 <- Sys.time()
rows <- if (is.null(done)) list() else split(done, seq_len(nrow(done)))
for (f in files) {
  id <- tile_of(f)
  if (!is.null(done) && id %in% done$tile) next
  if (as.numeric(difftime(Sys.time(), t0, units = "secs")) > budget) { cat("budget de temps atteint : relancer pour finir\n"); break }
  las <- suppressMessages(lidR::readLAS(f, select = "t", filter = sprintf("-keep_random_fraction %s %s", frac, seed)))
  t <- las$gpstime
  d <- tryCatch(flight_dates_from_gpstime(t), error = function(e) stop(sprintf("%s : %s", id, conditionMessage(e)), call. = FALSE))
  r <- summarise_flight_dates(d)
  cat(sprintf("%s : %s\n", id, gsub(";", " ; ", r$parts)))
  rows[[id]] <- data.frame(tile = id, flight_date = as.character(r$date), flight_dates = r$parts,
                           n_points = r$n, stringsAsFactors = FALSE)
  utils::write.csv(do.call(rbind, rows), out, row.names = FALSE)
}
n <- if (file.exists(out)) nrow(utils::read.csv(out)) else 0L
cat(sprintf("%d dalle(s) sur %d datée(s) dans %s\n", n, length(files), out))
