//! Le pont vers les tables de finales Syzygy (ADR-0047) : charger des
//! dossiers de tables, présenter un plateau de `cozy-chess` au sondeur
//! `shakmaty-syzygy`, rendre son verdict et son coup, et traduire un verdict
//! en score de recherche.
//!
//! Rien ici ne cherche : la recherche décide où sonder, et la couche UCI ce
//! qu'on charge. Le module ne fait que répondre, sans jamais paniquer sur une
//! table absente, tronquée ou refusée — une erreur du sondeur vaut « pas de
//! résultat », et la recherche continue comme sans tables.
//!
//! # Ce qu'un sondage suppose
//!
//! - **Aucun droit de roque.** Les tables n'en connaissent pas : le sondeur
//!   refuse une telle position, et la conversion la refuse avant lui, plutôt
//!   que de lui présenter une autre position que celle qu'on cherche.
//! - **Pour le WDL, l'horloge des cinquante coups à zéro.** Le verdict de la
//!   table (gain, nulle, perte) n'est exact sous la règle des cinquante coups
//!   que juste après une prise ou un coup de pion, ce que suppose
//!   `probe_wdl_after_zeroing` ; plus loin, un gain peut s'être déjà fait
//!   rattraper par l'horloge.
//! - **Au plus autant de pièces que les tables chargées.** Le sondeur résout
//!   lui-même une prise de plus, en cherchant ; on ne le lui demande pas.
//!
//! # Le plateau, par les bitboards
//!
//! Les deux bibliothèques numérotent les cases de a1 (0) à h8 (63), rangée
//! après rangée, et un bitboard y est le même `u64` : la conversion recopie
//! les bitboards tels quels, jamais par une FEN. La case de prise en passant
//! de `cozy-chess` est une colonne, posée après chaque double pas même sans
//! pion pour prendre ; `shakmaty` la reçoit en case et ne la tient pour
//! jouable que s'il existe une prise légale.

use std::io;
use std::num::NonZeroU32;
use std::path::PathBuf;

use cozy_chess::{Board, Color, Move, Piece, Rank, Square};
use shakmaty::{
    Bitboard, ByColor, ByRole, CastlingMode, Chess, FromSetup, Role, Setup, Square as TbSquare,
};
use shakmaty_syzygy::Tablebase;

pub use shakmaty_syzygy::Wdl;

use crate::eval::{DRAW, MATE};
use crate::search::MAX_PLY;
use crate::tt::Bound;

/// Le score d'un gain de table sondé à la racine même.
///
/// **`MATE - MAX_PLY - 1`**, 29 871 : un gain de table vaut `TB_WIN - ply`,
/// de 29 743 à 29 871, au-dessus de `MATE_THRESHOLD` et de toute évaluation,
/// sous tout mat que la recherche trouve en moins de `MAX_PLY` demi-coups
/// (29 872 au moins). Ce qui traite un score au-delà du seuil comme un
/// résultat forcé s'y applique tel quel : la normalisation du ply dans la
/// table de transposition, la méfiance après un coup nul, l'arrêt de
/// l'approfondissement (ADR-0047, point 4).
pub const TB_WIN: i32 = MATE - MAX_PLY as i32 - 1;

/// Pourquoi des dossiers de tables n'ont pas été chargés.
#[derive(Debug)]
pub enum LoadError {
    /// Ce système n'a pas d'accès aux fichiers que le sondeur sache lire :
    /// `Tablebase::new` n'existe que sous Unix et Windows, et la version web
    /// du moteur (WASI) n'est ni l'un ni l'autre.
    Unsupported,
    /// Les dossiers ont été lus, et aucun ne porte une table.
    NoTables,
    /// Un dossier n'a pas pu être lu : absent, illisible, ou une table dont
    /// la taille dit qu'elle est tronquée.
    Io {
        /// Le dossier en cause.
        path: PathBuf,
        /// L'erreur du système, ou celle du sondeur.
        error: io::Error,
    },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Unsupported => {
                f.write_str("les tables de finales ne sont pas prises en charge sur ce système")
            }
            LoadError::NoTables => f.write_str("aucune table de finales dans ces dossiers"),
            LoadError::Io { path, error } => write!(f, "{} : {error}", path.display()),
        }
    }
}

/// Des tables de finales chargées, prêtes à sonder.
///
/// Les fichiers ne sont ouverts qu'au premier sondage qui les demande ; le
/// sondeur les lit par `read_at` (Unix) ou `seek_read` (Windows), sans les
/// projeter en mémoire (ADR-0047, point 1). Partageable entre fils : le
/// sondage prend `&self`.
#[derive(Debug)]
pub struct Tablebases {
    inner: Tablebase<Chess>,
    files: usize,
}

impl Tablebases {
    /// Charge les tables des dossiers de `paths`, séparés comme ceux de la
    /// variable `PATH` du système (`:` sous Unix, `;` sous Windows), par
    /// `std::env::split_paths`. Un élément vide est ignoré.
    ///
    /// # Errors
    ///
    /// [`LoadError::Io`] au premier dossier illisible, [`LoadError::NoTables`]
    /// si aucun ne porte de table, [`LoadError::Unsupported`] hors Unix et
    /// Windows.
    pub fn load(paths: &str) -> Result<Tablebases, LoadError> {
        // Une seule fonction, et sur chaque cible un seul `return` : une
        // variante écrite pour une autre cible que celle du balayage de
        // mutation y passerait pour un mutant survivant, faute d'y être
        // compilée.
        #[cfg(any(unix, windows))]
        return Tablebases::load_from_os(paths);
        #[cfg(not(any(unix, windows)))]
        return {
            let _ = paths;
            Err(LoadError::Unsupported)
        };
    }

    /// Le chargement, là où `Tablebase::new` existe.
    #[cfg(any(unix, windows))]
    fn load_from_os(paths: &str) -> Result<Tablebases, LoadError> {
        let mut inner = Tablebase::new();
        let mut files = 0;
        for path in std::env::split_paths(paths) {
            if path.as_os_str().is_empty() {
                continue;
            }
            files += inner
                .add_directory(&path)
                .map_err(|error| LoadError::Io { path, error })?;
        }
        if files == 0 {
            return Err(LoadError::NoTables);
        }
        Ok(Tablebases { inner, files })
    }

    /// Les fichiers de tables trouvés, WDL et DTZ, comptés dossier par dossier.
    pub fn files(&self) -> usize {
        self.files
    }

    /// Le plus grand nombre de pièces, rois compris, des tables chargées.
    pub fn max_pieces(&self) -> usize {
        self.inner.max_pieces()
    }

    /// Le verdict de la table pour le camp au trait, si la position s'y
    /// prête : au plus [`Self::max_pieces`] pièces, l'horloge des cinquante
    /// coups à zéro, aucun droit de roque. `None` sinon, ou si le sondage
    /// échoue (une table absente ou illisible).
    pub fn probe_wdl(&self, board: &Board) -> Option<Wdl> {
        if board.halfmove_clock() != 0 || !self.in_tables(board) {
            return None;
        }
        let position = to_shakmaty(board)?;
        self.inner.probe_wdl_after_zeroing(&position).ok()
    }

    /// Le coup que recommande la table, optimal en WDL puis en distance à la
    /// remise à zéro (DTZ), si la position s'y prête : au plus
    /// [`Self::max_pieces`] pièces et aucun droit de roque ; l'horloge, elle,
    /// peut avoir couru. `None` sinon, si le sondage échoue — le DTZ demande
    /// sa table en plus du WDL —, ou s'il n'y a aucun coup légal.
    pub fn best_move(&self, board: &Board) -> Option<Move> {
        self.root(board).map(|(mv, _)| mv)
    }

    /// Le coup de [`Self::best_move`] et le verdict qu'il tient pour le camp
    /// au trait : celui de la racine, l'horloge des cinquante coups ignorée
    /// comme le sondeur l'ignore en classant les coups. Les mêmes conditions,
    /// le même `None`.
    ///
    /// Le DTZ que rend le sondeur est celui de la position d'APRÈS le coup,
    /// vu de l'adversaire : son verdict, retourné, est celui de la racine.
    pub fn root(&self, board: &Board) -> Option<(Move, Wdl)> {
        if !self.in_tables(board) {
            return None;
        }
        let position = to_shakmaty(board)?;
        let (tb_move, dtz) = self.inner.best_move(&position).ok()??;
        let mv = from_shakmaty_move(tb_move)?;
        // Un coup illégal produit par le moteur est une faute, jamais un
        // avertissement : il dirait les deux plateaux en désaccord.
        debug_assert!(
            board.is_legal(mv),
            "coup de table illégal : {mv:?} sur {board}"
        );
        board
            .is_legal(mv)
            .then_some((mv, -Wdl::from_dtz_after_zeroing(dtz)))
    }

    /// LE CONTRÔLE DE LA RACINE (ADR-0047, point 3) : le coup que la
    /// recherche a trouvé, sauf s'il perd ce que la racine tient — `root`,
    /// ce que [`Self::root`] en a dit —, auquel cas le coup de la table.
    ///
    /// La recherche garde ses chances pratiques entre des coups qui tiennent
    /// le même verdict — une nulle où l'adversaire peut encore se tromper,
    /// une perte qui résiste le plus longtemps à ses yeux —, et la table lui
    /// interdit de lâcher une nulle ou un sauvetage par la règle des
    /// cinquante coups. Le verdict d'après le coup se lit comme le sondeur
    /// classe les coups, l'horloge ignorée. Un coup illégal, ou un sondage
    /// qui échoue, laisse le coup cherché : la table n'a alors rien à dire.
    pub fn guard_root(&self, board: &Board, searched: Move, root: (Move, Wdl)) -> Move {
        let (table_move, held) = root;
        if !board.is_legal(searched) {
            return searched;
        }
        let mut after = board.clone();
        after.play_unchecked(searched);
        let reached = to_shakmaty(&after)
            .and_then(|position| self.inner.probe_wdl_after_zeroing(&position).ok());
        match reached {
            Some(wdl) if -wdl < held => table_move,
            _ => searched,
        }
    }

    /// SONDE DE T-0042 : les filtres de [`Self::probe_wdl`], seuls — au plus
    /// [`Self::max_pieces`] pièces, l'horloge à zéro, aucun droit de roque.
    pub fn sondable(&self, board: &Board) -> bool {
        board.halfmove_clock() == 0 && self.in_tables(board)
    }

    /// Une position sans droit de roque, d'au plus autant de pièces que les
    /// tables chargées.
    fn in_tables(&self, board: &Board) -> bool {
        board.occupied().len() as usize <= self.max_pieces() && !has_castle_rights(board)
    }
}

/// Le score et la borne qu'un verdict de table vaut dans la recherche, vu du
/// camp au trait, à `ply` demi-coups de la racine (ADR-0047, point 4).
///
/// Un gain vaut `TB_WIN - ply` en borne BASSE : la table promet au moins le
/// gain, un mat trouvé vaut mieux encore. Une perte, l'opposé en borne
/// HAUTE. Une nulle, un gain maudit (*cursed win*, que la règle des
/// cinquante coups annule) et une perte bénie (*blessed loss*) sont exacts,
/// à `DRAW`, `DRAW + 1` et `DRAW - 1` : des nulles que l'adversaire peut
/// encore gâcher, d'où le centième de préférence.
pub fn score(wdl: Wdl, ply: usize) -> (i32, Bound) {
    let win = TB_WIN - ply as i32;
    match wdl {
        Wdl::Win => (win, Bound::Lower),
        Wdl::CursedWin => (DRAW + 1, Bound::Exact),
        Wdl::Draw => (DRAW, Bound::Exact),
        Wdl::BlessedLoss => (DRAW - 1, Bound::Exact),
        Wdl::Loss => (-win, Bound::Upper),
    }
}

/// La position de `board` pour le sondeur, ou `None` si elle a un droit de
/// roque — les tables n'en connaissent pas — ou si `shakmaty` la refuse.
pub fn to_shakmaty(board: &Board) -> Option<Chess> {
    if has_castle_rights(board) {
        return None;
    }
    let bits = |piece: Piece| Bitboard(board.pieces(piece).0);
    let by_role = ByRole {
        pawn: bits(Piece::Pawn),
        knight: bits(Piece::Knight),
        bishop: bits(Piece::Bishop),
        rook: bits(Piece::Rook),
        queen: bits(Piece::Queen),
        king: bits(Piece::King),
    };
    let by_color = ByColor {
        white: Bitboard(board.colors(Color::White).0),
        black: Bitboard(board.colors(Color::Black).0),
    };
    let mut setup = Setup::empty();
    setup.board = shakmaty::Board::try_from_bitboards(by_role, by_color).ok()?;
    setup.turn = match board.side_to_move() {
        Color::White => shakmaty::Color::White,
        Color::Black => shakmaty::Color::Black,
    };
    // La case que le pion adverse a sautée : la troisième rangée de son camp.
    setup.ep_square = board.en_passant().map(|file| {
        tb_square(Square::new(
            file,
            Rank::Third.relative_to(!board.side_to_move()),
        ))
    });
    setup.halfmoves = u32::from(board.halfmove_clock());
    setup.fullmoves =
        NonZeroU32::new(u32::from(board.fullmove_number())).unwrap_or(NonZeroU32::MIN);
    Chess::from_setup(setup, CastlingMode::Standard).ok()
}

/// Un coup du sondeur, en coup de `cozy-chess`. La prise en passant y est un
/// coup de pion vers la case sautée, comme ici ; le roque n'arrive jamais,
/// les positions sondées n'en ayant pas le droit.
fn from_shakmaty_move(mv: shakmaty::Move) -> Option<Move> {
    let promotion = match mv.promotion() {
        None => None,
        Some(Role::Knight) => Some(Piece::Knight),
        Some(Role::Bishop) => Some(Piece::Bishop),
        Some(Role::Rook) => Some(Piece::Rook),
        Some(Role::Queen) => Some(Piece::Queen),
        Some(Role::Pawn | Role::King) => return None,
    };
    Some(Move {
        from: cozy_square(mv.from()?),
        to: cozy_square(mv.to()),
        promotion,
    })
}

/// Un droit de roque, d'un côté ou de l'autre.
fn has_castle_rights(board: &Board) -> bool {
    Color::ALL.into_iter().any(|color| {
        let rights = board.castle_rights(color);
        rights.short.is_some() || rights.long.is_some()
    })
}

/// La même case, de `cozy-chess` à `shakmaty` : le même indice.
fn tb_square(square: Square) -> TbSquare {
    TbSquare::new(square as u32)
}

/// La même case, de `shakmaty` à `cozy-chess` : le même indice.
fn cozy_square(square: TbSquare) -> Square {
    Square::index(square.to_usize())
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::*;
    use crate::eval::MATE_THRESHOLD;
    use cozy_chess::util::display_uci_move;
    use shakmaty::{EnPassantMode, Position};
    use std::fs;
    use std::path::Path;

    /// Le dossier des dix tables à trois pièces, celles que la CI vérifie
    /// (`engine/tests/syzygy/PROVENANCE.md`).
    fn tables_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("syzygy")
    }

    fn tables() -> Tablebases {
        Tablebases::load(&tables_dir().to_string_lossy()).expect("les tables des tests se chargent")
    }

    fn board(fen: &str) -> Board {
        Board::from_fen(fen, false).expect("FEN valide")
    }

    /// Un dossier temporaire neuf, propre au test qui le nomme.
    fn scratch_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("shallowred-syzygy-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dossier temporaire");
        dir
    }

    /// Le verdict de la table sans regarder l'horloge : après un coup qui ne
    /// la remet pas à zéro, `probe_wdl` refuse de sonder.
    fn wdl_ignoring_clock(tb: &Tablebases, board: &Board) -> Option<Wdl> {
        tb.inner.probe_wdl_after_zeroing(&to_shakmaty(board)?).ok()
    }

    /// Le nombre de coups légaux selon `cozy-chess`, promotions comprises.
    fn cozy_legal_moves(board: &Board) -> usize {
        let mut n = 0;
        board.generate_moves(|moves| {
            n += moves.into_iter().count();
            false
        });
        n
    }

    #[test]
    fn les_tables_des_tests_sont_celles_de_l_auteur() {
        let dir = tables_dir();
        let listed: Vec<(String, String)> = fs::read_to_string(dir.join("sommes.txt"))
            .expect("la liste de l'auteur")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let (name, sum) = line.split_once(": ").expect("« fichier: somme »");
                (name.to_string(), sum.trim().to_string())
            })
            .collect();
        assert_eq!(listed.len(), 10, "cinq tables, en WDL et en DTZ");
        for (name, sum) in &listed {
            let bytes = fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name} : {e}"));
            let tail: String = bytes[bytes.len() - 16..]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(
                &tail, sum,
                "{name} : la somme qu'il porte n'est pas celle de l'auteur"
            );
        }
        // Dans l'autre sens : toute table du dossier est sur la liste.
        for entry in fs::read_dir(&dir).expect("le dossier des tables") {
            let name = entry
                .expect("une entrée")
                .file_name()
                .to_string_lossy()
                .into_owned();
            if name.ends_with(".rtbw") || name.ends_with(".rtbz") {
                assert!(
                    listed.iter().any(|(n, _)| *n == name),
                    "{name} n'est pas sur la liste"
                );
            }
        }
    }

    #[test]
    fn les_tables_des_tests_se_chargent() {
        let tb = tables();
        assert_eq!(
            tb.files(),
            10,
            "cinq WDL et cinq DTZ ; la provenance et la liste n'en sont pas"
        );
        assert_eq!(tb.max_pieces(), 3);
    }

    #[test]
    fn un_chemin_vide_s_ignore_entre_deux_dossiers() {
        let dir = tables_dir();
        let paths =
            std::env::join_paths([dir.clone(), PathBuf::new()]).expect("des chemins joignables");
        let tb = Tablebases::load(&paths.to_string_lossy()).expect("l'élément vide est ignoré");
        assert_eq!(tb.files(), 10);
        let twice = std::env::join_paths([dir.clone(), dir]).expect("des chemins joignables");
        let tb = Tablebases::load(&twice.to_string_lossy()).expect("deux fois le même dossier");
        assert_eq!(tb.files(), 20, "chaque dossier compte ses fichiers");
    }

    #[test]
    fn un_dossier_absent_ou_sans_table_est_refuse() {
        let absent = tables_dir().join("absent");
        match Tablebases::load(&absent.to_string_lossy()) {
            Err(LoadError::Io { path, .. }) => assert_eq!(path, absent),
            other => panic!("un dossier absent : {other:?}"),
        }
        let empty = scratch_dir("vide");
        fs::write(empty.join("lisez-moi.txt"), "pas une table").expect("un fichier");
        assert!(matches!(
            Tablebases::load(&empty.to_string_lossy()),
            Err(LoadError::NoTables)
        ));
        assert!(matches!(Tablebases::load(""), Err(LoadError::NoTables)));
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn une_table_absente_ne_rend_rien_sans_paniquer() {
        // Les seules tables de KQvK : KRvK n'a pas la sienne.
        let dir = scratch_dir("kqvk");
        for ext in ["rtbw", "rtbz"] {
            fs::copy(
                tables_dir().join(format!("KQvK.{ext}")),
                dir.join(format!("KQvK.{ext}")),
            )
            .expect("copie d'une table");
        }
        let tb = Tablebases::load(&dir.to_string_lossy()).expect("deux tables");
        assert_eq!(tb.files(), 2);
        let krk = board("8/8/8/8/8/2k5/8/K6R w - - 0 1");
        assert_eq!(tb.probe_wdl(&krk), None);
        assert_eq!(tb.best_move(&krk), None);
        // La table présente répond encore.
        assert_eq!(
            tb.probe_wdl(&board("8/8/8/8/8/2k5/8/KQ6 w - - 0 1")),
            Some(Wdl::Win)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn les_sondages_rendent_les_verdicts_des_finales() {
        let tb = tables();
        // Chaque position exécutée avant d'entrer ici (J-2026-12-04-M).
        let cases = [
            // KQvK, KRvK : gagnés au trait ; perdus pour le camp sans pièce.
            ("8/8/8/8/8/2k5/8/KQ6 w - - 0 1", Wdl::Win),
            ("8/8/8/8/8/2k5/8/KQ6 b - - 0 1", Wdl::Loss),
            ("8/8/8/8/8/2k5/8/K6R w - - 0 1", Wdl::Win),
            // KQvK où le roi noir prend la dame qui le met en échec : nulle.
            ("8/8/8/8/8/2k5/2Q5/7K b - - 0 1", Wdl::Draw),
            // KPvK : le pion promeut, gagné ; le pion de tour face au roi
            // dans le coin, nul.
            ("8/4P3/8/8/8/k7/8/4K3 w - - 0 1", Wdl::Win),
            ("k7/8/8/8/8/8/P7/K7 w - - 0 1", Wdl::Draw),
            // KBvK, KNvK : nuls.
            ("8/8/8/8/8/2k5/8/KB6 w - - 0 1", Wdl::Draw),
            ("8/8/8/8/8/3k4/8/KN6 w - - 0 1", Wdl::Draw),
        ];
        for (fen, wdl) in cases {
            assert_eq!(tb.probe_wdl(&board(fen)), Some(wdl), "{fen}");
        }
    }

    #[test]
    fn une_position_hors_des_conditions_ne_sonde_pas() {
        let tb = tables();
        // Un droit de roque, même à trois pièces.
        let castling = board("4k3/8/8/8/8/8/8/4K2R w K - 0 1");
        assert_eq!(tb.probe_wdl(&castling), None);
        assert_eq!(tb.best_move(&castling), None);
        // L'horloge des cinquante coups a couru : pas de WDL, mais le coup
        // de table, lui, se demande encore.
        let clock = board("8/8/8/8/8/2k5/8/KQ6 w - - 5 10");
        assert_eq!(tb.probe_wdl(&clock), None);
        assert!(tb.best_move(&clock).is_some());
        // Quatre pièces sur des tables de trois — alors que le sondeur, qui
        // résout les prises, y trouverait le gain par Dxh1.
        let four = board("8/8/8/8/8/2k5/8/KQ5r w - - 0 1");
        assert_eq!(tb.probe_wdl(&four), None);
        assert_eq!(tb.best_move(&four), None);
    }

    #[test]
    fn le_coup_de_table_garde_le_gain() {
        let tb = tables();
        for fen in [
            "8/8/8/8/8/2k5/8/KQ6 w - - 0 1",
            "8/8/8/8/8/2k5/8/K6R w - - 0 1",
            "8/4P3/8/8/8/k7/8/4K3 w - - 0 1",
        ] {
            let mut position = board(fen);
            let mv = tb
                .best_move(&position)
                .unwrap_or_else(|| panic!("{fen} : un coup"));
            assert!(position.is_legal(mv), "{fen}");
            position.play(mv);
            assert_eq!(
                wdl_ignoring_clock(&tb, &position),
                Some(Wdl::Loss),
                "{fen} : après {mv}"
            );
        }
        // La promotion en dame, le seul coup qui remet l'horloge à zéro en
        // gagnant, revient de `shakmaty` avec sa pièce.
        let promotion = board("8/4P3/8/8/8/k7/8/4K3 w - - 0 1");
        let mv = tb.best_move(&promotion).expect("un coup");
        assert_eq!(display_uci_move(&promotion, mv).to_string(), "e7e8q");
        // Le roi qui prend la dame sauve la nulle.
        let capture = board("8/8/8/8/8/2k5/2Q5/7K b - - 0 1");
        let mv = tb.best_move(&capture).expect("un coup");
        assert_eq!(display_uci_move(&capture, mv).to_string(), "c3c2");
    }

    fn uci(board: &Board, mv: Move) -> String {
        display_uci_move(board, mv).to_string()
    }

    fn parse(board: &Board, text: &str) -> Move {
        cozy_chess::util::parse_uci_move(board, text).expect("coup UCI")
    }

    #[test]
    fn la_racine_rend_le_coup_et_le_verdict_qu_il_tient() {
        let tb = tables();
        let cases = [
            ("8/8/8/8/8/2k5/8/KQ6 w - - 0 1", Wdl::Win),
            ("8/8/8/8/8/2k5/8/KQ6 b - - 0 1", Wdl::Loss),
            ("8/8/8/8/8/2k5/2Q5/7K b - - 0 1", Wdl::Draw),
            ("8/8/8/8/8/2k5/8/KB6 w - - 0 1", Wdl::Draw),
            // L'horloge ignorée, comme le sondeur l'ignore en classant les
            // coups : un gain reste un gain à 60 demi-coups.
            ("8/8/8/8/8/2k5/8/KQ6 w - - 60 40", Wdl::Win),
        ];
        for (fen, wdl) in cases {
            let position = board(fen);
            let (mv, held) = tb.root(&position).unwrap_or_else(|| panic!("{fen}"));
            assert_eq!(held, wdl, "{fen}");
            assert_eq!(Some(mv), tb.best_move(&position), "{fen}");
        }
        // Sans coup légal, ni coup ni verdict : le mat se dit ailleurs.
        assert_eq!(tb.root(&board("k7/1Q6/1K6/8/8/8/8/8 b - - 0 1")), None);
        assert_eq!(tb.root(&board("4k3/8/8/8/8/8/8/4K2R w K - 0 1")), None);
    }

    #[test]
    fn le_controle_de_la_racine_ne_lache_jamais_ce_qu_elle_tient() {
        let tb = tables();
        // Les Noirs tiennent la nulle en prenant la dame, et la perdent
        // partout ailleurs.
        let draw = board("8/8/8/8/8/2k5/2Q5/7K b - - 0 1");
        let root = tb.root(&draw).expect("la nulle");
        let guarded = |mv: &str| uci(&draw, tb.guard_root(&draw, parse(&draw, mv), root));
        for (mv, legal) in [
            ("c3b4", true),
            ("c3d4", true),
            ("c3c2", true),
            ("c3b3", false),
        ] {
            assert_eq!(draw.is_legal(parse(&draw, mv)), legal, "{mv}");
        }
        assert_eq!(guarded("c3b4"), "c3c2", "un coup qui perd la nulle");
        assert_eq!(guarded("c3d4"), "c3c2");
        assert_eq!(guarded("c3c2"), "c3c2");
        // Les Blancs gagnent : un coup qui laisse prendre la dame est
        // remplacé, un autre coup gagnant gardé.
        let win = board("8/8/8/8/8/2k5/8/KQ6 w - - 0 1");
        assert!(win.is_legal(parse(&win, "b1b3")) && win.is_legal(parse(&win, "b1b2")));
        let root = tb.root(&win).expect("le gain");
        assert_ne!(
            uci(&win, root.0),
            "b1b3",
            "le coup de table n'est pas la faute"
        );
        assert_eq!(
            uci(&win, tb.guard_root(&win, parse(&win, "b1b3"), root)),
            uci(&win, root.0)
        );
        assert_eq!(
            uci(&win, tb.guard_root(&win, parse(&win, "b1b2"), root)),
            "b1b2"
        );
        // Perdus de toute façon, les Noirs gardent le coup de la recherche,
        // même autre que celui de la table : ses chances pratiques.
        let loss = board("8/8/8/8/8/2k5/8/KQ6 b - - 0 1");
        let root = tb.root(&loss).expect("la perte");
        let other = ["c3c4", "c3d2", "c3d4"]
            .into_iter()
            .find(|mv| *mv != uci(&loss, root.0))
            .expect("un autre coup");
        assert!(loss.is_legal(parse(&loss, other)), "{other}");
        assert_eq!(
            uci(&loss, tb.guard_root(&loss, parse(&loss, other), root)),
            other
        );
        // Un coup illégal ne se joue pas pour être contrôlé : il revient tel
        // quel, et c'est la recherche qui en répond.
        let illegal = Move {
            from: Square::A1,
            to: Square::A3,
            promotion: None,
        };
        assert_eq!(tb.guard_root(&win, illegal, root), illegal);
    }

    #[test]
    fn une_erreur_de_chargement_se_dit_avec_son_dossier() {
        assert_eq!(
            LoadError::NoTables.to_string(),
            "aucune table de finales dans ces dossiers"
        );
        assert_eq!(
            LoadError::Unsupported.to_string(),
            "les tables de finales ne sont pas prises en charge sur ce système"
        );
        let absent = tables_dir().join("absent");
        let error = Tablebases::load(&absent.to_string_lossy()).expect_err("un dossier absent");
        let message = error.to_string();
        assert!(
            message.starts_with(&format!("{} : ", absent.display())),
            "{message}"
        );
    }

    #[test]
    fn la_conversion_rend_la_meme_position() {
        let mut after_double_push = board("4k3/4p3/8/8/8/8/8/4K3 b - - 0 1");
        after_double_push.play("e7e5".parse().expect("coup"));
        // Positions exécutées avant d'entrer ici (J-2026-12-04-M) : le
        // départ sans roque, une position du milieu de partie, des finales,
        // une prise en passant jouable de chaque camp, et une colonne de
        // prise en passant posée sans pion pour prendre.
        let positions = [
            board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1"),
            board("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1"),
            board("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"),
            board("8/8/8/8/8/2k5/8/KQ6 b - - 0 1"),
            board("8/8/8/8/8/2k5/8/KQ5r w - - 0 1"),
            board("4k3/8/8/3Pp3/8/8/8/4K3 w - e6 0 1"),
            board("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1"),
            after_double_push.clone(),
        ];
        for cozy in positions {
            let tb = to_shakmaty(&cozy).unwrap_or_else(|| panic!("{cozy} : convertie"));
            assert_eq!(tb.legal_moves().len(), cozy_legal_moves(&cozy), "{cozy}");
            let white = cozy.side_to_move() == Color::White;
            assert_eq!(tb.turn() == shakmaty::Color::White, white, "{cozy}");
            assert_eq!(tb.halfmoves(), u32::from(cozy.halfmove_clock()), "{cozy}");
            assert_eq!(
                tb.fullmoves().get(),
                u32::from(cozy.fullmove_number()),
                "{cozy}"
            );
            assert_eq!(tb.board().occupied().0, cozy.occupied().0, "{cozy}");
            // La case de prise en passant, quand la prise se joue.
            let playable = tb.ep_square(EnPassantMode::Legal).map(|sq| sq.to_usize());
            let cozy_ep = cozy.en_passant().map(|file| {
                Square::new(file, Rank::Third.relative_to(!cozy.side_to_move())) as usize
            });
            let mut ep_capture = false;
            cozy.generate_moves(|moves| {
                ep_capture |= moves.piece == Piece::Pawn
                    && moves.into_iter().any(|mv| Some(mv.to as usize) == cozy_ep);
                false
            });
            assert_eq!(playable, cozy_ep.filter(|_| ep_capture), "{cozy}");
        }
        // Les deux prises en passant jouables le sont des deux côtés.
        let ep = to_shakmaty(&board("4k3/8/8/3Pp3/8/8/8/4K3 w - e6 0 1")).expect("convertie");
        assert_eq!(ep.ep_square(EnPassantMode::Legal), Some(TbSquare::E6));
        // Après e7e5, `cozy-chess` pose la colonne e ; personne ne peut prendre.
        assert!(after_double_push.en_passant().is_some());
        let tb = to_shakmaty(&after_double_push).expect("convertie");
        assert_eq!(tb.ep_square(EnPassantMode::Legal), None);
    }

    #[test]
    fn un_droit_de_roque_ne_se_convertit_pas() {
        for fen in [
            "4k3/8/8/8/8/8/8/4K2R w K - 0 1",
            "r3k3/8/8/8/8/8/8/4K3 w q - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        ] {
            assert!(to_shakmaty(&board(fen)).is_none(), "{fen}");
        }
    }

    #[test]
    fn un_coup_du_sondeur_se_traduit_case_pour_case() {
        use shakmaty::Move as TbMove;
        let normal = |from, to, promotion| TbMove::Normal {
            role: Role::Pawn,
            from,
            capture: None,
            to,
            promotion,
        };
        let cases = [
            (
                normal(TbSquare::E7, TbSquare::E8, None),
                Square::E7,
                Square::E8,
                None,
            ),
            (
                normal(TbSquare::A2, TbSquare::H8, None),
                Square::A2,
                Square::H8,
                None,
            ),
            (
                normal(TbSquare::B7, TbSquare::B8, Some(Role::Knight)),
                Square::B7,
                Square::B8,
                Some(Piece::Knight),
            ),
            (
                normal(TbSquare::C7, TbSquare::C8, Some(Role::Bishop)),
                Square::C7,
                Square::C8,
                Some(Piece::Bishop),
            ),
            (
                normal(TbSquare::D2, TbSquare::D1, Some(Role::Rook)),
                Square::D2,
                Square::D1,
                Some(Piece::Rook),
            ),
            (
                normal(TbSquare::G2, TbSquare::G1, Some(Role::Queen)),
                Square::G2,
                Square::G1,
                Some(Piece::Queen),
            ),
            (
                TbMove::EnPassant {
                    from: TbSquare::D5,
                    to: TbSquare::E6,
                },
                Square::D5,
                Square::E6,
                None,
            ),
        ];
        for (tb_move, from, to, promotion) in cases {
            assert_eq!(
                from_shakmaty_move(tb_move),
                Some(Move {
                    from,
                    to,
                    promotion
                }),
                "{tb_move:?}"
            );
        }
        // Ce qu'aucune table ne rend : une promotion en roi, un parachutage.
        assert_eq!(
            from_shakmaty_move(normal(TbSquare::E7, TbSquare::E8, Some(Role::King))),
            None
        );
        assert_eq!(
            from_shakmaty_move(TbMove::Put {
                role: Role::Queen,
                to: TbSquare::E4
            }),
            None
        );
    }

    #[test]
    fn un_verdict_se_traduit_en_score_et_en_borne() {
        assert_eq!(TB_WIN, 29_871);
        assert!(
            TB_WIN - MAX_PLY as i32 > MATE_THRESHOLD,
            "au-dessus de toute évaluation"
        );
        assert!(TB_WIN < MATE - MAX_PLY as i32, "sous tout mat trouvé");
        assert_eq!(score(Wdl::Win, 0), (TB_WIN, Bound::Lower));
        assert_eq!(score(Wdl::Win, 3), (29_868, Bound::Lower));
        assert_eq!(score(Wdl::Loss, 3), (-29_868, Bound::Upper));
        assert_eq!(score(Wdl::Loss, 0), (-TB_WIN, Bound::Upper));
        assert_eq!(score(Wdl::Draw, 7), (DRAW, Bound::Exact));
        assert_eq!(score(Wdl::CursedWin, 7), (DRAW + 1, Bound::Exact));
        assert_eq!(score(Wdl::BlessedLoss, 7), (DRAW - 1, Bound::Exact));
    }
}
