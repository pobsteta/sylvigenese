# Allométrie de l'essence 54 (pin noir) et règle pour toute essence sans coefficient

Mission 214 (décision de Pascal du 09/12/2026, « les 3 »). Deux sources comparées, un choix, une règle.

## Identification

Code espar **54** : *Pinus nigra* subsp. *nigra* (`contracts/species.csv:148`, `nemeton_code` PINI, groupe résineux, CD_REF v18 non obtenu, v13 = 138843). Dans l'IFN, « Pin noir » = *Pinus nigra* ssp. *nigricans* ou *clusiana* (`essences_ifn_ess.csv` l. 59 de tarif-nemeton). Il n'a pas de `tarif_nemeton_code` : tarif-nemeton n'a calé de relation d'étage B que pour deux essences (`Pinus_sylvestris`, `Carpinus_betulus` ; `resultats/etage_b/allometrie_D.csv`, `allometrie_D_ifn.csv`).

## Sources comparées (coefficients de ln D = a + b ln H)

| Source | Ce qu'elle donne pour le pin noir | Retenue ? |
|---|---|---|
| tarif-nemeton, `resultats/etage_b/` | aucune ligne pour le pin noir ; *Pinus sylvestris* : a = 0,157, b = 0,8267, c = 0,2284 (n = 512) ; modèle de l'IFN : a = 0,4923, b = 1,0118 (n = 242) | non, pas d'essence 54 |
| tarif-nemeton, `livrable/ifn_vers_tarif.csv:46` (règle D5) | « 54, Pin noir → Pinus_sylvestris, genre, essence calée du même genre (Pinus) » | **oui** : c'est la correspondance que tarif-nemeton applique lui-même |
| EMERGE (Deleuze et al. 2014, Tab. 1), `coefficients_emerge.csv` | *Pinus nigra* (n = 240) : coefficients du coefficient de forme (volume), pas de relation hauteur-diamètre | non : mauvaise grandeur (volume, pas d130) |
| Littérature hauteur-diamètre du pin noir | non lue : aucune valeur ne peut être citée ici sans la source | à ajouter si Pascal en fournit une |

## Choix

**Emprunt déclaré 54 ← 52 (pin sylvestre)**, tous les modèles (`etage_b`, `hcb`, `cw`, tarif de volume), valeurs provisoires. Justification : même genre, et c'est la règle D5 de tarif-nemeton ; c'est aussi la décision de Pascal du 30/11/2026 pour Couchey (mission 106), étendue à Marsannay. Chaque ligne d'`allometry.parquet` et de `tarif.parquet` dit l'emprunt dans sa source (« emprunté à 52 (Pinus sylvestris), … à vérifier ») et `import_tarif` écrit une ligne de rapport par essence. Rien n'est silencieux.

Déclaration, dans la config de la zone (`data/marsannay/config.yml`, hors dépôt) :

```yaml
import_tarif:
  borrow:
    "54":
      from: "52"
      reason: "décision de Pascal du 30/11/2026 (Couchey), étendue à Marsannay le 09/12/2026 (mission 214)"
```

Limite dite : le pin noir est plus élancé que le pin sylvestre en peuplement dense ; l'écart sur d130 n'est pas chiffré. À vérifier avec une source de hauteur-diamètre propre au pin noir.

## Règle générale (aucun changement de contrat)

Pour toute essence sans coefficient :

1. **par défaut, refus clair** : `trees` s'arrête (code 2), nomme l'essence et le nombre d'arbres, n'écrit rien (R/prepare_trees.R, test « une essence sans aucun coefficient arrête trees ») ;
2. **sinon, emprunt déclaré** dans la config de la zone (`import_tarif.borrow`, motif obligatoire), jamais deviné par le code : code connu de `contracts/species.csv`, cible sans coefficient, pas de chaîne ; la source de chaque ligne et le rapport le disent.

Cette règle est déjà celle du code (mission 106) et du schéma de config ; rien à changer au contrat. Chaque zone qui rencontre une essence sans coefficient doit donc déclarer son emprunt, source citée, ou refuser.
