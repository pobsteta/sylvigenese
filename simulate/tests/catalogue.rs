//! Preuve d'invariance du catalogue de dalles (mission 210, étape 7 ; plan §6 ; ADR 0006 de nemetonplateforme).
//!
//! Un calcul d'un seul tenant et deux découpages (dalles de 16 et de 24 cellules, qui ne divisent pas la grille de
//! 50 × 50) donnent : les mêmes entiers à l'octet près (motif des zéros de la règle |Q|,
//! état entier après 5 années de dynamique itérée), et des réels (champ reçu par la FFT) égaux à 1e-11 du maximum.
//! La dynamique itérée (5 ans, K = 3) reproduit le couplage du niveau des cohortes : champ de graines tiré de
//! l'état, convolution, règle |Q| au maximum de toute la grille, nouvel état.

use simulate::catalogue::{
    cle_de_reprise, cote_de_dalle, est_fait, marquer_fait, maximum_absolu, supprimer_annee_precedente,
    verifier_disque, convoluer_par_dalles, Decoupage, DISQUE_LIBRE_MINIMAL_OCTETS, TOLERANCE_FFT,
};
use simulate::dispersion::{mettre_a_zero, noyau_exponentiel_puissance, PlanDispersion};

const LARGEUR: usize = 50;
const HAUTEUR: usize = 50;
const K: usize = 3;
const ANNEES: usize = 5;
const SEUIL: f64 = 1e-9;

/// Un état de départ fixe : des semenciers épars (entiers dans 0..4), sans hasard du système.
fn etat_initial() -> Vec<f64> {
    let mut z: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..LARGEUR * HAUTEUR)
        .map(|_| {
            z = z.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u = (z >> 33) % 100;
            if u < 12 {
                (u % 4 + 1) as f64
            } else {
                0.0
            }
        })
        .collect()
}

/// Seuil d'occupation : une cellule est « occupée » si son état dépasse ce seuil (l'observable entière).
const OCCUPATION: f64 = 2.0;

/// Ce que rend la dynamique : l'état réel final, les motifs entiers (zéros de la règle |Q|, occupation) de chaque
/// année, la marge la plus faible aux deux seuils, et le nombre total de valeurs mises à zéro.
struct Trajectoire {
    etat: Vec<f64>,
    zeros: Vec<Vec<bool>>,
    occupees: Vec<Vec<bool>>,
    marge_min: f64,
    mises_a_zero: u64,
}

/// 5 années : champ de graines tiré de l'état (plafonné), convolution (`convoluer`, qui rend aussi le maximum de la
/// grille), règle |Q| au maximum de toute la grille, état ← 0,9 × état + arrivées.
fn dynamique<F>(convoluer: F) -> Trajectoire
where
    F: Fn(&[f64]) -> (Vec<f64>, f64),
{
    let mut etat = etat_initial();
    let mut t = Trajectoire {
        etat: Vec::new(),
        zeros: Vec::new(),
        occupees: Vec::new(),
        marge_min: f64::INFINITY,
        mises_a_zero: 0,
    };
    for _ in 0..ANNEES {
        let champ: Vec<f64> = etat.iter().map(|x| x.min(4.0)).collect();
        let (mut arrivees, maximum) = convoluer(&champ);
        let seuil = SEUIL * maximum;
        for v in arrivees.iter_mut() {
            if *v != 0.0 {
                t.marge_min = t.marge_min.min(((v.abs() - seuil) / seuil).abs());
            }
            if *v != 0.0 && v.abs() < seuil {
                *v = 0.0;
                t.mises_a_zero += 1;
            }
        }
        t.zeros.push(arrivees.iter().map(|v| *v == 0.0).collect());
        for (x, a) in etat.iter_mut().zip(arrivees.iter()) {
            *x = *x * 0.9 + *a;
            t.marge_min = t.marge_min.min((*x - OCCUPATION).abs());
        }
        t.occupees.push(etat.iter().map(|x| *x > OCCUPATION).collect());
    }
    t.etat = etat;
    t
}

fn noyau() -> simulate::dispersion::Noyau {
    noyau_exponentiel_puissance(30.0, 1.0, 20.0, K).expect("noyau")
}

#[test]
fn le_champ_recu_par_dalles_egale_celui_d_un_seul_tenant_a_1e_11_du_maximum() {
    let noyau = noyau();
    let champ: Vec<f64> = etat_initial();
    let plan = PlanDispersion::nouveau(LARGEUR, HAUTEUR, K).unwrap();
    let entier = plan.convoluer(&champ, &plan.spectre(&noyau).unwrap()).unwrap();
    let maximum = entier.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    assert!(maximum > 0.0);
    for cote in [16, 24] {
        let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, cote, K).unwrap();
        let (par_dalles, maxima) = convoluer_par_dalles(&champ, &decoupage, &noyau).unwrap();
        let ecart = entier
            .iter()
            .zip(par_dalles.iter())
            .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        assert!(
            ecart <= TOLERANCE_FFT * maximum,
            "côté {cote} : écart {ecart:e} au-delà de {:e}",
            TOLERANCE_FFT * maximum
        );
        // Le maximum des maxima des dalles est le maximum de la grille (à la même tolérance).
        assert!((maximum_absolu(&maxima) - maximum).abs() <= TOLERANCE_FFT * maximum);
    }
}

#[test]
fn le_decoupage_couvre_la_grille_une_fois_et_ne_divise_pas_50_en_16_ni_en_24() {
    for cote in [16, 24] {
        let d = Decoupage::nouveau(LARGEUR, HAUTEUR, cote, K).unwrap();
        let mut vu = vec![0u8; LARGEUR * HAUTEUR];
        for dalle in d.dalles() {
            for l in dalle.ligne..dalle.ligne + dalle.hauteur {
                for c in dalle.colonne..dalle.colonne + dalle.largeur {
                    vu[l * LARGEUR + c] += 1;
                }
            }
            let f = d.fenetre(&dalle);
            assert!(f.ligne <= dalle.ligne && f.colonne <= dalle.colonne);
            assert!(f.ligne + f.hauteur >= dalle.ligne + dalle.hauteur && f.ligne + f.hauteur <= HAUTEUR);
            assert!(f.colonne + f.largeur >= dalle.colonne + dalle.largeur && f.colonne + f.largeur <= LARGEUR);
        }
        assert!(vu.iter().all(|n| *n == 1), "côté {cote} : une cellule hors dalle ou en double");
        assert_ne!(LARGEUR % cote, 0);
    }
}

#[test]
fn cinq_annees_de_dynamique_donnent_les_memes_entiers_d_un_seul_tenant_et_par_deux_decoupages() {
    let noyau = noyau();
    let plan = PlanDispersion::nouveau(LARGEUR, HAUTEUR, K).unwrap();
    let spectre = plan.spectre(&noyau).unwrap();
    let reference = dynamique(|champ| {
        let recu = plan.convoluer(champ, &spectre).unwrap();
        let maximum = recu.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        (recu, maximum)
    });
    // Risque nommé (plan §6) : aucune valeur ne frôle un seuil entier (règle |Q|, occupation) à moins de 1e-9.
    assert!(
        reference.marge_min > 1e-9,
        "marge aux seuils : {:e} ; changer la graine d'essai, jamais la tolérance",
        reference.marge_min
    );
    assert!(reference.mises_a_zero > 0, "aucune valeur sous le seuil : épreuve sans objet");
    assert!(reference.occupees.iter().any(|o| o.iter().any(|x| *x) && o.iter().any(|x| !*x)), "occupation sans objet");
    let maximum = reference.etat.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for cote in [16, 24] {
        let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, cote, K).unwrap();
        let t = dynamique(|champ| {
            let (recu, maxima) = convoluer_par_dalles(champ, &decoupage, &noyau).unwrap();
            (recu, maximum_absolu(&maxima))
        });
        // Entiers (motifs de zéros et d'occupation de chaque année) : identiques.
        assert_eq!(t.zeros, reference.zeros, "côté {cote} : motif des zéros");
        assert_eq!(t.occupees, reference.occupees, "côté {cote} : occupation");
        // Le NOMBRE de valeurs mises à zéro (diagnostic `valeurs_mises_a_zero`) n'est pas un invariant : il compte
        // le bruit de la FFT là où la valeur exacte est nulle (un autre bruit selon la taille du tableau).
        // Réels : état final à 1e-11 du maximum.
        let ecart = t
            .etat
            .iter()
            .zip(reference.etat.iter())
            .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        assert!(ecart <= TOLERANCE_FFT * maximum, "côté {cote} : écart {ecart:e}");
    }
}

#[test]
fn la_regle_q_de_dispersion_donne_le_meme_motif_de_zeros_avec_le_maximum_de_la_grille() {
    let noyau = noyau();
    let champ = etat_initial();
    let plan = PlanDispersion::nouveau(LARGEUR, HAUTEUR, K).unwrap();
    let mut entier = plan.convoluer(&champ, &plan.spectre(&noyau).unwrap()).unwrap();
    mettre_a_zero(&mut entier, SEUIL, "essai").unwrap();
    let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, 16, K).unwrap();
    let (mut par_dalles, _) = convoluer_par_dalles(&champ, &decoupage, &noyau).unwrap();
    mettre_a_zero(&mut par_dalles, SEUIL, "essai").unwrap();
    // Même motif de zéros (le nombre mis à zéro compte du bruit de FFT et peut différer, voir plus haut).
    let motif = |v: &[f64]| v.iter().map(|x| *x == 0.0).collect::<Vec<bool>>();
    assert_eq!(motif(&entier), motif(&par_dalles));
}

#[test]
fn le_cote_de_dalle_vient_du_plafond_de_memoire_par_multiples_de_512() {
    // C20 : K = 10, 4 fils, 38 % de forêt ; plafond de 8 Go → 2 048 (6,6 Go à 4 dalles) ; 12 Go → 2 560.
    assert_eq!(cote_de_dalle(8_000_000_000, 4, 10, 0.38).unwrap(), 2048);
    assert_eq!(cote_de_dalle(12_000_000_000, 4, 10, 0.38).unwrap(), 2560);
    assert_eq!(cote_de_dalle(8_000_000_000, 4, 10, 0.38).unwrap() % 512, 0);
    // Plafond trop bas : code 4, rien de contourné.
    let e = cote_de_dalle(100_000_000, 4, 10, 0.38).unwrap_err();
    assert_eq!(e.code_sortie(), 4, "{}", e.message);
}

#[test]
fn le_disque_sous_60_go_est_refuse_avec_un_message_clair() {
    assert!(verifier_disque(DISQUE_LIBRE_MINIMAL_OCTETS).is_ok());
    let e = verifier_disque(DISQUE_LIBRE_MINIMAL_OCTETS - 1).unwrap_err();
    assert_eq!(e.code_sortie(), 4);
    assert!(e.message.contains("60 Go") && e.message.contains("rien n'est lancé"), "{}", e.message);
}

#[test]
fn la_cle_de_reprise_change_avec_les_parametres_la_version_les_entrees_ou_la_dalle() {
    let base = cle_de_reprise("p", "2026.12.3", "e", 2048);
    assert_eq!(base, cle_de_reprise("p", "2026.12.3", "e", 2048));
    assert_ne!(base, cle_de_reprise("p2", "2026.12.3", "e", 2048));
    assert_ne!(base, cle_de_reprise("p", "2026.12.4", "e", 2048));
    assert_ne!(base, cle_de_reprise("p", "2026.12.3", "e2", 2048));
    assert_ne!(base, cle_de_reprise("p", "2026.12.3", "e", 1024));
}

fn dossier_temporaire(nom: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("simulate-catalogue-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn la_reprise_ne_saute_qu_une_dalle_finie_avec_la_meme_cle() {
    let racine = dossier_temporaire("reprise");
    let dalle = racine.join("tuiles/2030/0_0");
    let cle = cle_de_reprise("p", "v", "e", 512);
    assert!(!est_fait(&dalle, &cle), "pas de marqueur : à calculer");
    marquer_fait(&dalle, &cle).unwrap();
    assert!(est_fait(&dalle, &cle), "marqueur, même clé : sautée");
    assert!(
        !est_fait(&dalle, &cle_de_reprise("p changé", "v", "e", 512)),
        "paramètres changés : recalculée"
    );
    assert!(
        !est_fait(&dalle, &cle_de_reprise("p", "v nouvelle", "e", 512)),
        "version du code changée : recalculée"
    );
    let _ = std::fs::remove_dir_all(&racine);
}

#[test]
fn l_annee_precedente_n_est_supprimee_que_si_l_annee_suivante_est_complete() {
    let racine = dossier_temporaire("suppression");
    let cle = cle_de_reprise("p", "v", "e", 512);
    let t_moins_1 = racine.join("tuiles/2029");
    std::fs::create_dir_all(t_moins_1.join("0_0")).unwrap();
    std::fs::write(t_moins_1.join("0_0/etat.bin"), b"x").unwrap();
    let suivantes = [racine.join("tuiles/2031/0_0"), racine.join("tuiles/2031/0_1")];
    marquer_fait(&suivantes[0], &cle).unwrap();
    // Une dalle de t + 1 manque : rien n'est effacé.
    assert_eq!(supprimer_annee_precedente(&t_moins_1, &suivantes, &cle).unwrap(), 0);
    assert!(t_moins_1.exists());
    marquer_fait(&suivantes[1], &cle).unwrap();
    assert_eq!(supprimer_annee_precedente(&t_moins_1, &suivantes, &cle).unwrap(), 1);
    assert!(!t_moins_1.exists());
    let _ = std::fs::remove_dir_all(&racine);
}

// ------------------------------------------------------------------ l'ordonnanceur hors mémoire (état des dalles sur disque)

use simulate::catalogue::{avancer_une_annee, ecrire_dalle, lire_dalle};

/// Écrit l'état d'un seul tenant en dalles sur disque pour l'année `annee`.
fn ecrire_etat(racine: &std::path::Path, annee: i32, decoupage: &Decoupage, etat: &[f64], cle: &str) {
    for dalle in decoupage.dalles() {
        let mut valeurs = Vec::new();
        for ligne in dalle.ligne..dalle.ligne + dalle.hauteur {
            for colonne in dalle.colonne..dalle.colonne + dalle.largeur {
                valeurs.push(etat[ligne * LARGEUR + colonne]);
            }
        }
        ecrire_dalle(racine, annee, &dalle, &valeurs, cle).unwrap();
    }
}

/// Relit l'état d'une année, dalle par dalle, en un seul tenant.
fn lire_etat(racine: &std::path::Path, annee: i32, decoupage: &Decoupage, cle: &str) -> Vec<f64> {
    let mut etat = vec![0.0; LARGEUR * HAUTEUR];
    for dalle in decoupage.dalles() {
        let valeurs = lire_dalle(racine, annee, &dalle, cle).unwrap();
        for ligne in 0..dalle.hauteur {
            for colonne in 0..dalle.largeur {
                etat[(dalle.ligne + ligne) * LARGEUR + dalle.colonne + colonne] = valeurs[ligne * dalle.largeur + colonne];
            }
        }
    }
    etat
}

#[test]
fn cinq_annees_hors_memoire_redonnent_le_calcul_d_un_seul_tenant_et_ne_gardent_que_deux_annees() {
    let noyau = noyau();
    let plan = PlanDispersion::nouveau(LARGEUR, HAUTEUR, K).unwrap();
    let spectre = plan.spectre(&noyau).unwrap();
    let reference = dynamique(|champ| {
        let recu = plan.convoluer(champ, &spectre).unwrap();
        let maximum = recu.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        (recu, maximum)
    });
    let maximum = reference.etat.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let champ = |x: f64| x.min(4.0);
    let mise_a_jour = |x: f64, a: f64| x * 0.9 + a;
    for cote in [16, 24] {
        let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, cote, K).unwrap();
        let racine = dossier_temporaire(&format!("hors-memoire-{cote}"));
        let cle = cle_de_reprise("p", "v", "e", cote);
        ecrire_etat(&racine, 2022, &decoupage, &etat_initial(), &cle);
        for annee in 2022..2022 + ANNEES as i32 {
            avancer_une_annee(&racine, annee, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
        }
        let fin = 2022 + ANNEES as i32;
        let etat = lire_etat(&racine, fin, &decoupage, &cle);
        let ecart = etat
            .iter()
            .zip(reference.etat.iter())
            .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        assert!(ecart <= TOLERANCE_FFT * maximum, "côté {cote} : écart {ecart:e}");
        // Deux années à la fois : t − 1 est supprimée quand t + 1 est complète ; ne restent que les deux dernières.
        let mut restantes: Vec<String> = std::fs::read_dir(&racine)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        restantes.sort();
        assert_eq!(restantes, vec![(fin - 1).to_string(), fin.to_string()], "côté {cote}");
        let _ = std::fs::remove_dir_all(&racine);
    }
}

#[test]
fn une_reprise_apres_coupure_donne_le_meme_etat_et_une_autre_cle_est_refusee() {
    let noyau = noyau();
    let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, 16, K).unwrap();
    let champ = |x: f64| x.min(4.0);
    let mise_a_jour = |x: f64, a: f64| x * 0.9 + a;
    let cle = cle_de_reprise("p", "v", "e", 16);
    // Calcul continu de 3 ans.
    let continu = dossier_temporaire("reprise-continu");
    ecrire_etat(&continu, 2022, &decoupage, &etat_initial(), &cle);
    for annee in 2022..2025 {
        avancer_une_annee(&continu, annee, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    }
    // Calcul coupé : 1 an, puis une dalle de l'année suivante perdue (coupure en cours d'écriture), puis reprise.
    let coupe = dossier_temporaire("reprise-coupe");
    ecrire_etat(&coupe, 2022, &decoupage, &etat_initial(), &cle);
    avancer_une_annee(&coupe, 2022, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    avancer_une_annee(&coupe, 2023, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    let perdue = simulate::catalogue::dossier_de_dalle(&coupe, 2024, &decoupage.dalles()[1]);
    std::fs::remove_file(perdue.join(".done")).unwrap();
    avancer_une_annee(&coupe, 2023, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    avancer_une_annee(&coupe, 2024, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    assert_eq!(lire_etat(&coupe, 2025, &decoupage, &cle), lire_etat(&continu, 2025, &decoupage, &cle));
    // Une autre clé (paramètres changés) : l'état n'est pas relu.
    let autre = cle_de_reprise("p changé", "v", "e", 16);
    assert!(lire_dalle(&coupe, 2025, &decoupage.dalles()[0], &autre).is_err());
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}

#[test]
fn une_coupure_pendant_la_reecriture_d_une_dalle_ne_la_laisse_pas_passer_pour_finie_et_la_reprise_ne_bloque_pas() {
    let noyau = noyau();
    let decoupage = Decoupage::nouveau(LARGEUR, HAUTEUR, 16, K).unwrap();
    let champ = |x: f64| x.min(4.0);
    let mise_a_jour = |x: f64, a: f64| x * 0.9 + a;
    let cle = cle_de_reprise("p", "v", "e", 16);
    let continu = dossier_temporaire("coupure-continu");
    ecrire_etat(&continu, 2022, &decoupage, &etat_initial(), &cle);
    for annee in 2022..2024 {
        avancer_une_annee(&continu, annee, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    }
    let coupe = dossier_temporaire("coupure-coupe");
    ecrire_etat(&coupe, 2022, &decoupage, &etat_initial(), &cle);
    avancer_une_annee(&coupe, 2022, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    // 2023 est écrite et complète. On force la réécriture de 2024 : une dalle de 2024 est finie, mais l'écriture de son
    // fichier temporaire échouera (un dossier tient la place du `.tmp`), comme une coupure en plein milieu.
    avancer_une_annee(&coupe, 2023, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    let dalles = decoupage.dalles();
    let victime = simulate::catalogue::dossier_de_dalle(&coupe, 2024, &dalles[1]);
    std::fs::remove_file(simulate::catalogue::dossier_de_dalle(&coupe, 2024, &dalles[0]).join(".done")).unwrap();
    std::fs::create_dir_all(victime.join("etat.bin.tmp")).unwrap();
    let erreur = avancer_une_annee(&coupe, 2023, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour);
    assert!(erreur.is_err(), "l'écriture bloquée doit échouer");
    // La dalle dont la réécriture a été coupée n'est PAS finie (son .done a été retiré avant d'écrire).
    assert!(!est_fait(&victime, &cle), "une dalle en cours de réécriture ne doit pas passer pour finie");
    // La coupure laisse aussi un état tronqué et un temporaire à moitié écrit ; la reprise les remplace.
    std::fs::remove_dir_all(victime.join("etat.bin.tmp")).unwrap();
    std::fs::write(victime.join("etat.bin"), [1u8, 2, 3]).unwrap();
    std::fs::write(victime.join("arrivees.bin.tmp"), [9u8; 5]).unwrap();
    avancer_une_annee(&coupe, 2023, &decoupage, &noyau, SEUIL, &cle, &champ, &mise_a_jour).unwrap();
    assert_eq!(lire_etat(&coupe, 2024, &decoupage, &cle), lire_etat(&continu, 2024, &decoupage, &cle));
    let _ = std::fs::remove_dir_all(&continu);
    let _ = std::fs::remove_dir_all(&coupe);
}
