//! Tests d'intégration du protocole : le binaire est réellement lancé et
//! piloté en texte, comme le ferait Cute Chess.
//!
//! Ces tests visent le critère de fin de l'étape C7 — « l'interface lance le
//! binaire et il joue sans jamais être disqualifié » — et verrouillent les
//! deux pièges connus : la conversion du roque et le tampon de sortie.

#![expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]

use std::io::Write;
use std::process::{Command, Stdio};

/// Envoie un script de commandes au binaire et rend toute sa sortie.
///
/// Le script est écrit d'un bloc puis stdin est fermé : le moteur consomme les
/// commandes dans l'ordre, et `quit` garantit la terminaison même si une
/// recherche est en cours.
fn drive(script: &[&str]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_shallowred"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    {
        let mut stdin = child.stdin.take().unwrap();
        for line in script {
            writeln!(stdin, "{line}").unwrap();
        }
        writeln!(stdin, "quit").unwrap();
    }

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "le moteur s'est terminé en erreur");
    String::from_utf8(output.stdout).unwrap()
}

fn count(haystack: &str, needle: &str) -> usize {
    haystack.lines().filter(|l| l.starts_with(needle)).count()
}

#[test]
fn la_poignee_de_main_est_conforme() {
    let out = drive(&["uci", "isready"]);
    assert!(out.contains("id name "), "{out}");
    assert!(out.contains("id author "), "{out}");
    assert!(out.contains("uciok"), "{out}");
    assert!(out.contains("readyok"), "{out}");
    // `uciok` doit précéder `readyok` : l'interface attend l'un puis l'autre.
    assert!(out.find("uciok") < out.find("readyok"), "{out}");
}

#[test]
fn go_rend_exactement_un_bestmove() {
    let out = drive(&[
        "uci",
        "isready",
        "position startpos",
        "go wtime 1000 btime 1000",
    ]);
    assert_eq!(count(&out, "bestmove"), 1, "{out}");
}

#[test]
fn le_coup_rendu_est_legal_apres_une_sequence() {
    let out = drive(&[
        "position startpos moves e2e4 e7e5 g1f3 b8c6 f1b5",
        "go movetime 10",
    ]);
    let best = out
        .lines()
        .find_map(|l| l.strip_prefix("bestmove "))
        .unwrap()
        .trim()
        .to_owned();

    // Le coup doit figurer parmi les coups légaux de la position,
    // en notation UCI.
    let mut board: cozy_chess::Board = cozy_chess::Board::default();
    for token in ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"] {
        let mv = cozy_chess::util::parse_uci_move(&board, token).unwrap();
        board.play_unchecked(mv);
    }
    let mut legal = Vec::new();
    board.generate_moves(|moves| {
        for mv in moves {
            legal.push(cozy_chess::util::display_uci_move(&board, mv).to_string());
        }
        false
    });
    assert!(legal.contains(&best), "coup illégal rendu : {best}\n{out}");
}

#[test]
fn le_roque_est_converti_dans_les_deux_sens() {
    // Entrée : `e1g1` en notation UCI doit être accepté, alors que cozy-chess
    // encode le roque en roi-prend-tour (`e1h1`).
    let entree = drive(&[
        "position fen r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1 moves e1g1",
        "go movetime 10",
    ]);
    assert!(
        !entree.contains("info string"),
        "roque UCI refusé :\n{entree}"
    );
    assert_eq!(count(&entree, "bestmove"), 1, "{entree}");

    // Sortie : les coups annoncés doivent être en notation UCI, pas en interne.
    let sortie = drive(&[
        "position fen r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        "go perft 1",
    ]);
    assert!(
        sortie.contains("e1g1:"),
        "petit roque mal affiché :\n{sortie}"
    );
    assert!(
        sortie.contains("e1c1:"),
        "grand roque mal affiché :\n{sortie}"
    );
    assert!(
        !sortie.contains("e1h1:"),
        "notation interne fuitée :\n{sortie}"
    );
    assert!(
        !sortie.contains("e1a1:"),
        "notation interne fuitée :\n{sortie}"
    );
    assert!(sortie.contains("Nodes searched: 26"), "{sortie}");
}

#[test]
fn stop_interrompt_une_recherche_infinie() {
    let out = drive(&["position startpos", "go infinite", "stop", "isready"]);
    assert_eq!(count(&out, "bestmove"), 1, "{out}");
    assert!(out.contains("readyok"), "{out}");
}

#[test]
fn une_position_matee_rend_le_coup_nul() {
    let out = drive(&[
        "position fen r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4",
        "go movetime 10",
    ]);
    assert!(out.contains("bestmove 0000"), "{out}");
}

#[test]
fn une_commande_inconnue_est_ignoree_sans_casser_la_session() {
    let out = drive(&["cette commande n'existe pas", "uci", "isready"]);
    assert!(out.contains("uciok"), "{out}");
    assert!(out.contains("readyok"), "{out}");
}

#[test]
fn un_coup_illegal_est_signale_et_la_position_ignoree() {
    let out = drive(&["position startpos moves e2e4 e7e9", "isready"]);
    assert!(out.contains("info string"), "{out}");
    assert!(out.contains("readyok"), "la session doit survivre : {out}");
}

#[test]
fn deux_recherches_identiques_rendent_le_meme_coup() {
    let script = ["position startpos moves d2d4 d7d5", "go movetime 10"];
    let a = drive(&script);
    let b = drive(&script);
    let best = |out: &str| {
        out.lines()
            .find_map(|l| l.strip_prefix("bestmove "))
            .unwrap()
            .trim()
            .to_owned()
    };
    assert_eq!(best(&a), best(&b), "la recherche doit être déterministe");
}

#[test]
fn ucinewgame_remet_la_position_initiale() {
    let out = drive(&["position startpos moves e2e4", "ucinewgame", "d"]);
    assert!(
        out.contains("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
        "{out}"
    );
}

#[test]
fn loption_hash_est_annoncee_et_acceptee() {
    let out = drive(&[
        "uci",
        "setoption name Hash value 4",
        "position startpos",
        "go depth 4",
    ]);
    assert!(out.contains("option name Hash type spin"), "{out}");
    assert_eq!(count(&out, "bestmove"), 1, "{out}");
    assert!(!out.contains("info string"), "{out}");
}

#[test]
fn bench_est_accessible_depuis_la_boucle_uci() {
    // Le bras `bench` de `handle` pouvait être supprimé sans qu'un test
    // bronche : aucun ne le traversait. C'est pourtant la commande qui sert de
    // détecteur de régression de performance.
    let out = drive(&["bench 2"]);
    assert!(out.contains("Total nodes"), "{out}");
    assert!(out.contains("Nodes/second"), "{out}");
}

#[test]
fn une_option_inconnue_ne_casse_pas_la_session() {
    let out = drive(&["setoption name Inexistante value 3", "isready"]);
    assert!(out.contains("readyok"), "{out}");
}

#[test]
fn ucinewgame_vide_la_table_sans_casser_la_recherche() {
    let out = drive(&[
        "position startpos",
        "go depth 5",
        "ucinewgame",
        "position startpos moves d2d4",
        "go depth 5",
    ]);
    assert_eq!(count(&out, "bestmove"), 2, "{out}");
}

#[test]
fn go_perft_reproduit_les_valeurs_de_reference() {
    let out = drive(&["position startpos", "go perft 4"]);
    assert!(out.contains("Nodes searched: 197281"), "{out}");
}

/// La sous-commande `bench` de la ligne de commande.
///
/// Trouvée par balayage de mutation : supprimer entièrement le bras
/// `Some("bench")` de `main` ne faisait tomber aucun test. Le binaire serait
/// alors parti en boucle UCI en lisant « bench » comme une commande inconnue,
/// et `tools/verify.sh` comme la CI auraient mesuré autre chose que ce qu'ils
/// croient — le bench est la mesure de référence du projet.
///
/// Distinct de `bench_est_accessible_depuis_la_boucle_uci`, qui vise la
/// commande UCI et non l'argument de ligne de commande : ce sont deux chemins
/// d'entrée différents vers la même charge de travail.
#[test]
fn bench_est_accessible_en_ligne_de_commande() {
    let output = Command::new(env!("CARGO_BIN_EXE_shallowred"))
        .arg("bench")
        .arg("1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .unwrap();

    assert!(output.status.success(), "`bench` doit rendre un code nul");
    let texte = String::from_utf8(output.stdout).unwrap();
    assert!(
        texte.contains("Nodes/second"),
        "`bench` doit imprimer son récapitulatif, sortie obtenue :\n{texte}"
    );
    assert!(
        !texte.contains("uciok"),
        "`bench` ne doit pas basculer dans la boucle UCI"
    );
}

#[test]
fn evalfile_et_eval_de_bout_en_bout() {
    // Un réseau nul partout sauf ses biais de sortie, `QA × QB` chacun : il
    // évalue toute position vivante à exactement 400 centièmes, du point de
    // vue du trait, quel que soit le seau de sortie que la position choisit —
    // un calcul qu'on sait faire à la main. Le fichier suit l'architecture
    // du binaire, celle qu'`EvalFile` charge : la couche cachée, un bloc de
    // 768 entrées par seau de roi, ses biais, 2 × HIDDEN poids par seau de
    // sortie, puis un biais par seau, qui ferment le fichier.
    use shallowred::nnue::{ARCH, FILE_BYTES, HIDDEN, INPUTS};
    let mut octets = vec![0u8; FILE_BYTES];
    let biais = INPUTS * ARCH.input_buckets() * HIDDEN + HIDDEN + ARCH.output_buckets * 2 * HIDDEN;
    for seau in 0..ARCH.output_buckets {
        let at = 2 * (biais + seau);
        octets[at..at + 2].copy_from_slice(&16_320i16.to_le_bytes());
    }
    let chemin = std::env::temp_dir().join(format!("shallowred-eval {}.bin", std::process::id()));
    std::fs::write(&chemin, &octets).unwrap();
    let charger = format!("setoption name EvalFile value {}", chemin.display());

    let out = drive(&[
        "eval",
        "setoption name EvalFile value <none>",
        "eval",
        &charger,
        "eval",
        "go depth 3",
        "isready",
        "position fen 8/8/4k3/8/8/2BK4/8/8 w - - 0 1",
        "eval",
        "setoption name EvalFile value <empty>",
        "position startpos",
        "eval",
        "isready",
    ]);
    let _ = std::fs::remove_file(&chemin);

    let evals: Vec<&str> = out
        .lines()
        .filter(|l| l.starts_with("info string évaluation statique"))
        .collect();
    assert_eq!(evals.len(), 5, "{out}");
    assert!(
        evals[0].ends_with("(réseau)"),
        "le réseau embarqué par défaut : {out}"
    );
    assert!(
        out.contains("info string EvalFile : évaluation faite main")
            && evals[1].ends_with("(faite main)"),
        "{out}"
    );
    assert!(
        out.contains("info string EvalFile : réseau chargé"),
        "{out}"
    );
    assert!(
        evals[2].contains(" 400 cp") && evals[2].ends_with("(réseau)"),
        "{out}"
    );
    assert_eq!(count(&out, "bestmove"), 1, "{out}");
    assert!(
        evals[3].contains(" 0 cp") && evals[3].ends_with("(réseau)"),
        "une position morte vaut zéro, réseau ou non : {out}"
    );
    assert!(
        out.contains("info string EvalFile : réseau embarqué"),
        "{out}"
    );
    assert_eq!(evals[4], evals[0], "le retour au défaut est complet");
}

#[test]
fn syzygypath_de_bout_en_bout() {
    // Les tables des tests (ADR-0047, point 7). Sur une racine gagnante, le
    // coup est celui de la table, quelle que soit la suite du script : il
    // sort sans recherche, donc sans dépendre de l'instant où `quit`
    // l'interrompt.
    use shallowred::syzygy::Tablebases;
    let dossier = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("syzygy");
    let fen = "8/8/8/8/8/2k5/8/KQ6 w - - 0 1";
    let plateau: cozy_chess::Board = fen.parse().unwrap();
    let tables = Tablebases::load(&dossier.to_string_lossy()).unwrap();
    let attendu = cozy_chess::util::display_uci_move(&plateau, tables.best_move(&plateau).unwrap())
        .to_string();

    let charger = format!("setoption name SyzygyPath value {}", dossier.display());
    let position = format!("position fen {fen}");
    let out = drive(&[
        "uci",
        &charger,
        "setoption name SyzygyPath value /nulle/part",
        &position,
        "go depth 6",
        "isready",
    ]);
    assert!(
        out.contains("option name SyzygyPath type string default <empty>"),
        "{out}"
    );
    assert!(
        out.contains("info string SyzygyPath : 10 fichiers de tables, jusqu'à 3 pièces"),
        "{out}"
    );
    assert!(
        out.contains("info string SyzygyPath refusé, rien ne change — /nulle/part : "),
        "{out}"
    );
    assert!(out.contains(&format!("bestmove {attendu}")), "{out}");

    let out = drive(&[&charger, "setoption name SyzygyPath value <empty>"]);
    assert!(
        out.contains("info string SyzygyPath : aucune table"),
        "{out}"
    );
}
