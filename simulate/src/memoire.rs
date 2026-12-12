//! Mémoire : estimation avant le premier pas, comparaison à `MemAvailable`, réservations sans
//! arrêt brutal (spec §6, « Codes de sortie » ; plan M3a, T3).
//!
//! Étape du BRIEF codée ici : BRIEF §13 (rejouable sur un portable) et spec §6 : « avant le
//! premier pas, le moteur estime la mémoire nécessaire et la compare à `MemAvailable`. Le noyau
//! Linux tue un programme qui sur-alloue (code 137) : le moteur doit donc refuser avant. »
//!
//! - [`lire_mem_available`] lit la ligne `MemAvailable:` de `/proc/meminfo` (en kio, rendue en
//!   octets) ; fichier absent ou ligne introuvable : code 4, « mémoire non vérifiable », jamais
//!   une valeur devinée. L'option de test `--memoire-disponible` (mission 038) passe outre.
//! - [`estimer`] additionne : [`COPIES_ETAT`] copies de l'état des arbres (l'état figé au
//!   1er janvier et ses mises à jour, plan M3a) au plus grand nombre d'arbres attendu, chaque
//!   arbre comptant [`crate::etat::OCTETS_FIXES_PAR_ARBRE`] plus le texte de ses chaînes ; les
//!   valeurs des rasters en f32 ; et les octets supplémentaires déclarés par l'appelant.
//!   C'est une estimation, à mesurer contre la mémoire résidente en M5 (spec §11 : à moins de
//!   10 %).
//! - [`verifier`] refuse (code 4) si l'estimation dépasse [`MARGE`] × `MemAvailable`
//!   (T3 : 0,9), calcul en entiers, sans arrondi flottant.
//! - [`erreur_allocation`] et [`reserver_f64`] : un `try_reserve_exact` qui échoue donne le
//!   code 4 avec un message en français.
//! - [`estimer_ser`] : l'estimation du **niveau SER** (mission 063, plan m5a, T7), une formule
//!   fermée, voir sa documentation : une part fixe du programme **mesurée** ([`PART_FIXE_SER`]),
//!   l'état qui dure toute l'exécution, et le plus grand des besoins passagers (le pas annuel,
//!   l'écriture d'un fichier, la lecture des cohortes). Critère de M5a (spec §11, décision de
//!   Pascal Q5) : à moins de 10 % de la mémoire résidente mesurée hors du moteur.
//!
//! Règle de lisibilité (CLAUDE.md) : fonctions libres et une structure concrète, sans macro
//! maison ni générique.

use std::path::Path;

use crate::erreurs::Erreur;
use crate::etat::OCTETS_FIXES_PAR_ARBRE;

/// Part de `MemAvailable` que l'estimation peut occuper : 9 dixièmes (T3).
pub const MARGE_DIXIEMES: u64 = 9;
/// La même marge, pour l'affichage.
pub const MARGE: f64 = 0.9;
/// Copies de l'état des arbres présentes en même temps : l'état figé et ses mises à jour.
pub const COPIES_ETAT: u64 = 2;
/// Octets d'une valeur de raster (f32, lecteur GeoTIFF).
pub const OCTETS_PAR_VALEUR_RASTER: u64 = 4;
/// Le fichier lu par défaut sous Linux.
pub const MEMINFO: &str = "/proc/meminfo";

/// Ce qu'il faut savoir pour estimer la mémoire d'une simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Besoin {
    /// Le plus grand nombre d'arbres présents en même temps dans l'état.
    pub arbres_max: u64,
    /// Octets de texte par arbre (`tree_id` et code d'essence), mesurés sur l'état initial.
    pub octets_texte_par_arbre: u64,
    /// Nombre de valeurs de rasters gardées en mémoire (pixels × bandes, toutes couches).
    pub valeurs_raster: u64,
    /// Autres octets déclarés par l'appelant (cellules, sorties en cours…).
    pub octets_supplementaires: u64,
}

/// L'estimation en octets. Code 4 si le calcul dépasse 2^64 octets (besoin hors de portée).
pub fn estimer(besoin: &Besoin) -> Result<u64, Erreur> {
    let trop = || {
        Erreur::memoire_insuffisante(format!(
            "besoin de mémoire hors de portée (plus de 2^64 octets) pour {} arbres et {} valeurs de raster",
            besoin.arbres_max, besoin.valeurs_raster
        ))
    };
    let par_arbre = OCTETS_FIXES_PAR_ARBRE
        .checked_add(besoin.octets_texte_par_arbre)
        .ok_or_else(trop)?;
    let arbres = COPIES_ETAT
        .checked_mul(besoin.arbres_max)
        .and_then(|n| n.checked_mul(par_arbre))
        .ok_or_else(trop)?;
    let rasters = besoin
        .valeurs_raster
        .checked_mul(OCTETS_PAR_VALEUR_RASTER)
        .ok_or_else(trop)?;
    arbres
        .checked_add(rasters)
        .and_then(|n| n.checked_add(besoin.octets_supplementaires))
        .ok_or_else(trop)
}

/// Refuse (code 4) si `besoin` dépasse 0,9 × `disponible` (octets). À appeler avant toute écriture.
pub fn verifier(besoin: u64, disponible: u64) -> Result<(), Erreur> {
    let besoin_dixiemes = u128::from(besoin) * 10;
    let permis_dixiemes = u128::from(disponible) * u128::from(MARGE_DIXIEMES);
    if besoin_dixiemes > permis_dixiemes {
        return Err(Erreur::memoire_insuffisante(format!(
            "la simulation demanderait environ {} Mio ; disponible : {} Mio (MemAvailable), dont {} % utilisables",
            mio(besoin),
            mio(disponible),
            MARGE_DIXIEMES * 10
        )));
    }
    Ok(())
}

fn mio(octets: u64) -> u64 {
    octets / (1024 * 1024)
}

/// Lit `MemAvailable` (en octets) dans un fichier au format de `/proc/meminfo`.
/// Code 4 si le fichier est illisible ou sans ligne `MemAvailable` valide.
pub fn lire_mem_available(chemin: &Path) -> Result<u64, Erreur> {
    let texte = std::fs::read_to_string(chemin).map_err(|e| {
        Erreur::memoire_insuffisante(format!(
            "mémoire non vérifiable : {} illisible ({e})",
            chemin.display()
        ))
    })?;
    analyser_meminfo(&texte)
        .map_err(|e| Erreur::memoire_insuffisante(format!("{} : {}", chemin.display(), e.message)))
}

/// Extrait `MemAvailable` (en octets) du texte de `/proc/meminfo` (`MemAvailable:  1234 kB`).
/// Code 4 si la ligne manque ou est mal formée.
pub fn analyser_meminfo(texte: &str) -> Result<u64, Erreur> {
    for ligne in texte.lines() {
        if let Some(reste) = ligne.strip_prefix("MemAvailable:") {
            let morceaux: Vec<&str> = reste.split_whitespace().collect();
            let kio = match morceaux.as_slice() {
                [nombre, "kB"] => nombre.parse::<u64>().ok(),
                _ => None,
            };
            return match kio.and_then(|k| k.checked_mul(1024)) {
                Some(octets) => Ok(octets),
                None => Err(Erreur::memoire_insuffisante(format!(
                    "mémoire non vérifiable : ligne MemAvailable mal formée (« {} »)",
                    ligne.trim()
                ))),
            };
        }
    }
    Err(Erreur::memoire_insuffisante(
        "mémoire non vérifiable : pas de ligne MemAvailable".to_string(),
    ))
}

/// L'erreur (code 4) d'une réservation de `nombre` valeurs qui a échoué.
pub fn erreur_allocation(nombre: usize, quoi: &str) -> Erreur {
    Erreur::memoire_insuffisante(format!("impossible de réserver {nombre} valeurs ({quoi})"))
}

/// Un vecteur vide de f64 avec la place de `nombre` valeurs. Code 4 si la mémoire manque.
pub fn reserver_f64(nombre: usize, quoi: &str) -> Result<Vec<f64>, Erreur> {
    let mut vecteur: Vec<f64> = Vec::new();
    vecteur
        .try_reserve_exact(nombre)
        .map_err(|_| erreur_allocation(nombre, quoi))?;
    Ok(vecteur)
}

// ------------------------------------------------------------------------------------------
// Niveau SER (mission 063)

/// Part fixe du programme au niveau SER, en octets : la mémoire résidente maximale (`VmHWM`) d'une
/// exécution « à vide », mesurée et non devinée. Mesure du 26/11/2026 (mission 063) : SER fictive
/// de 4 × 4 cellules (`tests/m5/ser_fictive.py --n 4 --graine 1`), 1 an, binaire de
/// `cargo build --release --locked` (rustc 1.97, glibc 2.39, Linux x86_64, 4 cœurs) ; 18 exécutions
/// à 1 et à 4 fils (6 à la main, puis deux passes de `bench/m5/mesurer.sh --a-vide`) : VmHWM de
/// 9 844 à 10 436 kio ; la valeur retenue est la plus grande, 10 436 kio. Elle comprend le code du
/// programme et ses bibliothèques, la lecture de config.yml et des paramètres, les plans de FFT et
/// les fils de calcul ; ce qui grandit avec la SER est dans la formule de [`estimer_ser`]. C'est
/// une constante technique, pas écologique ; à remesurer si le programme ou sa chaîne de
/// compilation change (`bench/m5/mesurer.sh --a-vide`).
pub const PART_FIXE_SER: u64 = 10_436 * 1024;

/// Ce que l'estimation du niveau SER doit savoir (tout est connu avant la lecture des cohortes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BesoinSer {
    /// Cellules de la grille, forêt ou non (largeur × hauteur de `grid.tif`).
    pub cellules_grille: u64,
    /// Cellules forestières.
    pub cellules_foret: u64,
    /// Essences du moteur (S).
    pub especes: u64,
    /// Classes de diamètre (K).
    pub classes: u64,
    /// Somme, sur les essences candidates, de leurs classes annuelles de semis (Σ A).
    pub classes_semis: u64,
    /// Essences candidates au recrutement.
    pub candidates: u64,
    /// Valeurs réelles du tableau de la FFT (colonnes × lignes, zone tampon et rembourrage compris).
    pub valeurs_fft: u64,
    /// Valeurs complexes d'un spectre (colonnes spectrales × lignes).
    pub valeurs_spectre: u64,
    /// Lignes au plus d'un fichier Parquet écrit.
    pub lignes_par_fichier: u64,
    /// Valeurs f64 de tous les noyaux (2K + 1)² × candidates : alloués avant la garde (mission 233).
    pub valeurs_noyaux: u64,
    /// Spectres de la grille entière réellement gardés (toutes les candidates d'un seul tenant, **0** par dalles).
    pub spectres_gardes: u64,
}

/// Octets d'une ligne de `sim/cells` en construction : cell_id (8), six réels (8 × 6), l'en-tête
/// de chaîne de l'essence dans la table Arrow (4 de décalage, 8 de texte au plus) et les masques
/// des valeurs vides ; compté deux fois (colonnes Arrow et pages Parquet encodées avant écriture).
pub const OCTETS_LIGNE_ECRITE: u64 = 2 * (8 + 6 * 8 + 4 + 8 + 1);

/// Octets d'une ligne de `cohorts_init` en lecture (un lot) : cell_id et d_class (8 + 8, et leur
/// copie en `Option<i64>`, 16 + 16), tiges (8 et 16), essence et source (24 + 24 d'en-tête, plus le
/// texte, 8 et 80 au plus).
pub const OCTETS_LIGNE_LUE: u64 = 8 + 8 + 16 + 16 + 8 + 16 + 24 + 24 + 8 + 80;

/// L'estimation de mémoire du niveau SER, en octets : une formule fermée.
///
/// - **état durable** :
///   - couches de la grille (`h0`, `chm_date`, `site_potential`, trois gradients en f32 ; `ser`
///     en u32 ; validité de `grid.tif`, 1 octet ; index forestier, u32) : 33 octets par cellule ;
///   - par cellule forestière : rang (u32), H_dom (f64), adultes 4 × S × K (f32), semis 8 × Σ A
///     (f64) ;
///   - les spectres des noyaux : 16 octets par valeur complexe et par essence candidate ;
/// - **besoins passagers**, le plus grand des trois :
///   - le **pas annuel** : H_dom de fin d'année et indice de couvert (2 × 8 par cellule
///     forestière), recrues de l'année (8 par cellule forestière et essence candidate), semenciers
///     (1 par cellule), champ des graines (8 par cellule) et, pendant la convolution, les lignes
///     transformées (16 par valeur complexe), le tableau réel de sortie (8 par valeur de la FFT)
///     et le champ reçu (8 par cellule) ;
///   - l'**écriture** d'un fichier : [`OCTETS_LIGNE_ECRITE`] par ligne, pour au plus
///     `lignes_par_fichier` lignes et jamais plus que de valeurs dans l'état (cellules forestières
///     × S × K) ;
///   - la **lecture** d'un lot de `cohorts_init` : [`OCTETS_LIGNE_LUE`] par ligne, même borne ;
/// - la **part fixe** mesurée [`PART_FIXE_SER`].
///
/// Code 4 si le calcul dépasse 2^64 octets.
pub fn estimer_ser(besoin: &BesoinSer) -> Result<u64, Erreur> {
    let trop = || {
        Erreur::memoire_insuffisante(format!(
            "besoin de mémoire du niveau SER hors de portée (plus de 2^64 octets) pour {} cellules",
            besoin.cellules_grille
        ))
    };
    let c = u128::from(besoin.cellules_grille);
    let f = u128::from(besoin.cellules_foret);
    let durable = 33 * c
        + f * (4 + 8 + 4 * u128::from(besoin.especes) * u128::from(besoin.classes) + 8 * u128::from(besoin.classes_semis))
        + 16 * u128::from(besoin.valeurs_spectre) * u128::from(besoin.spectres_gardes)
        + 8 * u128::from(besoin.valeurs_noyaux);
    let pas = f * (16 + 8 * u128::from(besoin.candidates))
        + c * (1 + 8 + 8)
        + 16 * u128::from(besoin.valeurs_spectre)
        + 8 * u128::from(besoin.valeurs_fft);
    // Lignes au plus d'un fichier écrit ou d'un lot lu : jamais plus que de valeurs dans l'état.
    let lignes_etat = f * u128::from(besoin.especes) * u128::from(besoin.classes);
    let ecriture = u128::from(besoin.lignes_par_fichier).min(lignes_etat) * u128::from(OCTETS_LIGNE_ECRITE);
    let lecture = (crate::entrees::LIGNES_PAR_LOT_COHORTES as u128).min(lignes_etat) * u128::from(OCTETS_LIGNE_LUE);
    let passager = pas.max(ecriture).max(lecture);
    let total = u128::from(PART_FIXE_SER) + durable + passager;
    u64::try_from(total).map_err(|_| trop())
}

/// Facteur de prudence appliqué au **total** de [`estimer_ser_annees_par_dalles`] (fenêtre et couches de la grille). Calé sur deux
/// mesures du pic des années : l'estimation brute valait 17,5 Mo contre 21,4 Mo mesurés sur Marsannay 20 m (rapport 1,23) et
/// 38,6 Mo contre 59,8 Mo sur la SER fictive de 700 × 700 (rapport 1,55) ; avec le facteur 2 la marge est de +64 % et de +29 %.
/// Deux mesures seulement : à refaire sur C20.
pub const MARGE_PAR_DALLES: u64 = 2;

/// L'estimation de mémoire des **années** du niveau SER quand la simulation est calculée par dalles de côté `cote` avec une
/// bande de `bande` cellules (étape 7c) : l'état n'est plus que celui d'une fenêtre ((cote + 2 × bande)² cellules au plus),
/// lu depuis le disque ; restent en mémoire toute la grille pour les couches et l'index forestier (33 octets par cellule).
/// La formule est celle d'[`estimer_ser`] appliquée à la fenêtre, plus ces 33 octets par cellule de la grille.
///
/// Couvre aussi t0 (lu et calculé par dalles depuis l'étape 8, hors `--inject-nan` à t0). **Prudente** : le total (fenêtre et
/// couches de la grille) est multiplié par [`MARGE_PAR_DALLES`].
pub fn estimer_ser_annees_par_dalles(besoin: &BesoinSer, cote: u64, bande: u64) -> Result<u64, Erreur> {
    let cote_fenetre = cote.saturating_add(bande.saturating_mul(2));
    let cellules_fenetre = cote_fenetre.saturating_mul(cote_fenetre).min(besoin.cellules_grille);
    // Part de forêt de la grille, appliquée à la fenêtre (borne haute : la fenêtre ne dépasse pas la forêt de la grille).
    let foret_fenetre = if besoin.cellules_grille == 0 {
        0
    } else {
        let part = u128::from(besoin.cellules_foret) * u128::from(cellules_fenetre) / u128::from(besoin.cellules_grille);
        (u64::try_from(part).unwrap_or(u64::MAX).saturating_add(1)).min(besoin.cellules_foret)
    };
    let fenetre = BesoinSer {
        cellules_grille: cellules_fenetre,
        cellules_foret: foret_fenetre,
        valeurs_fft: besoin.valeurs_fft.min(cellules_fenetre.saturating_mul(4)),
        valeurs_spectre: besoin.valeurs_spectre.min(cellules_fenetre.saturating_mul(2)),
        // Les fenêtres refont leurs spectres (une par candidate) ; ceux de la grille entière ne sont pas gardés.
        spectres_gardes: besoin.candidates,
        ..*besoin
    };
    let de_la_fenetre = estimer_ser(&fenetre)?;
    let couches_de_la_grille = 33_u128 * u128::from(besoin.cellules_grille);
    // Recalage prudent : la marge s'applique au total (voir [`MARGE_PAR_DALLES`]).
    let total = (u128::from(de_la_fenetre) + couches_de_la_grille) * u128::from(MARGE_PAR_DALLES);
    u64::try_from(total).map_err(|_| {
        Erreur::memoire_insuffisante("besoin de mémoire par dalles hors de portée (plus de 2^64 octets)".to_string())
    })
}

/// Ce qu'il faut savoir pour estimer la mémoire des **années** du niveau massif calculé par dalles (mission 223).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BesoinMassifDalles {
    /// Arbres de l'état initial (t0 reste en mémoire pendant les années : entrées).
    pub arbres: u64,
    pub texte_par_arbre: u64,
    pub cellules_grille: u64,
    /// Somme, sur les essences candidates, de leurs classes de semis.
    pub classes_de_semis: u64,
    /// Bandes de potentialité par cellule (couche `site_potential`).
    pub bandes: u64,
    /// Octets de travail de la FFT et des spectres d'UNE fenêtre ([`crate::dispersion::PlanDispersion`]).
    pub octets_fft_fenetre: u64,
    /// Cellules valides de la grille (forêt) : le nombre d'arbres vivants plafonne à une densité par cellule valide.
    pub cellules_valides: u64,
    /// Années simulées (0 : t0 seul).
    pub annees: u64,
}

/// Plafond de densité retenu pour borner le nombre d'arbres au fil des années : arbres par cellule valide de 20 m (≈ 1 000 tiges/ha : un repère technique pour dimensionner la mémoire, pas une valeur écologique).
/// **Source : mesure sur la grille fictive du banc** (`bench/m5/courbe_arbres_massif.sh`, test ignoré
/// `mesure_de_la_memoire_du_massif`, 100 ans, 30 × 30 cellules, 1, 3, 12 et 30 arbres/cellule au départ, paramètres de régénération
/// PROVISOIRES) : le nombre d'arbres vivants ne croît pas sans fin, il sature à 25 000-30 000 arbres pour 900 cellules, soit 28 à 33
/// par cellule (maximum observé : 33,3) pour les quatre densités de départ essayées (dont ×33 pour 1 arbre/cellule). 40 laisse environ
/// 20 % de marge **sur ce jeu d'essai seulement** : la saturation dépend de la mortalité et des paramètres (un relecteur a vu 46,2 avec
/// une mortalité de base de 0,5 %/an). Le niveau massif par dalles vérifie donc chaque année le nombre réel d'arbres contre cette
/// borne (`massif_disque::verifier_le_nombre_d_arbres`, refus code 4). À revérifier au premier calcul massif par dalles sur une zone
/// réelle (pas de zone massif réelle de longue durée disponible pour cette mesure).
pub const ARBRES_PAR_CELLULE_PLAFOND: u64 = 40;

/// Borne prudente du nombre d'arbres vivants pendant `annees` années : ceux de t0 à l'année 0 ; ensuite le plus grand de ceux de t0 et
/// du plafond de densité sur les cellules valides (la courbe mesurée sature, elle ne croît pas à l'infini : voir
/// [`ARBRES_PAR_CELLULE_PLAFOND`]).
pub fn arbres_bornes(arbres_t0: u64, cellules_valides: u64, annees: u64) -> u64 {
    if annees == 0 {
        arbres_t0
    } else {
        arbres_t0.max(cellules_valides.saturating_mul(ARBRES_PAR_CELLULE_PLAFOND))
    }
}

/// Octets par cellule de la grille entière toujours en mémoire : couches lues (7 valeurs f32), couches du moteur (comme
/// `sorties::estimer_memoire`) et potentialités par bande (f64).
fn octets_de_couches_par_cellule(bandes: u64) -> u64 {
    7 * OCTETS_PAR_VALEUR_RASTER + (8 * 8 + 1 + std::mem::size_of::<String>() as u64 + 8) + 8 * bandes
}

/// L'estimation de mémoire des **années** du niveau massif (`recruitment: cohorts`) calculé par dalles de côté `cote`, bande de
/// `bande` cellules : l'état des arbres et des semis est sur disque ; en mémoire restent les couches de la grille entière et
/// l'état initial (entrées), plus UNE fenêtre ((cote + 2 × bande)² cellules au plus) : ses arbres (la part des arbres de la
/// grille proportionnelle à sa surface, bornée par tous), deux copies, les tampons d'écriture, ses semis (deux copies), ses
/// champs f64 et sa FFT. Les arbres sont bornés sur la durée du calcul par [`arbres_bornes`] (saturation mesurée de la densité). **Prudente** : le total est multiplié par [`MARGE_PAR_DALLES`] (pas encore recalée sur une mesure du
/// massif : voir le plan, mission 223).
pub fn estimer_massif_annees_par_dalles(besoin: &BesoinMassifDalles, cote: u64, bande: u64) -> Result<u64, Erreur> {
    let trop = || Erreur::memoire_insuffisante("besoin de mémoire du massif par dalles hors de portée (plus de 2^64 octets)".to_string());
    let cote_fenetre = cote.saturating_add(bande.saturating_mul(2));
    let cellules_fenetre = cote_fenetre.saturating_mul(cote_fenetre).min(besoin.cellules_grille);
    let arbres_fenetre = if besoin.cellules_grille == 0 {
        0
    } else {
        // Une fenêtre peut être plus dense que la moyenne : on compte le double, borné par tous les arbres (bornés sur la durée).
        let tous = u128::from(arbres_bornes(besoin.arbres, besoin.cellules_valides, besoin.annees).max(1));
        let v = (tous * u128::from(cellules_fenetre) / u128::from(besoin.cellules_grille)) * 2 + 1;
        u64::try_from(v.min(tous)).unwrap_or(u64::MAX)
    };
    let par_arbre = u128::from(OCTETS_FIXES_PAR_ARBRE + besoin.texte_par_arbre);
    let par_arbre_ecrit = u128::from(2_u64 * 8) + par_arbre;
    // t0 est encore calculé d'un seul tenant : son état (entrées, copie, résultat) et ses semis restent en partie résidents pendant
    // les années (l'allocateur ne les rend pas tous) : trois copies de l'état initial, deux des semis de toute la grille.
    let etat_initial = 3 * u128::from(besoin.arbres) * par_arbre + u128::from(besoin.cellules_grille) * u128::from(2 * 8 * besoin.classes_de_semis);
    let arbres = u128::from(arbres_fenetre) * (u128::from(COPIES_ETAT) * par_arbre + par_arbre_ecrit);
    let semis = u128::from(cellules_fenetre) * u128::from(2 * 8 * besoin.classes_de_semis);
    let champs = u128::from(cellules_fenetre) * u128::from(octets_de_couches_par_cellule(besoin.bandes) + 5 * 8);
    let couches = u128::from(besoin.cellules_grille) * u128::from(octets_de_couches_par_cellule(besoin.bandes));
    let total = (etat_initial + arbres + semis + champs + couches + u128::from(besoin.octets_fft_fenetre)) * u128::from(MARGE_PAR_DALLES);
    u64::try_from(total).map_err(|_| trop())
}

/// Octets d'une année d'état du massif sur disque (borne haute : un arbre et ses textes, deux fois pour les recrues, plus les
/// cellules et leurs semis).
pub fn octets_etat_sur_disque(arbres: u64, texte_par_arbre: u64, cellules: u64, cellules_valides: u64, classes_de_semis: u64, annees: u64) -> u64 {
    let par_arbre = OCTETS_FIXES_PAR_ARBRE + texte_par_arbre + 8;
    arbres_bornes(arbres, cellules_valides, annees)
        .saturating_mul(2)
        .saturating_mul(par_arbre)
        .saturating_add(cellules.saturating_mul(8 + 8 + 8 + 8 * classes_de_semis))
}
