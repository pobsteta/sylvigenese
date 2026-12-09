//! Tests de la régénération par cohortes (mission 062) : dispersion par FFT (src/dispersion.rs),
//! cohortes de semis (src/semis.rs) et pas annuel en mode `cohorts` (src/pas.rs, src/sorties.rs).
//!
//! Coordonnées : x = est, y = nord, en m, EPSG:2154 ; `cell_id` = ligne × largeur + colonne,
//! ligne 0 au nord. Les valeurs des paramètres sont des réglages d'essai, sans sens écologique.
//!
//! La zone d'essai en mémoire est celle de `tests/non_regression.rs` (incluse par `#[path]`).

#[path = "non_regression.rs"]
mod non_regression;

use std::collections::BTreeMap;
use std::path::Path;

use simulate::config::{ModeRecrutement, ReglagesRegeneration};
use simulate::dispersion::{self, PlanDispersion};
use simulate::erreurs::CodeSortie;
use simulate::grille::Grille;
use simulate::semis::{self, LigneRegeneration, LoiLumiere, ParametresSemis};
use simulate::sorties;

/// Côté d'une cellule des jeux d'essai de ce fichier, en m (ADR 0009).
const PAS: f64 = 20.0;

use non_regression::{chaines, dossier_neuf, entiers, lancement, lire_parquet, nombres, partition, referentiel, zone_d_essai, T0};

// ------------------------------------------------------------------------------------------
// Aides

/// Un champ pseudo-aléatoire déterministe (générateur congruentiel), avec des zéros.
fn champ_d_essai(n: usize, graine: u64) -> Vec<f64> {
    let mut etat = graine;
    let mut champ = Vec::with_capacity(n);
    for _ in 0..n {
        etat = etat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = (etat >> 11) as f64 / (1u64 << 53) as f64;
        champ.push(if u < 0.3 { 0.0 } else { 1000.0 * u });
    }
    champ
}

fn parametres_d_essai() -> ParametresSemis {
    ParametresSemis {
        espece: "03".to_string(),
        echelle_noyau_m: 30.0,
        forme_noyau: 1.0,
        hauteur_maturite_m: 10.0,
        fecondite: 1000.0,
        part_installation: 0.5,
        croissance_m_an: 0.4,
        tolerance_ombre: 3.0,
        coef_extinction: 0.5,
        survie_pleine_lumiere: 0.9,
        hauteur_passage_m: 1.3,
        mortalite_stress: 0.184,
        loi_lumiere: loi_d_essai(),
        provisoire: true,
    }
}

/// Les constantes de la correspondance Niinemets → klighs (mission 083) et de la loi lumière-seuil
/// (TreeMigDocu p. 14), telles que l'oracle des tests les écrit ; le moteur les lit du contrat.
fn loi_d_essai() -> LoiLumiere {
    LoiLumiere {
        klighs_ordonnee: 9.091,
        klighs_pente: -1.238,
        klighs_min: 1.0,
        klighs_max: 9.0,
        klighs_rupture: 5.0,
        pente_haute: 0.1,
        ordonnee_haute: -0.4,
        pente_basse: 0.025,
        origine_basse: 1.0,
        n_teste_min: 1.5,
        n_teste_max: 4.6,
    }
}

fn ligne_regen(species: Option<&str>, groupe: Option<&str>, term: &str, value: f64, unit: &str) -> LigneRegeneration {
    LigneRegeneration {
        species: species.map(|s| s.to_string()),
        species_group: groupe.map(|g| g.to_string()),
        term: term.to_string(),
        value,
        unit: unit.to_string(),
        provisoire: true,
        source: "essai".to_string(),
    }
}

/// Les vingt-deux termes du contrat, en `toutes_essences`, valeurs d'essai. kernel_scale_m = 7 m (forme 1) :
/// d99 = 46,5 m, couvert par K = 3 cellules de 20 m, soit 60 m (K = 2 ne ferait que 40 m ; mission 080 : K doit couvrir d99 ;
/// avec 30 m, d99 = 199 m exigerait K = 10 à 20 m, K = 8 l'aurait fait à 25 m). Le test à K = 1 met 3 m (d99 = 19,9 m, 20 m couverts).
fn lignes_d_essai() -> Vec<LigneRegeneration> {
    let valeurs = [
        7.0, 1.0, 10.0, 1000.0, 0.5, 0.4, 3.0, 0.5, 0.9, 1.3, 0.184, 9.091, -1.238, 1.0, 9.0, 5.0, 0.1, -0.4, 0.025, 1.0, 1.5, 4.6,
    ];
    let mut lignes = Vec::new();
    for (rang, (terme, unite)) in semis::TERMES.iter().enumerate() {
        lignes.push(ligne_regen(None, Some("toutes_essences"), terme, valeurs[rang], unite));
    }
    lignes
}

// ------------------------------------------------------------------------------------------
// Noyau et FFT

#[test]
fn le_noyau_est_normalise_a_1e_12_et_tronque_au_disque() {
    for (echelle, forme, k) in [(30.0, 1.0, 3), (12.0, 2.0, 5), (200.0, 0.5, 8), (1.0, 1.0, 2)] {
        let noyau = dispersion::noyau_exponentiel_puissance(echelle, forme, PAS, k).unwrap();
        assert!((noyau.somme() - 1.0).abs() < 1e-12, "somme {}", noyau.somme());
        let k = k as i64;
        for dl in -k..=k {
            for dc in -k..=k {
                let poids = noyau.poids_de(dl, dc);
                if dl * dl + dc * dc > k * k {
                    assert_eq!(poids, 0.0, "({dl}, {dc}) hors du disque");
                } else {
                    assert!(poids >= 0.0);
                }
            }
        }
        // La forme : k(r) / k(0) = exp(−(r / a)^b), r entre centres de cellules.
        let r = PAS;
        let attendu = (-(r / echelle).powf(forme)).exp();
        assert!((noyau.poids_de(0, 1) / noyau.poids_de(0, 0) - attendu).abs() < 1e-12);
        assert_eq!(noyau.poids_de(1, 0), noyau.poids_de(0, 1));
    }
}

#[test]
fn le_noyau_refuse_une_echelle_ou_une_forme_non_positive() {
    for (echelle, forme) in [(0.0, 1.0), (-3.0, 1.0), (30.0, 0.0), (f64::NAN, 1.0)] {
        let erreur = dispersion::noyau_exponentiel_puissance(echelle, forme, PAS, 3).unwrap_err();
        assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    }
}

#[test]
fn la_fft_redonne_la_convolution_directe_a_1e_9() {
    for (largeur, hauteur, k, echelle, forme) in [(31, 23, 3, 30.0, 1.0), (17, 40, 5, 60.0, 2.0), (9, 9, 4, 100.0, 0.7)] {
        let noyau = dispersion::noyau_exponentiel_puissance(echelle, forme, PAS, k).unwrap();
        let plan = PlanDispersion::nouveau(largeur, hauteur, k).unwrap();
        let spectre = plan.spectre(&noyau).unwrap();
        let champ = champ_d_essai(largeur * hauteur, (largeur * 1000 + hauteur) as u64);
        let fft = plan.convoluer(&champ, &spectre).unwrap();
        let direct = dispersion::convoluer_directement(&champ, largeur, hauteur, &noyau);
        let mut maximum: f64 = 0.0;
        for valeur in &direct {
            maximum = maximum.max(valeur.abs());
        }
        for (a, b) in fft.iter().zip(direct.iter()) {
            assert!((a - b).abs() <= 1e-9 * maximum, "FFT {a} contre directe {b}");
        }
    }
}

#[test]
fn le_bord_est_absorbant_les_graines_sorties_sont_perdues() {
    let (largeur, hauteur, k) = (12, 10, 3);
    let noyau = dispersion::noyau_exponentiel_puissance(40.0, 1.0, PAS, k).unwrap();
    let plan = PlanDispersion::nouveau(largeur, hauteur, k).unwrap();
    let spectre = plan.spectre(&noyau).unwrap();
    // Une source au coin nord-ouest : seul le quart du disque à l'est et au sud reste dans la grille.
    let mut champ = vec![0.0; largeur * hauteur];
    champ[0] = 1.0;
    let recu = plan.convoluer(&champ, &spectre).unwrap();
    let mut total = 0.0;
    for valeur in &recu {
        total += *valeur;
    }
    let mut attendu = 0.0;
    for dl in 0..=k as i64 {
        for dc in 0..=k as i64 {
            attendu += noyau.poids_de(dl, dc);
        }
    }
    assert!((total - attendu).abs() < 1e-12, "reçu {total}, attendu {attendu}");
    assert!(total < 0.5, "la plus grande part des graines tombe hors de la grille et y est perdue");
    // Rien ne revient par l'autre bord (pas de repli circulaire) : le coin sud-est ne reçoit rien.
    let mut recu_zero = recu.clone();
    dispersion::mettre_a_zero(&mut recu_zero, 1e-9, "essai").unwrap();
    assert_eq!(recu_zero[largeur * hauteur - 1], 0.0);
    assert_eq!(recu_zero[largeur - 1], 0.0);
    assert_eq!(dispersion::cellules_tampon(largeur, hauteur, k), 18 * 16 - 120);
}

/// La source au point connu (est 700 010 ; nord 6 500 990 ; EPSG:2154), centre de la cellule
/// (ligne, colonne) d'une grille dont on choisit l'origine.
fn semis_autour_du_point_connu(ligne: usize, colonne: usize) -> (Grille, Vec<f64>) {
    let (largeur, hauteur, k) = (30, 26, 3);
    let x_point = 700_010.0;
    let y_point = 6_500_990.0;
    let grille = Grille {
        largeur,
        hauteur,
        origine_x: x_point - PAS / 2.0 - PAS * colonne as f64,
        origine_y: y_point + PAS / 2.0 + PAS * ligne as f64,
        pas: PAS,
        valide: vec![true; largeur * hauteur],
    };
    let source = grille.cellule_de(x_point, y_point).unwrap() as usize;
    assert_eq!(grille.ligne_colonne(source as u64), (ligne, colonne), "le point tombe dans la bonne cellule");
    let noyau = dispersion::noyau_exponentiel_puissance(30.0, 1.0, PAS, k).unwrap();
    let plan = PlanDispersion::nouveau(largeur, hauteur, k).unwrap();
    let mut champ = vec![0.0; largeur * hauteur];
    champ[source] = 5000.0;
    let mut recu = plan.convoluer(&champ, &plan.spectre(&noyau).unwrap()).unwrap();
    dispersion::mettre_a_zero(&mut recu, 1e-9, "essai").unwrap();
    (grille, recu)
}

#[test]
fn une_source_au_point_connu_ensemence_les_cellules_attendues_meme_asymetrique() {
    for (ligne, colonne) in [(12, 12), (7, 16)] {
        let (grille, recu) = semis_autour_du_point_connu(ligne, colonne);
        let mut somme = 0.0;
        let mut barycentre = (0.0, 0.0);
        for cellule in 0..recu.len() {
            let (l, c) = grille.ligne_colonne(cellule as u64);
            let dl = l as i64 - ligne as i64;
            let dc = c as i64 - colonne as i64;
            let dans = dl * dl + dc * dc <= 9;
            assert_eq!(recu[cellule] > 0.0, dans, "cellule ({l}, {c}) pour une source en ({ligne}, {colonne})");
            somme += recu[cellule];
            barycentre.0 += recu[cellule] * l as f64;
            barycentre.1 += recu[cellule] * c as f64;
        }
        assert!((somme - 5000.0).abs() < 1e-9, "toutes les graines arrivent dans le disque : {somme}");
        assert!((barycentre.0 / somme - ligne as f64).abs() < 1e-9);
        assert!((barycentre.1 / somme - colonne as f64).abs() < 1e-9);
        if ligne != colonne {
            // Grille transposée : la source serait en (colonne, ligne).
            let miroir = colonne * grille.largeur + ligne;
            assert_eq!(recu[miroir], 0.0, "semis autour de la cellule miroir : axes transposés");
        }
        // Le voisin à l'est (x + 20 m) reçoit autant que le voisin au sud (y − 20 m) : noyau isotrope.
        let est = grille.cellule_de(700_030.0, 6_500_990.0).unwrap() as usize;
        let sud = grille.cellule_de(700_010.0, 6_500_970.0).unwrap() as usize;
        assert!((recu[est] - recu[sud]).abs() < 1e-9 * recu[est]);
        assert_eq!(grille.ligne_colonne(est as u64), (ligne, colonne + 1));
        assert_eq!(grille.ligne_colonne(sud as u64), (ligne + 1, colonne));
    }
}

#[test]
fn la_regle_q_met_a_zero_le_bruit_et_arrete_sur_un_negatif_au_dela_du_seuil() {
    let mut champ = vec![100.0, 1e-12, -1e-12, 0.0, 5.0];
    let zeros = dispersion::mettre_a_zero(&mut champ, 1e-9, "essai").unwrap();
    assert_eq!(zeros, 2);
    assert_eq!(champ, vec![100.0, 0.0, 0.0, 0.0, 5.0]);
    let mut fautif = vec![100.0, -1.0];
    let erreur = dispersion::mettre_a_zero(&mut fautif, 1e-9, "essai").unwrap_err();
    assert_eq!(erreur.code, CodeSortie::ControleEchoue);
    let mut non_fini = vec![1.0, f64::NAN];
    assert_eq!(
        dispersion::mettre_a_zero(&mut non_fini, 1e-9, "essai").unwrap_err().code,
        CodeSortie::ControleEchoue
    );
}

#[test]
fn la_fft_ne_depend_pas_du_nombre_de_fils() {
    let (largeur, hauteur, k) = (45, 38, 4);
    let noyau = dispersion::noyau_exponentiel_puissance(50.0, 1.5, PAS, k).unwrap();
    let champ = champ_d_essai(largeur * hauteur, 99);
    let mut reference: Option<Vec<u64>> = None;
    for fils in [1, 2, 3, 7] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(fils).build().unwrap();
        let recu = pool.install(|| {
            let plan = PlanDispersion::nouveau(largeur, hauteur, k).unwrap();
            plan.convoluer(&champ, &plan.spectre(&noyau).unwrap()).unwrap()
        });
        let bits: Vec<u64> = recu.iter().map(|v| v.to_bits()).collect();
        match &reference {
            None => reference = Some(bits),
            Some(attendus) => assert_eq!(&bits, attendus, "{fils} fils"),
        }
    }
}

// ------------------------------------------------------------------------------------------
// Cohortes

#[test]
fn le_nombre_de_classes_est_le_premier_entier_qui_atteint_la_hauteur_de_passage() {
    assert_eq!(semis::nombre_de_classes(1.3, 0.4), 4);
    assert_eq!(semis::nombre_de_classes(1.2, 0.4), 3);
    assert_eq!(semis::nombre_de_classes(0.3, 0.4), 1);
    assert_eq!(semis::nombre_de_classes(0.8, 0.4), 2);
}

#[test]
fn le_stock_en_regime_vaut_le_flux_fois_le_temps_de_passage() {
    // À survie 1, l'état stationnaire est la formule de Pascal (Q2) : flux × temps de passage.
    let p = parametres_d_essai();
    let mut classes = vec![0.0; p.classes()];
    semis::en_regime_avec_survie(&p, 40.0, 1.0, &mut classes);
    assert_eq!(classes.len(), 4);
    assert!((semis::total(&classes) - 40.0 * 1.3 / 0.4).abs() < 1e-12);
    assert_eq!(&classes[..3], &[40.0, 40.0, 40.0]);
    assert!((semis::stock(&classes) - 40.0 * 0.25).abs() < 1e-12);
    // Sans graines ni mort, le flux passe intact pendant trois ans, puis le stock s'épuise.
    let mut recrues = Vec::new();
    for _ in 0..5 {
        semis::avancer(&mut classes, 1.0, 0.0);
        recrues.push(semis::passage_esperance(&mut classes, Some(40.0)));
    }
    assert_eq!(recrues[0], (40.0, false));
    assert_eq!(recrues[1], (40.0, false));
    assert_eq!(recrues[2], (40.0, false));
    assert!(recrues[3].1 && (recrues[3].0 - 10.0).abs() < 1e-12, "{:?}", recrues[3]);
    assert_eq!(recrues[4], (0.0, true));
}

/// Une année de la dynamique (survie, montée, installation de `nouveaux`, passage de F) depuis
/// `classes` ; rend (recrues, borné).
fn une_annee(classes: &mut [f64], survie: f64, nouveaux: f64, flux: f64) -> (f64, bool) {
    semis::avancer(classes, survie, nouveaux);
    semis::passage_esperance(classes, Some(flux))
}

#[test]
fn le_stock_en_regime_est_stationnaire_a_flux_constant_meme_si_la_survie_est_sous_1() {
    let p = parametres_d_essai();
    for survie in [1.0, 0.9, 0.716, 0.35] {
        for flux in [40.0, 2.5, 1234.5] {
            let mut classes = vec![0.0; p.classes()];
            semis::en_regime_avec_survie(&p, flux, survie, &mut classes);
            let initiales = classes.clone();
            // Avec l'installation du régime (la classe 0 de l'état stationnaire), une année redonne
            // le même état, et le flux entier passe : rien n'est borné.
            for annee in 0..5 {
                let (recrues, borne) = une_annee(&mut classes, survie, initiales[0], flux);
                assert!(!borne, "survie {survie}, flux {flux}, année {annee} : stock limitant");
                assert!((recrues - flux).abs() <= 1e-12 * flux);
                for (a, b) in classes.iter().zip(initiales.iter()) {
                    assert!((a - b).abs() <= 1e-12 * b.abs().max(flux), "survie {survie} : {classes:?} contre {initiales:?}");
                }
            }
            // Sans aucune graine nouvelle, la première année n'est pas bornée non plus.
            let mut sans_graines = initiales.clone();
            let (recrues, borne) = une_annee(&mut sans_graines, survie, 0.0, flux);
            assert!(!borne && (recrues - flux).abs() <= 1e-12 * flux, "survie {survie} : première année bornée");
        }
    }
}

#[test]
fn le_stock_en_regime_suit_la_formule_ecrite_et_se_refuse_a_survie_nulle() {
    let p = parametres_d_essai();
    let (f, s) = (40.0, 0.9);
    let mut classes = vec![0.0; 4];
    semis::en_regime_avec_survie(&p, f, s, &mut classes);
    let w = f * (1.3 / 0.4 - 3.0);
    let e = (f + w) / s - w;
    let attendu = [e / (s * s), e / s, e, w];
    for (a, b) in classes.iter().zip(attendu.iter()) {
        assert!((a - b).abs() < 1e-12 * b, "{classes:?} contre {attendu:?}");
    }
    assert!(semis::total(&classes) > f * 1.3 / 0.4, "à survie < 1, il faut plus que flux × temps de passage");
    // en_regime prend la survie à pleine lumière de l'essence.
    let mut pleine = vec![0.0; 4];
    semis::en_regime(&p, f, &mut pleine);
    assert_eq!(pleine, classes);
    // Survie nulle : aucun état stationnaire, aucun semis initial (le manque sera compté).
    let mut nulle = vec![9.0; 4];
    semis::en_regime_avec_survie(&p, f, 0.0, &mut nulle);
    assert_eq!(nulle, vec![0.0; 4]);
    // Une seule classe : les semis de l'année passent l'année même ; la première année reste couverte.
    let mut court = parametres_d_essai();
    court.hauteur_passage_m = 0.3;
    let mut une = vec![0.0; 1];
    semis::en_regime_avec_survie(&court, f, s, &mut une);
    let (r, borne) = une_annee(&mut une, s, 0.0, f);
    assert!(!borne && (r - f).abs() < 1e-12 * f);
}

#[test]
fn en_mode_cohortes_aucun_couple_n_est_borne_la_premiere_annee() {
    // Zone d'essai, un an : le stock initial stationnaire suffit partout au flux IFN de l'année.
    let dossier = dossier_neuf("cohortes-premiere-annee");
    let bilan = sorties::simuler_et_ecrire(&zone_cohortes(1), &lancement(1), &dossier).unwrap();
    assert_eq!(bilan.comptes.stock_de_semis_limitant, 0);
    let run: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dossier.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["seedling_stock_limited"], 0);
    assert!(bilan.comptes.recrues > 0, "le test ne discriminerait rien sans recrue");
    std::fs::remove_dir_all(&dossier).unwrap();
}

#[test]
fn avancer_fait_survivre_monter_et_entrer_les_nouveaux() {
    let mut classes = vec![10.0, 20.0, 30.0, 5.0];
    semis::avancer(&mut classes, 0.5, 7.0);
    assert_eq!(classes, vec![7.0, 5.0, 10.0, 17.5]);
    let mut une = vec![4.0];
    semis::avancer(&mut une, 0.5, 1.0);
    assert_eq!(une, vec![3.0]);
    let p = parametres_d_essai();
    let h = semis::hauteur_moyenne(&p, &[1.0, 0.0, 0.0, 1.0]).unwrap();
    assert!((h - (0.4 + 1.6) / 2.0).abs() < 1e-12);
    assert_eq!(semis::hauteur_moyenne(&p, &[0.0; 4]), None);
}

#[test]
fn le_passage_massif_borne_par_le_stock_et_vide_le_stock_en_trouee() {
    // 0,0625 ha : 40 semis/ha font 2,5 arbres, donc 2 offerts.
    let mut classes = vec![0.0, 0.0, 0.0, 40.0];
    assert_eq!(semis::passage_massif(&mut classes, 0.0625, Some(3)), (2, true));
    assert!((classes[3] - 8.0).abs() < 1e-12);
    let mut classes = vec![0.0, 0.0, 0.0, 400.0];
    assert_eq!(semis::passage_massif(&mut classes, 0.0625, Some(3)), (3, false));
    assert!((classes[3] - 352.0).abs() < 1e-9);
    let mut classes = vec![9.0, 0.0, 0.0, 100.0];
    assert_eq!(semis::passage_massif(&mut classes, 0.0625, None), (6, false));
    assert!((classes[3] - 4.0).abs() < 1e-9);
    assert_eq!(classes[0], 9.0, "les classes sous la hauteur de passage ne passent pas");
}

#[test]
fn la_lumiere_relative_est_exp_moins_k_fois_le_couvert() {
    assert_eq!(semis::lumiere_relative(0.5, 0.0), 1.0, "sans couvert, pleine lumière");
    assert!((semis::lumiere_relative(0.5, 4.0) - (-2.0_f64).exp()).abs() < 1e-15);
    assert_eq!(semis::lumiere_relative(0.0, 7.0), 1.0, "sans extinction, pleine lumière");
}

#[test]
fn la_correspondance_klighs_est_la_droite_bornee_de_la_mission_083() {
    let loi = loi_d_essai();
    assert!((loi.klighs(3.0) - (9.091 - 1.238 * 3.0)).abs() < 1e-12);
    assert!((loi.klighs(2.0) - 6.615).abs() < 1e-12);
    assert_eq!(loi.klighs(0.0), 9.0, "bornée à 9 : 9,091 au-dessus");
    assert_eq!(loi.klighs(10.0), 1.0, "bornée à 1");
    // Monotone : plus tolérant (N grand), klighs plus petit.
    assert!(loi.klighs(4.0) < loi.klighs(2.0));
}

#[test]
fn la_loi_lumiere_seuil_a_ses_formes_fermees_et_est_continue_en_klighs_5() {
    let loi = loi_d_essai();
    // Branche basse : max(0, 0,025 × (klighs − 1)).
    assert_eq!(loi.seuil_de_klighs(1.0), 0.0);
    assert!((loi.seuil_de_klighs(3.0) - 0.05).abs() < 1e-15);
    assert_eq!(loi.seuil_de_klighs(0.5), 0.0, "jamais négative");
    // Branche haute : 0,1 × klighs − 0,4.
    assert!((loi.seuil_de_klighs(7.0) - 0.3).abs() < 1e-15);
    assert!((loi.seuil_de_klighs(9.0) - 0.5).abs() < 1e-15);
    // Continuité en klighs = 5 : 0,1 des deux côtés.
    let au_seuil = loi.seuil_de_klighs(5.0);
    let juste_dessous = loi.seuil_de_klighs(5.0 - 1e-9);
    assert!((au_seuil - 0.1).abs() < 1e-15);
    assert!((juste_dessous - 0.1).abs() < 1e-9, "saut en klighs = 5 : {juste_dessous} contre {au_seuil}");
}

#[test]
fn la_survie_compare_directement_la_lumiere_au_seuil() {
    let p = parametres_d_essai();
    // N = 3 : klighs = 5,377, seuil = 0,1 × 5,377 − 0,4 = 0,1377.
    let seuil = 0.1 * (9.091 - 1.238 * 3.0) - 0.4;
    assert!((p.seuil_lumiere() - seuil).abs() < 1e-12);
    // Seuil non franchi : lumière au-dessus du seuil, aucun stress, quelle que soit la place dans une « classe ».
    assert_eq!(semis::part_de_stress(&p, 1.0), 0.0, "pleine lumière");
    assert_eq!(semis::part_de_stress(&p, 0.55), 0.0);
    assert_eq!(semis::part_de_stress(&p, seuil + 1e-9), 0.0, "juste au-dessus");
    assert_eq!(semis::survie(&p, 0.55), 0.9);
    // Seuil franchi : lumière sous le seuil, stress entier, même juste sous le seuil (pas de fraction).
    assert_eq!(semis::part_de_stress(&p, 0.05), 1.0);
    assert_eq!(semis::part_de_stress(&p, 0.0), 1.0, "noir complet");
    assert_eq!(semis::part_de_stress(&p, seuil - 1e-9), 1.0, "juste au-dessous");
    assert!((semis::survie(&p, 0.05) - (0.9 - 0.184)).abs() < 1e-15);
    assert!((semis::survie(&p, 0.12) - (0.9 - 0.184)).abs() < 1e-15, "dans l'ancienne classe coupée : stress entier");
    // Égalité l = seuil : pas de stress (TreeMig : l_up < seuil, strict).
    assert_eq!(semis::part_de_stress(&p, p.seuil_lumiere()), 0.0, "l = seuil : pas de stress");
    assert_eq!(semis::survie(&p, p.seuil_lumiere()), 0.9);
    // Bornée à 0.
    let mut faible = parametres_d_essai();
    faible.survie_pleine_lumiere = 0.1;
    assert_eq!(semis::survie(&faible, 0.05), 0.0, "bornée à 0");
}

#[test]
fn l_egalite_au_seuil_est_exacte_pour_un_seuil_representable() {
    // Réglage d'essai exact en binaire : klighs = 6 − 3 = 3 (N = 3), seuil = 0,25 × (3 − 1) = 0,5.
    let mut p = parametres_d_essai();
    p.loi_lumiere.klighs_ordonnee = 6.0;
    p.loi_lumiere.klighs_pente = -1.0;
    p.loi_lumiere.pente_basse = 0.25;
    assert_eq!(p.seuil_lumiere(), 0.5);
    assert_eq!(semis::part_de_stress(&p, 0.5), 0.0, "égalité : pas de stress");
    assert_eq!(semis::part_de_stress(&p, 0.4999999999999999), 1.0, "juste sous : stress entier");
    assert_eq!(semis::part_de_stress(&p, 0.5000000000000001), 0.0, "juste au-dessus : aucun");
}

#[test]
fn le_seuil_de_chaque_tolerance_se_lit_de_la_loi_et_pas_d_une_valeur_ecrite() {
    // Plus tolérante à l'ombre (N grand), une essence a un seuil plus bas : survie meilleure à lumière égale.
    let mut tolerante = parametres_d_essai();
    tolerante.tolerance_ombre = 4.5;
    let mut intolerante = parametres_d_essai();
    intolerante.tolerance_ombre = 1.5;
    assert!(tolerante.seuil_lumiere() < intolerante.seuil_lumiere());
    assert!(semis::survie(&tolerante, 0.2) >= semis::survie(&intolerante, 0.2));
    // N = 1,5 : klighs = 7,234, seuil 0,3234 ; N = 4,5 : klighs = 3,52, seuil 0,063.
    assert!((intolerante.seuil_lumiere() - (0.1 * (9.091 - 1.238 * 1.5) - 0.4)).abs() < 1e-12);
    assert!((tolerante.seuil_lumiere() - 0.025 * (9.091 - 1.238 * 4.5 - 1.0)).abs() < 1e-12);
}

#[test]
fn les_termes_de_la_loi_lumiere_sont_lus_et_leur_absence_ou_un_mauvais_domaine_est_refuse() {
    let referentiel = referentiel();
    let p = semis::parametres_de(&lignes_d_essai(), "03", &referentiel).unwrap();
    assert_eq!(p.loi_lumiere, loi_d_essai(), "lus du contrat, tels quels");
    assert!((p.seuil_lumiere() - (0.1 * (9.091 - 1.238 * 3.0) - 0.4)).abs() < 1e-12);
    // Chacun des onze termes nouveaux, absent : code 2 qui nomme le terme et l'essence.
    for (terme, _) in semis::TERMES.iter().skip(11) {  // les neuf termes de 084b et les deux de 086
        let sans: Vec<LigneRegeneration> = lignes_d_essai().into_iter().filter(|l| l.term != *terme).collect();
        let erreur = semis::parametres_de(&sans, "03", &referentiel).unwrap_err();
        assert_eq!(erreur.code, CodeSortie::EntreeRefusee, "{terme}");
        assert!(erreur.message.contains(terme) && erreur.message.contains("03"), "{}", erreur.message);
    }
    // Un terme lu change le résultat (le test discrimine : pas de constante dans le code).
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "light_threshold_high_slope" {
            l.value = 0.2;
        }
    }
    let autre = semis::parametres_de(&lignes, "03", &referentiel).unwrap();
    assert!((autre.seuil_lumiere() - (0.2 * (9.091 - 1.238 * 3.0) - 0.4)).abs() < 1e-12);
    // klighs_min > klighs_max : code 2.
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "klighs_min" {
            l.value = 10.0;
        }
    }
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("klighs_min"), "{}", erreur.message);
    // Seuil hors de 0 à 1 (pente haute démesurée) : code 2.
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "light_threshold_high_slope" {
            l.value = 5.0;
        }
        if l.term == "shade_tolerance" {
            l.value = 1.0;
        }
    }
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("lumière-seuil"), "{}", erreur.message);
}

#[test]
fn la_mortalite_de_stress_est_lue_du_contrat_et_son_absence_est_refusee() {
    let referentiel = referentiel();
    // Lue : la valeur de la ligne, pas une constante du code.
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "stress_mortality" {
            l.value = 0.3;
        }
    }
    let p = semis::parametres_de(&lignes, "03", &referentiel).unwrap();
    assert_eq!(p.mortalite_stress, 0.3);
    assert!((semis::survie(&p, 0.05) - (0.9 - 0.3)).abs() < 1e-15);
    // Absente : code 2 qui nomme le terme et l'essence, aucune valeur d'emprunt.
    let sans: Vec<LigneRegeneration> = lignes_d_essai().into_iter().filter(|l| l.term != "stress_mortality").collect();
    let erreur = semis::parametres_de(&sans, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("stress_mortality") && erreur.message.contains("03"), "{}", erreur.message);
    // Hors domaine (une mortalité annuelle est entre 0 et 1) : code 2.
    let mut hors = lignes_d_essai();
    for l in hors.iter_mut() {
        if l.term == "stress_mortality" {
            l.value = 1.2;
        }
    }
    let erreur = semis::parametres_de(&hors, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("stress_mortality"), "{}", erreur.message);
}

#[test]
fn un_terme_est_cherche_dans_l_essence_puis_le_groupe_puis_toutes_essences() {
    let referentiel = referentiel();
    let mut lignes = lignes_d_essai();
    lignes.push(ligne_regen(None, Some("feuillu"), "kernel_scale_m", 55.0, "m"));
    lignes.push(ligne_regen(Some("09"), None, "kernel_scale_m", 77.0, "m"));
    assert_eq!(semis::parametres_de(&lignes, "09", &referentiel).unwrap().echelle_noyau_m, 77.0);
    assert_eq!(semis::parametres_de(&lignes, "03", &referentiel).unwrap().echelle_noyau_m, 55.0);
    assert_eq!(semis::parametres_de(&lignes, "61", &referentiel).unwrap().echelle_noyau_m, 7.0);
}

#[test]
fn une_essence_sans_un_terme_donne_le_code_2_qui_nomme_le_terme_et_l_essence() {
    let referentiel = referentiel();
    let mut lignes = lignes_d_essai();
    lignes.retain(|l| l.term != "passage_height_m");
    lignes.push(ligne_regen(Some("09"), None, "passage_height_m", 1.3, "m"));
    assert!(semis::parametres_de(&lignes, "09", &referentiel).is_ok());
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("passage_height_m") && erreur.message.contains("03"), "{}", erreur.message);
    assert!(erreur.message.contains("absent"), "{}", erreur.message);
}

#[test]
fn une_unite_differente_du_contrat_ou_une_valeur_hors_domaine_est_refusee() {
    let referentiel = referentiel();
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "maturity_height_m" {
            l.unit = "cm".to_string();
        }
    }
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert!(erreur.message.contains("maturity_height_m") && erreur.message.contains("cm"), "{}", erreur.message);
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "establishment_share" {
            l.value = 1.5;
        }
    }
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("establishment_share"), "{}", erreur.message);
}

// ------------------------------------------------------------------------------------------
// Le moteur en mode cohorts, sur la zone d'essai

/// La zone d'essai, en mode `cohorts` (K = 2), avec une trouée : les cellules de la colonne 7
/// (bord est), lignes 0 à 4, sans arbre et à H_dom nulle.
fn zone_cohortes(years: u32) -> simulate::entrees::Entrees {
    let mut entrees = zone_d_essai(years);
    let mut garder = Vec::new();
    for rang in 0..entrees.arbres.len() {
        let (_, colonne) = entrees.grille.ligne_colonne(entrees.arbres.cellule[rang]);
        garder.push(colonne != 7);
    }
    let mut arbres = Vec::new();
    for rang in 0..entrees.arbres.len() {
        if garder[rang] {
            arbres.push(simulate::etat::ArbreNouveau {
                tree_id: entrees.arbres.tree_id[rang].clone(),
                espece: entrees.arbres.espece[rang].clone(),
                cellule: entrees.arbres.cellule[rang],
                x: entrees.arbres.x[rang],
                y: entrees.arbres.y[rang],
                d130: entrees.arbres.d130[rang],
                h: entrees.arbres.h[rang],
            });
        }
    }
    entrees.arbres = simulate::etat::EtatArbres::depuis_initiaux(arbres).unwrap();
    for ligne in 0..5 {
        entrees.couches.h0[ligne * 8 + 7] = 0.0;
    }
    entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration {
        demi_largeur_noyau: 3,
        seuil_zero: 1e-9,
    });
    entrees.regeneration = lignes_d_essai();
    entrees
}

fn empreintes(dossier: &Path) -> BTreeMap<String, String> {
    let mut resultat = BTreeMap::new();
    let mut a_voir = vec![dossier.to_path_buf()];
    while let Some(courant) = a_voir.pop() {
        for entree in std::fs::read_dir(&courant).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.is_dir() {
                a_voir.push(chemin);
                continue;
            }
            let relatif = chemin.strip_prefix(dossier).unwrap().to_string_lossy().to_string();
            let octets = std::fs::read(&chemin).unwrap();
            let empreinte = if relatif == "run.json" {
                let mut run: serde_json::Value = serde_json::from_slice(&octets).unwrap();
                let objet = run.as_object_mut().unwrap();
                objet.remove("duration_s");
                objet.remove("threads");
                objet.remove("memory_peak_rss_bytes");
                sorties::sha256_hex(serde_json::to_string(&run).unwrap().as_bytes())
            } else {
                sorties::sha256_hex(&octets)
            };
            resultat.insert(relatif, empreinte);
        }
    }
    resultat
}

#[test]
fn en_mode_cohortes_les_sorties_sont_les_memes_de_1_a_7_fils() {
    let entrees = zone_cohortes(8);
    let mut reference: Option<BTreeMap<String, String>> = None;
    for fils in [1, 2, 3, 4, 5, 6, 7] {
        let dossier = dossier_neuf(&format!("cohortes-identite-{fils}"));
        sorties::simuler_et_ecrire(&entrees, &lancement(fils), &dossier).unwrap();
        let actuelles = empreintes(&dossier);
        match &reference {
            None => reference = Some(actuelles),
            Some(attendues) => assert_eq!(&actuelles, attendues, "sorties différentes entre 1 et {fils} fils"),
        }
        std::fs::remove_dir_all(&dossier).unwrap();
    }
}

#[test]
fn en_mode_cohortes_la_trouee_se_recolonise_et_les_semis_sont_ecrits() {
    let dossier = dossier_neuf("cohortes-trouee");
    let bilan = sorties::simuler_et_ecrire(&zone_cohortes(8), &lancement(2), &dossier).unwrap();
    let run: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dossier.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["recruitment"], "cohorts");
    let non_simules: Vec<String> = run["not_simulated"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(non_simules, vec!["sous_bois", "gibier", "fructification"]);
    assert!(run["gaps_recolonised"].as_u64().unwrap() > 0, "{run}");
    assert_eq!(run["gaps_recolonised"].as_u64().unwrap(), bilan.comptes.trouees_recolonisees);
    assert_eq!(run["buffer_cells"].as_u64().unwrap(), 14 * 12 - 48); // K = 3 : (8 + 2 K) × (6 + 2 K) − 48
    assert!(run["zeroed_values"].as_u64().is_some());
    // Les recrues de la colonne 7 (la trouée) existent, et la trouée prend la hauteur de passage.
    let mut recrues_en_trouee = 0;
    for annee in T0 + 1..=T0 + 8 {
        let arbres = partition(&dossier, "trees", annee);
        for id in chaines(&arbres, "tree_id") {
            if let Some(reste) = id.strip_prefix('r') {
                let cellule: u64 = reste.split('_').next().unwrap().parse().unwrap();
                if cellule % 8 == 7 && cellule < 40 {
                    recrues_en_trouee += 1;
                }
            }
        }
    }
    assert!(recrues_en_trouee > 0, "aucune recrue dans la trouée en 8 ans");
    // sim/cells : colonnes de semis, semis ≥ 0, hauteur > 0 là où il y a des semis.
    let cellules = partition(&dossier, "cells", T0 + 1);
    let semis_ha = nombres(&cellules, "seedlings_ha");
    let semis_h = nombres(&cellules, "seedling_h_mean");
    let mut avec_semis = 0;
    for (s, h) in semis_ha.iter().zip(semis_h.iter()) {
        let s = s.unwrap();
        assert!(s >= 0.0);
        if s > 0.0 {
            avec_semis += 1;
            assert!(h.unwrap() > 0.0);
        }
    }
    assert!(avec_semis > 0);
    // t0 : semis « en régime » partout où il y a des arbres d'une essence candidate.
    let cellules_t0 = partition(&dossier, "cells", T0);
    assert!(nombres(&cellules_t0, "seedlings_ha").iter().all(|s| s.unwrap() > 0.0));
    let _ = entiers(&cellules_t0, "cell_id");
    // Signalements : plus de « semis non simulés ».
    let flags = lire_parquet(&dossier.join("flags.parquet"));
    assert!(!chaines(&flags, "kind").iter().any(|k| k == "semis_non_simules"));
    std::fs::remove_dir_all(&dossier).unwrap();
}

#[test]
fn en_mode_ifn_direct_rien_ne_change_et_les_semis_sont_dits_non_simules() {
    let dossier = dossier_neuf("ifn-direct-semis");
    sorties::simuler_et_ecrire(&zone_d_essai(2), &lancement(1), &dossier).unwrap();
    let cellules = partition(&dossier, "cells", T0 + 1);
    assert!(cellules.schema().index_of("seedlings_ha").is_err());
    let flags = lire_parquet(&dossier.join("flags.parquet"));
    assert!(chaines(&flags, "kind").iter().any(|k| k == "semis_non_simules"));
    std::fs::remove_dir_all(&dossier).unwrap();
}

#[test]
fn une_trouee_sans_semencier_a_portee_est_signalee_des_t0() {
    // Noyau de 1 cellule : la trouée de la colonne 7 est à portée de la colonne 6 ; on vide aussi
    // la colonne 6 de ses arbres (sans changer sa H_dom), si bien que la colonne 7 n'a plus de
    // semencier à portée.
    let mut entrees = zone_cohortes(2);
    for ligne in entrees.regeneration.iter_mut() {
        if ligne.term == "kernel_scale_m" {
            ligne.value = 3.0; // d99 = 19,9 m, couvert par K = 1 (20 m)
        }
    }
    entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration {
        demi_largeur_noyau: 1,
        seuil_zero: 1e-9,
    });
    let mut arbres = Vec::new();
    for rang in 0..entrees.arbres.len() {
        let (_, colonne) = entrees.grille.ligne_colonne(entrees.arbres.cellule[rang]);
        if colonne != 6 {
            arbres.push(simulate::etat::ArbreNouveau {
                tree_id: entrees.arbres.tree_id[rang].clone(),
                espece: entrees.arbres.espece[rang].clone(),
                cellule: entrees.arbres.cellule[rang],
                x: entrees.arbres.x[rang],
                y: entrees.arbres.y[rang],
                d130: entrees.arbres.d130[rang],
                h: entrees.arbres.h[rang],
            });
        }
    }
    entrees.arbres = simulate::etat::EtatArbres::depuis_initiaux(arbres).unwrap();
    let dossier = dossier_neuf("cohortes-hors-portee");
    sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap();
    let flags = lire_parquet(&dossier.join("flags.parquet"));
    let sortes = chaines(&flags, "kind");
    let entites = chaines(&flags, "entity");
    let annees = entiers(&flags, "year");
    let mut a_t0 = Vec::new();
    for rang in 0..sortes.len() {
        if sortes[rang] == "trouee_hors_de_portee" && annees[rang] == T0 as i64 {
            a_t0.push(entites[rang].parse::<u64>().unwrap());
        }
    }
    a_t0.sort();
    assert_eq!(a_t0, vec![7, 15, 23, 31, 39]);
    std::fs::remove_dir_all(&dossier).unwrap();
}

#[test]
fn une_essence_candidate_sans_parametre_de_semis_arrete_avant_toute_ecriture() {
    let mut entrees = zone_cohortes(2);
    entrees.regeneration.retain(|l| l.term != "fecundity_seeds_per_m2_ba_yr");
    let dossier = dossier_neuf("cohortes-sans-terme");
    let erreur = sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("fecundity_seeds_per_m2_ba_yr"), "{}", erreur.message);
    assert!(!dossier.exists());
}

#[test]
fn la_config_sans_recruitment_est_refusee_et_cohorts_exige_son_bloc() {
    let base = "schema_version: 1\nzone: z\ncrs: EPSG:2154\ngrid:\n  resolution_m: 20\nmanagement: none\n";
    let sans = simulate::config::depuis_texte(&format!(
        "{base}simulate:\n  level: massif\n  seed: 1\n  t0: 2022\n  years: 1\n"
    ))
    .unwrap();
    let erreur = sans.recrutement().unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("recruitment") && erreur.message.contains("absent"));
    let inconnu = simulate::config::depuis_texte(&format!(
        "{base}simulate:\n  level: massif\n  seed: 1\n  t0: 2022\n  years: 1\n  recruitment: magie\n"
    ))
    .unwrap();
    assert!(inconnu.recrutement().unwrap_err().message.contains("magie"));
    let sans_bloc = simulate::config::depuis_texte(&format!(
        "{base}simulate:\n  level: massif\n  seed: 1\n  t0: 2022\n  years: 1\n  recruitment: cohorts\n"
    ))
    .unwrap();
    assert!(sans_bloc.recrutement().unwrap_err().message.contains("regeneration"));
    let complet = simulate::config::depuis_texte(&format!(
        "{base}simulate:\n  level: massif\n  seed: 1\n  t0: 2022\n  years: 1\n  recruitment: cohorts\n  regeneration:\n    kernel_truncation_cells: 3\n    zero_threshold: 1.0e-9\n"
    ))
    .unwrap();
    assert_eq!(
        complet.recrutement().unwrap(),
        ModeRecrutement::Cohortes(ReglagesRegeneration {
            demi_largeur_noyau: 3,
            seuil_zero: 1e-9
        })
    );
    let direct = simulate::config::depuis_texte(&format!(
        "{base}simulate:\n  level: massif\n  seed: 1\n  t0: 2022\n  years: 1\n  recruitment: ifn_direct\n"
    ))
    .unwrap();
    assert_eq!(direct.recrutement().unwrap(), ModeRecrutement::IfnDirect);
}

// ------------------------------------------------------------------------------------------
// Portée du noyau : K couvre la distance à 99 % (mission 080)

#[test]
fn d99_exact_vaut_la_forme_fermee_des_cas_simples() {
    // b = 2 (gaussienne 2D) : P(1, u) = 1 − exp(−u) = 0,99 → u = ln 100, d99 = a √(ln 100).
    for echelle in [3.0, 30.0, 120.0] {
        let attendu = echelle * 100.0_f64.ln().sqrt();
        let d99 = dispersion::distance_a_99_pourcent(echelle, 2.0);
        assert!((d99 - attendu).abs() < 1e-9 * attendu, "b = 2, a = {echelle} : {d99} contre {attendu}");
    }
    // b = 1 (exponentielle 2D) : P(2, u) = 1 − (1 + u) exp(−u) = 0,99 → u = 6,638352…
    let u = 6.638_352_2_f64;
    assert!((1.0 - (1.0 + u) * (-u).exp() - 0.99).abs() < 1e-7);
    let d99 = dispersion::distance_a_99_pourcent(30.0, 1.0);
    assert!((d99 - 30.0 * u).abs() < 1e-5, "b = 1 : {d99}");
    // b = 0,5 : P(4, u) = 1 − exp(−u) (1 + u + u²/2 + u³/6) ; le rayon rend bien 0,99.
    let d99 = dispersion::distance_a_99_pourcent(10.0, 0.5);
    let u = (d99 / 10.0_f64).sqrt();
    let part = 1.0 - (-u).exp() * (1.0 + u + u * u / 2.0 + u * u * u / 6.0);
    assert!((part - 0.99).abs() < 1e-12, "b = 0,5 : part {part}");
    // La part est croissante et vaut 0,99 au d99 (b quelconque, branche série et fraction continue).
    for (echelle, forme) in [(5.0, 0.7), (20.0, 1.5), (40.0, 3.0)] {
        let d99 = dispersion::distance_a_99_pourcent(echelle, forme);
        assert!((dispersion::part_dans_le_rayon(echelle, forme, d99) - 0.99).abs() < 1e-12);
        assert!(dispersion::part_dans_le_rayon(echelle, forme, 0.5 * d99) < 0.99);
    }
}

#[test]
fn un_k_qui_ne_couvre_pas_d99_est_refuse_et_nomme() {
    // a = 30 m, b = 1 : d99 = 199,2 m ; K = 7 couvre 175 m (refusé), K = 8 couvre 200 m (admis).
    let erreur = dispersion::verifier_portee("62", 30.0, 1.0, 25.0, 7).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    for mot in ["62", "d99 = 199.2 m", "kernel_truncation_cells = 7", "au moins 8 cellules"] {
        assert!(erreur.message.contains(mot), "« {mot} » absent de : {}", erreur.message);
    }
    dispersion::verifier_portee("62", 30.0, 1.0, 25.0, 8).unwrap();
    dispersion::verifier_portee("62", 30.0, 1.0, 25.0, 40).unwrap();
}

#[test]
fn la_zone_massif_refuse_un_k_trop_court_avant_toute_ecriture() {
    // Le contrat d'essai (7 m) est couvert par K = 2 ; avec 30 m (d99 = 199 m), K = 2 est trop court.
    let mut entrees = zone_cohortes(1);
    for ligne in entrees.regeneration.iter_mut() {
        if ligne.term == "kernel_scale_m" {
            ligne.value = 30.0;
        }
    }
    let dossier = dossier_neuf("cohortes-k-court");
    let erreur = sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("d99") && erreur.message.contains("kernel_truncation_cells = 3"), "{}", erreur.message);
    assert!(!dossier.exists());
}

#[test]
fn le_terme_retire_light_class_count_est_nomme_et_n_est_plus_au_contrat() {
    // Mission 084c : plus de classes de lumière. Le terme n'est plus lu (absent du contrat, plus exigé) ...
    assert!(semis::TERMES.iter().all(|(terme, _)| *terme != "light_class_count"));
    assert_eq!(semis::TERMES.len(), 22);
    // ... et, s'il est fourni, la lecture le refuse par un nom précis (terme_retire, utilisé par entrees).
    let raison = semis::terme_retire("light_class_count").expect("terme retiré");
    assert!(raison.contains("0.5") && raison.contains("compare directement"), "{raison}");
    // Un terme du contrat n'est pas un terme retiré.
    for (terme, _) in semis::TERMES.iter() {
        assert!(semis::terme_retire(terme).is_none(), "{terme}");
    }
    // Le jeu complet des vingt-deux termes, sans light_class_count, se lit.
    let referentiel = referentiel();
    let p = semis::parametres_de(&lignes_d_essai(), "03", &referentiel).unwrap();
    assert_eq!(p.loi_lumiere, loi_d_essai());
}

// ------------------------------------------------------------------------------------------
// Signalement ombre_semis_provisoire (mission 086) : renommé, et les essences hors de la plage de N testée nommées

fn parametres_a_tolerance(espece: &str, tolerance: f64) -> ParametresSemis {
    ParametresSemis { espece: espece.to_string(), tolerance_ombre: tolerance, ..parametres_d_essai() }
}

#[test]
fn une_essence_hors_de_la_plage_de_n_testee_est_nommee_une_essence_dans_la_plage_ne_l_est_pas() {
    let parametres = vec![
        parametres_a_tolerance("03", 3.0),  // dans la plage 1,5 à 4,6
        parametres_a_tolerance("09", 0.8),  // sous la plage
        parametres_a_tolerance("52", 4.9),  // au-dessus
        parametres_a_tolerance("62", 1.5),  // borne basse : dans la plage
        parametres_a_tolerance("31", 4.6),  // borne haute : dans la plage
    ];
    let hors = sorties::essences_hors_plage(&parametres);
    let noms: Vec<&str> = hors.iter().map(|(espece, _, _, _)| espece.as_str()).collect();
    assert_eq!(noms, vec!["09", "52"]);
    let message = sorties::message_ombre_semis_provisoire(&parametres);
    assert!(message.contains("09 (N = 0,8, plage 1,5 à 4,6)"), "{message}");
    assert!(message.contains("52 (N = 4,9, plage 1,5 à 4,6)"), "{message}");
    for dedans in ["03 (", "62 (", "31 ("] {
        assert!(!message.contains(dedans), "{dedans} ne doit pas être nommée : {message}");
    }
    assert!(message.contains("extrapolation"), "{message}");
    // Aucune essence hors plage : le message le dit, sans nommer personne.
    let message = sorties::message_ombre_semis_provisoire(&parametres[..1]);
    assert!(message.contains("aucune essence présente hors de cette plage"), "{message}");
    assert!(!message.contains("(N ="), "{message}");
}

#[test]
fn la_plage_de_n_testee_est_lue_du_contrat_et_non_du_code() {
    let referentiel = referentiel();
    // Plage resserrée à 3,5 à 4,0 : l'essence à N = 3 sort de la plage, sans toucher au code.
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        match l.term.as_str() {
            "klighs_tested_n_min" => l.value = 3.5,
            "klighs_tested_n_max" => l.value = 4.0,
            _ => {}
        }
    }
    let p = semis::parametres_de(&lignes, "03", &referentiel).unwrap();
    assert!(p.loi_lumiere.hors_plage(p.tolerance_ombre));
    let message = sorties::message_ombre_semis_provisoire(&[p]);
    assert!(message.contains("03 (N = 3, plage 3,5 à 4)"), "{message}");
    // Jeu d'essai ordinaire : N = 3 est dans la plage 1,5 à 4,6.
    let p = semis::parametres_de(&lignes_d_essai(), "03", &referentiel).unwrap();
    assert!(!p.loi_lumiere.hors_plage(p.tolerance_ombre));
    // Bornes inversées : code 2, qui nomme le terme.
    let mut lignes = lignes_d_essai();
    for l in lignes.iter_mut() {
        if l.term == "klighs_tested_n_min" {
            l.value = 5.0;
        }
    }
    let erreur = semis::parametres_de(&lignes, "03", &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("klighs_tested_n_min"), "{}", erreur.message);
}

#[test]
fn le_signalement_ombre_semis_provisoire_est_ecrit_et_nomme_l_essence_hors_plage() {
    // Une essence candidate (03) à N = 0,5, hors de 1,5 à 4,6 ; les autres à N = 3.
    let mut entrees = zone_cohortes(1);
    entrees.regeneration.push(ligne_regen(Some("03"), None, "shade_tolerance", 0.5, "1"));
    let dossier = dossier_neuf("cohortes-ombre-semis-provisoire");
    sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap();
    let flags = lire_parquet(&dossier.join("flags.parquet"));
    let sortes = chaines(&flags, "kind");
    let messages = chaines(&flags, "message");
    assert!(!sortes.iter().any(|k| k == "classes_lumiere_et_extinction_provisoires"), "ancien nom écrit");
    let rangs: Vec<usize> = (0..sortes.len()).filter(|r| sortes[*r] == "ombre_semis_provisoire").collect();
    assert_eq!(rangs.len(), 1, "un seul signalement : {sortes:?}");
    let message = &messages[rangs[0]];
    assert!(message.contains("03 (N = 0,5, plage 1,5 à 4,6)"), "{message}");
    for autre in ["09 (N", "05 (N", "52 (N"] {
        assert!(!message.contains(autre), "{autre} : {message}");
    }
    std::fs::remove_dir_all(&dossier).unwrap();
}

// ------------------------------------------------------------------------------------------
// Signalement limite_survie_semis_gaudio (mission 099) : écrit seulement si le pin sylvestre a des semis

#[test]
fn le_code_du_pin_sylvestre_est_celui_de_species_csv() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let texte = std::fs::read_to_string(racine.join("contracts").join("species.csv")).unwrap();
    let ligne = texte
        .lines()
        .find(|l| l.split(',').next() == Some(sorties::ESPAR_PIN_SYLVESTRE))
        .expect("code espar du pin sylvestre absent de species.csv");
    assert!(ligne.split(',').nth(1).unwrap().starts_with("Pinus sylvestris"), "{ligne}");
}

#[test]
fn le_message_de_gaudio_cite_la_source_et_dit_un_site_une_essence() {
    let message = sorties::message_limite_survie_semis_gaudio();
    for mot in ["Gaudio", "tel-00587487", "un site, une essence", "lumière", "végétation concurrente", "attaques biotiques", "sous-bois"] {
        assert!(message.contains(mot), "{mot} : {message}");
    }
    // Les mots de Pascal, sans paraphrase ajoutée.
    assert!(!message.contains("généralisé"), "{message}");
}

#[test]
fn le_pin_sylvestre_a_des_semis_s_il_est_candidat_du_mode_cohorts() {
    let sans = [parametres_a_tolerance("03", 3.0), parametres_a_tolerance("09", 3.0)];
    assert!(!sorties::pin_sylvestre_a_des_semis(&sans));
    let avec = [parametres_a_tolerance("03", 3.0), parametres_a_tolerance("52", 4.9)];
    assert!(sorties::pin_sylvestre_a_des_semis(&avec));
}

#[test]
fn sans_pin_sylvestre_le_signalement_de_gaudio_n_est_pas_ecrit() {
    // La zone d'essai n'a que 03 et 09 : le pin sylvestre n'a pas de semis, rien n'est écrit.
    let entrees = zone_cohortes(1);
    let dossier = dossier_neuf("cohortes-sans-pin");
    sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap();
    let sortes = chaines(&lire_parquet(&dossier.join("flags.parquet")), "kind");
    std::fs::remove_dir_all(&dossier).unwrap();
    assert!(sortes.iter().any(|k| k == "ombre_semis_provisoire"), "{sortes:?}");
    assert!(!sortes.iter().any(|k| k == "limite_survie_semis_gaudio"), "{sortes:?}");
}

#[test]
fn au_niveau_massif_le_pin_sylvestre_donne_une_ligne_de_gaudio_a_t0() {
    let mut entrees = zone_cohortes(2);
    entrees.parametres = non_regression::jeux_d_essai_avec_pin(true, true);
    entrees.arbres.espece[0] = sorties::ESPAR_PIN_SYLVESTRE.to_string();
    let dossier = dossier_neuf("cohortes-avec-pin");
    sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap();
    let flags = lire_parquet(&dossier.join("flags.parquet"));
    std::fs::remove_dir_all(&dossier).unwrap();
    let sortes = chaines(&flags, "kind");
    let rangs: Vec<usize> = (0..sortes.len()).filter(|r| sortes[*r] == "limite_survie_semis_gaudio").collect();
    assert_eq!(rangs.len(), 1, "une seule ligne : {sortes:?}");
    let r = rangs[0];
    assert_eq!(entiers(&flags, "year")[r], i64::from(T0));
    assert_eq!(chaines(&flags, "entity")[r], "zone_essai");
    assert_eq!(nombres(&flags, "value")[r], None);
    assert_eq!(chaines(&flags, "message")[r], sorties::message_limite_survie_semis_gaudio());
}

#[test]
fn en_ifn_direct_meme_avec_du_pin_sylvestre_aucune_ligne_de_gaudio() {
    let mut entrees = zone_d_essai(1);
    entrees.parametres = non_regression::jeux_d_essai_avec_pin(true, true);
    entrees.arbres.espece[0] = sorties::ESPAR_PIN_SYLVESTRE.to_string();
    let dossier = dossier_neuf("ifn-direct-avec-pin");
    sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier).unwrap();
    let sortes = chaines(&lire_parquet(&dossier.join("flags.parquet")), "kind");
    std::fs::remove_dir_all(&dossier).unwrap();
    assert!(sortes.iter().any(|k| k == "semis_non_simules"), "run ifn_direct : {sortes:?}");
    assert!(!sortes.iter().any(|k| k == "limite_survie_semis_gaudio"), "{sortes:?}");
}

// --- Grille de 20 m (ADR 0009) ---

#[test]
fn a_20_m_le_k_est_juge_en_metres_et_ceil_1_25_k25_est_admis() {
    // a = 30 m, b = 1 : d99 = 199,2 m. Avec 25 m il fallait K = 8 ; avec 20 m, ⌈1,25 × 8⌉ = 10 (200 m).
    let erreur = dispersion::verifier_portee("62", 30.0, 1.0, 20.0, 9).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    for mot in ["d99 = 199.2 m", "kernel_truncation_cells = 9", "au moins 10 cellules", "de 20 m"] {
        assert!(erreur.message.contains(mot), "« {mot} » absent de : {}", erreur.message);
    }
    dispersion::verifier_portee("62", 30.0, 1.0, 20.0, 10).unwrap();
    // K × 20 < d99 est refusé même quand K × 25 l'aurait été.
    assert!(dispersion::verifier_portee("62", 30.0, 1.0, 20.0, 8).is_err());
}
