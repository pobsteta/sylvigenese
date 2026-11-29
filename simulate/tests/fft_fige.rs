//! Le chemin de la FFT est figé à la compilation (mission 094, avenant du 28/11/2026 à l'ADR 0006).
//!
//! `rustfft` choisit à l'exécution AVX+FMA, SSE4.1 ou NEON si ses options par défaut sont compilées, et
//! les semis diffèrent alors aux derniers chiffres d'un processeur à l'autre. `rustfft` **et** `realfft`
//! doivent donc être pris sans leurs options par défaut (sinon `realfft` remet celles de `rustfft`).
//! La preuve par les octets des sorties est dans `tests/m5/test_m5_fft_chemin_fige.py` ; ce test-ci
//! garde l'entrée : il échoue dès que l'une des deux lignes de `Cargo.toml` perd `default-features = false`
//! ou gagne une option de chemin vectoriel.
//!
//! Le second test regarde les options **réellement résolues** (`cargo tree -e features -i <crate>`), car une
//! autre dépendance peut remettre `avx`, `sse` ou `neon` par unification sans que `Cargo.toml` le dise. Il appelle
//! cargo (variable `CARGO`, `--offline --locked`) : sans réseau, il n'a besoin que du registre déjà en cache, ce que
//! la compilation des tests a déjà exigé. Si cargo échoue, le test échoue (aucune garde silencieuse).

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

/// Options résolues de `crate_` : les lignes `crate_ feature "x"` de `cargo tree -e features -i crate_`.
fn options_resolues(crate_: &str) -> Vec<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let sortie = std::process::Command::new(cargo)
        .args(["tree", "--offline", "--locked", "-e", "features", "-i", crate_])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|e| panic!("cargo tree n'a pas pu être lancé : {e}"));
    assert!(
        sortie.status.success(),
        "cargo tree -i {crate_} a échoué : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let texte = String::from_utf8_lossy(&sortie.stdout).into_owned();
    assert!(
        texte.lines().next().is_some_and(|l| l.starts_with(crate_)),
        "sortie inattendue de cargo tree pour {crate_} : {texte}"
    );
    let motif = format!("{crate_} feature \"");
    texte
        .lines()
        .filter_map(|l| l.find(&motif).map(|i| l[i + motif.len()..].split('"').next().unwrap_or("").to_string()))
        .collect()
}

#[test]
fn aucune_option_vectorielle_n_est_resolue() {
    for nom in ["rustfft", "realfft"] {
        let options = options_resolues(nom);
        for option in &options {
            for interdite in ["avx", "sse", "neon"] {
                assert!(
                    !option.contains(interdite),
                    "{nom} est résolu avec l'option « {option} » (venue de Cargo.toml ou d'une autre dépendance) ; \
                     options résolues : {options:?}"
                );
            }
        }
    }
}
