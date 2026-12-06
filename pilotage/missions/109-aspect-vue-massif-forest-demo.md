# Mission 109 — l'aspect de la vue massif, repris de godot-forest-demo

## Mission

**En une phrase :** donner à `viewer-massif` la qualité d'image de godot-forest-demo en **copiant son code**. Cela couvre
l'ambiance (lumière, ombres, ciel, brouillard, couleurs), le vent dans les arbres, l'herbe animée et les imposteurs
au loin, avec des préréglages de qualité dans `config.yml`.

**Décision de Pascal du 06/12/2026 :** « Tu peux copier le code de la démo ». Elle remplace celle du 26/11/2026, qui ne
gardait que le shader d'herbe MIT. Avant, Pascal avait demandé quelles modifications donneraient la même qualité d'image que
la démo. L'orchestrateur avait répondu dans cet ordre : lumière et ambiance, matériaux, vent, sol, herbe, lointain.

**Pourquoi :** aujourd'hui la vue n'a ni ombres, ni rendu des couleurs, ni brouillard, ni ombrage de contact. Le ciel est le
ciel procédural par défaut (`scripts/main.gd:58-69`) et les arbres ne bougent pas. L'écart d'image avec la démo vient de
là, pas des moteurs : les deux sont en Godot 4.6, Forward+.

## L'Homme

- **Agent :** `afficheur` — **Temps de la main :** donner.

## Source

- `GamesNotDeveloped/godot-forest-demo`, commit **`623212f`** (le même que l'étude 007 et la copie de 072). La licence du
  dépôt est **CC BY 4.0** (`LICENSE`, README : « This work is licensed under CC BY 4.0 »). La FSF la classe compatible
  avec la GPL-3 (à citer dans CREDITS, voir `docs/referentiels/godot-forest-demo.md` §3).
- Ce qu'on peut copier : tout le code et les ressources de la démo, **sauf** :
  - la musique (licence Pixabay, non libre) ;
  - `addons/uniplayer` (le joueur, hors besoin) ;
  - les modèles Sketchfab (ce ne sont pas nos essences ; Q2 reste en vigueur) ;
  - `addons/debug_menu` (hors besoin).
- **Attribution exigée par CC BY 4.0 :**
  - en tête de chaque fichier copié : auteur, titre, lien, licence, commit, et « modifié pour sylvigenese » s'il l'est ;
  - une section dans `viewer-massif/CREDITS.md`, qui doit dire aussi que la démo n'est plus « rien d'autre n'est copié ».
- **Points de provenance à écrire tels quels dans CREDITS, sans les trancher :**
  - `addons/gnd_biomes/plugin.cfg` déclare `author="OpenAI"` ;
  - `scenery/SunShafts*` et `layered_cloud_sky.gdshader` n'ont pas d'avis propre : ils sont couverts par la licence du
    dépôt, mais leur origine n'est pas dite ;
  - le panorama vient de Poly Haven, « Autumn Field Pure Sky », CC0 selon le README ; vérifier sur la page si le réseau le
    permet, sinon le dire.

## Ce qui est attendu

1. **L'ambiance.**
   - Reprendre `materials/environment.tres` : AgX, SSAO, SSIL, SDFGI, glow, brouillard de profondeur et volumétrique,
     ajustement avec la LUT `lut/lut3.png` (créée par GamesNotDeveloped, donc CC BY 4.0).
   - Reprendre le soleil de `levels/test_biomes.tscn` : ombres en 4 découpes, couleur, énergie, angle.
   - Reprendre le ciel nuageux (`scenery/shaders/layered_cloud_sky.gdshader`, ses bruits, le panorama) et les rayons de
     soleil (`scenery/SunShafts*`).
   - Le soleil garde notre orientation (`viewer.sun.elevation_deg` et `azimuth_deg`).
2. **Les préréglages.**
   - Toutes les valeurs vont dans `config.yml`, bloc `viewer.render`, avec trois préréglages : `haut` (les valeurs de la
     démo), `moyen` et `bas` (sans SDFGI, sans brouillard volumétrique ni SSIL). Le mode Compatibility prend `bas` et dit à
     l'écran ce qu'il ne sait pas rendre.
   - Le préréglage se choisit dans `config.yml` et par `--quality <haut|moyen|bas>`.
   - Aucune valeur de repli silencieuse. Mention « illustration, non mesurée ».
   - La garde `contracts/tests/test_m6b_affichage.py` doit rester verte et couvrir les nouveaux scripts. Une ressource
     `.tres` ne doit pas servir à contourner la règle des constantes dans `config.yml`.
3. **Le vent.**
   - Reprendre `materials/tree_wind.gdshader` pour le feuillage et le bois de nos `.glb`, avec `use_albedo_texture = false`.
     La **couleur unie par essence reste** (décision Q2 du 26/11/2026).
   - Brancher ses variables globales sur `[shader_globals]` de `project.godot`.
   - Les réglages du vent vont dans `config.yml`.
4. **L'herbe.** Reprendre les shaders de mouvement et de normales (`grass/shaders/normal`, `motion1`, `motion2`,
   `distance`, `blur*`, MIT, IcterusGames) et ce qui remplit `sgt_motion_texture`, `sgt_normal_displacement` et
   `sgt_wind_pattern`, pour que l'herbe bouge et s'écarte devant la caméra. La densité reste tirée du couvert de la cellule.
5. **Les imposteurs.**
   - Reprendre de `addons/gnd_biomes/Biomes.gd` l'imposteur en croix au-delà d'une distance et le « LOD de densité ».
   - Les adapter à nos `.glb` chargés à l'exécution : l'imposteur se fabrique au chargement du modèle, pas dans l'éditeur.
   - Nos trois niveaux `MSFT_lod` restent en place, l'imposteur vient après le dernier.
   - Le LOD de densité ne doit **jamais** changer les comptes d'arbres dits à l'écran : il est dit au bandeau.
   - Si ce point dépasse la mission, le dire et le laisser en carte, plutôt que de le bâcler.

## Ce qui ne bouge pas

- Les fichiers lus, les contrats, la position et l'échelle des arbres, les comptes d'arbres et de semis et le bandeau
  « illustration ».
- `--selftest` et ses codes de sortie.
- Rien d'écologique n'est inventé : tout ce qui est ajouté est de l'affichage.

## Preuves

- Tests GUT pour chaque ajout : lecture du préréglage, refus d'un préréglage inconnu ou incomplet, matériau de vent posé
  sur les deux rôles, imposteur après le dernier niveau, comptes inchangés.
- `godot --headless --path viewer-massif --import` sans ERROR. GUT, `contracts/tests` (m6a, m6b) et `tests/m6` verts,
  0 sauté.
- Captures **avant et après**, aux trois préréglages, sur la zone fictive 2022 (xvfb, rendu logiciel, `--write-movie`
  comme à la mission 085), sous `data/captures_109/`, hors dépôt. Le rendu logiciel ne mesure rien de la vitesse :
  les images par seconde sur la Quadro restent à Pascal (carte M6b).
- Rendu en français : ce qui change à l'écran, ce qui a été copié (fichier par fichier, avec ce qui a été modifié), ce qui ne
  l'a pas été et pourquoi, et les tests.

## Moyens

- Godot 4.6.3 comme en CI (`.github/workflows/ci.yml`, empreintes SHA-512), GUT 9.6.1 déjà versionné.
- Clone de la démo en lecture seule hors dépôt.
- Dossiers : `viewer-massif/`, `config.yml` (bloc `viewer`), `contracts/` (schéma de config si `viewer` y est décrit),
  `tests/m6`, `viewer-massif/CREDITS.md`, `docs/referentiels/godot-forest-demo.md` (paragraphe d'attribution).
