//! Le pas annuel du niveau massif (arbres) calculé dalle par dalle (mission 210, étape 9 ; plan
//! `docs/plans/c20-catalogue-de-dalles.md`, avenant à l'ADR 0006). Il code, pour le niveau massif, le calcul par dalles que
//! [`crate::ser`] code pour le niveau SER (BRIEF §7 : une grille trop grande pour la mémoire).
//!
//! # Principe
//!
//! La fenêtre d'une dalle est son cœur élargi d'une **bande** de cellules (au moins K, la demi-largeur du noyau de dispersion, et
//! au moins 1, la portée de 15 m de la concurrence à 20 m). Dans la fenêtre, seules les cellules du cœur sont **simulées**
//! (`Cellules::simulee`) : celles de la bande ne sont que des sources (graines, concurrence), comme la zone tampon du massif ;
//! leurs comptes et leurs signalements ne sont donc pas comptés deux fois. Les identités (numéro d'arbre, `tree_id` des recrues,
//! tirage du nombre de recrues) gardent le `cell_id` de la grille entière (`Cellules::identifiants_globaux`) : elles ne
//! dépendent pas du découpage. La règle |Q| prend le maximum de **toute la grille** : première passe sur toutes les dalles
//! ([`crate::pas::maxima_des_arrivees`]), puis imposé aux fenêtres.
//!
//! # Limites
//!
//! - Cette version garde l'état de toute la grille **en mémoire** : elle sert de référence aux tests (l'invariance contre le
//!   seul tenant) et de base à [`crate::massif_disque`], qui range l'état des arbres et des semis sur disque, dalle par dalle,
//!   avec la reprise ; c'est ce dernier que `tiling_cells` met en œuvre (mission 223). Seule la préparation de la fenêtre
//!   ([`fenetre_statique`]) leur est commune.
//! - Dans cette version de référence, chaque fenêtre balaie tous les arbres de l'état ; la version sur disque les indexe par dalle.
//! - `valeurs_mises_a_zero` est la somme des fenêtres, non invariante (exception de la spec, comme au niveau SER).

use crate::catalogue::{Decoupage, Fenetre};
use crate::concurrence::GeometrieGrille;
use crate::controles::{Comptes, Signalement};
use crate::dispersion::PlanDispersion;
use crate::erreurs::Erreur;
use crate::etat::EtatArbres;
use crate::pas::{self, Cellules, EtatCellules, EtatSemis, Modeles, Regeneration};

/// Ce que rend un pas par dalles : l'état de toute la grille à la fin de l'année.
#[derive(Debug, Clone)]
pub struct ResultatMassifDalles {
    pub etat: EtatArbres,
    pub h_dom: Vec<f64>,
    pub semis: EtatSemis,
    pub comptes: Comptes,
    pub signalements: Vec<Signalement>,
}

/// Une fenêtre prête à calculer.
struct FenetreMassif {
    cellules: Cellules,
    h_dom: EtatCellules,
    /// `cell_id` de la grille entière de chaque cellule de la fenêtre.
    globales: Vec<usize>,
    est_coeur: Vec<bool>,
    etat: EtatArbres,
    semis: EtatSemis,
    regeneration: Regeneration,
}

/// Ce qui ne change pas d'une année à l'autre dans une fenêtre : couches rognées, identités globales, cœur, plan de dispersion.
pub(crate) struct FenetreStatique {
    pub cellules: Cellules,
    pub globales: Vec<usize>,
    pub est_coeur: Vec<bool>,
    pub regeneration: Regeneration,
}

pub(crate) fn fenetre_statique(
    cellules: &Cellules,
    regeneration: &Regeneration,
    dalle: &crate::catalogue::Dalle,
    fenetre: &Fenetre,
) -> Result<FenetreStatique, Erreur> {
    let g = &cellules.geometrie;
    let mut globales = Vec::with_capacity(fenetre.hauteur * fenetre.largeur);
    let mut est_coeur = Vec::with_capacity(globales.capacity());
    for ligne in fenetre.ligne..fenetre.ligne + fenetre.hauteur {
        for colonne in fenetre.colonne..fenetre.colonne + fenetre.largeur {
            globales.push(ligne * g.largeur + colonne);
            est_coeur.push(
                ligne >= dalle.ligne && ligne < dalle.ligne + dalle.hauteur && colonne >= dalle.colonne && colonne < dalle.colonne + dalle.largeur,
            );
        }
    }
    let rogner = |v: &Vec<f64>| globales.iter().map(|c| v[*c]).collect::<Vec<f64>>();
    let nb = cellules.nombre_bandes;
    let mut site_potential = Vec::with_capacity(globales.len() * nb);
    for c in &globales {
        site_potential.extend_from_slice(&cellules.site_potential[c * nb..(c + 1) * nb]);
    }
    let geometrie = GeometrieGrille::nouvelle(
        fenetre.largeur,
        fenetre.hauteur,
        g.origine_x + fenetre.colonne as f64 * g.pas,
        g.origine_y - fenetre.ligne as f64 * g.pas,
        g.pas,
    )?;
    let cellules_fenetre = Cellules {
        geometrie,
        simulee: globales.iter().zip(&est_coeur).map(|(c, coeur)| cellules.simulee[*c] && *coeur).collect(),
        h0: rogner(&cellules.h0),
        chm_date: rogner(&cellules.chm_date),
        trophic: rogner(&cellules.trophic),
        hydric: rogner(&cellules.hydric),
        bioclim: rogner(&cellules.bioclim),
        ser_code: globales.iter().map(|c| cellules.ser_code[*c].clone()).collect(),
        site_potential,
        nombre_bandes: nb,
        bande_par_essence: cellules.bande_par_essence.clone(),
        identifiants_globaux: Some(globales.iter().map(|c| *c as u64).collect()),
    };
    let plan = PlanDispersion::nouveau(fenetre.largeur, fenetre.hauteur, regeneration.plan.demi_largeur)?;
    let mut spectres = Vec::with_capacity(regeneration.noyaux.len());
    for noyau in &regeneration.noyaux {
        spectres.push(plan.spectre(noyau)?);
    }
    let mut regeneration_fenetre = regeneration.clone();
    regeneration_fenetre.plan = plan;
    regeneration_fenetre.spectres = spectres;
    regeneration_fenetre.decoupage = None;
    regeneration_fenetre.maximum_impose = None;
    Ok(FenetreStatique { cellules: cellules_fenetre, globales, est_coeur, regeneration: regeneration_fenetre })
}

fn preparer_fenetre_massif(
    etat: &EtatArbres,
    cellules: &Cellules,
    hdom: &EtatCellules,
    semis: &EtatSemis,
    regeneration: &Regeneration,
    dalle: &crate::catalogue::Dalle,
    fenetre: &Fenetre,
) -> Result<FenetreMassif, Erreur> {
    let FenetreStatique { cellules: cellules_fenetre, globales, est_coeur, regeneration: regeneration_fenetre } =
        fenetre_statique(cellules, regeneration, dalle, fenetre)?;
    let rogner = |v: &Vec<f64>| globales.iter().map(|c| v[*c]).collect::<Vec<f64>>();
    // Les arbres de la fenêtre, avec la cellule de la fenêtre ; le numéro (identité) est celui de la grille entière.
    let mut locale_de = std::collections::HashMap::with_capacity(globales.len());
    for (locale, globale) in globales.iter().enumerate() {
        locale_de.insert(*globale as u64, locale as u64);
    }
    let mut arbres = EtatArbres::vide();
    for rang in 0..etat.len() {
        if let Some(locale) = locale_de.get(&etat.cellule[rang]) {
            arbres.numero.push(etat.numero[rang]);
            arbres.tree_id.push(etat.tree_id[rang].clone());
            arbres.espece.push(etat.espece[rang].clone());
            arbres.espece_packee.push(etat.espece_packee[rang]);
            arbres.cellule.push(*locale);
            arbres.x.push(etat.x[rang]);
            arbres.y.push(etat.y[rang]);
            arbres.d130.push(etat.d130[rang]);
            arbres.h.push(etat.h[rang]);
            arbres.vivant.push(etat.vivant[rang]);
        }
    }
    let mut densites = Vec::with_capacity(semis.classes.len());
    for (candidat, a) in semis.classes.iter().enumerate() {
        let mut d = Vec::with_capacity(globales.len() * a);
        for c in &globales {
            d.extend_from_slice(&semis.densites[candidat][c * a..(c + 1) * a]);
        }
        densites.push(d);
    }
    Ok(FenetreMassif {
        cellules: cellules_fenetre,
        h_dom: EtatCellules { h_dom: rogner(&hdom.h_dom) },
        globales,
        est_coeur,
        etat: arbres,
        semis: EtatSemis { classes: semis.classes.clone(), densites },
        regeneration: regeneration_fenetre,
    })
}

/// Le pas annuel du niveau massif en mode `cohorts`, dalle par dalle, avec une bande d'échange de `bande` cellules. Rend l'état
/// de toute la grille ; mêmes résultats que [`pas::pas_annuel_cohortes`] (arbres et semis aux arrondis de la FFT près ; comptes,
/// signalements et totaux des seules cellules de cœur). `bande` doit valoir au moins K (demi-largeur du noyau) et 1 (concurrence).
pub fn pas_annuel_cohortes_par_dalles(
    etat: &EtatArbres,
    cellules: &Cellules,
    hdom: &EtatCellules,
    modeles: &Modeles,
    graine: u64,
    annee: i32,
    regeneration: &Regeneration,
    semis_debut: &EtatSemis,
    cote: usize,
    bande: usize,
) -> Result<ResultatMassifDalles, Erreur> {
    let k = regeneration.plan.demi_largeur;
    if bande < k.max(1) {
        return Err(Erreur::entree_refusee(format!(
            "pas annuel du massif par dalles : bande d'échange de {bande} cellule(s) < max(K = {k}, 1) : les graines ou les voisins \
             venus d'au-delà de la bande seraient perdus, le résultat dépendrait du découpage"
        )));
    }
    pas_annuel_cohortes_par_dalles_sans_garde(etat, cellules, hdom, modeles, graine, annee, regeneration, semis_debut, cote, bande)
}

/// Comme [`pas_annuel_cohortes_par_dalles`] mais SANS refuser une bande trop étroite : pour le test de mutation seulement.
#[doc(hidden)]
pub fn pas_annuel_cohortes_par_dalles_sans_garde(
    etat: &EtatArbres,
    cellules: &Cellules,
    hdom: &EtatCellules,
    modeles: &Modeles,
    graine: u64,
    annee: i32,
    regeneration: &Regeneration,
    semis_debut: &EtatSemis,
    cote: usize,
    bande: usize,
) -> Result<ResultatMassifDalles, Erreur> {
    let g = &cellules.geometrie;
    let decoupage = Decoupage::nouveau(g.largeur, g.hauteur, cote, bande)?;
    let dalles = decoupage.dalles();
    // Passe 1 : le maximum de |Q| de toute la grille, par essence candidate.
    let mut maxima = vec![0.0_f64; modeles.candidates.len()];
    for dalle in &dalles {
        let f = preparer_fenetre_massif(etat, cellules, hdom, semis_debut, regeneration, dalle, &decoupage.fenetre(dalle))?;
        let locaux = pas::maxima_des_arrivees(&f.etat, &f.cellules, modeles, &f.regeneration, &f.est_coeur)?;
        for (m, l) in maxima.iter_mut().zip(locaux) {
            *m = m.max(l);
        }
    }
    // Passe 2 : le pas de chaque dalle, avec ce maximum imposé.
    let mut h_dom = hdom.h_dom.clone();
    let mut semis = semis_debut.clone();
    let mut comptes = Comptes::default();
    let mut signalements: Vec<Signalement> = Vec::new();
    let mut nouveaux = EtatArbres::vide();
    for dalle in &dalles {
        let mut f = preparer_fenetre_massif(etat, cellules, hdom, semis_debut, regeneration, dalle, &decoupage.fenetre(dalle))?;
        f.regeneration.maximum_impose = Some(maxima.clone());
        let (resultat, semis_fin) =
            pas::pas_annuel_cohortes(&f.etat, &f.cellules, &f.h_dom, modeles, graine, annee, &f.regeneration, &f.semis)?;
        comptes.ajouter(&resultat.comptes);
        let mut de_la_fenetre = resultat.signalements;
        crate::ser::globaliser_les_signalements(&mut de_la_fenetre, &f.globales);
        signalements.extend(de_la_fenetre);
        for (locale, globale) in f.globales.iter().enumerate() {
            if !f.est_coeur[locale] {
                continue;
            }
            h_dom[*globale] = resultat.cellules.h_dom[locale];
            for (candidat, a) in semis.classes.clone().iter().enumerate() {
                semis.densites[candidat][globale * a..(globale + 1) * a].copy_from_slice(semis_fin.de(candidat, locale));
            }
        }
        for rang in 0..resultat.etat.len() {
            let locale = resultat.etat.cellule[rang] as usize;
            if !f.est_coeur[locale] {
                continue;
            }
            let e = &resultat.etat;
            nouveaux.numero.push(e.numero[rang]);
            nouveaux.tree_id.push(e.tree_id[rang].clone());
            nouveaux.espece.push(e.espece[rang].clone());
            nouveaux.espece_packee.push(e.espece_packee[rang]);
            nouveaux.cellule.push(f.globales[locale] as u64);
            nouveaux.x.push(e.x[rang]);
            nouveaux.y.push(e.y[rang]);
            nouveaux.d130.push(e.d130[rang]);
            nouveaux.h.push(e.h[rang]);
            nouveaux.vivant.push(e.vivant[rang]);
        }
    }
    // Ordre de l'état : (cellule, numéro), comme un état d'un seul tenant relu après tri.
    let mut ordre: Vec<usize> = (0..nouveaux.len()).collect();
    ordre.sort_by_key(|r| (nouveaux.cellule[*r], nouveaux.numero[*r]));
    let mut trie = EtatArbres::vide();
    for r in ordre {
        trie.numero.push(nouveaux.numero[r]);
        trie.tree_id.push(nouveaux.tree_id[r].clone());
        trie.espece.push(nouveaux.espece[r].clone());
        trie.espece_packee.push(nouveaux.espece_packee[r]);
        trie.cellule.push(nouveaux.cellule[r]);
        trie.x.push(nouveaux.x[r]);
        trie.y.push(nouveaux.y[r]);
        trie.d130.push(nouveaux.d130[r]);
        trie.h.push(nouveaux.h[r]);
        trie.vivant.push(nouveaux.vivant[r]);
    }
    Ok(ResultatMassifDalles { etat: trie, h_dom, semis, comptes, signalements })
}
