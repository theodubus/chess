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

const CHARGE: &str = r#"
import importlib.util, sys
spec = importlib.util.spec_from_file_location("file_des_matchs", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
module.READ_AGAIN = 0
hub = module.GitHub("theo/essai")
"#;
const LIT_UN_JOURNAL: &str = r#"print(hub.call("actions/jobs/1/logs", raw=True))"#;

/// Ce que l'outil imprime de `demande`, `gh` étant ce script. Le script trouve
/// dans `$ICI` un dossier à lui.
fn reponse(nom: &str, gh: &str, demande: &str) -> String {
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
        .args(["-B", "-c", &format!("{CHARGE}{demande}")])
        .arg(outil)
        .env("PATH", chemin)
        .env("ICI", &dossier)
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
    let lu = reponse(
        "runner",
        r#"#!/bin/sh
case "$*" in
  *--allow-escape-sequences*) echo "le journal" ;;
  *) echo "the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway" >&2; exit 1 ;;
esac
"#,
        LIT_UN_JOURNAL,
    );
    assert_eq!(lu.trim(), "le journal");
}

#[test]
fn la_file_lit_un_journal_avec_un_gh_qui_ignore_l_option() {
    let lu = reponse(
        "conteneur",
        r#"#!/bin/sh
case "$*" in
  *--allow-escape-sequences*) echo "unknown flag: --allow-escape-sequences" >&2; exit 1 ;;
  *) echo "le journal" ;;
esac
"#,
        LIT_UN_JOURNAL,
    );
    assert_eq!(lu.trim(), "le journal");
}

#[test]
fn la_file_relit_une_liste_qui_a_bouge_pendant_la_lecture() {
    // Le run 51781380016 : 19 runs lus sur 20 annoncés, un run ayant changé
    // d'état entre le compte et la liste. Le tour entier était perdu.
    let lus = reponse(
        "liste",
        r#"#!/bin/sh
if [ -e "$ICI/lue" ]; then
  echo '{"total_count": 1, "workflow_runs": [{"id": 1}]}'
else
  touch "$ICI/lue"
  echo '{"total_count": 2, "workflow_runs": [{"id": 1}]}'
fi
"#,
        r#"print(len(hub.pages("actions/runs?status=in_progress", "workflow_runs")))"#,
    );
    assert_eq!(lus.trim(), "1");
}
