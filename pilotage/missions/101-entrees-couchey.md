# Mission 101 — entrées réelles de Couchey : export des peuplements nemeton et assemblage local

## Mission

**En une phrase :** Écrire la fonction R qui exporte les polygones d'un projet nemeton au contrat
`inputs.nemeton_stands`, la fonction que la spec §1 et §3 attribue à `prepare` et qui n'a jamais été
écrite. Puis assembler, **à partir des seuls fichiers déjà présents sur le disque de Pascal**, le
dossier `data/couchey/inputs/` du premier test grandeur nature (décision de Pascal du 29/11/2026).

**Pourquoi :** le projet nemeton « Forêt communale de Couchey (ONF) »
(dossier de projet nemeton sur la machine de Pascal, hors dépôt ; SER C20, 63 UG) est calculé. Le
cache de sylvostation porte l'IFN brut et la couche des SER. Pascal fait tourner lui-même
sylvostation et typopeuplement sur Couchey : `station_gradients.tif`, `station_type.tif`,
`types.csv`, `fertilite.csv` et `h_pot.tif` arriveront plus tard. Ils sont hors de cette mission.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Export des peuplements** (`R/`, par exemple `R/export_nemeton.R`). Une fonction
   `export_nemeton_stands()` lit un dossier de projet nemeton **par fichiers** : `data/ugs.json`,
   `data/tenements.gpkg`, `data/indicators.parquet`, `cache/layers/bdforet.gpkg`, et ce que le
   dev trouve d'utile. Elle ne charge pas le paquet nemeton (les modules ne se parlent que par
   fichiers). Elle écrit `nemeton_stands.gpkg`, couche `stands`, en EPSG:2154, conforme à
   `contracts/tables/inputs/nemeton_stands.schema.json`, puis appelle le validateur.
   - `stand_id` vient de l'UG (`ug_id`). La géométrie est l'union de ses tènements.
     `stand_id_source` porte l'identifiant nemeton.
   - `species_espar` : une essence par polygone (spec §3, §4). Le dev lit d'où nemeton la tire
     (`<dépôts>/nemeton/R/resoudre_espar_bdforet.R`, `inst/extdata/bdforet_essence_espar.csv`). Il
     reprend cette correspondance, **citée**, et ne la réinvente pas. Si l'essence d'une UG reste
     ambiguë (BD Forêt « mélange », plusieurs espar), la fonction s'arrête par une **erreur
     nommée** qui liste les UG concernées. Elle ne choisit pas en silence. Le dev dit dans son
     compte rendu combien d'UG de Couchey sont dans ce cas et ce que la règle de nemeton donnerait.
     C'est l'orchestrateur qui posera la question à Pascal.
   - `dbh_cm`, `height_m`, `density_ha`, `age_yr` sont facultatifs au contrat. Chacun est rempli
     seulement s'il existe **déjà dans les fichiers du projet** (par exemple
     l'inventaire synthétique de nemeton, `R/synthetic_inventory.R`, s'il est écrit quelque part
     sur le disque), avec `source` (`inventaire`, `synthetic_ml`, …) qui dit d'où il vient. Sinon,
     le champ reste vide et le compte rendu le dit. **Ne rien recalculer qui soit écologique, ne rien
     inventer.** En particulier, ne pas refaire la relation D = f(H) de nemeton dans sylvigenese.
   - Tests `testthat` sur un petit projet nemeton **synthétique** sous `R/tests/` : cas nominal,
     essence ambiguë (refus nommé), champ absent (laissé vide), CRS WGS 84 en entrée (reprojeté).
2. **Assemblage local de `data/couchey/`** (`data/` est hors dépôt : rien de Couchey ne doit
   entrer dans git). Un script relançable (par exemple `tools/zones/assembler_couchey.sh` ou `.R`,
   versionné, avec les chemins en arguments et non en dur) qui :
   - recopie ou mosaïque le MNH 50 cm (`cache/layers/lidar_mnh/*.tif`) en `inputs/chm.tif`, et le
     MNT (`cache/layers/lidar_mnt/*.tif` ou `lidar_mnt_mosaic.tif`) en `inputs/dtm.tif`, aux
     profils de `contracts/` (`inputs.chm`, `inputs.dtm`) ;
   - écrit `inputs/forest_mask.gpkg` depuis `cache/layers/bdforet.gpkg`, en le disant (BD Forêt
     V2 de l'IGN ; la spec dit « définition de la forêt par l'IFN » : l'écart va au compte rendu) ;
   - écrit `inputs/ser.gpkg` depuis `<dépôts>/sylvostation/data/cache/ser_l93.zip`, sous la forme
     brute (spec §3 : `ser_code` publié, alluvions L1 à L5 comprises), découpé sur l'emprise et sa
     zone tampon ;
   - recopie l'IFN brut (`<dépôts>/sylvostation/data/cache/ifn/PLACETTE.csv`, `ARBRE.csv`,
     `FLORE.csv`) en `inputs/ifn/`, sans le modifier ;
   - écrit `inputs/lidar_tiles.gpkg`, une entité par dalle. **La date de vol n'est pas sur le
     disque** : les en-têtes LAS portent la date du traitement (septembre 2026). Le script ne la
     devine pas. Si le contrat l'exige, la dalle sort avec un refus nommé ou un champ vide, selon
     ce que permet le contrat, et le compte rendu le dit (question en attente auprès de Pascal) ;
   - lance `export_nemeton_stands()` pour écrire `inputs/nemeton_stands.gpkg` ;
   - écrit `data/couchey/zone.yml` (`fictive: false`, la source citée) et un
     `data/couchey/config.yml` (`zone: couchey`, `external.tarif_nemeton_dir: <dépôts>/tarif-nemeton`,
     `t0` laissé à fixer avec un commentaire, faute de date de vol).
3. **Contrôle** : `python3 contracts/validate` sur chaque fichier produit. Ensuite, `make prepare`
   avec `CONFIG=data/couchey/config.yml`. **Rouge attendu** : arrêt nommé (code 2) sur
   `h_pot.tif` et les entrées de sylvostation absentes. Le compte rendu cite ce message. Aucune
   autre erreur ne doit apparaître avant celle-là. Si une autre apparaît, la corriger ou la dire.
4. **Doc** : une ligne dans `docs/spec.md` §1, point 1, qui nomme la fonction d'export, et un
   court `tools/zones/README.md` (comment relancer l'assemblage sur une autre zone nemeton).

## Harnais

- **Peut :** `R/` (nouveau fichier d'export et ses tests), `tools/zones/` (nouveau),
  `docs/spec.md` (la ligne du point 4), `contracts/` **seulement** si un contrat contredit la
  spec (le dire). Écrire sous `data/couchey/` (hors dépôt).
- **Ne doit pas :**
  - télécharger quoi que ce soit, contacter un service extérieur ou installer un paquet sans
    passer par l'orchestrateur ;
  - écrire dans le projet nemeton, ni dans `<dépôts>/sylvostation`, `<dépôts>/nemeton` ou
    `<dépôts>/tarif-nemeton` (lecture seule) ;
  - mettre une donnée de Couchey dans git (vérifier `git status` : seul `data/` est ignoré) ;
  - inventer une valeur écologique ;
  - toucher à `config.yml` racine, à `pilotage/`, à `.claude/` ;
  - commiter, pousser ;
  - ajouter au suivi `docs/referentiels/Data Sheet 1.pdf`, `docs/referentiels/noemie.gaudio_2149.pdf`
    ou `python/sylvigenese.egg-info/`.
- **Câblé :** les tests au premier plan (jamais en arrière-plan).

## Tests

- `Rscript R/tests/testthat.R` vert, avec les nouveaux tests.
- `python3 contracts/validate` vert sur les fichiers de `data/couchey/inputs/` produits.
- `make prepare CONFIG=data/couchey/config.yml` : seul le rouge attendu ci-dessous.
- `git status` : aucun fichier de `data/` ni du projet nemeton suivi.

## Dépend de / rouge attendu jusqu'à

- Rouge attendu : `prepare` s'arrête (code 2) tant que `h_pot.tif` (typopeuplement) et les
  sorties de sylvostation sur Couchey ne sont pas posées par Pascal.

## Échantillon terrain

- Pascal ouvre `data/couchey/inputs/nemeton_stands.gpkg` dans QGIS. Il y voit ses 63 UG (ou le
  nombre retenu, dit), chacune avec son essence, et les champs vides dits.
