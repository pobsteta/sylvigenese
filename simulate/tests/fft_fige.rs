//! Le chemin de la FFT est figé à la compilation (mission 094, avenant du 28/11/2026 à l'ADR 0006).
//!
//! `rustfft` choisit à l'exécution AVX+FMA, SSE4.1 ou NEON si ses options par défaut sont compilées, et
//! les semis diffèrent alors aux derniers chiffres d'un processeur à l'autre. `rustfft` **et** `realfft`
//! doivent donc être pris sans leurs options par défaut (sinon `realfft` remet celles de `rustfft`).
//! La preuve par les octets des sorties est dans `tests/m5/test_m5_fft_chemin_fige.py` ; ce test-ci
//! garde l'entrée : il échoue dès que l'une des deux lignes de `Cargo.toml` perd `default-features = false`
//! ou gagne une option de chemin vectoriel.

fn ligne_de(cargo_toml: &str, crate_: &str) -> String {
    cargo_toml
        .lines()
        .find(|l| l.starts_with(&format!("{crate_} =")))
        .unwrap_or_else(|| panic!("ligne de {crate_} absente de Cargo.toml"))
        .to_string()
}

#[test]
fn rustfft_et_realfft_sont_pris_sans_options_par_defaut() {
    let cargo_toml = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    for nom in ["rustfft", "realfft"] {
        let ligne = ligne_de(&cargo_toml, nom);
        assert!(
            ligne.contains("default-features = false"),
            "{nom} doit être pris sans options par défaut (avenant ADR 0006) : {ligne}"
        );
        for option in ["avx", "sse", "neon"] {
            assert!(
                !ligne.contains(option),
                "{nom} ne doit pas demander la feature {option} : {ligne}"
            );
        }
    }
}
