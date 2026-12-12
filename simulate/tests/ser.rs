//! Tests du niveau SER (mission 063 ; src/ser.rs, src/memoire.rs, src/entrees.rs, src/sorties.rs) :
//! classes de diamètre, transferts entre classes (conservation des tiges), `bal` exact, diamètre
//! dominant, années écrites, cellules forestières, lecture de `cohorts_init`, estimation de
//! mémoire, et le niveau SER de bout en bout sur la zone d'essai en mémoire.
//!
//! Coordonnées : x = est, y = nord, en m, EPSG:2154 ; `cell_id` = ligne × largeur + colonne,
//! ligne 0 au nord ; coin nord-ouest de la zone d'essai (700 000 ; 6 501 000), cellules de 20 m (ADR 0009).
//! Les valeurs des paramètres sont des réglages d'essai, sans sens écologique.

#[path = "non_regression.rs"]
mod non_regression;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::{ArrayRef, Float32Array, Float64Array, Int64Array, RecordBatch, StringArray};
use arrow_schema::{DataType, Field, Schema};
use parquet::arrow::ArrowWriter;

use simulate::config::{ModeRecrutement, NiveauSimulation, ReglagesRegeneration, ReglagesSer};
use simulate::entrees;
use simulate::erreurs::CodeSortie;
use simulate::geotiff::Raster;
use simulate::memoire::{self, BesoinSer, PART_FIXE_SER};
use simulate::semis::{self, LigneRegeneration};
use simulate::ser::{self, Classes, EntreesSer, IndexForet, HORS_FORET};

use non_regression::{chaines, dossier_neuf, entiers, lancement, lire_parquet, nombres, zone_d_essai, T0, X0, Y0};

// ------------------------------------------------------------------------------------------
// Classes, transferts, bal, diamètre dominant

#[test]
fn les_classes_partent_du_seuil_de_recrutement_et_portent_leur_centre() {
    let classes = Classes::nouvelles(5.0, 6);
    let d_min = 23.5 / PI;
    assert!((classes.d_min_cm - d_min).abs() < 1e-15);
    for k in 0..6 {
        let centre = d_min + (k as f64 + 0.5) * 5.0;
        assert_eq!(classes.centres_cm[k], centre);
        let rayon_m = centre / 200.0;
        assert!((classes.surfaces_m2[k] - PI * rayon_m * rayon_m).abs() < 1e-15);
    }
}

#[test]
fn le_transfert_conserve_les_tiges_et_monte_la_part_dd_sur_w() {
    let survivants = [100.0, 40.0, 7.5, 3.0];
    // Δd < w : la part Δd / w monte d'une classe ; la dernière classe garde tout.
    let accroissements = [1.0, 2.5, 4.0, 3.0];
    let mut sortie = [0.0; 4];
    ser::transferer(&survivants, &accroissements, 5.0, &mut sortie).unwrap();
    let attendu = [
        100.0 * 0.8,
        100.0 * 0.2 + 40.0 * 0.5,
        40.0 * 0.5 + 7.5 * 0.2,
        7.5 * 0.8 + 3.0,
    ];
    for k in 0..4 {
        assert!((sortie[k] - attendu[k]).abs() < 1e-12, "classe {k} : {} au lieu de {}", sortie[k], attendu[k]);
    }
    let avant: f64 = survivants.iter().sum();
    let apres: f64 = sortie.iter().sum();
    assert!((avant - apres).abs() <= 1e-12 * avant);
}

#[test]
fn le_transfert_conserve_les_tiges_quand_la_croissance_depasse_une_classe() {
    // Δd = 1,6 w : 60 % montent de deux classes, 40 % d'une ; Δd ≥ K w : tout à la dernière.
    let survivants = [10.0, 20.0, 30.0, 40.0, 50.0];
    let accroissements = [8.0, 8.0, 8.0, 100.0, 0.0];
    let mut sortie = [0.0; 5];
    ser::transferer(&survivants, &accroissements, 5.0, &mut sortie).unwrap();
    let attendu = [0.0, 10.0 * 0.4, 10.0 * 0.6 + 20.0 * 0.4, 20.0 * 0.6 + 30.0 * 0.4, 30.0 * 0.6 + 40.0 + 50.0];
    for k in 0..5 {
        assert!((sortie[k] - attendu[k]).abs() < 1e-12, "classe {k} : {} au lieu de {}", sortie[k], attendu[k]);
    }
    let avant: f64 = survivants.iter().sum();
    let apres: f64 = sortie.iter().sum();
    assert!((avant - apres).abs() <= 1e-12 * avant);
}

#[test]
fn le_transfert_conserve_les_tiges_sur_un_grand_nombre_de_cas() {
    // Générateur congruentiel déterministe : 2 000 vecteurs de 15 classes, Δd de 0 à 3 w.
    let mut etat: u64 = 63;
    let mut tirer = || {
        etat = etat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (etat >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..2000 {
        let mut survivants = [0.0; 15];
        let mut accroissements = [0.0; 15];
        for k in 0..15 {
            survivants[k] = if tirer() < 0.2 { 0.0 } else { 500.0 * tirer() };
            accroissements[k] = 15.0 * tirer();
        }
        let mut sortie = [0.0; 15];
        ser::transferer(&survivants, &accroissements, 5.0, &mut sortie).unwrap();
        let avant: f64 = survivants.iter().sum();
        let apres: f64 = sortie.iter().sum();
        assert!((avant - apres).abs() <= 1e-12 * avant.max(1.0), "{avant} ≠ {apres}");
        for valeur in sortie {
            assert!(valeur >= 0.0);
        }
    }
}

#[test]
fn un_accroissement_non_fini_ou_negatif_est_un_controle_echoue() {
    let mut sortie = [0.0; 3];
    for delta in [f64::NAN, f64::INFINITY, -0.1] {
        let erreur = ser::transferer(&[1.0, 1.0, 1.0], &[0.5, delta, 0.5], 5.0, &mut sortie).unwrap_err();
        assert_eq!(erreur.code, CodeSortie::ControleEchoue, "{delta}");
    }
}

#[test]
fn bal_est_exact_sur_un_cas_a_trois_classes() {
    // Trois classes de 10 cm à partir du seuil ; deux essences. bal(k) = surface terrière des
    // classes strictement plus grosses, toutes essences, calculée ici à la main.
    let classes = Classes::nouvelles(10.0, 3);
    let g = |k: usize| {
        let d = 23.5 / PI + (k as f64 + 0.5) * 10.0;
        PI * (d / 200.0) * (d / 200.0)
    };
    // essence 0 : 120, 40, 0 tiges/ha ; essence 1 : 30, 20, 5 tiges/ha.
    let tiges: [f32; 6] = [120.0, 40.0, 0.0, 30.0, 20.0, 5.0];
    let mut densites = [0.0; 3];
    ser::densites_par_classe(&tiges, 3, &mut densites);
    assert_eq!(densites, [150.0, 60.0, 5.0]);
    let mut bal = [0.0; 3];
    ser::bal_par_classe(&densites, &classes.surfaces_m2, &mut bal);
    let attendu = [60.0 * g(1) + 5.0 * g(2), 5.0 * g(2), 0.0];
    for k in 0..3 {
        assert!((bal[k] - attendu[k]).abs() <= 1e-14 * attendu[0], "classe {k} : {} au lieu de {}", bal[k], attendu[k]);
    }
    assert_eq!(bal[2], 0.0, "la plus grosse classe n'a personne au-dessus d'elle");
    // La surface terrière totale et par essence.
    let mut ba = [0.0; 2];
    let totale = ser::surfaces_par_espece(&tiges, &classes, &mut ba);
    assert!((ba[0] - (120.0 * g(0) + 40.0 * g(1))).abs() < 1e-12);
    assert!((ba[1] - (30.0 * g(0) + 20.0 * g(1) + 5.0 * g(2))).abs() < 1e-12);
    assert!((totale - ba[0] - ba[1]).abs() < 1e-12);
}

#[test]
fn le_diametre_dominant_prend_les_100_plus_grosses_tiges() {
    let centres = [10.0, 20.0, 30.0];
    // 30 + 50 + 20 des 200 de la classe 0 font les 100 tiges.
    let d = ser::diametre_dominant_classes(&[200.0, 50.0, 30.0], &centres).unwrap();
    let attendu = ((30.0 * 900.0 + 50.0 * 400.0 + 20.0 * 100.0) / 100.0_f64).sqrt();
    assert!((d - attendu).abs() < 1e-12);
    // Moins de 100 tiges/ha : toutes.
    let d = ser::diametre_dominant_classes(&[10.0, 0.0, 30.0], &centres).unwrap();
    let attendu = ((10.0 * 100.0 + 30.0 * 900.0) / 40.0_f64).sqrt();
    assert!((d - attendu).abs() < 1e-12);
    assert_eq!(ser::diametre_dominant_classes(&[0.0, 0.0, 0.0], &centres), None);
}

#[test]
fn les_annees_ecrites_sont_t0_le_pas_et_la_derniere() {
    assert_eq!(ser::annees_ecrites(2022, 5, 2), vec![2022, 2024, 2026, 2027]);
    assert_eq!(ser::annees_ecrites(2022, 3, 3), vec![2022, 2025]);
    assert_eq!(ser::annees_ecrites(2022, 3, 1), vec![2022, 2023, 2024, 2025]);
    assert_eq!(ser::annees_ecrites(2022, 2, 10), vec![2022, 2024]);
    assert_eq!(ser::annees_ecrites(2022, 100, 10).len(), 11);
}

#[test]
fn le_bloc_ser_de_config_yml_est_exige_au_niveau_ser_sans_valeur_par_defaut() {
    let base = "schema_version: 1\nzone: z\ncrs: \"EPSG:2154\"\ngrid:\n  resolution_m: 20\nmanagement: aucune\n\
                simulate:\n  level: ser\n  seed: 1\n  t0: 2022\n  years: 3\n";
    let sans = simulate::config::depuis_texte(base).unwrap();
    let erreur = sans.reglages_ser().unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("simulate.ser") && erreur.message.contains("absent"), "{}", erreur.message);
    let complet = format!("{base}  ser:\n    diameter_class_width_cm: 5\n    diameter_classes: 6\n    write_step: 2\n");
    let reglages = simulate::config::depuis_texte(&complet).unwrap().reglages_ser().unwrap();
    assert_eq!(reglages, ReglagesSer { largeur_classe_cm: 5.0, classes: 6, pas_ecriture: 2 });
    let incomplet = format!("{base}  ser:\n    diameter_classes: 1\n    write_step: 0\n");
    let erreur = simulate::config::depuis_texte(&incomplet).unwrap().reglages_ser().unwrap_err();
    assert!(erreur.message.contains("diameter_class_width_cm"), "{}", erreur.message);
    let faux = format!("{base}  ser:\n    diameter_class_width_cm: 5\n    diameter_classes: 1\n    write_step: 1\n");
    let erreur = simulate::config::depuis_texte(&faux).unwrap().reglages_ser().unwrap_err();
    assert!(erreur.message.contains("au moins 2"), "{}", erreur.message);
}

// ------------------------------------------------------------------------------------------
// Cellules forestières

fn masque(largeur: usize, hauteur: usize, valeurs: Vec<f32>) -> Raster {
    Raster {
        largeur,
        hauteur,
        origine_x: X0,
        origine_y: Y0,
        pixel_x: 20.0,
        pixel_y: 20.0,
        nodata: 65535.0,
        bandes: vec![valeurs],
    }
}

#[test]
fn un_point_connu_tombe_dans_la_bonne_cellule_forestiere() {
    // Zone d'essai de 8 × 6 cellules, la cellule 47 hors de grid.tif. Masque : la colonne 0 hors
    // forêt. Le point (est 700 037,5 ; nord 6 500 962,5), EPSG:2154, est le centre de la cellule
    // (ligne 1, colonne 1), cell_id 9 : 6 cellules forestières le précèdent (cell_id 1 à 7).
    let entrees = zone_d_essai(1);
    let grille = &entrees.grille;
    let mut valeurs = vec![1.0_f32; 48];
    for ligne in 0..6 {
        valeurs[ligne * 8] = 0.0;
    }
    let foret = IndexForet::depuis_masque(grille, &masque(8, 6, valeurs)).unwrap();
    let cellule = grille.cellule_de(700_037.5, 6_500_962.5).unwrap();
    assert_eq!(cellule, 9);
    assert_eq!(foret.rang(9), Some(7));
    assert_eq!(foret.cellule_de_rang[7], 9);
    assert_eq!(foret.rang(8), None, "colonne 0 hors forêt");
    assert_eq!(foret.rang_de_cellule[47], HORS_FORET, "hors de grid.tif");
    assert_eq!(foret.nombre(), 48 - 6 - 1);
    for (rang, cellule) in foret.cellule_de_rang.iter().enumerate() {
        assert_eq!(foret.rang(*cellule as usize), Some(rang));
    }
}

#[test]
fn un_masque_sans_0_ni_1_ou_non_aligne_est_refuse() {
    let entrees = zone_d_essai(1);
    let mut valeurs = vec![1.0_f32; 48];
    valeurs[5] = 2.0;
    let erreur = IndexForet::depuis_masque(&entrees.grille, &masque(8, 6, valeurs)).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    let mut valeurs = vec![1.0_f32; 48];
    valeurs[5] = 65535.0;
    assert!(IndexForet::depuis_masque(&entrees.grille, &masque(8, 6, valeurs)).is_err());
    let erreur = IndexForet::depuis_masque(&entrees.grille, &masque(7, 6, vec![1.0; 42])).unwrap_err();
    assert!(erreur.message.contains("non aligné"), "{}", erreur.message);
}

// ------------------------------------------------------------------------------------------
// cohorts_init

/// Écrit un `cohorts_init.parquet` d'essai : (cell_id, essence, d_class, tiges/ha).
fn ecrire_cohortes(chemin: &Path, lignes: &[(i64, &str, i64, f64)]) {
    let schema = Arc::new(Schema::new(vec![
        Field::new("cell_id", DataType::Int64, false),
        Field::new("species", DataType::Utf8, false),
        Field::new("d_class", DataType::Int64, false),
        Field::new("stems_ha", DataType::Float64, false),
        Field::new("source", DataType::Utf8, false),
    ]));
    let colonnes: Vec<ArrayRef> = vec![
        Arc::new(Int64Array::from(lignes.iter().map(|l| l.0).collect::<Vec<i64>>())),
        Arc::new(StringArray::from(lignes.iter().map(|l| l.1).collect::<Vec<&str>>())),
        Arc::new(Int64Array::from(lignes.iter().map(|l| l.2).collect::<Vec<i64>>())),
        Arc::new(Float64Array::from(lignes.iter().map(|l| l.3).collect::<Vec<f64>>())),
        Arc::new(StringArray::from(vec!["essai"; lignes.len()])),
    ];
    let lot = RecordBatch::try_new(schema.clone(), colonnes).unwrap();
    std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    let mut ecrivain = ArrowWriter::try_new(std::fs::File::create(chemin).unwrap(), schema, None).unwrap();
    ecrivain.write(&lot).unwrap();
    ecrivain.close().unwrap();
}

fn foret_complete() -> IndexForet {
    let entrees = zone_d_essai(1);
    IndexForet::depuis_masque(&entrees.grille, &masque(8, 6, vec![1.0; 48])).unwrap()
}

fn lire(lignes: &[(i64, &str, i64, f64)], nom: &str) -> Result<Vec<f32>, simulate::erreurs::Erreur> {
    let dossier = dossier_neuf(nom);
    let chemin = dossier.join("cohorts_init.parquet");
    ecrire_cohortes(&chemin, lignes);
    let entrees = zone_d_essai(1);
    let foret = foret_complete();
    let essences = vec!["03".to_string(), "09".to_string()];
    let mut tiges = vec![entrees::ABSENTE; foret.nombre() * 2 * 3];
    let resultat = entrees::lire_cohortes(&chemin, &entrees.grille, &foret, &essences, 3, &mut tiges);
    let _ = std::fs::remove_dir_all(&dossier);
    resultat.map(|_| tiges)
}

#[test]
fn les_cohortes_sont_rangees_par_cellule_essence_et_classe_et_le_reste_vaut_0() {
    let tiges = lire(&[(0, "03", 0, 12.5), (0, "09", 2, 3.0), (46, "03", 1, 7.25)], "cohortes-ok").unwrap();
    assert_eq!(tiges.len(), 47 * 6);
    assert_eq!(tiges[0], 12.5);
    assert_eq!(tiges[3 + 2], 3.0);
    assert_eq!(tiges[46 * 6 + 1], 7.25);
    let non_nuls = tiges.iter().filter(|v| **v != 0.0).count();
    assert_eq!(non_nuls, 3, "les classes sans ligne valent 0, aucune ne reste « absente »");
}

#[test]
fn les_cohortes_fautives_sont_refusees_en_code_2_avec_leur_cause() {
    let cas: [(&str, Vec<(i64, &str, i64, f64)>, &str); 6] = [
        ("doublon", vec![(1, "03", 0, 1.0), (1, "03", 0, 2.0)], "doublon"),
        ("classe", vec![(1, "03", 3, 1.0)], "d_class 3 hors"),
        ("grille", vec![(48, "03", 0, 1.0)], "hors de la grille"),
        ("foret", vec![(47, "03", 0, 1.0)], "hors forêt"),
        ("negatif", vec![(1, "03", 0, -3.0)], "stems_ha = -3"),
        ("essence", vec![(1, "61", 0, 1.0)], "« 61 »"),
    ];
    for (nom, lignes, mot) in cas {
        let erreur = lire(&lignes, nom).unwrap_err();
        assert_eq!(erreur.code, CodeSortie::EntreeRefusee, "[{nom}] {}", erreur.message);
        assert!(erreur.message.contains(mot), "[{nom}] {}", erreur.message);
    }
}

#[test]
fn les_essences_des_cohortes_sont_triees_et_dans_le_referentiel() {
    let dossier = dossier_neuf("cohortes-essences");
    let chemin = dossier.join("cohorts_init.parquet");
    ecrire_cohortes(&chemin, &[(0, "09", 0, 1.0), (1, "03", 0, 1.0), (2, "09", 1, 1.0)]);
    let referentiel = non_regression::referentiel();
    assert_eq!(entrees::essences_des_cohortes(&chemin, &referentiel).unwrap(), vec!["03", "09"]);
    ecrire_cohortes(&chemin, &[(0, "99", 0, 1.0)]);
    let erreur = entrees::essences_des_cohortes(&chemin, &referentiel).unwrap_err();
    assert!(erreur.message.contains("99") && erreur.message.contains("hors référentiel"), "{}", erreur.message);
    let erreur = entrees::essences_des_cohortes(&dossier.join("absent.parquet"), &referentiel).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("absent"), "{}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

// ------------------------------------------------------------------------------------------
// Estimation de mémoire

#[test]
fn l_estimation_du_niveau_ser_est_la_formule_fermee() {
    let besoin = BesoinSer {
        cellules_grille: 1000,
        cellules_foret: 800,
        especes: 2,
        classes: 6,
        classes_semis: 8,
        candidates: 2,
        valeurs_fft: 1200,
        valeurs_spectre: 620,
        lignes_par_fichier: 65_536,
        valeurs_noyaux: 50,
        spectres_gardes: 2,
    };
    let durable = 33 * 1000 + 800 * (4 + 8 + 4 * 2 * 6 + 8 * 8) + 16 * 620 * 2 + 8 * 50;
    let pas = 800 * (16 + 8 * 2) + 1000 * 17 + 16 * 620 + 8 * 1200;
    let ecriture = (800 * 2 * 6) * memoire::OCTETS_LIGNE_ECRITE;
    let lecture = (800 * 2 * 6) * memoire::OCTETS_LIGNE_LUE;
    let attendu = PART_FIXE_SER + durable + pas.max(ecriture).max(lecture);
    assert_eq!(memoire::estimer_ser(&besoin).unwrap(), attendu);
    // L'état grandit avec les classes : 4 octets par cellule forestière, essence et classe.
    let plus = BesoinSer { classes: 7, ..besoin };
    let ecart = memoire::estimer_ser(&plus).unwrap() - memoire::estimer_ser(&besoin).unwrap();
    assert!(ecart >= 4 * 800 * 2, "{ecart}");
    // Hors de portée : code 4, jamais un débordement.
    let enorme = BesoinSer { cellules_foret: u64::MAX / 2, ..besoin };
    assert_eq!(memoire::estimer_ser(&enorme).unwrap_err().code, CodeSortie::MemoireInsuffisante);
}

// ------------------------------------------------------------------------------------------
// Le niveau SER de bout en bout, sur la zone d'essai en mémoire

fn lignes_regeneration() -> Vec<LigneRegeneration> {
    // kernel_scale_m = 7 m : d99 = 46,5 m, couvert par K = 3 cellules de 20 m (mission 080).
    let valeurs = [
        7.0, 1.0, 10.0, 1000.0, 0.5, 0.4, 3.0, 0.5, 0.9, 1.3, 0.184, 9.091, -1.238, 1.0, 9.0, 5.0, 0.1, -0.4, 0.025, 1.0, 1.5, 4.6,
    ];
    let mut lignes = Vec::new();
    for (rang, (terme, unite)) in semis::TERMES.iter().enumerate() {
        lignes.push(LigneRegeneration {
            species: None,
            species_group: Some("toutes_essences".to_string()),
            term: terme.to_string(),
            value: valeurs[rang],
            unit: unite.to_string(),
            provisoire: true,
            source: "essai".to_string(),
        });
    }
    lignes
}

/// La zone d'essai au niveau SER : toutes les cellules de la grille forestières sauf la colonne 0 ;
/// cohortes de 03 et 09 dans 3 classes de 10 cm, écrites dans `dossier`.
fn zone_ser(years: u32, pas_ecriture: u32, dossier: &Path) -> simulate::entrees::Entrees {
    zone_ser_avec_pin(years, pas_ecriture, dossier, false)
}

/// Comme [`zone_ser`] ; avec `pin`, une cohorte de pin sylvestre (52) dans la cellule 9 : l'essence est présente et
/// candidate (mission 099).
fn zone_ser_avec_pin(years: u32, pas_ecriture: u32, dossier: &Path, pin: bool) -> simulate::entrees::Entrees {
    let mut entrees = zone_d_essai(years);
    if pin {
        entrees.parametres = non_regression::jeux_d_essai_avec_pin(true, true);
    }
    entrees.reglages.niveau = NiveauSimulation::Ser;
    entrees.arbres = simulate::etat::EtatArbres::vide();
    entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration {
        demi_largeur_noyau: 3,
        seuil_zero: 1e-9,
    });
    entrees.regeneration = lignes_regeneration();
    let mut valeurs = vec![1.0_f32; 48];
    for ligne in 0..6 {
        valeurs[ligne * 8] = 0.0;
    }
    let foret = IndexForet::depuis_masque(&entrees.grille, &masque(8, 6, valeurs)).unwrap();
    let mut lignes: Vec<(i64, &str, i64, f64)> = Vec::new();
    for cellule in foret.cellule_de_rang.iter() {
        let c = i64::from(*cellule);
        let colonne = c % 8;
        if colonne < 4 {
            lignes.push((c, "03", 0, 80.0 + c as f64));
            lignes.push((c, "03", 1, 40.0));
        }
        if colonne >= 3 {
            lignes.push((c, "09", 1, 25.0));
            lignes.push((c, "09", 2, 10.0 + 0.5 * c as f64));
        }
    }
    if pin {
        lignes.push((9, "52", 1, 30.0));
        lignes.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    }
    let chemin = dossier.join("cohorts_init.parquet");
    ecrire_cohortes(&chemin, &lignes);
    let mut essences = vec!["03".to_string(), "09".to_string()];
    if pin {
        essences.push("52".to_string());
    }
    entrees.ser = Some(EntreesSer {
        reglages: ReglagesSer {
            largeur_classe_cm: 10.0,
            classes: 3,
            pas_ecriture,
        },
        foret,
        chemin_cohortes: chemin,
        essences,
    });
    entrees
}

fn fichiers(dossier: &Path) -> Vec<(String, Vec<u8>)> {
    let mut resultat = Vec::new();
    let mut a_voir: Vec<PathBuf> = vec![dossier.to_path_buf()];
    while let Some(courant) = a_voir.pop() {
        for entree in std::fs::read_dir(&courant).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.is_dir() {
                a_voir.push(chemin);
            } else if chemin.extension().and_then(|e| e.to_str()) == Some("parquet") {
                let relatif = chemin.strip_prefix(dossier).unwrap().to_string_lossy().to_string();
                resultat.push((relatif, std::fs::read(&chemin).unwrap()));
            }
        }
    }
    resultat.sort();
    resultat
}

fn tiges_f32(lot: &RecordBatch) -> Vec<f32> {
    let colonne = lot.column_by_name("stems_ha").unwrap();
    let valeurs = colonne.as_any().downcast_ref::<Float32Array>().unwrap();
    (0..valeurs.len()).map(|i| valeurs.value(i)).collect()
}

#[test]
fn le_niveau_ser_ecrit_cohortes_et_cellules_aux_annees_retenues_sans_arbres() {
    let dossier = dossier_neuf("ser-bout-en-bout");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(5, 2, &dossier);
    let sim = dossier.join("sim");
    let bilan = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    assert!(!sim.join("trees").exists(), "aucun sim/trees au niveau SER");
    for sorte in ["cohorts", "cells"] {
        let mut annees: Vec<String> = std::fs::read_dir(sim.join(sorte))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        annees.sort();
        assert_eq!(annees, vec!["year=2022", "year=2024", "year=2026", "year=2027"], "sim/{sorte}");
    }
    // t0 redonne cohorts_init (en f32), dans l'ordre (cell_id, essence, classe).
    let t0 = lire_parquet(&sim.join("cohorts").join(format!("year={T0}")).join("part-00000.parquet"));
    let cellules = entiers(&t0, "cell_id");
    let especes = chaines(&t0, "species");
    let classes = entiers(&t0, "d_class");
    let tiges = tiges_f32(&t0);
    assert_eq!(cellules[0], 1);
    assert_eq!((especes[0].as_str(), classes[0], tiges[0]), ("03", 0, 81.0));
    assert_eq!((especes[1].as_str(), classes[1], tiges[1]), ("03", 1, 40.0));
    for rang in 1..cellules.len() {
        let avant = (cellules[rang - 1], especes[rang - 1].clone(), classes[rang - 1]);
        let apres = (cellules[rang], especes[rang].clone(), classes[rang]);
        assert!(avant < apres, "lignes non triées ou en double");
    }
    // Dans sim/cells, les tiges de chaque couple (cellule, essence) sont la somme des classes.
    for annee in [2022, 2027] {
        let coh = lire_parquet(&sim.join("cohorts").join(format!("year={annee}")).join("part-00000.parquet"));
        let cel = lire_parquet(&sim.join("cells").join(format!("year={annee}")).join("part-00000.parquet"));
        let mut sommes = std::collections::BTreeMap::new();
        for ((c, s), t) in entiers(&coh, "cell_id").into_iter().zip(chaines(&coh, "species")).zip(tiges_f32(&coh)) {
            *sommes.entry((c, s)).or_insert(0.0) += f64::from(t);
        }
        let stems = nombres(&cel, "stems_ha");
        let semis = nombres(&cel, "seedlings_ha");
        for (rang, (c, s)) in entiers(&cel, "cell_id").into_iter().zip(chaines(&cel, "species")).enumerate() {
            let attendu = sommes.get(&(c, s.clone())).copied().unwrap_or(0.0);
            assert!((stems[rang].unwrap() - attendu).abs() <= 1e-12 * attendu.max(1.0), "{annee}, {c}, {s}");
            assert!(semis[rang].is_some(), "seedlings_ha écrite sur chaque ligne en mode cohorts");
        }
        assert!(!entiers(&cel, "cell_id").contains(&0), "la cellule 0 n'est pas forestière");
    }
    let run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["level"], "ser");
    assert_eq!(run["recruitment"], "cohorts");
    assert_eq!(run["edge_disks"], 0);
    assert!(run["memory_estimate_max_bytes"].as_u64().unwrap() >= run["memory_estimate_bytes"].as_u64().unwrap());
    assert_eq!(bilan.lignes_arbres, 0);
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn le_niveau_ser_est_identique_de_1_a_3_fils() {
    let mut empreintes = Vec::new();
    for fils in [1, 3] {
        let dossier = dossier_neuf(&format!("ser-fils-{fils}"));
        std::fs::create_dir_all(&dossier).unwrap();
        let entrees = zone_ser(4, 1, &dossier);
        let sim = dossier.join("sim");
        simulate::sorties::simuler_et_ecrire(&entrees, &lancement(fils), &sim).unwrap();
        empreintes.push(fichiers(&sim));
        let _ = std::fs::remove_dir_all(&dossier);
    }
    assert!(!empreintes[0].is_empty());
    assert_eq!(empreintes[0], empreintes[1], "sorties différentes entre 1 et 3 fils");
}

#[test]
fn le_niveau_ser_refuse_ifn_direct_et_une_memoire_trop_faible() {
    let dossier = dossier_neuf("ser-refus");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(1, 1, &dossier);
    let mut faible = lancement(1);
    faible.memoire_disponible = 1;
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &faible, &dossier.join("sim")).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::MemoireInsuffisante);
    assert!(!dossier.join("sim").exists(), "rien n'est écrit avant la vérification de la mémoire");
    entrees.recrutement = ModeRecrutement::IfnDirect;
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier.join("sim")).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    assert!(erreur.message.contains("cohorts"), "{}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn le_niveau_ser_refuse_un_k_qui_ne_couvre_pas_d99_avant_toute_ecriture() {
    // kernel_scale_m = 30 m (forme 1) : d99 = 199,2 m ; K = 2 couvre 50 m (mission 080).
    let dossier = dossier_neuf("ser-k-court");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(1, 1, &dossier);
    for ligne in entrees.regeneration.iter_mut() {
        if ligne.term == "kernel_scale_m" {
            ligne.value = 30.0;
        }
    }
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &dossier.join("sim")).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::EntreeRefusee);
    for mot in ["03", "d99 = 199.2 m", "kernel_truncation_cells = 3"] {
        assert!(erreur.message.contains(mot), "« {mot} » absent de : {}", erreur.message);
    }
    assert!(!dossier.join("sim").exists(), "rien n'est écrit");
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn un_nan_injecte_au_niveau_ser_est_un_controle_echoue() {
    let dossier = dossier_neuf("ser-nan");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(2, 1, &dossier);
    let mut avec_nan = lancement(1);
    avec_nan.inject_nan = Some(T0 + 1);
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &avec_nan, &dossier.join("sim")).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::ControleEchoue);
    assert!(erreur.message.contains("NaN"), "{}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn au_niveau_ser_une_cellule_ombragee_n_est_pas_bornee_la_premiere_annee() {
    // Reprise de 062 : le stock initial « en régime » est l'état stationnaire à la survie de la
    // cellule, ombre du couvert de t0 comprise. Avec un coefficient d'extinction d'essai très fort,
    // la lumière de toute cellule qui a des adultes tombe dans la classe 0, sous le seuil de lumière : survie 0,9 − 0,184.
    let dossier = dossier_neuf("ser-ombre-premiere-annee");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(1, 1, &dossier);
    for ligne in entrees.regeneration.iter_mut() {
        if ligne.term == "light_extinction_coef" {
            ligne.value = 1000.0;
        }
    }
    let sim = dossier.join("sim");
    let bilan = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["seedling_stock_limited"], 0, "le stock initial borne le flux dès la première année à l'ombre");
    assert_eq!(bilan.comptes.stock_de_semis_limitant, 0);
    assert!(run["recruits"].as_u64().unwrap() > 0, "le test ne discriminerait rien sans recrue");
    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
fn au_niveau_ser_le_pin_sylvestre_donne_une_ligne_de_gaudio_a_t0_et_sans_pin_aucune() {
    for (pin, nom) in [(true, "ser-avec-pin"), (false, "ser-sans-pin")] {
        let dossier = dossier_neuf(nom);
        std::fs::create_dir_all(&dossier).unwrap();
        let entrees = zone_ser_avec_pin(1, 1, &dossier, pin);
        let sim = dossier.join("sim");
        simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
        let flags = lire_parquet(&sim.join("flags.parquet"));
        let sortes = chaines(&flags, "kind");
        let rangs: Vec<usize> = (0..sortes.len()).filter(|r| sortes[*r] == "limite_survie_semis_gaudio").collect();
        if pin {
            assert_eq!(rangs.len(), 1, "une seule ligne : {sortes:?}");
            let r = rangs[0];
            assert_eq!(entiers(&flags, "year")[r], i64::from(T0));
            assert_eq!(chaines(&flags, "entity")[r], "zone_essai");
            assert_eq!(nombres(&flags, "value")[r], None);
            assert_eq!(chaines(&flags, "message")[r], simulate::sorties::message_limite_survie_semis_gaudio());
        } else {
            assert!(rangs.is_empty(), "{sortes:?}");
        }
        std::fs::remove_dir_all(&dossier).unwrap();
    }
}

/// Tous les fichiers `part-*.parquet` d'une partition, dans l'ordre des noms (un seul tenant : un fichier ; par dalles : un
/// ou plusieurs par dalle).
fn lire_partition(dossier: &Path) -> Vec<RecordBatch> {
    let mut noms: Vec<PathBuf> = std::fs::read_dir(dossier)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|c| c.extension().and_then(|e| e.to_str()) == Some("parquet"))
        .collect();
    noms.sort();
    noms.iter().map(|c| lire_parquet(c)).collect()
}

/// Les colonnes d'une année, rangées dans l'ordre (cell_id, essence, classe) : par dalles, les lignes sont écrites dalle par
/// dalle, non dans l'ordre des cell_id.
#[allow(clippy::type_complexity)]
fn lignes_triees(
    cohortes: &[RecordBatch],
    cellules: &[RecordBatch],
) -> (Vec<i64>, Vec<String>, Vec<i64>, Vec<f32>, Vec<i64>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let mut coh: Vec<(i64, String, i64, f32)> = Vec::new();
    for lot in cohortes {
        let (c, e, d, t) = (entiers(lot, "cell_id"), chaines(lot, "species"), entiers(lot, "d_class"), tiges_f32(lot));
        for i in 0..c.len() {
            coh.push((c[i], e[i].clone(), d[i], t[i]));
        }
    }
    coh.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    let mut cel: Vec<(i64, String, Option<f64>, Option<f64>)> = Vec::new();
    for lot in cellules {
        let (c, e, s, h) = (entiers(lot, "cell_id"), chaines(lot, "species"), nombres(lot, "seedlings_ha"), nombres(lot, "h_dom_m"));
        for i in 0..c.len() {
            cel.push((c[i], e[i].clone(), s[i], h[i]));
        }
    }
    cel.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    (
        coh.iter().map(|l| l.0).collect(),
        coh.iter().map(|l| l.1.clone()).collect(),
        coh.iter().map(|l| l.2).collect(),
        coh.iter().map(|l| l.3).collect(),
        cel.iter().map(|l| l.0).collect(),
        cel.iter().map(|l| l.2).collect(),
        cel.iter().map(|l| l.3).collect(),
    )
}

/// Retire de run.json ce qui dépend du calcul et non de la simulation : le nombre de valeurs mises à zéro (bruit de FFT,
/// exception de la spec) et les mesures de temps et de mémoire.
fn retirer_les_champs_de_calcul(valeur: &mut serde_json::Value) {
    if let serde_json::Value::Object(objet) = valeur {
        for cle in ["zeroed_values", "values_zeroed"] {
            objet.remove(cle);
        }
        let a_retirer: Vec<String> = objet
            .keys()
            .filter(|k| k.contains("seconds") || k.contains("duration") || k.contains("elapsed") || k.contains("memory"))
            .cloned()
            .collect();
        for cle in a_retirer {
            objet.remove(&cle);
        }
        for (_, v) in objet.iter_mut() {
            retirer_les_champs_de_calcul(v);
        }
    }
}

/// Étape 7 (mission 210) : la convolution des graines par dalles (`simulate.regeneration.tiling_cells`) donne les mêmes
/// cohortes et les mêmes cellules qu'un seul tenant : entiers et noms identiques, réels à l'arrondi de la FFT près
/// (tiges en f32 : 1e-6 relatif ; semis : 1e-9 du maximum). Dalles de 3 et de 5 sur une grille de 8 × 6 (K = 3), 5 ans.
#[test]
fn le_niveau_ser_par_dalles_redonne_le_calcul_d_un_seul_tenant() {
    let mut sorties = Vec::new();
    let mut resumes: Vec<(serde_json::Value, Vec<String>)> = Vec::new();
    for cote in [None, Some(3_usize), Some(5)] {
        let dossier = dossier_neuf(&format!("ser-dalles-{}", cote.unwrap_or(0)));
        std::fs::create_dir_all(&dossier).unwrap();
        let mut entrees = zone_ser(5, 1, &dossier);
        entrees.tuiles_cote = cote;
        let sim = dossier.join("sim");
        simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
        let mut annees = Vec::new();
        for annee in T0..=T0 + 5 {
            let coh = lire_partition(&sim.join("cohorts").join(format!("year={annee}")));
            let cel = lire_partition(&sim.join("cells").join(format!("year={annee}")));
            annees.push(lignes_triees(&coh, &cel));
        }
        let mut run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
        retirer_les_champs_de_calcul(&mut run);
        let flags = lire_parquet(&sim.join("flags.parquet"));
        let mut lignes_flags: Vec<String> = (0..entiers(&flags, "year").len())
            .map(|r| {
                format!(
                    "{}|{}|{}|{}|{:?}",
                    entiers(&flags, "year")[r],
                    chaines(&flags, "entity")[r],
                    chaines(&flags, "kind")[r],
                    chaines(&flags, "message")[r],
                    nombres(&flags, "value")[r]
                )
            })
            .collect();
        lignes_flags.sort();
        resumes.push((run, lignes_flags));
        let _ = std::fs::remove_dir_all(&dossier);
        sorties.push(annees);
    }
    let reference = &sorties[0];
    assert!(!resumes[0].1.is_empty(), "épreuve sans signalement : flags.parquet ne prouve rien");
    assert!(resumes[0].1.iter().any(|l| !l.starts_with("2022|")), "épreuve sans signalement des années suivantes");
    assert!(resumes[0].1.iter().any(|l| l.starts_with("2022|")), "épreuve sans signalement de t0");
    for (rang, autre) in sorties.iter().enumerate().skip(1) {
        assert_eq!(resumes[0].0, resumes[rang].0, "essai {rang} : run.json (hors valeurs mises à zéro et mesures de calcul)");
        assert_eq!(resumes[0].1, resumes[rang].1, "essai {rang} : flags.parquet");
        for (a, b) in reference.iter().zip(autre.iter()) {
            assert_eq!(a.6.len(), b.6.len(), "essai {rang} : nombre de h_dom_m");
            for (x, y) in a.6.iter().zip(b.6.iter()) {
                let (x, y) = (x.unwrap(), y.unwrap());
                assert!((x - y).abs() <= 1e-9 * x.abs().max(1.0), "essai {rang} : h_dom_m {x} contre {y}");
            }
            assert_eq!((&a.0, &a.1, &a.2), (&b.0, &b.1, &b.2), "essai {rang} : cellules, essences, classes");
            assert_eq!(a.4, b.4, "essai {rang} : cellules de sim/cells");
            assert_eq!(a.3.len(), b.3.len(), "essai {rang} : nombre de tiges");
            assert_eq!(a.5.len(), b.5.len(), "essai {rang} : nombre de lignes de semis");
            for (x, y) in a.3.iter().zip(b.3.iter()) {
                assert!((x - y).abs() <= 1e-6 * x.abs().max(1.0), "essai {rang} : tiges {x} contre {y}");
            }
            let maximum = a.5.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
            assert!(maximum > 0.0, "épreuve sans semis");
            for (x, y) in a.5.iter().zip(b.5.iter()) {
                let (x, y) = (x.unwrap(), y.unwrap());
                assert!((x - y).abs() <= 1e-9 * maximum, "essai {rang} : semis {x} contre {y}");
            }
        }
    }
}

/// L'état au t0 d'une zone SER, puis `annees` pas annuels : d'un seul tenant (`cote` = `None`) ou dalle par dalle (`bande`
/// cellules d'échange). Rend les tiges, les h_dom et les densités de semis de toute la grille.
fn etat_apres(annees: i32, cote: Option<usize>, bande: usize) -> (Vec<f32>, Vec<f64>, Vec<Vec<f64>>, Bilan) {
    etat_apres_zone(false, annees, cote, bande)
}

/// La zone d'essai à sources inégales (règle |Q|) : toutes les cellules forestières portent du chêne (03, classe 1) ; le
/// hêtre (09, classe 2) n'a qu'une **grosse** source (200 tiges/ha, colonnes 1 et 2, dalle de gauche) et une **petite**
/// (2 tiges/ha, colonne 7, dalle de droite). Seuil de la règle |Q| relevé à 5 % : les graines de la petite source, reçues
/// dans la fenêtre de la dalle de droite, tombent sous 5 % du maximum de la grille mais pas sous 5 % du maximum de la fenêtre.
fn zone_ser_inegale(years: u32, dossier: &Path) -> simulate::entrees::Entrees {
    let mut entrees = zone_ser(years, 1, dossier);
    entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration {
        demi_largeur_noyau: 3,
        seuil_zero: 0.05,
    });
    let mut lignes: Vec<(i64, &str, i64, f64)> = Vec::new();
    let foret = &entrees.ser.as_ref().unwrap().foret;
    for cellule in foret.cellule_de_rang.iter() {
        let c = i64::from(*cellule);
        lignes.push((c, "03", 1, 40.0));
        match c % 8 {
            1 | 2 => lignes.push((c, "09", 2, 200.0)),
            7 => lignes.push((c, "09", 2, 2.0)),
            _ => {}
        }
    }
    ecrire_cohortes(&dossier.join("cohorts_init.parquet"), &lignes);
    entrees
}

fn etat_apres_zone(inegale: bool, annees: i32, cote: Option<usize>, bande: usize) -> (Vec<f32>, Vec<f64>, Vec<Vec<f64>>, Bilan) {
    let dossier = dossier_neuf(&format!("ser-pas-dalles-{}-{bande}-{inegale}", cote.unwrap_or(0)));
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = if inegale { zone_ser_inegale(annees as u32, &dossier) } else { zone_ser(annees as u32, 1, &dossier) };
    let donnees = entrees.ser.clone().unwrap();
    let moteur = ser::Moteur::preparer(&entrees, &donnees).unwrap();
    let codes: Vec<String> = moteur.modeles.essences.iter().map(|m| m.espece.clone()).collect();
    let mut tiges = vec![simulate::entrees::ABSENTE; moteur.valeurs_etat()];
    simulate::entrees::lire_cohortes(
        &donnees.chemin_cohortes,
        &entrees.grille,
        &donnees.foret,
        &codes,
        moteur.classes.nombre(),
        &mut tiges,
    )
    .unwrap();
    let (mut etat, _, _) = ser::initialiser_t0(&moteur, tiges, T0).unwrap();
    let mut bilan = Bilan::default();
    for annee in T0 + 1..=T0 + annees {
        let resultat = match cote {
            None => ser::pas_annuel(&moteur, &mut etat, annee).unwrap(),
            // Sans garde : la mutation (bande à K − 1) doit pouvoir être provoquée ; la garde a son propre test.
            Some(c) => ser::pas_annuel_par_dalles_sans_garde(&moteur, &donnees, &mut etat, annee, c, bande).unwrap(),
        };
        bilan.comptes.ajouter(&resultat.comptes);
        for sg in &resultat.signalements {
            bilan.signalements.push((sg.annee, sg.entite.clone(), sg.sorte.clone(), sg.message.clone()));
        }
        bilan.recrues += resultat.totaux.recrues;
        bilan.morts += resultat.totaux.morts;
    }
    bilan.signalements.sort();
    let _ = std::fs::remove_dir_all(&dossier);
    (etat.tiges, etat.h_dom, etat.semis.densites, bilan)
}

/// Ce que les pas rendent, cumulé sur les années : comptes, signalements (triés), totaux en espérance.
#[derive(Default)]
struct Bilan {
    comptes: simulate::controles::Comptes,
    signalements: Vec<(i32, String, String, String)>,
    recrues: f64,
    morts: f64,
}

/// Les comptes entiers et les signalements identiques à un seul tenant ; les totaux à 1e-9 près (relatif). Seul
/// `valeurs_mises_a_zero` est exclu : il compte le bruit de FFT, non invariant au découpage (spec, décision déléguée du
/// 09/12/2026).
fn comparer_bilans(reference: &Bilan, autre: &Bilan, quoi: &str) {
    let mut a = reference.comptes;
    let mut b = autre.comptes;
    a.valeurs_mises_a_zero = 0;
    b.valeurs_mises_a_zero = 0;
    assert_eq!(a, b, "{quoi} : comptes");
    assert_eq!(reference.signalements, autre.signalements, "{quoi} : signalements");
    assert!(
        (reference.recrues - autre.recrues).abs() <= 1e-9 * reference.recrues.abs().max(1.0),
        "{quoi} : recrues {} contre {}",
        reference.recrues,
        autre.recrues
    );
    assert!(
        (reference.morts - autre.morts).abs() <= 1e-9 * reference.morts.abs().max(1.0),
        "{quoi} : morts {} contre {}",
        reference.morts,
        autre.morts
    );
}

/// Étape 7b : la simulation complète (adultes, h_dom, semis) calculée dalle par dalle, un moteur par fenêtre de dalle, redonne
/// le calcul d'un seul tenant aux tolérances de docs/spec.md (tiges f32 : 1e-6 relatif ; h_dom : 1e-9 ; semis : 1e-9 du
/// maximum), pour deux tailles de dalle (3 et 5 sur une grille de 8 × 6, K = 3, 4 ans).
#[test]
fn le_pas_annuel_par_dalles_redonne_la_simulation_d_un_seul_tenant() {
    let reference = etat_apres(4, None, 3);
    let maximum_semis = reference.2.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    assert!(maximum_semis > 0.0, "épreuve sans semis");
    assert!(reference.3.recrues > 0.0, "épreuve sans recrue : les totaux ne prouvent rien");
    assert!(!reference.3.signalements.is_empty(), "épreuve sans signalement : la comparaison des signalements ne prouve rien");
    for cote in [3, 5] {
        let par_dalles = etat_apres(4, Some(cote), 3);
        assert_eq!(reference.0.len(), par_dalles.0.len(), "tiges : longueurs");
        assert_eq!(reference.1.len(), par_dalles.1.len(), "h_dom : longueurs");
        assert_eq!(reference.2.len(), par_dalles.2.len(), "semis : nombre d'essences");
        comparer_bilans(&reference.3, &par_dalles.3, &format!("dalle {cote}"));
        for (x, y) in reference.0.iter().zip(par_dalles.0.iter()) {
            assert!((x - y).abs() <= 1e-6 * x.abs().max(1.0), "dalle {cote} : tiges {x} contre {y}");
        }
        for (x, y) in reference.1.iter().zip(par_dalles.1.iter()) {
            assert!((x - y).abs() <= 1e-9 * x.abs().max(1.0), "dalle {cote} : h_dom {x} contre {y}");
        }
        for (a, b) in reference.2.iter().zip(par_dalles.2.iter()) {
            assert_eq!(a.len(), b.len(), "semis : longueurs");
            for (x, y) in a.iter().zip(b.iter()) {
                assert!((x - y).abs() <= 1e-9 * maximum_semis, "dalle {cote} : semis {x} contre {y}");
            }
        }
    }
}

/// Mutation : une bande d'échange plus étroite que K (2 au lieu de 3) coupe des graines de la bande et le test d'invariance
/// doit le voir.
#[test]
fn une_bande_a_k_moins_un_fait_echouer_l_invariance_de_la_simulation_par_dalles() {
    let reference = etat_apres(4, None, 3);
    let maximum_semis = reference.2.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    let mutee = etat_apres(4, Some(3), 2);
    assert_eq!(reference.2.len(), mutee.2.len(), "semis : nombre d'essences");
    let mut ecart = 0.0_f64;
    for (a, b) in reference.2.iter().zip(mutee.2.iter()) {
        assert_eq!(a.len(), b.len(), "semis : longueurs");
        for (x, y) in a.iter().zip(b.iter()) {
            ecart = ecart.max((x - y).abs());
        }
    }
    assert!(ecart > 1e-9 * maximum_semis, "la bande à K − 1 devrait changer les semis (écart {ecart:e})");
}

/// La bande d'échange plus étroite que K est refusée avec une erreur claire (code 2), non calculée.
#[test]
fn le_pas_annuel_par_dalles_refuse_une_bande_plus_etroite_que_k() {
    let dossier = dossier_neuf("ser-pas-dalles-garde");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(1, 1, &dossier);
    let donnees = entrees.ser.clone().unwrap();
    let moteur = ser::Moteur::preparer(&entrees, &donnees).unwrap();
    let codes: Vec<String> = moteur.modeles.essences.iter().map(|m| m.espece.clone()).collect();
    let mut tiges = vec![simulate::entrees::ABSENTE; moteur.valeurs_etat()];
    simulate::entrees::lire_cohortes(&donnees.chemin_cohortes, &entrees.grille, &donnees.foret, &codes, moteur.classes.nombre(), &mut tiges)
        .unwrap();
    let (mut etat, _, _) = ser::initialiser_t0(&moteur, tiges, T0).unwrap();
    let erreur = ser::pas_annuel_par_dalles(&moteur, &donnees, &mut etat, T0 + 1, 3, 2).unwrap_err();
    assert!(erreur.to_string().contains("bande"), "{erreur}");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Le maximum de |Q| de la GRILLE (non celui de la fenêtre) régit la règle de mise à zéro dans chaque dalle : grosse source
/// dans une dalle, petite dans une autre, graines de la petite entre seuil × max(fenêtre) et seuil × max(grille). Ce test
/// échoue si `maximum_impose` est supprimé ou divisé par 2 dans `pas_annuel_par_dalles_sans_garde` (mutations essayées).
#[test]
fn le_pas_par_dalles_tient_le_maximum_q_de_la_grille_entre_dalles_inegales() {
    let reference = etat_apres_zone(true, 3, None, 3);
    assert!(reference.3.comptes.valeurs_mises_a_zero > 0, "épreuve sans mise à zéro : la règle |Q| ne joue pas");
    let maximum_semis = reference.2.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    assert!(maximum_semis > 0.0, "épreuve sans semis");
    let par_dalles = etat_apres_zone(true, 3, Some(3), 3);
    assert_eq!(reference.2.len(), par_dalles.2.len(), "semis : nombre d'essences");
    for (a, b) in reference.2.iter().zip(par_dalles.2.iter()) {
        assert_eq!(a.len(), b.len(), "semis : longueurs");
        for (x, y) in a.iter().zip(b.iter()) {
            assert!((x - y).abs() <= 1e-9 * maximum_semis, "dalle 3, sources inégales : semis {x} contre {y}");
        }
    }
    assert_eq!(reference.0.len(), par_dalles.0.len(), "tiges : longueurs");
    for (x, y) in reference.0.iter().zip(par_dalles.0.iter()) {
        assert!((x - y).abs() <= 1e-6 * x.abs().max(1.0), "dalle 3, sources inégales : tiges {x} contre {y}");
    }
}

/// Blocage de la reprise 10 : le chemin par défaut ne remet JAMAIS le pic de mémoire (`VmHWM`) à zéro. `memory_peak_rss_bytes`
/// de run.json doit couvrir la mémoire touchée avant la boucle des années (contrat run.schema.json, critère M5a).
#[cfg(target_os = "linux")]
#[test]
fn le_pic_de_run_json_du_chemin_par_defaut_couvre_la_memoire_touchee_avant_la_boucle() {
    pic_de_run_json_couvre_la_memoire_touchee(None);
}

/// Idem avec `tiling_cells` : le chemin par dalles ne remet pas non plus le pic à zéro.
#[cfg(target_os = "linux")]
#[test]
fn le_pic_de_run_json_par_dalles_couvre_la_memoire_touchee_avant_la_boucle() {
    pic_de_run_json_couvre_la_memoire_touchee(Some(3));
}

#[cfg(target_os = "linux")]
fn pic_de_run_json_couvre_la_memoire_touchee(cote: Option<usize>) {
    assert!(std::env::var_os("SIMULATE_MESURE_PIC_ANNEES").is_none());
    let dossier = dossier_neuf(&format!("ser-pic-run-json-{}", cote.unwrap_or(0)));
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(2, 1, &dossier);
    entrees.tuiles_cote = cote;
    // 200 Mo touchés puis rendus avant tout calcul : le pic du processus les a vus.
    let touche = vec![1_u8; 200 << 20];
    assert_eq!(std::hint::black_box(&touche).iter().step_by(4096).map(|v| u64::from(*v)).sum::<u64>(), 51_200);
    drop(touche);
    let sim = dossier.join("sim");
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
    let pic = run["memory_peak_rss_bytes"].as_u64().unwrap();
    assert!(pic >= 190 << 20, "pic de run.json {pic} octets : il ne couvre plus la mémoire touchée avant la boucle");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Nombre de dossiers d'année présents sous `racine`.
fn annees_presentes(racine: &Path) -> Vec<String> {
    let mut noms: Vec<String> = std::fs::read_dir(racine)
        .map(|d| d.map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    noms.sort();
    noms
}

/// Deux années d'état au plus sur disque : après chaque pas, seule l'année qui vient d'être écrite reste (t − 1 est supprimée).
/// Échoue si `catalogue::supprimer_annee_precedente` est neutralisée.
#[test]
fn l_etat_par_dalles_ne_garde_jamais_plus_de_deux_annees_sur_disque() {
    let dossier = dossier_neuf("ser-etat-deux-annees");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(4, 1, &dossier);
    let donnees = entrees.ser.clone().unwrap();
    let moteur = ser::Moteur::preparer(&entrees, &donnees).unwrap();
    let codes: Vec<String> = moteur.modeles.essences.iter().map(|m| m.espece.clone()).collect();
    let mut tiges = vec![simulate::entrees::ABSENTE; moteur.valeurs_etat()];
    simulate::entrees::lire_cohortes(&donnees.chemin_cohortes, &entrees.grille, &donnees.foret, &codes, moteur.classes.nombre(), &mut tiges)
        .unwrap();
    let (etat, _, _) = ser::initialiser_t0(&moteur, tiges, T0).unwrap();
    let racine = dossier.join("etat_dalles");
    ser::ecrire_etat_initial_par_dalles(&moteur, &donnees, &racine, None, &etat, 3).unwrap();
    assert_eq!(annees_presentes(&racine), vec![T0.to_string()]);
    for annee in T0 + 1..=T0 + 4 {
        ser::pas_annuel_par_dalles_disque(&moteur, &donnees, &racine, annee, 3, 3, None).unwrap();
        let presentes = annees_presentes(&racine);
        assert!(presentes.len() <= 2, "année {annee} : {presentes:?} sous etat_dalles");
        assert_eq!(presentes, vec![annee.to_string()], "t − 1 doit être supprimée quand t est complète");
    }
    let _ = std::fs::remove_dir_all(&dossier);
}

/// `sim/etat_dalles` n'existe plus après une exécution par dalles qui aboutit ; le garde `EffaceAuDrop` reste disponible.
#[test]
fn l_etat_par_dalles_est_efface_quand_le_calcul_aboutit() {
    let dossier = dossier_neuf("ser-etat-efface");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(2, 1, &dossier);
    entrees.tuiles_cote = Some(3);
    let sim = dossier.join("sim");
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    assert!(!sim.join("etat_dalles").exists(), "sim/etat_dalles doit être effacé quand le calcul aboutit");
    let a_effacer = dossier.join("a_effacer");
    std::fs::create_dir_all(a_effacer.join("2022")).unwrap();
    {
        let _garde = ser::EffaceAuDrop(a_effacer.clone());
    }
    assert!(!a_effacer.exists());
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Les sorties d'un calcul par dalles, rangées pour la comparaison : lignes triées de chaque année, `run.json` sans les
/// mesures de calcul, lignes de `flags.parquet`.
fn sorties_pour_comparaison(sim: &Path, annees: i32) -> (Vec<String>, serde_json::Value, Vec<String>) {
    let mut par_annee = Vec::new();
    for annee in T0..=T0 + annees {
        let coh = lire_partition(&sim.join("cohorts").join(format!("year={annee}")));
        let cel = lire_partition(&sim.join("cells").join(format!("year={annee}")));
        par_annee.push(format!("{:?}", lignes_triees(&coh, &cel)));
    }
    let mut run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
    retirer_les_champs_de_calcul(&mut run);
    let flags = lire_parquet(&sim.join("flags.parquet"));
    let mut lignes: Vec<String> = (0..entiers(&flags, "year").len())
        .map(|r| format!("{}|{}|{}|{:?}", entiers(&flags, "year")[r], chaines(&flags, "entity")[r], chaines(&flags, "kind")[r], nombres(&flags, "value")[r]))
        .collect();
    lignes.sort();
    (par_annee, run, lignes)
}

/// Décision de Pascal du 11/12/2026 : sur erreur, `sim/etat_dalles` est conservé ; relancer le même calcul reprend après la
/// dernière année complète et donne les mêmes sorties qu'un calcul sans interruption. Coupure simulée avant l'année T0 + 3 sur
/// 5 ans ; une autre clé (autre nombre d'années) ne reprend rien et repart de t0.
#[test]
fn l_etat_par_dalles_est_garde_sur_erreur_et_le_calcul_reprend_a_la_derniere_annee_complete() {
    let continu = dossier_neuf("ser-reprise-continu");
    let coupe = dossier_neuf("ser-reprise-coupe");
    for d in [&continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    let mut a = zone_ser(5, 1, &continu);
    a.tuiles_cote = Some(3);
    simulate::sorties::simuler_et_ecrire(&a, &lancement(1), &continu.join("sim")).unwrap();

    let mut b = zone_ser(5, 1, &coupe);
    b.tuiles_cote = Some(3);
    let sim = coupe.join("sim");
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    let essai = simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim);
    ser::interrompre_avant_l_annee(&sim, None);
    assert!(essai.is_err(), "la coupure simulée doit faire échouer le calcul");
    assert!(sim.join("etat_dalles").exists(), "l'état par dalles doit être conservé sur erreur");
    assert!(sim.join("etat_dalles").join(format!("resultat-{}.json", T0 + 2)).exists(), "résultat de la dernière année complète");
    assert!(!sim.join("etat_dalles").join(format!("resultat-{}.json", T0 + 3)).exists());

    // La reprise ne relit plus t0 : sans le fichier des cohortes de départ, elle aboutit quand même.
    let cohortes = b.ser.as_ref().unwrap().chemin_cohortes.clone();
    let mis_de_cote = cohortes.with_extension("parquet.absent");
    std::fs::rename(&cohortes, &mis_de_cote).unwrap();
    // Une sortie à moitié écrite de l'année à refaire (restes de la coupure) ne doit pas survivre à la reprise.
    let reste = sim.join("cohorts").join(format!("year={}", T0 + 3)).join("reste-de-la-coupure.parquet");
    std::fs::create_dir_all(reste.parent().unwrap()).unwrap();
    std::fs::write(&reste, b"pas du parquet").unwrap();
    simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).unwrap();
    assert!(!reste.exists(), "les restes de l'année coupée doivent être retirés à la reprise");
    std::fs::rename(&mis_de_cote, &cohortes).unwrap();
    assert!(!sim.join("etat_dalles").exists(), "l'état est effacé quand la reprise aboutit");
    let (annees_a, run_a, flags_a) = sorties_pour_comparaison(&continu.join("sim"), 5);
    let (annees_b, run_b, flags_b) = sorties_pour_comparaison(&sim, 5);
    assert!(!flags_a.is_empty(), "épreuve sans signalement");
    assert_eq!(run_a, run_b, "run.json après reprise");
    assert_eq!(flags_a, flags_b, "flags.parquet après reprise");
    assert_eq!(annees_a, annees_b, "cohortes et cellules après reprise");

    // Autre clé (autre empreinte de config.yml) : l'état conservé n'est pas repris, le calcul repart de t0. Coupure avant
    // T0 + 3, puis relance coupée avant T0 + 2 : avec la même clé elle reprendrait à T0 + 3 et aboutirait ; avec une autre clé
    // elle repart de t0 et s'arrête à T0 + 2.
    let _ = std::fs::remove_dir_all(&sim);
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).is_err());
    assert!(sim.join("etat_dalles").exists());
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 2));
    let mut autre = lancement(1);
    autre.config_sha256 = "autre-configuration".to_string();
    let repart_de_t0 = simulate::sorties::simuler_et_ecrire(&b, &autre, &sim);
    assert!(repart_de_t0.is_err(), "autre clé : le calcul doit repartir de t0 et s'arrêter avant T0 + 2");
    ser::interrompre_avant_l_annee(&sim, None);
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

/// Coupure entre le rangement du résultat de l'année t et l'effacement de l'état de t − 1 : le résultat de t est déjà rangé,
/// l'état de t − 1 est encore là, la reprise part de t (pas de t0) et donne les sorties d'un calcul continu.
#[test]
fn une_coupure_entre_le_rangement_du_resultat_et_l_effacement_ne_fait_pas_repartir_de_t0() {
    let continu = dossier_neuf("ser-rangement-continu");
    let coupe = dossier_neuf("ser-rangement-coupe");
    for d in [&continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    let mut a = zone_ser(4, 1, &continu);
    a.tuiles_cote = Some(3);
    simulate::sorties::simuler_et_ecrire(&a, &lancement(1), &continu.join("sim")).unwrap();
    let mut b = zone_ser(4, 1, &coupe);
    b.tuiles_cote = Some(3);
    let sim = coupe.join("sim");
    ser::interrompre_apres_le_rangement(&sim, Some(T0 + 2));
    assert!(simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).is_err());
    ser::interrompre_apres_le_rangement(&sim, None);
    let etat = sim.join("etat_dalles");
    assert!(etat.join(format!("resultat-{}.json", T0 + 2)).exists(), "résultat de T0 + 2 rangé");
    assert!(etat.join((T0 + 1).to_string()).exists(), "l'état de T0 + 1 n'est pas encore effacé");
    // La reprise ne repart pas de t0 : avec une coupure avant T0 + 2 elle aboutirait, car elle commence à T0 + 3.
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 2));
    simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).unwrap();
    ser::interrompre_avant_l_annee(&sim, None);
    let (annees_a, run_a, flags_a) = sorties_pour_comparaison(&continu.join("sim"), 4);
    let (annees_b, run_b, flags_b) = sorties_pour_comparaison(&sim, 4);
    assert_eq!(run_a, run_b);
    assert_eq!(flags_a, flags_b);
    assert_eq!(annees_a, annees_b);
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

/// La clé de reprise couvre l'empreinte des fichiers d'entrée : une entrée modifiée sous le même config.yml ne se reprend pas ;
/// l'empreinte change avec le contenu d'un fichier d'entrée, pas avec les sorties (`sim/`).
#[test]
fn la_cle_de_reprise_couvre_l_empreinte_des_fichiers_d_entree() {
    let zone = dossier_neuf("ser-empreinte");
    std::fs::create_dir_all(zone.join("params")).unwrap();
    std::fs::create_dir_all(zone.join("sim")).unwrap();
    std::fs::write(zone.join("grid.tif"), b"grille").unwrap();
    std::fs::write(zone.join("cohorts_init.parquet"), b"cohortes").unwrap();
    std::fs::write(zone.join("params").join("a.parquet"), b"parametres").unwrap();
    let h0 = simulate::entrees::empreinte_des_fichiers(&zone).unwrap();
    assert_eq!(h0.len(), 64);
    std::fs::write(zone.join("sim").join("run.json"), b"sortie").unwrap();
    assert_eq!(h0, simulate::entrees::empreinte_des_fichiers(&zone).unwrap(), "les sorties n'entrent pas dans l'empreinte");
    std::fs::write(zone.join("cohorts_init.parquet"), b"cohortes modifiees").unwrap();
    let h1 = simulate::entrees::empreinte_des_fichiers(&zone).unwrap();
    assert_ne!(h0, h1, "un fichier modifié change l'empreinte");
    std::fs::write(zone.join("params").join("a.parquet"), b"autres").unwrap();
    assert_ne!(h1, simulate::entrees::empreinte_des_fichiers(&zone).unwrap(), "params/ compte aussi");
    let _ = std::fs::remove_dir_all(&zone);

    // Reprise : coupure avant T0 + 3 ; une autre empreinte des entrées repart de t0 (coupure avant T0 + 2 : elle échoue),
    // la même empreinte reprend à T0 + 3 (elle aboutit).
    let dossier = dossier_neuf("ser-empreinte-reprise");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut b = zone_ser(4, 1, &dossier);
    b.tuiles_cote = Some(3);
    b.empreinte_des_fichiers = "entrees-v1".to_string();
    let sim = dossier.join("sim");
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 2));
    b.empreinte_des_fichiers = "entrees-v2".to_string();
    assert!(simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).is_err(), "autres entrées : repart de t0");
    ser::interrompre_avant_l_annee(&sim, None);
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Lecture de t0 par dalles : les cohortes de chaque fenêtre, lues par `lire_cohortes_filtrees`, sont exactement la tranche
/// correspondante de la lecture d'un seul tenant (même ordre de rangs, mêmes valeurs).
#[test]
fn la_lecture_filtree_des_cohortes_redonne_la_tranche_de_la_lecture_entiere() {
    let dossier = dossier_neuf("ser-lecture-filtree");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(1, 1, &dossier);
    let donnees = entrees.ser.as_ref().unwrap();
    let codes: Vec<String> = donnees.essences.clone();
    let k = 6;
    let nf = donnees.foret.nombre();
    let s = codes.len();
    let mut tout = vec![simulate::entrees::ABSENTE; nf * s * k];
    simulate::entrees::lire_cohortes(&donnees.chemin_cohortes, &entrees.grille, &donnees.foret, &codes, k, &mut tout).unwrap();
    // Fenêtre : les rangs forestiers pairs, rangés dans l'ordre.
    let mut rangs = std::collections::HashMap::new();
    let mut voulus = Vec::new();
    for rang in (0..nf).step_by(2) {
        rangs.insert(donnees.foret.cellule_de_rang[rang] as usize, voulus.len());
        voulus.push(rang);
    }
    let mut part = vec![simulate::entrees::ABSENTE; voulus.len() * s * k];
    simulate::entrees::lire_cohortes_filtrees(&donnees.chemin_cohortes, &entrees.grille, &donnees.foret, &codes, k, &mut part, Some(&rangs)).unwrap();
    for (i, rang) in voulus.iter().enumerate() {
        assert_eq!(&part[i * s * k..(i + 1) * s * k], &tout[rang * s * k..(rang + 1) * s * k], "cellule de rang {rang}");
    }
    assert!(part.iter().any(|v| *v > 0.0), "épreuve sans cohorte");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// `simulate.tiling.memory_ceiling_gb` : sous l'estimation prudente des années par dalles, rien n'est lancé (code mémoire,
/// aucun état écrit) ; au-dessus, le calcul aboutit. Le plafond négatif ou nul est refusé à la lecture de la config.
#[test]
fn le_plafond_de_memoire_du_calcul_par_dalles_refuse_ou_laisse_passer() {
    let dossier = dossier_neuf("ser-plafond");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(2, 1, &dossier);
    entrees.tuiles_cote = Some(3);
    entrees.plafond_memoire_octets = Some(1_000);
    let sim = dossier.join("sim");
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap_err();
    assert!(erreur.message.contains("memory_ceiling_gb"), "{}", erreur.message);
    assert!(!sim.join("etat_dalles").exists(), "aucun état écrit quand le plafond refuse");
    let _ = std::fs::remove_dir_all(&sim);
    entrees.plafond_memoire_octets = Some(10_000_000_000);
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Le disque : `df` rend une place libre non nulle sur le dossier d'essai ; un besoin supérieur à la place libre est refusé
/// (code mémoire, message qui dit le dossier), un besoin inférieur passe.
#[test]
fn verifier_disque_refuse_un_besoin_superieur_a_la_place_libre() {
    let dossier = dossier_neuf("ser-disque");
    std::fs::create_dir_all(&dossier).unwrap();
    let libre = simulate::catalogue::disque_libre_octets(&dossier).unwrap();
    assert!(libre > 0);
    simulate::catalogue::verifier_disque_pour(libre, libre, &dossier).unwrap();
    let erreur = simulate::catalogue::verifier_disque_pour(libre, libre + 1, &dossier).unwrap_err();
    assert!(erreur.message.contains(&dossier.display().to_string()), "{}", erreur.message);
    assert!(simulate::catalogue::disque_libre_octets(&dossier.join("n_existe_pas")).is_err(), "dossier absent : refus, pas de valeur devinée");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// En mode `ifn_direct`, `tiling_cells` est ignoré et on le dit ; en mode `cohorts` il est gardé sans message.
#[test]
fn tiling_cells_est_ignore_avec_un_message_en_ifn_direct() {
    use simulate::config::{ModeRecrutement, ReglagesRegeneration};
    let (cote, message) = simulate::entrees::tuiles_retenues(Some(64), &ModeRecrutement::IfnDirect);
    assert_eq!(cote, None);
    let message = message.expect("un message est attendu");
    assert!(message.contains("tiling_cells = 64") && message.contains("ifn_direct"), "{message}");
    let cohortes = ModeRecrutement::Cohortes(ReglagesRegeneration { demi_largeur_noyau: 3, seuil_zero: 0.05 });
    assert_eq!(simulate::entrees::tuiles_retenues(Some(64), &cohortes), (Some(64), None));
    assert_eq!(simulate::entrees::tuiles_retenues(None, &ModeRecrutement::IfnDirect), (None, None));
}

/// Ce que rend un massif en mode `cohorts` après `annees` pas : arbres, H_dom, semis, comptes, signalements.
struct EtatMassif {
    etat: simulate::etat::EtatArbres,
    h_dom: Vec<f64>,
    semis: simulate::pas::EtatSemis,
    comptes: simulate::controles::Comptes,
    signalements: Vec<simulate::controles::Signalement>,
}

/// La zone d'essai massif (8 × 6, arbres de `zone_d_essai`) en mode `cohorts` (K = 3), `annees` pas annuels : d'un seul tenant
/// (`cote` = `None`) ou dalle par dalle avec `bande` cellules d'échange (`garde` : refuser ou non une bande trop étroite).
fn massif_apres(annees: i32, cote: Option<usize>, bande: usize, garde: bool) -> EtatMassif {
    use simulate::pas;
    let mut entrees = zone_d_essai(annees as u32);
    // Seuil de la règle |Q| relevé à 20 % : le maximum de toute la grille doit être imposé aux fenêtres pour que le résultat ne change pas.
    let reglages = ReglagesRegeneration { demi_largeur_noyau: 3, seuil_zero: 0.2 };
    entrees.recrutement = ModeRecrutement::Cohortes(reglages.clone());
    entrees.regeneration = lignes_regeneration();
    // Sources inégales : une grosse source à gauche (colonnes 0 à 2), un seul arbre à droite (colonne 7, dalle de droite) : sans le
    // maximum de la grille imposé, la règle |Q| garderait dans la dalle de droite des graines que la grille entière met à zéro.
    {
        let e = &entrees.arbres;
        let mut gardes = Vec::new();
        let mut un_a_droite = false;
        for rang in 0..e.len() {
            let colonne = e.cellule[rang] % 8;
            let garde = colonne < 3 || (colonne == 7 && !std::mem::replace(&mut un_a_droite, true));
            if garde {
                gardes.push(simulate::etat::ArbreNouveau {
                    tree_id: e.tree_id[rang].clone(),
                    espece: e.espece[rang].clone(),
                    cellule: e.cellule[rang],
                    x: e.x[rang],
                    y: e.y[rang],
                    d130: e.d130[rang],
                    h: e.h[rang],
                });
            }
        }
        assert!(un_a_droite, "la zone d'essai n'a pas d'arbre en colonne 7");
        entrees.arbres = simulate::etat::EtatArbres::depuis_initiaux(gardes).unwrap();
    }
    let cellules = simulate::sorties::cellules_depuis(&entrees.grille, &entrees.couches).unwrap();
    let modeles = simulate::sorties::preparer_modeles(&entrees).unwrap();
    let regeneration =
        pas::Regeneration::preparer(&modeles, &entrees.regeneration, &entrees.referentiel, &reglages, &cellules.geometrie).unwrap();
    let graine = entrees.reglages.seed;
    let t0 = pas::initialiser_t0(&entrees.arbres, &cellules, &modeles, T0).unwrap();
    let (mut semis, _) = pas::etat_semis_initial(&t0, &cellules, &modeles, &regeneration, T0).unwrap();
    let mut comptes = t0.comptes;
    let mut signalements = t0.signalements.clone();
    let mut etat = t0.etat;
    let mut hdom = t0.cellules;
    for rang in 1..=annees {
        let annee = T0 + rang;
        etat.retirer_morts();
        match cote {
            None => {
                let (r, s) = pas::pas_annuel_cohortes(&etat, &cellules, &hdom, &modeles, graine, annee, &regeneration, &semis).unwrap();
                comptes.ajouter(&r.comptes);
                signalements.extend(r.signalements);
                etat = r.etat;
                hdom = r.cellules;
                semis = s;
            }
            Some(cote) => {
                let f = if garde {
                    simulate::massif_dalles::pas_annuel_cohortes_par_dalles
                } else {
                    simulate::massif_dalles::pas_annuel_cohortes_par_dalles_sans_garde
                };
                let r = f(&etat, &cellules, &hdom, &modeles, graine, annee, &regeneration, &semis, cote, bande).unwrap();
                comptes.ajouter(&r.comptes);
                signalements.extend(r.signalements);
                etat = r.etat;
                hdom = pas::EtatCellules { h_dom: r.h_dom };
                semis = r.semis;
            }
        }
    }
    EtatMassif { etat, h_dom: hdom.h_dom, semis, comptes, signalements }
}

/// Écart entre deux états de massif : `None` s'ils sont identiques (entiers et noms exacts, réels à 1e-9 près relatifs, semis
/// à 1e-9 du maximum), sinon le premier écart. `valeurs_mises_a_zero` (somme des fenêtres) n'est pas comparée.
fn ecart_massif(a: &EtatMassif, b: &EtatMassif) -> Option<String> {
    let trier = |e: &simulate::etat::EtatArbres| {
        let mut ordre: Vec<usize> = (0..e.len()).filter(|r| e.vivant[*r]).collect();
        ordre.sort_by(|x, y| e.tree_id[*x].cmp(&e.tree_id[*y]));
        ordre
    };
    let (oa, ob) = (trier(&a.etat), trier(&b.etat));
    if oa.len() != ob.len() {
        return Some(format!("{} arbres vivants contre {}", oa.len(), ob.len()));
    }
    for (x, y) in oa.iter().zip(ob.iter()) {
        let (e, f) = (&a.etat, &b.etat);
        if (&e.tree_id[*x], &e.espece[*x], e.cellule[*x], e.numero[*x]) != (&f.tree_id[*y], &f.espece[*y], f.cellule[*y], f.numero[*y]) {
            return Some(format!("arbre {} : identité, essence ou cellule différente", e.tree_id[*x]));
        }
        for (nom, u, v) in [("x", e.x[*x], f.x[*y]), ("y", e.y[*x], f.y[*y]), ("d130", e.d130[*x], f.d130[*y]), ("h", e.h[*x], f.h[*y])] {
            if (u - v).abs() > 1e-9 * u.abs().max(1.0) {
                return Some(format!("arbre {} : {nom} {u} contre {v}", e.tree_id[*x]));
            }
        }
    }
    for (c, (u, v)) in a.h_dom.iter().zip(b.h_dom.iter()).enumerate() {
        if (u - v).abs() > 1e-9 * u.abs().max(1.0) {
            return Some(format!("H_dom de la cellule {c} : {u} contre {v}"));
        }
    }
    let maximum = a.semis.densites.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (da, db) in a.semis.densites.iter().zip(b.semis.densites.iter()) {
        for (c, (u, v)) in da.iter().zip(db.iter()).enumerate() {
            if (u - v).abs() > 1e-9 * maximum {
                return Some(format!("semis, valeur {c} : {u} contre {v}"));
            }
        }
    }
    let (mut ca, mut cb) = (a.comptes, b.comptes);
    ca.valeurs_mises_a_zero = 0;
    cb.valeurs_mises_a_zero = 0;
    if ca != cb {
        return Some(format!("comptes : {ca:?} contre {cb:?}"));
    }
    let lignes = |s: &Vec<simulate::controles::Signalement>| {
        let mut v: Vec<String> = s.iter().map(|x| format!("{}|{}|{}|{}|{:?}", x.annee, x.entite, x.sorte, x.message, x.valeur)).collect();
        v.sort();
        v
    };
    if lignes(&a.signalements) != lignes(&b.signalements) {
        return Some("signalements différents".to_string());
    }
    None
}

/// Étape 9 (mission 210) : le niveau massif en mode `cohorts` calculé par dalles (`pas_annuel_cohortes_par_dalles`) redonne le
/// calcul d'un seul tenant : arbres (identités, positions, d130, h), H_dom, semis, comptes et signalements. Dalles de 3 et de 4
/// sur une grille de 8 × 6, bande K = 3, 4 ans.
#[test]
fn le_massif_par_dalles_redonne_le_calcul_d_un_seul_tenant() {
    let seul = massif_apres(4, None, 3, true);
    assert!(seul.etat.vivant.iter().any(|v| *v), "épreuve sans arbre");
    assert!(seul.comptes.recrues > 0, "épreuve sans recrue : les identités ne sont pas éprouvées");
    for cote in [3_usize, 4] {
        let dalles = massif_apres(4, Some(cote), 3, true);
        assert_eq!(ecart_massif(&seul, &dalles), None, "dalles de {cote}");
    }
}

/// Mutation : une bande plus étroite que K (2 au lieu de 3) est refusée ; sans la garde, le résultat n'est plus celui d'un seul
/// tenant (les graines venues d'au-delà de la bande sont perdues).
#[test]
fn une_bande_a_k_moins_un_fait_echouer_l_invariance_du_massif_par_dalles() {
    let seul = massif_apres(4, None, 3, true);
    let etroit = massif_apres(4, Some(3), 2, false);
    assert!(ecart_massif(&seul, &etroit).is_some(), "une bande de K − 1 doit changer le résultat");
}

/// Les lignes d'une partition, chacune en (clé de texte et d'entiers, réels), triées : pour comparer des sorties écrites dans
/// des ordres différents.
fn lignes_generiques(dossier: &Path) -> Vec<(String, Vec<f64>)> {
    use arrow_array::Array;
    let mut lignes: Vec<(String, Vec<f64>)> = Vec::new();
    for lot in lire_partition(dossier) {
        for ligne in 0..lot.num_rows() {
            let mut cle = String::new();
            let mut reels = Vec::new();
            for colonne in lot.columns() {
                if let Some(a) = colonne.as_any().downcast_ref::<StringArray>() {
                    cle.push_str(&format!("{:?}|", if a.is_null(ligne) { None } else { Some(a.value(ligne)) }));
                } else if let Some(a) = colonne.as_any().downcast_ref::<Int64Array>() {
                    cle.push_str(&format!("{:?}|", if a.is_null(ligne) { None } else { Some(a.value(ligne)) }));
                } else if let Some(a) = colonne.as_any().downcast_ref::<Float64Array>() {
                    reels.push(if a.is_null(ligne) { f64::NAN } else { a.value(ligne) });
                } else if let Some(a) = colonne.as_any().downcast_ref::<Float32Array>() {
                    reels.push(if a.is_null(ligne) { f64::NAN } else { f64::from(a.value(ligne)) });
                } else {
                    cle.push_str(&format!("{:?}|", colonne.data_type()));
                }
            }
            lignes.push((cle, reels));
        }
    }
    lignes.sort_by(|a, b| a.0.cmp(&b.0));
    lignes
}

/// Étape 9, de bout en bout : `simuler_et_ecrire` du niveau massif en mode `cohorts` avec `tiling_cells` (pas par dalles) écrit
/// les mêmes arbres, cellules, `run.json` et `flags.parquet` que sans la clé (réels à 1e-9 près relatifs).
#[test]
fn le_massif_par_dalles_ecrit_les_memes_sorties_que_d_un_seul_tenant() {
    let mut resultats = Vec::new();
    for cote in [None, Some(3_usize)] {
        let dossier = dossier_neuf(&format!("massif-dalles-{}", cote.unwrap_or(0)));
        std::fs::create_dir_all(&dossier).unwrap();
        let mut entrees = zone_d_essai(3);
        entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration { demi_largeur_noyau: 3, seuil_zero: 1e-9 });
        entrees.regeneration = lignes_regeneration();
        entrees.tuiles_cote = cote;
        let sim = dossier.join("sim");
        simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
        let mut run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
        retirer_les_champs_de_calcul(&mut run);
        let flags = lire_parquet(&sim.join("flags.parquet"));
        let mut lignes_flags: Vec<String> = (0..entiers(&flags, "year").len())
            .map(|r| format!("{}|{}|{}|{:?}", entiers(&flags, "year")[r], chaines(&flags, "entity")[r], chaines(&flags, "kind")[r], nombres(&flags, "value")[r]))
            .collect();
        lignes_flags.sort();
        let mut par_annee = Vec::new();
        for annee in T0..=T0 + 3 {
            par_annee.push((
                lignes_generiques(&sim.join("trees").join(format!("year={annee}"))),
                lignes_generiques(&sim.join("cells").join(format!("year={annee}"))),
            ));
        }
        resultats.push((run, lignes_flags, par_annee));
        let _ = std::fs::remove_dir_all(&dossier);
    }
    assert_eq!(resultats[0].0, resultats[1].0, "run.json");
    assert_eq!(resultats[0].1, resultats[1].1, "flags.parquet");
    assert!(!resultats[0].2[3].0.is_empty(), "épreuve sans arbre");
    for (annee, (a, b)) in resultats[0].2.iter().zip(resultats[1].2.iter()).enumerate() {
        for (nom, x, y) in [("trees", &a.0, &b.0), ("cells", &a.1, &b.1)] {
            assert_eq!(x.len(), y.len(), "année {annee} : nombre de lignes de {nom}");
            for (l, m) in x.iter().zip(y.iter()) {
                assert_eq!(l.0, m.0, "année {annee} : {nom}");
                for (u, v) in l.1.iter().zip(m.1.iter()) {
                    assert!((u.is_nan() && v.is_nan()) || (u - v).abs() <= 1e-9 * u.abs().max(1.0), "année {annee} : {nom} : {u} contre {v}");
                }
            }
        }
    }
}

/// Une relance sous une autre clé (autre côté de dalle) repart de t0 et retire les `cohorts/` et `cells/` de la tentative
/// précédente : elle redonne un calcul continu de ce côté (6 fichiers de dalles de 3 ne se mêlent pas à 4 de dalles de 4).
#[test]
fn une_relance_sous_une_autre_cle_ne_melange_pas_les_sorties_de_la_tentative_precedente() {
    let continu = dossier_neuf("ser-autre-cle-continu");
    let coupe = dossier_neuf("ser-autre-cle-coupe");
    for d in [&continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    let mut a = zone_ser(5, 1, &continu);
    a.tuiles_cote = Some(4);
    simulate::sorties::simuler_et_ecrire(&a, &lancement(1), &continu.join("sim")).unwrap();
    let sim = coupe.join("sim");
    let mut b = zone_ser(5, 1, &coupe);
    b.tuiles_cote = Some(3);
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, None);
    assert!(sim.join("cohorts").exists(), "la tentative précédente a laissé des sorties");
    b.tuiles_cote = Some(4);
    simulate::sorties::simuler_et_ecrire(&b, &lancement(1), &sim).unwrap();
    let (annees_a, run_a, flags_a) = sorties_pour_comparaison(&continu.join("sim"), 5);
    let (annees_b, run_b, flags_b) = sorties_pour_comparaison(&sim, 5);
    assert_eq!(run_a, run_b, "run.json");
    assert_eq!(flags_a, flags_b, "flags.parquet");
    assert_eq!(annees_a, annees_b, "cohortes et cellules : aucun reste des dalles de 3");
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

/// `sim/catalogue.json` (un index par zone) : absent sans `tiling_cells` ; écrit à la fin du calcul par dalles (dalles finies,
/// années écrites, clé) ; après une coupure, il existe avec des dalles non finies, et la reprise le tient à jour.
#[test]
fn le_catalogue_de_zone_est_ecrit_a_la_fin_et_tenu_a_jour_a_la_reprise() {
    let lire = |sim: &std::path::Path| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(sim.join("catalogue.json")).expect("sim/catalogue.json")).unwrap()
    };
    let dossier = dossier_neuf("ser-catalogue-zone");
    std::fs::create_dir_all(&dossier).unwrap();
    // Sans la clé : pas d'index.
    let seul = zone_ser(3, 1, &dossier);
    simulate::sorties::simuler_et_ecrire(&seul, &lancement(1), &dossier.join("sim-seul")).unwrap();
    assert!(!dossier.join("sim-seul").join("catalogue.json").exists());
    // Coupure avant l'année 3 : l'index existe, dalles non finies, années complètes seulement.
    let sim = dossier.join("sim");
    let mut e = zone_ser(5, 1, &dossier);
    e.tuiles_cote = Some(3);
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&e, &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, None);
    let coupe = lire(&sim);
    assert_eq!(coupe["complete"], false);
    assert!(coupe["tiles"].as_array().unwrap().iter().all(|t| t["done"] == false));
    // Reprise : l'index est tenu à jour, dalles finies, toutes les années écrites, même clé.
    simulate::sorties::simuler_et_ecrire(&e, &lancement(1), &sim).unwrap();
    let fin = lire(&sim);
    assert_eq!(fin["complete"], true);
    assert_eq!(fin["key"], coupe["key"], "la clé de l'index est celle de la reprise");
    assert_eq!(fin["tile_cells"], 3);
    assert_eq!(fin["schema_version"], 1);
    let ecrites = ser::annees_ecrites(T0, 5, 1);
    let annees: Vec<i64> = fin["years_written"].as_array().unwrap().iter().map(|a| a.as_i64().unwrap()).collect();
    assert_eq!(annees, ecrites.iter().map(|a| *a as i64).collect::<Vec<_>>());
    let tuiles = fin["tiles"].as_array().unwrap();
    let (l, h) = (fin["grid_width"].as_u64().unwrap(), fin["grid_height"].as_u64().unwrap());
    assert_eq!(tuiles.len() as u64, l.div_ceil(3) * h.div_ceil(3));
    assert!(tuiles.iter().all(|t| t["done"] == true));
    let aire: u64 = tuiles.iter().map(|t| t["hauteur"].as_u64().unwrap() * t["largeur"].as_u64().unwrap()).sum();
    assert_eq!(aire, l * h, "les emprises recouvrent la grille");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Avec `tiling_cells` (niveau SER), la garde de lancement compare à la mémoire disponible l'estimation PAR DALLES, non celle
/// d'un seul tenant : entre les deux estimations, le calcul d'un seul tenant et le calcul par dalles ne sont pas refusés ensemble.
#[test]
fn la_garde_de_lancement_utilise_l_estimation_par_dalles_avec_tiling_cells() {
    let dossier = dossier_neuf("ser-garde-dalles");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(1, 1, &dossier);
    let moteur = ser::Moteur::preparer(&entrees, entrees.ser.as_ref().unwrap()).unwrap();
    let seul = memoire::estimer_ser(&moteur.besoin()).unwrap();
    let dalles = memoire::estimer_ser_annees_par_dalles(&moteur.besoin(), 3, 3).unwrap();
    assert_ne!(seul, dalles, "l'épreuve ne distingue pas les deux estimations");
    let milieu = (seul + dalles) / 2;
    let mut l = lancement(1);
    l.memoire_disponible = (milieu as f64 / 0.9) as u64;
    let accepte = |e: &simulate::entrees::Entrees, nom: &str| {
        let sim = dossier.join(nom);
        let r = simulate::sorties::simuler_et_ecrire(e, &l, &sim);
        let _ = std::fs::remove_dir_all(&sim);
        r.is_ok()
    };
    entrees.tuiles_cote = None;
    assert_eq!(accepte(&entrees, "seul"), seul <= milieu, "sans la clé : estimation d'un seul tenant");
    entrees.tuiles_cote = Some(3);
    assert_eq!(accepte(&entrees, "dalles"), dalles <= milieu, "avec la clé : estimation par dalles");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Mission 233 : avec `tiling_cells`, le moteur ne calcule ni ne garde les spectres des noyaux de la grille entière (chaque fenêtre
/// refait les siens) ; sans la clé, il les garde comme avant. Test de mutation : si les spectres de la grille sont remis en mode par
/// dalles, la première assertion échoue. Un accès à un spectre absent est signalé (erreur), jamais deviné.
#[test]
fn le_mode_par_dalles_ne_garde_pas_les_spectres_de_la_grille_entiere() {
    let dossier = dossier_neuf("ser-sans-spectres");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(1, 1, &dossier);
    entrees.tuiles_cote = None;
    let seul = ser::Moteur::preparer(&entrees, entrees.ser.as_ref().unwrap()).unwrap();
    let besoin_seul = seul.besoin();
    let candidates = seul.modeles.candidates.len();
    assert!(candidates > 0);
    assert_eq!(seul.regeneration.spectres.len(), candidates, "d'un seul tenant : un spectre par candidate (chemin inchangé)");
    assert!(seul.regeneration.spectre_de_grille(0).is_ok());
    assert_eq!(besoin_seul.spectres_gardes, candidates as u64);
    drop(seul);
    entrees.tuiles_cote = Some(3);
    let dalles = ser::Moteur::preparer(&entrees, entrees.ser.as_ref().unwrap()).unwrap();
    assert!(dalles.regeneration.spectres.is_empty(), "par dalles : aucun spectre de la grille entière");
    assert_eq!(dalles.regeneration.noyaux.len(), candidates, "les noyaux (petits) restent : les fenêtres en ont besoin");
    assert!(dalles.regeneration.decoupage.is_some());
    assert!(dalles.regeneration.spectre_de_grille(0).is_err(), "spectre absent : signalé, pas deviné");
    // Le besoin de mémoire (taille de FFT de la grille) est le même : l'estimation par dalles le borne par la fenêtre.
    let besoin_dalles = dalles.besoin();
    assert_eq!(besoin_dalles.spectres_gardes, 0, "par dalles : aucun spectre de la grille compté comme gardé");
    assert_eq!(besoin_seul.valeurs_fft, besoin_dalles.valeurs_fft);
    assert!(besoin_dalles.valeurs_noyaux > 0, "les noyaux alloués avant la garde sont comptés");
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Les signalements d'une fenêtre sont remis en `cell_id` global selon leur SORTE : un `tree_id` écrit en chiffres (sorte d'arbre)
/// n'est pas touché.
#[test]
fn la_remise_en_cell_id_global_depend_de_la_sorte_du_signalement() {
    use simulate::controles::{Signalement, SORTE_CLASSE_KORF, SORTE_DH_ARBRE_MIS_A_ZERO};
    let faire = |sorte: &str| Signalement { annee: T0, entite: "2".to_string(), sorte: sorte.to_string(), message: String::new(), valeur: None };
    let mut s = vec![faire(SORTE_CLASSE_KORF), faire(SORTE_DH_ARBRE_MIS_A_ZERO)];
    ser::globaliser_les_signalements(&mut s, &[10, 11, 42]);
    assert_eq!(s[0].entite, "42", "cellule : remise en cell_id global");
    assert_eq!(s[1].entite, "2", "arbre dont le tree_id est numérique : inchangé");
}

/// La lecture de la place libre de `df -Pk` ne dépend pas de la position : un nom de système de fichiers ou un point de montage
/// avec des espaces ne la décale pas.
#[test]
fn la_place_libre_de_df_est_lue_par_la_colonne_de_capacite() {
    use simulate::catalogue::place_libre_ko;
    assert_eq!(place_libre_ko("/dev/sda1 1000 400 600 40% /"), Some(600));
    assert_eq!(place_libre_ko("mon disque 1000 400 600 40% /mnt/mon disque"), Some(600));
    assert_eq!(place_libre_ko("tmpfs 1000 400 600 40% /run/50% plein"), Some(600));
    assert_eq!(place_libre_ko("pas de colonne de capacité"), None);
    assert_eq!(place_libre_ko("40% seule"), None);
}

/// Les noms de fichiers par dalle ne se recouvrent jamais, au-delà de 100 fichiers par dalle comme avant ; une partition
/// restée sans fichier reçoit un fichier vide, comme le chemin d'un seul tenant.
#[test]
fn les_fichiers_par_dalle_n_ecrasent_rien_et_une_partition_vide_a_un_fichier_vide() {
    let mut noms = std::collections::HashSet::new();
    for dalle in 0..4 {
        for numero in 0..300 {
            assert!(noms.insert(simulate::sorties::nom_de_partie_dalle(dalle, numero)), "dalle {dalle}, fichier {numero}");
        }
    }
    let dossier = dossier_neuf("ser-partition-vide");
    std::fs::create_dir_all(&dossier).unwrap();
    simulate::sorties::garantir_une_partition_non_vide(&dossier, 2030).unwrap();
    for sous in ["cohorts", "cells"] {
        let fichier = dossier.join(sous).join("year=2030").join("part-00000.parquet");
        assert!(fichier.exists(), "{sous} : fichier vide attendu");
        assert_eq!(lire_parquet(&fichier).num_rows(), 0);
    }
    // Une partition qui a déjà un fichier n'en reçoit pas d'autre.
    std::fs::rename(
        dossier.join("cells/year=2030/part-00000.parquet"),
        dossier.join("cells/year=2030").join(simulate::sorties::nom_de_partie_dalle(7, 0)),
    )
    .unwrap();
    simulate::sorties::garantir_une_partition_non_vide(&dossier, 2030).unwrap();
    assert!(!dossier.join("cells/year=2030/part-00000.parquet").exists());
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Les noms de fichiers réellement écrits par dalle : plusieurs fichiers par dalle (1 cellule par fichier), deux dalles dans la
/// même partition ; les noms sont exactement `part-<dalle>-<n>`. Échoue si le nom redevient `part-<dalle × 100 + n>`.
#[test]
fn les_fichiers_ecrits_par_dalle_portent_le_numero_de_dalle_et_le_numero_de_fichier() {
    let dossier = dossier_neuf("ser-noms-reels");
    std::fs::create_dir_all(&dossier).unwrap();
    let entrees = zone_ser(1, 1, &dossier);
    let donnees = entrees.ser.clone().unwrap();
    let moteur = ser::Moteur::preparer(&entrees, &donnees).unwrap();
    let codes: Vec<String> = moteur.modeles.essences.iter().map(|m| m.espece.clone()).collect();
    let mut tiges = vec![simulate::entrees::ABSENTE; moteur.valeurs_etat()];
    simulate::entrees::lire_cohortes(&donnees.chemin_cohortes, &entrees.grille, &donnees.foret, &codes, moteur.classes.nombre(), &mut tiges)
        .unwrap();
    let (etat, _, _) = ser::initialiser_t0(&moteur, tiges, T0).unwrap();
    let sk = moteur.especes() * moteur.classes.nombre();
    let sim = dossier.join("sim");
    let coeur = vec![true; moteur.foret.nombre()];
    let globales: Vec<usize> = (0..entrees.grille.largeur * entrees.grille.hauteur).collect();
    // Une cellule par fichier de cohortes (limite = sk) : un fichier par cellule forestière,
    // soit `moteur.foret.nombre()` fichiers par dalle (le nombre exact n'est pas figé ici : l'ensemble des noms est comparé).
    for dalle in [0_usize, 1] {
        simulate::sorties::ecrire_annee_ser_partie_limitee(&sim, T0, &moteur, &etat, Some(&coeur), Some(&globales), Some(dalle), sk)
            .unwrap();
    }
    let mut ecrits: Vec<String> = std::fs::read_dir(sim.join("cohorts").join(format!("year={T0}")))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    ecrits.sort();
    let mut attendus: Vec<String> = Vec::new();
    for dalle in [0_usize, 1] {
        for numero in 0..moteur.foret.nombre() {
            attendus.push(simulate::sorties::nom_de_partie_dalle(dalle, numero));
        }
    }
    attendus.sort();
    assert_eq!(ecrits, attendus, "noms de fichiers écrits par dalle");
    assert!(ecrits.len() > 2 * 40);
    let _ = std::fs::remove_dir_all(&dossier);
}

// ------------------------------------------------------------------------------------------
// Mission 223 : l'état des arbres du niveau massif sur disque, dalle par dalle.

fn zone_massif(annees: u32, cote: Option<usize>) -> simulate::entrees::Entrees {
    zone_massif_a_seuil(annees, cote, 1e-9)
}

fn zone_massif_a_seuil(annees: u32, cote: Option<usize>, seuil_zero: f64) -> simulate::entrees::Entrees {
    let mut entrees = zone_d_essai(annees);
    entrees.recrutement = ModeRecrutement::Cohortes(ReglagesRegeneration { demi_largeur_noyau: 3, seuil_zero });
    entrees.regeneration = lignes_regeneration();
    entrees.tuiles_cote = cote;
    entrees
}

/// Tout ce qu'un calcul du massif écrit, de façon comparable : `run.json` (sans champs de calcul), `flags`, arbres et cellules par année.
fn sorties_du_massif(sim: &Path, annees: i32) -> (serde_json::Value, Vec<String>, Vec<(Vec<(String, Vec<f64>)>, Vec<(String, Vec<f64>)>)>) {
    let mut run: serde_json::Value = serde_json::from_slice(&std::fs::read(sim.join("run.json")).unwrap()).unwrap();
    retirer_les_champs_de_calcul(&mut run);
    let flags = lire_parquet(&sim.join("flags.parquet"));
    let mut lignes: Vec<String> = (0..entiers(&flags, "year").len())
        .map(|r| format!("{}|{}|{}|{:?}", entiers(&flags, "year")[r], chaines(&flags, "entity")[r], chaines(&flags, "kind")[r], nombres(&flags, "value")[r]))
        .collect();
    lignes.sort();
    let par_annee = (T0..=T0 + annees)
        .map(|a| (lignes_generiques(&sim.join("trees").join(format!("year={a}"))), lignes_generiques(&sim.join("cells").join(format!("year={a}")))))
        .collect();
    (run, lignes, par_annee)
}

fn meme_sortie(a: &(serde_json::Value, Vec<String>, Vec<(Vec<(String, Vec<f64>)>, Vec<(String, Vec<f64>)>)>), b: &(serde_json::Value, Vec<String>, Vec<(Vec<(String, Vec<f64>)>, Vec<(String, Vec<f64>)>)>)) {
    assert_eq!(a.0, b.0, "run.json");
    assert_eq!(a.1, b.1, "flags.parquet");
    for (annee, (x, y)) in a.2.iter().zip(b.2.iter()).enumerate() {
        for (nom, p, q) in [("trees", &x.0, &y.0), ("cells", &x.1, &y.1)] {
            assert_eq!(p.len(), q.len(), "année {annee} : nombre de lignes de {nom}");
            for (l, m) in p.iter().zip(q.iter()) {
                assert_eq!(l.0, m.0, "année {annee} : {nom}");
                for (u, v) in l.1.iter().zip(m.1.iter()) {
                    assert!((u.is_nan() && v.is_nan()) || (u - v).abs() <= 1e-9 * u.abs().max(1.0), "année {annee} : {nom} : {u} contre {v}");
                }
            }
        }
    }
}

fn dalle_d_essai(ligne: usize, colonne: usize, hauteur: usize, largeur: usize) -> simulate::catalogue::Dalle {
    simulate::catalogue::Decoupage::nouveau(10, 10, 4, 1).unwrap().dalles().into_iter().find(|d| d.ligne == ligne && d.colonne == colonne && d.hauteur == hauteur && d.largeur == largeur).unwrap()
}

fn etat_massif_d_essai(dalle: &simulate::catalogue::Dalle) -> simulate::massif_disque::EtatDalleMassif {
    use simulate::etat::EtatArbres;
    let cellules = simulate::massif_disque::cellules_du_coeur(dalle, 10);
    let mut arbres = EtatArbres::vide();
    // Longueur variable : 0, 2, 1, 0, 3, … arbres par cellule.
    let mut numero = 0_u64;
    for (i, c) in cellules.iter().enumerate() {
        for _ in 0..[0, 2, 1, 0, 3][i % 5] {
            arbres.numero.push(numero);
            arbres.tree_id.push(format!("arbre-é-{numero}"));
            arbres.espece.push(if numero % 2 == 0 { "03" } else { "05" }.to_string());
            arbres.espece_packee.push(1000 + numero);
            arbres.cellule.push(*c);
            arbres.x.push(1.5 + numero as f64);
            arbres.y.push(-2.25 * numero as f64);
            arbres.d130.push(10.0 + numero as f64 / 3.0);
            arbres.h.push(8.0 + numero as f64 / 7.0);
            arbres.vivant.push(numero % 4 != 3);
            numero += 1;
        }
    }
    let n = cellules.len();
    simulate::massif_disque::EtatDalleMassif {
        h_dom: (0..n).map(|i| 5.0 + i as f64 / 11.0).collect(),
        densites: vec![(0..n * 4).map(|i| i as f64 * 0.125).collect(), (0..n * 2).map(|i| 1.0 + i as f64).collect()],
        cellules,
        arbres,
    }
}

/// Format : un état de longueur variable par cellule s'écrit et se relit à l'identique, avec ses décalages ; le marqueur d'une autre
/// clé, un fichier tronqué, un arbre hors du cœur et des arbres mal rangés sont refusés.
#[test]
fn l_etat_des_arbres_d_une_dalle_s_ecrit_et_se_relit_a_l_identique() {
    let racine = dossier_neuf("massif-format");
    let dalle = dalle_d_essai(0, 0, 4, 4);
    let etat = etat_massif_d_essai(&dalle);
    simulate::massif_disque::ecrire(&racine, 2030, &dalle, &etat, "cle-a-2030").unwrap();
    let (lu, decalages) = simulate::massif_disque::lire(&racine, 2030, &dalle, "cle-a-2030").unwrap();
    assert_eq!(lu, etat);
    assert_eq!(decalages.len(), etat.cellules.len() + 1);
    assert_eq!(&decalages[..6], &[0, 0, 2, 3, 3, 6], "décalages de longueur variable par cellule");
    // Autre clé : refus (code 2), sans lire le fichier.
    let erreur = simulate::massif_disque::lire(&racine, 2030, &dalle, "cle-b-2030").unwrap_err();
    assert!(erreur.message.contains("pas terminée"), "{}", erreur.message);
    // Fichier tronqué sous un marqueur valide : refus.
    let chemin = simulate::catalogue::dossier_de_dalle(&racine, 2030, &dalle).join("arbres.bin");
    let octets = std::fs::read(&chemin).unwrap();
    std::fs::write(&chemin, &octets[..octets.len() - 5]).unwrap();
    assert!(simulate::massif_disque::lire(&racine, 2030, &dalle, "cle-a-2030").is_err());
    // Un arbre hors du cœur de la dalle : l'écriture refuse, elle ne corrige pas.
    let mut hors = etat.clone();
    let dernier = hors.arbres.len() - 1;
    hors.arbres.cellule[dernier] = 99;
    let erreur = simulate::massif_disque::ecrire(&racine, 2031, &dalle, &hors, "cle-a-2031").unwrap_err();
    assert!(erreur.message.contains("hors du cœur"), "{}", erreur.message);
    assert!(!simulate::catalogue::est_fait(&simulate::catalogue::dossier_de_dalle(&racine, 2031, &dalle), "cle-a-2031"));
    // Arbres mal rangés.
    let mut desordre = etat.clone();
    desordre.arbres.numero.swap(0, 1);
    assert!(simulate::massif_disque::ecrire(&racine, 2032, &dalle, &desordre, "cle-a-2032").is_err());
    let _ = std::fs::remove_dir_all(&racine);
}

/// L'indexation par dalle : la fenêtre d'une dalle n'est reconstruite qu'avec les fichiers des dalles qu'elle recouvre. Sans le
/// fichier d'une dalle voisine, elle échoue ; sans celui d'une dalle trop loin, elle réussit (aucun balayage de tout l'état).
#[test]
fn la_fenetre_ne_lit_que_les_dalles_qu_elle_recouvre() {
    let racine = dossier_neuf("massif-fenetre");
    let decoupage = simulate::catalogue::Decoupage::nouveau(12, 12, 4, 1).unwrap();
    let dalles = decoupage.dalles();
    let mut tous = 0;
    for d in &dalles {
        let mut e = etat_massif_d_essai(d);
        e.cellules = simulate::massif_disque::cellules_du_coeur(d, 12);
        e.arbres = simulate::etat::EtatArbres::vide();
        e.h_dom = e.cellules.iter().map(|c| *c as f64).collect();
        e.densites = vec![vec![0.5; e.cellules.len() * 4], vec![0.25; e.cellules.len() * 2]];
        simulate::massif_disque::ecrire(&racine, 2030, d, &e, "k").unwrap();
        tous += 1;
    }
    assert_eq!(tous, 9);
    let centre = &dalles[4];
    let f = decoupage.fenetre(centre);
    let (arbres, h_dom, densites) = simulate::massif_disque::fenetre(&racine, 2030, &dalles, &f, 12, &[4, 2], "k").unwrap();
    assert!(arbres.is_empty());
    assert_eq!(h_dom.len(), f.hauteur * f.largeur);
    assert_eq!(h_dom[0], ((f.ligne * 12 + f.colonne) as f64), "H_dom de la cellule d'angle venue de la dalle voisine");
    assert_eq!(densites[0].len(), h_dom.len() * 4);
    // Dalle du coin nord-ouest : sa fenêtre recouvre 4 dalles ; le fichier de la dalle du coin sud-est n'est pas lu.
    let coin = &dalles[0];
    let loin = &dalles[8];
    std::fs::remove_file(simulate::catalogue::dossier_de_dalle(&racine, 2030, loin).join("arbres.bin")).unwrap();
    simulate::massif_disque::fenetre(&racine, 2030, &dalles, &decoupage.fenetre(coin), 12, &[4, 2], "k").unwrap();
    // …mais celui d'une dalle voisine manque : refus.
    std::fs::remove_file(simulate::catalogue::dossier_de_dalle(&racine, 2030, &dalles[1]).join("arbres.bin")).unwrap();
    assert!(simulate::massif_disque::fenetre(&racine, 2030, &dalles, &decoupage.fenetre(coin), 12, &[4, 2], "k").is_err());
    let _ = std::fs::remove_dir_all(&racine);
}

/// Reprise : le calcul coupé avant l'année t0 + 3 garde `etat_dalles` ; le relancer le reprend après la dernière année complète et
/// redonne les mêmes sorties qu'un calcul continu, et qu'un calcul d'un seul tenant. Fin normale : `etat_dalles` est effacé.
#[test]
fn le_massif_coupe_puis_relance_redonne_le_calcul_continu_et_celui_d_un_seul_tenant() {
    let seul = dossier_neuf("massif-reprise-seul");
    let continu = dossier_neuf("massif-reprise-continu");
    let coupe = dossier_neuf("massif-reprise-coupe");
    for d in [&seul, &continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    simulate::sorties::simuler_et_ecrire(&zone_massif(4, None), &lancement(1), &seul.join("sim")).unwrap();
    simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(3)), &lancement(1), &continu.join("sim")).unwrap();
    assert!(!continu.join("sim").join("etat_dalles").exists(), "état effacé à la fin normale");
    let sim = coupe.join("sim");
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(3)), &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, None);
    assert!(sim.join("etat_dalles").join((T0 + 2).to_string()).exists(), "l'état de la dernière année complète est conservé");
    assert!(!sim.join("etat_dalles").join((T0 + 1).to_string()).exists(), "deux années au plus sur disque");
    let fichier_t1 = |sim: &Path| {
        let dossier = sim.join("trees").join(format!("year={}", T0 + 1));
        let mut v: Vec<_> = std::fs::read_dir(dossier).unwrap().map(|e| e.unwrap().path()).collect();
        v.sort();
        v.iter().map(|p| std::fs::metadata(p).unwrap().modified().unwrap()).collect::<Vec<_>>()
    };
    let avant = fichier_t1(&sim);
    simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(3)), &lancement(1), &sim).unwrap();
    assert_eq!(fichier_t1(&sim), avant, "les années déjà complètes ne sont pas recalculées : c'est une reprise, pas un nouveau départ");
    assert!(!sim.join("etat_dalles").exists());
    let s = sorties_du_massif(&seul.join("sim"), 4);
    let c = sorties_du_massif(&continu.join("sim"), 4);
    let r = sorties_du_massif(&sim, 4);
    assert!(!s.2[4].0.is_empty(), "épreuve sans arbre");
    meme_sortie(&s, &c);
    meme_sortie(&c, &r);
    for d in [&seul, &continu, &coupe] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Une relance sous une autre clé (autre côté de dalle) repart de t0 sans rien reprendre ni mêler des fichiers de la tentative
/// précédente : elle redonne un calcul continu de ce côté.
#[test]
fn le_massif_relance_sous_une_autre_cle_ne_melange_rien() {
    let continu = dossier_neuf("massif-cle-continu");
    let coupe = dossier_neuf("massif-cle-coupe");
    for d in [&continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(4)), &lancement(1), &continu.join("sim")).unwrap();
    let sim = coupe.join("sim");
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(3)), &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, None);
    assert!(sim.join("trees").exists(), "la tentative précédente a laissé des sorties");
    simulate::sorties::simuler_et_ecrire(&zone_massif(4, Some(4)), &lancement(1), &sim).unwrap();
    meme_sortie(&sorties_du_massif(&continu.join("sim"), 4), &sorties_du_massif(&sim, 4));
    // Les fichiers de dalles de la relance sont ceux de 4 (aucun reste des dalles de 3).
    let mut noms: Vec<String> = std::fs::read_dir(sim.join("trees").join(format!("year={}", T0 + 3)))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    let mut attendus: Vec<String> = std::fs::read_dir(continu.join("sim").join("trees").join(format!("year={}", T0 + 3)))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    noms.sort();
    attendus.sort();
    assert_eq!(noms, attendus);
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

/// L'état de t0 coupé avant la première année : relancer repart sans état partiel, et un état de la dernière année dont une dalle
/// n'a pas son marqueur (écriture interrompue) n'est jamais repris : le calcul repart de t0 et reste juste.
#[test]
fn le_massif_ne_reprend_pas_une_annee_dont_une_dalle_est_incomplete() {
    let continu = dossier_neuf("massif-incomplet-continu");
    let coupe = dossier_neuf("massif-incomplet");
    for d in [&continu, &coupe] {
        std::fs::create_dir_all(d).unwrap();
    }
    simulate::sorties::simuler_et_ecrire(&zone_massif(3, Some(3)), &lancement(1), &continu.join("sim")).unwrap();
    let sim = coupe.join("sim");
    ser::interrompre_avant_l_annee(&sim, Some(T0 + 3));
    assert!(simulate::sorties::simuler_et_ecrire(&zone_massif(3, Some(3)), &lancement(1), &sim).is_err());
    ser::interrompre_avant_l_annee(&sim, None);
    // Le marqueur d'une dalle de la dernière année complète saute : l'année n'est plus complète.
    let annee_dossier = sim.join("etat_dalles").join((T0 + 2).to_string());
    let une_dalle = std::fs::read_dir(&annee_dossier).unwrap().find_map(|e| {
        let p = e.unwrap().path();
        p.is_dir().then_some(p)
    }).unwrap();
    std::fs::remove_file(une_dalle.join(".done")).unwrap();
    simulate::sorties::simuler_et_ecrire(&zone_massif(3, Some(3)), &lancement(1), &sim).unwrap();
    meme_sortie(&sorties_du_massif(&continu.join("sim"), 3), &sorties_du_massif(&sim, 3));
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

/// L'estimation de mémoire du massif par dalles : elle baisse avec le côté de dalle, reste sous l'estimation d'un seul tenant
/// quand les dalles sont petites devant la grille, garde les couches de toute la grille, et le plafond refuse avant toute écriture.
#[test]
fn l_estimation_de_memoire_du_massif_par_dalles_baisse_avec_la_dalle_et_le_plafond_refuse() {
    let besoin = memoire::BesoinMassifDalles {
        arbres: 50_000_000,
        texte_par_arbre: 24,
        cellules_grille: 40_000 * 40_000,
        classes_de_semis: 30,
        bandes: 1,
        octets_fft_fenetre: 1_000_000,
        cellules_valides: 40_000 * 40_000,
        annees: 0,
    };
    let petite = memoire::estimer_massif_annees_par_dalles(&besoin, 512, 3).unwrap();
    let grande = memoire::estimer_massif_annees_par_dalles(&besoin, 4096, 3).unwrap();
    assert!(petite < grande, "{petite} < {grande}");
    let couches = (1600_u64 * 1_000_000) * 125;
    assert!(petite > couches, "les couches de toute la grille sont comptées ({petite} > {couches})");
    // Durée : le nombre d'arbres sature (mesure du banc) ; l'estimation de 100 ans ne compte donc pas 100 fois les arbres de t0.
    let un_an = memoire::estimer_massif_annees_par_dalles(&memoire::BesoinMassifDalles { annees: 1, ..besoin }, 512, 3).unwrap();
    let cent_ans = memoire::estimer_massif_annees_par_dalles(&memoire::BesoinMassifDalles { annees: 100, ..besoin }, 512, 3).unwrap();
    assert!(cent_ans >= un_an && cent_ans < 3 * un_an, "100 ans : {cent_ans}, 1 an : {un_an}");
    // La borne couvre la saturation mesurée (28 à 33 arbres par cellule, maximum 33,3 ; départ à 1 arbre par cellule inclus).
    assert!(memoire::arbres_bornes(900, 900, 100) >= 30_000);
    assert!(memoire::arbres_bornes(10_800, 900, 100) >= 30_000);
    assert_eq!(memoire::arbres_bornes(900, 900, 0), 900, "t0 seul : les arbres de t0");
    assert_eq!(memoire::arbres_bornes(5_000_000, 900, 100), 5_000_000, "jamais moins que t0");
    // Une grille de la taille de la dalle : plus de gain, l'estimation reste finie et croissante avec les arbres.
    let plus = memoire::estimer_massif_annees_par_dalles(&memoire::BesoinMassifDalles { arbres: 100_000_000, ..besoin }, 512, 3).unwrap();
    assert!(plus > petite);
    // Plafond : refus avant toute écriture d'état, code mémoire.
    let dossier = dossier_neuf("massif-plafond");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_massif(2, Some(3));
    entrees.plafond_memoire_octets = Some(1_000);
    let sim = dossier.join("sim");
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap_err();
    assert!(erreur.message.contains("memory_ceiling_gb"), "{}", erreur.message);
    assert!(!sim.join("etat_dalles").exists(), "aucun état écrit quand le plafond refuse");
    let _ = std::fs::remove_dir_all(&sim);
    entrees.plafond_memoire_octets = Some(10_000_000_000);
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Avec un seuil de la règle |Q| qui compte (0,2), le maximum de toute la grille imposé aux dalles fait redonner le calcul d'un
/// seul tenant ; un maximum local à la dalle ne le ferait pas (mutation vérifiée à la main, voir le journal).
#[test]
fn le_massif_par_dalles_avec_un_seuil_q_qui_compte_redonne_le_calcul_d_un_seul_tenant() {
    let seul = dossier_neuf("massif-q-seul");
    let dalles = dossier_neuf("massif-q-dalles");
    for d in [&seul, &dalles] {
        std::fs::create_dir_all(d).unwrap();
    }
    simulate::sorties::simuler_et_ecrire(&zone_massif_a_seuil(3, None, 0.2), &lancement(1), &seul.join("sim")).unwrap();
    simulate::sorties::simuler_et_ecrire(&zone_massif_a_seuil(3, Some(3), 0.2), &lancement(1), &dalles.join("sim")).unwrap();
    meme_sortie(&sorties_du_massif(&seul.join("sim"), 3), &sorties_du_massif(&dalles.join("sim"), 3));
    for d in [&seul, &dalles] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// La fenêtre rend les arbres rangés par (cellule de la fenêtre, numéro), l'ordre d'un état d'un seul tenant, quel que soit le
/// fichier de dalle d'où ils viennent.
#[test]
fn la_fenetre_range_les_arbres_par_cellule_puis_numero() {
    let racine = dossier_neuf("massif-ordre");
    let decoupage = simulate::catalogue::Decoupage::nouveau(8, 4, 4, 1).unwrap();
    let dalles = decoupage.dalles();
    for d in &dalles {
        let mut e = etat_massif_d_essai(&simulate::catalogue::Decoupage::nouveau(10, 10, 4, 1).unwrap().dalles()[0]);
        e.cellules = simulate::massif_disque::cellules_du_coeur(d, 8);
        let n = e.cellules.len();
        e.h_dom = vec![1.0; n];
        e.densites = vec![vec![0.0; n * 4], vec![0.0; n * 2]];
        // Un arbre par cellule d'une colonne sur deux, numéros décroissants avec la cellule.
        let mut arbres = simulate::etat::EtatArbres::vide();
        for (i, c) in e.cellules.iter().enumerate() {
            if i % 2 == 0 {
                let numero = 1000 - *c;
                arbres.numero.push(numero);
                arbres.tree_id.push(format!("t{numero}"));
                arbres.espece.push("03".to_string());
                arbres.espece_packee.push(1);
                arbres.cellule.push(*c);
                arbres.x.push(0.0);
                arbres.y.push(0.0);
                arbres.d130.push(10.0);
                arbres.h.push(10.0);
                arbres.vivant.push(true);
            }
        }
        e.arbres = arbres;
        simulate::massif_disque::ecrire(&racine, 2030, d, &e, "k").unwrap();
    }
    let f = decoupage.fenetre(&dalles[0]);
    let (arbres, _, _) = simulate::massif_disque::fenetre(&racine, 2030, &dalles, &f, 8, &[4, 2], "k").unwrap();
    assert!(arbres.len() > 4, "arbres de deux dalles");
    let cles: Vec<(u64, u64)> = (0..arbres.len()).map(|r| (arbres.cellule[r], arbres.numero[r])).collect();
    let mut triees = cles.clone();
    triees.sort();
    assert_eq!(cles, triees);
    assert!(arbres.cellule.iter().all(|c| (*c as usize) < f.hauteur * f.largeur), "cellules locales de la fenêtre");
    let _ = std::fs::remove_dir_all(&racine);
}

/// MESURE (pas un test : `#[ignore]`) de la mémoire des années du niveau massif, d'un seul tenant ou par dalles, sur une grille de
/// `MASSIF_N` × `MASSIF_N` cellules (400 par défaut) à `MASSIF_ARBRES` arbres par cellule (12) ; `MASSIF_COTE` = 0 : d'un seul
/// tenant. Lancer chaque cas dans son propre processus, avec `SIMULATE_MESURE_PIC_ANNEES=1`, par `bench/m5/mesure_massif_dalles.sh`.
#[test]
#[ignore]
fn mesure_de_la_memoire_du_massif() {
    use simulate::alea::{u, Sorte};
    use simulate::etat::{ArbreNouveau, EtatArbres};
    let lire = |nom: &str, defaut: usize| std::env::var(nom).ok().and_then(|v| v.parse().ok()).unwrap_or(defaut);
    let (n, par_cellule, cote) = (lire("MASSIF_N", 400), lire("MASSIF_ARBRES", 12), lire("MASSIF_COTE", 0));
    let mut entrees = zone_massif(lire("MASSIF_ANNEES", 3) as u32, if cote == 0 { None } else { Some(cote) });
    let mut arbres = Vec::with_capacity(n * n * par_cellule);
    for cellule in 0..n * n {
        for k in 0..par_cellule {
            let i = (cellule * par_cellule + k) as u64;
            let (ux, uy, ud) = (u(7, 0, i, 1, Sorte::RecrueX), u(7, 0, i, 1, Sorte::RecrueY), u(7, 0, i, 2, Sorte::Mort));
            let (colonne, ligne) = (cellule % n, cellule / n);
            arbres.push(ArbreNouveau {
                tree_id: format!("t{i:08}"),
                espece: if colonne < n / 2 { "03" } else { "09" }.to_string(),
                cellule: cellule as u64,
                x: X0 + (colonne as f64 + ux * 0.999) * 20.0,
                y: Y0 - (ligne as f64 + uy * 0.999) * 20.0,
                d130: 8.0 + ud * 45.0,
                h: 7.0 + ud * 18.0,
            });
        }
    }
    remplacer_la_zone(&mut entrees, n, n, arbres);
    let dossier = dossier_neuf("massif-mesure");
    std::fs::create_dir_all(&dossier).unwrap();
    let debut = std::time::Instant::now();
    let bilan = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(2), &dossier.join("sim")).unwrap();
    eprintln!(
        "MESURE n={n} arbres/cellule={par_cellule} cote={cote} durée={:.1}s estimation_des_années={} pic_du_processus={:?}",
        debut.elapsed().as_secs_f64(),
        bilan.memoire_maximale,
        simulate::sorties::pic_memoire_residente()
    );
    // Courbe du nombre d'arbres vivants année par année (MASSIF_COURBE=1) : base de la borne de croissance de l'estimation de mémoire.
    if std::env::var_os("MASSIF_COURBE").is_some() {
        let sim = dossier.join("sim");
        let mut courbe = Vec::new();
        for annee in T0..=T0 + lire("MASSIF_ANNEES", 3) as i32 {
            let vivants: usize = lire_partition(&sim.join("trees").join(format!("year={annee}")))
                .iter()
                .map(|lot| {
                    let statut = lot.column_by_name("status").unwrap().as_any().downcast_ref::<StringArray>().unwrap();
                    (0..lot.num_rows()).filter(|r| statut.value(*r) == "alive").count()
                })
                .sum();
            courbe.push(vivants);
        }
        eprintln!("COURBE {courbe:?}");
    }
    let _ = std::fs::remove_dir_all(&dossier);
}

/// Remplace la grille, les couches et les arbres d'une zone d'essai par une grille de `largeur` × `hauteur` cellules (toutes valides).
fn remplacer_la_zone(entrees: &mut simulate::entrees::Entrees, largeur: usize, hauteur: usize, arbres: Vec<simulate::etat::ArbreNouveau>) {
    let cellules = largeur * hauteur;
    entrees.grille = simulate::grille::Grille { largeur, hauteur, origine_x: X0, origine_y: Y0, pas: 20.0, valide: vec![true; cellules] };
    let c = &mut entrees.couches;
    c.h0.clear();
    c.chm_date.clear();
    c.h_pot.clear();
    c.trophic.clear();
    c.hydric.clear();
    c.bioclim.clear();
    c.ser.clear();
    for i in 0..cellules {
        c.h0.push(9.0 + (i % 7) as f32 * 2.5);
        c.chm_date.push(if i % 2 == 0 { 18_809.0 } else { 19_164.0 });
        c.h_pot.push(24.0 + (i % 5) as f32 * 3.0);
        c.trophic.push(3.5 + (i % 6) as f32 * 0.5);
        c.hydric.push(-1.0);
        c.bioclim.push(0.05);
        c.ser.push(1);
    }
    entrees.arbres = simulate::etat::EtatArbres::depuis_initiaux(arbres).unwrap();
}

/// Une grille de 30 × 6 cellules aux sources inégales : 12 gros arbres de 03 par cellule dans le tiers ouest, un arbre fin de 09 sur
/// trois cellules dans le tiers est, rien au milieu. Avec des dalles de 4 et K = 3, une fenêtre (10 cellules) est plus petite que la
/// grille : le maximum de |Q| d'une fenêtre diffère de celui de la grille.
fn zone_massif_inegale(annees: u32, cote: Option<usize>) -> simulate::entrees::Entrees {
    use simulate::etat::ArbreNouveau;
    let mut entrees = zone_massif_a_seuil(annees, cote, 0.2);
    let (largeur, hauteur) = (30_usize, 6_usize);
    let mut arbres = Vec::new();
    for ligne in 0..hauteur {
        for colonne in 0..largeur {
            let cellule = (ligne * largeur + colonne) as u64;
            let (nombre, espece, d130, h) = if colonne < 10 {
                (12, "03", 40.0, 22.0)
            } else if colonne >= 20 && cellule % 3 == 0 {
                (1, "09", 8.0, 7.0)
            } else {
                (0, "03", 0.0, 0.0)
            };
            for k in 0..nombre {
                arbres.push(ArbreNouveau {
                    tree_id: format!("g{cellule:04}-{k}"),
                    espece: espece.to_string(),
                    cellule,
                    x: X0 + (colonne as f64 + 0.1 + 0.07 * k as f64) * 20.0,
                    y: Y0 - (ligne as f64 + 0.15 + 0.06 * k as f64) * 20.0,
                    d130: d130 + k as f64 * 0.5,
                    h,
                });
            }
        }
    }
    remplacer_la_zone(&mut entrees, largeur, hauteur, arbres);
    entrees
}

/// La règle |Q| prend le maximum de TOUTE la grille. Sur une grille où la fenêtre d'une dalle est plus petite que la grille et où les
/// sources sont inégales, le calcul par dalles redonne celui d'un seul tenant ; sans maximum imposé (maximum local à la fenêtre,
/// mutation vérifiée à la main, voir le journal) les arrivées faibles ne seraient plus mises à zéro de la même façon.
#[test]
fn le_maximum_de_q_de_la_grille_est_impose_aux_dalles_sur_des_sources_inegales() {
    let seul = dossier_neuf("massif-inegal-seul");
    let dalles = dossier_neuf("massif-inegal-dalles");
    for d in [&seul, &dalles] {
        std::fs::create_dir_all(d).unwrap();
    }
    simulate::sorties::simuler_et_ecrire(&zone_massif_inegale(3, None), &lancement(1), &seul.join("sim")).unwrap();
    simulate::sorties::simuler_et_ecrire(&zone_massif_inegale(3, Some(4)), &lancement(1), &dalles.join("sim")).unwrap();
    let s = sorties_du_massif(&seul.join("sim"), 3);
    assert!(!s.2[3].0.is_empty(), "épreuve sans arbre");
    meme_sortie(&s, &sorties_du_massif(&dalles.join("sim"), 3));
    for d in [&seul, &dalles] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Repartir de t0 dans un dossier qui a servi à l'autre niveau (ou à l'autre mode) retire les trois familles de sorties
/// (`trees/`, `cohorts/`, `cells/`), au niveau massif comme au niveau SER.
#[test]
fn repartir_de_t0_retire_les_sorties_des_trois_familles() {
    for niveau_ser in [false, true] {
        let dossier = dossier_neuf(&format!("massif-trois-familles-{niveau_ser}"));
        let sim = dossier.join("sim");
        for sous in ["trees", "cohorts", "cells"] {
            std::fs::create_dir_all(sim.join(sous).join("year=1999")).unwrap();
            std::fs::write(sim.join(sous).join("year=1999").join("reste.txt"), "x").unwrap();
        }
        std::fs::create_dir_all(sim.join("etat_dalles")).unwrap();
        let entrees = if niveau_ser {
            let mut e = zone_ser(2, 1, &dossier);
            e.tuiles_cote = Some(3);
            e
        } else {
            zone_massif(2, Some(3))
        };
        simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
        for sous in ["trees", "cohorts", "cells"] {
            assert!(!sim.join(sous).join("year=1999").exists(), "reste de {sous}/ (niveau SER : {niveau_ser})");
        }
        let _ = std::fs::remove_dir_all(&dossier);
    }
}

/// Le plancher de C20 (60 Go libres) est branché au lancement du calcul par dalles du niveau SER : un plancher que le disque ne tient
/// pas refuse (code mémoire) avant toute écriture d'état. Le niveau massif par dalles n'a PAS de plancher fixe (décision de
/// l'orchestrateur du 11/12/2026) : il ne refuse que si la place manque pour deux années d'état.
#[test]
fn le_plancher_de_disque_de_c20_ne_s_applique_qu_au_niveau_ser_par_dalles() {
    let dossier = dossier_neuf("plancher-ser");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_ser(2, 1, &dossier);
    entrees.tuiles_cote = Some(3);
    entrees.plancher_disque_octets = u64::MAX;
    let sim = dossier.join("sim");
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap_err();
    assert!(erreur.message.contains("Go libres") && erreur.message.contains("rien n'est lancé"), "{}", erreur.message);
    assert!(!sim.join("etat_dalles").join(T0.to_string()).exists(), "rien d'écrit après le refus");
    entrees.plancher_disque_octets = 1;
    let _ = std::fs::remove_dir_all(&sim);
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let _ = std::fs::remove_dir_all(&dossier);
    // Niveau massif : le plancher fixe est sans effet, le calcul aboutit ; la place simulée à 1 octet est refusée (deux années d'état).
    let dossier = dossier_neuf("plancher-massif");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_massif(2, Some(3));
    entrees.plancher_disque_octets = u64::MAX;
    let sim = dossier.join("sim");
    simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap();
    let _ = std::fs::remove_dir_all(&sim);
    entrees.disque_libre_simule = Some(1);
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap_err();
    assert!(erreur.message.contains("deux années d'état"), "{}", erreur.message);
    let _ = std::fs::remove_dir_all(&dossier);
    assert_eq!(simulate::catalogue::DISQUE_LIBRE_MINIMAL_OCTETS, 60 * 1_000_000_000);
}

/// Le nombre réel d'arbres vivants est vérifié chaque année contre la borne de l'estimation de mémoire : au-delà, refus propre (code 4)
/// qui dit le nombre réel et la borne ; en deçà, rien.
#[test]
fn le_nombre_reel_d_arbres_au_dela_de_la_borne_est_refuse_code_4() {
    use simulate::massif_disque::verifier_le_nombre_d_arbres as verifier;
    verifier(1_000, 600, 48, 3, 2025).unwrap();
    let borne = memoire::arbres_bornes(600, 48, 3);
    verifier(borne, 600, 48, 3, 2025).unwrap();
    let erreur = verifier(borne + 1, 600, 48, 3, 2025).unwrap_err();
    assert_eq!(erreur.code_sortie(), 4);
    assert!(erreur.message.contains(&format!("{} arbres vivants", borne + 1)) && erreur.message.contains(&format!("borne de {borne}")), "{}", erreur.message);
}

/// Câblage : un calcul par dalles dont le nombre d'arbres dépasse la borne s'arrête avec ce refus (4 cellules, 164 arbres : la borne est
/// celle de t0, 164 ; les recrues la dépassent dès la première année) ; l'état de la dernière année rangée est conservé.
#[test]
fn le_massif_par_dalles_s_arrete_quand_les_arbres_depassent_la_borne() {
    use simulate::etat::ArbreNouveau;
    let dossier = dossier_neuf("massif-borne");
    std::fs::create_dir_all(&dossier).unwrap();
    let mut entrees = zone_massif(3, Some(2));
    let mut arbres = Vec::new();
    for cellule in 0..4_u64 {
        for k in 0..41_u64 {
            arbres.push(ArbreNouveau {
                tree_id: format!("b{cellule}-{k}"),
                espece: "03".to_string(),
                cellule,
                x: X0 + ((cellule % 2) as f64 + 0.02 + 0.02 * (k % 40) as f64) * 20.0,
                y: Y0 - ((cellule / 2) as f64 + 0.02 + 0.02 * (k / 2 % 40) as f64) * 20.0,
                d130: 7.0 + (k % 5) as f64,
                h: 6.0 + (k % 5) as f64,
            });
        }
    }
    remplacer_la_zone(&mut entrees, 2, 2, arbres);
    let sim = dossier.join("sim");
    let erreur = simulate::sorties::simuler_et_ecrire(&entrees, &lancement(1), &sim).unwrap_err();
    assert_eq!(erreur.code_sortie(), 4, "{}", erreur.message);
    assert!(erreur.message.contains("arbres vivants") && erreur.message.contains("borne de 164"), "{}", erreur.message);
    assert!(sim.join("etat_dalles").exists(), "l'état est conservé");
    let _ = std::fs::remove_dir_all(&dossier);
}
