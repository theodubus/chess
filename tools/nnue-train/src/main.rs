//! Entraîne le réseau NNUE de ShallowRed (B4, chantier A21, étape 3) — sur la
//! carte graphique de Théo : bullet n'entraîne que sur GPU.
//!
//! Trois temps, et le programme refuse de passer au suivant si le précédent
//! échoue :
//!
//! 1. **Relire les données** jusqu'au dernier octet, fichier par fichier, et
//!    compter parties et positions. Les artefacts de génération n'ont jamais
//!    pu être relus depuis le conteneur de session ; leurs comptes doivent
//!    retomber sur les résumés des jobs (`tools/README.md`, section A21), et
//!    `--attendu PARTIES:POSITIONS` fait refuser un écart. Un binpack, lui,
//!    n'a pas de compte attendu : il se relit bloc par bloc, et un
//!    échantillon **ajuste l'échelle de ses scores** — refusée si elle n'est
//!    pas celle que la conversion de Leela annonce ([`LEELA_SCALE`]).
//! 2. **Entraîner**, selon `examples/progression/1_simple.rs` de bullet au
//!    commit épinglé — le premier pas que bullet recommande —, sur les
//!    fichiers viriformat entrelacés, filtrés par le filtre par défaut de
//!    `viriformat` ; ou sur des binpacks, filtrés comme dans
//!    `examples/simple.rs` du même commit. L'architecture vient des
//!    constantes du MOTEUR : les changer d'un côté les change de l'autre —
//!    largeur, seaux, couches, et menaces ([`threats`], B-0117).
//!    `--depuis DOSSIER` repart d'un point de sauvegarde de bullet — ré-
//!    entraîner un réseau déjà bon, comme Stockfish sur les données de
//!    Leela. **Au pas plein par défaut, il ré-entraîne plus qu'il n'affine**
//!    : N2L et N4L finissaient à la perte de L0 (`tools/README.md`, n° 20) ;
//!    `--pas` réduit le pas de départ, pour un vrai réglage fin. `--wdl` règle
//!    le poids du résultat de la partie dans la cible, 0,75 depuis le premier
//!    réseau sans avoir jamais été mesuré. Les réglages de la séance C — les
//!    défauts de l'exemple, jamais mesurés ici (les réglages ouverts du
//!    réseau, F-0009 dans `memory/canonical.md`) — : `--pas-final` le pas final en fraction du pas
//!    de départ (0,3⁵), `--wdl-final` un poids du résultat qui varie en ligne
//!    droite jusqu'à cette valeur, `--perte` l'exposant de l'écart (2, 2.5 ou
//!    3), `--lot` les positions d'un lot — un superlot garde les siennes —,
//!    `--ply-min` le premier demi-coup gardé de nos données (16). Sans eux,
//!    la recette de tous nos réseaux au bit près. `--etape
//!    SUPERLOTS:PAS:PAS:WDL:WDL`, répétée, écrit la recette en étapes de
//!    l'exemple avancé de bullet (B-0123) : le pas et le poids du résultat
//!    en ligne droite dans chaque étape ; elle remplace `--superlots`,
//!    `--pas`, `--pas-final`, `--wdl` et `--wdl-final` ([`Stages`]).
//! 3. **Confronter** le réseau quantifié, rechargé par le chargeur du moteur,
//!    à ce que l'entraîneur lui-même en dit, position par position. C'est la
//!    seule vérification de bout en bout que les entrées du moteur sont
//!    celles de l'entraînement : un réseau mal indexé ne fait rien planter,
//!    il joue mal.
//!
//! ```text
//! cargo run --release --features cuda -- [--attendu P:N] [--superlots 40]
//!     [--sortie checkpoints] [--memoire 1024] [--fils 4] [--depuis DOSSIER]
//!     [--pas 0.001] [--wdl 0.75] [--melange PART] [--pas-final 0.00243]
//!     [--wdl-final W] [--perte 2] [--lot 16384] [--ply-min 16]
//!     [--etape SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN]...
//!     DOSSIER_OU_FICHIER...
//! ```
//!
//! Un dossier donne tous ses fichiers `.vf` et `.binpack`, triés par nom.
//! **Les deux formats ne se mélangent que sur demande** : leurs scores n'ont
//! pas la même échelle ([`Format::eval_scale`]), et un mélange par mégarde
//! fausserait la cible. `--melange PART` les mêle (n° 20, (b)) : PART des
//! positions vues viennent des binpacks, ramenées à notre échelle
//! ([`MixedReader`]).

use std::fs::File;
use std::io::{BufReader, Seek};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc;

use bullet_lib::game::formats::bulletformat::ChessBoard;
use bullet_lib::game::inputs::{Chess768, ChessBucketsMirrored, SparseInputType};
use bullet_lib::game::outputs::{MaterialCount, OutputBuckets};
use bullet_lib::nn::optimiser::{AdamW, AdamWOptimiser, AdamWParams};
use bullet_lib::nn::{InitSettings, ModelNode, Shape};
use bullet_lib::trainer::save::SavedFormat;
use bullet_lib::trainer::schedule::lr::LrScheduler;
use bullet_lib::trainer::schedule::wdl::WdlScheduler;
use bullet_lib::trainer::schedule::{TrainingSchedule, TrainingSteps, lr, wdl};
use bullet_lib::trainer::settings::LocalSettings;
use bullet_lib::value::loader::sfbinpack::{MoveType, PieceType, TrainingDataEntry};
use bullet_lib::value::loader::viribinpack::{Filter, Game};
use bullet_lib::value::loader::{SfBinpackLoader, ViriBinpackLoader, ViriFilter};
use bullet_lib::value::{ValueTrainer, ValueTrainerBuilder};
use bullet_trainer::reader::DataReader;
use cozy_chess::Board;
use sfbinpack::{ChunkReader, read_chunk_into};
use shallowred::nnue::{ARCH, Arch, BYTE_RANGE, HIDDEN, Layers, Network, QA, QB, QL1, SCALE};

mod threats;

use threats::ThreatTrainer;

/// Identifiant des points de sauvegarde : `<sortie>/<identifiant>-<superlot>/`.
/// Tiré de l'architecture du MOTEUR : un réseau plus large, ou à seaux, ne
/// peut pas porter le nom de celui qu'il doit battre. Sans seaux, le nom
/// d'avant le n° 17 : `shallowred-768x128`.
fn net_id() -> String {
    let mut id = match ARCH.king_buckets {
        None => format!("shallowred-768x{HIDDEN}"),
        Some(_) => format!("shallowred-768x{}hm-{HIDDEN}", ARCH.input_buckets()),
    };
    if ARCH.threats {
        id.push_str("-menaces");
    }
    if ARCH.output_buckets > 1 {
        id.push_str(&format!("-s{}", ARCH.output_buckets));
    }
    if let Some(Layers { l1, l2, dual }) = ARCH.layers {
        id.push_str(&format!("-l{l1}x{l2}{}", if dual { "d" } else { "" }));
    }
    id
}

/// L'échelle des scores d'un binpack tiré de Leela Chess Zero, en unités de
/// score par unité de logit — la sigmoïde de la cible en dépend.
///
/// **Lue au source**, `LeelaChessZero/lc0`, `src/trainingdata/rescorer.cc`
/// (`AsNnueString`, commit `1227b4c`) : le score écrit vaut
/// `660,6 q / (1 − 0,9751875 q¹⁰)`, `q` étant l'espérance de Leela ramenée à
/// [−1, 1], gains moins pertes. Près de zéro l'espérance `(1 + q) / 2` vaut
/// `1/2 + score / 1 321,2`, et une sigmoïde d'échelle K vaut `1/2 + s / 4K` :
/// K = 330,3. Nos données, elles, portent des centièmes à l'échelle
/// [`SCALE`]. Entraîner un binpack de Leela à 400 tasserait la moitié
/// « évaluation » de la cible vers ½ ; rien ne planterait.
const LEELA_SCALE: f32 = 330.3;

/// Positions gardées par le filtre qu'échantillonne la relecture d'un
/// binpack, pour ajuster l'échelle : assez pour une estimation au pour-cent,
/// assez peu pour quelques secondes.
const SCALE_SAMPLE: usize = 2_000_000;

/// Les deux formats que le programme sait lire, et leur mélange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    /// `viriformat`, `.vf` : nos données, de `nnue-datagen`.
    Viri,
    /// Le binpack de Stockfish, `.binpack` : les données de Leela Chess Zero
    /// converties (`tools/README.md`, n° 7, levier 4).
    Binpack,
    /// Les deux, par `--melange` : les scores des binpacks ramenés à la nôtre.
    /// Jamais le format d'un fichier.
    Mixed,
}

impl Format {
    fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "vf" => Some(Self::Viri),
            "binpack" => Some(Self::Binpack),
            _ => None,
        }
    }

    /// Unités de score par unité de logit, dans la cible de bullet.
    fn eval_scale(self) -> f32 {
        match self {
            Self::Viri | Self::Mixed => SCALE as f32,
            Self::Binpack => LEELA_SCALE,
        }
    }
}

/// Un score de binpack de Leela, ramené à l'échelle de nos données : la même
/// espérance, `sigmoid(score / LEELA_SCALE) = sigmoid(ramené / SCALE)`. Le
/// filtre des binpacks écarte les scores au-delà de ±10 000, donc ±12 110 au
/// plus : un `i16` les tient ; la saturation n'est qu'une garde.
fn to_our_scale(score: i16) -> i16 {
    let scaled = (f32::from(score) * SCALE as f32 / LEELA_SCALE).round();
    scaled.clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
}

/// Taille des tranches qu'un mélange rend à l'entraîneur — qui les recoupe en
/// lots de 16 384 : la proportion y est exacte à une position près.
const MIXED_SLICE: usize = 1 << 20;

/// Nos données et celles de Leela dans le MÊME entraînement (n° 20, (b)) :
/// bullet n'a pas de chargeur mixte. Deux chargeurs tournent chacun dans son
/// fil — chacun mélange déjà son tampon —, et leurs positions s'entrelacent
/// à proportion exacte : la `k`-ième position vient de Leela tant que Leela
/// en a fourni moins de `leela_share × k`. Un lot de 16 384 porte donc la
/// part demandée, jamais une alternance de longues séries d'une seule
/// source, qui ferait osciller le gradient. Les scores de Leela passent par
/// [`to_our_scale`] : la cible se lit à [`SCALE`], une seule sigmoïde.
#[derive(Clone)]
struct MixedReader<A, B> {
    ours: A,
    leela: B,
    /// La part des positions tirées de Leela, dans ]0 ; 1[.
    leela_share: f64,
    slice: usize,
}

/// Lance `reader` dans son propre fil ; ses tampons arrivent par le canal.
/// Quand le récepteur tombe, l'envoi échoue et le chargeur s'arrête de
/// lui-même — c'est ainsi que les chargeurs de bullet s'arrêtent.
fn spawn_source<R: DataReader<ChessBoard>>(reader: R) -> mpsc::Receiver<Vec<ChessBoard>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        reader.read_chunks(0, |chunk| sender.send(chunk.to_vec()).is_err());
    });
    receiver
}

/// La position suivante d'une source, tampon par tampon ; `None` si elle
/// s'est tue — un chargeur de bullet boucle sur ses fichiers et ne se tait
/// pas, mais un fil mort ne doit pas faire boucler le mélange.
struct Source {
    receiver: mpsc::Receiver<Vec<ChessBoard>>,
    buffer: Vec<ChessBoard>,
    next: usize,
}

impl Source {
    fn new(receiver: mpsc::Receiver<Vec<ChessBoard>>) -> Self {
        Self {
            receiver,
            buffer: Vec::new(),
            next: 0,
        }
    }

    fn pop(&mut self) -> Option<ChessBoard> {
        while self.next == self.buffer.len() {
            self.buffer = self.receiver.recv().ok()?;
            self.next = 0;
        }
        self.next += 1;
        Some(self.buffer[self.next - 1])
    }
}

impl<A, B> DataReader<ChessBoard> for MixedReader<A, B>
where
    A: DataReader<ChessBoard>,
    B: DataReader<ChessBoard>,
{
    // `skip_count` sert à reprendre un entraînement au milieu de ses données ;
    // nos entraînements partent du premier superlot, et les chargeurs de
    // binpack de bullet l'ignorent déjà.
    fn read_chunks<F: FnMut(&[ChessBoard]) -> bool>(&self, _skip_count: usize, mut f: F) {
        let mut ours = Source::new(spawn_source(self.ours.clone()));
        let mut leela = Source::new(spawn_source(self.leela.clone()));
        let (mut taken, mut from_leela) = (0u64, 0u64);
        let mut slice = Vec::with_capacity(self.slice);
        loop {
            taken += 1;
            let board = if (from_leela as f64) < self.leela_share * taken as f64 {
                from_leela += 1;
                leela.pop().map(|mut board| {
                    board.score = to_our_scale(board.score);
                    board
                })
            } else {
                ours.pop()
            };
            let Some(board) = board else { return };
            slice.push(board);
            if slice.len() == self.slice {
                if f(&slice) {
                    return;
                }
                slice.clear();
            }
        }
    }
}

/// Le filtre d'un binpack : celui d'`examples/simple.rs` de bullet au commit
/// épinglé, le même esprit que le filtre par défaut de `viriformat` — ni
/// échec, ni coup tactique (prise, promotion, roque, prise en passant), rien
/// avant le seizième demi-coup, et pas de score de mat.
fn keep_binpack(entry: &TrainingDataEntry) -> bool {
    entry.ply >= 16
        && !entry.pos.is_checked(entry.pos.side_to_move())
        && entry.score.unsigned_abs() <= 10_000
        && entry.mv.mtype() == MoveType::Normal
        && entry.pos.piece_at(entry.mv.to()).piece_type() == PieceType::None
}

/// Les positions de la confrontation : celles du banc, puis d'autres au trait
/// noir — le cas où bullet retourne l'échiquier —, des finales et des
/// positions déséquilibrées. Aucune position morte : le moteur y rendrait
/// zéro quoi que dise le réseau.
const FENS: &[&str] = &[
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b KQkq - 0 1",
    "r2q1rk1/pp2bppp/2n1bn2/3p4/3P4/2NBBN2/PP3PPP/R2Q1RK1 b - - 0 1",
    "6k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1",
    "8/8/8/4k3/8/8/4KP2/8 w - - 0 1",
    "8/5pk1/6p1/8/8/1Q6/5PPP/6K1 b - - 0 1",
    // Des rois sur d'autres seaux et de l'autre côté — grands roques, rois
    // centraux, coins —, et de 2 à 32 pièces : de quoi éprouver les seaux de
    // roi et de sortie (n° 17).
    "2kr3r/ppp2ppp/2n5/8/8/2N5/PPP2PPP/2KR3R w - - 0 12",
    "r1bq1rk1/pppp1ppp/2n2n2/2b1p3/2B1P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - - 0 7",
    "8/8/4k3/3p4/3P4/4K3/8/8 w - - 0 1",
    "4k3/8/8/2K5/8/8/8/R7 w - - 0 1",
    "8/8/3k4/8/3K4/8/8/8 w - - 0 1",
    "1k6/8/8/8/8/8/8/K7 b - - 0 1",
];

/// L'écart médian admis entre le moteur et l'entraîneur, en centièmes —
/// écrit AVANT le premier entraînement. La quantification arrondit chaque
/// poids de la couche cachée à 1/255 et chaque poids de sortie à 1/64 :
/// estimé à la main, l'écart typique vaut une dizaine de centièmes. Un
/// réseau mal indexé, lui, s'écarte de l'ordre de l'évaluation elle-même.
const MEDIAN_GAP: i32 = 15;
/// L'écart maximal admis, sur les positions de [`FENS`].
const MAX_GAP: i32 = 50;

/// Le pas de départ de la décroissance en cosinus, celui de l'exemple de
/// bullet que suivent tous nos réseaux. Le pas final en vaut 0,3⁵.
const INITIAL_LR: f32 = 0.001;
/// Le poids du résultat de la partie dans la cible, le reste allant à
/// `sigmoid(score / échelle)` : celui de l'exemple, jamais mesuré ici.
const WDL: f32 = 0.75;
/// Le pas final de la décroissance, en fraction du pas de départ : 0,3⁵,
/// celui de l'exemple, jamais mesuré ici. Calculé comme l'exemple le calcule
/// plutôt qu'écrit en décimal : `0.002_43` n'est pas le même `f32`, et la
/// recette par défaut doit rester celle de tous nos réseaux au bit près.
fn default_final_lr_ratio() -> f32 {
    0.3f32.powi(5)
}
/// Les positions d'un lot, celles de l'exemple. Un superlot en compte toujours
/// `BATCH_SIZE × BATCHES_PER_SUPERBATCH`, quel que soit `--lot` : ainsi un
/// nombre de superlots reste un nombre de passes, et les recettes se
/// comparent.
const BATCH_SIZE: usize = 16_384;
const BATCHES_PER_SUPERBATCH: usize = 6104;

/// L'exposant de la perte, `|σ(sortie) − cible|^p` : 2, l'écart au carré de
/// l'exemple, jamais mesuré ici. bullet prend une fonction sans capture, d'où
/// une fonction par exposant plutôt qu'un nombre libre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LossPower {
    Two,
    TwoAndHalf,
    Three,
}

impl LossPower {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "2" => Some(Self::Two),
            "2.5" => Some(Self::TwoAndHalf),
            "3" => Some(Self::Three),
            _ => None,
        }
    }

    fn value(self) -> f32 {
        match self {
            Self::Two => 2.0,
            Self::TwoAndHalf => 2.5,
            Self::Three => 3.0,
        }
    }

    fn function(self) -> Loss {
        match self {
            Self::Two => squared_loss,
            Self::TwoAndHalf => power_loss_2_5,
            Self::Three => power_loss_3,
        }
    }
}

/// Une perte : la sortie du réseau, la cible.
type Loss = for<'a> fn(ModelNode<'a>, ModelNode<'a>) -> ModelNode<'a>;

/// La perte de tous nos réseaux, le graphe de l'exemple à l'identique.
fn squared_loss<'a>(output: ModelNode<'a>, target: ModelNode<'a>) -> ModelNode<'a> {
    output.sigmoid().squared_error(target)
}

fn power_loss_2_5<'a>(output: ModelNode<'a>, target: ModelNode<'a>) -> ModelNode<'a> {
    output.sigmoid().power_error(target, 2.5)
}

fn power_loss_3<'a>(output: ModelNode<'a>, target: ModelNode<'a>) -> ModelNode<'a> {
    output.sigmoid().power_error(target, 3.0)
}

/// Les réglages lus sur la ligne de commande.
struct Options {
    expected: Option<(u64, u64)>,
    superbatches: usize,
    output: String,
    buffer_mb: usize,
    threads: usize,
    resume: Option<PathBuf>,
    initial_lr: f32,
    /// `--pas-final` : le pas final, en fraction du pas de départ.
    final_lr_ratio: f32,
    wdl: f32,
    /// `--wdl-final` : le poids du résultat au dernier superlot, s'il varie.
    wdl_end: Option<f32>,
    loss: LossPower,
    batch_size: usize,
    /// `--ply-min` : le premier demi-coup gardé, nos données seulement.
    min_ply: u32,
    /// `--melange` : la part de Leela, si les deux formats se mêlent.
    leela_share: Option<f64>,
    /// `--etape`, dans l'ordre : vide, la recette en cosinus.
    stages: Vec<Stage>,
    /// Les options de la recette en cosinus données, que les étapes
    /// remplacent : les deux ensemble se refusent.
    cosine_options: Vec<&'static str>,
    files: Vec<PathBuf>,
    format: Format,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        expected: None,
        superbatches: 40,
        output: "checkpoints".to_owned(),
        buffer_mb: 1024,
        threads: 4,
        resume: None,
        initial_lr: INITIAL_LR,
        final_lr_ratio: default_final_lr_ratio(),
        wdl: WDL,
        wdl_end: None,
        loss: LossPower::Two,
        batch_size: BATCH_SIZE,
        min_ply: Filter::default().min_ply,
        leela_share: None,
        stages: Vec::new(),
        cosine_options: Vec::new(),
        files: Vec::new(),
        format: Format::Viri,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{name} attend une valeur"))
        };
        if let Some(name) = [
            "--superlots",
            "--pas",
            "--pas-final",
            "--wdl",
            "--wdl-final",
        ]
        .into_iter()
        .find(|name| arg == name)
        {
            options.cosine_options.push(name);
        }
        match arg.as_str() {
            "--etape" => options.stages.push(Stage::parse(&value("--etape")?)?),
            "--attendu" => {
                let text = value("--attendu")?;
                let (games, positions) = text
                    .split_once(':')
                    .ok_or("--attendu s'écrit PARTIES:POSITIONS")?;
                options.expected = Some((
                    games
                        .parse()
                        .map_err(|_| "--attendu : parties illisibles")?,
                    positions
                        .parse()
                        .map_err(|_| "--attendu : positions illisibles")?,
                ));
            }
            "--superlots" => {
                options.superbatches = value("--superlots")?
                    .parse()
                    .map_err(|_| "--superlots attend un entier")?;
            }
            "--sortie" => options.output = value("--sortie")?,
            "--memoire" => {
                options.buffer_mb = value("--memoire")?
                    .parse()
                    .map_err(|_| "--memoire attend un entier (Mio)")?;
            }
            "--fils" => {
                options.threads = value("--fils")?
                    .parse()
                    .map_err(|_| "--fils attend un entier")?;
            }
            "--depuis" => options.resume = Some(PathBuf::from(value("--depuis")?)),
            "--pas" => {
                let lr: f32 = value("--pas")?
                    .parse()
                    .map_err(|_| "--pas attend un nombre")?;
                // Au-dessus de dix fois le pas de l'exemple, une faute de
                // frappe plutôt qu'un réglage ; un NaN échoue à la comparaison.
                if !(lr > 0.0 && lr <= 10.0 * INITIAL_LR) {
                    return Err(format!("--pas {lr} : hors de ]0 ; {}]", 10.0 * INITIAL_LR));
                }
                options.initial_lr = lr;
            }
            "--wdl" => {
                let wdl: f32 = value("--wdl")?
                    .parse()
                    .map_err(|_| "--wdl attend un nombre")?;
                if !(0.0..=1.0).contains(&wdl) {
                    return Err(format!("--wdl {wdl} : hors de [0 ; 1]"));
                }
                options.wdl = wdl;
            }
            "--pas-final" => {
                let ratio: f32 = value("--pas-final")?
                    .parse()
                    .map_err(|_| "--pas-final attend un nombre")?;
                if !(ratio > 0.0 && ratio <= 1.0) {
                    return Err(format!("--pas-final {ratio} : hors de ]0 ; 1]"));
                }
                options.final_lr_ratio = ratio;
            }
            "--wdl-final" => {
                let wdl: f32 = value("--wdl-final")?
                    .parse()
                    .map_err(|_| "--wdl-final attend un nombre")?;
                if !(0.0..=1.0).contains(&wdl) {
                    return Err(format!("--wdl-final {wdl} : hors de [0 ; 1]"));
                }
                options.wdl_end = Some(wdl);
            }
            "--perte" => {
                let text = value("--perte")?;
                options.loss = LossPower::parse(&text)
                    .ok_or_else(|| format!("--perte {text} : 2, 2.5 ou 3"))?;
            }
            "--lot" => {
                let size: usize = value("--lot")?
                    .parse()
                    .map_err(|_| "--lot attend un entier")?;
                // Un superlot garde son nombre de positions : le lot doit le
                // diviser, et rester dans ce qu'une carte tient.
                let positions = BATCH_SIZE * BATCHES_PER_SUPERBATCH;
                if !(1_024..=131_072).contains(&size) || !positions.is_multiple_of(size) {
                    return Err(format!(
                        "--lot {size} : un diviseur de {positions} entre 1 024 et 131 072"
                    ));
                }
                options.batch_size = size;
            }
            "--ply-min" => {
                options.min_ply = value("--ply-min")?
                    .parse()
                    .map_err(|_| "--ply-min attend un entier")?;
                if options.min_ply > 60 {
                    return Err(format!("--ply-min {} : au-delà de 60", options.min_ply));
                }
            }
            "--melange" => {
                let share: f64 = value("--melange")?
                    .parse()
                    .map_err(|_| "--melange attend la part de Leela, un nombre")?;
                // Aux bornes, ce ne serait plus un mélange : un seul format suffit.
                if !(share > 0.0 && share < 1.0) {
                    return Err(format!("--melange {share} : hors de ]0 ; 1["));
                }
                options.leela_share = Some(share);
            }
            path => options.files.extend(data_files(Path::new(path))?),
        }
    }
    if !options.stages.is_empty() {
        if !options.cosine_options.is_empty() {
            return Err(format!(
                "--etape remplace {} : les étapes disent seules le pas, le poids du résultat et les superlots",
                options.cosine_options.join(", ")
            ));
        }
        options.superbatches = options.stages.iter().map(|stage| stage.superbatches).sum();
    }
    options.format = data_format(&options.files, options.leela_share)?;
    if options.format == Format::Binpack && options.expected.is_some() {
        return Err(
            "--attendu compte nos parties .vf ; un binpack n'a pas de compte attendu".into(),
        );
    }
    // Le filtre des binpacks est une fonction sans capture, à seize
    // demi-coups : l'option ne s'appliquerait qu'à une part des données.
    if options.format != Format::Viri && options.min_ply != Filter::default().min_ply {
        return Err("--ply-min ne règle que nos données .vf, seules".into());
    }
    Ok(options)
}

/// Le format de l'entraînement. Un seul format sans `--melange` — deux
/// échelles de scores mêlées par mégarde fausseraient la cible ; les deux
/// avec, et seulement les deux.
fn data_format(files: &[PathBuf], leela_share: Option<f64>) -> Result<Format, String> {
    if files.is_empty() {
        return Err("aucun fichier de données".into());
    }
    let (mut viri, mut binpack) = (false, false);
    for file in files {
        match Format::of(file) {
            Some(Format::Viri) => viri = true,
            Some(Format::Binpack) => binpack = true,
            _ => return Err(format!("{} : ni .vf ni .binpack", file.display())),
        }
    }
    match (viri, binpack, leela_share) {
        (true, false, None) => Ok(Format::Viri),
        (false, true, None) => Ok(Format::Binpack),
        (true, true, Some(_)) => Ok(Format::Mixed),
        (true, true, None) => Err(
            "des .vf et des .binpack mêlés : un format par entraînement, ou --melange PART".into(),
        ),
        _ => Err("--melange demande des .vf ET des .binpack".into()),
    }
}

/// Les chemins tels que les chargeurs de bullet les prennent.
fn utf8<'a>(files: &[&'a Path]) -> Result<Vec<&'a str>, String> {
    files
        .iter()
        .map(|file| file.to_str().ok_or_else(|| "chemin non UTF-8".to_owned()))
        .collect()
}

/// Les fichiers de nos données, puis ceux de Leela.
fn split_by_format(files: &[PathBuf]) -> (Vec<&Path>, Vec<&Path>) {
    let of = |wanted| {
        files
            .iter()
            .filter(|file| Format::of(file) == Some(wanted))
            .map(PathBuf::as_path)
            .collect()
    };
    (of(Format::Viri), of(Format::Binpack))
}

/// Un fichier, ou tous les `.vf` et `.binpack` d'un dossier, triés par nom.
fn data_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if !path.is_dir() {
        return Ok(vec![path.to_owned()]);
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(path)
        .map_err(|e| format!("{} : {e}", path.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|file| Format::of(file).is_some())
        .collect();
    files.sort();
    Ok(files)
}

/// Parties et positions d'un fichier viriformat, lu jusqu'au dernier octet.
/// Une partie illisible avant la fin est une erreur, pas une fin de fichier :
/// c'est ce qui distingue un fichier tronqué d'un fichier complet.
fn count(path: &Path) -> Result<(u64, u64), String> {
    let describe = |e: &dyn std::fmt::Display| format!("{} : {e}", path.display());
    let file = File::open(path).map_err(|e| describe(&e))?;
    let length = file.metadata().map_err(|e| describe(&e))?.len();
    let mut reader = BufReader::new(file);
    let (mut games, mut positions) = (0u64, 0u64);
    let mut buffer = Vec::new();
    loop {
        let at = reader.stream_position().map_err(|e| describe(&e))?;
        if at == length {
            return Ok((games, positions));
        }
        let game = Game::deserialise_from(&mut reader, buffer)
            .map_err(|e| describe(&format!("partie illisible à l'octet {at} : {e}")))?;
        games += 1;
        positions += game.moves.len() as u64;
        buffer = game.moves;
        buffer.clear();
    }
}

/// Ce que la relecture d'un binpack en dit.
#[derive(Debug, Default, PartialEq, Eq)]
struct BinpackSurvey {
    bytes: u64,
    chunks: u64,
    /// Positions décodées pour l'échantillon — pas tout le fichier : un
    /// binpack de Leela en porte des dizaines de milliards.
    decoded: u64,
}

/// Relit un binpack bloc par bloc jusqu'au dernier octet, et verse dans
/// `sample` — (score, résultat), du point de vue du trait — les positions
/// gardées par [`keep_binpack`], jusqu'à `limit`. Un bloc illisible est une
/// erreur, pas une fin de fichier : c'est ce qui distingue un fichier
/// tronqué d'un fichier complet.
fn survey_binpack(
    path: &Path,
    sample: &mut Vec<(i16, f32)>,
    limit: usize,
) -> Result<BinpackSurvey, String> {
    let describe = |e: &dyn std::fmt::Display| format!("{} : {e}", path.display());
    let file = File::open(path).map_err(|e| describe(&e))?;
    let bytes = file.metadata().map_err(|e| describe(&e))?.len();
    let mut reader = BufReader::new(file);
    let mut survey = BinpackSurvey {
        bytes,
        ..BinpackSurvey::default()
    };
    let mut chunk = Vec::new();
    loop {
        let at = reader.stream_position().map_err(|e| describe(&e))?;
        match read_chunk_into(&mut reader, &mut chunk) {
            Ok(true) => survey.chunks += 1,
            Ok(false) => break,
            Err(e) => return Err(describe(&format!("bloc illisible à l'octet {at} : {e:?}"))),
        }
        let mut entries = ChunkReader::default();
        while sample.len() < limit && entries.has_next(&chunk) {
            let entry = entries.next(&chunk);
            survey.decoded += 1;
            if keep_binpack(&entry) {
                sample.push((entry.score, f32::from(1 + entry.result) / 2.0));
            }
        }
    }
    // `has_next_chunk` de sfbinpack (0.6.5, lu) rend « pas de bloc suivant »
    // quand une position ou un `seek` échoue : une erreur d'entrée-sortie y
    // passerait pour la fin du fichier. Seul ce contrôle la verrait — aucun
    // test n'y arrive, il faudrait faire échouer un `seek`.
    let end = reader.stream_position().map_err(|e| describe(&e))?;
    if end != bytes {
        return Err(describe(&format!("{end} octets lus sur {bytes}")));
    }
    Ok(survey)
}

/// L'échelle K qui fait le mieux prédire le résultat par `sigmoid(score / K)`,
/// au sens de la perte même de l'entraînement — l'écart quadratique. Section
/// dorée sur ln K, de 50 à 5 000.
fn fit_scale(sample: &[(i16, f32)]) -> f32 {
    let loss = |k: f64| -> f64 {
        sample
            .iter()
            .map(|&(score, result)| {
                let predicted = 1.0 / (1.0 + (-f64::from(score) / k).exp());
                (predicted - f64::from(result)).powi(2)
            })
            .sum()
    };
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    let (mut low, mut high) = (50f64.ln(), 5_000f64.ln());
    let (mut a, mut b) = (high - ratio * (high - low), low + ratio * (high - low));
    let (mut loss_a, mut loss_b) = (loss(a.exp()), loss(b.exp()));
    for _ in 0..60 {
        if loss_a < loss_b {
            high = b;
            (b, loss_b) = (a, loss_a);
            a = high - ratio * (high - low);
            loss_a = loss(a.exp());
        } else {
            low = a;
            (a, loss_a) = (b, loss_b);
            b = low + ratio * (high - low);
            loss_b = loss(b.exp());
        }
    }
    ((low + high) / 2.0).exp() as f32
}

/// Refuse un binpack dont l'échelle ajustée s'écarte de plus d'un facteur
/// deux de celle de Leela : ses scores viendraient d'ailleurs — un binpack
/// généré par Stockfish lui-même, par exemple —, ou d'une autre unité, et
/// l'entraîner à [`LEELA_SCALE`] fausserait la cible sans rien faire planter.
fn check_scale(fitted: f32) -> Result<(), String> {
    if (LEELA_SCALE / 2.0..=LEELA_SCALE * 2.0).contains(&fitted) {
        Ok(())
    } else {
        Err(format!(
            "l'échelle ajustée des scores vaut {fitted:.0}, celle de la conversion de Leela \
             {LEELA_SCALE} : ces binpacks ne s'entraînent pas à cette échelle"
        ))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ÉCHEC — {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let options = parse_options(args)?;

    // ---- 1. Relire les données.
    println!("== 1. Relecture des données ==");
    let (viri, binpacks) = split_by_format(&options.files);
    if !viri.is_empty() {
        reread_viri(&viri, options.expected)?;
    }
    if !binpacks.is_empty() {
        reread_binpacks(&binpacks)?;
    }

    // ---- 2 et 3. Entraîner, puis confronter le moteur à l'entraîneur, sur
    // les entrées de l'architecture du moteur : `Chess768` sans seaux de roi,
    // `ChessBucketsMirrored` avec (n° 17).
    match ARCH.king_buckets {
        None => train_and_check(Chess768, &options),
        Some(layout) => {
            train_and_check(ChessBucketsMirrored::new(layout.map(usize::from)), &options)
        }
    }
}

/// Relit nos fichiers jusqu'au dernier octet, et confronte leurs comptes à
/// `--attendu` s'il est donné.
fn reread_viri(files: &[&Path], expected: Option<(u64, u64)>) -> Result<(), String> {
    let (mut games, mut positions) = (0u64, 0u64);
    for file in files {
        let (g, p) = count(file)?;
        println!("  {}  {g} parties  {p} positions", file.display());
        games += g;
        positions += p;
    }
    println!("  total : {games} parties, {positions} positions");
    if let Some((expected_games, expected_positions)) = expected
        && (games, positions) != (expected_games, expected_positions)
    {
        return Err(format!(
            "les données ne retombent pas sur les résumés : {games}:{positions} lus, \
             {expected_games}:{expected_positions} attendus"
        ));
    }
    Ok(())
}

/// Relit les binpacks bloc par bloc, et refuse une échelle de scores qui
/// n'est pas celle de Leela.
fn reread_binpacks(files: &[&Path]) -> Result<(), String> {
    let mut sample = Vec::new();
    let mut decoded = 0u64;
    for file in files {
        let survey = survey_binpack(file, &mut sample, SCALE_SAMPLE)?;
        println!(
            "  {}  {} octets  {} blocs",
            file.display(),
            survey.bytes,
            survey.chunks
        );
        decoded += survey.decoded;
    }
    if sample.is_empty() {
        return Err("aucune position gardée par le filtre dans l'échantillon".into());
    }
    let fitted = fit_scale(&sample);
    println!(
        "  échantillon : {} positions gardées sur {decoded} décodées ; échelle ajustée \
         {fitted:.1}, celle de la conversion de Leela {LEELA_SCALE}",
        sample.len()
    );
    check_scale(fitted)?;
    Ok(())
}

/// La recette de l'entraînement, hors du GPU pour qu'un test la lise : la
/// décroissance en cosinus de `--pas` à `--pas × --pas-final` (0,3⁵ par
/// défaut), le poids `--wdl` du résultat dans la cible — linéaire jusqu'à
/// `--wdl-final` s'il est donné —, et `--lot` positions par lot.
///
/// Le poids passe toujours par `LinearWDL` : sans `--wdl-final`, ses deux
/// bouts sont égaux, sa pente vaut zéro et chaque superlot reçoit `--wdl` au
/// bit près — la recette de tous nos réseaux, que `ConstantWDL` portait.
fn schedule(options: &Options) -> TrainingSchedule<lr::CosineDecayLR, wdl::LinearWDL> {
    TrainingSchedule {
        net_id: net_id(),
        eval_scale: options.format.eval_scale(),
        steps: steps(options),
        wdl_scheduler: wdl::LinearWDL {
            start: options.wdl,
            end: options.wdl_end.unwrap_or(options.wdl),
        },
        lr_scheduler: lr::CosineDecayLR {
            initial_lr: options.initial_lr,
            final_lr: options.initial_lr * options.final_lr_ratio,
            final_superbatch: options.superbatches,
        },
        save_rate: 10,
    }
}

/// Les lots d'un entraînement, `--superlots` superlots — la somme des
/// étapes s'il y en a —, chacun de `BATCH_SIZE × BATCHES_PER_SUPERBATCH`
/// positions quel que soit `--lot`.
fn steps(options: &Options) -> TrainingSteps {
    TrainingSteps {
        batch_size: options.batch_size,
        batches_per_superbatch: BATCH_SIZE * BATCHES_PER_SUPERBATCH / options.batch_size,
        start_superbatch: 1,
        end_superbatch: options.superbatches,
    }
}

/// Une étape de la recette en étapes (B-0123) : `superbatches` superlots,
/// le pas en ligne droite de `lr.0` à `lr.1`, le poids du résultat de
/// `wdl.0` à `wdl.1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stage {
    superbatches: usize,
    lr: (f32, f32),
    wdl: (f32, f32),
}

impl Stage {
    /// Lit `SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN`, aux bornes de
    /// `--pas` et de `--wdl`.
    fn parse(text: &str) -> Result<Self, String> {
        let fields: Vec<&str> = text.split(':').collect();
        let [superbatches, lr_start, lr_end, wdl_start, wdl_end] = fields[..] else {
            return Err(format!(
                "--etape {text} : SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN"
            ));
        };
        let superbatches: usize = superbatches
            .parse()
            .map_err(|_| format!("--etape {text} : des superlots entiers"))?;
        if superbatches == 0 {
            return Err(format!("--etape {text} : une étape d'au moins un superlot"));
        }
        let number = |field: &str| -> Result<f32, String> {
            field
                .parse()
                .map_err(|_| format!("--etape {text} : {field} n'est pas un nombre"))
        };
        let lr = (number(lr_start)?, number(lr_end)?);
        let wdl = (number(wdl_start)?, number(wdl_end)?);
        // Les bornes de `--pas` et de `--wdl` ; un NaN échoue à la comparaison.
        for pas in [lr.0, lr.1] {
            if !(pas > 0.0 && pas <= 10.0 * INITIAL_LR) {
                return Err(format!(
                    "--etape {text} : le pas {pas} hors de ]0 ; {}]",
                    10.0 * INITIAL_LR
                ));
            }
        }
        for poids in [wdl.0, wdl.1] {
            if !(0.0..=1.0).contains(&poids) {
                return Err(format!(
                    "--etape {text} : le poids du résultat {poids} hors de [0 ; 1]"
                ));
            }
        }
        Ok(Self {
            superbatches,
            lr,
            wdl,
        })
    }
}

/// La recette en étapes de l'exemple avancé de bullet
/// (`examples/advanced/main.rs` au commit épinglé, B-0123). L'exemple
/// appelle `train` une fois par étape, l'optimiseur gardé, le superlot
/// repartant de 1 : un `LinearDecayLR` pour le pas — deux à la suite, par
/// `lr::Sequence`, pour la chauffe qui monte puis redescend —, un
/// `ConstantWDL` ou un `LinearWDL` pour le poids du résultat, à la
/// longueur de l'étape. Un seul `run` les enchaîne ici : chaque superlot
/// est ramené à son rang dans son étape, et l'étape délègue aux
/// ordonnanceurs de bullet eux-mêmes, pour en garder les formules au bit
/// près ; un `ConstantWDL` est un `LinearWDL` aux deux bouts égaux. Ce qui
/// ne passe pas : le chargeur, que l'exemple recrée à chaque étape et
/// qu'un seul `run` garde.
#[derive(Clone, Debug)]
struct Stages(Vec<Stage>);

impl Stages {
    /// L'étape du superlot `superbatch`, compté de 1, et son rang dans
    /// l'étape, de 1 à sa longueur ; au-delà de la dernière, la dernière à
    /// son dernier superlot. `None` sans étape.
    fn locate(&self, superbatch: usize) -> Option<(Stage, usize)> {
        let mut before = 0;
        for stage in &self.0 {
            if superbatch <= before + stage.superbatches {
                return Some((*stage, superbatch.saturating_sub(before)));
            }
            before += stage.superbatches;
        }
        self.0.last().map(|stage| (*stage, stage.superbatches))
    }

    /// Chaque étape sur une ligne, pour la sortie gardée de l'entraînement.
    fn describe(&self) -> String {
        self.0
            .iter()
            .enumerate()
            .map(|(rank, stage)| {
                format!(
                    "  étape {} : {} superlots, pas {:e} → {:e}, wdl {} → {}",
                    rank + 1,
                    stage.superbatches,
                    stage.lr.0,
                    stage.lr.1,
                    stage.wdl.0,
                    stage.wdl.1
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl LrScheduler for Stages {
    fn lr(&self, batch: usize, superbatch: usize) -> f32 {
        self.locate(superbatch).map_or(0.0, |(stage, rank)| {
            lr::LinearDecayLR {
                initial_lr: stage.lr.0,
                final_lr: stage.lr.1,
                final_superbatch: stage.superbatches,
            }
            .lr(batch, rank)
        })
    }

    fn colourful(&self) -> String {
        format!("{} étapes\n{}", self.0.len(), self.describe())
    }
}

impl WdlScheduler for Stages {
    fn blend(&self, batch: usize, superbatch: usize, _max: usize) -> f32 {
        self.locate(superbatch).map_or(0.0, |(stage, rank)| {
            wdl::LinearWDL {
                start: stage.wdl.0,
                end: stage.wdl.1,
            }
            .blend(batch, rank, stage.superbatches)
        })
    }

    fn colourful(&self) -> String {
        format!("{} étapes\n{}", self.0.len(), self.describe())
    }
}

/// La recette en étapes : les lots de [`schedule`], le pas et le poids du
/// résultat des étapes.
fn staged_schedule(options: &Options) -> TrainingSchedule<Stages, Stages> {
    let stages = Stages(options.stages.clone());
    TrainingSchedule {
        net_id: net_id(),
        eval_scale: options.format.eval_scale(),
        steps: steps(options),
        wdl_scheduler: stages.clone(),
        lr_scheduler: stages,
        save_rate: 10,
    }
}

/// Le filtre de nos données : celui de `viriformat` par défaut, au premier
/// demi-coup gardé près.
fn viri_filter(options: &Options) -> Filter {
    Filter {
        min_ply: options.min_ply,
        ..Filter::default()
    }
}

/// Ce que l'entraîneur écrit pour un réseau aux couches données : le format
/// que `Network::from_bytes` relit, sans les menaces ([`threats`]).
fn saved_format(layers: Option<Layers>) -> Result<Vec<SavedFormat>, String> {
    let qa = i16::try_from(QA).map_err(|_| "QA hors d'un i16")?;
    let qb = i16::try_from(QB).map_err(|_| "QB hors d'un i16")?;
    let qab = i16::try_from(QA * QB).map_err(|_| "QA × QB hors d'un i16")?;
    let ql1 = i16::try_from(QL1).map_err(|_| "QL1 hors d'un i16")?;
    // Le factoriseur — 768 × largeur poids communs à tous les seaux de roi —
    // n'existe qu'avec des seaux : il partage entre eux ce que chacun voit
    // trop peu, et s'ajoute à chacun au moment d'écrire le fichier, si bien
    // que le moteur n'en voit rien (`examples/progression/3_input_buckets.rs`
    // au commit épinglé).
    let feature_weights = SavedFormat::id("l0w").transform(|store, weights| {
        if !store.iter().any(|(id, _)| id == "l0f") {
            return weights;
        }
        let factoriser = store.get("l0f").values.f32();
        let buckets = weights.len() / factoriser.len();
        let factoriser = factoriser.repeat(buckets);
        weights
            .into_iter()
            .zip(factoriser)
            .map(|(a, b)| a + b)
            .collect()
    });
    let mut format = vec![
        feature_weights.round().quantise::<i16>(qa),
        SavedFormat::id("l0b").round().quantise::<i16>(qa),
    ];
    format.extend(match layers {
        // Seau de sortie par seau de sortie, `2 × HIDDEN` poids chacun : la
        // transposée de la matrice de bullet — l'identité à un seul seau.
        None => vec![
            SavedFormat::id("l1w")
                .round()
                .quantise::<i16>(qb)
                .transpose(),
            SavedFormat::id("l1b").round().quantise::<i16>(qab),
        ],
        // Le réseau multicouche : le format de
        // `examples/progression/4_multi_layer.rs`, sa première couche dense
        // quantifiée en `i16` à `QL1` = 512, et non en `i8` à × 64 comme dans
        // l'exemple, dont le pas faisait refuser n10r16h512l (ADR-0048). Le
        // moteur la réduit lui-même à huit bits, à une échelle par sortie
        // (ADR-0058). [`weight_limits`] borne ces poids à ±0,99, soit ±507,
        // sous les ±1 024 que le moteur admet, et bullet refuserait ce qui ne
        // tient pas dans un `i16`.
        Some(_) => vec![
            SavedFormat::id("l1w")
                .transpose()
                .round()
                .quantise::<i16>(ql1),
            SavedFormat::id("l1b"),
            SavedFormat::id("l2w").transpose(),
            SavedFormat::id("l2b"),
            SavedFormat::id("l3w").transpose(),
            SavedFormat::id("l3b"),
        ],
    });
    Ok(format)
}

/// Les jeux de poids que l'entraînement borne plus bas que les ±1,98 d'AdamW,
/// pour l'architecture `arch`, et leur borne.
fn weight_limits(arch: Arch) -> Vec<(&'static str, f32)> {
    let mut limits = Vec::new();
    if arch.input_buckets() > 1 {
        // La couche d'entrée et le factoriseur bornés chacun à ±0,99 : leur
        // somme reste dans les ±1,98 que la borne d'accumulateur du chargeur
        // suppose, comme l'exemple.
        limits.extend([("l0w", 0.99), ("l0f", 0.99)]);
    }
    if arch.layers.is_some() {
        // La première couche dense joue à huit bits : son pas suit le plus
        // grand poids de chaque sortie, qu'il faut donc borner PENDANT
        // l'entraînement — posée après coup, la même borne déplaçait
        // l'évaluation de n10r16h512l jusqu'à 249 centièmes (ADR-0058).
        limits.push(("l1w", BYTE_RANGE));
    }
    limits
}

/// Ce que l'entraînement demande à un entraîneur : celui de bullet pour nos
/// réseaux de pièces, le nôtre pour ceux à menaces ([`ThreatTrainer`]).
trait Trainer {
    /// Borne un jeu de poids autrement que les autres.
    fn limit(&mut self, id: &str, params: AdamWParams);
    /// Repart d'un point de sauvegarde.
    fn resume(&mut self, path: &str) -> Result<(), String>;
    fn train(
        &mut self,
        schedule: &TrainingSchedule<impl LrScheduler, impl WdlScheduler>,
        settings: &LocalSettings,
        reader: &impl DataReader<ChessBoard>,
    ) -> Result<(), String>;
    /// La sortie du réseau sur une position, avant `× SCALE`.
    fn evaluate(&mut self, fen: &str) -> Result<f32, String>;
}

impl<I, O> Trainer for ValueTrainer<AdamWOptimiser, I, O>
where
    I: SparseInputType<RequiredDataType = ChessBoard>,
    O: OutputBuckets<ChessBoard>,
{
    fn limit(&mut self, id: &str, params: AdamWParams) {
        self.optimiser.set_params_for_weight(id, params);
    }

    fn resume(&mut self, path: &str) -> Result<(), String> {
        self.load_from_checkpoint(path);
        Ok(())
    }

    fn train(
        &mut self,
        schedule: &TrainingSchedule<impl LrScheduler, impl WdlScheduler>,
        settings: &LocalSettings,
        reader: &impl DataReader<ChessBoard>,
    ) -> Result<(), String> {
        self.run(schedule, settings, reader);
        Ok(())
    }

    fn evaluate(&mut self, fen: &str) -> Result<f32, String> {
        Ok(self.eval(fen))
    }
}

/// Ce que la deuxième couche dense lit des sorties de la première : leur
/// `SCReLU`, ou, si `dual`, chacune puis son carré, bornés à `[0, 1]` — la
/// double activation de `examples/advanced/main.rs`. Le carré d'une sortie
/// négative garde un gradient, sans quoi elle meurt et la décroissance des
/// poids l'efface (ADR-0059).
fn activate_first(first: ModelNode<'_>, dual: bool) -> ModelNode<'_> {
    if dual {
        first.concat(first.abs_pow(2.0)).crelu()
    } else {
        first.screlu()
    }
}

/// Construit l'entraîneur de l'architecture du moteur sur les entrées de
/// pièces `inputs`, entraîne, puis confronte le moteur à l'entraîneur.
fn train_and_check<I>(inputs: I, options: &Options) -> Result<(), String>
where
    I: SparseInputType<RequiredDataType = ChessBoard>,
{
    println!("== 2. Entraînement ==");
    if ARCH.threats {
        let trainer = ThreatTrainer::new(inputs, ARCH.layers, options.loss.function())?;
        return train(trainer, options);
    }
    let buckets = ARCH.input_buckets();
    let builder = ValueTrainerBuilder::default()
        .dual_perspective()
        .optimiser(AdamW)
        .inputs(inputs)
        .output_buckets(MaterialCount::<{ ARCH.output_buckets }>)
        .save_format(&saved_format(ARCH.layers)?);
    let trainer = match ARCH.layers {
        None => builder.loss_fn(options.loss.function()).build(
            |builder, stm_inputs, ntm_inputs, output_buckets| {
                let mut l0 = builder.new_affine("l0", 768 * buckets, HIDDEN);
                if buckets > 1 {
                    let l0f =
                        builder.new_weights("l0f", Shape::new(HIDDEN, 768), InitSettings::Zeroed);
                    l0.weights = l0.weights + l0f.repeat(buckets);
                }
                let l1 = builder.new_affine("l1", 2 * HIDDEN, ARCH.output_buckets);
                let stm_hidden = l0.forward(stm_inputs).screlu();
                let ntm_hidden = l0.forward(ntm_inputs).screlu();
                l1.forward(stm_hidden.concat(ntm_hidden))
                    .select(output_buckets)
            },
        ),
        // LE RÉSEAU MULTICOUCHE (n° 23, feuille de route, point 3) : le
        // graphe de `examples/progression/4_multi_layer.rs` au commit épinglé,
        // que `nnue::Layers` relit — l'accumulateur en `CReLU`, ses deux
        // moitiés multipliées, puis trois couches par seau de sortie.
        Some(layers) => builder.loss_fn(options.loss.function()).build(
            |builder, stm_inputs, ntm_inputs, output_buckets| {
                let mut l0 = builder.new_affine("l0", 768 * buckets, HIDDEN);
                l0.init_with_effective_input_size(32);
                if buckets > 1 {
                    let l0f =
                        builder.new_weights("l0f", Shape::new(HIDDEN, 768), InitSettings::Zeroed);
                    l0.weights = l0.weights + l0f.repeat(buckets);
                }
                let (inputs, outputs) = (layers.second_inputs(), ARCH.output_buckets);
                let l1 = builder.new_affine("l1", HIDDEN, outputs * layers.l1);
                let l2 = builder.new_affine("l2", inputs, outputs * layers.l2);
                let l3 = builder.new_affine("l3", layers.l2, outputs);
                let half = HIDDEN / 2;
                let ft = |input, start, end| l0.slice(start, end).forward(input).crelu();
                let stm_hidden = ft(stm_inputs, 0, half) * ft(stm_inputs, half, HIDDEN);
                let ntm_hidden = ft(ntm_inputs, 0, half) * ft(ntm_inputs, half, HIDDEN);
                let hidden = stm_hidden.concat(ntm_hidden);
                let first = l1.forward(hidden).select(output_buckets);
                let first = activate_first(first, layers.dual);
                let second = l2.forward(first).select(output_buckets).screlu();
                l3.forward(second).select(output_buckets)
            },
        ),
    };
    train(trainer, options)
}

/// Borne, reprend, entraîne, puis confronte le moteur à l'entraîneur.
fn train(mut trainer: impl Trainer, options: &Options) -> Result<(), String> {
    for (id, bound) in weight_limits(ARCH) {
        let stricter = AdamWParams {
            max_weight: bound,
            min_weight: -bound,
            ..Default::default()
        };
        trainer.limit(id, stricter);
    }

    if let Some(checkpoint) = &options.resume {
        // bullet sort du processus sur un point de sauvegarde illisible, avec
        // un message de débogage : mieux vaut refuser avant, en clair.
        if !checkpoint.join("optimiser_state").is_dir() {
            return Err(format!(
                "{} n'est pas un point de sauvegarde de bullet : pas d'optimiser_state/",
                checkpoint.display()
            ));
        }
        let path = checkpoint.to_str().ok_or("chemin non UTF-8")?;
        println!("  repart de {path}");
        trainer.resume(path)?;
    }

    // Imprimés pour que la sortie gardée de chaque entraînement dise sa
    // recette ; sans étapes, la ligne de toujours, que les séances relisent.
    let schedule = schedule(options);
    let staged = staged_schedule(options);
    if options.stages.is_empty() {
        println!(
            "  {} superlots, pas {} → {:e}, wdl {} → {}, perte ^{}, lot {}, ply ≥ {}",
            options.superbatches,
            schedule.lr_scheduler.initial_lr,
            schedule.lr_scheduler.final_lr,
            schedule.wdl_scheduler.start,
            schedule.wdl_scheduler.end,
            options.loss.value(),
            schedule.steps.batch_size,
            options.min_ply
        );
    } else {
        println!(
            "  {} superlots en {} étapes, perte ^{}, lot {}, ply ≥ {}\n{}",
            options.superbatches,
            options.stages.len(),
            options.loss.value(),
            staged.steps.batch_size,
            options.min_ply,
            staged.lr_scheduler.describe()
        );
    }
    let settings = LocalSettings {
        threads: options.threads,
        test_set: None,
        output_directory: &options.output,
        batch_queue_size: 32,
    };
    // Une recette ou l'autre, de types différents pour `run`.
    macro_rules! run {
        ($loader:expr) => {
            if options.stages.is_empty() {
                trainer.train(&schedule, &settings, $loader)?
            } else {
                trainer.train(&staged, &settings, $loader)?
            }
        };
    }
    let paths: Vec<&str> = options
        .files
        .iter()
        .map(|file| file.to_str().ok_or("chemin non UTF-8"))
        .collect::<Result<_, _>>()?;
    match options.format {
        Format::Viri => {
            let loader = ViriBinpackLoader::new_interleave_multiple(
                &paths,
                options.buffer_mb,
                options.threads,
                ViriFilter::Builtin(viri_filter(options)),
            );
            run!(&loader);
        }
        Format::Binpack => {
            let loader = SfBinpackLoader::new_concat_multiple(
                &paths,
                options.buffer_mb,
                options.threads,
                keep_binpack,
            );
            run!(&loader);
        }
        Format::Mixed => {
            let leela_share = options.leela_share.ok_or("un mélange sans --melange")?;
            let (viri, binpacks) = split_by_format(&options.files);
            let (viri, binpacks) = (utf8(&viri)?, utf8(&binpacks)?);
            println!(
                "  mélange : {:.1} % des positions tirées de Leela, ses scores × {:.4}",
                100.0 * leela_share,
                SCALE as f32 / LEELA_SCALE
            );
            // La mémoire de `--memoire` partagée entre les deux chargeurs.
            let reader = MixedReader {
                ours: ViriBinpackLoader::new_interleave_multiple(
                    &viri,
                    options.buffer_mb / 2,
                    options.threads,
                    ViriFilter::Builtin(viri_filter(options)),
                ),
                leela: SfBinpackLoader::new_concat_multiple(
                    &binpacks,
                    options.buffer_mb / 2,
                    options.threads,
                    keep_binpack,
                ),
                leela_share,
                slice: MIXED_SLICE,
            };
            run!(&reader);
        }
    }

    // ---- 3. Confronter le moteur à l'entraîneur.
    println!("== 3. Le moteur contre l'entraîneur ==");
    let quantised = format!(
        "{}/{}-{}/quantised.bin",
        options.output,
        net_id(),
        options.superbatches
    );
    let bytes = std::fs::read(&quantised).map_err(|e| format!("{quantised} : {e}"))?;
    let network =
        Network::from_bytes(&bytes).map_err(|e| format!("le moteur refuse {quantised} : {e}"))?;
    let mut gaps = Vec::new();
    for fen in FENS {
        let board: Board = fen.parse().map_err(|e| format!("{fen} : {e:?}"))?;
        let engine = network.evaluate(&network.refresh(&board), &board);
        let trainer_cp = (SCALE as f32 * trainer.evaluate(fen)?).round() as i32;
        let gap = (engine - trainer_cp).abs();
        println!("  {engine:>6}  {trainer_cp:>6}  écart {gap:>4}   {fen}");
        gaps.push(gap);
    }
    gaps.sort_unstable();
    let median = gaps[gaps.len() / 2];
    let max = gaps[gaps.len() - 1];
    println!("  écart médian {median} (admis {MEDIAN_GAP}), maximal {max} (admis {MAX_GAP})");
    if median > MEDIAN_GAP || max > MAX_GAP {
        return Err(format!(
            "le moteur n'évalue pas comme l'entraîneur — {quantised} NE DOIT PAS être mesuré"
        ));
    }
    println!("RÉSEAU PRÊT : {quantised} ({} octets)", bytes.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bullet_lib::trainer::schedule::wdl::WdlScheduler;
    use sfbinpack::CompressedTrainingDataEntryWriter;
    use sfbinpack::chess::color::Color;
    use sfbinpack::chess::coords::Square;
    use sfbinpack::chess::r#move::Move;
    use sfbinpack::chess::piece::Piece;
    use sfbinpack::chess::position::Position;

    /// Blancs au trait, hors échec : 1. e4 e5 2. Cf3 Cc6.
    const CALME: &str = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3";
    /// Noirs au trait, en échec par le fou de b5 : d7 a quitté la diagonale.
    const EN_ECHEC: &str = "rnbqkbnr/ppp2ppp/3p4/1B2p3/4P3/8/PPPP1PPP/RNBQK1NR b KQkq - 1 3";

    fn entry(fen: &str, mv: (&str, &str, MoveType), ply: u16, score: i16) -> TrainingDataEntry {
        let square = |name: &str| Square::from_string(name).unwrap();
        let promoted = if mv.2 == MoveType::Promotion {
            Piece::new(PieceType::Queen, Color::White)
        } else {
            Piece::none()
        };
        TrainingDataEntry {
            pos: Position::from_fen(fen).unwrap(),
            mv: Move::new(square(mv.0), square(mv.1), mv.2, promoted),
            score,
            ply,
            result: 1,
        }
    }

    /// Ce qui est borné, et à combien : sans seaux ni couches, rien ; un poids
    /// de première couche dense à ±0,99, sans quoi le réseau s'entraînerait et
    /// jouerait, ses huit bits deux fois plus grossiers.
    #[test]
    fn les_poids_bornes_suivent_l_architecture() {
        use shallowred::nnue::KING_BUCKETS_16;
        let plain = Arch {
            king_buckets: None,
            output_buckets: 8,
            threats: false,
            layers: None,
        };
        let layers = Some(Layers {
            l1: 16,
            l2: 32,
            dual: true,
        });
        let bucketed = Arch {
            king_buckets: Some(KING_BUCKETS_16),
            ..plain
        };
        let inputs = [("l0w", 0.99), ("l0f", 0.99)];
        let first = ("l1w", 0.99);
        assert_eq!(weight_limits(plain), []);
        assert_eq!(weight_limits(bucketed), inputs);
        assert_eq!(weight_limits(Arch { layers, ..plain }), [first]);
        for threats in [false, true] {
            let arch = Arch {
                layers,
                threats,
                ..bucketed
            };
            assert_eq!(weight_limits(arch), [inputs[0], inputs[1], first]);
        }
    }

    /// Les entrées et le seau de sortie du moteur, à seaux, confrontés au
    /// CODE de bullet : `ChessBucketsMirrored::map_features` et
    /// `MaterialCount::bucket` eux-mêmes, sur des positions de parties au
    /// hasard passées par la chaîne de l'entraîneur — `viriformat` puis
    /// `bulletformat`, qui retourne l'échiquier quand les Noirs ont le trait.
    /// Une case retournée d'un seul côté ne ferait rien planter : elle
    /// entraînerait un réseau sur d'autres positions que celles que le moteur
    /// lui montrera (n° 17). Les dispositions que le moteur publie : celles
    /// de la séance du n° 17, et les seize seaux de la séance C4 (B-0020) ;
    /// à huit seaux de sortie, puis aux seize de `tools/seance-b22.sh`.
    #[test]
    fn les_seaux_du_moteur_sont_ceux_de_bullet() {
        use bullet_lib::game::formats::viriformat::chess::board::Board as VfBoard;
        use bullet_lib::game::outputs::OutputBuckets;
        use cozy_chess::{Color as CColor, Piece as CPiece};
        use shallowred::nnue::{Arch, KING_BUCKETS_4, KING_BUCKETS_10, KING_BUCKETS_16};

        for layout in [KING_BUCKETS_4, KING_BUCKETS_10, KING_BUCKETS_16] {
            let arch = Arch {
                king_buckets: Some(layout),
                output_buckets: 8,
                threats: false,
                layers: None,
            };
            let inputs = ChessBucketsMirrored::new(layout.map(usize::from));

            let sixteen_outputs = Arch {
                output_buckets: 16,
                ..arch
            };

            let (mut checked, mut black, mut mirrored) = (0, 0, 0);
            let mut buckets_seen = [false; 8];
            let mut sixteen_seen = [false; 16];
            let mut king_buckets_seen = vec![false; arch.input_buckets()];
            let mut state = 0x5EA0_0017_u64 | 1;
            for _ in 0..40 {
                let mut ours = Board::default();
                for _ in 0..160 {
                    let mut moves = Vec::new();
                    ours.generate_moves(|piece_moves| {
                        moves.extend(piece_moves);
                        false
                    });
                    if moves.is_empty() || ours.halfmove_clock() >= 100 {
                        break;
                    }
                    let mut theirs = VfBoard::new();
                    theirs.set_from_fen(&ours.to_string()).unwrap();
                    let position: ChessBoard = theirs.to_bulletformat(1, 0).unwrap();
                    let mut trainer = Vec::new();
                    inputs.map_features(&position, |stm, ntm| trainer.push((stm, ntm)));
                    trainer.sort_unstable();

                    let us = ours.side_to_move();
                    let mut engine = Vec::new();
                    for color in CColor::ALL {
                        for piece in CPiece::ALL {
                            for square in ours.colored_pieces(color, piece) {
                                engine.push((
                                    arch.feature(us, ours.king(us), color, piece, square),
                                    arch.feature(!us, ours.king(!us), color, piece, square),
                                ));
                            }
                        }
                    }
                    engine.sort_unstable();
                    assert_eq!(engine, trainer, "entrées, sur {ours}");

                    let bucket = usize::from(MaterialCount::<8>.bucket(&position));
                    assert_eq!(
                        arch.output_bucket(ours.occupied().len() as usize),
                        bucket,
                        "seau de sortie, sur {ours}"
                    );
                    buckets_seen[bucket] = true;
                    let sixteenth = usize::from(MaterialCount::<16>.bucket(&position));
                    assert_eq!(
                        sixteen_outputs.output_bucket(ours.occupied().len() as usize),
                        sixteenth,
                        "seau de sortie, seize, sur {ours}"
                    );
                    sixteen_seen[sixteenth] = true;
                    checked += 1;
                    black += usize::from(us == CColor::Black);
                    mirrored += usize::from(arch.king_key(us, ours.king(us)).1 == 7);
                    king_buckets_seen[arch.king_key(us, ours.king(us)).0 / 768] = true;

                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    ours.play_unchecked(moves[(state % moves.len() as u64) as usize]);
                }
            }
            assert!(
                checked >= 2_000 && black >= 1_000 && mirrored >= 500 && mirrored < checked,
                "positions {checked}, dont {black} aux Noirs et {mirrored} roi au trait en miroir"
            );
            assert!(
                buckets_seen.iter().filter(|&&seen| seen).count() >= 6,
                "seaux de sortie vus : {buckets_seen:?}"
            );
            assert!(
                sixteen_seen.iter().filter(|&&seen| seen).count() >= 12,
                "seaux de sortie vus, sur seize : {sixteen_seen:?}"
            );
            // Chaque seau de roi confronté au moins une fois, au trait : une
            // disposition dont un seau n'est jamais visité n'est pas vérifiée.
            assert!(
                king_buckets_seen.iter().all(|&seen| seen),
                "seaux de roi vus : {king_buckets_seen:?}"
            );
        }
    }

    #[test]
    fn le_filtre_des_binpacks_ne_garde_que_les_positions_calmes() {
        let quiet = ("f1", "c4", MoveType::Normal);
        // Témoin : un coup tranquille au vingtième demi-coup, hors échec.
        assert!(keep_binpack(&entry(CALME, quiet, 20, 35)));
        assert!(keep_binpack(&entry(CALME, quiet, 16, 10_000)));
        // Avant le seizième demi-coup, et les scores de mat.
        assert!(!keep_binpack(&entry(CALME, quiet, 15, 35)));
        assert!(!keep_binpack(&entry(CALME, quiet, 20, 10_001)));
        assert!(!keep_binpack(&entry(CALME, quiet, 20, -10_001)));
        // Une prise : le cavalier prend e5.
        assert!(!keep_binpack(&entry(
            CALME,
            ("f3", "e5", MoveType::Normal),
            20,
            35
        )));
        // Le trait en échec, même pour un coup tranquille.
        assert!(!keep_binpack(&entry(
            EN_ECHEC,
            ("c7", "c6", MoveType::Normal),
            20,
            35
        )));
        // Roque, prise en passant, promotion : pas des coups « normaux ».
        let roque = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
        assert!(!keep_binpack(&entry(
            roque,
            ("e1", "h1", MoveType::Castle),
            20,
            35
        )));
        let passant = "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3";
        assert!(!keep_binpack(&entry(
            passant,
            ("e5", "f6", MoveType::EnPassant),
            20,
            35
        )));
        let promotion = "8/P6k/8/8/8/8/8/K7 w - - 0 1";
        assert!(!keep_binpack(&entry(
            promotion,
            ("a7", "a8", MoveType::Promotion),
            20,
            35
        )));
    }

    #[test]
    fn un_seul_format_par_entrainement() {
        let files = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(
            data_format(&files(&["a.vf", "b.vf"]), None),
            Ok(Format::Viri)
        );
        assert_eq!(
            data_format(&files(&["a.binpack"]), None),
            Ok(Format::Binpack)
        );
        assert!(data_format(&files(&["a.vf", "b.binpack"]), None).is_err());
        assert!(data_format(&files(&["a.binpack", "b.txt"]), None).is_err());
        assert!(data_format(&[], None).is_err());
        // Mêlés sur demande seulement, et seulement s'il y a les deux.
        let melange = Some(0.5);
        assert_eq!(
            data_format(&files(&["a.vf", "b.binpack"]), melange),
            Ok(Format::Mixed)
        );
        assert!(data_format(&files(&["a.vf", "b.vf"]), melange).is_err());
        assert!(data_format(&files(&["a.binpack"]), melange).is_err());
        assert!(data_format(&files(&["a.vf", "b.binpack", "c.txt"]), melange).is_err());
        assert_eq!(
            split_by_format(&files(&["b.binpack", "a.vf", "c.vf"])),
            (
                vec![Path::new("a.vf"), Path::new("c.vf")],
                vec![Path::new("b.binpack")]
            )
        );
        // Et chacun sa sigmoïde.
        assert_eq!(Format::Viri.eval_scale(), SCALE as f32);
        assert_eq!(Format::Binpack.eval_scale(), LEELA_SCALE);
        // Le mélange se lit à notre échelle : Leela y est ramenée.
        assert_eq!(Format::Mixed.eval_scale(), SCALE as f32);
        // --attendu compte des parties .vf : sur un binpack, il se refuse.
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        assert!(parse_options(&args(&["--attendu", "1:2", "x.binpack"])).is_err());
        assert!(parse_options(&args(&["--attendu", "1:2", "x.vf"])).is_ok());
    }

    #[test]
    fn le_pas_et_le_poids_du_resultat_se_reglent_et_se_bornent() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        // Sans option, la recette de tous nos réseaux.
        let defaut = parse_options(&args(&["x.vf"])).unwrap();
        assert_eq!((defaut.initial_lr, defaut.wdl), (0.001, 0.75));
        let regle =
            parse_options(&args(&["--pas", "0.0001", "--wdl", "0.3", "x.binpack"])).unwrap();
        assert_eq!((regle.initial_lr, regle.wdl), (0.0001, 0.3));
        // Et c'est bien ce que l'entraînement reçoit.
        let recette = schedule(&regle);
        assert_eq!(recette.lr_scheduler.initial_lr, 0.0001);
        assert_eq!(recette.lr_scheduler.final_lr, 0.0001 * 0.3f32.powi(5));
        assert_eq!(recette.wdl_scheduler.blend(0, 1, 40), 0.3);
        assert_eq!(recette.eval_scale, LEELA_SCALE);
        let recette = schedule(&defaut);
        assert_eq!(recette.lr_scheduler.initial_lr, 0.001);
        assert_eq!(recette.wdl_scheduler.blend(0, 1, 40), 0.75);
        assert_eq!(recette.eval_scale, SCALE as f32);
        // Les bornes elles-mêmes passent.
        assert!(parse_options(&args(&["--wdl", "0", "x.vf"])).is_ok());
        assert!(parse_options(&args(&["--wdl", "1", "x.vf"])).is_ok());
        assert!(parse_options(&args(&["--pas", "0.01", "x.vf"])).is_ok());
        for refus in [
            ["--pas", "0"],
            ["--pas", "-0.001"],
            ["--pas", "0.0101"],
            ["--pas", "NaN"],
            ["--pas", "un"],
            ["--wdl", "-0.01"],
            ["--wdl", "1.01"],
            ["--wdl", "NaN"],
        ] {
            let mut list = refus.to_vec();
            list.push("x.vf");
            assert!(
                parse_options(&args(&list)).is_err(),
                "{refus:?} devait se refuser"
            );
        }
    }

    /// Les options de la séance C (n° 20 ; les réglages ouverts, F-0009) : sans
    /// elles, la recette de tous nos réseaux AU BIT PRÈS — c'est ce qui permet
    /// de comparer un réseau neuf à ceux d'avant ; avec elles, ce que
    /// l'entraînement reçoit vraiment.
    #[test]
    fn sans_option_la_recette_de_tous_nos_reseaux() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let defaut = parse_options(&args(&["x.vf"])).unwrap();
        let recette = schedule(&defaut);
        // Le pas final, calculé comme l'écrivait la recette d'avant.
        assert_eq!(
            recette.lr_scheduler.final_lr.to_bits(),
            (0.001f32 * 0.3f32.powi(5)).to_bits()
        );
        assert_eq!(
            (
                recette.steps.batch_size,
                recette.steps.batches_per_superbatch
            ),
            (16_384, 6104)
        );
        // Le poids du résultat, constant au bit près sur tout l'entraînement.
        for superlot in 1..=40 {
            assert_eq!(
                recette.wdl_scheduler.blend(0, superlot, 40).to_bits(),
                0.75f32.to_bits(),
                "superlot {superlot}"
            );
        }
        assert_eq!(defaut.loss, LossPower::Two);
        assert_eq!(
            LossPower::Two.function() as usize,
            squared_loss as for<'a> fn(ModelNode<'a>, ModelNode<'a>) -> ModelNode<'a> as usize
        );
        let filtre = viri_filter(&defaut);
        let defaut_viri = Filter::default();
        assert_eq!(filtre.min_ply, 16);
        assert_eq!(
            (
                filtre.min_pieces,
                filtre.max_eval,
                filtre.filter_tactical,
                filtre.filter_check
            ),
            (
                defaut_viri.min_pieces,
                defaut_viri.max_eval,
                defaut_viri.filter_tactical,
                defaut_viri.filter_check
            )
        );
    }

    #[test]
    fn les_options_de_la_seance_c_se_reglent_et_se_bornent() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let regle = parse_options(&args(&[
            "--superlots",
            "100",
            "--pas-final",
            "0.1",
            "--wdl",
            "0.2",
            "--wdl-final",
            "0.6",
            "--perte",
            "2.5",
            "--lot",
            "32768",
            "--ply-min",
            "8",
            "x.vf",
        ]))
        .unwrap();
        let recette = schedule(&regle);
        assert_eq!(recette.lr_scheduler.final_lr, 0.001 * 0.1);
        // Le poids part de --wdl et finit à --wdl-final, en ligne droite.
        assert_eq!(recette.wdl_scheduler.blend(0, 1, 100), 0.2);
        assert!((recette.wdl_scheduler.blend(0, 100, 100) - 0.6).abs() < 1e-6);
        let milieu = recette.wdl_scheduler.blend(0, 50, 100);
        assert!(milieu > 0.39 && milieu < 0.40, "{milieu}");
        // Un lot deux fois plus gros, deux fois moins de lots : un superlot
        // garde son nombre de positions, donc un nombre de passes.
        assert_eq!(
            (
                recette.steps.batch_size,
                recette.steps.batches_per_superbatch
            ),
            (32_768, 3052)
        );
        assert_eq!(regle.loss, LossPower::TwoAndHalf);
        assert_eq!(viri_filter(&regle).min_ply, 8);
        // Chaque exposant a sa fonction, et le nombre que la sortie imprime.
        let fonctions = [LossPower::Two, LossPower::TwoAndHalf, LossPower::Three]
            .map(|power| power.function() as usize);
        assert!(fonctions[0] != fonctions[1] && fonctions[1] != fonctions[2]);
        assert!(fonctions[0] != fonctions[2]);
        assert_eq!(
            [LossPower::Two, LossPower::TwoAndHalf, LossPower::Three].map(LossPower::value),
            [2.0, 2.5, 3.0]
        );
        // Les bornes elles-mêmes passent.
        for accepte in [
            ["--pas-final", "1"],
            ["--wdl-final", "0"],
            ["--wdl-final", "1"],
            ["--perte", "2"],
            ["--perte", "3"],
            ["--lot", "2048"],
            ["--lot", "131072"],
            ["--ply-min", "0"],
            ["--ply-min", "60"],
        ] {
            let mut list = accepte.to_vec();
            list.push("x.vf");
            assert!(
                parse_options(&args(&list)).is_ok(),
                "{accepte:?} devait passer"
            );
        }
        for refus in [
            ["--pas-final", "0"],
            ["--pas-final", "1.01"],
            ["--pas-final", "NaN"],
            ["--wdl-final", "-0.01"],
            ["--wdl-final", "1.01"],
            ["--wdl-final", "NaN"],
            ["--perte", "2.2"],
            ["--perte", "deux"],
            ["--lot", "1000"],
            ["--lot", "512"],
            ["--lot", "262144"],
            ["--lot", "20000"],
            ["--ply-min", "61"],
            ["--ply-min", "-1"],
        ] {
            let mut list = refus.to_vec();
            list.push("x.vf");
            assert!(
                parse_options(&args(&list)).is_err(),
                "{refus:?} devait se refuser"
            );
        }
        // Le premier demi-coup gardé ne règle que nos données : sur un
        // binpack ou un mélange, il se refuse plutôt que de s'appliquer à moitié.
        assert!(parse_options(&args(&["--ply-min", "8", "x.binpack"])).is_err());
        assert!(
            parse_options(&args(&[
                "--ply-min",
                "8",
                "--melange",
                "0.3",
                "x.vf",
                "y.binpack"
            ]))
            .is_err()
        );
        assert!(parse_options(&args(&["--ply-min", "16", "x.binpack"])).is_ok());
    }

    /// La recette de l'exemple avancé de bullet (B-0123), écrite en étapes,
    /// contre ses ordonnanceurs tels que l'exemple les construit au commit
    /// épinglé — un appel de `train` par étape, le superlot repartant de 1,
    /// le poids du résultat à la longueur de l'étape —, superlot par
    /// superlot, au bit près.
    #[test]
    fn la_recette_en_etapes_rend_celle_de_l_exemple_avance() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let options = parse_options(&args(&[
            "--etape",
            "50:1e-4:5e-3:0.2:0.2",
            "--etape",
            "50:5e-3:1e-4:0.2:0.2",
            "--etape",
            "800:1e-3:1e-6:0.2:0.5",
            "--etape",
            "200:1e-5:1e-7:1:1",
            "x.vf",
        ]))
        .unwrap();
        assert_eq!(options.superbatches, 1100);
        let recette = staged_schedule(&options);
        assert_eq!(recette.steps.end_superbatch, 1100);
        assert_eq!(
            (
                recette.steps.batch_size,
                recette.steps.batches_per_superbatch
            ),
            (16_384, 6104)
        );
        // L'exemple, ses trois appels de `train` : la chauffe (deux pentes
        // par `lr::Sequence`, le poids constant), le gros de l'entraînement,
        // la fin au seul résultat.
        let chauffe = lr::Sequence {
            first: lr::LinearDecayLR {
                initial_lr: 1e-4,
                final_lr: 5e-3,
                final_superbatch: 50,
            },
            second: lr::LinearDecayLR {
                initial_lr: 5e-3,
                final_lr: 1e-4,
                final_superbatch: 50,
            },
            first_scheduler_final_superbatch: 50,
        };
        let milieu = lr::LinearDecayLR {
            initial_lr: 1e-3,
            final_lr: 1e-6,
            final_superbatch: 800,
        };
        let fin = lr::LinearDecayLR {
            initial_lr: 1e-5,
            final_lr: 1e-7,
            final_superbatch: 200,
        };
        let (poids_chauffe, poids_milieu, poids_fin) = (
            wdl::ConstantWDL { value: 0.2 },
            wdl::LinearWDL {
                start: 0.2,
                end: 0.5,
            },
            wdl::ConstantWDL { value: 1.0 },
        );
        for superlot in 1..=1100 {
            let (pas, poids) = match superlot {
                1..=100 => (
                    chauffe.lr(0, superlot),
                    poids_chauffe.blend(0, superlot, 100),
                ),
                101..=900 => (
                    milieu.lr(0, superlot - 100),
                    poids_milieu.blend(0, superlot - 100, 800),
                ),
                _ => (
                    fin.lr(0, superlot - 900),
                    poids_fin.blend(0, superlot - 900, 200),
                ),
            };
            assert_eq!(
                recette.lr(0, superlot).to_bits(),
                pas.to_bits(),
                "le pas au superlot {superlot}"
            );
            assert_eq!(
                recette.wdl(0, superlot).to_bits(),
                poids.to_bits(),
                "le poids du résultat au superlot {superlot}"
            );
        }
        // Témoins des bornes d'étape, en plus de la boucle.
        assert_eq!(recette.lr(0, 50), 5e-3);
        assert_eq!(recette.lr(0, 100), 1e-4);
        assert_eq!(recette.lr(0, 900), 1e-6);
        assert_eq!(recette.lr(0, 1100), 1e-7);
        assert_eq!(recette.wdl(0, 101), 0.2);
        assert_eq!(recette.wdl(0, 900), 0.5);
        assert_eq!(recette.wdl(0, 901), 1.0);
    }

    /// Une étape mal écrite, hors des bornes de `--pas` ou de `--wdl`, ou
    /// mêlée à une option de la recette en cosinus, se refuse.
    #[test]
    fn une_etape_mal_ecrite_ou_melee_au_cosinus_se_refuse() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let etape = "10:1e-3:1e-4:0.5:0.5";
        let accepte = parse_options(&args(&["--etape", etape, "--perte", "2.5", "x.vf"])).unwrap();
        assert_eq!(accepte.superbatches, 10);
        assert_eq!(
            accepte.stages,
            vec![Stage {
                superbatches: 10,
                lr: (1e-3, 1e-4),
                wdl: (0.5, 0.5)
            }]
        );
        // Les bornes elles-mêmes passent.
        assert!(parse_options(&args(&["--etape", "1:0.01:1e-9:0:1", "x.vf"])).is_ok());
        for refus in [
            "10:1e-3:1e-4:0.5",
            "10:1e-3:1e-4:0.5:0.5:0.5",
            "0:1e-3:1e-4:0.5:0.5",
            "-1:1e-3:1e-4:0.5:0.5",
            "dix:1e-3:1e-4:0.5:0.5",
            "10:0:1e-4:0.5:0.5",
            "10:1e-3:0.0101:0.5:0.5",
            "10:NaN:1e-4:0.5:0.5",
            "10:1e-3:1e-4:-0.01:0.5",
            "10:1e-3:1e-4:0.5:1.01",
            "10:1e-3:1e-4:0.5:NaN",
        ] {
            assert!(
                parse_options(&args(&["--etape", refus, "x.vf"])).is_err(),
                "{refus} devait se refuser"
            );
        }
        for option in [
            ["--superlots", "10"],
            ["--pas", "0.001"],
            ["--pas-final", "0.5"],
            ["--wdl", "0.5"],
            ["--wdl-final", "0.5"],
        ] {
            let mut list = vec!["--etape", etape];
            list.extend(option);
            list.push("x.vf");
            assert!(
                parse_options(&args(&list)).is_err(),
                "--etape et {} devaient se refuser",
                option[0]
            );
            // Seule, l'option passe : c'est le mélange qui se refuse.
            assert!(parse_options(&args(&[option[0], option[1], "x.vf"])).is_ok());
        }
    }

    /// Des résultats tirés, en proportions exactes, d'une sigmoïde d'échelle
    /// connue : l'ajustement doit la retrouver.
    fn sample_at_scale(scale: f64) -> Vec<(i16, f32)> {
        let mut sample = Vec::new();
        for score in (-1_000..=1_000).step_by(20) {
            let expected = 1.0 / (1.0 + (-f64::from(score) / scale).exp());
            let wins = (expected * 1_000.0).round() as usize;
            sample.extend(std::iter::repeat_n((score as i16, 1.0), wins));
            sample.extend(std::iter::repeat_n((score as i16, 0.0), 1_000 - wins));
        }
        sample
    }

    #[test]
    fn l_ajustement_retrouve_l_echelle_des_donnees() {
        for scale in [LEELA_SCALE as f64, 400.0, 150.0] {
            let fitted = f64::from(fit_scale(&sample_at_scale(scale)));
            assert!(
                (fitted / scale - 1.0).abs() < 0.02,
                "{scale} ajusté à {fitted}"
            );
        }
    }

    #[test]
    fn une_echelle_a_plus_d_un_facteur_deux_de_celle_de_leela_se_refuse() {
        assert!(check_scale(LEELA_SCALE).is_ok());
        assert!(check_scale(LEELA_SCALE / 2.0).is_ok());
        assert!(check_scale(LEELA_SCALE * 2.0).is_ok());
        assert!(check_scale(LEELA_SCALE / 2.0 - 1.0).is_err());
        assert!(check_scale(LEELA_SCALE * 2.0 + 1.0).is_err());
    }

    /// Un binpack de 300 positions, une sur deux gardée par le filtre ; les
    /// gardées ont des scores de 100 à 249, les écartées −500.
    fn write_binpack(path: &Path) -> Vec<TrainingDataEntry> {
        let mut entries = Vec::new();
        for i in 0..150i16 {
            let mut kept = entry(CALME, ("f1", "c4", MoveType::Normal), 20, 100 + i);
            kept.result = i % 3 - 1;
            entries.push(kept);
            entries.push(entry(CALME, ("f3", "e5", MoveType::Normal), 20, -500));
        }
        let mut writer =
            CompressedTrainingDataEntryWriter::new(File::create(path).unwrap()).unwrap();
        for entry in &entries {
            writer.write_entry(entry).unwrap();
        }
        writer.flush_and_end();
        drop(writer);
        entries
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nnue-train-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn un_binpack_se_relit_jusqu_au_bout_et_un_fichier_tronque_se_refuse() {
        let dir = scratch("releve");
        let path = dir.join("essai.binpack");
        write_binpack(&path);
        let bytes = std::fs::read(&path).unwrap();

        let mut sample = Vec::new();
        let survey = survey_binpack(&path, &mut sample, usize::MAX).unwrap();
        assert_eq!(survey.bytes, bytes.len() as u64);
        assert!(survey.chunks >= 1);
        assert_eq!(survey.decoded, 300);
        assert_eq!(sample.len(), 150);
        // Le résultat, du point de vue du trait : −1, 0, 1 → 0, ½, 1.
        assert_eq!(sample[0], (100, 0.0));
        assert_eq!(sample[1], (101, 0.5));
        assert_eq!(sample[2], (102, 1.0));

        // L'échantillon s'arrête à sa limite, la relecture non.
        let mut short = Vec::new();
        let limited = survey_binpack(&path, &mut short, 10).unwrap();
        assert_eq!(short.len(), 10);
        assert_eq!(
            (limited.bytes, limited.chunks),
            (survey.bytes, survey.chunks)
        );

        // Tronqué de quelques octets : refusé.
        let truncated = dir.join("tronque.binpack");
        std::fs::write(&truncated, &bytes[..bytes.len() - 7]).unwrap();
        assert!(survey_binpack(&truncated, &mut Vec::new(), usize::MAX).is_err());
        // Suivi de quelques octets qui ne font pas un bloc : refusé aussi.
        let trailing = dir.join("queue.binpack");
        std::fs::write(&trailing, [&bytes[..], &[1, 2, 3]].concat()).unwrap();
        assert!(survey_binpack(&trailing, &mut Vec::new(), usize::MAX).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn le_chargeur_de_bullet_lit_nos_binpacks_a_travers_notre_filtre() {
        let dir = scratch("chargeur");
        let path = dir.join("essai.binpack");
        let entries = write_binpack(&path);
        let loader = SfBinpackLoader::new(path.to_str().unwrap(), 1, 1, keep_binpack);
        let mut boards = Vec::new();
        // Le chargeur boucle sur ses fichiers : un tampon plein suffit.
        loader.read_chunks(0, |buffer| {
            boards.extend_from_slice(buffer);
            true
        });
        assert!(!boards.is_empty());
        for board in &boards {
            // Seules les positions gardées, et leur résultat du point de vue
            // du trait — celui que bullet attend.
            let kept = entries
                .iter()
                .find(|entry| entry.score == board.score)
                .expect("un score qui n'était pas dans le fichier");
            assert!(
                keep_binpack(kept),
                "score {} : position écartée par le filtre",
                board.score
            );
            assert_eq!(i16::from(board.result), 1 + kept.result);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_part_de_leela_se_borne() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let ok = parse_options(&args(&["--melange", "0.56", "a.vf", "b.binpack"])).unwrap();
        assert_eq!((ok.leela_share, ok.format), (Some(0.56), Format::Mixed));
        // --attendu compte nos .vf : il reste permis dans un mélange.
        assert!(
            parse_options(&args(&[
                "--attendu",
                "1:2",
                "--melange",
                "0.5",
                "a.vf",
                "b.binpack"
            ]))
            .is_ok()
        );
        for part in ["0", "1", "-0.1", "1.5", "NaN", "moitié"] {
            assert!(
                parse_options(&args(&["--melange", part, "a.vf", "b.binpack"])).is_err(),
                "--melange {part} devait se refuser"
            );
        }
    }

    #[test]
    fn un_score_de_leela_garde_son_esperance_a_notre_echelle() {
        assert_eq!(to_our_scale(0), 0);
        assert_eq!(to_our_scale(3303), 4000);
        assert_eq!(to_our_scale(-3303), -4000);
        // Arrondi, pas tronqué : 3 × 400 / 330,3 = 3,63.
        assert_eq!((to_our_scale(3), to_our_scale(-3)), (4, -4));
        // Le plus grand score que le filtre laisse passer tient dans un i16.
        assert_eq!(to_our_scale(10_000), 12_110);
        // Au-delà, la garde sature au lieu de déborder.
        assert_eq!(to_our_scale(i16::MAX), i16::MAX);
        assert_eq!(to_our_scale(i16::MIN), i16::MIN);
        // La même espérance des deux côtés.
        let expectation = |score: f32, scale: f32| 1.0 / (1.0 + (-score / scale).exp());
        for score in [-2000i16, -150, 37, 900] {
            let ours = expectation(f32::from(to_our_scale(score)), SCALE as f32);
            assert!((ours - expectation(f32::from(score), LEELA_SCALE)).abs() < 1e-3);
        }
    }

    /// Une source qui rend toujours le même tampon, comme un chargeur de
    /// bullet qui boucle sur un fichier.
    #[derive(Clone)]
    struct Repeat(Vec<ChessBoard>);

    impl DataReader<ChessBoard> for Repeat {
        fn read_chunks<F: FnMut(&[ChessBoard]) -> bool>(&self, _: usize, mut f: F) {
            while !f(&self.0) {}
        }
    }

    fn scored(score: i16) -> ChessBoard {
        ChessBoard {
            score,
            ..Default::default()
        }
    }

    #[test]
    fn le_melange_tient_sa_part_dans_chaque_tranche_et_rameme_leela_a_notre_echelle() {
        // Des tampons de tailles premières entre elles et avec la tranche :
        // la part ne doit rien devoir à un alignement.
        let reader = MixedReader {
            ours: Repeat(vec![scored(100); 7]),
            leela: Repeat(vec![scored(3303); 5]),
            leela_share: 0.25,
            slice: 1000,
        };
        let mut slices = 0;
        reader.read_chunks(0, |slice| {
            assert_eq!(slice.len(), 1000);
            let leela = slice.iter().filter(|board| board.score == 4000).count();
            let ours = slice.iter().filter(|board| board.score == 100).count();
            assert_eq!((leela, ours), (250, 750), "tranche {slices}");
            slices += 1;
            slices == 4
        });
        // Et la lecture s'arrête quand l'entraîneur le demande.
        assert_eq!(slices, 4);
        // Une part qui ne tombe pas juste : à une position près, à chaque
        // tranche, et jamais deux positions de Leela d'affilée sous 1/2.
        let reader = MixedReader {
            ours: Repeat(vec![scored(1); 3]),
            leela: Repeat(vec![scored(2); 11]),
            leela_share: 0.3,
            slice: 997,
        };
        let mut seen = (0u64, 0u64);
        reader.read_chunks(0, |slice| {
            for pair in slice.windows(2) {
                assert!(!(pair[0].score != 1 && pair[1].score != 1));
            }
            seen.0 += slice.iter().filter(|board| board.score != 1).count() as u64;
            seen.1 += slice.len() as u64;
            seen.1 >= 997 * 5
        });
        let expected = 0.3 * seen.1 as f64;
        assert!((seen.0 as f64 - expected).abs() <= 1.0, "{seen:?}");
    }

    #[test]
    fn le_melange_lit_les_binpacks_par_le_chargeur_de_bullet() {
        let dir = scratch("melange");
        let path = dir.join("essai.binpack");
        let entries = write_binpack(&path);
        let marker = i16::MIN + 7;
        let reader = MixedReader {
            ours: Repeat(vec![scored(marker); 13]),
            leela: SfBinpackLoader::new(path.to_str().unwrap(), 1, 1, keep_binpack),
            leela_share: 0.5,
            slice: 4096,
        };
        let mut boards = Vec::new();
        reader.read_chunks(0, |slice| {
            boards.extend_from_slice(slice);
            true
        });
        let leela: Vec<_> = boards
            .iter()
            .filter(|board| board.score != marker)
            .collect();
        assert_eq!(leela.len(), 2048);
        for board in leela {
            // Une position gardée du fichier, son score ramené à notre échelle.
            assert!(
                entries
                    .iter()
                    .any(|entry| keep_binpack(entry) && to_our_scale(entry.score) == board.score),
                "score {} : pas un score ramené du fichier",
                board.score
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
