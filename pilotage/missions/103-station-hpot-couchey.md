# Mission 103 — poser les sorties de sylvostation et de typopeuplement dans une zone nemeton

## Mission

**En une phrase :** Ajouter à `tools/zones/assembler_zone_nemeton.R` deux étapes, `station` et
`h_pot`. Elles posent dans `data/<zone>/inputs/`, aux noms et aux contrats de la spec §3, les
sorties de sylvostation et de typopeuplement que Pascal a calculées sur Couchey le 30/11/2026.

**Pourquoi :** Pascal a déposé deux archives dans `~/Téléchargements` :
- `couchey-sylvostation-C20-2026-11-30.zip` (dossier `C20/` : `gradients.tif`, `types.tif`,
  `types.csv`, `fertilite.csv`, …) ;
- `couchey-typopeuplement-2026-11-30.zip` (`livrables/variables.tif`, 7 bandes dont `h_pot`).

**La bande `h_pot` est vide sur ses 58 968 pixels.** La fiche de validation de typopeuplement le
dit : « milieu non fourni ». Pascal doit relancer typopeuplement avec le milieu.

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Étape `station`** (`--sylvostation-dir <dossier>`) :
   - recopier `gradients.tif` en `inputs/station_gradients.tif`, `types.tif` en
     `inputs/station_type.tif`, `types.csv` en `inputs/types.csv` et `fertilite.csv` en
     `inputs/fertilite.csv` ;
   - valider chaque fichier par `contracts/validate` (contrats `inputs.station_gradients`,
     `inputs.station_type`, `inputs.station_types`, `inputs.fertilite`) ;
   - un écart de format (nom de bande, nodata, séparateur, colonnes) est corrigé seulement s'il
     est mécanique et dit. Sinon : refus nommé, avec le décompte de l'écart ;
   - vérifier que l'emprise couvre la grille de la zone. Sinon : refus nommé.
2. **Étape `h_pot`** (`--typopeuplement-variables <variables.tif>`) :
   - extraire la bande nommée `h_pot` en `inputs/h_pot.tif`, au contrat `inputs.h_pot` ;
   - **refus nommé si la bande n'a aucune valeur**, en citant la cause écrite par typopeuplement
     quand elle existe (fiche de validation à côté) ;
   - ne jamais remplacer `h_pot` par `h_dom` ou par un autre calcul.
3. **Fonctions testées** dans `R/zones_outils.R` et `R/tests/testthat/test-zones-outils.R` :
   - choix de la bande `h_pot` par son nom ;
   - refus sur une bande vide ;
   - correspondance des noms de sylvostation.
4. **Sur Couchey** :
   - lancer l'étape `station` avec le dossier `C20/` décompressé (dans le scratchpad, jamais dans
     le dépôt) ;
   - lancer l'étape `h_pot` sur le `variables.tif` actuel : le refus nommé est attendu ;
   - relancer `make prepare CONFIG=data/couchey/config.yml` ; le rouge attendu est
     `h_pot.tif` absent. Citer le message.
5. Mettre à jour `tools/zones/README.md`.

## Harnais

- **Peut :**
  - `tools/zones/` ;
  - `R/zones_outils.R` et ses tests ;
  - écrire sous `data/couchey/` et dans le scratchpad.
- **Ne doit pas :**
  - modifier les archives de `~/Téléchargements` ;
  - modifier les contrats sans le dire (si un contrat contredit la spec : le signaler) ;
  - inventer `h_pot` ;
  - télécharger ;
  - toucher à `pilotage/`, `config.yml` racine, `.claude/` ;
  - commiter, pousser ;
  - mettre un chemin personnel dans un fichier suivi.
- **Câblé :** tests au premier plan.

## Dépend de / rouge attendu jusqu'à

- Rouge attendu : `prepare` arrêté sur `h_pot.tif`, jusqu'à un nouveau passage de typopeuplement
  avec le milieu (Pascal).
