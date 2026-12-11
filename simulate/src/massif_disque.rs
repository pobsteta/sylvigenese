//! L'état du niveau massif (arbres, hauteur dominante, semis) rangé sur disque, une dalle à la fois (mission 223 ; plan
//! `docs/plans/c20-catalogue-de-dalles.md`, « Fin de la mission 223 »). Il code, pour le niveau massif, ce que BRIEF §7 point 1
//! exige d'une grille trop grande pour la mémoire, comme [`crate::etat_dalles`] le fait pour le niveau SER.
//!
//! # Principe
//!
//! Chaque dalle écrit, pour les seules cellules de son **cœur**, un fichier `<racine>/<année>/<ligne>_<colonne>/arbres.bin`. La
//! fenêtre d'une dalle (cœur + bande) est reconstruite en lisant les seuls fichiers des dalles qu'elle recouvre : c'est
//! l'**indexation des arbres par dalle** (et, dans une dalle, par cellule, grâce aux décalages) : aucune fenêtre ne balaie
//! plus tous les arbres. Deux années au plus sont sur disque (`catalogue::supprimer_annee_precedente`).
//!
//! # Arbres qui changent de cellule ou de dalle
//!
//! Aucun processus du modèle ne déplace un arbre : (x, y) et la cellule sont fixes de la naissance à la mort. Une **recrue**
//! naît dans une cellule du cœur de la fenêtre qui la calcule ; elle est donc rangée dans la dalle de cette cellule, dont le
//! cœur est exclusif. Les arbres de la bande ne sont que des sources : ils appartiennent à la dalle voisine et ne sont jamais
//! réécrits par la dalle qui les lit. L'écriture refuse (code 1) un arbre dont la cellule n'est pas dans le cœur de la dalle :
//! ce serait une anomalie du programme, jamais une valeur corrigée en silence.
//!
//! # Format (petit-boutiste)
//!
//! `n` cellules (u64), nombre de candidates `c` (u64), les `c` nombres de classes de semis (u64), `m` arbres (u64) ; puis les
//! `cell_id` globaux des cellules du cœur (u64 × n, croissants), les hauteurs dominantes (f64 × n), les décalages des arbres
//! (u64 × (n + 1) : les arbres de la cellule i sont aux rangs `décalage[i]..décalage[i + 1]`, **longueur variable par
//! cellule**), les colonnes des arbres rangés par (cellule, numéro) : numéro (u64), essence packée (u64), x, y, d130, h
//! (f64), vivant (u8), puis `tree_id` et essence (longueur u32 + octets UTF-8) ; enfin les densités de semis de chaque
//! candidate (f64 × n × classes). Le fichier s'écrit sous un nom provisoire puis est renommé ; le marqueur `.done` (clé de
//! l'année) est posé en dernier.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::catalogue::{self, Dalle, Decoupage, Fenetre};
use crate::concurrence::GeometrieGrille;
use crate::controles::{Comptes, Signalement};
use crate::erreurs::Erreur;
use crate::etat::EtatArbres;
use crate::massif_dalles::fenetre_statique;
use crate::pas::{self, Cellules, EtatCellules, EtatSemis, Modeles, Regeneration};
use crate::sorties::{self, Lancement};

/// L'état des cellules du cœur d'une dalle.
#[derive(Debug, Clone, PartialEq)]
pub struct EtatDalleMassif {
    /// `cell_id` de la grille entière des cellules du cœur, croissants.
    pub cellules: Vec<u64>,
    pub h_dom: Vec<f64>,
    /// Pour chaque candidate, `densites[candidate][i * a..(i + 1) * a]` pour la i-ième cellule.
    pub densites: Vec<Vec<f64>>,
    /// Les arbres du cœur, rangés par (cellule, numéro), `cellule` étant le `cell_id` global.
    pub arbres: EtatArbres,
}

fn chemin_du_fichier(racine: &Path, annee: i32, dalle: &Dalle) -> PathBuf {
    catalogue::dossier_de_dalle(racine, annee, dalle).join("arbres.bin")
}

fn erreur_io(chemin: &Path, e: impl std::fmt::Display) -> Erreur {
    Erreur::interne(format!("état du massif par dalles : {} : {e}", chemin.display()))
}

/// Les `cell_id` globaux des cellules du cœur d'une dalle, ligne par ligne (donc croissants).
pub fn cellules_du_coeur(dalle: &Dalle, largeur_grille: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(dalle.hauteur * dalle.largeur);
    for ligne in dalle.ligne..dalle.ligne + dalle.hauteur {
        for colonne in dalle.colonne..dalle.colonne + dalle.largeur {
            v.push((ligne * largeur_grille + colonne) as u64);
        }
    }
    v
}

/// Écrit l'état d'une dalle puis son marqueur `.done` (clé `cle`). Code 1 si un arbre n'est pas dans une cellule du cœur, si les
/// arbres ne sont pas rangés par (cellule, numéro) ou si les tailles sont incohérentes.
pub fn ecrire(racine: &Path, annee: i32, dalle: &Dalle, etat: &EtatDalleMassif, cle: &str) -> Result<(), Erreur> {
    let dossier = catalogue::dossier_de_dalle(racine, annee, dalle);
    catalogue::retirer_le_marqueur(&dossier)?;
    std::fs::create_dir_all(&dossier).map_err(|e| erreur_io(&dossier, e))?;
    let n = etat.cellules.len();
    let a = &etat.arbres;
    a.verifier_les_colonnes()?;
    // Les densités de chaque candidate : un multiple du nombre de cellules (n × classes), jamais une longueur qui ne se relirait pas.
    let densites_ok = etat.densites.iter().all(|d| if n == 0 { d.is_empty() } else { d.len() % n == 0 });
    if etat.h_dom.len() != n || !densites_ok {
        return Err(Erreur::interne(format!("état du massif par dalles : tailles incohérentes ({n} cellules)")));
    }
    // Décalages : chaque arbre doit être dans une cellule du cœur, les arbres rangés par (cellule, numéro).
    let mut decalages = vec![0_u64; n + 1];
    let mut precedent: Option<(u64, u64)> = None;
    for rang in 0..a.len() {
        let cle_arbre = (a.cellule[rang], a.numero[rang]);
        if precedent.is_some_and(|p| p >= cle_arbre) {
            return Err(Erreur::interne(
                "état du massif par dalles : arbres non rangés par (cellule, numéro) strictement croissants".to_string(),
            ));
        }
        precedent = Some(cle_arbre);
        let Ok(i) = etat.cellules.binary_search(&a.cellule[rang]) else {
            return Err(Erreur::interne(format!(
                "état du massif par dalles : l'arbre {} est dans la cellule {}, hors du cœur de la dalle {}_{} (un arbre ne change \
                 jamais de cellule)",
                a.tree_id[rang], a.cellule[rang], dalle.ligne_de_dalles, dalle.colonne_de_dalles
            )));
        };
        decalages[i + 1] += 1;
    }
    for i in 0..n {
        decalages[i + 1] += decalages[i];
    }
    let mut o: Vec<u8> = Vec::new();
    for v in [n, etat.densites.len()] {
        o.extend_from_slice(&(v as u64).to_le_bytes());
    }
    for d in &etat.densites {
        let classes = if n == 0 { 0 } else { d.len() / n };
        o.extend_from_slice(&(classes as u64).to_le_bytes());
    }
    o.extend_from_slice(&(a.len() as u64).to_le_bytes());
    for c in &etat.cellules {
        o.extend_from_slice(&c.to_le_bytes());
    }
    for h in &etat.h_dom {
        o.extend_from_slice(&h.to_le_bytes());
    }
    for d in &decalages {
        o.extend_from_slice(&d.to_le_bytes());
    }
    for v in &a.numero {
        o.extend_from_slice(&v.to_le_bytes());
    }
    for v in &a.espece_packee {
        o.extend_from_slice(&v.to_le_bytes());
    }
    for colonne in [&a.x, &a.y, &a.d130, &a.h] {
        for v in colonne {
            o.extend_from_slice(&v.to_le_bytes());
        }
    }
    for v in &a.vivant {
        o.push(u8::from(*v));
    }
    for texte in a.tree_id.iter().chain(a.espece.iter()) {
        o.extend_from_slice(&(texte.len() as u32).to_le_bytes());
        o.extend_from_slice(texte.as_bytes());
    }
    for d in &etat.densites {
        for v in d {
            o.extend_from_slice(&v.to_le_bytes());
        }
    }
    let chemin = chemin_du_fichier(racine, annee, dalle);
    let provisoire = chemin.with_extension("tmp");
    std::fs::write(&provisoire, &o).map_err(|e| erreur_io(&provisoire, e))?;
    std::fs::rename(&provisoire, &chemin).map_err(|e| erreur_io(&chemin, e))?;
    catalogue::marquer_fait(&dossier, cle)
}

/// Un lecteur d'octets : chaque lecture dit si le fichier est tronqué.
struct Lecteur<'a> {
    octets: &'a [u8],
    position: usize,
    chemin: &'a Path,
}

impl Lecteur<'_> {
    fn prendre(&mut self, nombre: usize) -> Result<&[u8], Erreur> {
        let fin = self.position.checked_add(nombre).filter(|f| *f <= self.octets.len());
        let Some(fin) = fin else {
            return Err(erreur_io(self.chemin, "fichier tronqué"));
        };
        let t = &self.octets[self.position..fin];
        self.position = fin;
        Ok(t)
    }
    fn u64(&mut self) -> Result<u64, Erreur> {
        Ok(u64::from_le_bytes(self.prendre(8)?.try_into().unwrap()))
    }
    fn u64s(&mut self, n: usize) -> Result<Vec<u64>, Erreur> {
        let t = self.prendre(n.checked_mul(8).ok_or_else(|| erreur_io(self.chemin, "taille hors de portée"))?)?;
        Ok(t.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect())
    }
    fn f64s(&mut self, n: usize) -> Result<Vec<f64>, Erreur> {
        let t = self.prendre(n.checked_mul(8).ok_or_else(|| erreur_io(self.chemin, "taille hors de portée"))?)?;
        Ok(t.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect())
    }
    fn textes(&mut self, n: usize) -> Result<Vec<String>, Erreur> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let longueur = u32::from_le_bytes(self.prendre(4)?.try_into().unwrap()) as usize;
            let t = self.prendre(longueur)?;
            v.push(String::from_utf8(t.to_vec()).map_err(|_| erreur_io(self.chemin, "texte non UTF-8"))?);
        }
        Ok(v)
    }
}

/// Lit l'état d'une dalle, avec ses décalages (`decalages[i]..decalages[i + 1]` : les arbres de la i-ième cellule). Code 2 si le
/// marqueur `.done` de la clé `cle` manque (dalle non terminée), code 1 si le fichier est tronqué ou incohérent.
pub fn lire(racine: &Path, annee: i32, dalle: &Dalle, cle: &str) -> Result<(EtatDalleMassif, Vec<usize>), Erreur> {
    let dossier = catalogue::dossier_de_dalle(racine, annee, dalle);
    if !catalogue::est_fait(&dossier, cle) {
        return Err(Erreur::entree_refusee(format!(
            "état du massif par dalles : la dalle {}_{} de l'année {annee} n'est pas terminée (marqueur .done absent ou d'une autre clé)",
            dalle.ligne_de_dalles, dalle.colonne_de_dalles
        )));
    }
    let chemin = chemin_du_fichier(racine, annee, dalle);
    let octets = std::fs::read(&chemin).map_err(|e| erreur_io(&chemin, e))?;
    let mut l = Lecteur { octets: &octets, position: 0, chemin: &chemin };
    let n = l.u64()? as usize;
    let candidates = l.u64()? as usize;
    let classes = l.u64s(candidates)?;
    let m = l.u64()? as usize;
    let cellules = l.u64s(n)?;
    let h_dom = l.f64s(n)?;
    let decalages: Vec<usize> = l.u64s(n + 1)?.into_iter().map(|d| d as usize).collect();
    if decalages.last().copied() != Some(m) || decalages.windows(2).any(|w| w[0] > w[1]) {
        return Err(erreur_io(&chemin, "décalages incohérents"));
    }
    let numero = l.u64s(m)?;
    let espece_packee = l.u64s(m)?;
    let x = l.f64s(m)?;
    let y = l.f64s(m)?;
    let d130 = l.f64s(m)?;
    let h = l.f64s(m)?;
    let vivant: Vec<bool> = l.prendre(m)?.iter().map(|v| *v != 0).collect();
    let tree_id = l.textes(m)?;
    let espece = l.textes(m)?;
    let mut densites = Vec::with_capacity(candidates);
    for a in &classes {
        densites.push(l.f64s(n * *a as usize)?);
    }
    if l.position != octets.len() {
        return Err(erreur_io(&chemin, "octets en trop"));
    }
    let mut cellule = Vec::with_capacity(m);
    for i in 0..n {
        for _ in decalages[i]..decalages[i + 1] {
            cellule.push(cellules[i]);
        }
    }
    let arbres = EtatArbres { numero, tree_id, espece, espece_packee, cellule, x, y, d130, h, vivant };
    Ok((EtatDalleMassif { cellules, h_dom, densites, arbres }, decalages))
}

/// Vrai si le cœur de la dalle recouvre une cellule de la fenêtre.
fn recouvre(dalle: &Dalle, fenetre: &Fenetre) -> bool {
    dalle.ligne < fenetre.ligne + fenetre.hauteur
        && fenetre.ligne < dalle.ligne + dalle.hauteur
        && dalle.colonne < fenetre.colonne + fenetre.largeur
        && fenetre.colonne < dalle.colonne + dalle.largeur
}

/// L'état de la fenêtre (cellules de la fenêtre dans l'ordre des lignes) : arbres rangés par (cellule de la fenêtre, numéro),
/// hauteurs dominantes et densités de semis. Seuls les fichiers des dalles qui recouvrent la fenêtre sont lus ; seules les
/// cellules de la fenêtre sont copiées. Code 2 si une cellule de la fenêtre n'est dans aucun fichier.
pub fn fenetre(
    racine: &Path,
    annee: i32,
    dalles: &[Dalle],
    f: &Fenetre,
    largeur_grille: usize,
    classes: &[usize],
    cle: &str,
) -> Result<(EtatArbres, Vec<f64>, Vec<Vec<f64>>), Erreur> {
    let n = f.hauteur * f.largeur;
    let mut h_dom = vec![0.0_f64; n];
    let mut densites: Vec<Vec<f64>> = classes.iter().map(|a| vec![0.0_f64; n * a]).collect();
    let mut remplies = vec![false; n];
    let mut arbres = EtatArbres::vide();
    for dalle in dalles.iter().filter(|d| recouvre(d, f)) {
        let (voisine, decalages) = lire(racine, annee, dalle, cle)?;
        for (i, globale) in voisine.cellules.iter().enumerate() {
            let (ligne, colonne) = (*globale as usize / largeur_grille, *globale as usize % largeur_grille);
            if ligne < f.ligne || ligne >= f.ligne + f.hauteur || colonne < f.colonne || colonne >= f.colonne + f.largeur {
                continue;
            }
            let locale = (ligne - f.ligne) * f.largeur + (colonne - f.colonne);
            h_dom[locale] = voisine.h_dom[i];
            for (c, a) in classes.iter().enumerate() {
                densites[c][locale * a..(locale + 1) * a].copy_from_slice(&voisine.densites[c][i * a..(i + 1) * a]);
            }
            remplies[locale] = true;
            for rang in decalages[i]..decalages[i + 1] {
                let v = &voisine.arbres;
                arbres.numero.push(v.numero[rang]);
                arbres.tree_id.push(v.tree_id[rang].clone());
                arbres.espece.push(v.espece[rang].clone());
                arbres.espece_packee.push(v.espece_packee[rang]);
                arbres.cellule.push(locale as u64);
                arbres.x.push(v.x[rang]);
                arbres.y.push(v.y[rang]);
                arbres.d130.push(v.d130[rang]);
                arbres.h.push(v.h[rang]);
                arbres.vivant.push(v.vivant[rang]);
            }
        }
    }
    if let Some(manquante) = remplies.iter().position(|r| !r) {
        return Err(Erreur::interne(format!(
            "état du massif par dalles : la cellule {manquante} de la fenêtre n'est dans aucun fichier de l'année {annee}"
        )));
    }
    Ok((arbres.range_par_cellule_et_numero(), h_dom, densites))
}

/// Ce que la reprise garde de chaque année : la clé du calcul, les comptes et les signalements.
#[derive(serde::Serialize, serde::Deserialize)]
struct ResultatDeLAnnee {
    cle: String,
    comptes: Comptes,
    signalements: Vec<Signalement>,
}

fn chemin_du_resultat(racine: &Path, annee: i32) -> PathBuf {
    racine.join(format!("resultat-{annee}.json"))
}

fn ranger_le_resultat(racine: &Path, annee: i32, cle: &str, comptes: &Comptes, signalements: &[Signalement]) -> Result<(), Erreur> {
    let chemin = chemin_du_resultat(racine, annee);
    let provisoire = chemin.with_extension("tmp");
    let octets = serde_json::to_vec(&serde_json::json!({ "cle": cle, "comptes": comptes, "signalements": signalements }))
        .map_err(|e| Erreur::interne(format!("reprise : résultat de l'année {annee} : {e}")))?;
    std::fs::write(&provisoire, octets).map_err(|e| erreur_io(&provisoire, e))?;
    std::fs::rename(&provisoire, &chemin).map_err(|e| erreur_io(&chemin, e))
}

/// Le marqueur d'état d'une année : la clé unique du calcul et l'année, donc jamais celui d'un autre calcul.
fn cle_de_l_annee(cle: &str, annee: i32) -> String {
    format!("{cle}-{annee}")
}

/// Les années déjà calculées d'un état conservé : `(dernière année complète, comptes et signalements cumulés)`, ou `None` si rien
/// ne peut être repris (pas d'état, autre clé, état de la dernière année incomplet).
fn lire_la_reprise(racine: &Path, dalles: &[Dalle], t0: i32, annees: u32, cle: &str) -> Option<(i32, Comptes, Vec<Signalement>)> {
    let mut comptes = Comptes::default();
    let mut signalements = Vec::new();
    let mut derniere = t0;
    for annee in t0..=(t0 + annees as i32) {
        let lu = std::fs::read(chemin_du_resultat(racine, annee)).ok().and_then(|o| serde_json::from_slice::<ResultatDeLAnnee>(&o).ok());
        match lu {
            Some(r) if r.cle == cle => {
                comptes.ajouter(&r.comptes);
                signalements.extend(r.signalements);
                derniere = annee;
            }
            _ if annee == t0 => return None,
            _ => break,
        }
    }
    let cle_etat = cle_de_l_annee(cle, derniere);
    let complet = dalles.iter().all(|d| catalogue::est_fait(&catalogue::dossier_de_dalle(racine, derniere, d), &cle_etat));
    complet.then_some((derniere, comptes, signalements))
}

/// Tout ce que le calcul d'une année par dalles lit sans le changer.
struct Contexte<'a> {
    racine: &'a Path,
    dossier: &'a Path,
    cellules: &'a Cellules,
    modeles: &'a Modeles,
    regeneration: &'a Regeneration,
    graine: u64,
    decoupage: Decoupage,
    dalles: Vec<Dalle>,
    classes: Vec<usize>,
    cle: &'a str,
}

/// Une fenêtre lue depuis le disque, prête à calculer.
struct FenetreDisque {
    statique: crate::massif_dalles::FenetreStatique,
    arbres: EtatArbres,
    h_dom: EtatCellules,
    semis: EtatSemis,
}

fn preparer(c: &Contexte, annee_lue: i32, dalle: &Dalle) -> Result<FenetreDisque, Erreur> {
    let f = c.decoupage.fenetre(dalle);
    let statique = fenetre_statique(c.cellules, c.regeneration, dalle, &f)?;
    let (arbres, h_dom, densites) =
        fenetre(c.racine, annee_lue, &c.dalles, &f, c.decoupage.largeur, &c.classes, &cle_de_l_annee(c.cle, annee_lue))?;
    Ok(FenetreDisque { statique, arbres, h_dom: EtatCellules { h_dom }, semis: EtatSemis { classes: c.classes.clone(), densites } })
}

/// Le pas de l'année `annee` : lit l'état de `annee - 1`, écrit celui de `annee` et (si `ecrire_sorties`) les sorties de chaque
/// dalle. Mêmes calculs que [`crate::massif_dalles::pas_annuel_cohortes_par_dalles`], mais une seule fenêtre en mémoire.
fn pas_de_l_annee(c: &Contexte, annee: i32, ecrire_sorties: bool) -> Result<(Comptes, Vec<Signalement>, u64, u64), Erreur> {
    // Passe 1 : le maximum de |Q| de toute la grille, par essence candidate.
    let mut maxima = vec![0.0_f64; c.modeles.candidates.len()];
    for dalle in &c.dalles {
        let f = preparer(c, annee - 1, dalle)?;
        let locaux = pas::maxima_des_arrivees(&f.arbres, &f.statique.cellules, c.modeles, &f.statique.regeneration, &f.statique.est_coeur)?;
        for (m, l) in maxima.iter_mut().zip(locaux) {
            *m = m.max(l);
        }
    }
    // Passe 2 : le pas de chaque dalle, avec ce maximum imposé ; l'état et les sorties de la dalle sont écrits aussitôt.
    let mut comptes = Comptes::default();
    let mut signalements: Vec<Signalement> = Vec::new();
    let cle_annee = cle_de_l_annee(c.cle, annee);
    let mut lignes: u64 = 0;
    let mut vivants_ecrits: u64 = 0;
    for (index, dalle) in c.dalles.iter().enumerate() {
        let mut f = preparer(c, annee - 1, dalle)?;
        f.statique.regeneration.maximum_impose = Some(maxima.clone());
        let (resultat, semis_fin) =
            pas::pas_annuel_cohortes(&f.arbres, &f.statique.cellules, &f.h_dom, c.modeles, c.graine, annee, &f.statique.regeneration, &f.semis)?;
        comptes.ajouter(&resultat.comptes);
        let mut de_la_fenetre = resultat.signalements.clone();
        crate::ser::globaliser_les_signalements(&mut de_la_fenetre, &f.statique.globales);
        signalements.extend(de_la_fenetre);
        // Les cellules et les arbres du cœur (ceux de la bande appartiennent aux dalles voisines).
        let coeur: Vec<usize> = (0..f.statique.globales.len()).filter(|l| f.statique.est_coeur[*l]).collect();
        let en_globales = |locale: u64| f.statique.globales[locale as usize] as u64;
        let mut rangs: Vec<usize> = (0..resultat.etat.len()).filter(|r| f.statique.est_coeur[resultat.etat.cellule[*r] as usize]).collect();
        // Ordre de l'état : (cellule, numéro), la cellule locale croissant avec la cellule globale dans le cœur.
        rangs.sort_by_key(|r| (resultat.etat.cellule[*r], resultat.etat.numero[*r]));
        let mut du_coeur = resultat.etat.extraire(&rangs);
        for cellule in du_coeur.cellule.iter_mut() {
            *cellule = en_globales(*cellule);
        }
        let cellules_du_coeur: Vec<u64> = coeur.iter().map(|l| en_globales(*l as u64)).collect();
        let h_dom_coeur: Vec<f64> = coeur.iter().map(|l| resultat.cellules.h_dom[*l]).collect();
        let densites_coeur: Vec<Vec<f64>> = c
            .classes
            .iter()
            .enumerate()
            .map(|(cand, a)| {
                let mut d = Vec::with_capacity(coeur.len() * a);
                for l in &coeur {
                    d.extend_from_slice(semis_fin.de(cand, *l));
                }
                d
            })
            .collect();
        // Sorties : tous les arbres du cœur (morts de l'année compris), avec hcb et cw.
        if ecrire_sorties {
            let hcb: Vec<f64> = rangs.iter().map(|r| resultat.hcb[*r]).collect();
            let cw: Vec<f64> = rangs.iter().map(|r| resultat.cw[*r]).collect();
            let semis_coeur = EtatSemis { classes: c.classes.clone(), densites: densites_coeur.clone() };
            lignes += sorties::ecrire_annee_massif_dalle(
                c.dossier,
                annee,
                index,
                &du_coeur,
                &hcb,
                &cw,
                &cellules_du_coeur,
                &h_dom_coeur,
                c.modeles,
                c.regeneration,
                &semis_coeur,
                &c.cellules.geometrie,
            )?;
        }
        // État de la fin d'année : les arbres vivants seulement (comme `retirer_morts` en tête d'année).
        let mut vivants = du_coeur;
        vivants.retirer_morts();
        let etat = EtatDalleMassif { cellules: cellules_du_coeur, h_dom: h_dom_coeur, densites: densites_coeur, arbres: vivants };
        vivants_ecrits += etat.arbres.len() as u64;
        ecrire(c.racine, annee, dalle, &etat, &cle_annee)?;
    }
    Ok((comptes, signalements, lignes, vivants_ecrits))
}

/// Range l'état de t0 (toute la grille, déjà en mémoire) dalle par dalle sur disque.
fn ranger_t0(c: &Contexte, annee: i32, etat: &EtatArbres, hdom: &[f64], semis: &EtatSemis) -> Result<(), Erreur> {
    let largeur = c.decoupage.largeur;
    let cle_annee = cle_de_l_annee(c.cle, annee);
    // Index des arbres par cellule : un seul tri de l'état, puis une coupe par dalle.
    let rangs = etat.rangs_par_cellule_et_numero();
    for dalle in &c.dalles {
        let cellules = cellules_du_coeur(dalle, largeur);
        let mut arbres_rangs = Vec::new();
        for cellule in &cellules {
            let debut = rangs.partition_point(|r| etat.cellule[*r] < *cellule);
            let fin = rangs.partition_point(|r| etat.cellule[*r] <= *cellule);
            arbres_rangs.extend_from_slice(&rangs[debut..fin]);
        }
        let mut arbres = etat.extraire(&arbres_rangs);
        arbres.retirer_morts();
        let densites = c
            .classes
            .iter()
            .enumerate()
            .map(|(cand, a)| {
                let mut d = Vec::with_capacity(cellules.len() * a);
                for cellule in &cellules {
                    d.extend_from_slice(semis.de(cand, *cellule as usize));
                }
                d
            })
            .collect();
        let h_dom = cellules.iter().map(|cellule| hdom[*cellule as usize]).collect();
        ecrire(c.racine, annee, dalle, &EtatDalleMassif { cellules, h_dom, densites, arbres }, &cle_annee)?;
    }
    Ok(())
}

/// La clé unique du calcul : paramètres, version du moteur, t0 et empreinte des fichiers d'entrée, côté de dalle.
pub fn cle_du_calcul(entrees: &crate::entrees::Entrees, lancement: &Lancement, cote: usize) -> String {
    catalogue::cle_de_reprise(
        &lancement.config_sha256,
        env!("CARGO_PKG_VERSION"),
        &format!("t0={};fichiers={}", entrees.reglages.t0, entrees.empreinte_des_fichiers),
        cote,
    )
}

/// Les gardes du lancement, avant toute écriture d'état : le plafond `simulate.tiling.memory_ceiling_gb` contre l'estimation
/// prudente des années par dalles ([`crate::memoire::estimer_massif_annees_par_dalles`]), la place libre du disque contre
/// l'état de deux années.
pub fn verifier_les_gardes(
    entrees: &crate::entrees::Entrees,
    regeneration: &Regeneration,
    bandes: usize,
    dossier: &Path,
    cote: usize,
) -> Result<(), Erreur> {
    let bande = regeneration.plan.demi_largeur.max(1) as u64;
    let estimation = estimation_des_annees(entrees, regeneration, bandes, cote)?;
    if let Some(plafond) = entrees.plafond_memoire_octets {
        if estimation > plafond {
            return Err(Erreur::memoire_insuffisante(format!(
                "niveau massif par dalles : l'estimation prudente de la mémoire des années ({estimation} octets, dalles de {cote} cellules, \
                 bande de {bande}) dépasse simulate.tiling.memory_ceiling_gb ({plafond} octets) ; réduire tiling_cells ou relever le \
                 plafond, rien n'est lancé"
            )));
        }
    }
    let classes: u64 = regeneration.parametres.iter().map(|p| p.classes() as u64).sum();
    let cellules = entrees.grille.nombre_cellules() as u64;
    let par_annee = crate::memoire::octets_etat_sur_disque(entrees.arbres.len() as u64, texte_par_arbre_borne(entrees), cellules, entrees.grille.nombre_valides() as u64, classes, u64::from(entrees.reglages.years));
    let libre = match entrees.disque_libre_simule {
        Some(simule) => simule,
        None => catalogue::disque_libre_octets(dossier)?,
    };
    // Niveau massif : pas de plancher fixe (celui de 60 Go est celui de C20, au niveau SER) ; la place pour deux années d'état suffit.
    catalogue::verifier_disque_pour(libre, 2 * par_annee, dossier)
}

/// Octets de travail de la FFT d'une fenêtre : tableaux de travail, plus un spectre de noyau par essence.
fn octets_fft_de_la_fenetre(regeneration: &Regeneration, cote: usize) -> Result<u64, Erreur> {
    let k = regeneration.plan.demi_largeur;
    let cote_fenetre = (cote + 2 * k.max(1)).min(regeneration.plan.largeur.max(regeneration.plan.hauteur));
    let plan = crate::dispersion::PlanDispersion::nouveau(
        cote_fenetre.min(regeneration.plan.largeur),
        cote_fenetre.min(regeneration.plan.hauteur),
        k,
    )?;
    Ok(plan.octets_de_travail() + regeneration.noyaux.len() as u64 * plan.octets_spectre())
}

fn texte_par_arbre_borne(entrees: &crate::entrees::Entrees) -> u64 {
    sorties::texte_par_arbre(&entrees.arbres)
}

/// L'estimation prudente de la mémoire des années du niveau massif par dalles (voir [`crate::memoire::estimer_massif_annees_par_dalles`]).
pub fn estimation_des_annees(entrees: &crate::entrees::Entrees, regeneration: &Regeneration, bandes: usize, cote: usize) -> Result<u64, Erreur> {
    let bande = regeneration.plan.demi_largeur.max(1) as u64;
    let classes: u64 = regeneration.parametres.iter().map(|p| p.classes() as u64).sum();
    crate::memoire::estimer_massif_annees_par_dalles(
        &crate::memoire::BesoinMassifDalles {
            arbres: entrees.arbres.len() as u64,
            texte_par_arbre: texte_par_arbre_borne(entrees),
            cellules_grille: entrees.grille.nombre_cellules() as u64,
            classes_de_semis: classes,
            bandes: bandes as u64,
            octets_fft_fenetre: octets_fft_de_la_fenetre(regeneration, cote)?,
            cellules_valides: entrees.grille.nombre_valides() as u64,
            annees: u64::from(entrees.reglages.years),
        },
        cote as u64,
        bande,
    )
}

/// Vérifie, chaque année, que le nombre RÉEL d'arbres vivants reste sous la borne de l'estimation de mémoire
/// ([`crate::memoire::arbres_bornes`]) : la borne de 40 arbres par cellule est une observation (grille fictive, paramètres provisoires)
/// qui dépend de la mortalité et des paramètres ; au-delà, l'estimation ne vaut plus. Refus propre (code 4) avant de manquer de
/// mémoire ; l'état de l'année est déjà rangé : on peut relancer avec un plafond plus large ou des dalles plus petites.
pub fn verifier_le_nombre_d_arbres(reels: u64, arbres_t0: u64, cellules_valides: u64, annees: u64, annee: i32) -> Result<(), Erreur> {
    let borne = crate::memoire::arbres_bornes(arbres_t0, cellules_valides, annees);
    if reels > borne {
        return Err(Erreur::memoire_insuffisante(format!(
            "niveau massif par dalles : {reels} arbres vivants à la fin de l'année {annee}, au-dessus de la borne de {borne} arbres de \
             l'estimation de mémoire (au plus {} par cellule valide, mesuré sur une grille d'essai : cette valeur dépend de la mortalité \
             et des paramètres) ; l'estimation de mémoire ne vaut plus, rien n'est plus calculé (l'état est conservé)",
            crate::memoire::ARBRES_PAR_CELLULE_PLAFOND
        )));
    }
    Ok(())
}

/// Le niveau massif en mode `cohorts` calculé par dalles, état sur disque : t0 (en mémoire, puis rangé par dalles), les pas, la
/// reprise. Même rôle et mêmes sorties que `sorties::boucle` ; rend les comptes, les signalements, le nombre de lignes d'arbres
/// écrites et la plus grande estimation de mémoire.
pub fn boucle_sur_disque(
    entrees: &crate::entrees::Entrees,
    cellules: &Cellules,
    modeles: &Modeles,
    regeneration: &Regeneration,
    lancement: &Lancement,
    dossier: &Path,
    cote: usize,
) -> Result<(Comptes, Vec<Signalement>, u64, u64), Erreur> {
    let racine = dossier.join("etat_dalles");
    verifier_les_gardes(entrees, regeneration, cellules.nombre_bandes, dossier, cote)?;
    let resultat = boucle_et_reprise(entrees, cellules, modeles, regeneration, lancement, dossier, &racine, cote);
    if resultat.is_ok() {
        let _ = std::fs::remove_dir_all(&racine);
    } else if racine.exists() {
        eprintln!(
            "[simulate] niveau massif par dalles : arrêt sur erreur ; l'état par dalles est CONSERVÉ dans {} ; relancer le même calcul \
             (mêmes entrées, même tiling_cells) le reprend après la dernière année complète",
            racine.display()
        );
    }
    resultat
}

#[allow(clippy::too_many_arguments)]
fn boucle_et_reprise(
    entrees: &crate::entrees::Entrees,
    cellules: &Cellules,
    modeles: &Modeles,
    regeneration: &Regeneration,
    lancement: &Lancement,
    dossier: &Path,
    racine: &Path,
    cote: usize,
) -> Result<(Comptes, Vec<Signalement>, u64, u64), Erreur> {
    let reglages = &entrees.reglages;
    let t0 = reglages.t0;
    let g: &GeometrieGrille = &cellules.geometrie;
    let bande = regeneration.plan.demi_largeur.max(1);
    let decoupage = Decoupage::nouveau(g.largeur, g.hauteur, cote, bande)?;
    let dalles = decoupage.dalles();
    let cle = cle_du_calcul(entrees, lancement, cote);
    let classes: Vec<usize> = (0..modeles.candidates.len())
        .map(|i| regeneration.parametres[i].classes())
        .collect();
    let contexte = Contexte {
        racine,
        dossier,
        cellules,
        modeles,
        regeneration,
        graine: reglages.seed,
        decoupage,
        dalles: dalles.clone(),
        classes,
        cle: &cle,
    };
    let estimee = estimation_des_annees(entrees, regeneration, cellules.nombre_bandes, cote)?;
    let mut lignes: u64 = 0;
    let (mut comptes, mut signalements, derniere): (Comptes, Vec<Signalement>, i32);
    let reprise = if racine.exists() { lire_la_reprise(racine, &dalles, t0, reglages.years, &cle) } else { None };
    if let Some((annee_reprise, c, s)) = reprise {
        eprintln!("[simulate] niveau massif par dalles : REPRISE après l'année {annee_reprise} (état conservé dans {})", racine.display());
        comptes = c;
        signalements = s;
        derniere = annee_reprise;
        if derniere > t0 {
            let dossiers: Vec<PathBuf> = dalles.iter().map(|d| catalogue::dossier_de_dalle(racine, derniere, d)).collect();
            catalogue::supprimer_annee_precedente(&racine.join((derniere - 1).to_string()), &dossiers, &cle_de_l_annee(&cle, derniere))?;
        }
        // Les sorties des années à refaire (écrites en partie avant la coupure) sont retirées.
        for annee in (derniere + 1)..=(t0 + reglages.years as i32) {
            for sous in ["trees", "cells"] {
                let _ = std::fs::remove_dir_all(dossier.join(sous).join(format!("year={annee}")));
            }
        }
        // Les lignes déjà écrites des années reprises ne sont pas recomptées : `lignes` ne couvre que ce lancement.
    } else {
        // Rien à reprendre (pas d'état, autre clé, état incomplet) : l'état ET les sorties de la tentative précédente sont retirés.
        let _ = std::fs::remove_dir_all(racine);
        for sous in ["trees", "cohorts", "cells"] {
            let _ = std::fs::remove_dir_all(dossier.join(sous));
        }
        comptes = Comptes::default();
        signalements = Vec::new();
        let mut etat = entrees.arbres.clone();
        if lancement.inject_nan == Some(t0) {
            sorties::injecter_nan(&mut etat);
        }
        let mut resultat = pas::initialiser_t0(&etat, cellules, modeles, t0)?;
        let (initial, sorties_t0) = pas::etat_semis_initial(&resultat, cellules, modeles, regeneration, t0)?;
        resultat.comptes.sorties_domaine.ajouter(&sorties_t0);
        let hors = pas::signalements_t0_cohortes(&resultat, cellules, modeles, regeneration, t0)?;
        resultat.signalements.extend(hors);
        let resume_t0 = sorties::resume_semis(modeles, Some(regeneration), Some(&initial));
        lignes += sorties::ecrire_annee(dossier, t0, &resultat, g, resume_t0.as_ref())?;
        comptes.ajouter(&resultat.comptes);
        signalements.extend(resultat.signalements.iter().cloned());
        ranger_t0(&contexte, t0, &resultat.etat, &resultat.cellules.h_dom, &initial)?;
        ranger_le_resultat(racine, t0, &cle, &resultat.comptes, &resultat.signalements)?;
        derniere = t0;
    }
    let index = Decoupage::nouveau(g.largeur, g.hauteur, cote, bande)?;
    let deja: Vec<i32> = (t0..=derniere).collect();
    catalogue::ecrire_le_catalogue_de_zone(dossier, &cle, env!("CARGO_PKG_VERSION"), &index, &deja, false)?;
    eprintln!(
        "[simulate] niveau massif par dalles : t0 = {t0} : {} dalles de côté {cote} sur disque ; estimation prudente des années {estimee} octets",
        dalles.len()
    );
    let mesure_des_annees = crate::ser::commencer_la_mesure_du_pic_des_annees();
    for rang in (derniere - t0 + 1)..=(reglages.years as i32) {
        let annee = t0 + rang;
        if crate::ser::interruption_avant_demandee(dossier, annee) {
            return Err(Erreur::interne(format!("interruption demandée avant l'année {annee} (essai)")));
        }
        let debut = Instant::now();
        let (c, s, l, vivants) = pas_de_l_annee(&contexte, annee, true)?;
        lignes += l;
        verifier_le_nombre_d_arbres(vivants, entrees.arbres.len() as u64, entrees.grille.nombre_valides() as u64, rang as u64, annee)?;
        ranger_le_resultat(racine, annee, &cle, &c, &s)?;
        if crate::ser::interruption_apres_demandee(dossier, annee) {
            return Err(Erreur::interne(format!("interruption demandée après le rangement de l'année {annee} (essai)")));
        }
        let dossiers: Vec<PathBuf> = dalles.iter().map(|d| catalogue::dossier_de_dalle(racine, annee, d)).collect();
        catalogue::supprimer_annee_precedente(&racine.join((annee - 1).to_string()), &dossiers, &cle_de_l_annee(&cle, annee))?;
        comptes.ajouter(&c);
        signalements.extend(s);
        eprintln!(
            "[simulate] niveau massif par dalles : année {annee} ({rang}/{}) : {:.3} s",
            reglages.years,
            debut.elapsed().as_secs_f64()
        );
    }
    if mesure_des_annees {
        if let Some(pic) = crate::ser::pic_de_memoire_residente_octets() {
            eprintln!("[simulate] niveau massif par dalles : pic de mémoire résidente des années : {pic} octets");
        }
    }
    let toutes: Vec<i32> = (t0..=t0 + reglages.years as i32).collect();
    catalogue::ecrire_le_catalogue_de_zone(dossier, &cle, env!("CARGO_PKG_VERSION"), &index, &toutes, true)?;
    Ok((comptes, signalements, lignes, estimee))
}
