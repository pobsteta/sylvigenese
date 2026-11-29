# Mission 098 — solder les cartes M5b du bac à sable faisables sans données réelles ni source extérieure

## Mission

**En une phrase :** Reprendre une à une les cartes M5b du bac à sable de `pilotage/kanban.md`,
dire pour chacune si elle est déjà faite, à faire ici, ou réservée (données réelles, source à
obtenir, licence à établir, décision de Pascal), avec la raison, et faire celles qui se font ici
(délégation de Pascal du 28/11/2026).

## L'Homme

- **Agent :** `dev` — **Temps de la main :** donner.

## Ce qui est attendu

1. **État de chaque carte M5b** : référence technique `cohorts` et bascule de `config.yml` (Q4),
   `params/regeneration` du jeu fictif ; refus de `post` en `cohorts` (mission 078 l'a peut-être
   fait) ; clé `external.*` pour Niinemets (non recopié) et mise à jour de BRIEF §7.3 ; ombre des
   semis (licence de TreePars, question n° 20) ; mentions Q2 et Q3 au rapport de simulation
   (mission 095 vient d'écrire `rapport_simulation.html`) ; suites des questions n° 12 à 17 (limite
   de Gaudio au rapport de `params/regeneration`, S1 de Lososová, dimension critique de Gaudio, clé
   `external.*` pour le Data Sheet et la thèse) ; coût du noyau sur la SER pilote. Lire le journal
   (`pilotage/journal.md`, chercher la carte et ses décisions) avant de juger.
2. **Faire celles qui se font ici**, en priorité :
   - la ou les clés `external.*` (Niinemets, Data Sheet de Frontiers, thèse de Gaudio) dans le
     schéma de `config.yml`, sur le modèle de `external.tarif_nemeton_dir` : chemin local, jamais
     copié dans le dépôt, lu seulement par le module qui en a besoin, refus nommé s'il manque quand
     il est demandé ;
   - la limite de Gaudio (journal du 26/11/2026, question n° 13) dite là où les paramètres de
     régénération sont rapportés (trouver ce rapport ; s'il n'existe pas, le dire et proposer) ;
   - les mentions Q2 et Q3 : vérifier que `rapport_simulation.html` les porte, sinon les ajouter.
   - **BRIEF §7.3** : ne pas le réécrire. Proposer dans le rendu le texte exact à changer et pourquoi
     (l'orchestrateur décide et l'applique).
3. **Ne rien inventer** : aucune valeur écologique ajoutée ; ce qui manque est dit.

## Harnais

- **Peut :** `contracts/json/config.schema.json` et ses tests, `config.yml` (bloc `external`, commenté
  et vide par défaut), le module qui lit une source externe et ses tests (`python/`, `R/`),
  `python/sylvigenese/report.py` (mentions seulement), `docs/spec.md` (tableau des sources externes).
- **Ne doit pas :** changer un calcul ni une sortie de `simulate` ; toucher `simulate/`,
  `contracts/json/run.schema.json` (la mission 097 y travaille), `docs/BRIEF.md`, `docs/adr/` ;
  télécharger quoi que ce soit ; commiter ; pousser ; toucher à `pilotage/journal.md`, `.claude/`,
  `main`.

## Tests

- Tests des clés `external.*` (présente et lue, absente et non demandée, absente et demandée :
  refus nommé) ; `bash tools/ci/run_tests.sh contrats python` vert, 0 sauté.

## Dépend de / rouge attendu jusqu'à

- Rien. Aucun rouge attendu.

## Échantillon terrain

- Le tableau carte par carte, et le texte proposé pour BRIEF §7.3.
