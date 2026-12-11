//! Catalogue de dalles : la dispersion des graines calculée dalle par dalle, avec échange de bordures
//! (mission 210, étape 7 ; plan `docs/plans/c20-catalogue-de-dalles.md` ; avenant du 09/12/2026 à
//! l'ADR 0006 ; règle : ADR 0006 de nemetonplateforme, catégorie « itératif »).
//!
//! # État de ce module (étape 7c, au 10/12/2026) : BRANCHÉ AU NIVEAU SER, PAS AU NIVEAU MASSIF
//!
//! - **Niveau SER, avec `simulate.regeneration.tiling_cells`** : la simulation range l'état (tiges, h_dom, semis) sur disque,
//!   une dalle à la fois (`etat_dalles.rs`, `ser::pas_annuel_par_dalles_disque`, `ser::boucle_par_dalles`). Deux années au
//!   plus sont présentes : t − 1 est supprimée quand t est complète. Plus aucune copie de l'état de toute la grille. Les
//!   sorties `cohorts/` et `cells/` sont écrites par dalle (`part-<dalle>-<n>.parquet`, lignes rangées dalle par dalle).
//!   **Depuis l'étape 8, t0 est lui aussi lu par dalles** (mesure du 11/12/2026 sur Marsannay 20 m : pic des années 21,4 Mo contre
//!   32,2 Mo ; pic du processus 131 Mo contre 142 Mo, dominé par le chargement des entrées à cette taille). Restent en mémoire les
//!   couches et l'index forestier de la grille entière.
//! - **Les deux niveaux** : la convolution des graines par dalles ([`convoluer_par_dalles`]), appelée par
//!   `Regeneration::arrivees`. Au niveau massif, le pas annuel entier passe par dalles depuis l'étape 9 (`massif_dalles.rs`), mais **l'état
//!   complet y reste en mémoire** : `tiling_cells` n'y réduit pas encore la mémoire.
//! - **Référence des tests** : `ser::pas_annuel_par_dalles` (état en mémoire, une copie `suivant` de l'état de toute la
//!   grille) calcule le même pas ; il n'est plus appelé par la simulation, seulement par les tests d'invariance.
//! - **Non branché** : l'ordonnanceur hors mémoire à un réel par cellule ([`avancer_une_annee`], [`ecrire_dalle`],
//!   [`lire_dalle`]) n'est exercé que par `tests/catalogue.rs`.
//! - **Branché depuis l'étape 8** : la lecture de t0 par dalles (`ser::ecrire_etat_initial_par_dalles_depuis_le_fichier`) ;
//!   au lancement du niveau SER par dalles, [`verifier_disque_pour`] (place libre lue par [`disque_libre_octets`] contre l'état de
//!   deux années) et la clé `simulate.tiling.memory_ceiling_gb` (contre l'estimation prudente `memoire::estimer_ser_annees_par_dalles`).
//!   [`cote_de_dalle`] et [`octets_de_dalle`] ne sont toujours pas des gardes : la taille de dalle est celle de `tiling_cells`.
//! - **Niveau massif** : son état sur disque et sa reprise ne sont pas codés.
//! - **Index par zone** : [`ecrire_le_catalogue_de_zone`] écrit `sim/catalogue.json` (liste des dalles, clé, version, années écrites),
//!   au départ ou à la reprise d'un calcul par dalles (dalles non finies) puis à sa fin (dalles finies). **Un index par zone,
//!   sans partage entre zones** : le catalogue partagé par SER est reporté à une mission à part (décision de Pascal du 11/12/2026).
//! - **Pas codé** : la mesure de C20.
//!
//! Étape du BRIEF codée ici : BRIEF §7, point 1, « arrivée des graines », pour une grille trop grande
//! pour tenir en mémoire (C20 à 20 m : 74,95 M de cellules).
//!
//! # Principe
//!
//! Au niveau des cohortes, le seul couplage entre cellules est la convolution des graines par un
//! noyau tronqué au disque de K cellules. Une dalle de côté T (le **cœur**, alignée sur la grille) reçoit
//! donc ses graines de la **fenêtre** formée du cœur et d'une bande de K cellules prise chez les
//! voisines (au plus : la fenêtre est rognée au bord de la grille, qui reste absorbant). Chaque dalle
//! convolue sa fenêtre et ne garde que son cœur : l'échange de bordures est cette bande, lue dans le
//! champ de graines des voisines au début de l'année. Pas de tampon de portée × nombre de pas.
//!
//! # Ce qui est exact et ce qui ne l'est qu'à l'arrondi près
//!
//! Les comptes d'entrées de la convolution sont identiques. Les réels reçus ne diffèrent d'un seul
//! tenant que par l'arrondi de la FFT (tailles de tableau différentes) : tolérance relative de
//! [`TOLERANCE_FFT`] = 1e-11 du maximum du champ, pour le champ de graines lui-même (`tests/catalogue.rs`). Les sorties
//! du moteur passent ensuite par des tiges en f32 et des semis cumulés sur plusieurs années : le test de bout en bout
//! (`tests/ser.rs`) est plus lâche, 1e-6 relatif pour les tiges f32 (un demi-ulp de f32 vaut 6e-8) et 1e-9 du maximum
//! pour les semis (f64, cumul de 5 années). La règle |Q| (`mettre_a_zero`)
//! prend le maximum de **toute la grille** : [`maximum_absolu`] est le maximum des maxima des dalles
//! (un maximum ne dépend pas de l'ordre), à calculer avant de mettre à zéro.
//!
//! # Mémoire, disque, reprise
//!
//! [`cote_de_dalle`] déduit T d'un plafond de mémoire ; [`verifier_disque`] refuse de partir sous
//! [`DISQUE_LIBRE_MINIMAL_OCTETS`] ; [`cle_de_reprise`] et [`marquer_fait`] / [`est_fait`] gardent un
//! marqueur `.done` par dalle : une dalle dont la clé a changé (paramètres, version du code, entrées,
//! taille de dalle) est recalculée.

use std::fs;
use std::path::Path;

use crate::dispersion::{Noyau, PlanDispersion};
use crate::erreurs::Erreur;
use crate::sorties::sha256_hex;

/// Tolérance relative, au maximum du champ, entre un calcul d'un seul tenant et un calcul par dalles
/// (arrondi de la FFT : ε · log₂ N avec ε = 1,1e-16 et N ≤ 5 000, soit environ 1,4e-15 ; trois ordres de marge).
pub const TOLERANCE_FFT: f64 = 1e-11;

/// Place libre minimale sur le disque avant de lancer un calcul par dalles : 60 Go (décision de l'orchestrateur,
/// par délégation de Pascal, 09/12/2026 : deux années d'état à la fois, environ 42 Go, sur un disque de 98 Go).
pub const DISQUE_LIBRE_MINIMAL_OCTETS: u64 = 60 * 1_000_000_000;

/// Les côtés de dalle sont des multiples de 512 (bloc des GeoTIFF en COG).
pub const MULTIPLE_DE_DALLE: usize = 512;

/// Une dalle : son cœur, en lignes et colonnes de la grille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dalle {
    /// Rang de la dalle dans le découpage : ligne puis colonne de dalles.
    pub ligne_de_dalles: usize,
    pub colonne_de_dalles: usize,
    /// Premier rang de ligne et de colonne du cœur, et sa taille.
    pub ligne: usize,
    pub colonne: usize,
    pub hauteur: usize,
    pub largeur: usize,
}

/// La fenêtre de calcul d'une dalle : son cœur élargi de K cellules, rognée au bord de la grille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fenetre {
    pub ligne: usize,
    pub colonne: usize,
    pub hauteur: usize,
    pub largeur: usize,
}

/// Le découpage d'une grille en dalles carrées de côté `cote` (les dernières peuvent être plus petites).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decoupage {
    pub largeur: usize,
    pub hauteur: usize,
    pub cote: usize,
    /// Demi-largeur K du noyau : largeur de la bande d'échange.
    pub demi_largeur: usize,
}

impl Decoupage {
    /// Code 2 si la grille est vide, si le côté est nul, ou si K est nul.
    pub fn nouveau(largeur: usize, hauteur: usize, cote: usize, demi_largeur: usize) -> Result<Decoupage, Erreur> {
        if largeur == 0 || hauteur == 0 || cote == 0 || demi_largeur == 0 {
            return Err(Erreur::entree_refusee(format!(
                "catalogue : grille {largeur} × {hauteur}, dalle de côté {cote}, K = {demi_largeur} : aucune valeur ne peut être nulle"
            )));
        }
        Ok(Decoupage {
            largeur,
            hauteur,
            cote,
            demi_largeur,
        })
    }

    /// Les dalles, ligne de dalles par ligne de dalles, de l'ouest à l'est : l'ordre est fixe.
    pub fn dalles(&self) -> Vec<Dalle> {
        let mut dalles = Vec::new();
        let lignes = self.hauteur.div_ceil(self.cote);
        let colonnes = self.largeur.div_ceil(self.cote);
        for ligne_de_dalles in 0..lignes {
            for colonne_de_dalles in 0..colonnes {
                let ligne = ligne_de_dalles * self.cote;
                let colonne = colonne_de_dalles * self.cote;
                dalles.push(Dalle {
                    ligne_de_dalles,
                    colonne_de_dalles,
                    ligne,
                    colonne,
                    hauteur: self.cote.min(self.hauteur - ligne),
                    largeur: self.cote.min(self.largeur - colonne),
                });
            }
        }
        dalles
    }

    /// La fenêtre d'une dalle : son cœur plus K cellules de chaque côté, sans sortir de la grille.
    pub fn fenetre(&self, dalle: &Dalle) -> Fenetre {
        let k = self.demi_largeur;
        let ligne = dalle.ligne.saturating_sub(k);
        let colonne = dalle.colonne.saturating_sub(k);
        let ligne_fin = (dalle.ligne + dalle.hauteur + k).min(self.hauteur);
        let colonne_fin = (dalle.colonne + dalle.largeur + k).min(self.largeur);
        Fenetre {
            ligne,
            colonne,
            hauteur: ligne_fin - ligne,
            largeur: colonne_fin - colonne,
        }
    }
}

/// La part du champ d'une grille (`hauteur` × `largeur`, ligne 0 au nord) qui tombe dans une fenêtre.
fn extraire(champ: &[f64], largeur_grille: usize, fenetre: &Fenetre) -> Vec<f64> {
    let mut sortie = Vec::with_capacity(fenetre.hauteur * fenetre.largeur);
    for ligne in fenetre.ligne..fenetre.ligne + fenetre.hauteur {
        let debut = ligne * largeur_grille + fenetre.colonne;
        sortie.extend_from_slice(&champ[debut..debut + fenetre.largeur]);
    }
    sortie
}

/// Convolue le champ d'une grille par un noyau, dalle par dalle ; rend le champ reçu sur toute la
/// grille (mêmes conventions que [`PlanDispersion::convoluer`] : bord absorbant), et le maximum de
/// |valeur| de chaque dalle (cœur) dans l'ordre de [`Decoupage::dalles`].
///
/// Code 1 si la longueur du champ ne va pas. Les plans de FFT sont refaits par taille de fenêtre
/// (au plus quatre tailles par grille : intérieur, bord, coin).
pub fn convoluer_par_dalles(
    champ: &[f64],
    decoupage: &Decoupage,
    noyau: &Noyau,
) -> Result<(Vec<f64>, Vec<f64>), Erreur> {
    let (largeur, hauteur) = (decoupage.largeur, decoupage.hauteur);
    if champ.len() != largeur * hauteur {
        return Err(Erreur::interne(format!(
            "catalogue : champ de {} valeurs pour une grille de {} cellules",
            champ.len(),
            largeur * hauteur
        )));
    }
    if noyau.demi_largeur != decoupage.demi_largeur {
        return Err(Erreur::interne(format!(
            "catalogue : noyau de demi-largeur {} pour un découpage de demi-largeur {}",
            noyau.demi_largeur, decoupage.demi_largeur
        )));
    }
    let mut recu = vec![0.0_f64; largeur * hauteur];
    let mut maxima = Vec::new();
    let mut plans: Vec<(usize, usize, PlanDispersion, crate::dispersion::SpectreNoyau)> = Vec::new();
    for dalle in decoupage.dalles() {
        let fenetre = decoupage.fenetre(&dalle);
        let position = match plans
            .iter()
            .position(|(l, h, _, _)| *l == fenetre.largeur && *h == fenetre.hauteur)
        {
            Some(position) => position,
            None => {
                let plan = PlanDispersion::nouveau(fenetre.largeur, fenetre.hauteur, decoupage.demi_largeur)?;
                let spectre = plan.spectre(noyau)?;
                plans.push((fenetre.largeur, fenetre.hauteur, plan, spectre));
                plans.len() - 1
            }
        };
        let (_, _, plan, spectre) = &plans[position];
        let recu_fenetre = plan.convoluer(&extraire(champ, largeur, &fenetre), spectre)?;
        let mut maximum: f64 = 0.0;
        for ligne in dalle.ligne..dalle.ligne + dalle.hauteur {
            for colonne in dalle.colonne..dalle.colonne + dalle.largeur {
                let valeur = recu_fenetre[(ligne - fenetre.ligne) * fenetre.largeur + (colonne - fenetre.colonne)];
                if valeur.abs() > maximum {
                    maximum = valeur.abs();
                }
                recu[ligne * largeur + colonne] = valeur;
            }
        }
        maxima.push(maximum);
    }
    Ok((recu, maxima))
}

/// Le maximum de |valeur| de toute la grille, tiré des maxima des dalles : un maximum ne dépend pas
/// de l'ordre des dalles, c'est le même nombre que celui de `mettre_a_zero` d'un seul tenant.
pub fn maximum_absolu(maxima_des_dalles: &[f64]) -> f64 {
    let mut maximum: f64 = 0.0;
    for m in maxima_des_dalles {
        if *m > maximum {
            maximum = *m;
        }
    }
    maximum
}

/// Octets estimés d'une dalle de côté `cote` (cœur) avec une bande de K : (cote + 2K)² cellules à
/// (33 + 17 + f × (748 + 80)) octets d'état et de passager du pas, plus 24 octets de FFT par cellule
/// (plan §5) ; `part_forestiere` entre 0 et 1.
pub fn octets_de_dalle(cote: usize, demi_largeur: usize, part_forestiere: f64) -> u64 {
    let cellules = ((cote + 2 * demi_largeur) as f64).powi(2);
    (cellules * (33.0 + 17.0 + part_forestiere * (748.0 + 80.0) + 24.0)).ceil() as u64
}

/// Le plus grand côté de dalle, multiple de [`MULTIPLE_DE_DALLE`], tel que `fils` dalles à la fois tiennent
/// sous `plafond_octets`. Code 4 si même une dalle de 512 ne tient pas : rien n'est contourné.
pub fn cote_de_dalle(
    plafond_octets: u64,
    fils: usize,
    demi_largeur: usize,
    part_forestiere: f64,
) -> Result<usize, Erreur> {
    let fils = fils.max(1) as u64;
    let mut meilleur = 0;
    let mut cote = MULTIPLE_DE_DALLE;
    while fils * octets_de_dalle(cote, demi_largeur, part_forestiere) <= plafond_octets {
        meilleur = cote;
        cote += MULTIPLE_DE_DALLE;
    }
    if meilleur == 0 {
        return Err(Erreur::memoire_insuffisante(format!(
            "catalogue : une dalle de {MULTIPLE_DE_DALLE} × {MULTIPLE_DE_DALLE} cellules ({} octets) × {fils} fils dépasse le plafond de {plafond_octets} octets (plafond de mémoire de l'appelant : la clé de config `simulate.tiling.memory_ceiling_gb`, voir l'en-tête du module)",
            octets_de_dalle(MULTIPLE_DE_DALLE, demi_largeur, part_forestiere)
        )));
    }
    Ok(meilleur)
}

/// Refuse de partir (code 4) si la place libre du disque est sous `besoin_octets` (l'état de deux années sur disque, calculé
/// sur la zone par l'appelant). Au lancement du calcul par dalles ; [`verifier_disque`] garde le plancher absolu de C20.
pub fn verifier_disque_pour(libre_octets: u64, besoin_octets: u64, dossier: &Path) -> Result<(), Erreur> {
    if libre_octets < besoin_octets {
        return Err(Erreur::memoire_insuffisante(format!(
            "catalogue : {:.3} Go libres sur le disque de {}, il en faut au moins {:.3} Go pour deux années d'état par dalles \
             (sans compter les sorties) ; libérer de la place ou changer de disque, rien n'est lancé",
            libre_octets as f64 / 1e9,
            dossier.display(),
            besoin_octets as f64 / 1e9
        )));
    }
    Ok(())
}

/// La colonne « disponible » (Ko) d'une ligne de `df -Pk` : le nombre qui précède la colonne de capacité (`NN%`), lu ainsi car le
/// nom du système de fichiers et le point de montage peuvent contenir des espaces (la position depuis le début ou la fin varie).
#[doc(hidden)]
pub fn place_libre_ko(ligne: &str) -> Option<u64> {
    let champs: Vec<&str> = ligne.split_whitespace().collect();
    let capacite = champs.iter().position(|c| c.len() > 1 && c.ends_with('%') && c[..c.len() - 1].chars().all(|x| x.is_ascii_digit()))?;
    if capacite == 0 {
        return None;
    }
    champs[capacite - 1].parse().ok()
}

/// La place libre, en octets, du disque qui porte `dossier` (existant) : `df -Pk` (POSIX), sans `unsafe` ni dépendance
/// nouvelle. Code 2 si `df` ne répond pas ou si sa sortie n'est pas lisible : on ne devine pas la place libre.
pub fn disque_libre_octets(dossier: &Path) -> Result<u64, Erreur> {
    let sortie = std::process::Command::new("df")
        .arg("-Pk")
        .arg("--")
        .arg(dossier)
        .output()
        .map_err(|e| Erreur::entree_refusee(format!("catalogue : `df` impossible à lancer ({e}) : la place libre du disque est inconnue")))?;
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let ligne = texte.lines().nth(1).unwrap_or("");
    let ko = place_libre_ko(ligne);
    match (sortie.status.success(), ko) {
        (true, Some(ko)) => Ok(ko.saturating_mul(1024)),
        _ => Err(Erreur::entree_refusee(format!(
            "catalogue : sortie de `df -Pk {}` illisible ({:?}) : la place libre du disque est inconnue",
            dossier.display(),
            texte.trim()
        ))),
    }
}

/// Refuse de partir (code 4) si la place libre du disque est sous [`DISQUE_LIBRE_MINIMAL_OCTETS`].
pub fn verifier_disque(libre_octets: u64) -> Result<(), Erreur> {
    verifier_disque_plancher(libre_octets, DISQUE_LIBRE_MINIMAL_OCTETS)
}

/// Comme [`verifier_disque`] avec un plancher donné (`Entrees::plancher_disque_octets` : celui de C20 au lancement, abaissé par
/// les essais seulement).
pub fn verifier_disque_plancher(libre_octets: u64, plancher_octets: u64) -> Result<(), Erreur> {
    if libre_octets < plancher_octets {
        return Err(Erreur::memoire_insuffisante(format!(
            "catalogue : {:.1} Go libres sur le disque des dalles, il en faut au moins {:.0} Go (deux années d'état à la fois) ; \
             libérer de la place ou changer de disque, rien n'est lancé",
            libre_octets as f64 / 1e9,
            plancher_octets as f64 / 1e9
        )));
    }
    Ok(())
}

/// La clé de reprise d'une dalle : SHA-256 des paramètres (`config.yml`), de la version du code, de
/// l'empreinte des entrées et de la taille de dalle. Une clé qui change impose de recalculer.
pub fn cle_de_reprise(parametres: &str, version_du_code: &str, empreinte_des_entrees: &str, cote: usize) -> String {
    let texte = format!("parametres={parametres}\nversion={version_du_code}\nentrees={empreinte_des_entrees}\ncote={cote}\n");
    sha256_hex(texte.as_bytes())
}

/// Le chemin du marqueur d'une dalle finie.
fn chemin_du_marqueur(dossier_de_dalle: &Path) -> std::path::PathBuf {
    dossier_de_dalle.join(".done")
}

/// Écrit le marqueur `.done` (la clé de reprise) : à faire en dernier, une fois toutes les sorties de la dalle écrites.
pub fn marquer_fait(dossier_de_dalle: &Path, cle: &str) -> Result<(), Erreur> {
    fs::create_dir_all(dossier_de_dalle)
        .map_err(|e| Erreur::interne(format!("catalogue : {} : {e}", dossier_de_dalle.display())))?;
    ecrire_atomique(&chemin_du_marqueur(dossier_de_dalle), cle.as_bytes())
        .map_err(|e| Erreur::interne(format!("catalogue : marqueur .done de {} : {e}", dossier_de_dalle.display())))
}

/// Écrit un fichier sans jamais laisser d'état à moitié écrit sous son nom : écriture dans `<nom>.tmp`, puis renommage
/// (atomique sur un même système de fichiers). Une coupure laisse au pire un `.tmp`, que la reprise réécrit.
fn ecrire_atomique(chemin: &Path, octets: &[u8]) -> std::io::Result<()> {
    let mut temporaire = chemin.as_os_str().to_owned();
    temporaire.push(".tmp");
    let temporaire = std::path::PathBuf::from(temporaire);
    fs::write(&temporaire, octets)?;
    fs::rename(&temporaire, chemin)
}

/// Retire le marqueur `.done` d'une dalle (absent : rien à faire). À appeler **avant** de réécrire un état : une dalle
/// en cours de réécriture ne doit jamais passer pour finie.
pub fn retirer_le_marqueur(dossier_de_dalle: &Path) -> Result<(), Erreur> {
    match fs::remove_file(chemin_du_marqueur(dossier_de_dalle)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Erreur::interne(format!(
            "catalogue : retrait du marqueur .done de {} : {e}",
            dossier_de_dalle.display()
        ))),
    }
}

/// Vrai si la dalle est finie **avec cette clé** : pas de marqueur, ou une autre clé, c'est à recalculer.
pub fn est_fait(dossier_de_dalle: &Path, cle: &str) -> bool {
    matches!(fs::read_to_string(chemin_du_marqueur(dossier_de_dalle)), Ok(lue) if lue == cle)
}

/// Supprime l'état d'une année (t − 1) : seulement si l'année t + 1 est complète, c'est-à-dire si le
/// marqueur de chaque dalle de t + 1 porte la clé. Rend le nombre de dossiers supprimés ; 0 et rien
/// d'effacé si une dalle de t + 1 manque.
pub fn supprimer_annee_precedente(
    dossier_annee_precedente: &Path,
    dossiers_annee_suivante: &[std::path::PathBuf],
    cle: &str,
) -> Result<usize, Erreur> {
    if !dossiers_annee_suivante.iter().all(|d| est_fait(d, cle)) {
        return Ok(0);
    }
    if !dossier_annee_precedente.exists() {
        return Ok(0);
    }
    fs::remove_dir_all(dossier_annee_precedente).map_err(|e| {
        Erreur::interne(format!(
            "catalogue : suppression de {} : {e}",
            dossier_annee_precedente.display()
        ))
    })?;
    Ok(1)
}

// ------------------------------------------------------------------------------------------
// L'ordonnanceur hors mémoire : l'état de chaque dalle sur disque, deux années à la fois

/// Le dossier d'une dalle pour une année : `<racine>/<année>/<ligne de dalles>_<colonne de dalles>`.
pub fn dossier_de_dalle(racine: &Path, annee: i32, dalle: &Dalle) -> std::path::PathBuf {
    racine
        .join(annee.to_string())
        .join(format!("{}_{}", dalle.ligne_de_dalles, dalle.colonne_de_dalles))
}

fn octets_de(valeurs: &[f64]) -> Vec<u8> {
    let mut octets = Vec::with_capacity(valeurs.len() * 8);
    for v in valeurs {
        octets.extend_from_slice(&v.to_le_bytes());
    }
    octets
}

fn valeurs_de(octets: &[u8]) -> Vec<f64> {
    octets
        .chunks_exact(8)
        .map(|b| f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
        .collect()
}

/// Écrit l'état d'une dalle (un réel par cellule du cœur, ligne par ligne) puis son marqueur `.done` : le marqueur est
/// écrit en dernier, une dalle sans marqueur est une dalle à refaire.
pub fn ecrire_dalle(racine: &Path, annee: i32, dalle: &Dalle, valeurs: &[f64], cle: &str) -> Result<(), Erreur> {
    if valeurs.len() != dalle.hauteur * dalle.largeur {
        return Err(Erreur::interne(format!(
            "catalogue : {} valeurs pour une dalle de {} × {}",
            valeurs.len(),
            dalle.hauteur,
            dalle.largeur
        )));
    }
    let dossier = dossier_de_dalle(racine, annee, dalle);
    fs::create_dir_all(&dossier).map_err(|e| Erreur::interne(format!("catalogue : {} : {e}", dossier.display())))?;
    retirer_le_marqueur(&dossier)?;
    ecrire_atomique(&dossier.join("etat.bin"), &octets_de(valeurs))
        .map_err(|e| Erreur::interne(format!("catalogue : état de {} : {e}", dossier.display())))?;
    marquer_fait(&dossier, cle)
}

/// Lit l'état d'une dalle. Code 1 si la dalle n'est pas finie avec cette clé : on ne lit jamais un état à moitié écrit.
pub fn lire_dalle(racine: &Path, annee: i32, dalle: &Dalle, cle: &str) -> Result<Vec<f64>, Erreur> {
    let dossier = dossier_de_dalle(racine, annee, dalle);
    if !est_fait(&dossier, cle) {
        return Err(Erreur::interne(format!(
            "catalogue : la dalle {} n'est pas finie avec la clé de reprise courante",
            dossier.display()
        )));
    }
    let octets = fs::read(dossier.join("etat.bin"))
        .map_err(|e| Erreur::interne(format!("catalogue : état de {} : {e}", dossier.display())))?;
    if octets.len() != dalle.hauteur * dalle.largeur * 8 {
        return Err(Erreur::interne(format!("catalogue : état de {} tronqué", dossier.display())));
    }
    Ok(valeurs_de(&octets))
}

/// Le champ d'une fenêtre, lu sur le disque : seules les dalles qui la recouvrent sont lues (au plus neuf), et `champ`
/// transforme l'état d'une cellule en graines produites. C'est l'échange de bordures : la bande de K cellules vient
/// des dalles voisines de la même année.
pub fn champ_de_la_fenetre<F: Fn(f64) -> f64>(
    racine: &Path,
    annee: i32,
    decoupage: &Decoupage,
    fenetre: &Fenetre,
    cle: &str,
    champ: &F,
) -> Result<Vec<f64>, Erreur> {
    let mut sortie = vec![0.0_f64; fenetre.hauteur * fenetre.largeur];
    for voisine in decoupage.dalles() {
        let ligne_debut = voisine.ligne.max(fenetre.ligne);
        let ligne_fin = (voisine.ligne + voisine.hauteur).min(fenetre.ligne + fenetre.hauteur);
        let colonne_debut = voisine.colonne.max(fenetre.colonne);
        let colonne_fin = (voisine.colonne + voisine.largeur).min(fenetre.colonne + fenetre.largeur);
        if ligne_debut >= ligne_fin || colonne_debut >= colonne_fin {
            continue;
        }
        let etat = lire_dalle(racine, annee, &voisine, cle)?;
        for ligne in ligne_debut..ligne_fin {
            for colonne in colonne_debut..colonne_fin {
                let valeur = etat[(ligne - voisine.ligne) * voisine.largeur + (colonne - voisine.colonne)];
                sortie[(ligne - fenetre.ligne) * fenetre.largeur + (colonne - fenetre.colonne)] = champ(valeur);
            }
        }
    }
    Ok(sortie)
}

/// Une année d'un calcul itératif hors mémoire : de l'état de l'année `annee` (sur disque) à celui de `annee + 1`.
///
/// 1. Par dalle : champ de la fenêtre lu sur disque (bande des voisines comprise), convolution ; les arrivées du cœur
///    sont écrites dans `arrivees.bin` de la dalle de `annee + 1` (sans marqueur) ; le maximum de la dalle est gardé.
/// 2. Maximum de la grille = maximum des maxima ; règle |Q| ; puis état de `annee + 1` = `mise_a_jour(état, arrivée)`,
///    écrit dalle par dalle avec son marqueur `.done`.
///
/// Reprise : si **toutes** les dalles de `annee + 1` sont finies avec la clé, l'année est sautée. Sinon elle est refaite en
/// entier (les arrivées de toutes les dalles sont recalculées : le maximum de |Q| est celui de la grille) ; chaque état
/// de `annee + 1` est alors réécrit **après retrait de son `.done`**, par un fichier temporaire renommé : une coupure
/// ne laisse jamais une dalle à moitié écrite passer pour finie. L'état de `annee − 1` est supprimé quand `annee + 1` est
/// complète. Seules une dalle et ses voisines sont en mémoire à la fois.
#[allow(clippy::too_many_arguments)]
pub fn avancer_une_annee<F, G>(
    racine: &Path,
    annee: i32,
    decoupage: &Decoupage,
    noyau: &Noyau,
    seuil_relatif: f64,
    cle: &str,
    champ: &F,
    mise_a_jour: &G,
) -> Result<(), Erreur>
where
    F: Fn(f64) -> f64,
    G: Fn(f64, f64) -> f64,
{
    let dalles = decoupage.dalles();
    let suivantes: Vec<std::path::PathBuf> = dalles.iter().map(|d| dossier_de_dalle(racine, annee + 1, d)).collect();
    let precedente = racine.join((annee - 1).to_string());
    if suivantes.iter().all(|d| est_fait(d, cle)) {
        supprimer_annee_precedente(&precedente, &suivantes, cle)?;
        return Ok(());
    }
    // Passe 1 : arrivées de chaque cœur, et maximum de la dalle.
    let mut maxima = Vec::with_capacity(dalles.len());
    let mut plans: Vec<(usize, usize, PlanDispersion, crate::dispersion::SpectreNoyau)> = Vec::new();
    for dalle in &dalles {
        let fenetre = decoupage.fenetre(dalle);
        let valeurs = champ_de_la_fenetre(racine, annee, decoupage, &fenetre, cle, champ)?;
        let position = match plans
            .iter()
            .position(|(l, h, _, _)| *l == fenetre.largeur && *h == fenetre.hauteur)
        {
            Some(position) => position,
            None => {
                let plan = PlanDispersion::nouveau(fenetre.largeur, fenetre.hauteur, decoupage.demi_largeur)?;
                let spectre = plan.spectre(noyau)?;
                plans.push((fenetre.largeur, fenetre.hauteur, plan, spectre));
                plans.len() - 1
            }
        };
        let (_, _, plan, spectre) = &plans[position];
        let recu = plan.convoluer(&valeurs, spectre)?;
        let mut coeur = Vec::with_capacity(dalle.hauteur * dalle.largeur);
        let mut maximum: f64 = 0.0;
        for ligne in dalle.ligne..dalle.ligne + dalle.hauteur {
            for colonne in dalle.colonne..dalle.colonne + dalle.largeur {
                let v = recu[(ligne - fenetre.ligne) * fenetre.largeur + (colonne - fenetre.colonne)];
                maximum = maximum.max(v.abs());
                coeur.push(v);
            }
        }
        let dossier = dossier_de_dalle(racine, annee + 1, dalle);
        fs::create_dir_all(&dossier).map_err(|e| Erreur::interne(format!("catalogue : {} : {e}", dossier.display())))?;
        ecrire_atomique(&dossier.join("arrivees.bin"), &octets_de(&coeur))
            .map_err(|e| Erreur::interne(format!("catalogue : arrivées de {} : {e}", dossier.display())))?;
        maxima.push(maximum);
    }
    let seuil = seuil_relatif * maximum_absolu(&maxima);
    // Passe 2 : règle |Q| au maximum de la grille, puis nouvel état de chaque dalle.
    for dalle in &dalles {
        let dossier = dossier_de_dalle(racine, annee + 1, dalle);
        let etat = lire_dalle(racine, annee, dalle, cle)?;
        let octets = fs::read(dossier.join("arrivees.bin"))
            .map_err(|e| Erreur::interne(format!("catalogue : arrivées de {} : {e}", dossier.display())))?;
        let mut nouveau = Vec::with_capacity(etat.len());
        for (e, arrivee) in etat.iter().zip(valeurs_de(&octets)) {
            let arrivee = if arrivee != 0.0 && arrivee.abs() < seuil { 0.0 } else { arrivee };
            nouveau.push(mise_a_jour(*e, arrivee));
        }
        ecrire_dalle(racine, annee + 1, dalle, &nouveau, cle)?;
        let _ = fs::remove_file(dossier.join("arrivees.bin"));
    }
    supprimer_annee_precedente(&precedente, &suivantes, cle)?;
    Ok(())
}

/// Une dalle de l'index `sim/catalogue.json`.
#[derive(serde::Serialize)]
struct DalleDeLIndex {
    /// Numéro de la dalle : ligne de dalles × nombre de colonnes de dalles + colonne de dalles.
    index: usize,
    /// Emprise du cœur, en cellules de la grille (ligne et colonne du premier coin, hauteur, largeur).
    ligne: usize,
    colonne: usize,
    hauteur: usize,
    largeur: usize,
    /// Vrai quand la dalle a été calculée jusqu'à la dernière année du calcul (état `.done` de cette année).
    done: bool,
}

/// L'index `sim/catalogue.json` d'une zone (contrat `simulate.catalogue`).
#[derive(serde::Serialize)]
struct IndexDeZone {
    schema_version: u32,
    /// Clé des entrées et du calcul ([`cle_de_reprise`]) : la même que celle de la reprise.
    key: String,
    /// Version du moteur qui a écrit l'index.
    version: String,
    /// Côté des dalles, en cellules.
    tile_cells: usize,
    /// Demi-largeur de la bande d'échange, en cellules.
    band_cells: usize,
    grid_width: usize,
    grid_height: usize,
    /// Années dont les sorties sont écrites et complètes.
    years_written: Vec<i32>,
    /// Vrai quand toutes les dalles sont finies.
    complete: bool,
    tiles: Vec<DalleDeLIndex>,
}

/// Écrit (atomiquement) l'index `sim/catalogue.json` **de la zone** : un index par zone, aucun partage entre zones. À appeler au
/// départ ou à la reprise d'un calcul (`finies = false` : les dalles ne sont pas finies, `annees_ecrites` ne contient que les
/// années déjà complètes) et à la fin (`finies = true`).
pub fn ecrire_le_catalogue_de_zone(
    dossier_sim: &Path,
    cle: &str,
    version: &str,
    decoupage: &Decoupage,
    annees_ecrites: &[i32],
    finies: bool,
) -> Result<(), Erreur> {
    let colonnes_de_dalles = decoupage.largeur.div_ceil(decoupage.cote);
    let tiles = decoupage
        .dalles()
        .iter()
        .map(|d| DalleDeLIndex {
            index: d.ligne_de_dalles * colonnes_de_dalles + d.colonne_de_dalles,
            ligne: d.ligne,
            colonne: d.colonne,
            hauteur: d.hauteur,
            largeur: d.largeur,
            done: finies,
        })
        .collect();
    let index = IndexDeZone {
        schema_version: 1,
        key: cle.to_string(),
        version: version.to_string(),
        tile_cells: decoupage.cote,
        band_cells: decoupage.demi_largeur,
        grid_width: decoupage.largeur,
        grid_height: decoupage.hauteur,
        years_written: annees_ecrites.to_vec(),
        complete: finies,
        tiles,
    };
    let texte = serde_json::to_vec_pretty(&index).map_err(|e| Erreur::interne(format!("catalogue.json : {e}")))?;
    fs::create_dir_all(dossier_sim).map_err(|e| Erreur::interne(format!("catalogue.json : {}: {e}", dossier_sim.display())))?;
    ecrire_atomique(&dossier_sim.join("catalogue.json"), &texte)
        .map_err(|e| Erreur::interne(format!("catalogue.json : {e}")))
}
