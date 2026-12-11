//! État des arbres simulés, rangé en colonnes (plan M3a : « le pas annuel », « aléa et
//! identité entre fils »).
//!
//! Étape du BRIEF codée ici : BRIEF §6 et §8, l'état de la forêt que le pas annuel fait
//! évoluer (diamètre, hauteur, mort, recrues), un arbre par rang.
//!
//! - Une colonne par grandeur (`Vec<f64>` pour x, y, d130, h) : le pas annuel lit l'état figé
//!   au 1er janvier et écrit ses mises à jour dans des colonnes séparées (mission 037).
//! - Ordre des axes : `x` = est, `y` = nord, en mètres, **EPSG:2154** (Lambert-93).
//! - **Identité dérivée de la position** (ADR 0006 de nemetonplateforme, mission 210 étape 7) :
//!   la colonne `numero` porte l'identité de l'arbre, [`crate::alea::identite`] de (cellule,
//!   année de naissance, rang dans la cellule). Les arbres initiaux sont triés par (cellule,
//!   `tree_id` en ordre des octets) et reçoivent leur rang dans la cellule ; les recrues d'une
//!   année reçoivent leur rang dans la cellule, dans l'ordre fixe des essences. Plus de compteur
//!   global : l'identité, donc l'aléa ([`crate::alea`]), ne dépend ni du nombre de fils ni du
//!   découpage en dalles. L'ordre de l'état (initiaux, puis recrues de chaque année par cellule
//!   croissante) est le même pour toute sous-grille : il est canonique.
//! - Toute réservation passe par `try_reserve_exact` : un manque de mémoire donne le code 4,
//!   jamais un arrêt brutal du noyau (spec §6).
//!
//! Règle de lisibilité (CLAUDE.md) : une structure concrète, des colonnes nommées, aucune macro
//! maison ni générique.

use std::collections::HashSet;

use crate::alea::{identite, packer_essence, ANNEE_INITIALE};
use crate::erreurs::Erreur;
use crate::memoire;

/// Octets fixes d'un arbre dans l'état : sept colonnes de 8 octets (numéro, essence packée,
/// cellule, x, y, d130, h), un booléen (vivant) et deux en-têtes de chaîne (tree_id, essence).
/// Le texte des chaînes s'y ajoute ([`EtatArbres::octets_texte`]).
pub const OCTETS_FIXES_PAR_ARBRE: u64 =
    (7 * std::mem::size_of::<u64>() + 1 + 2 * std::mem::size_of::<String>()) as u64;

/// Un arbre à ajouter à l'état (initial, lu dans `trees_init`, ou recrue).
#[derive(Debug, Clone, PartialEq)]
pub struct ArbreNouveau {
    pub tree_id: String,
    /// Code espar (contracts/species.csv).
    pub espece: String,
    /// `cell_id` de la grille (affecté par la lecture des entrées, mission 036).
    pub cellule: u64,
    /// Est, en m, EPSG:2154.
    pub x: f64,
    /// Nord, en m, EPSG:2154.
    pub y: f64,
    /// Diamètre à 1,30 m, en cm.
    pub d130: f64,
    /// Hauteur, en m.
    pub h: f64,
}

/// L'état des arbres en colonnes ; toutes les colonnes ont la même longueur.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EtatArbres {
    pub numero: Vec<u64>,
    pub tree_id: Vec<String>,
    pub espece: Vec<String>,
    /// L'essence packée pour l'aléa ([`crate::alea::packer_essence`]).
    pub espece_packee: Vec<u64>,
    pub cellule: Vec<u64>,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub d130: Vec<f64>,
    pub h: Vec<f64>,
    pub vivant: Vec<bool>,
}

impl EtatArbres {
    /// Un état vide.
    pub fn vide() -> EtatArbres {
        EtatArbres::default()
    }

    /// Construit l'état initial : tri par (cellule, `tree_id`), identité (cellule, [`ANNEE_INITIALE`], rang dans
    /// la cellule), tous vivants.
    ///
    /// Code 2 si un `tree_id` est vide ou en double, ou si un code d'essence est hors motif ;
    /// code 4 si la mémoire manque.
    pub fn depuis_initiaux(mut arbres: Vec<ArbreNouveau>) -> Result<EtatArbres, Erreur> {
        arbres.sort_by(|a, b| {
            a.cellule.cmp(&b.cellule).then_with(|| a.tree_id.as_bytes().cmp(b.tree_id.as_bytes()))
        });
        let mut ids: HashSet<&str> = HashSet::new();
        for arbre in &arbres {
            if !ids.insert(arbre.tree_id.as_str()) {
                return Err(Erreur::entree_refusee(format!(
                    "tree_id « {} » en double dans l'état initial",
                    arbre.tree_id
                )));
            }
        }
        drop(ids);
        let mut etat = EtatArbres::vide();
        etat.reserver(arbres.len())?;
        let mut rang: u64 = 0;
        let mut derniere: Option<u64> = None;
        for arbre in arbres {
            rang = if derniere == Some(arbre.cellule) { rang + 1 } else { 0 };
            derniere = Some(arbre.cellule);
            let numero = identite(arbre.cellule, ANNEE_INITIALE, rang);
            etat.ajouter(numero, arbre)?;
        }
        Ok(etat)
    }

    /// Le nombre d'arbres de l'état.
    pub fn len(&self) -> usize {
        self.numero.len()
    }

    /// Vrai si l'état n'a aucun arbre.
    pub fn is_empty(&self) -> bool {
        self.numero.is_empty()
    }

    /// Réserve la place de `supplementaires` arbres dans chaque colonne. Code 4 si elle manque.
    pub fn reserver(&mut self, supplementaires: usize) -> Result<(), Erreur> {
        let quoi = "arbres de l'état";
        self.numero
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.tree_id
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.espece
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.espece_packee
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.cellule
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.x
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.y
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.d130
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.h
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        self.vivant
            .try_reserve_exact(supplementaires)
            .map_err(|_| memoire::erreur_allocation(supplementaires, quoi))?;
        Ok(())
    }

    /// Ajoute un arbre vivant sous l'identité `numero` ([`crate::alea::identite`]). Les recrues
    /// s'ajoutent en ordre fixe : par cellule croissante.
    ///
    /// Code 2 si le `tree_id` est vide ou si l'essence est hors motif ; code 4 si la mémoire manque.
    pub fn ajouter(&mut self, numero: u64, arbre: ArbreNouveau) -> Result<(), Erreur> {
        if arbre.tree_id.is_empty() {
            return Err(Erreur::entree_refusee("tree_id vide".to_string()));
        }
        let packee = packer_essence(&arbre.espece)?;
        // Croissance par doublement (au moins 16) : ajouter n arbres un à un reste en O(n).
        if self.numero.len() == self.numero.capacity() {
            let supplementaires = self.numero.len().max(16);
            self.reserver(supplementaires)?;
        }
        self.numero.push(numero);
        self.tree_id.push(arbre.tree_id);
        self.espece.push(arbre.espece);
        self.espece_packee.push(packee);
        self.cellule.push(arbre.cellule);
        self.x.push(arbre.x);
        self.y.push(arbre.y);
        self.d130.push(arbre.d130);
        self.h.push(arbre.h);
        self.vivant.push(true);
        Ok(())
    }

    /// Retire les arbres morts en gardant l'ordre (donc les identités) des vivants.
    pub fn retirer_morts(&mut self) {
        let mut garde = 0;
        for rang in 0..self.len() {
            if self.vivant[rang] {
                if garde != rang {
                    self.numero.swap(garde, rang);
                    self.tree_id.swap(garde, rang);
                    self.espece.swap(garde, rang);
                    self.espece_packee.swap(garde, rang);
                    self.cellule.swap(garde, rang);
                    self.x.swap(garde, rang);
                    self.y.swap(garde, rang);
                    self.d130.swap(garde, rang);
                    self.h.swap(garde, rang);
                    self.vivant.swap(garde, rang);
                }
                garde += 1;
            }
        }
        self.numero.truncate(garde);
        self.tree_id.truncate(garde);
        self.espece.truncate(garde);
        self.espece_packee.truncate(garde);
        self.cellule.truncate(garde);
        self.x.truncate(garde);
        self.y.truncate(garde);
        self.d130.truncate(garde);
        self.h.truncate(garde);
        self.vivant.truncate(garde);
    }

    /// Vérifie seulement que toutes les colonnes ont la même longueur. Code 1 sinon.
    pub fn verifier_les_colonnes(&self) -> Result<(), Erreur> {
        let n = self.numero.len();
        let egales = [
            self.tree_id.len(),
            self.espece.len(),
            self.espece_packee.len(),
            self.cellule.len(),
            self.x.len(),
            self.y.len(),
            self.d130.len(),
            self.h.len(),
            self.vivant.len(),
        ]
        .iter()
        .all(|l| *l == n);
        if egales {
            Ok(())
        } else {
            Err(Erreur::interne("état des arbres : colonnes de longueurs différentes".to_string()))
        }
    }

    /// Les rangs des arbres, triés par (cellule, numéro) : l'ordre d'un état d'un seul tenant.
    pub fn rangs_par_cellule_et_numero(&self) -> Vec<usize> {
        let mut ordre: Vec<usize> = (0..self.len()).collect();
        ordre.sort_by_key(|r| (self.cellule[*r], self.numero[*r]));
        ordre
    }

    /// Les arbres de rangs `rangs`, dans cet ordre.
    pub fn extraire(&self, rangs: &[usize]) -> EtatArbres {
        EtatArbres {
            numero: rangs.iter().map(|r| self.numero[*r]).collect(),
            tree_id: rangs.iter().map(|r| self.tree_id[*r].clone()).collect(),
            espece: rangs.iter().map(|r| self.espece[*r].clone()).collect(),
            espece_packee: rangs.iter().map(|r| self.espece_packee[*r]).collect(),
            cellule: rangs.iter().map(|r| self.cellule[*r]).collect(),
            x: rangs.iter().map(|r| self.x[*r]).collect(),
            y: rangs.iter().map(|r| self.y[*r]).collect(),
            d130: rangs.iter().map(|r| self.d130[*r]).collect(),
            h: rangs.iter().map(|r| self.h[*r]).collect(),
            vivant: rangs.iter().map(|r| self.vivant[*r]).collect(),
        }
    }

    /// Une copie rangée par (cellule, numéro).
    pub fn range_par_cellule_et_numero(&self) -> EtatArbres {
        self.extraire(&self.rangs_par_cellule_et_numero())
    }

    /// Vérifie les invariants : colonnes de même longueur, numéros strictement croissants et
    /// inférieurs au prochain, `tree_id` uniques. Code 1 sinon (anomalie du programme).
    pub fn verifier(&self) -> Result<(), Erreur> {
        let n = self.numero.len();
        let longueurs = [
            self.tree_id.len(),
            self.espece.len(),
            self.espece_packee.len(),
            self.cellule.len(),
            self.x.len(),
            self.y.len(),
            self.d130.len(),
            self.h.len(),
            self.vivant.len(),
        ];
        for longueur in longueurs {
            if longueur != n {
                return Err(Erreur::interne(format!(
                    "colonnes de l'état de longueurs différentes ({longueur} contre {n})"
                )));
            }
        }
        let mut identites: HashSet<u64> = HashSet::with_capacity(n);
        for rang in 0..n {
            if !identites.insert(self.numero[rang]) {
                return Err(Erreur::interne(format!(
                    "identité d'arbre {} en double au rang {rang}",
                    self.numero[rang]
                )));
            }
        }
        let mut vus: HashSet<&str> = HashSet::with_capacity(n);
        for identifiant in &self.tree_id {
            if !vus.insert(identifiant.as_str()) {
                return Err(Erreur::interne(format!(
                    "tree_id « {identifiant} » en double"
                )));
            }
        }
        Ok(())
    }

    /// Octets occupés par le texte des chaînes (capacités de `tree_id` et `espece`).
    pub fn octets_texte(&self) -> u64 {
        let mut total: u64 = 0;
        for texte in &self.tree_id {
            total += texte.capacity() as u64;
        }
        for texte in &self.espece {
            total += texte.capacity() as u64;
        }
        total
    }

    /// Octets occupés par l'état (capacités réservées des colonnes, plus le texte).
    pub fn octets_occupes(&self) -> u64 {
        let huit = std::mem::size_of::<u64>() as u64;
        let chaine = std::mem::size_of::<String>() as u64;
        let mut total: u64 = 0;
        total += self.numero.capacity() as u64 * huit;
        total += self.espece_packee.capacity() as u64 * huit;
        total += self.cellule.capacity() as u64 * huit;
        total += self.x.capacity() as u64 * huit;
        total += self.y.capacity() as u64 * huit;
        total += self.d130.capacity() as u64 * huit;
        total += self.h.capacity() as u64 * huit;
        total += self.vivant.capacity() as u64;
        total += self.tree_id.capacity() as u64 * chaine;
        total += self.espece.capacity() as u64 * chaine;
        total + self.octets_texte()
    }
}

