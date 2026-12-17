# Mission 111 — deuxième zone réelle : forêt communale de Marsannay-la-Côte

## Mission

**En une phrase :** assembler `data/marsannay/` avec l'outil de Couchey (`tools/zones/assembler_zone_nemeton.R`),
à partir des seuls fichiers déjà présents sur le PC de Pascal, puis dérouler la chaîne jusqu'à la vue massif.

**Parole de Pascal du 06/12/2026 :** « Fais ce qu'il y a à faire. Il y a aussi le projet Marsannay-la-Côte si tu veux. »

**Pourquoi :**
- Couchey est arrêté à `simulate`, faute de `h_pot` et de station sur toute l'emprise (journal du 30/11/2026).
- Une deuxième zone réelle et voisine éprouve l'assemblage sur un autre projet nemeton.
- Elle sert aussi de terrain d'essai réel à la vue massif de 109 et 110, avec les arbres du générateur à la place des génériques.

## Ce qu'on sait (sans l'avoir vérifié sur le disque)

D'après `pobsteta/sommier`, `specs/brief_demo-1_marsannay.md` (27/10/2026) :

- **La forêt :** forêt communale de Marsannay-la-Côte, code ONF `F21866Z`. Elle n'est pas domaniale et couvre 519,8 ha.
  Elle compte 50 parcelles ONF. La commune a pour code INSEE 21390 (Côte-d'Or).
- **Le projet nemeton :** `20261015_194200_yzoh`, dont viennent 113 unités de gestion foncière.
- **Les dossiers de travail :** ils sont sous `~/dev/aigora/aigora-nemeton/.tmp/marsannay/` et `.tmp/marsannay-21390/`.
  Ce sont des dossiers temporaires : l'assemblage lit le projet nemeton lui-même, pas ces dossiers.

## Ce qui est attendu (sur le PC de Pascal, à la séance suivante)

1. Vérifier que le projet nemeton a bien ce que demande `tools/zones/README.md` :
   - `data/ugs.json` et `data/tenements.gpkg` ;
   - `cache/layers/bdforet.gpkg` ;
   - les dalles `lidar_mnh/` et `lidar_mnt/` ;
   - `metadata.json`.

   S'il manque quelque chose, le dire sans rien recalculer.
2. Lire les dates de vol (`tools/zones/lire_dates_vol.R`), puis lancer l'assemblage avec `--zone marsannay`. Les UG à
   essence ambiguë sont listées, et c'est Pascal qui tranche, comme à Couchey (`--species-choice`).
3. Lancer sylvostation et typopeuplement (Pascal), puis les étapes `station` et `h_pot`.
4. Lancer la chaîne : `prepare`, `trees`, `dynamics`, `simulate`, `post`, `assets`.
5. Ouvrir la vue massif aux trois préréglages et relever les images par seconde sur la Quadro (M6b).

## Ce qui ne bouge pas

- Rien de Marsannay n'entre dans git (`data/` est hors dépôt).
- Aucune valeur écologique n'est inventée.
- Les coordonnées IFN restent floutées, avec la garde de `sylvostation`.

## Moyens

- Le PC de Pascal : session reliée à son dossier, ou commandes données une par une.
- Aucun agent tant que les données ne sont pas joignables.
