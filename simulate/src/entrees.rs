//! Lecture des entrées de `simulate` (spec §2, §4 à §6, §9 à §11 ; plan M3a ; ADR 0001, 0002, 0004).
//!
//! Étape du BRIEF codée ici : BRIEF §4 (formats des fichiers lus : `trees_init`, `params/`,
//! rasters de `prepare`) et §6 (l'état initial de la simulation : chaque arbre dans sa cellule).
//!
//! Ce module lit, contrôle et assemble ; il ne simule rien. Dans l'ordre de [`Entrees::charger`] :
//!
//! 1. `config.yml` : bloc `simulate` complet (`level`, `seed`, `t0`, `years`), CRS EPSG:2154 ;
//! 2. `grid.tif` : la grille (module `grille`) ;
//! 3. `forest_mask.tif` (obligatoire au niveau SER ; au niveau massif, son absence est dite sur le
//!    journal et rend toute la grille forestière, donc aucun « sans donnée » accepté), puis les autres rasters (`h0`, `chm_date`,
//!    `site_potential`, `station_gradients` à trois bandes `trophic`, `hydric`, `bioclim`, `ser`
//!    avec `ser.csv`), chacun **aligné sur `grid.tif`**. Règles (missions 107 et 108) : le « sans
//!    donnée » est refusé dans une cellule **forestière** de la grille ; il est accepté dans une
//!    cellule **non forestière** (la station de sylvostation et `h_pot` n'ont pas de valeur hors
//!    forêt, par construction). **Seules les cellules forestières sont simulées** (décision de
//!    Pascal du 30/11/2026, mission 108) : toute cellule non forestière, avec ou sans donnée, sort
//!    de la grille simulée (`Grille::valide` passe à faux, [`preparer_couches`]) ; aucune de ses
//!    valeurs n'est lue, elle sort en NaN. Une ligne du journal (stderr) donne le nombre de
//!    cellules retirées, dont celles sans donnée, par fichier ;
//! 4. les paramètres : `growth`, `mortality`, `recruitment`, `height_curve` (contrat
//!    `dynamics_params`) et `allometry` (contrat `parameters`, modèles `hcb` et `cw`), plus
//!    `contracts/species.csv` ; chaque essence de `trees_init` doit y avoir ses paramètres
//!    (essence, puis groupe, puis `toutes_essences`) ;
//! 5. en mode `cohorts` (M5a, mission 062) : `params/regeneration.parquet` (contrat
//!    `dynamics.regeneration`), lu ligne par ligne ; les termes de chaque essence sont cherchés
//!    plus tard, quand les essences candidates sont connues ([`crate::semis::parametres_de`]) ;
//!    en mode `ifn_direct`, ce fichier n'est pas lu (il peut manquer) ;
//! 6. `trees_init/*.parquet` : chaque arbre est affecté à sa cellule
//!    (`ligne = floor((y_max − y) / pas)`, `colonne = floor((x − x_min) / pas)`, où `pas` = `grid.resolution_m` (20 m, ADR 0009)) ; un arbre hors
//!    grille arrête tout ;
//! 7. au **niveau SER** (mission 063, ADR 0006), pas de `trees_init` : le bloc `simulate.ser` de
//!    config.yml, `forest_mask.tif` (les cellules forestières, [`crate::ser::IndexForet`]) et
//!    `cohorts_init.parquet` (contrat `prepare.cohorts_init`), lu en deux passes en flux, par lots :
//!    au chargement, ses seules essences ([`essences_des_cohortes`] : chacune doit être dans
//!    `contracts/species.csv` et avoir ses paramètres) ; après l'estimation de mémoire, ses densités
//!    ([`lire_cohortes`]), contrôlées ligne par ligne : `cell_id` dans la grille et forestier,
//!    `d_class` de 0 à K − 1, tiges finies et positives, aucun doublon (cellule, essence, classe),
//!    source non vide.
//!
//! Aucune valeur par défaut : tout manque, toute incohérence est une erreur de code 2 dont le
//! message, en français, nomme le fichier et la cause. Les valeurs « sans donnée » d'une
//! cellule forestière de la grille sont refusées plutôt que remplacées ; celles d'une cellule non
//! forestière ne sont ni remplacées ni lues (mission 107).
//!
//! Axes : x = est, y = nord, EPSG:2154.
//!
//! Règle de lisibilité (CLAUDE.md) : structures concrètes, aucun générique, aucune macro.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use arrow_array::{
    Array, BooleanArray, Float32Array, Float64Array, Int32Array, Int64Array, LargeStringArray, RecordBatch,
    StringArray,
};
use arrow_schema::{DataType, Schema};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ProjectionMask;

use crate::config::{self, ModeRecrutement, NiveauSimulation, ReglagesSimulate};
use crate::erreurs::Erreur;
use crate::etat::{ArbreNouveau, EtatArbres};
use crate::geotiff::{self, Raster};
use crate::grille::Grille;
use crate::parametres::{lire_parquet, LigneParametre, Parametres, Referentiel};
use crate::semis::{terme_retire, LigneRegeneration, TERMES};
use crate::ser::{EntreesSer, IndexForet};

/// Les colonnes de `trees_init` (contrat `prepare/trees_init`), dans l'ordre du contrat.
pub const COLONNES_ARBRES: [&str; 9] = [
    "tree_id",
    "x",
    "y",
    "species",
    "d130",
    "h",
    "crown_area",
    "species_source",
    "d130_source",
];

/// Les colonnes de `params/allometry.parquet` (contrat `params/parameters`).
pub const COLONNES_ALLOMETRIE: [&str; 7] = [
    "species",
    "species_group",
    "model",
    "term",
    "value",
    "provisoire",
    "source",
];

/// Un arbre tel que lu dans `trees_init`, avant affectation à sa cellule.
#[derive(Debug, Clone, PartialEq)]
pub struct ArbreBrut {
    pub tree_id: String,
    /// Est, en m, EPSG:2154.
    pub x: f64,
    /// Nord, en m, EPSG:2154.
    pub y: f64,
    /// Code espar.
    pub species: String,
    /// cm.
    pub d130: f64,
    /// m.
    pub h: f64,
}

// ------------------------------------------------------------------------------------------
// Lecture Parquet

fn ouvrir_lots(chemin: &Path) -> Result<Vec<RecordBatch>, Erreur> {
    let nom = chemin.display().to_string();
    let fichier = File::open(chemin)
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : lecture impossible ({e})")))?;
    let constructeur = ParquetRecordBatchReaderBuilder::try_new(fichier)
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?;
    let lecteur = constructeur
        .build()
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?;
    let mut lots: Vec<RecordBatch> = Vec::new();
    for lot in lecteur {
        lots.push(
            lot.map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?,
        );
    }
    Ok(lots)
}

/// Contrat `fieldsMatch: equal` : exactement les colonnes attendues, ni plus ni moins.
fn verifier_colonnes(
    lot: &RecordBatch,
    attendues: &[&str],
    nom: &str,
    contrat: &str,
) -> Result<(), Erreur> {
    verifier_colonnes_schema(&lot.schema(), attendues, nom, contrat)
}

/// Comme [`verifier_colonnes`], sur le schéma d'un fichier.
fn verifier_colonnes_schema(
    schema: &Schema,
    attendues: &[&str],
    nom: &str,
    contrat: &str,
) -> Result<(), Erreur> {
    for champ in schema.fields() {
        if !attendues.contains(&champ.name().as_str()) {
            return Err(Erreur::entree_refusee(format!(
                "{nom} : colonne « {} » hors du contrat {contrat}",
                champ.name()
            )));
        }
    }
    for colonne in attendues {
        if schema.index_of(colonne).is_err() {
            return Err(Erreur::entree_refusee(format!(
                "{nom} : colonne « {colonne} » absente (contrat {contrat})"
            )));
        }
    }
    Ok(())
}

fn type_refuse(colonne: &str, nom: &str, attendu: &str, lu: &DataType) -> Erreur {
    Erreur::entree_refusee(format!(
        "{nom} : la colonne « {colonne} » devrait être de type {attendu}, elle est {lu}"
    ))
}

fn colonne_texte(lot: &RecordBatch, colonne: &str, nom: &str) -> Result<Vec<Option<String>>, Erreur> {
    let rang = lot
        .schema()
        .index_of(colonne)
        .map_err(|_| Erreur::entree_refusee(format!("{nom} : colonne « {colonne} » absente")))?;
    let tableau = lot.column(rang);
    let mut valeurs: Vec<Option<String>> = Vec::with_capacity(tableau.len());
    if let Some(textes) = tableau.as_any().downcast_ref::<StringArray>() {
        for i in 0..textes.len() {
            valeurs.push(if textes.is_null(i) { None } else { Some(textes.value(i).to_string()) });
        }
    } else if let Some(textes) = tableau.as_any().downcast_ref::<LargeStringArray>() {
        for i in 0..textes.len() {
            valeurs.push(if textes.is_null(i) { None } else { Some(textes.value(i).to_string()) });
        }
    } else {
        return Err(type_refuse(colonne, nom, "texte (Utf8)", tableau.data_type()));
    }
    Ok(valeurs)
}

fn colonne_reel(lot: &RecordBatch, colonne: &str, nom: &str) -> Result<Vec<Option<f64>>, Erreur> {
    let rang = lot
        .schema()
        .index_of(colonne)
        .map_err(|_| Erreur::entree_refusee(format!("{nom} : colonne « {colonne} » absente")))?;
    let tableau = lot.column(rang);
    let reels = match tableau.as_any().downcast_ref::<Float64Array>() {
        Some(reels) => reels,
        None => return Err(type_refuse(colonne, nom, "réel (Float64)", tableau.data_type())),
    };
    let mut valeurs: Vec<Option<f64>> = Vec::with_capacity(reels.len());
    for i in 0..reels.len() {
        valeurs.push(if reels.is_null(i) { None } else { Some(reels.value(i)) });
    }
    Ok(valeurs)
}

fn colonne_booleen(lot: &RecordBatch, colonne: &str, nom: &str) -> Result<Vec<Option<bool>>, Erreur> {
    let rang = lot
        .schema()
        .index_of(colonne)
        .map_err(|_| Erreur::entree_refusee(format!("{nom} : colonne « {colonne} » absente")))?;
    let tableau = lot.column(rang);
    let booleens = match tableau.as_any().downcast_ref::<BooleanArray>() {
        Some(b) => b,
        None => return Err(type_refuse(colonne, nom, "booléen", tableau.data_type())),
    };
    let mut valeurs: Vec<Option<bool>> = Vec::with_capacity(booleens.len());
    for i in 0..booleens.len() {
        valeurs.push(if booleens.is_null(i) { None } else { Some(booleens.value(i)) });
    }
    Ok(valeurs)
}

fn vide(colonne: &str, nom: &str, ligne: usize) -> Erreur {
    Erreur::entree_refusee(format!(
        "{nom} : valeur obligatoire vide dans la colonne « {colonne} » (ligne {} du lot)",
        ligne + 1
    ))
}

// ------------------------------------------------------------------------------------------
// trees_init

/// Lit les arbres d'un fichier `trees_init/*.parquet` (contrat `prepare/trees_init`).
///
/// Code 2 : fichier illisible, colonne absente ou en trop, type inattendu, valeur vide,
/// `tree_id` vide, coordonnée non finie, `d130` ou `h` non fini ou ≤ 0.
pub fn lire_arbres_fichier(chemin: &Path) -> Result<Vec<ArbreBrut>, Erreur> {
    let nom = chemin.display().to_string();
    let mut arbres: Vec<ArbreBrut> = Vec::new();
    for lot in ouvrir_lots(chemin)? {
        verifier_colonnes(&lot, &COLONNES_ARBRES, &nom, "prepare/trees_init")?;
        let tree_id = colonne_texte(&lot, "tree_id", &nom)?;
        let x = colonne_reel(&lot, "x", &nom)?;
        let y = colonne_reel(&lot, "y", &nom)?;
        let species = colonne_texte(&lot, "species", &nom)?;
        let d130 = colonne_reel(&lot, "d130", &nom)?;
        let h = colonne_reel(&lot, "h", &nom)?;
        for i in 0..lot.num_rows() {
            let id = match &tree_id[i] {
                Some(id) if !id.is_empty() => id.clone(),
                _ => return Err(vide("tree_id", &nom, i)),
            };
            let essence = match &species[i] {
                Some(s) if !s.is_empty() => s.clone(),
                _ => return Err(vide("species", &nom, i)),
            };
            let (xi, yi) = match (x[i], y[i]) {
                (Some(xi), Some(yi)) if xi.is_finite() && yi.is_finite() => (xi, yi),
                _ => {
                    return Err(Erreur::entree_refusee(format!(
                        "{nom} : arbre « {id} » : coordonnées x, y absentes ou non finies"
                    )))
                }
            };
            let di = positif(d130[i], "d130", &id, &nom)?;
            let hi = positif(h[i], "h", &id, &nom)?;
            arbres.push(ArbreBrut {
                tree_id: id,
                x: xi,
                y: yi,
                species: essence,
                d130: di,
                h: hi,
            });
        }
    }
    Ok(arbres)
}

fn positif(valeur: Option<f64>, colonne: &str, id: &str, nom: &str) -> Result<f64, Erreur> {
    match valeur {
        Some(v) if v.is_finite() && v > 0.0 => Ok(v),
        Some(v) => Err(Erreur::entree_refusee(format!(
            "{nom} : arbre « {id} » : {colonne} = {v} ; il doit être fini et strictement positif"
        ))),
        None => Err(Erreur::entree_refusee(format!(
            "{nom} : arbre « {id} » : {colonne} vide"
        ))),
    }
}

/// Lit tous les `*.parquet` du dossier `trees_init/` (par ordre de nom). Code 2 si le dossier
/// est absent ou sans fichier Parquet.
pub fn lire_arbres(dossier: &Path) -> Result<Vec<ArbreBrut>, Erreur> {
    let nom = dossier.display().to_string();
    let entrees = std::fs::read_dir(dossier)
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : dossier illisible ({e})")))?;
    let mut fichiers: Vec<PathBuf> = Vec::new();
    for entree in entrees {
        let entree = entree
            .map_err(|e| Erreur::entree_refusee(format!("{nom} : dossier illisible ({e})")))?;
        let chemin = entree.path();
        if chemin.extension().and_then(|e| e.to_str()) == Some("parquet") {
            fichiers.push(chemin);
        }
    }
    fichiers.sort();
    if fichiers.is_empty() {
        return Err(Erreur::entree_refusee(format!(
            "{nom} : aucun fichier .parquet (trees_init est vide)"
        )));
    }
    let mut arbres: Vec<ArbreBrut> = Vec::new();
    for fichier in fichiers {
        arbres.extend(lire_arbres_fichier(&fichier)?);
    }
    Ok(arbres)
}

/// Affecte chaque arbre à sa cellule : `cell_id = ligne × largeur + colonne`.
///
/// Code 2 pour le premier arbre hors grille (ou sur une cellule sans valeur dans `grid.tif`),
/// avec son `tree_id` et ses coordonnées.
pub fn affecter_aux_cellules(
    grille: &Grille,
    arbres: Vec<ArbreBrut>,
) -> Result<Vec<ArbreNouveau>, Erreur> {
    let mut affectes: Vec<ArbreNouveau> = Vec::with_capacity(arbres.len());
    for arbre in arbres {
        let cellule = match grille.cellule_de(arbre.x, arbre.y) {
            Ok(cellule) => cellule,
            Err(erreur) => {
                return Err(Erreur::entree_refusee(format!(
                    "trees_init : arbre « {} » : {}",
                    arbre.tree_id, erreur.message
                )))
            }
        };
        affectes.push(ArbreNouveau {
            tree_id: arbre.tree_id,
            espece: arbre.species,
            cellule,
            x: arbre.x,
            y: arbre.y,
            d130: arbre.d130,
            h: arbre.h,
        });
    }
    Ok(affectes)
}

// ------------------------------------------------------------------------------------------
// Paramètres

/// Lit `params/allometry.parquet` (contrat `params/parameters`, sans colonnes `variable` ni `x`)
/// en lignes du format long, prêtes pour [`Parametres::depuis_lignes`].
///
/// Code 2 : colonne absente ou en trop, type inattendu, valeur obligatoire vide.
pub fn lire_allometrie(chemin: &Path) -> Result<Vec<LigneParametre>, Erreur> {
    let nom = chemin.display().to_string();
    let mut lignes: Vec<LigneParametre> = Vec::new();
    for lot in ouvrir_lots(chemin)? {
        verifier_colonnes(&lot, &COLONNES_ALLOMETRIE, &nom, "params/parameters")?;
        let species = colonne_texte(&lot, "species", &nom)?;
        let groupe = colonne_texte(&lot, "species_group", &nom)?;
        let model = colonne_texte(&lot, "model", &nom)?;
        let term = colonne_texte(&lot, "term", &nom)?;
        let value = colonne_reel(&lot, "value", &nom)?;
        let provisoire = colonne_booleen(&lot, "provisoire", &nom)?;
        let source = colonne_texte(&lot, "source", &nom)?;
        for i in 0..lot.num_rows() {
            lignes.push(LigneParametre {
                species: species[i].clone(),
                species_group: groupe[i].clone(),
                model: model[i].clone().filter(|m| !m.is_empty()).ok_or_else(|| vide("model", &nom, i))?,
                term: term[i].clone().filter(|t| !t.is_empty()).ok_or_else(|| vide("term", &nom, i))?,
                variable: None,
                x: None,
                value: value[i].ok_or_else(|| vide("value", &nom, i))?,
                provisoire: provisoire[i].ok_or_else(|| vide("provisoire", &nom, i))?,
                source: source[i].clone().filter(|s| !s.is_empty()).ok_or_else(|| vide("source", &nom, i))?,
            });
        }
    }
    Ok(lignes)
}

/// Les colonnes de `params/regeneration.parquet` (contrat `dynamics.regeneration`).
pub const COLONNES_REGENERATION: [&str; 7] = [
    "species",
    "species_group",
    "term",
    "value",
    "unit",
    "provisoire",
    "source",
];

/// Lit `params/regeneration.parquet` (contrat `dynamics.regeneration`, mission 060).
///
/// Code 2 : fichier absent ou illisible, colonne absente ou en trop, type inattendu, valeur
/// obligatoire vide, terme retiré du contrat (nommé « terme retiré »), terme hors de la liste fermée
/// du contrat, ni essence ni groupe, groupe
/// inconnu, valeur non finie.
pub fn lire_regeneration(chemin: &Path) -> Result<Vec<LigneRegeneration>, Erreur> {
    let nom = chemin.display().to_string();
    if !chemin.is_file() {
        return Err(Erreur::entree_refusee(format!(
            "{nom} absent : le mode cohorts (simulate.recruitment) exige les paramètres de régénération \
             (contrat dynamics.regeneration) ; aucune valeur par défaut"
        )));
    }
    let mut lignes: Vec<LigneRegeneration> = Vec::new();
    for lot in ouvrir_lots(chemin)? {
        verifier_colonnes(&lot, &COLONNES_REGENERATION, &nom, "dynamics.regeneration")?;
        let species = colonne_texte(&lot, "species", &nom)?;
        let groupe = colonne_texte(&lot, "species_group", &nom)?;
        let term = colonne_texte(&lot, "term", &nom)?;
        let value = colonne_reel(&lot, "value", &nom)?;
        let unit = colonne_texte(&lot, "unit", &nom)?;
        let provisoire = colonne_booleen(&lot, "provisoire", &nom)?;
        let source = colonne_texte(&lot, "source", &nom)?;
        for i in 0..lot.num_rows() {
            let terme = term[i].clone().filter(|t| !t.is_empty()).ok_or_else(|| vide("term", &nom, i))?;
            if let Some(raison) = terme_retire(&terme) {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : terme retiré « {terme} » : {raison}"
                )));
            }
            if !TERMES.iter().any(|(t, _)| *t == terme) {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : terme « {terme} » hors de la liste fermée du contrat dynamics.regeneration"
                )));
            }
            let essence = species[i].clone().filter(|s| !s.is_empty());
            let groupe_ligne = groupe[i].clone().filter(|g| !g.is_empty());
            if essence.is_none() && groupe_ligne.is_none() {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : terme « {terme} » sans essence (species) ni groupe (species_group)"
                )));
            }
            if let Some(g) = &groupe_ligne {
                if g != "feuillu" && g != "resineux" && g != crate::parametres::TOUTES_ESSENCES {
                    return Err(Erreur::entree_refusee(format!(
                        "{nom} : terme « {terme} » : groupe « {g} » ni feuillu, ni resineux, ni toutes_essences"
                    )));
                }
            }
            let valeur = value[i].ok_or_else(|| vide("value", &nom, i))?;
            if !valeur.is_finite() {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : terme « {terme} » : valeur non finie ({valeur})"
                )));
            }
            lignes.push(LigneRegeneration {
                species: essence,
                species_group: groupe_ligne,
                term: terme,
                value: valeur,
                unit: unit[i].clone().filter(|u| !u.is_empty()).ok_or_else(|| vide("unit", &nom, i))?,
                provisoire: provisoire[i].ok_or_else(|| vide("provisoire", &nom, i))?,
                source: source[i].clone().filter(|s| !s.is_empty()).ok_or_else(|| vide("source", &nom, i))?,
            });
        }
    }
    Ok(lignes)
}

/// Tous les jeux de paramètres lus.
#[derive(Debug, Clone, PartialEq)]
pub struct JeuxDeParametres {
    pub croissance: Parametres,
    pub mortalite: Parametres,
    pub recrutement: Parametres,
    pub courbe_hauteur: Parametres,
    pub allometrie: Parametres,
}

/// Lit les cinq fichiers de `params/` d'une zone. Chaque erreur nomme le fichier.
pub fn lire_parametres(dossier_params: &Path) -> Result<JeuxDeParametres, Erreur> {
    let dynamique = |nom: &str| -> Result<Parametres, Erreur> {
        let chemin = dossier_params.join(nom);
        let lignes = lire_parquet(&chemin)?;
        Parametres::depuis_lignes(&lignes).map_err(|e| avec_fichier(e, &chemin))
    };
    let chemin_allometrie = dossier_params.join("allometry.parquet");
    let allometrie = Parametres::depuis_lignes(&lire_allometrie(&chemin_allometrie)?)
        .map_err(|e| avec_fichier(e, &chemin_allometrie))?;
    Ok(JeuxDeParametres {
        croissance: dynamique("growth.parquet")?,
        mortalite: dynamique("mortality.parquet")?,
        recrutement: dynamique("recruitment.parquet")?,
        courbe_hauteur: dynamique("height_curve.parquet")?,
        allometrie,
    })
}

fn avec_fichier(erreur: Erreur, chemin: &Path) -> Erreur {
    Erreur {
        code: erreur.code,
        message: format!("{} : {}", chemin.display(), erreur.message),
    }
}

/// Les essences distinctes des arbres, triées.
pub fn essences_des_arbres(arbres: &[ArbreBrut]) -> Vec<String> {
    let mut essences: Vec<String> = arbres.iter().map(|a| a.species.clone()).collect();
    essences.sort();
    essences.dedup();
    essences
}

/// Vérifie que chaque essence a ses paramètres de croissance, de mortalité, de hauteur relative,
/// de courbe de hauteur (Chapman-Richards ou Korf), `hcb` et `cw` (essence, puis groupe, puis
/// `toutes_essences`). Code 2 pour la première essence qui manque, avec le modèle.
///
/// Le recrutement n'est pas vérifié ici : il porte sur des essences candidates, pas sur celles
/// des arbres (pas de recrutement, pas de recrue ; voir le pas annuel, mission 037).
pub fn verifier_parametres_des_essences(
    essences: &[String],
    jeux: &JeuxDeParametres,
    referentiel: &Referentiel,
) -> Result<(), Erreur> {
    for essence in essences {
        jeux.croissance.chercher("growth_gam", essence, referentiel)?;
        jeux.mortalite.chercher("mortality_gam", essence, referentiel)?;
        jeux.courbe_hauteur.chercher("relative_height_gam", essence, referentiel)?;
        let chapman = jeux.courbe_hauteur.chercher("chapman_richards", essence, referentiel);
        if chapman.is_err() {
            // Pas de Chapman-Richards : il faut au moins Korf (hêtre 09, décision Q1).
            jeux.courbe_hauteur.chercher("korf", essence, referentiel)?;
        }
        let hcb = jeux.allometrie.chercher("hcb", essence, referentiel)?.0;
        for terme in ["CR_a", "CR_b", "CR_min", "CR_max"] {
            hcb.scalaire(terme)?;
        }
        let cw = jeux.allometrie.chercher("cw", essence, referentiel)?.0;
        for terme in ["R_a", "R_b"] {
            cw.scalaire(terme)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------
// cohorts_init (niveau SER)

/// Les colonnes de `cohorts_init.parquet` (contrat `prepare.cohorts_init`).
pub const COLONNES_COHORTES: [&str; 5] = ["cell_id", "species", "d_class", "stems_ha", "source"];

/// Lignes par lot de lecture de `cohorts_init` (réglage de calcul : la mémoire de lecture reste
/// bornée quelle que soit la taille de la SER).
pub const LIGNES_PAR_LOT_COHORTES: usize = 16_384;

/// Valeur de départ d'une densité avant la lecture de `cohorts_init` : « aucune ligne lue ». Elle
/// sert à reconnaître un doublon ; une classe restée sans ligne vaut 0 après la lecture.
pub const ABSENTE: f32 = -1.0;

fn lecteur_cohortes(
    chemin: &Path,
    colonnes: &[&str],
) -> Result<parquet::arrow::arrow_reader::ParquetRecordBatchReader, Erreur> {
    let nom = chemin.display().to_string();
    let fichier = File::open(chemin).map_err(|e| {
        Erreur::entree_refusee(format!(
            "{nom} : lecture impossible ({e}) ; le niveau SER part des cohortes initiales (contrat prepare.cohorts_init)"
        ))
    })?;
    let constructeur = ParquetRecordBatchReaderBuilder::try_new(fichier)
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?;
    verifier_colonnes_schema(constructeur.schema(), &COLONNES_COHORTES, &nom, "prepare.cohorts_init")?;
    let mut rangs: Vec<usize> = Vec::new();
    for colonne in colonnes {
        match constructeur.schema().index_of(colonne) {
            Ok(rang) => rangs.push(rang),
            Err(_) => {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : colonne « {colonne} » absente (contrat prepare.cohorts_init)"
                )))
            }
        }
    }
    let masque = ProjectionMask::roots(constructeur.parquet_schema(), rangs);
    constructeur
        .with_projection(masque)
        .with_batch_size(LIGNES_PAR_LOT_COHORTES)
        .build()
        .map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))
}

fn colonne_entiere(lot: &RecordBatch, colonne: &str, nom: &str) -> Result<Vec<Option<i64>>, Erreur> {
    let rang = lot
        .schema()
        .index_of(colonne)
        .map_err(|_| Erreur::entree_refusee(format!("{nom} : colonne « {colonne} » absente")))?;
    let tableau = lot.column(rang);
    let mut valeurs: Vec<Option<i64>> = Vec::with_capacity(tableau.len());
    if let Some(entiers) = tableau.as_any().downcast_ref::<Int64Array>() {
        for i in 0..entiers.len() {
            valeurs.push(if entiers.is_null(i) { None } else { Some(entiers.value(i)) });
        }
    } else if let Some(entiers) = tableau.as_any().downcast_ref::<Int32Array>() {
        for i in 0..entiers.len() {
            valeurs.push(if entiers.is_null(i) { None } else { Some(i64::from(entiers.value(i))) });
        }
    } else {
        return Err(type_refuse(colonne, nom, "entier (Int64 ou Int32)", tableau.data_type()));
    }
    Ok(valeurs)
}

fn colonne_nombre(lot: &RecordBatch, colonne: &str, nom: &str) -> Result<Vec<Option<f64>>, Erreur> {
    let rang = lot
        .schema()
        .index_of(colonne)
        .map_err(|_| Erreur::entree_refusee(format!("{nom} : colonne « {colonne} » absente")))?;
    let tableau = lot.column(rang);
    if let Some(reels) = tableau.as_any().downcast_ref::<Float32Array>() {
        let mut valeurs: Vec<Option<f64>> = Vec::with_capacity(reels.len());
        for i in 0..reels.len() {
            valeurs.push(if reels.is_null(i) { None } else { Some(f64::from(reels.value(i))) });
        }
        return Ok(valeurs);
    }
    colonne_reel(lot, colonne, nom)
}

/// Première passe sur `cohorts_init.parquet` : ses essences distinctes, triées. Code 2 si le
/// fichier est absent ou hors contrat (colonnes), si une essence est vide, hors motif ou absente
/// de `contracts/species.csv`.
pub fn essences_des_cohortes(chemin: &Path, referentiel: &Referentiel) -> Result<Vec<String>, Erreur> {
    let nom = chemin.display().to_string();
    if !chemin.is_file() {
        return Err(Erreur::entree_refusee(format!(
            "{nom} absent : le niveau SER part des cohortes initiales (contrat prepare.cohorts_init, écrit par \
             prepare ou par le générateur de SER fictive) ; aucune valeur par défaut"
        )));
    }
    let mut essences: Vec<String> = Vec::new();
    for lot in lecteur_cohortes(chemin, &["species"])? {
        let lot = lot.map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?;
        let especes = colonne_texte(&lot, "species", &nom)?;
        for (i, espece) in especes.iter().enumerate() {
            let code = match espece {
                Some(code) if !code.is_empty() => code,
                _ => return Err(vide("species", &nom, i)),
            };
            if essences.last() != Some(code) && !essences.contains(code) {
                essences.push(code.clone());
            }
        }
    }
    essences.sort();
    for code in &essences {
        crate::alea::packer_essence(code).map_err(|e| {
            Erreur::entree_refusee(format!("{nom} : essence « {code} » refusée : {}", e.message))
        })?;
        if referentiel.groupe(code).is_none() {
            return Err(Erreur::entree_refusee(format!(
                "{nom} : essence « {code} » absente de contracts/species.csv (hors référentiel) : ni groupe ni \
                 paramètres"
            )));
        }
    }
    Ok(essences)
}

/// Seconde passe sur `cohorts_init.parquet` : range chaque densité dans `tiges` (rangé
/// `(rang forestier × S + essence) × K + classe`, S = `essences.len()`, préparé à [`ABSENTE`]),
/// puis met à 0 les classes sans ligne. Rend le nombre de lignes lues.
///
/// Code 2 : colonne hors contrat, valeur vide, `cell_id` négatif ou hors de la grille, cellule
/// non forestière, essence hors des essences du moteur, `d_class` hors de 0 à K − 1, tiges non
/// finies ou négatives, source vide, doublon (cellule, essence, classe).
pub fn lire_cohortes(
    chemin: &Path,
    grille: &Grille,
    foret: &IndexForet,
    essences: &[String],
    classes: usize,
    tiges: &mut [f32],
) -> Result<u64, Erreur> {
    lire_cohortes_filtrees(chemin, grille, foret, essences, classes, tiges, None)
}

/// Les cellules forestières d'une fenêtre : `cellule globale → rang dans la fenêtre`. Sert à lire les cohortes de t0 par dalles.
pub type RangsDeLaFenetre = HashMap<usize, usize>;

/// Comme [`lire_cohortes`], mais avec `fenetre` : seules les lignes des cellules de la fenêtre sont rangées dans `tiges`
/// (de taille nombre de cellules forestières de la fenêtre × S × K, rangées par rang **dans la fenêtre**). Le fichier est
/// quand même contrôlé en entier, avec les mêmes refus que [`lire_cohortes`] (cellule hors forêt, essence, classe, valeur,
/// source) ; un doublon n'est vu que dans la fenêtre qui porte sa cellule.
pub fn lire_cohortes_filtrees(
    chemin: &Path,
    grille: &Grille,
    foret: &IndexForet,
    essences: &[String],
    classes: usize,
    tiges: &mut [f32],
    fenetre: Option<&RangsDeLaFenetre>,
) -> Result<u64, Erreur> {
    let nom = chemin.display().to_string();
    let n = grille.nombre_cellules() as i64;
    let s = essences.len();
    let attendu = match fenetre {
        Some(rangs) => rangs.len(),
        None => foret.nombre(),
    };
    if tiges.len() != attendu * s * classes {
        return Err(Erreur::interne(format!(
            "{nom} : état de {} valeurs pour {} cellules forestières, {s} essences et {classes} classes",
            tiges.len(),
            foret.nombre()
        )));
    }
    let mut lignes: u64 = 0;
    for lot in lecteur_cohortes(chemin, &COLONNES_COHORTES)? {
        let lot = lot.map_err(|e| Erreur::entree_refusee(format!("{nom} : Parquet illisible ({e})")))?;
        let cell_id = colonne_entiere(&lot, "cell_id", &nom)?;
        let especes = colonne_texte(&lot, "species", &nom)?;
        let d_class = colonne_entiere(&lot, "d_class", &nom)?;
        let stems = colonne_nombre(&lot, "stems_ha", &nom)?;
        let source = colonne_texte(&lot, "source", &nom)?;
        for i in 0..lot.num_rows() {
            let ligne = lignes + i as u64 + 1;
            let cellule = cell_id[i].ok_or_else(|| vide("cell_id", &nom, i))?;
            if cellule < 0 || cellule >= n {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {ligne} : cell_id {cellule} hors de la grille ({n} cellules, rangs 0 à {})",
                    n - 1
                )));
            }
            let rang = match foret.rang(cellule as usize) {
                Some(rang) => rang,
                None => {
                    return Err(Erreur::entree_refusee(format!(
                        "{nom}, ligne {ligne} : cell_id {cellule} hors forêt (forest_mask.tif ou grid.tif) : \
                         seules les cellules forestières ont des cohortes"
                    )))
                }
            };
            let code = match &especes[i] {
                Some(code) if !code.is_empty() => code,
                _ => return Err(vide("species", &nom, i)),
            };
            let espece = match essences.binary_search(code) {
                Ok(espece) => espece,
                Err(_) => {
                    return Err(Erreur::entree_refusee(format!(
                        "{nom}, ligne {ligne} : essence « {code} » hors des essences préparées"
                    )))
                }
            };
            let classe = d_class[i].ok_or_else(|| vide("d_class", &nom, i))?;
            if classe < 0 || classe >= classes as i64 {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {ligne} : d_class {classe} hors des classes 0 à {} (simulate.ser.diameter_classes = {classes})",
                    classes - 1
                )));
            }
            let valeur = stems[i].ok_or_else(|| vide("stems_ha", &nom, i))?;
            if !valeur.is_finite() || valeur < 0.0 {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {ligne} : stems_ha = {valeur} (cellule {cellule}, essence {code}, classe {classe}) ; \
                     des tiges négatives ou non finies sont refusées"
                )));
            }
            match &source[i] {
                Some(texte) if !texte.is_empty() => {}
                _ => return Err(vide("source", &nom, i)),
            }
            let rang = match fenetre {
                Some(rangs) => match rangs.get(&(cellule as usize)) {
                    Some(r) => *r,
                    None => continue,
                },
                None => rang,
            };
            let place = (rang * s + espece) * classes + classe as usize;
            if tiges[place] != ABSENTE {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {ligne} : (cellule {cellule}, essence {code}, classe {classe}) en doublon \
                     (clé primaire du contrat prepare.cohorts_init)"
                )));
            }
            tiges[place] = valeur as f32;
        }
        lignes += lot.num_rows() as u64;
    }
    for valeur in tiges.iter_mut() {
        if *valeur == ABSENTE {
            *valeur = 0.0;
        }
    }
    Ok(lignes)
}

// ------------------------------------------------------------------------------------------
// Rasters

/// La table de `ser.tif` : valeur du raster → code de SER sous-jacente (colonne `name`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableSer {
    noms: HashMap<u32, String>,
}

impl TableSer {
    /// Lit le texte de `ser.csv` (colonnes `value`, `name`, `alluvium_code`).
    /// Code 2 : colonne absente, valeur non entière, `name` vide, valeur en double.
    pub fn depuis_texte(texte: &str, nom: &str) -> Result<TableSer, Erreur> {
        let mut lignes = texte.lines();
        let entete = match lignes.next() {
            Some(ligne) => champs_csv(ligne),
            None => return Err(Erreur::entree_refusee(format!("{nom} : fichier vide"))),
        };
        let rang_valeur = entete.iter().position(|c| c == "value").ok_or_else(|| {
            Erreur::entree_refusee(format!("{nom} : colonne « value » absente"))
        })?;
        let rang_nom = entete.iter().position(|c| c == "name").ok_or_else(|| {
            Erreur::entree_refusee(format!("{nom} : colonne « name » absente"))
        })?;
        let mut noms: HashMap<u32, String> = HashMap::new();
        for (i, ligne) in lignes.enumerate() {
            if ligne.trim().is_empty() {
                continue;
            }
            let champs = champs_csv(ligne);
            if champs.len() <= rang_valeur.max(rang_nom) {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {} : trop peu de champs",
                    i + 2
                )));
            }
            let valeur: u32 = champs[rang_valeur].trim().parse().map_err(|_| {
                Erreur::entree_refusee(format!(
                    "{nom}, ligne {} : value « {} » n'est pas un entier",
                    i + 2,
                    champs[rang_valeur]
                ))
            })?;
            if champs[rang_nom].is_empty() {
                return Err(Erreur::entree_refusee(format!(
                    "{nom}, ligne {} : name vide",
                    i + 2
                )));
            }
            if noms.insert(valeur, champs[rang_nom].clone()).is_some() {
                return Err(Erreur::entree_refusee(format!(
                    "{nom} : value {valeur} en double"
                )));
            }
        }
        Ok(TableSer { noms })
    }

    /// Lit un fichier `ser.csv`.
    pub fn lire(chemin: &Path) -> Result<TableSer, Erreur> {
        let nom = chemin.display().to_string();
        let texte = std::fs::read_to_string(chemin)
            .map_err(|e| Erreur::entree_refusee(format!("{nom} : lecture impossible ({e})")))?;
        TableSer::depuis_texte(&texte, &nom)
    }

    /// Le code de SER d'une valeur du raster.
    pub fn nom(&self, valeur: u32) -> Option<&str> {
        self.noms.get(&valeur).map(|n| n.as_str())
    }
}

/// Découpe une ligne CSV : champs séparés par des virgules, guillemets doubles retirés
/// (aucune virgule dans un champ guillemeté dans nos tables).
fn champs_csv(ligne: &str) -> Vec<String> {
    ligne
        .split(',')
        .map(|c| c.trim().trim_matches('"').to_string())
        .collect()
}

/// Les couches de la station et de la hauteur, une valeur par cellule (ordre de `cell_id`).
#[derive(Debug, Clone, PartialEq)]
pub struct Couches {
    /// Hauteur dominante de la cellule à la date de vol, en m (`h0.tif`).
    pub h0: Vec<f32>,
    /// Date de vol, en jours depuis le 1970-01-01 (`chm_date.tif`).
    pub chm_date: Vec<f32>,
    /// Plafond de hauteur de la station, en m (`site_potential.tif`).
    pub h_pot: Vec<f32>,
    /// Gradient trophique (`station_gradients.tif`, bande 1).
    pub trophic: Vec<f32>,
    /// Gradient hydrique (bande 2).
    pub hydric: Vec<f32>,
    /// Gradient bioclimatique (bande 3).
    pub bioclim: Vec<f32>,
    /// Valeur de `ser.tif` par cellule.
    pub ser: Vec<u32>,
    /// La table des valeurs de `ser.tif`.
    pub table_ser: TableSer,
}

impl Couches {
    /// Le code de SER d'une cellule (`name` de `ser.csv`).
    pub fn code_ser(&self, cell_id: u64) -> Option<&str> {
        self.table_ser.nom(self.ser[cell_id as usize])
    }
}

/// Ce que le contrôle d'un raster rend : ses bandes, et les cellules **non forestières** qui y sont
/// sans donnée (mission 107).
struct BandesControlees {
    bandes: Vec<Vec<f32>>,
    /// Vrai pour chaque cellule non forestière de la grille sans donnée (ou non finie) dans au moins
    /// une bande.
    sans_donnee_hors_foret: Vec<bool>,
}

/// Contrôle un raster (alignement sur la grille, nombre de bandes) et rend ses bandes.
///
/// Règle du « sans donnée » (mission 107) : dans une cellule **forestière** de la grille, un « sans
/// donnée » ou une valeur non finie est refusé (code 2, nombre de cellules et première cellule) ;
/// dans une cellule **non forestière**, il est accepté, la cellule est marquée dans
/// `sans_donnee_hors_foret` et sa valeur n'est jamais lue ensuite (voir [`assembler_couches`]).
/// `foret` : une valeur par cellule de la grille, vrai si `forest_mask.tif` y vaut 1.
fn bandes_controlees(
    grille: &Grille,
    foret: &[bool],
    raster: Raster,
    nom: &str,
    bandes_attendues: usize,
) -> Result<BandesControlees, Erreur> {
    grille.verifier_alignement(&raster, nom)?;
    if raster.bandes.len() != bandes_attendues {
        return Err(Erreur::entree_refusee(format!(
            "{nom} : {} bande(s) au lieu de {bandes_attendues}",
            raster.bandes.len()
        )));
    }
    let mut sans_donnee_hors_foret = vec![false; grille.nombre_cellules()];
    for (numero, bande) in raster.bandes.iter().enumerate() {
        let mut manquantes: u64 = 0;
        let mut premiere: Option<usize> = None;
        for (cellule, valeur) in bande.iter().enumerate() {
            if !grille.valide[cellule] || !(raster.est_nodata(*valeur) || !valeur.is_finite()) {
                continue;
            }
            if foret[cellule] {
                manquantes += 1;
                if premiere.is_none() {
                    premiere = Some(cellule);
                }
            } else {
                sans_donnee_hors_foret[cellule] = true;
            }
        }
        if let Some(cellule) = premiere {
            return Err(Erreur::entree_refusee(format!(
                "{nom} : bande {} : {manquantes} cellule(s) de la grille sans donnée (première : cell_id {cellule}) ; rien n'est deviné",
                numero + 1
            )));
        }
    }
    Ok(BandesControlees {
        bandes: raster.bandes,
        sans_donnee_hors_foret,
    })
}

/// Les cellules non forestières sans donnée (mission 107) ; toutes les cellules non forestières sont
/// de toute façon retirées de la grille simulée (mission 108, [`preparer_couches`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HorsForetSansDonnee {
    /// Vrai pour chaque cellule non forestière sans donnée dans au moins un raster.
    pub cellules: Vec<bool>,
    /// Pour chaque fichier, le nombre de cellules non forestières sans donnée (dans l'ordre h0,
    /// chm_date, site_potential, station_gradients, ser).
    pub par_fichier: Vec<(String, u64)>,
}

impl HorsForetSansDonnee {
    /// Le nombre de cellules non forestières sans donnée dans au moins un raster.
    pub fn nombre(&self) -> u64 {
        self.cellules.iter().filter(|c| **c).count() as u64
    }

    /// La ligne du journal : `retirees` cellules non forestières retirées de la grille simulée,
    /// dont `nombre()` sans donnée, avec le compte par fichier.
    pub fn ligne_du_journal(&self, retirees: u64) -> String {
        let comptes: Vec<String> = self
            .par_fichier
            .iter()
            .map(|(nom, nombre)| format!("{nom} {nombre}"))
            .collect();
        format!(
            "[simulate] cellules non forestières retirées de la grille simulée : {retirees}, dont {} sans donnée ({})",
            self.nombre(),
            comptes.join(", ")
        )
    }
}

/// Les rasters lus de `prepare`, avant contrôle.
pub struct Rasters {
    pub h0: Raster,
    pub chm_date: Raster,
    pub site_potential: Raster,
    pub station_gradients: Raster,
    pub ser: Raster,
}

/// Contrôle l'alignement et la complétude des rasters et en tire les couches par cellule.
///
/// `foret` : une valeur par cellule de la grille, vrai si `forest_mask.tif` y vaut 1.
///
/// Code 2 : raster non aligné sur `grid.tif`, mauvais nombre de bandes, cellule **forestière** sans
/// donnée, valeur de `ser.tif` absente de `ser.csv` ou non entière.
///
/// Une cellule non forestière sans donnée (mission 107) est acceptée : ses valeurs, dont aucune ne
/// doit être lue, restent telles quelles dans les couches (SER : 0), et elle est rendue dans
/// [`HorsForetSansDonnee`] pour que l'appelant la retire de la grille simulée.
pub fn assembler_couches(
    grille: &Grille,
    foret: &[bool],
    rasters: Rasters,
    table_ser: TableSer,
) -> Result<(Couches, HorsForetSansDonnee), Erreur> {
    let h0 = bandes_controlees(grille, foret, rasters.h0, "h0.tif", 1)?;
    let chm_date = bandes_controlees(grille, foret, rasters.chm_date, "chm_date.tif", 1)?;
    let h_pot = bandes_controlees(grille, foret, rasters.site_potential, "site_potential.tif", 1)?;
    let gradients = bandes_controlees(grille, foret, rasters.station_gradients, "station_gradients.tif", 3)?;
    let ser_controle = bandes_controlees(grille, foret, rasters.ser, "ser.tif", 1)?;

    let fichiers: [(&str, &BandesControlees); 5] = [
        ("h0.tif", &h0),
        ("chm_date.tif", &chm_date),
        ("site_potential.tif", &h_pot),
        ("station_gradients.tif", &gradients),
        ("ser.tif", &ser_controle),
    ];
    let mut hors_foret = HorsForetSansDonnee {
        cellules: vec![false; grille.nombre_cellules()],
        par_fichier: Vec::new(),
    };
    for (nom, controle) in fichiers {
        let mut nombre: u64 = 0;
        for (cellule, manque) in controle.sans_donnee_hors_foret.iter().enumerate() {
            if *manque {
                nombre += 1;
                hors_foret.cellules[cellule] = true;
            }
        }
        hors_foret.par_fichier.push((nom.to_string(), nombre));
    }

    let ser_sans_donnee = ser_controle.sans_donnee_hors_foret;
    let mut ser_bandes = ser_controle.bandes;
    let mut h0 = h0.bandes;
    let mut chm_date = chm_date.bandes;
    let mut h_pot = h_pot.bandes;
    let mut gradients = gradients.bandes;
    let ser_flottants = ser_bandes.remove(0);
    let mut ser: Vec<u32> = Vec::with_capacity(ser_flottants.len());
    for (cellule, valeur) in ser_flottants.iter().enumerate() {
        if !grille.valide[cellule] || ser_sans_donnee[cellule] {
            ser.push(0);
            continue;
        }
        if valeur.fract() != 0.0 || *valeur < 0.0 {
            return Err(Erreur::entree_refusee(format!(
                "ser.tif : valeur {valeur} non entière à la cellule {cellule}"
            )));
        }
        let entier = *valeur as u32;
        if table_ser.nom(entier).is_none() {
            return Err(Erreur::entree_refusee(format!(
                "ser.tif : valeur {entier} (cellule {cellule}) absente de ser.csv"
            )));
        }
        ser.push(entier);
    }
    // Les bandes de station_gradients sont dans l'ordre du contrat : trophic, hydric, bioclim.
    let bioclim = gradients.remove(2);
    let hydric = gradients.remove(1);
    let trophic = gradients.remove(0);
    let couches = Couches {
        h0: h0.remove(0),
        chm_date: chm_date.remove(0),
        h_pot: h_pot.remove(0),
        trophic,
        hydric,
        bioclim,
        ser,
        table_ser,
    };
    Ok((couches, hors_foret))
}

/// Assemble les couches (voir [`assembler_couches`]) puis retire de la grille simulée **toute**
/// cellule non forestière de `forest_mask.tif`, qu'elle ait ses données ou non (décision de Pascal
/// du 30/11/2026, mission 108 ; la mission 107 ne retirait que celles sans donnée) : `grille.valide`
/// y passe à faux, donc aucune de leurs valeurs n'est lue, aucun arbre n'y est accepté
/// ([`Grille::cellule_de`]) et elles sortent en NaN ([`crate::sorties::cellules_depuis`]).
/// Une cellule forestière sans donnée reste refusée (voir [`assembler_couches`]).
///
/// Rend les couches et la ligne du journal : « non forestières retirées : N, dont M sans donnée
/// (par fichier) ».
pub fn preparer_couches(
    grille: &mut Grille,
    foret: &[bool],
    rasters: Rasters,
    table_ser: TableSer,
) -> Result<(Couches, String), Erreur> {
    let (couches, hors_foret) = assembler_couches(grille, foret, rasters, table_ser)?;
    let mut retirees: u64 = 0;
    for cellule in 0..grille.nombre_cellules() {
        if grille.valide[cellule] && !foret[cellule] {
            grille.valide[cellule] = false;
            retirees += 1;
        }
    }
    Ok((couches, hors_foret.ligne_du_journal(retirees)))
}

// ------------------------------------------------------------------------------------------
// Tout ensemble

/// Toutes les entrées de `simulate`, lues et contrôlées.
#[derive(Debug, Clone, PartialEq)]
pub struct Entrees {
    pub reglages: ReglagesSimulate,
    pub grille: Grille,
    pub couches: Couches,
    pub referentiel: Referentiel,
    pub parametres: JeuxDeParametres,
    /// L'état initial : arbres triés par `tree_id`, numérotés, chacun dans sa cellule.
    pub arbres: EtatArbres,
    /// Le mode de recrutement (`simulate.recruitment`, M5a).
    pub recrutement: ModeRecrutement,
    /// Les lignes de `params/regeneration.parquet` (mode `cohorts` ; vide en `ifn_direct`).
    pub regeneration: Vec<LigneRegeneration>,
    /// Niveau SER : réglages, cellules forestières et essences de `cohorts_init` (`None` au massif,
    /// où `arbres` porte l'état ; au niveau SER, `arbres` est vide).
    pub ser: Option<EntreesSer>,
    /// Côté des dalles de la convolution des graines (`simulate.regeneration.tiling_cells`) ; `None` : un seul tenant.
    pub tuiles_cote: Option<usize>,
    /// Empreinte SHA-256 des fichiers d'entrée de la zone ([`empreinte_des_fichiers`]) : un des éléments de la clé de reprise
    /// et du catalogue partagé par SER. Vide si les entrées ne viennent pas de fichiers (essais) ou si `tiling_cells` n'est pas posé.
    pub empreinte_des_fichiers: String,
    /// Plafond de mémoire du calcul par dalles (`simulate.tiling.memory_ceiling_gb`), en octets ; `None` : pas de plafond.
    pub plafond_memoire_octets: Option<u64>,
    /// Place libre minimale du disque (octets) pour lancer un calcul par dalles : [`crate::catalogue::DISQUE_LIBRE_MINIMAL_OCTETS`]
    /// au lancement ; les essais l'abaissent.
    pub plancher_disque_octets: u64,
    /// Place libre du disque supposée (`--disque-libre`, tests) ; `None` : lue par `df`.
    pub disque_libre_simule: Option<u64>,
}

/// La clé `tiling_cells` n'a d'objet qu'en mode `cohorts` : en `ifn_direct` elle est ignorée. Rend le côté retenu et, quand la clé
/// est ignorée, le message à écrire sur stderr.
pub fn tuiles_retenues(tuiles_cote: Option<usize>, recrutement: &ModeRecrutement) -> (Option<usize>, Option<String>) {
    match (tuiles_cote, recrutement) {
        (Some(cote), ModeRecrutement::IfnDirect) => (
            None,
            Some(format!(
                "[simulate] simulate.regeneration.tiling_cells = {cote} ignoré : le mode ifn_direct ne disperse pas de graines \
                 (la clé ne sert qu'en mode cohorts)"
            )),
        ),
        (cote, _) => (cote, None),
    }
}

/// Empreinte SHA-256 (hexadécimal) des fichiers d'entrée d'une zone : les fichiers du dossier (`*.tif`, `*.csv`, `*.yml`,
/// `cohorts_init.parquet`) puis ceux de `params/` et de `trees_init/`, pris dans l'ordre des noms, chacun par son nom relatif et
/// son contenu (lu en flux). Les sorties (`sim*`) et les données brutes (`ifn/`) n'y entrent pas. Une entrée modifiée change l'empreinte.
pub fn empreinte_des_fichiers(dossier_zone: &Path) -> Result<String, Erreur> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut fichiers: Vec<PathBuf> = Vec::new();
    let lire = |d: &Path| -> Result<Vec<PathBuf>, Erreur> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d)
            .map_err(|e| Erreur::entree_refusee(format!("{} : {e}", d.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file())
            .collect();
        v.sort();
        Ok(v)
    };
    for p in lire(dossier_zone)? {
        let nom = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if matches!(ext, "tif" | "csv" | "yml") || nom == "cohorts_init.parquet" {
            fichiers.push(p);
        }
    }
    for sous in ["params", "trees_init"] {
        let d = dossier_zone.join(sous);
        if d.is_dir() {
            fichiers.extend(lire(&d)?);
        }
    }
    let mut hache = Sha256::new();
    let mut tampon = vec![0_u8; 1 << 20];
    for p in &fichiers {
        let relatif = p.strip_prefix(dossier_zone).unwrap_or(p).display().to_string();
        hache.update(relatif.as_bytes());
        hache.update([0_u8]);
        let mut f = File::open(p).map_err(|e| Erreur::entree_refusee(format!("{} : {e}", p.display())))?;
        loop {
            let n = f.read(&mut tampon).map_err(|e| Erreur::entree_refusee(format!("{} : {e}", p.display())))?;
            if n == 0 {
                break;
            }
            hache.update(&tampon[..n]);
        }
        hache.update([0_u8]);
    }
    let mut texte = String::with_capacity(64);
    for octet in hache.finalize().iter() {
        texte.push_str(&format!("{octet:02x}"));
    }
    Ok(texte)
}

impl Entrees {
    /// Lit et contrôle tout.
    ///
    /// - `chemin_config` : `config.yml` ;
    /// - `dossier_zone` : le dossier de la zone (`data/<zone>/`), qui contient `grid.tif`,
    ///   `h0.tif`… `trees_init/` et `params/` ;
    /// - `chemin_especes` : `contracts/species.csv`.
    ///
    /// Code 2 pour toute entrée absente, hors contrat, non alignée ou incohérente.
    pub fn charger(
        chemin_config: &Path,
        dossier_zone: &Path,
        chemin_especes: &Path,
    ) -> Result<Entrees, Erreur> {
        let config = config::lire(chemin_config).map_err(Erreur::entree_refusee)?;
        config.verifier_crs()?;
        let reglages = config.reglages_simulate()?;
        let recrutement = config.recrutement()?;

        let raster_grille = geotiff::lire(&dossier_zone.join("grid.tif"))?;
        let mut grille = Grille::depuis_raster(
            &raster_grille,
            "grid.tif",
            f64::from(config.grid.resolution_m),
        )?;
        let lire_raster = |nom: &str| -> Result<Raster, Erreur> {
            Ok(geotiff::lire(&dossier_zone.join(nom))?)
        };
        // Le masque forestier dit où un « sans donnée » est refusé (cellule forestière) ou accepté
        // (cellule non forestière, mission 107). Au niveau SER il est obligatoire. Au niveau massif,
        // son absence (entrées figées d'avant la mission 107) est dite sur le journal et rend toute
        // la grille forestière : aucun « sans donnée » n'est alors accepté, comme avant.
        let chemin_masque = dossier_zone.join("forest_mask.tif");
        let foret: Option<IndexForet> =
            if chemin_masque.exists() || reglages.niveau == NiveauSimulation::Ser {
                let masque = lire_raster("forest_mask.tif")?;
                Some(IndexForet::depuis_masque(&grille, &masque)?)
            } else {
                eprintln!(
                    "[simulate] forest_mask.tif absent : toute la grille est traitée comme forestière, aucun « sans donnée » n'est accepté"
                );
                None
            };
        let est_foret: Vec<bool> = match &foret {
            Some(index) => (0..grille.nombre_cellules())
                .map(|cellule| index.rang(cellule).is_some())
                .collect(),
            None => vec![true; grille.nombre_cellules()],
        };
        let rasters = Rasters {
            h0: lire_raster("h0.tif")?,
            chm_date: lire_raster("chm_date.tif")?,
            site_potential: lire_raster("site_potential.tif")?,
            station_gradients: lire_raster("station_gradients.tif")?,
            ser: lire_raster("ser.tif")?,
        };
        let table_ser = TableSer::lire(&dossier_zone.join("ser.csv"))?;
        let (couches, ligne_du_journal) =
            preparer_couches(&mut grille, &est_foret, rasters, table_ser)?;
        eprintln!("{ligne_du_journal}");

        let referentiel = Referentiel::lire(chemin_especes)?;
        let parametres = lire_parametres(&dossier_zone.join("params"))?;
        let tuiles_cote = config
            .simulate
            .as_ref()
            .and_then(|reglages| reglages.regeneration.as_ref())
            .and_then(|bloc| bloc.tiling_cells)
            .map(|cote| cote as usize);
        // La convolution des graines n'existe qu'en mode `cohorts` : en `ifn_direct`, la clé n'a pas d'objet. On le dit.
        let (tuiles_cote, avertissement) = tuiles_retenues(tuiles_cote, &recrutement);
        if let Some(message) = avertissement {
            eprintln!("{message}");
        }
        let plafond_memoire_octets = match config
            .simulate
            .as_ref()
            .and_then(|reglages| reglages.tiling.as_ref())
            .and_then(|bloc| bloc.memory_ceiling_gb)
        {
            Some(go) if go.is_finite() && go > 0.0 => Some((go * 1e9) as u64),
            Some(go) => {
                return Err(Erreur::entree_refusee(format!(
                    "config.yml : simulate.tiling.memory_ceiling_gb = {go} : un plafond de mémoire strictement positif est attendu"
                )))
            }
            None => None,
        };
        let regeneration = match recrutement {
            ModeRecrutement::IfnDirect => Vec::new(),
            ModeRecrutement::Cohortes(_) => {
                lire_regeneration(&dossier_zone.join("params").join("regeneration.parquet"))?
            }
        };

        let (arbres, ser) = match reglages.niveau {
            NiveauSimulation::Massif => {
                let brutes = lire_arbres(&dossier_zone.join("trees_init"))?;
                verifier_parametres_des_essences(&essences_des_arbres(&brutes), &parametres, &referentiel)?;
                let affectes = affecter_aux_cellules(&grille, brutes)?;
                (EtatArbres::depuis_initiaux(affectes)?, None)
            }
            NiveauSimulation::Ser => {
                let reglages_ser = config.reglages_ser()?;
                let foret = match foret {
                    Some(index) => index,
                    None => {
                        return Err(Erreur::interne(
                            "niveau SER sans index forestier".to_string(),
                        ))
                    }
                };
                let chemin_cohortes = dossier_zone.join("cohorts_init.parquet");
                let essences = essences_des_cohortes(&chemin_cohortes, &referentiel)?;
                verifier_parametres_des_essences(&essences, &parametres, &referentiel)?;
                let donnees = EntreesSer {
                    reglages: reglages_ser,
                    foret,
                    chemin_cohortes,
                    essences,
                };
                (EtatArbres::vide(), Some(donnees))
            }
        };

        Ok(Entrees {
            reglages,
            grille,
            couches,
            referentiel,
            parametres,
            arbres,
            recrutement,
            regeneration,
            ser,
            tuiles_cote,
            // Calculée seulement quand `tiling_cells` sert (clé de reprise) : elle relit tous les fichiers d'entrée.
            empreinte_des_fichiers: if tuiles_cote.is_some() { empreinte_des_fichiers(dossier_zone)? } else { String::new() },
            plafond_memoire_octets,
            plancher_disque_octets: crate::catalogue::DISQUE_LIBRE_MINIMAL_OCTETS,
            disque_libre_simule: None,
        })
    }
}
