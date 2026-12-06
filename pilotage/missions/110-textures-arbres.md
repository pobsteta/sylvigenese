# Mission 110 — textures libres d'écorce et de feuillage dans la vue massif

## Mission

**En une phrase :** les arbres de `viewer-massif` passent de la couleur unie à des textures libres (CC0) d'écorce et de
feuillage, une paire pour les feuillus et une pour les résineux. L'écran dit « illustration ».

**Décision de Pascal du 06/12/2026 :** « Oui », en réponse à la question de l'orchestrateur : faut-il revenir sur Q2
(cartes en couleur unie par essence, décision du 26/11/2026) en mettant à la place des textures CC0 d'écorce et de
feuillage, signalées « illustration » ? La forme, la taille et le nombre des arbres restent ceux du générateur.

**Pourquoi :** après la mission 109 (ambiance de godot-forest-demo), l'écart d'image avec la démo vient surtout des arbres.
Les siens ont une écorce texturée et des feuilles découpées (`alpha scissor`), les nôtres des aplats.

## L'Homme

- **Agent :** `afficheur` — **Temps de la main :** donner.

## Ce qui est attendu

1. **Les textures.**
   - Quatre jeux de textures CC0 : écorce de feuillu, écorce de résineux, feuillage de feuillu (feuilles découpées sur fond
     transparent), rameau de résineux (aiguilles).
   - Sources : ambientCG ou Poly Haven (CC0). La licence doit être lue sur la page de chaque texture et recopiée dans
     `CREDITS.md` avec l'URL, l'auteur, la date de lecture et l'empreinte SHA-256.
   - Taille raisonnable pour le dépôt : 1K au plus, avec la couleur, et la normale pour l'écorce. Dire le poids ajouté.
   - **Aucune texture d'une essence précise présentée comme celle de l'essence simulée** : on a deux familles, rien de plus.
2. **Les UV.**
   - Vérifier si les `.glb` portent des coordonnées de texture : les génériques de `python/` (models.py) comme les
     exemplaires du générateur (fixture).
   - S'il n'y en a pas, ne pas inventer de contrat. Placer les textures dans le shader : projection triplanaire pour
     l'écorce, coordonnées tirées de la géométrie de la carte pour le feuillage. Le dire dans le rendu.
   - Ne pas modifier les octets des `.glb` ni le contrat `assets` sans en parler d'abord à l'orchestrateur.
3. **Le shader.**
   - Partir de `shaders/tree_wind.gdshader` (mission 109), qui sait déjà lire une texture de couleur et une normale, et
     faire de la découpe (`alpha_scissor_threshold`) et du rétroéclairage.
   - Le vent reste le même.
   - La teinte par essence de `config.yml` peut rester comme légère modulation si c'est utile ; dire ce qui a été choisi.
4. **La configuration.**
   - Chemins des textures, échelle, seuil de découpe, modulation : tout va dans `config.yml`
     (`viewer.foliage`, `viewer.wood`), au schéma, avec des refus nommés et la mention « illustration, non mesurée ».
   - La garde des constantes doit rester verte.
5. **L'écran.** Le bandeau dit que l'écorce et le feuillage sont des textures d'illustration communes à une famille
   (feuillus ou résineux), et non celles de l'essence.
6. **Compatibility.** Les textures doivent marcher dans ce mode aussi. Ce qui n'y est pas rendu est dit, comme en 109.

## Ce qui ne bouge pas

- La forme, la position, l'échelle et les niveaux de détail des arbres, et les comptes.
- `--selftest`, les fichiers lus, les contrats.
- Les décisions de 109.

## Preuves

- Tests GUT :
  - texture posée selon le groupe ;
  - refus d'un chemin absent ou d'un groupe sans texture ;
  - comptes inchangés.
- Import sans ERROR, GUT, `contracts/tests`, `tests/m6` : verts, 0 sauté.
- Captures **avant et après** :
  - aux préréglages haut et bas, en Forward+ et en Compatibility ;
  - même point et même année que la mission 109 ;
  - sous `data/captures_110/`, hors dépôt.

## Moyens

- Godot 4.6.3 déjà installé sous `/tmp/claude-0/s/560171623373/scratchpad/godot/`.
- Dossiers : `viewer-massif/`, `config.yml` (bloc `viewer`), `contracts/json/config.schema.json`,
  `contracts/tests/test_m6b_affichage.py`, `tests/m6`, `viewer-massif/CREDITS.md`.
