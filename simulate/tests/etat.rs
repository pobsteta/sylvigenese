//! Tests de l'état des arbres en colonnes (mission 035 ; src/etat.rs).
//!
//! Coordonnées : x = est, y = nord, en m, EPSG:2154.

use simulate::alea::{identite, packer_essence, ANNEE_INITIALE};
use simulate::erreurs::CodeSortie;
use simulate::etat::{ArbreNouveau, EtatArbres};

fn arbre(tree_id: &str, espece: &str, x: f64, y: f64) -> ArbreNouveau {
    ArbreNouveau {
        tree_id: tree_id.to_string(),
        espece: espece.to_string(),
        cellule: 0,
        x,
        y,
        d130: 30.0,
        h: 22.5,
    }
}

#[test]
fn les_initiaux_sont_tries_par_cellule_et_tree_id_et_ont_une_identite_de_position() {
    let etat = EtatArbres::depuis_initiaux(vec![
        arbre("t3", "61", 700_037.5, 6_500_962.5),
        arbre("t10", "09", 700_012.5, 6_500_987.5),
        arbre("t2", "02", 700_062.5, 6_500_912.5),
    ])
    .unwrap();
    // Ordre des octets : « t10 » < « t2 » < « t3 ».
    assert_eq!(etat.tree_id, vec!["t10", "t2", "t3"]);
    // Une seule cellule (0) : rangs 0, 1, 2 dans la cellule, identité de position, jamais un compteur.
    assert_eq!(etat.numero, vec![identite(0, ANNEE_INITIALE, 0), identite(0, ANNEE_INITIALE, 1), identite(0, ANNEE_INITIALE, 2)]);
    assert_eq!(etat.espece, vec!["09", "02", "61"]);
    assert_eq!(etat.espece_packee, vec![0x3039, 0x3032, 0x3631]);
    // Les colonnes suivent leur arbre : t10 est en (est 700 012,5 ; nord 6 500 987,5).
    assert_eq!((etat.x[0], etat.y[0]), (700_012.5, 6_500_987.5));
    assert_eq!(etat.vivant, vec![true, true, true]);
    etat.verifier().unwrap();
}

#[test]
fn le_numero_ne_depend_pas_de_l_ordre_de_lecture() {
    let a = vec![
        arbre("b", "09", 1.0, 1.0),
        arbre("a", "09", 2.0, 2.0),
        arbre("c", "09", 3.0, 3.0),
    ];
    let mut b = a.clone();
    b.reverse();
    let ea = EtatArbres::depuis_initiaux(a).unwrap();
    let eb = EtatArbres::depuis_initiaux(b).unwrap();
    assert_eq!(ea, eb);
}

#[test]
fn un_tree_id_en_double_ou_vide_est_refuse_code_2() {
    let double = EtatArbres::depuis_initiaux(vec![
        arbre("t1", "09", 0.0, 0.0),
        arbre("t1", "61", 1.0, 1.0),
    ])
    .unwrap_err();
    assert_eq!(double.code, CodeSortie::EntreeRefusee);
    assert!(double.message.contains("t1"));
    let vide = EtatArbres::depuis_initiaux(vec![arbre("", "09", 0.0, 0.0)]).unwrap_err();
    assert_eq!(vide.code_sortie(), 2);
    let essence = EtatArbres::depuis_initiaux(vec![arbre("t1", "hetre", 0.0, 0.0)]).unwrap_err();
    assert_eq!(essence.code_sortie(), 2);
}

#[test]
fn l_identite_ne_depend_que_de_la_position_cellule_annee_rang() {
    let a = identite(7, 2022, 3);
    assert_eq!(a, identite(7, 2022, 3));
    for autre in [identite(8, 2022, 3), identite(7, 2023, 3), identite(7, 2022, 4), identite(7, ANNEE_INITIALE, 3)] {
        assert_ne!(a, autre);
    }
    // Aucune collision sur 100 cellules x 30 ans x 20 rangs.
    let mut vues = std::collections::HashSet::new();
    for c in 0..100u64 {
        for annee in 1990..2020 {
            for r in 0..20u64 {
                assert!(vues.insert(identite(c, annee, r)));
            }
        }
    }
}

#[test]
fn les_initiaux_d_une_sous_grille_gardent_leur_identite_et_leur_ordre_relatif() {
    let mut a = arbre("t1", "09", 1.0, 1.0);
    a.cellule = 5;
    let mut b = arbre("t2", "09", 2.0, 2.0);
    b.cellule = 9;
    let mut c = arbre("t0", "09", 3.0, 3.0);
    c.cellule = 9;
    let tout = EtatArbres::depuis_initiaux(vec![b.clone(), a.clone(), c.clone()]).unwrap();
    let partie = EtatArbres::depuis_initiaux(vec![c, b]).unwrap();
    assert_eq!(tout.tree_id, vec!["t1", "t0", "t2"]);
    // Les arbres de la cellule 9 ont les mêmes identités, dans le même ordre, avec ou sans la cellule 5.
    assert_eq!(&tout.numero[1..], &partie.numero[..]);
    assert_eq!(&tout.tree_id[1..], &partie.tree_id[..]);
}

#[test]
fn les_recrues_s_ajoutent_sous_leur_identite_et_un_doublon_est_refuse_par_la_verification() {
    let mut etat = EtatArbres::depuis_initiaux(vec![arbre("t1", "09", 0.0, 0.0)]).unwrap();
    etat.ajouter(identite(7, 2022, 0), arbre("r7_2022_0", "09", 1.0, 1.0)).unwrap();
    etat.ajouter(identite(7, 2022, 1), arbre("r7_2022_1", "09", 2.0, 2.0)).unwrap();
    etat.ajouter(identite(8, 2022, 0), arbre("r8_2022_0", "61", 3.0, 3.0)).unwrap();
    assert_eq!(etat.len(), 4);
    etat.verifier().unwrap();
    etat.ajouter(identite(7, 2022, 0), arbre("r7_2022_9", "09", 0.0, 0.0)).unwrap();
    assert_eq!(etat.verifier().unwrap_err().code, CodeSortie::ErreurInterne);
}

#[test]
fn retirer_les_morts_garde_l_ordre_et_les_identites() {
    let mut etat = EtatArbres::depuis_initiaux(vec![
        arbre("a", "09", 1.0, 10.0),
        arbre("b", "61", 2.0, 20.0),
        arbre("c", "02", 3.0, 30.0),
        arbre("d", "09", 4.0, 40.0),
    ])
    .unwrap();
    etat.vivant[0] = false;
    etat.vivant[2] = false;
    etat.retirer_morts();
    assert_eq!(etat.tree_id, vec!["b", "d"]);
    assert_eq!(etat.numero, vec![identite(0, ANNEE_INITIALE, 1), identite(0, ANNEE_INITIALE, 3)]);
    assert_eq!(etat.x, vec![2.0, 4.0]);
    assert_eq!(etat.y, vec![20.0, 40.0]);
    assert_eq!(
        etat.espece_packee,
        vec![packer_essence("61").unwrap(), packer_essence("09").unwrap()]
    );
    etat.verifier().unwrap();
}

#[test]
fn des_colonnes_desaccordees_sont_le_code_1() {
    let mut etat = EtatArbres::depuis_initiaux(vec![arbre("a", "09", 1.0, 1.0)]).unwrap();
    etat.d130.push(12.0);
    assert_eq!(etat.verifier().unwrap_err().code_sortie(), 1);
}

#[test]
fn ajouter_beaucoup_d_arbres_reste_lineaire_et_occupe_ce_qui_est_reserve() {
    let mut etat = EtatArbres::vide();
    for rang in 0..100_000u64 {
        etat.ajouter(identite(0, 2022, rang), arbre(&format!("r{rang}"), "09", 0.0, 0.0))
            .unwrap();
    }
    assert_eq!(etat.len(), 100_000);
    // Croissance par doublement : au plus deux fois la place nécessaire.
    assert!(etat.x.capacity() < 2 * 100_000 + 16);
    assert!(etat.octets_occupes() > 100_000 * 57);
}

#[test]
fn une_reservation_impossible_est_le_code_4() {
    let mut etat = EtatArbres::vide();
    assert_eq!(etat.reserver(usize::MAX / 4).unwrap_err().code_sortie(), 4);
}
