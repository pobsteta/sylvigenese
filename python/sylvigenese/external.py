"""Sources externes à fichier unique, hors dépôt (spec §3, mission 098).

Les clés `external.niinemets_annex_a`, `external.frontiers_data_sheet` et `external.gaudio_these` de
`config.yml` nomment chacune un fichier local, jamais copié dans le dépôt (licence non dite ou
réservée), avec son empreinte SHA-256 : le module qui en a besoin appelle `require_external_file`
et lit le fichier rendu. Aucune valeur de ces sources n'est recopiée ici ni ailleurs dans le dépôt.

Trois cas, sur le modèle de `external.tarif_nemeton_dir` :
- la clé est présente et le fichier a la bonne empreinte : son chemin est rendu ;
- la clé est absente et le module ne la demande pas : rien ne se passe (ce module n'est pas appelé) ;
- la clé est absente, ou le fichier manque ou n'a pas l'empreinte dite, et le module la demande :
  `ModuleError` (code 2), avec le nom de la clé, du module et de ce qui manque ; rien n'est deviné.
"""

from __future__ import annotations

import hashlib
from pathlib import Path

from .common import ModuleError

# clé de `external` -> ce que c'est, en une ligne (pour le message de refus)
EXTERNAL_FILES = {
    "niinemets_annex_a": "annexe A de Niinemets et Valladares 2006 (échelle de tolérance à l'ombre)",
    "frontiers_data_sheet": "Data Sheet 1 de Suárez-Muñoz et al. 2021 (Frontiers)",
    "gaudio_these": "thèse de Gaudio (HAL tel-00587487)",
}


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def require_external_file(config: dict, key: str, module: str) -> Path:
    """Chemin du fichier `external.<key>`, vérifié (présent, empreinte égale) ; `ModuleError` sinon.

    `module` nomme celui qui le demande : il figure dans le message. Une clé inconnue est une erreur
    de programme, pas une donnée : refus plutôt qu'un chemin deviné."""
    if key not in EXTERNAL_FILES:
        raise ModuleError(f"[{module}] clé external.{key} inconnue de sylvigenese (connues : {', '.join(EXTERNAL_FILES)})")
    what = EXTERNAL_FILES[key]
    block = config.get("external") or {}
    if not isinstance(block, dict):
        raise ModuleError(f"[{module}] external de config.yml doit être un objet (clé -> path, sha256), pas {type(block).__name__}")
    entry = block.get(key)
    if not entry:
        raise ModuleError(f"[{module}] external.{key} absent de config.yml : {what} est demandée par ce module, "
                          "hors dépôt, et rien n'est inventé à sa place")
    if not isinstance(entry, dict):
        raise ModuleError(f"[{module}] external.{key} doit être un objet avec `path` et `sha256`, pas {type(entry).__name__} "
                          f"({entry!r})")
    path_text, expected = entry.get("path"), entry.get("sha256")
    if not path_text or not expected:
        raise ModuleError(f"[{module}] external.{key} : `path` et `sha256` sont tous deux exigés")
    path = Path(path_text)
    if not path.is_file():
        raise ModuleError(f"[{module}] external.{key} : fichier introuvable : {path} ({what})")
    found = sha256_of(path)
    if found != expected:
        raise ModuleError(f"[{module}] external.{key} : l'empreinte SHA-256 de {path} est {found}, "
                          f"config.yml dit {expected} : ce n'est pas le fichier lu et analysé ({what})")
    return path
