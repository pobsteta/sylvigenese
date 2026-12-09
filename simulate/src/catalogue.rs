//! Catalogue de dalles : la dispersion des graines calculée dalle par dalle, avec échange de bordures
//! (mission 210, étape 7 ; plan `docs/plans/c20-catalogue-de-dalles.md` ; avenant du 09/12/2026 à
//! l'ADR 0006 ; règle : ADR 0006 de nemetonplateforme, catégorie « itératif »).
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
//! [`TOLERANCE_FFT`] du maximum du champ, voir `tests/catalogue.rs`. La règle |Q| (`mettre_a_zero`)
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
            "catalogue : une dalle de {MULTIPLE_DE_DALLE} × {MULTIPLE_DE_DALLE} cellules ({} octets) × {fils} fils dépasse le plafond de {plafond_octets} octets (simulate.tiling.memory_ceiling_gb)",
            octets_de_dalle(MULTIPLE_DE_DALLE, demi_largeur, part_forestiere)
        )));
    }
    Ok(meilleur)
}

/// Refuse de partir (code 4) si la place libre du disque est sous [`DISQUE_LIBRE_MINIMAL_OCTETS`].
pub fn verifier_disque(libre_octets: u64) -> Result<(), Erreur> {
    if libre_octets < DISQUE_LIBRE_MINIMAL_OCTETS {
        return Err(Erreur::memoire_insuffisante(format!(
            "catalogue : {:.1} Go libres sur le disque des dalles, il en faut au moins {:.0} Go (deux années d'état à la fois) ; \
             libérer de la place ou changer de disque, rien n'est lancé",
            libre_octets as f64 / 1e9,
            DISQUE_LIBRE_MINIMAL_OCTETS as f64 / 1e9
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
        .and_then(|_| fs::write(chemin_du_marqueur(dossier_de_dalle), cle))
        .map_err(|e| Erreur::interne(format!("catalogue : marqueur .done de {} : {e}", dossier_de_dalle.display())))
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
