# Brief de sylvigenese vers nemetonplateforme : mission dans sylvostation, classe de station par placette IFN

- **De :** dépôt `pobsteta/sylvigenese` (orchestrateur) · **Vers :** `nemetonplateforme`, pour une mission à conduire dans
  `pobsteta/sylvostation` · **Date :** 2026-11-30
- **Décision à l'origine :** Pascal, 30/11/2026 : « fait une mission sur une branche de sylvostation à passer à
  nemetonplateforme dans les briefs ».
- **Copie de référence :** `pilotage/briefs/2026-11-30-sylvostation-placettes-types.md` dans sylvigenese. Le brief qui
  transite est une notification de travail.
- **Ce que ce brief ne tranche pas :**
  - la forme exacte des colonnes, à fixer dans sylvostation selon ses conventions ;
  - la méthode de sylvostation, qui reste chez lui.

## 1. Pourquoi

sylvigenese construit les types de végétation réels (strates, composition, densité) à partir des placettes IFN de la
GRECO, rangées par la clé de station de sylvostation. Pascal a retenu cette approche nationale le 30/11/2026 ; le plan
chiffré est dans sylvigenese, `docs/referentiels/types-vegetation-ifn.md` (§ 2 et § 3).

**Ce qui bloque :** sylvostation calcule en mémoire la classe de station de chaque placette, mais ne l'écrit pas.
- `_targets.R:852` calcule `plot_types_final` (`id_placette`, `type`, fusions rejouées).
- La liste `outputs` (`_targets.R:974-984`) ne le contient pas.
- Relevé au commit `a002535`, confirmé par le relecteur de sylvigenese.

Sans cette classe, on ne peut pas compter les placettes par combinaison station × peuplement × stade, ni calculer un seul
type. Le besoin vaut pour toute SER, pas seulement pour C20 (Couchey).

## 2. Ce qui est demandé dans sylvostation (sur une branche, PR à valider par Pascal)

1. **Nouvelle sortie `placettes_types.csv`, pour toute la GRECO** (pas seulement la SER), une ligne par placette retenue.
   Colonnes proposées :
   - identification : `id_placette` (`CAMPAGNE_IDP`, comme `R/placettes.R:92`), `campagne`, `idp`, `ser`, `greco` ;
   - gradients : `trophic`, `hydric`, `bioclim`, les valeurs de `greco_plot_values()` ;
   - classes : la classe de chaque gradient (`T?`, `H?`, `B?`), selon les seuils de `greco_thresholds()` ;
   - types : `type_avant_fusion` et `type`, le type final après `apply_merges()`, tel que dans `plot_types_final` ;
   - `retenu` : la règle de sylvostation (relevé en saison, sans incident, `R/placettes.R:141-182`) ;
   - `source_trophic` : prédiction hors sac, ou autre voie à nommer (voir le point 3) ;
   - `sylvostation_version`.

   Contrainte : la classe d'une placette vient de ses propres relevés (flore, climat de maille de 700 m, lithologie en
   disque de 700 m), jamais d'un raster fin. C'est la garde `assert_no_fine_extract_on_ifn()`, inchangée.
2. **`seuils_types.csv` dans l'archive livrée.** Le code l'écrit déjà (`seuils_types`, liste `outputs`), mais les
   archives de C20 du 30/11/2026, v1 et v2, n'en contiennent pas. Vérifier s'il manque à la sortie ou seulement à la
   copie.
3. **Un écart à expliquer, sans le corriger d'office.**
   - `types.csv` de C20 (v1) totalise 8 429 placettes (somme de `n_placettes`).
   - La prédiction trophique hors sac ne couvre que 7 866 placettes (`effectifs_calibration.csv`, apprentissage
     trophique).
   - Comment les 563 autres reçoivent-elles un type ? Le dire dans `placettes_types.csv` (`source_trophic`) et dans le
     rapport.
4. **Une question pour Pascal, ou pour le mainteneur de sylvostation :** la carte de C20 v2 (commune de Couchey et tampon de
   1 km) laisse sans station **8 083 cellules de 25 m sur les 33 128 de forêt** de la grille de sylvigenese.
   - La forêt est celle de la BD Forêt V2, donc des cellules réellement forestières.
   - Toutes ces cellules sont en C20, dans l'emprise du raster, réparties sur toute la zone : FF1-00-00 2 890, FF1G01-01
     1 203, FF1-09-09 1 159, FO1 590, FF32 430…
   - Est-ce le masque de forêt de sylvostation, ou des entrées manquantes de ses modèles ? Le dire dans le rapport ;
     signaler, ne pas combler.
   - **Correction du 01/12/2026 (orchestrateur de sylvigenese).** Sur ces 8 083 cellules, 4 578 sont **hors** du tampon de
     1 km : la grille de sylvigenese est le rectangle des dalles LiDAR du projet nemeton, plus large que commune + 1 km. Leur
     absence est attendue, ce n'est pas un trou. Seules **3 505 cellules de forêt, dans le tampon**, sont sans station :
     c'est sur elles que porte la question.

## 3. Retour attendu

- **Une PR dans sylvostation**, selon son `CLAUDE.md` : branche, tests, relecture, porte de Pascal.
- **Puis une archive de C20 refaite, déposée pour Pascal :** `placettes_types.csv` (GRECO C), `seuils_types.csv` et les
  sorties habituelles, sur l'emprise commune de Couchey + tampon de 1 km.
- **Réponse par brief** dans `~/dev/briefs/vers-sylvigenese/` (boîte à créer s'il le faut) : la PR, la forme finale des
  colonnes, les réponses aux points 3 et 4.
- **Déplacer ce brief dans `~/dev/briefs/traites/`** une fois traité.

## 4. Ce que sylvigenese fera ensuite (pour information)

- Lire `placettes_types.csv` par fichier, sans importer de code de sylvostation (BRIEF de sylvigenese § 4 : les modules
  ne se parlent que par fichiers).
- Compter les placettes par combinaison et poser à Pascal, une par une, les 6 questions du plan : seuil de placettes,
  type de peuplement, poids des arbres, port de la flore, bois mort, filtre de saison.
