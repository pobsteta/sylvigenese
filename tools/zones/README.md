# tools/zones : assembler les entrées d'une zone réelle

Mission 101. `assembler_zone_nemeton.R` pose sous `data/<zone>/` (hors dépôt) les entrées de
`prepare` à partir de fichiers **déjà présents sur le disque** : un projet nemeton calculé, le cache
de sylvostation (SER, IFN brut) et les dalles LiDAR HD que nemeton a téléchargées. Rien n'est
téléchargé ; le projet nemeton, sylvostation et tarif-nemeton ne sont lus qu'en lecture seule.

## Relancer sur une autre zone nemeton

Depuis la racine du dépôt, avec R (`sf`, `terra`, `jsonlite`, `arrow`, et `lidR` pour `lire_dates_vol.R` seul) et le validateur des contrats
(Python, `contracts/requirements.txt`) :

```
Rscript tools/zones/assembler_zone_nemeton.R \
  --zone <nom> \
  --nemeton-project <dossier des projets nemeton>/<id> \
  --ser-zip <sylvostation>/data/cache/ser_l93.zip \
  --ifn-dir <sylvostation>/data/cache/ifn \
  --tarif-nemeton-dir <tarif-nemeton> \
  --flight-date AAAA-MM-JJ            # ou --flight-dates dalles.csv (colonnes tile, flight_date)
  [--species-choice choix.csv]        # colonnes ug_id, species_espar ; prioritaire
  [--nemeton-extdata <nemeton>/inst/extdata]  # groupe -> essence de la règle de nemeton (volume IFN dans la SER)
  [--generic exclude]                 # libellé générique : UG écartée et listée (inputs/nemeton_stands_ecartees.csv)
  [--inventory inventaire.csv]        # colonnes ug_id, source, et dbh_cm, height_m, density_ha, age_yr
  [--sylvostation-dir <dossier C20/>]         # étape station : gradients.tif, types.tif, types.csv, fertilite.csv
  [--typopeuplement-variables <variables.tif>] # étape h_pot : bande « h_pot » ; fiche_validation.md lue à côté
  [--buffer-m 1000] [--force-config]
  [--drop-tfv LA6]                    # codes code_tfv de la BD Forêt retirés du masque (défaut LA6)
  [--only forest_mask,ser]            # ne relance que ces étapes
```

Le projet nemeton doit avoir : `data/ugs.json`, `data/tenements.gpkg` (champ `ug_id`),
`cache/layers/bdforet.gpkg` (champ `essence`), `cache/layers/lidar_mnh/` et `lidar_mnt/` (dalles
`LHD_*_MNH_*.tif` et `LHD_*_MNT_*.tif`, en couples), `metadata.json`.

Chaque étape est validée par `contracts/validate` sitôt écrite. Une étape refusée n'arrête pas les
autres : le script les dit toutes à la fin et rend **2** si l'une l'a été. `zone.yml` et `config.yml`
ne sont écrits que s'ils n'existent pas (`--force-config` pour les réécrire).

## Étapes station et h_pot (mission 103)

- `station` pose les sorties de sylvostation aux noms de la spec §3 : `gradients.tif` -> `station_gradients.tif`,
  `types.tif` -> `station_type.tif`, `types.csv`, `fertilite.csv`. Elle vérifie d'abord que l'emprise couvre la grille de
  la zone (refus nommé sinon), puis fait valider chaque fichier. Un seul écart de format est corrigé, car mécanique et dit :
  `types.csv` de sylvostation a une colonne `azonal` (retirée si toutes les valeurs sont FALSE, sinon refus avec le
  décompte) et l'ordre `type;id` au lieu de `id;type` du contrat `inputs.station_types`. Les valeurs restent du texte tel quel.
- `h_pot` extrait la bande de nom EXACT `h_pot` de `variables.tif` (jamais `hpot`, `h_pot_sd` ni `h_dom`). Une bande sans
  aucune valeur est refusée, avec la cause écrite dans la `fiche_validation.md` de typopeuplement (celle qui est à côté de
  `variables.tif`, ou `--typopeuplement-fiche <fiche.md>`). `h_pot` n'est jamais remplacé par un autre calcul.
  Sa **couverture** de la grille est dite, non exigée : part des cellules de forêt dans l'emprise et avec une valeur, marges
  manquantes par côté en mètres ; c'est `prepare` qui signale les cellules sans plafond (spec §3, `R/prepare_grid.R`). Refus
  seulement si `h_pot` ne recouvre aucune cellule. L'étape `station` garde son contrôle d'emprise strict.
  Réserve : la spec parle d'un plafond par famille d'essences, mais `biomes` n'accepte qu'une bande (`R/biomes.R:152-160`,
  il s'arrête sinon) : la bande unique de typopeuplement est donc le cas qui tourne.

## Ce que le script ne devine pas

- **Date de vol** : lue dans l'heure GPS des points par `tools/zones/lire_dates_vol.R` (échantillon de
  0,5 % des points par dalle, lidR ; `date = 1980-01-06 + (gpstime + 1e9) s`), écrite dans
  `data/<zone>/flight_dates.csv` et reprise par l'assemblage. L'en-tête LAS annonce une heure GPS par
  semaine alors que les valeurs sont en heure standard ajustée : le script le dit et refuse une dalle dont
  les valeurs tiendraient dans une semaine. Une dalle à deux dates porte la plus récente (`flight_date`) ;
  toutes, avec leur part de points, sont dans `flight_dates`. Sans CSV ni `--flight-date(s)`, refus nommé.
  `t0` de `config.yml` = année du vol le plus récent.
- **Essence d'une UG** : `export_nemeton_stands()` (`R/export_nemeton.R`) prend le libellé BD Forêt
  qui recouvre la plus grande surface de l'UG et la table de nemeton (libellé -> code espar). Un
  libellé de groupe (« Chênes décidus ») ou générique (« Feuillus ») n'a pas d'essence unique : erreur
  nommée `export_nemeton_essence_ambigue`, qui liste les UG. Deux règles explicites, sans défaut silencieux : `--nemeton-extdata` résout les groupes comme `.bdforet_majoritaire()` de nemeton (fichiers `ifn_volume_essence_ser.csv` et `ser.csv`, lus en lecture seule ; SER de l'UG dans `data/ugf_ser.rds` du projet) ; `--generic exclude` écarte les UG à libellé générique (leurs cellules deviennent de la forêt hors polygone, spec §4.2). `--species-choice` garde la priorité.
- **Dimensions** (`dbh_cm`, `height_m`, `density_ha`, `age_yr`) : vides, sauf si `--inventory` les porte.

## Écarts connus avec la spec (à trancher par Pascal)

- Le masque forestier vient de la **BD Forêt V2** de l'IGN (cache nemeton), recoupée à l'emprise du
  LiDAR, sans les formations non boisées (`--drop-tfv`, défaut LA6 « Formation herbacée ») ; les FF0 sont
  gardées. Décision de Pascal du 29/11/2026 (note datée dans `docs/spec.md` §3) : l'exclusion de la BD Forêt du
  §4 point 2 vise l'essence, pas le masque.
- La SER est choisie par **polygones entiers** qui touchent l'emprise du LiDAR et sa zone tampon
  (`--buffer-m`, défaut 1 000 m), sans découpe : les longueurs de frontière de la règle des alluvions
  (spec §7) restent exactes.
