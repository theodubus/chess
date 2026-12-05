//! Boucle UCI — l'unique frontière entre le moteur et le monde.
//!
//! # Ce que le protocole impose
//!
//! Le moteur est un processus séparé piloté en lignes de texte sur
//! stdin/stdout. Il ne conserve **aucun état de partie** : l'interface renvoie
//! la position complète à chaque coup, impose un budget de temps plutôt qu'une
//! profondeur, et attend exactement un `bestmove` par `go`.
//!
//! # Deux pièges traités ici
//!
//! - **Le roque.** `cozy-chess` emploie la notation roi-prend-tour (`e1h1`)
//!   pour supporter le Chess960 ; UCI attend `e1g1`. Toute conversion passe par
//!   [`cozy_chess::util`]. Un `Move` ne doit jamais être affiché brut.
//! - **La sortie tamponnée.** Chaque ligne est suivie d'un `flush` explicite.
//!   Sans cela l'interface attend indéfiniment une réponse déjà écrite.

use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use cozy_chess::Move;
use cozy_chess::util::display_uci_move;

use crate::bench;
use crate::nnue::{self, Network};
use crate::perft;
use crate::position::Position;
use crate::search::{Info, Limits, MAX_THREADS, Score, Search};
use crate::syzygy::Tablebases;
use crate::tt::DEFAULT_SIZE_MB;

/// Nom annoncé à l'interface.
pub const NAME: &str = "ShallowRed";
/// Version annoncée, tirée du manifeste.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Auteur annoncé.
pub const AUTHOR: &str = "theodubus";

/// Écrit une ligne sur la sortie standard et la pousse immédiatement.
fn send(line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// Lit le jeton suivant et l'analyse dans le type attendu.
///
/// Un paramètre mal formé est ignoré plutôt que de faire échouer la commande :
/// une interface qui envoie `depth abc` doit obtenir une recherche, pas un
/// silence.
fn next_value<'a, T: std::str::FromStr>(tokens: &mut impl Iterator<Item = &'a str>) -> Option<T> {
    tokens.next().and_then(|value| value.parse().ok())
}

/// Analyse les paramètres de `go` et rend `(contraintes, profondeur de perft)`.
///
/// Fonction **pure** : elle ne touche à rien, ce qui la rend testable jeton par
/// jeton. Elle était inline dans [`Engine::go`], dont le corps lance un thread —
/// et un test de mutation a montré le prix de cette absence de prise : **chacun
/// des neuf paramètres pouvait être supprimé sans qu'un seul test s'en
/// aperçoive**, `wtime` et `btime` compris. Un moteur dont l'analyse de la
/// pendule n'est pas testée perd au temps dans une vraie interface.
///
/// Un jeton inconnu est ignoré, comme le protocole l'exige : une interface peut
/// envoyer des extensions que le moteur ne connaît pas.
fn parse_go<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> (Limits, Option<u32>) {
    let mut limits = Limits::default();
    let mut perft_depth = None;

    while let Some(token) = tokens.next() {
        match token {
            "perft" => perft_depth = next_value(tokens),
            "wtime" => limits.wtime = next_value(tokens),
            "btime" => limits.btime = next_value(tokens),
            "winc" => limits.winc = next_value(tokens),
            "binc" => limits.binc = next_value(tokens),
            "movestogo" => limits.movestogo = next_value(tokens),
            "movetime" => limits.movetime = next_value(tokens),
            "depth" => limits.depth = next_value(tokens),
            "nodes" => limits.nodes = next_value(tokens),
            "infinite" => limits.infinite = true,
            "ponder" => limits.ponder = true,
            _ => {}
        }
    }
    (limits, perft_depth)
}

/// Extrait le nom et la valeur d'un `setoption name <nom> value <valeur>`.
///
/// Séparée de [`Engine::set_option`] pour la même raison que [`parse_go`] :
/// l'action qu'elle déclenche — redimensionner la table — est difficile à
/// observer, l'analyse ne l'est pas.
///
/// La valeur est TOUT ce qui suit `value`, espaces compris : le protocole
/// l'autorise, et un chemin de fichier — celui d'`EvalFile` — en contient
/// volontiers. N'en garder que le premier mot chargerait un autre fichier,
/// ou aucun.
fn parse_option(words: &[&str]) -> Option<(String, Option<String>)> {
    let name_at = words.iter().position(|&w| w == "name")?;
    let value_at = words.iter().position(|&w| w == "value");
    let name = words[name_at + 1..value_at.unwrap_or(words.len())].join(" ");
    let value = value_at
        .map(|at| words[at + 1..].join(" "))
        .filter(|value| !value.is_empty());
    Some((name, value))
}

/// La valeur d'`EvalFile` qui désigne le réseau embarqué — son défaut.
const EMBEDDED_NETWORK: &str = "<embedded>";

/// La valeur d'`EvalFile` qui retire tout réseau : l'évaluation faite main.
const NO_NETWORK: &str = "<none>";

/// Le réseau que désigne la valeur d'`EvalFile` :
/// - le réseau embarqué pour `<embedded>`, et pour une valeur vide ou
///   `<empty>` — la convention UCI d'une chaîne vide : une interface qui
///   efface le champ revient au défaut, pas à autre chose ;
/// - aucun pour `<none>`, c'est-à-dire l'évaluation faite main ;
/// - sinon, le fichier que la valeur nomme.
///
/// # Errors
/// Un fichier illisible, ou refusé par [`Network::from_bytes`] — le réseau
/// embarqué compris, qu'un test charge pourtant à chaque build.
fn load_network(path: Option<&str>) -> Result<Option<Arc<Network>>, String> {
    match path.map(str::trim).unwrap_or_default() {
        "" | "<empty>" | EMBEDDED_NETWORK => nnue::embedded().map(Some),
        NO_NETWORK => Ok(None),
        path => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path} : {e}"))?;
            let network = Network::from_bytes(&bytes).map_err(|e| format!("{path} : {e}"))?;
            Ok(Some(Arc::new(network)))
        }
    }
}

/// Les tables que désigne la valeur de `SyzygyPath` : aucune pour une valeur
/// vide ou `<empty>`, son défaut — la convention UCI d'une chaîne vide —,
/// sinon celles des dossiers qu'elle nomme, séparés comme ceux de `PATH`.
///
/// # Errors
/// Un dossier illisible, des dossiers sans table, ou un système où le
/// sondeur ne lit pas de fichiers — la version web (ADR-0047, point 5).
fn load_tablebases(paths: Option<&str>) -> Result<Option<Arc<Tablebases>>, String> {
    match paths.map(str::trim).unwrap_or_default() {
        "" | "<empty>" => Ok(None),
        paths => Tablebases::load(paths)
            .map(|tables| Some(Arc::new(tables)))
            .map_err(|e| e.to_string()),
    }
}

/// La ligne `info` d'une itération, la variante convertie sur la racine.
///
/// `tbhits` n'y paraît qu'avec des tables chargées : sans elles, la ligne
/// est celle d'avant les tables, au caractère près.
fn info_line(root: &cozy_chess::Board, info: &Info) -> String {
    let score = match info.score {
        Score::Cp(cp) => format!("cp {cp}"),
        Score::Mate(moves) => format!("mate {moves}"),
    };
    // `checked_div` porte lui-même la garde contre la division par zéro :
    // une recherche trop rapide pour l'horloge n'annonce simplement pas de
    // débit.
    let nps = info
        .nodes
        .saturating_mul(1_000)
        .checked_div(info.time_ms)
        .map_or(String::new(), |nps| format!(" nps {nps}"));
    let tbhits = info
        .tbhits
        .map_or(String::new(), |hits| format!(" tbhits {hits}"));
    format!(
        "info depth {} score {score} nodes {} time {}{nps} hashfull {}{tbhits} pv {}",
        info.depth,
        info.nodes,
        info.time_ms,
        info.hashfull,
        pv_to_uci(root, &info.pv)
    )
}

/// Convertit une variante principale en notation UCI.
///
/// Chaque coup doit être converti sur le plateau où il est joué : sans cela un
/// roque plus loin dans la variante serait rendu en notation interne. Le
/// contrôle de légalité coupe la variante plutôt que de produire du charabia
/// si une table de transposition y glisse un jour un coup incohérent.
fn pv_to_uci(root: &cozy_chess::Board, pv: &[cozy_chess::Move]) -> String {
    let mut board = root.clone();
    let mut parts = Vec::with_capacity(pv.len());
    for &mv in pv {
        if !board.is_legal(mv) {
            break;
        }
        parts.push(display_uci_move(&board, mv).to_string());
        board.play_unchecked(mv);
    }
    parts.join(" ")
}

/// Ce que le moteur répond à `uci` : son nom, ses options, puis `uciok`.
///
/// Séparée de la boucle pour que l'annonce se teste : supprimer la ligne
/// `Ponder` ne ferait tomber aucun match — fastchess ne pondère jamais — et
/// une interface cesserait simplement de pondérer, sans rien signaler.
fn identification() -> Vec<String> {
    vec![
        format!("id name {NAME} {VERSION}"),
        format!("id author {AUTHOR}"),
        format!("option name Hash type spin default {DEFAULT_SIZE_MB} min 1 max 4096"),
        // Le moteur ANNONCE qu'il sait pondérer ; c'est l'interface qui décide
        // de s'en servir, en envoyant `go ponder`. Désactivé par défaut, comme
        // chez Stockfish, Ethereal et Leela Chess Zero (lu dans leurs sources).
        "option name Ponder type check default false".to_owned(),
        // Un fil par défaut, comme partout : c'est l'interface qui sait
        // combien de cœurs elle peut donner au moteur (B6, Lazy SMP).
        format!("option name Threads type spin default 1 min 1 max {MAX_THREADS}"),
        // Le réseau NNUE (A21) : celui que le binaire embarque, par défaut.
        // `<none>` rend l'évaluation faite main, un chemin charge un fichier.
        format!("option name EvalFile type string default {EMBEDDED_NETWORK}"),
        // Les tables de finales Syzygy (ADR-0047) : aucune par défaut. Des
        // dossiers séparés comme ceux de `PATH`. Annoncée sur toutes les
        // cibles, la version web comprise, qui répond ne pas les lire : le
        // binaire compilé pour elle garde l'annonce du binaire natif.
        "option name SyzygyPath type string default <empty>".to_owned(),
        "uciok".to_owned(),
    ]
}

/// La ligne `bestmove`, avec le pari `ponder` quand il existe.
///
/// Chaque coup est converti sur le plateau OÙ IL SE JOUE : le pari sur celui
/// d'après `best`. Converti sur la racine, un roque adverse sortirait en
/// notation interne — c'est l'invariant de frontière, et le pari est
/// exactement le genre de coup où on l'oublie.
///
/// Séparée du fil de recherche pour la même raison que [`parse_go`] : sa
/// logique se prouve, l'écriture sur stdout ne se regarde pas.
fn bestmove_line(board: &cozy_chess::Board, best: Option<Move>, ponder: Option<Move>) -> String {
    let Some(best) = best else {
        // Aucun coup légal : mat ou pat. L'interface attend tout de même une
        // réponse, et `0000` est le coup nul conventionnel.
        return "bestmove 0000".to_owned();
    };
    let mut line = format!("bestmove {}", display_uci_move(board, best));
    if let Some(ponder) = ponder
        && board.is_legal(best)
    {
        let mut after = board.clone();
        after.play_unchecked(best);
        if after.is_legal(ponder) {
            line.push_str(&format!(" ponder {}", display_uci_move(&after, ponder)));
        }
    }
    line
}

/// L'état du moteur entre deux commandes.
pub struct Engine {
    position: Position,
    stop: Arc<AtomicBool>,
    /// Vrai entre `go ponder` et `ponderhit` ou `stop`. Écrit ICI seulement,
    /// jamais par le fil de recherche — voir le champ du même nom dans
    /// `Search`.
    pondering: Arc<AtomicBool>,
    /// Le fil de recherche rend l'objet `Search` en se terminant, ce qui
    /// conserve la table de transposition d'un coup à l'autre sans partage
    /// entre fils ni verrou. C'est tout l'intérêt d'une table : la recherche
    /// du coup suivant part de ce que la précédente a déjà établi.
    worker: Option<JoinHandle<Search>>,
    search: Option<Search>,
}

/// Une recherche branchée sur les deux drapeaux du moteur, qui évalue par le
/// réseau embarqué.
///
/// `Search::new` évalue à la main, et c'est voulu : le banc et les tests de
/// la recherche ne dépendent pas du réseau. Le moteur, lui, joue avec. Un
/// réseau embarqué refusé laisserait la faite main — mais un test le charge à
/// chaque build, et rien ne peut s'écrire avant que l'interface ait parlé.
fn new_search(stop: &Arc<AtomicBool>, pondering: &Arc<AtomicBool>) -> Search {
    let mut search = Search::new(Arc::clone(stop));
    search.set_ponder_flag(Arc::clone(pondering));
    search.set_network(nnue::embedded().ok());
    search
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Crée un moteur sur la position initiale.
    #[must_use]
    pub fn new() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let pondering = Arc::new(AtomicBool::new(false));
        Self {
            position: Position::startpos(),
            search: Some(new_search(&stop, &pondering)),
            stop,
            pondering,
            worker: None,
        }
    }

    /// Lit stdin jusqu'à `quit` ou fin de flux.
    pub fn run(&mut self) {
        let stdin = io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            if !self.handle(line.trim()) {
                break;
            }
        }
        self.abort_search();
    }

    /// Traite une commande. Renvoie `false` pour terminer la boucle.
    ///
    /// Une commande inconnue est ignorée en silence, comme le protocole
    /// l'exige : une interface peut envoyer des extensions que le moteur ne
    /// connaît pas, et s'en plaindre casserait la session.
    pub fn handle(&mut self, line: &str) -> bool {
        let mut tokens = line.split_whitespace();
        let Some(command) = tokens.next() else {
            return true;
        };

        match command {
            "uci" => {
                for line in identification() {
                    send(&line);
                }
            }
            "isready" => send("readyok"),
            "ucinewgame" => {
                self.abort_search();
                self.position = Position::startpos();
                // Les positions d'une partie précédente n'ont rien à dire sur
                // la suivante, et leurs entrées occuperaient la table.
                if let Some(search) = self.search.as_mut() {
                    search.clear_table();
                }
            }
            "setoption" => self.set_option(tokens),
            "position" => self.set_position(tokens),
            "go" => self.go(tokens),
            "stop" => {
                self.pondering.store(false, Ordering::Relaxed);
                self.stop.store(true, Ordering::Relaxed);
            }
            // L'adversaire a joué le coup parié : la recherche continue, et
            // l'échéance posée au `go ponder` s'applique désormais.
            "ponderhit" => self.pondering.store(false, Ordering::Relaxed),
            "d" => send(&self.position.board().to_string()),
            // L'évaluation statique de la position — hors protocole, comme
            // `d`. C'est par elle qu'un réseau entraîné se confronte à ce
            // que l'entraîneur lui-même en dit, position par position.
            "eval" => {
                let board = self.position.board().clone();
                self.abort_search_keeping(|search| {
                    let source = if search.uses_network() {
                        "réseau"
                    } else {
                        "faite main"
                    };
                    send(&format!(
                        "info string évaluation statique {} cp, point de vue du trait ({source})",
                        search.evaluate(&board)
                    ));
                });
            }
            "bench" => {
                let depth = tokens
                    .next()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(bench::DEFAULT_DEPTH);
                if let Err(e) = bench::run(depth) {
                    send(&format!("info string {e}"));
                }
            }
            "quit" => return false,
            _ => {}
        }
        true
    }

    /// `setoption name <nom> value <valeur>`.
    ///
    /// `Hash` et `Threads` changent quelque chose. `Ponder` est accepté en silence : il
    /// n'annonce qu'une capacité, et la norme laisse au moteur le choix d'en
    /// tenir compte dans sa gestion du temps. Stockfish ajoute alors 25 % à
    /// son temps optimal ; ici rien encore — c'est un réglage à mesurer, pas à
    /// recopier. Une option inconnue est ignorée en silence, comme le
    /// protocole l'exige.
    fn set_option<'a>(&mut self, tokens: impl Iterator<Item = &'a str>) {
        let words: Vec<&str> = tokens.collect();
        let Some((name, value)) = parse_option(&words) else {
            return;
        };

        if name.eq_ignore_ascii_case("hash")
            && let Some(megabytes) = value.as_deref().and_then(|v| v.parse().ok())
        {
            // Redimensionner pendant une recherche invaliderait ses index :
            // on l'arrête d'abord, ce que `abort_search_keeping` garantit.
            self.abort_search_keeping(|search| search.resize_table(megabytes));
        } else if name.eq_ignore_ascii_case("threads")
            && let Some(threads) = value.as_deref().and_then(|v| v.parse().ok())
        {
            // Même raison : les auxiliaires se refont, la recherche doit être
            // arrêtée d'abord.
            self.abort_search_keeping(|search| search.set_threads(threads));
        } else if name.eq_ignore_ascii_case("evalfile") {
            // Un réseau refusé laisse l'évaluation telle qu'elle était, et le
            // dit : se rabattre en silence sur la faite main ferait jouer
            // tout un match avec une autre évaluation que celle qu'on croit
            // mesurer.
            match load_network(value.as_deref()) {
                Ok(network) => {
                    let message = match &network {
                        None => "info string EvalFile : évaluation faite main",
                        Some(network)
                            if nnue::embedded().is_ok_and(|e| Arc::ptr_eq(network, &e)) =>
                        {
                            "info string EvalFile : réseau embarqué"
                        }
                        Some(_) => "info string EvalFile : réseau chargé",
                    };
                    self.abort_search_keeping(|search| search.set_network(network));
                    send(message);
                }
                Err(e) => send(&format!(
                    "info string EvalFile refusé, rien ne change — {e}"
                )),
            }
        } else if name.eq_ignore_ascii_case("syzygypath") {
            // Comme `EvalFile` : des tables refusées laissent celles d'avant,
            // et le moteur le dit. Les fichiers ne s'ouvrent qu'au premier
            // sondage qui les demande ; charger ne fait que les nommer.
            match load_tablebases(value.as_deref()) {
                Ok(tables) => {
                    let message = match &tables {
                        None => "info string SyzygyPath : aucune table".to_owned(),
                        Some(tables) => format!(
                            "info string SyzygyPath : {} fichiers de tables, jusqu'à {} pièces",
                            tables.files(),
                            tables.max_pieces()
                        ),
                    };
                    self.abort_search_keeping(|search| search.set_tablebases(tables));
                    send(&message);
                }
                Err(e) => send(&format!(
                    "info string SyzygyPath refusé, rien ne change — {e}"
                )),
            }
        }
    }

    /// `position startpos [moves ...]` ou `position fen <6 champs> [moves ...]`.
    fn set_position<'a>(&mut self, mut tokens: impl Iterator<Item = &'a str>) {
        self.abort_search();

        let mut next = tokens.next();
        let parsed = match next {
            Some("startpos") => {
                next = tokens.next();
                Ok(Position::startpos())
            }
            Some("fen") => {
                let mut fields = Vec::new();
                loop {
                    next = tokens.next();
                    match next {
                        Some(token) if token != "moves" => fields.push(token),
                        _ => break,
                    }
                }
                Position::from_fen(&fields.join(" "))
            }
            _ => Err("commande `position` sans `startpos` ni `fen`".to_owned()),
        };

        let mut position = match parsed {
            Ok(position) => position,
            Err(e) => {
                send(&format!("info string {e}"));
                return;
            }
        };

        if next == Some("moves") {
            for token in tokens {
                if let Err(e) = position.play_uci(token) {
                    // La position est abandonnée plutôt qu'acceptée à moitié :
                    // une position partiellement jouée ferait diverger le moteur
                    // et l'interface sans que rien ne le signale.
                    send(&format!("info string {e} — position ignorée"));
                    return;
                }
            }
        }

        self.position = position;
    }

    /// `go [wtime .. btime .. winc .. binc .. movestogo .. movetime .. depth ..
    /// nodes .. infinite]`, ou `go perft <n>`.
    fn go<'a>(&mut self, mut tokens: impl Iterator<Item = &'a str>) {
        self.abort_search();

        let (limits, perft_depth) = parse_go(&mut tokens);

        if let Some(depth) = perft_depth {
            self.run_perft(depth);
            return;
        }

        self.stop.store(false, Ordering::Relaxed);
        // AVANT de lancer le fil : un `ponderhit` qui arriverait avant que le
        // fil ait démarré serait sinon écrasé par lui, et le moteur
        // pondérerait jusqu'à perdre au temps.
        self.pondering.store(limits.ponder, Ordering::Relaxed);
        let position = self.position.clone();
        let mut search = self
            .search
            .take()
            .unwrap_or_else(|| new_search(&self.stop, &self.pondering));

        self.worker = Some(thread::spawn(move || {
            let best = search.go(&position, &limits, |info| {
                send(&info_line(position.board(), info));
            });
            // SONDE DE T-0042 (rustine de mesure).
            send(&format!(
                "info string {}",
                search.sonde_tb_line(position.board())
            ));

            let ponder = best.and_then(|mv| search.ponder_move(position.board(), mv));
            send(&bestmove_line(position.board(), best, ponder));
            search
        }));
    }

    /// `go perft <n>` — perft ventilé, exécuté sur le fil courant.
    fn run_perft(&self, depth: u32) {
        let board = self.position.board();
        let mut total = 0;
        for (mv, nodes) in perft::divide(board, depth) {
            total += nodes;
            send(&format!("{}: {nodes}", display_uci_move(board, mv)));
        }
        send("");
        send(&format!("Nodes searched: {total}"));
    }

    /// Demande l'arrêt de la recherche en cours et attend sa terminaison.
    ///
    /// Récupère au passage l'objet `Search` que le fil rend en se terminant.
    /// Si le fil a paniqué, la recherche est recréée au prochain `go` : on perd
    /// la table, jamais la session.
    fn abort_search(&mut self) {
        self.abort_search_keeping(|_| {});
    }

    /// Comme [`Engine::abort_search`], en appliquant `f` à la recherche
    /// récupérée. Sert aux réglages qui ne peuvent s'appliquer qu'entre deux
    /// recherches.
    fn abort_search_keeping(&mut self, f: impl FnOnce(&mut Search)) {
        self.pondering.store(false, Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            self.search = worker.join().ok();
        }
        self.stop.store(false, Ordering::Relaxed);
        if let Some(search) = self.search.as_mut() {
            f(search);
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::*;

    fn go(ligne: &str) -> (Limits, Option<u32>) {
        parse_go(&mut ligne.split_whitespace())
    }

    #[test]
    fn go_ponder_se_lit_sans_deranger_la_pendule() {
        let (limites, _) = go("ponder wtime 1000 btime 2000 winc 10 binc 20");
        assert!(limites.ponder, "le jeton ponder doit être vu");
        assert_eq!(limites.wtime, Some(1000), "la pendule reste lue");
        assert_eq!(limites.btime, Some(2000));
        let (sans, _) = go("wtime 1000 btime 2000");
        assert!(!sans.ponder, "sans le jeton, pas de ponder");
    }

    #[test]
    fn le_moteur_annonce_le_ponder_desactive_avant_uciok() {
        let lignes = identification();
        let ponder = lignes
            .iter()
            .position(|l| l == "option name Ponder type check default false");
        assert!(
            ponder.is_some(),
            "l'option Ponder doit être annoncée, désactivée par défaut"
        );
        let ponder = ponder.unwrap();
        let fin = lignes.iter().position(|l| l == "uciok").unwrap();
        assert!(ponder < fin, "une option annoncée après uciok est ignorée");
        assert_eq!(fin, lignes.len() - 1, "uciok clôt l'identification");
    }

    #[test]
    fn threads_est_annonce_et_regle_le_nombre_de_fils() {
        // Sans l'annonce, `match.yml` refuse de mesurer — et une interface
        // laisserait le moteur monofil sans rien signaler.
        let lignes = identification();
        let annonce = format!("option name Threads type spin default 1 min 1 max {MAX_THREADS}");
        let threads = lignes.iter().position(|l| *l == annonce);
        let fin = lignes.iter().position(|l| l == "uciok").unwrap();
        assert!(
            threads.is_some_and(|t| t < fin),
            "Threads annoncé avant uciok"
        );

        let mut moteur = Engine::new();
        let fils = |m: &Engine| m.search.as_ref().unwrap().threads();
        assert_eq!(fils(&moteur), 1, "un fil par défaut");
        assert!(moteur.handle("setoption name Threads value 3"));
        assert_eq!(fils(&moteur), 3);
        assert!(moteur.handle("setoption name threads value 2"));
        assert_eq!(fils(&moteur), 2, "le nom d'une option ignore la casse");
        assert!(moteur.handle("setoption name Threads value deux"));
        assert_eq!(fils(&moteur), 2, "une valeur illisible ne change rien");
    }

    #[test]
    fn le_pari_se_convertit_sur_le_plateau_dapres() {
        // Les noirs peuvent roquer après le coup blanc : cozy-chess note le
        // petit roque noir e8h8, UCI attend e8g8. Converti sur la RACINE, où
        // c'est aux blancs de jouer, le coup serait illégal — et le pari
        // disparaîtrait sans bruit, ou sortirait en notation interne.
        let racine: cozy_chess::Board = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1".parse().unwrap();
        let meilleur = cozy_chess::util::parse_uci_move(&racine, "a1a2").unwrap();
        let mut apres = racine.clone();
        apres.play_unchecked(meilleur);
        let roque = cozy_chess::util::parse_uci_move(&apres, "e8g8").unwrap();
        assert_eq!(
            bestmove_line(&racine, Some(meilleur), Some(roque)),
            "bestmove a1a2 ponder e8g8"
        );
    }

    #[test]
    fn un_pari_illegal_ou_absent_disparait_de_bestmove() {
        let racine = cozy_chess::Board::default();
        let e4 = cozy_chess::util::parse_uci_move(&racine, "e2e4").unwrap();
        assert_eq!(bestmove_line(&racine, Some(e4), None), "bestmove e2e4");
        // Un « pari » qui n'est pas un coup noir légal après e4.
        assert_eq!(
            bestmove_line(&racine, Some(e4), Some(e4)),
            "bestmove e2e4",
            "un pari illégal ne sort jamais"
        );
        assert_eq!(bestmove_line(&racine, None, None), "bestmove 0000");
    }

    #[test]
    fn ponderhit_et_stop_baissent_le_drapeau_de_ponder() {
        let mut moteur = Engine::new();
        assert!(moteur.handle("position startpos moves e2e4 e7e5"));
        assert!(moteur.handle("go ponder wtime 60000 btime 60000"));
        assert!(
            moteur.pondering.load(Ordering::Relaxed),
            "`go ponder` lève le drapeau AVANT de lancer le fil"
        );
        assert!(moteur.handle("ponderhit"));
        assert!(
            !moteur.pondering.load(Ordering::Relaxed),
            "ponderhit le baisse"
        );
        // Et ponderhit n'est PAS un stop : l'adversaire a joué le coup parié,
        // la recherche continue jusqu'à son échéance. Un `ponderhit` qui
        // arrêterait tout jouerait chaque coup prédit avec la profondeur du
        // seul temps adverse — le cas le plus fréquent, 66 % des coups.
        assert!(
            !moteur.stop.load(Ordering::Relaxed),
            "ponderhit ne doit pas arrêter la recherche"
        );

        assert!(moteur.handle("go ponder wtime 60000 btime 60000"));
        assert!(moteur.pondering.load(Ordering::Relaxed));
        assert!(moteur.handle("stop"));
        assert!(!moteur.pondering.load(Ordering::Relaxed), "stop aussi");

        assert!(moteur.handle("go wtime 60000 btime 60000"));
        assert!(
            !moteur.pondering.load(Ordering::Relaxed),
            "un go ordinaire ne pondère pas"
        );
        assert!(!moteur.handle("quit"));
    }

    #[test]
    fn seul_quit_termine_la_boucle() {
        // `handle` rend `false` pour arrêter la boucle. Supprimer le bras
        // `quit` passait inaperçu : le pilote de test ferme stdin juste après,
        // donc la boucle s'arrêtait de toute façon.
        let mut moteur = Engine::new();
        assert!(moteur.handle("uci"), "uci poursuit la session");
        assert!(moteur.handle("isready"), "isready poursuit");
        assert!(moteur.handle("commande inconnue"), "une inconnue poursuit");
        assert!(moteur.handle(""), "une ligne vide poursuit");
        assert!(!moteur.handle("quit"), "quit et lui seul termine");
    }

    #[test]
    fn stop_leve_le_drapeau_darret() {
        // Même angle mort : le pilote envoie `quit` après chaque script, ce qui
        // arrête aussi la recherche. Le drapeau se regarde donc directement.
        let mut moteur = Engine::new();
        assert!(moteur.handle("position startpos"));
        assert!(moteur.handle("go infinite"));
        assert!(
            !moteur.stop.load(Ordering::Relaxed),
            "`go` remet le drapeau à zéro"
        );
        assert!(moteur.handle("stop"));
        assert!(
            moteur.stop.load(Ordering::Relaxed),
            "`stop` doit lever le drapeau, sans quoi `go infinite` ne finit jamais"
        );
    }

    #[test]
    fn setoption_rejoint_le_fil_de_recherche_et_agit() {
        // `setoption` passe par `abort_search_keeping`, qui rejoint le fil
        // ouvrier et range l'objet `Search`. C'est observable, là où le
        // redimensionnement de la table ne l'est pas.
        //
        // Deux mutants survivaient ici : la suppression du bras `setoption`,
        // et le remplacement du corps de `set_option` par `()`. Les deux
        // laissent le fil ouvrier en place, donc cette seule assertion les
        // attrape tous les deux.
        let mut moteur = Engine::new();
        assert!(moteur.handle("position startpos"));
        assert!(moteur.handle("go depth 4"));
        assert!(moteur.worker.is_some(), "une recherche est en cours");

        assert!(moteur.handle("setoption name Hash value 1"));
        assert!(
            moteur.worker.is_none(),
            "setoption doit rejoindre le fil ouvrier"
        );
        assert!(
            moteur.search.is_some(),
            "et conserver l'objet Search pour lui appliquer l'option"
        );
    }

    #[test]
    fn chaque_parametre_de_go_est_lu() {
        // Un test de mutation a montré le 15 sept. 2026 que les NEUF bras de
        // ce match pouvaient être supprimés un par un sans qu'un seul test
        // bronche. Chaque assertion ci-dessous en garde un.
        let (l, perft) =
            go("wtime 1 btime 2 winc 3 binc 4 movestogo 5 movetime 6 depth 7 nodes 8 infinite");
        assert_eq!(l.wtime, Some(1), "wtime");
        assert_eq!(l.btime, Some(2), "btime");
        assert_eq!(l.winc, Some(3), "winc");
        assert_eq!(l.binc, Some(4), "binc");
        assert_eq!(l.movestogo, Some(5), "movestogo");
        assert_eq!(l.movetime, Some(6), "movetime");
        assert_eq!(l.depth, Some(7), "depth");
        assert_eq!(l.nodes, Some(8), "nodes");
        assert!(l.infinite, "infinite");
        assert_eq!(perft, None);
    }

    #[test]
    fn un_go_nu_ne_contraint_rien() {
        // Le pendant du test précédent : sans lui, une analyse qui remplirait
        // tous les champs quoi qu'il arrive passerait.
        assert_eq!(go(""), (Limits::default(), None));
        // `ponder` était ignoré tant que le moteur ne pondérait pas ; il est
        // lu depuis qu'il pondère. Ce qui reste vrai, et que ce test garde :
        // il ne contraint RIEN d'autre — ni pendule, ni profondeur.
        assert_eq!(
            go("ponder"),
            (
                Limits {
                    ponder: true,
                    ..Limits::default()
                },
                None
            )
        );
    }

    #[test]
    fn go_perft_se_distingue_dune_recherche() {
        let (l, perft) = go("perft 4");
        assert_eq!(perft, Some(4));
        assert_eq!(l, Limits::default(), "perft n'impose aucune contrainte");
    }

    #[test]
    fn un_parametre_mal_forme_est_ignore_sans_casser_les_autres() {
        // « depth abc » doit donner une recherche, pas un silence.
        let (l, _) = go("depth abc movetime 50");
        assert_eq!(l.depth, None);
        assert_eq!(l.movetime, Some(50), "le paramètre suivant reste lu");
    }

    #[test]
    fn un_jeton_inconnu_nest_pas_pris_pour_une_valeur() {
        // `searchmoves e2e4` n'est pas géré : le moteur doit ignorer le jeton
        // sans avaler la suite.
        let (l, _) = go("searchmoves e2e4 depth 3");
        assert_eq!(l.depth, Some(3));
    }

    #[test]
    fn le_nom_et_la_valeur_dune_option_sont_extraits() {
        let mots: Vec<&str> = "name Hash value 64".split_whitespace().collect();
        assert_eq!(
            parse_option(&mots),
            Some(("Hash".to_owned(), Some("64".to_owned())))
        );
    }

    #[test]
    fn un_nom_doption_en_plusieurs_mots_est_recolle() {
        // Le protocole autorise les noms à espaces ; les recoller est
        // exactement ce que l'arithmétique d'indices de `parse_option` fait,
        // et trois de ses mutations survivaient sans ce test.
        let mots: Vec<&str> = "name Move Overhead value 30".split_whitespace().collect();
        assert_eq!(
            parse_option(&mots),
            Some(("Move Overhead".to_owned(), Some("30".to_owned())))
        );
    }

    #[test]
    fn une_valeur_a_espaces_se_lit_en_entier() {
        // Un chemin de fichier en contient volontiers : n'en garder que le
        // premier mot chargerait un autre fichier, ou aucun.
        let mots: Vec<&str> = "name EvalFile value /tmp/mon reseau.bin"
            .split_whitespace()
            .collect();
        assert_eq!(
            parse_option(&mots),
            Some((
                "EvalFile".to_owned(),
                Some("/tmp/mon reseau.bin".to_owned())
            ))
        );
        let vide: Vec<&str> = "name EvalFile value".split_whitespace().collect();
        assert_eq!(parse_option(&vide), Some(("EvalFile".to_owned(), None)));
    }

    /// Un fichier temporaire propre au test, effacé en sortant de portée.
    struct Fichier(std::path::PathBuf);

    impl Fichier {
        fn avec(nom: &str, octets: &[u8]) -> Self {
            let chemin =
                std::env::temp_dir().join(format!("shallowred-{}-{nom}", std::process::id()));
            std::fs::write(&chemin, octets).unwrap();
            Self(chemin)
        }

        fn chemin(&self) -> String {
            self.0.display().to_string()
        }
    }

    impl Drop for Fichier {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn reseau_aleatoire() -> Vec<u8> {
        use crate::nnue::testing::{file_of, random_values};
        file_of(&random_values(21, 40, 20))
    }

    #[test]
    fn un_reseau_se_charge_ou_se_refuse_avec_sa_raison() {
        let embarque = nnue::embedded().unwrap();
        for defaut in [
            None,
            Some(""),
            Some("  "),
            Some("<empty>"),
            Some("<embedded>"),
        ] {
            assert!(
                load_network(defaut)
                    .unwrap()
                    .is_some_and(|reseau| Arc::ptr_eq(&reseau, &embarque)),
                "{defaut:?} : le réseau embarqué"
            );
        }
        assert!(
            load_network(Some("<none>")).unwrap().is_none(),
            "<none> : l'évaluation faite main"
        );
        let bon = Fichier::avec("bon.bin", &reseau_aleatoire());
        assert!(load_network(Some(&bon.chemin())).unwrap().is_some());

        let tronque = Fichier::avec("tronque.bin", &[0; 64]);
        let erreur = load_network(Some(&tronque.chemin())).err().unwrap();
        assert!(erreur.contains("64 octets"), "{erreur}");
        let absent = load_network(Some("/nulle/part/reseau.bin")).err().unwrap();
        assert!(absent.starts_with("/nulle/part/reseau.bin"), "{absent}");
    }

    #[test]
    fn evalfile_est_annonce_embarque_avant_uciok() {
        let lignes = identification();
        let annonce = lignes
            .iter()
            .position(|l| l == "option name EvalFile type string default <embedded>");
        let fin = lignes.iter().position(|l| l == "uciok").unwrap();
        assert!(
            annonce.is_some_and(|a| a < fin),
            "EvalFile annoncé avant uciok"
        );
    }

    #[test]
    fn evalfile_branche_le_reseau_et_un_refus_ne_change_rien() {
        // Chaque évaluation se reconnaît à ce qu'elle dit de la position
        // initiale, calculé ici plutôt que recopié : le réseau embarqué, le
        // réseau aléatoire du fichier, la faite main. Trois valeurs
        // distinctes, sans quoi le test ne distinguerait rien.
        let depart = cozy_chess::Board::default();
        let dit = |reseau: &Network| reseau.evaluate(&reseau.refresh(&depart), &depart);
        let embarque = dit(&nnue::embedded().unwrap());
        let aleatoire = dit(&Network::from_bytes(&reseau_aleatoire()).unwrap());
        let faite_main = crate::eval::evaluate(&depart, &crate::eval::Params::DEFAULT);
        assert!(embarque != aleatoire && embarque != faite_main && aleatoire != faite_main);

        let reseau = Fichier::avec("reseau un.bin", &reseau_aleatoire());
        let tronque = Fichier::avec("tronque deux.bin", &[0; 64]);
        let mut moteur = Engine::new();
        let evalue = |m: &Engine| m.search.as_ref().unwrap().evaluate(&depart);
        assert_eq!(evalue(&moteur), embarque, "le réseau embarqué par défaut");

        let charger = |m: &mut Engine, valeur: &str| {
            assert!(m.handle(&format!("setoption name EvalFile value {valeur}")));
        };
        charger(&mut moteur, "<none>");
        assert_eq!(evalue(&moteur), faite_main, "<none> rend la faite main");
        charger(&mut moteur, &reseau.chemin());
        assert_eq!(
            evalue(&moteur),
            aleatoire,
            "un chemin à espaces se lit en entier"
        );
        // Refusé : ni retour silencieux au défaut, ni autre réseau.
        charger(&mut moteur, &tronque.chemin());
        assert_eq!(evalue(&moteur), aleatoire);
        charger(&mut moteur, "/nulle/part/reseau.bin");
        assert_eq!(evalue(&moteur), aleatoire);
        charger(&mut moteur, "<embedded>");
        assert_eq!(evalue(&moteur), embarque, "<embedded> rend le défaut");
        assert!(moteur.handle(&format!(
            "setoption name evalfile value {}",
            reseau.chemin()
        )));
        assert_eq!(
            evalue(&moteur),
            aleatoire,
            "le nom d'une option ignore la casse"
        );
        assert!(moteur.handle("setoption name EvalFile value"));
        assert_eq!(evalue(&moteur), embarque, "sans valeur, le défaut");
        charger(&mut moteur, "<none>");
        charger(&mut moteur, "<empty>");
        assert_eq!(evalue(&moteur), embarque, "la chaîne vide rend le défaut");
    }

    #[test]
    fn une_option_sans_valeur_rend_un_nom_sans_valeur() {
        let mots: Vec<&str> = "name Ponder".split_whitespace().collect();
        assert_eq!(parse_option(&mots), Some(("Ponder".to_owned(), None)));
    }

    #[test]
    fn une_option_sans_mot_cle_name_est_refusee() {
        // C'est ce qui distingue `==` de `!=` dans la recherche du mot-clé.
        let mots: Vec<&str> = "Hash value 64".split_whitespace().collect();
        assert_eq!(parse_option(&mots), None);
    }

    #[test]
    fn la_variante_est_convertie_coup_par_coup() {
        // `pv_to_uci` pouvait rendre la chaîne vide, ou « xyzzy », sans qu'un
        // test bronche : l'interface aurait affiché une variante muette.
        let plateau = cozy_chess::Board::default();
        let coups: Vec<cozy_chess::Move> = ["e2e4", "e7e5", "g1f3"]
            .iter()
            .scan(plateau.clone(), |b, uci| {
                let mv = cozy_chess::util::parse_uci_move(b, uci).unwrap();
                b.play_unchecked(mv);
                Some(mv)
            })
            .collect();
        assert_eq!(pv_to_uci(&plateau, &coups), "e2e4 e7e5 g1f3");
        assert_eq!(pv_to_uci(&plateau, &[]), "", "une variante vide reste vide");
    }

    #[test]
    fn la_variante_se_coupe_au_premier_coup_illegal() {
        // La garde de légalité : sans elle, un coup incohérent glissé par la
        // table produirait du charabia au lieu d'une variante tronquée.
        let plateau = cozy_chess::Board::default();
        let legal = cozy_chess::util::parse_uci_move(&plateau, "e2e4").unwrap();

        // Après e2e4 le trait est aux NOIRS, donc tout coup blanc y est
        // illégal — e4e5 par exemple. Vérifié par exécution : ma première
        // version prenait d7d5, qui est au contraire parfaitement légal là.
        let mut apres = plateau.clone();
        apres.play_unchecked(legal);
        let illegal = cozy_chess::Move {
            from: cozy_chess::Square::E4,
            to: cozy_chess::Square::E5,
            promotion: None,
        };
        assert!(
            !apres.is_legal(illegal),
            "le coup doit être illégal APRÈS e2e4, pas avant"
        );
        assert_eq!(pv_to_uci(&plateau, &[legal, illegal]), "e2e4");
    }

    #[test]
    fn le_roque_est_rendu_en_notation_uci_et_non_roi_prend_tour() {
        // L'invariant le plus coûteux du projet : cozy-chess encode le roque
        // e1h1, UCI attend e1g1.
        let plateau: cozy_chess::Board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQK2R w KQkq - 0 1"
            .parse()
            .unwrap();
        let roque = cozy_chess::util::parse_uci_move(&plateau, "e1g1").unwrap();
        assert_eq!(roque.to, cozy_chess::Square::H1, "encodage interne");
        assert_eq!(pv_to_uci(&plateau, &[roque]), "e1g1", "sortie UCI");
    }

    /// Le dossier des tables des tests (ADR-0047, point 7).
    fn tables_des_tests() -> String {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("syzygy")
            .display()
            .to_string()
    }

    #[test]
    fn syzygypath_est_annonce_vide_avant_uciok() {
        let lignes = identification();
        let annonce = lignes
            .iter()
            .position(|l| l == "option name SyzygyPath type string default <empty>");
        let fin = lignes.iter().position(|l| l == "uciok").unwrap();
        assert!(
            annonce.is_some_and(|a| a < fin),
            "SyzygyPath annoncé avant uciok"
        );
    }

    #[test]
    fn les_tables_se_chargent_ou_se_refusent_avec_leur_raison() {
        for vide in [None, Some(""), Some("<empty>"), Some("  <empty> ")] {
            assert!(load_tablebases(vide).unwrap().is_none(), "{vide:?}");
        }
        let tables = load_tablebases(Some(&tables_des_tests())).unwrap().unwrap();
        assert_eq!((tables.files(), tables.max_pieces()), (10, 3));
        let refus = load_tablebases(Some("/nulle/part")).unwrap_err();
        assert!(refus.starts_with("/nulle/part : "), "{refus}");
    }

    #[test]
    fn syzygypath_branche_les_tables_et_un_refus_ne_change_rien() {
        let mut moteur = Engine::new();
        let fichiers = |m: &Engine| m.search.as_ref().unwrap().tablebases().map(|t| t.files());
        assert_eq!(fichiers(&moteur), None, "aucune table par défaut");

        let dossier = tables_des_tests();
        assert!(moteur.handle(&format!("setoption name SyzygyPath value {dossier}")));
        assert_eq!(fichiers(&moteur), Some(10));
        // Refusés : un dossier absent, un dossier sans table. Les tables
        // d'avant restent.
        assert!(moteur.handle("setoption name SyzygyPath value /nulle/part"));
        assert_eq!(fichiers(&moteur), Some(10));
        let dossier_vide =
            std::env::temp_dir().join(format!("shallowred-{}-sans-tables", std::process::id()));
        std::fs::create_dir_all(&dossier_vide).unwrap();
        std::fs::write(dossier_vide.join("lisez-moi.txt"), "pas une table").unwrap();
        assert!(moteur.handle(&format!(
            "setoption name SyzygyPath value {}",
            dossier_vide.display()
        )));
        assert_eq!(fichiers(&moteur), Some(10));
        let _ = std::fs::remove_dir_all(&dossier_vide);
        // Vidées par `<empty>`, rebranchées sans égard à la casse du nom,
        // vidées encore par une valeur absente.
        assert!(moteur.handle("setoption name SyzygyPath value <empty>"));
        assert_eq!(fichiers(&moteur), None);
        assert!(moteur.handle(&format!("setoption name syzygypath value {dossier}")));
        assert_eq!(fichiers(&moteur), Some(10));
        assert!(moteur.handle("setoption name SyzygyPath value"));
        assert_eq!(fichiers(&moteur), None);
    }

    #[test]
    fn tbhits_n_apparait_qu_avec_des_tables() {
        let depart = cozy_chess::Board::default();
        let e4 = cozy_chess::util::parse_uci_move(&depart, "e2e4").unwrap();
        let mut info = Info {
            depth: 3,
            score: Score::Cp(17),
            nodes: 0,
            time_ms: 0,
            pv: vec![e4],
            hashfull: 2,
            tbhits: None,
        };
        assert_eq!(
            info_line(&depart, &info),
            "info depth 3 score cp 17 nodes 0 time 0 hashfull 2 pv e2e4"
        );
        info.tbhits = Some(5);
        info.score = Score::Mate(-2);
        assert_eq!(
            info_line(&depart, &info),
            "info depth 3 score mate -2 nodes 0 time 0 hashfull 2 tbhits 5 pv e2e4"
        );
        info.nodes = 3_000;
        info.time_ms = 2;
        assert_eq!(
            info_line(&depart, &info),
            "info depth 3 score mate -2 nodes 3000 time 2 nps 1500000 hashfull 2 tbhits 5 pv e2e4"
        );
    }
}
