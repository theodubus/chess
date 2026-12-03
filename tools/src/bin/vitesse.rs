//! La vitesse de deux moteurs UCI sur les mêmes positions (B-0095, T-0034).
//!
//! # Pourquoi
//!
//! `.github/workflows/classes.yml` construit chaque adversaire classé par la
//! CCRL depuis son source. Une construction privée des instructions
//! vectorielles de son auteur, ou d'une option de sa recette, le ralentirait
//! sans rien faire planter : il jouerait plus faible que sa note, et notre
//! estimation monterait d'autant. Ce binaire compare la vitesse de notre
//! construction à celle d'un binaire que l'auteur publie, sur la même machine.
//!
//! # Ce qu'il mesure
//!
//! Les deux moteurs cherchent les MÊMES positions, sous la MÊME pendule,
//! un fil, la même table, et l'on relève les nœuds par seconde que chacun
//! ANNONCE. Deux binaires de la même version comptent leurs nœuds de la même
//! façon : c'est pourquoi le binaire officiel doit être celui du tag noté, et
//! pourquoi ce rapport ne compare jamais deux moteurs différents.
//!
//! - **La pendule des séries, `go wtime … btime … movestogo 40`**, réglée
//!   pour une durée moyenne par coup, jamais `go movetime` ni `go infinite` :
//!   au premier relevé, Mr Bob 1.3.0 n'a pas rendu son coup en trente
//!   secondes sur `go movetime 200`, et Willow 4.0 l'a rendu aussitôt
//!   (J-2026-12-03-R) ; Willow lit ses commandes dans le fil qui cherche, et
//!   n'entendrait `stop` qu'à la fin d'une recherche infinie. La pendule, chaque
//!   adversaire la tient déjà : fastchess la lui envoie à chaque série. Le
//!   temps que chacun y prend est le sien, mais deux binaires de la même
//!   version le gèrent de la même façon, et la vitesse se lit sur le temps
//!   réellement cherché. **Une recherche de moins de 50 ms ne se mesure
//!   pas** : c'était celle de Willow.
//! - **Un processus neuf par recherche** : aucune table ni historique ne
//!   passe d'une recherche à l'autre, et un moteur qui plante ne fausse que
//!   sa propre mesure, qui fait échouer la comparaison.
//! - **Des paires alternées** : à la position paire, A cherche d'abord ; à
//!   l'impaire, B. Une dérive de la machine (fréquence, voisin bruyant)
//!   pèse ainsi sur les deux.
//! - **Le rapport est une moyenne géométrique** des rapports de chaque
//!   paire, `exp(moyenne de ln(a/b))` : la vitesse varie d'une position à
//!   l'autre bien plus qu'entre deux constructions, et l'appariement par
//!   position l'annule. Son intervalle à 95 % prend le quantile de Student
//!   à `n − 1` degrés de liberté.
//! - **Les positions** : les six du banc du moteur (ouverture, milieu de
//!   partie dense, finale, promotions, roques), puis `COMPTE` positions
//!   régulièrement espacées d'un fichier EPD ou FEN, `tools/book.epd` dans
//!   le workflow.
//!
//! Le témoin — un binaire contre lui-même — donne la dispersion du banc :
//! son intervalle doit contenir 1, et c'est le seuil sous lequel « plus
//! lent » ne se lit pas.
//!
//! # Usage
//!
//! ```text
//! vitesse sonder MOTEUR                                    # tourne-t-il ici ?
//! vitesse comparer A B POSITIONS COMPTE DUREE_MS HASH_MO
//! ```
//!
//! `comparer` imprime une ligne par paire, puis la dernière :
//! `rapport <a/b> <borne basse> <borne haute> <paires> <nps de A> <nps de B>`,
//! les deux vitesses en moyennes géométriques. Chaque moteur tourne dans le
//! dossier de son exécutable, où un binaire publié trouve les fichiers de
//! son archive.

use std::io::{BufRead, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitCode, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use cozy_chess::Board;
use shallowred::bench::BENCH_FENS;

/// Le temps laissé au moteur pour répondre `uciok`.
const HANDSHAKE: Duration = Duration::from_secs(10);
/// Le temps laissé pour `readyok` : une table de 256 Mo se vide avant.
const READY: Duration = Duration::from_secs(60);
/// Ce qu'on laisse au-delà de la pendule avant de déclarer `bestmove` perdu.
const GRACE: Duration = Duration::from_secs(30);
/// Les coups que la pendule annonce, comme aux séries de la CCRL (40/15).
const MOVES_TO_GO: u64 = 40;
/// Sous cette durée, une vitesse tient à quelques nœuds et quelques
/// millisecondes : Willow 4.0 rendait 1 983 nœuds en 1 ms sous `movetime`.
const MIN_SEARCH: Duration = Duration::from_millis(50);

/// Comment lancer un moteur : l'exécutable et ses arguments. Le workflow
/// ne donne qu'un exécutable ; les tests passent un script à `/bin/sh`, ce
/// qui leur évite d'exécuter un fichier qu'un autre fil vient d'écrire.
#[derive(Clone, Debug)]
struct EngineCmd {
    program: PathBuf,
    args: Vec<String>,
}

impl EngineCmd {
    /// Le chemin rendu absolu : le moteur tourne dans le dossier de son
    /// exécutable, où un chemin relatif ne désignerait plus rien.
    fn path(path: &str) -> Self {
        Self {
            program: std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path)),
            args: Vec::new(),
        }
    }

    fn label(&self) -> String {
        self.program.display().to_string()
    }
}

/// Un moteur en marche : son entrée, et ses lignes de sortie lues par un fil
/// à part, pour pouvoir attendre une réponse avec une échéance.
struct Engine {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Engine {
    fn start(cmd: &EngineCmd) -> Result<Self, String> {
        let mut command = Command::new(&cmd.program);
        command
            .args(&cmd.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // Dans le dossier de l'exécutable : un binaire publié y trouve son
        // réseau ou ses tables, s'il ne les embarque pas.
        if let Some(dir) = cmd
            .program
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
        {
            command.current_dir(dir);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("{} ne démarre pas : {error}", cmd.label()))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{} : entrée ou sortie indisponible", cmd.label()));
        };
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut buffer = Vec::new();
            loop {
                buffer.clear();
                match reader.read_until(b'\n', &mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let line = String::from_utf8_lossy(&buffer).trim().to_owned();
                        if sender.send(line).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            lines,
        })
    }

    fn send(&mut self, command: &str) -> Result<(), String> {
        writeln!(self.stdin, "{command}")
            .and_then(|()| self.stdin.flush())
            .map_err(|error| format!("« {command} » non transmis : {error}"))
    }

    /// Les lignes lues jusqu'à celle qui satisfait `done`, comprise.
    fn until(
        &mut self,
        done: impl Fn(&str) -> bool,
        limit: Duration,
        what: &str,
    ) -> Result<Vec<String>, String> {
        let deadline = Instant::now() + limit;
        let mut seen = Vec::new();
        loop {
            match self
                .lines
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(line) => {
                    let end = done(&line);
                    seen.push(line);
                    if end {
                        return Ok(seen);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    return Err(format!("pas de « {what} » en {} s", limit.as_secs()));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(format!("le moteur s'est arrêté avant « {what} »"));
                }
            }
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "quit");
        let _ = self.stdin.flush();
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Une recherche, dans un processus neuf : les nœuds par seconde annoncés.
fn search(
    cmd: &EngineCmd,
    fen: &str,
    duration: u64,
    hash: u64,
    grace: Duration,
) -> Result<f64, String> {
    let mut engine = Engine::start(cmd)?;
    engine.send("uci")?;
    engine.until(|line| line == "uciok", HANDSHAKE, "uciok")?;
    engine.send(&format!("setoption name Hash value {hash}"))?;
    engine.send("setoption name Threads value 1")?;
    engine.send("isready")?;
    engine.until(|line| line == "readyok", READY, "readyok")?;
    engine.send("ucinewgame")?;
    engine.send(&format!("position fen {fen}"))?;
    engine.send("isready")?;
    engine.until(|line| line == "readyok", READY, "readyok")?;
    let clock = duration.saturating_mul(MOVES_TO_GO);
    engine.send(&format!(
        "go wtime {clock} btime {clock} movestogo {MOVES_TO_GO}"
    ))?;
    let started = Instant::now();
    let lines = engine.until(
        |line| line.starts_with("bestmove"),
        Duration::from_millis(clock) + grace,
        "bestmove",
    )?;
    let searched = started.elapsed();
    if searched < MIN_SEARCH {
        return Err(format!(
            "recherche de {} ms : trop brève pour se mesurer",
            searched.as_millis()
        ));
    }
    nps_from_info(&lines)
        .ok_or_else(|| "aucune vitesse annoncée : ni « nps », ni « nodes » et « time »".to_owned())
}

/// La valeur entière qui suit le mot-clé `key` dans une ligne `info`.
fn value_after(fields: &[&str], key: &str) -> Option<u64> {
    let at = fields.iter().position(|field| *field == key)?;
    fields.get(at + 1)?.parse().ok()
}

/// La vitesse de la dernière ligne `info` qui en dit une : son `nps`, sinon
/// `nodes` et `time`. Les lignes `info string` sont du texte libre, ignorées.
fn nps_from_info(lines: &[String]) -> Option<f64> {
    for line in lines.iter().rev() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first() != Some(&"info") || fields.get(1) == Some(&"string") {
            continue;
        }
        if let Some(nps) = value_after(&fields, "nps").filter(|nps| *nps > 0) {
            return Some(nps as f64);
        }
        if let (Some(nodes), Some(time)) =
            (value_after(&fields, "nodes"), value_after(&fields, "time"))
            && nodes > 0
            && time > 0
        {
            return Some(nodes as f64 * 1000.0 / time as f64);
        }
    }
    None
}

/// Une ligne EPD ou FEN rendue en FEN complète, vérifiée. Une EPD n'a pas
/// de compteurs, ou des opérations à leur place : `0 1`.
fn fen_of(line: &str) -> Option<String> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [board, side, castling, en_passant, rest @ ..] = fields.as_slice() else {
        return None;
    };
    let counters = match rest {
        [halfmove, fullmove, ..]
            if halfmove.parse::<u32>().is_ok() && fullmove.parse::<u32>().is_ok() =>
        {
            format!("{halfmove} {fullmove}")
        }
        _ => "0 1".to_owned(),
    };
    let fen = format!("{board} {side} {castling} {en_passant} {counters}");
    fen.parse::<Board>().ok().map(|_| fen)
}

/// `count` éléments régulièrement espacés, le premier compris.
fn spread<T: Clone>(items: &[T], count: usize) -> Vec<T> {
    let count = count.min(items.len());
    (0..count)
        .filter_map(|i| items.get(i * items.len() / count).cloned())
        .collect()
}

/// Les positions mesurées : les six du banc, puis `count` du fichier.
fn positions(text: &str, count: usize) -> Result<Vec<String>, String> {
    let read: Vec<String> = text.lines().filter_map(fen_of).collect();
    if read.len() < count {
        return Err(format!(
            "{count} positions demandées, {} lisibles",
            read.len()
        ));
    }
    let mut all: Vec<String> = BENCH_FENS.iter().map(|fen| (*fen).to_owned()).collect();
    all.extend(spread(&read, count));
    Ok(all)
}

/// Le quantile à 97,5 % de la loi de Student, par table. Au-delà de trente
/// degrés de liberté, la valeur du palier tabulé juste en dessous : un
/// intervalle un peu large plutôt qu'un peu étroit.
fn t975(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
        2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
        2.052, 2.048, 2.045, 2.042,
    ];
    match df {
        0 => f64::INFINITY,
        1..=30 => TABLE.get(df - 1).copied().unwrap_or(f64::INFINITY),
        31..=39 => 2.042,
        40..=59 => 2.021,
        60..=119 => 2.000,
        _ => 1.980,
    }
}

/// Le rapport de vitesse de A à B et son intervalle.
#[derive(Clone, Debug, PartialEq)]
struct Speed {
    ratio: f64,
    low: f64,
    high: f64,
    pairs: usize,
    nps_a: f64,
    nps_b: f64,
}

fn summarize(pairs: &[(f64, f64)]) -> Result<Speed, String> {
    let n = pairs.len();
    if n < 2 {
        return Err(format!(
            "{n} paire(s) : il en faut deux pour une dispersion"
        ));
    }
    if pairs
        .iter()
        .any(|(a, b)| !(a.is_finite() && b.is_finite() && *a > 0.0 && *b > 0.0))
    {
        return Err("une vitesse nulle, négative ou non finie".to_owned());
    }
    let count = n as f64;
    let logs: Vec<f64> = pairs.iter().map(|(a, b)| (a / b).ln()).collect();
    let mean = logs.iter().sum::<f64>() / count;
    let variance = logs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (count - 1.0);
    let half = t975(n - 1) * (variance / count).sqrt();
    let geometric =
        |values: &mut dyn Iterator<Item = f64>| (values.map(f64::ln).sum::<f64>() / count).exp();
    Ok(Speed {
        ratio: mean.exp(),
        low: (mean - half).exp(),
        high: (mean + half).exp(),
        pairs: n,
        nps_a: geometric(&mut pairs.iter().map(|(a, _)| *a)),
        nps_b: geometric(&mut pairs.iter().map(|(_, b)| *b)),
    })
}

/// A cherche d'abord aux paires d'indice pair, B aux impaires.
fn a_first(pair: usize) -> bool {
    pair.is_multiple_of(2)
}

/// Mesure chaque position par les deux moteurs, en paires alternées, et
/// imprime chaque paire à mesure : un job coupé laisse ce qu'il a mesuré.
fn compare(
    a: &EngineCmd,
    b: &EngineCmd,
    fens: &[String],
    duration: u64,
    hash: u64,
    grace: Duration,
) -> Result<Speed, String> {
    let mut pairs = Vec::with_capacity(fens.len());
    for (index, fen) in fens.iter().enumerate() {
        let measure = |cmd: &EngineCmd, name: &str| {
            search(cmd, fen, duration, hash, grace)
                .map_err(|error| format!("paire {index}, moteur {name} : {error}"))
        };
        let (speed_a, speed_b) = if a_first(index) {
            let speed_a = measure(a, "A")?;
            (speed_a, measure(b, "B")?)
        } else {
            let speed_b = measure(b, "B")?;
            (measure(a, "A")?, speed_b)
        };
        println!(
            "paire {index} {} {speed_a:.0} {speed_b:.0} {:+.4} {fen}",
            if a_first(index) { "AB" } else { "BA" },
            (speed_a / speed_b).ln()
        );
        pairs.push((speed_a, speed_b));
    }
    summarize(&pairs)
}

fn parse<T: std::str::FromStr>(text: &str, what: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{what} illisible : « {text} »"))
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [command, engine] if command == "sonder" => {
            let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
            let nps = search(&EngineCmd::path(engine), start, 500, 16, GRACE)?;
            println!("tourne : {nps:.0} nœuds/s annoncés, pendule de 40 coups en 20 s");
            Ok(())
        }
        [command, a, b, file, count, duration, hash] if command == "comparer" => {
            let text = std::fs::read_to_string(Path::new(file))
                .map_err(|error| format!("{file} : {error}"))?;
            let fens = positions(&text, parse(count, "compte")?)?;
            let duration: u64 = parse(duration, "durée")?;
            let hash: u64 = parse(hash, "hash")?;
            let speed = compare(
                &EngineCmd::path(a),
                &EngineCmd::path(b),
                &fens,
                duration,
                hash,
                GRACE,
            )?;
            println!(
                "rapport {:.4} {:.4} {:.4} {} {:.0} {:.0}",
                speed.ratio, speed.low, speed.high, speed.pairs, speed.nps_a, speed.nps_b
            );
            Ok(())
        }
        _ => Err(
            "usage : vitesse sonder MOTEUR | comparer A B POSITIONS COMPTE DUREE_MS HASH_MO"
                .to_owned(),
        ),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vitesse : {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #![expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]

    use super::*;

    fn info(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    #[test]
    fn la_vitesse_est_celle_de_la_derniere_ligne_qui_en_dit_une() {
        let lines = info(
            "info depth 1 nodes 100 time 1 nps 100000\n\
             info depth 9 seldepth 12 score cp 20 nodes 900000 nps 450000 time 2000 pv e2e4 e7e5\n\
             info depth 10 currmove g1f3 currmovenumber 3\n\
             info string NNUE évaluation activée 123 nps 7\n\
             bestmove e2e4",
        );
        assert_eq!(nps_from_info(&lines), Some(450_000.0));
    }

    #[test]
    fn sans_nps_la_vitesse_se_calcule_des_noeuds_et_du_temps() {
        let lines = info("info depth 8 nodes 300000 time 600 pv d2d4\nbestmove d2d4");
        assert_eq!(nps_from_info(&lines), Some(500_000.0));
        let rien = info("info depth 8 score cp 3 pv d2d4\ninfo string nps 5\nbestmove d2d4");
        assert_eq!(nps_from_info(&rien), None);
    }

    #[test]
    fn une_epd_recoit_des_compteurs_et_une_fen_garde_les_siens() {
        assert_eq!(
            fen_of("r1bqkbnr/ppp1ppp1/3p3p/2n5/3P4/N3B3/PPP1PPPP/R2QKBNR w KQkq -").as_deref(),
            Some("r1bqkbnr/ppp1ppp1/3p3p/2n5/3P4/N3B3/PPP1PPPP/R2QKBNR w KQkq - 0 1")
        );
        assert_eq!(
            fen_of("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8").as_deref(),
            Some("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8")
        );
        assert_eq!(
            fen_of("4k3/8/8/8/8/8/8/4K2R w K - bm O-O;").as_deref(),
            Some("4k3/8/8/8/8/8/8/4K2R w K - 0 1")
        );
        assert_eq!(fen_of("pas une position"), None);
        assert_eq!(fen_of("8/8/8/8/8/8/8/8 w - -"), None, "deux rois manquent");
    }

    #[test]
    fn les_positions_sont_le_banc_puis_le_fichier_regulierement_espace() {
        let text = "\
r1bqkbnr/ppp1ppp1/3p3p/2n5/3P4/N3B3/PPP1PPPP/R2QKBNR w KQkq -
ligne illisible
rnbqkb1r/pp1p1p1p/2p1p1pn/8/1P4PP/5P2/P1PPP3/RNBQKBNR w KQkq -
rnbqkbnr/1ppp1ppp/8/p3p3/1PP5/N7/PB1PPPPP/R2QKBNR w KQkq a6
4k3/8/8/8/8/8/8/4K2R w K -
";
        let fens = positions(text, 2).unwrap();
        assert_eq!(fens.len(), BENCH_FENS.len() + 2);
        assert_eq!(fens.get(..BENCH_FENS.len()).unwrap(), BENCH_FENS.as_slice());
        assert_eq!(
            fens.get(6).unwrap(),
            "r1bqkbnr/ppp1ppp1/3p3p/2n5/3P4/N3B3/PPP1PPPP/R2QKBNR w KQkq - 0 1"
        );
        assert_eq!(
            fens.get(7).unwrap(),
            "rnbqkbnr/1ppp1ppp/8/p3p3/1PP5/N7/PB1PPPPP/R2QKBNR w KQkq a6 0 1"
        );
        assert!(positions(text, 5).is_err(), "quatre lisibles seulement");
        assert_eq!(spread(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 4), vec![0, 2, 5, 7]);
        assert_eq!(spread(&[0, 1, 2], 5), vec![0, 1, 2]);
    }

    #[test]
    fn le_quantile_de_student_decroit_vers_celui_de_la_loi_normale() {
        assert_eq!(t975(1), 12.706);
        assert_eq!(t975(29), 2.045);
        assert!(t975(0).is_infinite());
        let mut previous = f64::INFINITY;
        for df in 0..400 {
            assert!(t975(df) <= previous, "df {df}");
            assert!(t975(df) >= 1.96, "df {df}");
            previous = t975(df);
        }
    }

    #[test]
    fn un_rapport_constant_n_a_aucune_dispersion() {
        let speed = summarize(&[(440.0, 400.0), (1100.0, 1000.0), (2.2e6, 2.0e6)]).unwrap();
        assert!((speed.ratio - 1.1).abs() < 1e-12);
        assert!((speed.low - 1.1).abs() < 1e-12 && (speed.high - 1.1).abs() < 1e-12);
        assert_eq!(speed.pairs, 3);
        assert!((speed.nps_b - (400.0_f64 * 1000.0 * 2.0e6).cbrt()).abs() < 1e-6);
    }

    #[test]
    fn l_intervalle_est_celui_de_student_sur_les_logarithmes() {
        // ln(a/b) = ±0,1 : moyenne nulle, écart type 0,1·√(4/3) sur quatre paires.
        let e = 0.1_f64.exp();
        let speed = summarize(&[(e, 1.0), (1.0, e), (e, 1.0), (1.0, e)]).unwrap();
        assert!((speed.ratio - 1.0).abs() < 1e-12);
        let half = 3.182 * 0.1 * (4.0_f64 / 3.0).sqrt() / 2.0;
        assert!((speed.high.ln() - half).abs() < 1e-12);
        assert!((speed.low.ln() + half).abs() < 1e-12);
        assert!(speed.low < 1.0 && speed.high > 1.0);
        assert!(
            summarize(&[(1.0, 1.0)]).is_err(),
            "une paire n'a pas de dispersion"
        );
        assert!(
            summarize(&[(1.0, 1.0), (0.0, 1.0)]).is_err(),
            "vitesse nulle"
        );
    }

    #[test]
    fn les_paires_alternent_qui_cherche_en_premier() {
        assert!(a_first(0) && !a_first(1) && a_first(2) && !a_first(3));
    }

    /// Un faux moteur, script pour `/bin/sh` : il répond au protocole et
    /// annonce `nps`, ou fait défaut selon `go`.
    #[cfg(unix)]
    fn fake(name: &str, go: &str) -> EngineCmd {
        let dir = std::env::temp_dir().join(format!("vitesse-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join(name);
        let text = format!(
            "while read -r line; do\n\
               case \"$line\" in\n\
                 uci) echo 'id name faux'; echo uciok ;;\n\
                 isready) echo readyok ;;\n\
                 go*) {go} ;;\n\
                 quit) exit 0 ;;\n\
               esac\n\
             done\n"
        );
        std::fs::write(&script, text).unwrap();
        EngineCmd {
            program: PathBuf::from("/bin/sh"),
            args: vec![script.display().to_string()],
        }
    }

    #[cfg(unix)]
    #[test]
    fn une_recherche_rend_la_vitesse_que_le_moteur_annonce() {
        let engine = fake(
            "annonce",
            "sleep 0.1; echo 'info depth 1 nodes 5 time 1 nps 5000'; echo 'info depth 2 nodes 80 time 2 nps 40000 pv e2e4'; echo 'bestmove e2e4'",
        );
        assert_eq!(search(&engine, BENCH_FENS[0], 10, 1, GRACE), Ok(40_000.0));
    }

    #[cfg(unix)]
    #[test]
    fn un_moteur_qui_fait_defaut_est_une_erreur_et_jamais_une_attente_sans_fin() {
        let muet = fake("muet", "true");
        let error = search(&muet, BENCH_FENS[0], 10, 1, Duration::from_millis(300)).unwrap_err();
        assert!(error.contains("bestmove"), "{error}");
        let mort = fake("mort", "exit 3");
        let error = search(&mort, BENCH_FENS[0], 10, 1, GRACE).unwrap_err();
        assert!(error.contains("arrêté"), "{error}");
        let sans = fake(
            "sans",
            "sleep 0.1; echo 'info depth 3 score cp 0 pv e2e4'; echo 'bestmove e2e4'",
        );
        let error = search(&sans, BENCH_FENS[0], 10, 1, GRACE).unwrap_err();
        assert!(error.contains("aucune vitesse"), "{error}");
        let absent = EngineCmd::path("/chemin/qui/n/existe/pas");
        assert!(search(&absent, BENCH_FENS[0], 10, 1, GRACE).is_err());
    }

    /// Ce qu'a fait Willow 4.0 sous `go movetime` (J-2026-12-03-R) : un coup
    /// rendu aussitôt, sa vitesse tirée de quelques nœuds en une milliseconde.
    #[cfg(unix)]
    #[test]
    fn une_recherche_trop_breve_est_une_erreur_et_non_une_mesure() {
        let presse = fake(
            "presse",
            "echo 'info depth 1 nodes 1983 time 1 nps 1983000'; echo 'bestmove e2e4'",
        );
        let error = search(&presse, BENCH_FENS[0], 1000, 1, GRACE).unwrap_err();
        assert!(error.contains("trop brève"), "{error}");
    }

    /// La pendule envoyée est celle des séries : quarante coups, chacun la
    /// durée demandée en moyenne. Le faux moteur ne rend son coup que s'il
    /// la reçoit telle quelle.
    #[cfg(unix)]
    #[test]
    fn la_recherche_se_lance_sous_la_pendule_des_series() {
        let pendule = fake(
            "pendule",
            "case \"$line\" in 'go wtime 40000 btime 40000 movestogo 40') sleep 0.1; echo 'info nodes 9 time 3 nps 3000'; echo 'bestmove e2e4' ;; esac",
        );
        assert_eq!(search(&pendule, BENCH_FENS[0], 1000, 1, GRACE), Ok(3000.0));
    }

    #[cfg(unix)]
    #[test]
    fn deux_moteurs_de_vitesses_connues_rendent_leur_rapport_exact() {
        let a = fake(
            "rapide",
            "sleep 0.1; echo 'info depth 5 nodes 800 time 2 nps 400000'; echo 'bestmove e2e4'",
        );
        let b = fake(
            "lent",
            "sleep 0.1; echo 'info depth 5 nodes 400 time 2 nps 200000'; echo 'bestmove e2e4'",
        );
        let fens: Vec<String> = BENCH_FENS
            .iter()
            .take(3)
            .map(|fen| (*fen).to_owned())
            .collect();
        let speed = compare(&a, &b, &fens, 10, 1, GRACE).unwrap();
        assert!((speed.ratio - 2.0).abs() < 1e-12, "{speed:?}");
        assert!((speed.low - 2.0).abs() < 1e-12 && (speed.high - 2.0).abs() < 1e-12);
        assert_eq!(
            (speed.pairs, speed.nps_a.round(), speed.nps_b.round()),
            (3, 400_000.0, 200_000.0)
        );
        let error = compare(&a, &fake("mort-b", "exit 3"), &fens, 10, 1, GRACE).unwrap_err();
        assert!(error.starts_with("paire 0, moteur B"), "{error}");
    }
}
