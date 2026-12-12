//! Tests de l'estimation de la mémoire et de la lecture de MemAvailable (mission 035 ;
//! src/memoire.rs, spec §6, T3).

use std::path::Path;

use simulate::erreurs::CodeSortie;
use simulate::etat::{ArbreNouveau, EtatArbres, OCTETS_FIXES_PAR_ARBRE};
use simulate::memoire::{
    analyser_meminfo, estimer, lire_mem_available, reserver_f64, verifier, Besoin, COPIES_ETAT,
    MARGE,
};

const MEMINFO_ESSAI: &str = "MemTotal:       16314996 kB\n\
MemFree:         1203348 kB\n\
MemAvailable:    9876543 kB\n\
Buffers:          412300 kB\n";

#[test]
fn memavailable_est_lu_en_kio_et_rendu_en_octets() {
    assert_eq!(analyser_meminfo(MEMINFO_ESSAI).unwrap(), 9_876_543 * 1024);
}

#[test]
fn sans_ligne_memavailable_la_memoire_n_est_pas_verifiable_code_4() {
    let erreur = analyser_meminfo("MemTotal: 100 kB\nMemFree: 50 kB\n").unwrap_err();
    assert_eq!(erreur.code, CodeSortie::MemoireInsuffisante);
    assert!(erreur.message.contains("non vérifiable"));
    for mal in [
        "MemAvailable: beaucoup kB\n",
        "MemAvailable: 12 MB\n",
        "MemAvailable:\n",
    ] {
        assert_eq!(analyser_meminfo(mal).unwrap_err().code_sortie(), 4, "{mal}");
    }
    let absent = lire_mem_available(Path::new("/chemin/qui/n/existe/pas/meminfo")).unwrap_err();
    assert_eq!(absent.code_sortie(), 4);
}

#[test]
fn le_meminfo_de_la_machine_se_lit_quand_il_existe() {
    let chemin = Path::new(simulate::memoire::MEMINFO);
    if chemin.exists() {
        let octets = lire_mem_available(chemin).unwrap();
        assert!(octets > 0);
    }
}

#[test]
fn l_estimation_suit_sa_formule() {
    let besoin = Besoin {
        arbres_max: 1_000_000,
        octets_texte_par_arbre: 20,
        valeurs_raster: 3 * 1536,
        octets_supplementaires: 1000,
    };
    let attendu = COPIES_ETAT * 1_000_000 * (OCTETS_FIXES_PAR_ARBRE + 20) + 3 * 1536 * 4 + 1000;
    assert_eq!(estimer(&besoin).unwrap(), attendu);
    // 7 colonnes de 8 octets, un booléen, deux en-têtes de String (24 octets sur 64 bits).
    assert_eq!(
        OCTETS_FIXES_PAR_ARBRE,
        7 * 8 + 1 + 2 * std::mem::size_of::<String>() as u64
    );
}

#[test]
fn l_estimation_couvre_un_etat_reel_au_texte_pres() {
    let n = 5000usize;
    let mut arbres = Vec::new();
    for rang in 0..n {
        arbres.push(ArbreNouveau {
            tree_id: format!("t{rang:06}"),
            espece: "09".to_string(),
            cellule: rang as u64 % 1536,
            x: 700_012.5,
            y: 6_500_987.5,
            d130: 25.0,
            h: 20.0,
        });
    }
    let etat = EtatArbres::depuis_initiaux(arbres).unwrap();
    let texte_par_arbre = etat.octets_texte().div_ceil(n as u64);
    let besoin = Besoin {
        arbres_max: n as u64,
        octets_texte_par_arbre: texte_par_arbre,
        ..Besoin::default()
    };
    let une_copie = estimer(&besoin).unwrap() / COPIES_ETAT;
    let occupe = etat.octets_occupes();
    assert!(
        une_copie >= occupe,
        "estimation {une_copie} sous l'occupation réelle {occupe}"
    );
    assert!(
        une_copie - occupe < n as u64,
        "estimation trop large : {une_copie} contre {occupe}"
    );
}

#[test]
fn un_besoin_hors_de_portee_est_le_code_4() {
    let besoin = Besoin {
        arbres_max: u64::MAX / 2,
        ..Besoin::default()
    };
    assert_eq!(estimer(&besoin).unwrap_err().code_sortie(), 4);
}

#[test]
fn la_marge_est_de_neuf_dixiemes() {
    assert_eq!(MARGE, 0.9);
    assert!(verifier(900, 1000).is_ok());
    let erreur = verifier(901, 1000).unwrap_err();
    assert_eq!(erreur.code, CodeSortie::MemoireInsuffisante);
    assert!(erreur.message.contains("MemAvailable"));
    assert!(verifier(0, 0).is_ok());
    assert!(verifier(u64::MAX, u64::MAX).is_err());
    assert!(verifier(9 * (1u64 << 60), 10 * (1u64 << 60)).is_ok());
}

#[test]
fn une_reservation_impossible_rend_le_code_4_sans_planter() {
    let erreur = reserver_f64(usize::MAX / 4, "essai").unwrap_err();
    assert_eq!(erreur.code_sortie(), 4);
    assert!(erreur.message.contains("essai"));
    assert_eq!(reserver_f64(10, "essai").unwrap().capacity(), 10);
}

/// Étape 7c : par dalles, l'estimation des années ne compte que l'état d'une fenêtre (plus les couches de la grille) ; sur une
/// grille de la taille de C20 elle est très inférieure à l'estimation d'un seul tenant, et sur une grille plus petite qu'une
/// fenêtre elle n'est jamais en dessous (la fenêtre est toute la grille).
#[test]
fn l_estimation_des_annees_par_dalles_ne_compte_que_la_fenetre() {
    use simulate::memoire::{estimer_ser, estimer_ser_annees_par_dalles, BesoinSer};
    let grand = BesoinSer {
        cellules_grille: 74_950_000,
        cellules_foret: 40_000_000,
        especes: 8,
        classes: 12,
        classes_semis: 24,
        candidates: 8,
        valeurs_fft: 100_000_000,
        valeurs_spectre: 50_000_000,
        lignes_par_fichier: 1_000_000,
        valeurs_noyaux: 8 * 169,
        spectres_gardes: 8,
    };
    let seul = estimer_ser(&grand).unwrap();
    let par_dalles = estimer_ser_annees_par_dalles(&grand, 1024, 3).unwrap();
    assert!(par_dalles < seul / 5, "par dalles {par_dalles} contre un seul tenant {seul}");
    // Plus la dalle est petite, moins on garde en mémoire.
    assert!(estimer_ser_annees_par_dalles(&grand, 512, 3).unwrap() < par_dalles);
    let petit = BesoinSer {
        cellules_grille: 48,
        cellules_foret: 42,
        valeurs_fft: 200,
        valeurs_spectre: 100,
        ..grand
    };
    assert!(estimer_ser_annees_par_dalles(&petit, 3, 3).unwrap() >= estimer_ser(&petit).unwrap());
}

/// Mission 233 : les spectres de la grille entière gardés (d'un seul tenant) sont comptés ; par dalles, seuls ceux de la fenêtre le
/// sont. Mutation : si l'estimation par dalles recomptait `spectres_gardes` de la grille, l'écart avec 0 spectre gardé disparaîtrait.
#[test]
fn l_estimation_compte_les_spectres_gardes_et_les_noyaux() {
    use simulate::memoire::{estimer_ser, estimer_ser_annees_par_dalles, BesoinSer};
    let base = BesoinSer {
        cellules_grille: 326_364_717,
        cellules_foret: 28_600_000,
        especes: 8,
        classes: 12,
        classes_semis: 24,
        candidates: 8,
        valeurs_fft: 14_580 * 22_680,
        valeurs_spectre: (14_580 / 2 + 1) * 22_680,
        lignes_par_fichier: 65_536,
        valeurs_noyaux: 8 * 169,
        spectres_gardes: 8,
    };
    let sans = BesoinSer { spectres_gardes: 0, ..base };
    let ecart = estimer_ser(&base).unwrap() - estimer_ser(&sans).unwrap();
    assert_eq!(ecart, 16 * base.valeurs_spectre * 8, "huit spectres de 2,65 Go");
    // Par dalles : le résultat ne dépend pas des spectres gardés de la grille (la fenêtre refait les siens).
    for cote in [2048, 1024, 512] {
        assert_eq!(
            estimer_ser_annees_par_dalles(&base, cote, 4).unwrap(),
            estimer_ser_annees_par_dalles(&sans, cote, 4).unwrap()
        );
    }
    // Recalcul C20 (rectangle 14 439 × 22 603, 8 candidates) : voir docs/plans/c20-passe0.md.
    for (cote, plafond_go) in [(2048_u64, 26.0_f64), (1024, 24.0), (512, 22.5)] {
        let go = estimer_ser_annees_par_dalles(&sans, cote, 4).unwrap() as f64 / 1e9;
        eprintln!("C20 côté {cote} : {go:.2} Go");
        assert!(go < plafond_go, "côté {cote} : {go}");
    }
}
