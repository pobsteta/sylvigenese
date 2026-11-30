# Mission 105 — types de végétation réels tirés de l'IFN : état des lieux avant tout calcul

## Mission

**En une phrase :** Établir, sur l'export réel de l'IFN et sur les sorties de sylvostation, ce que
chaque fichier fournit pour construire les types de végétation de `biomes`. Pour chaque type :
- les strates arborée, arbustive et herbacée ;
- le sol ;
- le nom par le code d'habitat de l'IFN, puis par un code EUNIS.

On ne calcule encore aucun type. On écrit un plan chiffré.

**Pourquoi :** sur Couchey, les 33 128 cellules de forêt n'ont aucun type de végétation. Le
catalogue `biomes/*.yml` ne porte que les 16 types inventés du jeu fictif.

Pascal a retenu le 30/11/2026 une approche **nationale** : « je la retiens, mais est-il possible
de la rattacher à un code EUNIS en plus ? ». Elle tient en trois règles :
- **valeurs :** les placettes IFN de la GRECO ;
- **clé de station :** celle de sylvostation, par les seuils de la GRECO (`greco_thresholds`) ;
- **nom :** le code d'habitat `HAB` de l'IFN, rattaché en plus à un code EUNIS.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu (lecture seule, aucun calcul de type)

1. **Ce que fournit l'export IFN.** L'export (`export_dataifn_2005_2025.zip`, cache de
   sylvostation) contient `ARBRE`, `COUVERT`, `FLORE`, `BOIS_MORT`, `HABITAT`, `ECOLOGIE` et
   `metadonnees.csv`. Pour chaque champ utile, établir :
   - le sens, cité de `metadonnees.csv` (n° de ligne) ;
   - les campagnes où il est relevé ;
   - le nombre de placettes de C20 et de la GRECO de C20 où il est renseigné.

   Les champs visés :
   - strate arborée : composition par essence (poids `W` ou poids du cercle) et tiges/ha ;
   - couvert par strate : `COUVERT`, `STRATE`, `TCA`, `TCL` ;
   - abondance de la flore : `ABOND`, échelle et sens. Comment séparer arbustes et herbacées : y
     a-t-il une strate dans `FLORE` ? Sinon, quelle source pour le port de chaque espèce ?
   - bois mort : `BOIS_MORT`, `DBM`, `DECOMP`. Le volume par hectare est-il calculable sans rien
     deviner ?
   - stade du peuplement : avec quels champs, de façon compatible avec le stade que `biomes`
     calcule par la hauteur et le plafond ?
   - type de peuplement : compatible avec la `stand_map` de typopeuplement ?
2. **La clé de station par placette.** Sylvostation écrit-il, pour chaque placette IFN, sa classe
   de station (`T?-H?-B?`) ou ses gradients ?
   - Chercher dans ses sorties de C20, qui ont été recopiées dans le scratchpad (voir
     `pilotage/journal.md`, 30/11/2026), et dans son code (`~/dev/sylvostation/R/`, lecture
     seule).
   - Si cette sortie n'existe pas : dire ce qu'il faudrait lui ajouter. Ne pas toucher à son dépôt.
   - Rappel : jamais de croisement d'une placette floutée avec un raster fin. La classe d'une
     placette vient de ses propres relevés, comme dans sylvostation.
3. **Les effectifs.** Pour C20 et pour sa GRECO, compter les placettes par combinaison classe de
   station × type de peuplement × stade, dans la mesure où les points 1 et 2 permettent de les
   former. Proposer un seuil minimal de placettes, sans le fixer ; c'est une question pour Pascal.
4. **Les codes d'habitat.**
   - Structure de `HAB` : code CORINE Biotopes et suffixe de l'IFN, par exemple `41.13J`.
   - Libellés : `metadonnees.csv`, l. 4995 et suivantes.
   - Effectifs dans C20.
   - `HAB` existe depuis la campagne de 2011 : combien de placettes en ont un ?
   - Le suffixe de lettre de l'IFN correspond-il à un code CORINE parent publié ? Le dire, sans le
     supposer.
5. **(Abandonné le 30/11/2026, Pascal : « on conserve que le code CORINE ».)** Le rattachement à EUNIS.
   - Source : HabRef de l'INPN (MNHN), tables de correspondance CORINE Biotopes ↔ EUNIS
     (https://inpn.mnhn.fr/telechargement/referentiels/habitats/correspondances).
   - Rapport de Louvel-Glaser et Gaudillat (2015) : 671 des 1 488 habitats CORINE de France
     seulement ont une correspondance EUNIS.
   - **Ne rien télécharger** : la licence et le téléchargement sont pour Pascal. Dire ce qu'il
     faudrait, sous quelle forme et sous quelle licence, à vérifier.
   - Dire comment traiter une correspondance multiple ou absente : signalée, jamais choisie au
     hasard.
6. **Le contrat proposé.** Proposer les champs à ajouter aux fichiers de `biomes/*.yml` : code
   `HAB`, code EUNIS, effectif de placettes, sources. Montrer leur place dans le contrat actuel
   (`contracts/`), sans encore le modifier.

## Livrable

`docs/referentiels/types-vegetation-ifn.md` : le plan chiffré, avec une section par point, une
date et les sources citées. On n'efface rien.

## Harnais

- **Peut :**
  - lire l'export IFN, `~/dev/sylvostation` (lecture seule), `data/couchey/` et le scratchpad ;
  - écrire `docs/referentiels/types-vegetation-ifn.md` et des scripts de comptage dans le
    scratchpad.
- **Ne doit pas :**
  - télécharger ;
  - modifier sylvostation ;
  - modifier `contracts/` ou `biomes/` ;
  - inventer une valeur ou une correspondance ;
  - toucher à `pilotage/`, `config.yml` racine, `.claude/` ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi.

## Dépend de / rouge attendu jusqu'à

- Les types réels (mission suivante) attendent ce plan, puis les réponses de Pascal : seuil de
  placettes, téléchargement de HabRef.
