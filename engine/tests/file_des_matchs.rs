//! La file des matchs (`tools/file-des-matchs.py`) lit un journal de job avec
//! le `gh` qu'elle trouve, celui d'un runner comme celui d'un conteneur.
//!
//! **Pourquoi un test Rust pour un outil Python.** Le premier tour sur GitHub,
//! le 25 déc. 2026, a montré un `gh` plus récent que le nôtre : il refuse de
//! rendre un journal qui porte des séquences de terminal, sans une option que
//! d'autres versions ne connaissent pas. Les cas de
//! `tools/file-des-matchs-test.py` remplacent l'API ; aucun n'exécutait `gh`.
//! Ici, un vrai exécutable refuse comme celui des runners. Et la non-régression
//! d'un correctif se rejoue sur `engine/tests/`, que l'adaptateur du socle sait
//! juger, pas sur du Python.
#![cfg(unix)]
#![expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIT_UN_JOURNAL: &str = r#"
import importlib.util, sys
spec = importlib.util.spec_from_file_location("file_des_matchs", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(module.GitHub("theo/essai").call("actions/jobs/1/logs", raw=True))
"#;

/// Ce que l'outil lit d'un journal, `gh` étant ce script.
fn journal_lu(nom: &str, gh: &str) -> String {
    let dossier: PathBuf =
        std::env::temp_dir().join(format!("file-des-matchs-{nom}-{}", std::process::id()));
    fs::create_dir_all(&dossier).unwrap();
    let faux = dossier.join("gh");
    fs::write(&faux, gh).unwrap();
    fs::set_permissions(&faux, fs::Permissions::from_mode(0o755)).unwrap();

    let outil = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/file-des-matchs.py");
    let chemin = format!(
        "{}:{}",
        dossier.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let sortie = Command::new("python3")
        .args(["-B", "-c", LIT_UN_JOURNAL])
        .arg(outil)
        .env("PATH", chemin)
        .output()
        .unwrap();
    fs::remove_dir_all(&dossier).unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    )
}

#[test]
fn la_file_lit_un_journal_avec_le_gh_des_runners() {
    // Le refus est copié du run 51764271587.
    let lu = journal_lu(
        "runner",
        r#"#!/bin/sh
case "$*" in
  *--allow-escape-sequences*) echo "le journal" ;;
  *) echo "the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway" >&2; exit 1 ;;
esac
"#,
    );
    assert_eq!(lu.trim(), "le journal");
}

#[test]
fn la_file_lit_un_journal_avec_un_gh_qui_ignore_l_option() {
    let lu = journal_lu(
        "conteneur",
        r#"#!/bin/sh
case "$*" in
  *--allow-escape-sequences*) echo "unknown flag: --allow-escape-sequences" >&2; exit 1 ;;
  *) echo "le journal" ;;
esac
"#,
    );
    assert_eq!(lu.trim(), "le journal");
}
