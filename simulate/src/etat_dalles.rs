//! État du niveau SER rangé sur disque, une dalle à la fois (mission 210, étape 7c ; plan
//! `docs/plans/c20-catalogue-de-dalles.md` ; avenant du 09/12/2026 à l'ADR 0006).
//!
//! Il code, pour le niveau SER, ce que BRIEF §7 point 1 exige d'une grille trop grande pour la mémoire : l'état complet
//! (tiges par classe, hauteur dominante, semis) n'est plus tenu pour toute la grille. Chaque dalle écrit, pour les seules
//! cellules de son **cœur**, un fichier `<racine>/<année>/<ligne>_<colonne>/etat.bin` ; la fenêtre d'une dalle (cœur +
//! bande de K cellules) est reconstruite en lisant les fichiers des dalles qu'elle recouvre. Deux années au plus sont sur
//! disque : l'année t − 1 est supprimée quand l'année t est complète (`catalogue::supprimer_annee_precedente`).
//!
//! Format (petit-boutiste) : `n` cellules (u64), `sk` (u64), nombre d'essences candidates `c` (u64), les `c` nombres de
//! classes de semis (u64), puis les rangs forestiers globaux (u64 × n, croissants), les hauteurs dominantes (f64 × n), les
//! tiges (f32 × n × sk), et pour chaque candidate ses densités de semis (f64 × n × classes).
//! Le fichier s'écrit sous un nom provisoire puis est renommé ; le marqueur `.done` est posé en dernier.

use std::path::{Path, PathBuf};

use crate::catalogue::{self, Dalle, Fenetre};
use crate::erreurs::Erreur;

/// L'état des cellules du cœur d'une dalle.
#[derive(Debug, Clone, PartialEq)]
pub struct EtatDalle {
    /// Rangs forestiers globaux des cellules du cœur, croissants.
    pub rangs: Vec<usize>,
    pub h_dom: Vec<f64>,
    /// `tiges[i * sk..(i + 1) * sk]` pour la i-ième cellule.
    pub tiges: Vec<f32>,
    /// Pour chaque essence candidate, `densites[candidate][i * a..(i + 1) * a]`.
    pub densites: Vec<Vec<f64>>,
}

fn chemin_du_fichier(racine: &Path, annee: i32, dalle: &Dalle) -> PathBuf {
    catalogue::dossier_de_dalle(racine, annee, dalle).join("etat.bin")
}

fn erreur_io(chemin: &Path, e: impl std::fmt::Display) -> Erreur {
    Erreur::interne(format!("état par dalles : {} : {e}", chemin.display()))
}

/// Écrit l'état du cœur d'une dalle puis pose le marqueur `.done` (clé `cle`). `sk` = essences × classes de diamètre.
pub fn ecrire(racine: &Path, annee: i32, dalle: &Dalle, etat: &EtatDalle, sk: usize, cle: &str) -> Result<(), Erreur> {
    let dossier = catalogue::dossier_de_dalle(racine, annee, dalle);
    // Retire le marqueur avant de réécrire : une coupure ne laisse jamais un fichier à moitié écrit sous un marqueur valide.
    catalogue::retirer_le_marqueur(&dossier)?;
    std::fs::create_dir_all(&dossier).map_err(|e| erreur_io(&dossier, e))?;
    let n = etat.rangs.len();
    if etat.h_dom.len() != n || etat.tiges.len() != n * sk {
        return Err(Erreur::interne(format!("état par dalles : tailles incohérentes ({n} cellules, sk {sk})")));
    }
    let mut octets: Vec<u8> = Vec::with_capacity(8 * (4 + n * 2) + 4 * n * sk);
    octets.extend_from_slice(&(n as u64).to_le_bytes());
    octets.extend_from_slice(&(sk as u64).to_le_bytes());
    octets.extend_from_slice(&(etat.densites.len() as u64).to_le_bytes());
    for d in &etat.densites {
        let a = if n == 0 { 0 } else { d.len() / n };
        octets.extend_from_slice(&(a as u64).to_le_bytes());
    }
    for r in &etat.rangs {
        octets.extend_from_slice(&(*r as u64).to_le_bytes());
    }
    for h in &etat.h_dom {
        octets.extend_from_slice(&h.to_le_bytes());
    }
    for t in &etat.tiges {
        octets.extend_from_slice(&t.to_le_bytes());
    }
    for d in &etat.densites {
        for v in d {
            octets.extend_from_slice(&v.to_le_bytes());
        }
    }
    let chemin = chemin_du_fichier(racine, annee, dalle);
    let provisoire = chemin.with_extension("tmp");
    std::fs::write(&provisoire, &octets).map_err(|e| erreur_io(&provisoire, e))?;
    std::fs::rename(&provisoire, &chemin).map_err(|e| erreur_io(&chemin, e))?;
    catalogue::marquer_fait(&dossier, cle)
}

fn lire_u64(octets: &[u8], position: &mut usize) -> Result<u64, Erreur> {
    let fin = *position + 8;
    let tranche = octets.get(*position..fin).ok_or_else(|| Erreur::interne("état par dalles : fichier tronqué".to_string()))?;
    *position = fin;
    Ok(u64::from_le_bytes(tranche.try_into().unwrap()))
}

/// Lit l'état du cœur d'une dalle. Code 2 si le marqueur `.done` de la clé `cle` manque (dalle non terminée) ou si le
/// fichier est tronqué.
pub fn lire(racine: &Path, annee: i32, dalle: &Dalle, cle: &str) -> Result<EtatDalle, Erreur> {
    let dossier = catalogue::dossier_de_dalle(racine, annee, dalle);
    if !catalogue::est_fait(&dossier, cle) {
        return Err(Erreur::entree_refusee(format!(
            "état par dalles : la dalle {}_{} de l'année {annee} n'est pas terminée (marqueur .done absent ou d'une autre clé)",
            dalle.ligne_de_dalles, dalle.colonne_de_dalles
        )));
    }
    let chemin = chemin_du_fichier(racine, annee, dalle);
    let octets = std::fs::read(&chemin).map_err(|e| erreur_io(&chemin, e))?;
    let mut p = 0;
    let n = lire_u64(&octets, &mut p)? as usize;
    let sk = lire_u64(&octets, &mut p)? as usize;
    let candidates = lire_u64(&octets, &mut p)? as usize;
    let mut classes = Vec::with_capacity(candidates);
    for _ in 0..candidates {
        classes.push(lire_u64(&octets, &mut p)? as usize);
    }
    let attendu = p + 8 * n + 8 * n + 4 * n * sk + 8 * n * classes.iter().sum::<usize>();
    if octets.len() != attendu {
        return Err(Erreur::interne(format!("état par dalles : {} : {} octets, {attendu} attendus", chemin.display(), octets.len())));
    }
    let mut rangs = Vec::with_capacity(n);
    for _ in 0..n {
        rangs.push(lire_u64(&octets, &mut p)? as usize);
    }
    let lire_f64 = |p: &mut usize, compte: usize| -> Vec<f64> {
        let v = octets[*p..*p + 8 * compte].chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        *p += 8 * compte;
        v
    };
    let h_dom = lire_f64(&mut p, n);
    let tiges: Vec<f32> = octets[p..p + 4 * n * sk].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    p += 4 * n * sk;
    let mut densites = Vec::with_capacity(candidates);
    for a in &classes {
        densites.push(lire_f64(&mut p, n * a));
    }
    Ok(EtatDalle { rangs, h_dom, tiges, densites })
}

/// Vrai si le cœur de la dalle recouvre une cellule de la fenêtre.
fn recouvre(dalle: &Dalle, fenetre: &Fenetre) -> bool {
    dalle.ligne < fenetre.ligne + fenetre.hauteur
        && fenetre.ligne < dalle.ligne + dalle.hauteur
        && dalle.colonne < fenetre.colonne + fenetre.largeur
        && fenetre.colonne < dalle.colonne + dalle.largeur
}

/// L'état de la fenêtre d'une dalle (cellules forestières `rang_global`, croissants), rassemblé depuis les fichiers des
/// dalles de l'année `annee` dont le cœur recouvre la fenêtre. `classes` : nombre de classes de semis de chaque candidate.
/// Code 2 si une cellule de la fenêtre n'est dans aucun fichier.
pub fn fenetre(
    racine: &Path,
    annee: i32,
    dalles: &[Dalle],
    fenetre: &Fenetre,
    rang_global: &[usize],
    sk: usize,
    classes: &[usize],
    cle: &str,
) -> Result<crate::ser::EtatSer, Erreur> {
    let n = rang_global.len();
    let mut tiges = vec![0.0_f32; n * sk];
    let mut h_dom = vec![0.0_f64; n];
    let mut densites: Vec<Vec<f64>> = classes.iter().map(|a| vec![0.0_f64; n * a]).collect();
    let mut remplies = vec![false; n];
    for dalle in dalles.iter().filter(|d| recouvre(d, fenetre)) {
        let voisine = lire(racine, annee, dalle, cle)?;
        for (i, rang) in voisine.rangs.iter().enumerate() {
            if let Ok(local) = rang_global.binary_search(rang) {
                tiges[local * sk..(local + 1) * sk].copy_from_slice(&voisine.tiges[i * sk..(i + 1) * sk]);
                h_dom[local] = voisine.h_dom[i];
                for (c, a) in classes.iter().enumerate() {
                    densites[c][local * a..(local + 1) * a].copy_from_slice(&voisine.densites[c][i * a..(i + 1) * a]);
                }
                remplies[local] = true;
            }
        }
    }
    if let Some(manquante) = remplies.iter().position(|r| !r) {
        return Err(Erreur::interne(format!(
            "état par dalles : la cellule forestière de rang {} de la fenêtre n'est dans aucun fichier de l'année {annee}",
            rang_global[manquante]
        )));
    }
    Ok(crate::ser::EtatSer {
        tiges,
        h_dom,
        semis: crate::pas::EtatSemis { classes: classes.to_vec(), densites },
    })
}
