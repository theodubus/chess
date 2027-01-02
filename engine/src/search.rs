//! Recherche : negamax avec élagage alpha-bêta, approfondissement itératif et
//! recherche de quiescence.
//!
//! # Pourquoi negamax et pas minimax
//!
//! Le minimax à deux branches demande d'alterner explicitement `max` et `min`
//! selon le trait. Le moteur Python de 2022 s'y était trompé : le `min` était
//! appliqué à tous les niveaux, ce qui remontait le minimum de *toutes* les
//! feuilles, y compris celles atteintes par ses propres coups. Correct par
//! accident à profondeur 2, faux au-delà.
//!
//! Le negamax n'a qu'une branche : `-search(-β, -α)`. L'alternance devient
//! structurelle au lieu de dépendre d'un `if` qu'on peut écrire de travers.
//! C'est pourquoi [`crate::eval::evaluate`] rend toujours son score du point de
//! vue du camp au trait.
//!
//! # Pourquoi la quiescence n'est pas optionnelle
//!
//! Évaluer à profondeur fixe au milieu d'un échange fait croire une position
//! gagnante alors qu'on va perdre sa dame au coup suivant. C'était la faiblesse
//! la plus coûteuse du moteur de 2022. La quiescence prolonge la recherche
//! jusqu'à une position calme : quelques dizaines de lignes, plusieurs centaines
//! d'Elo.

use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use cozy_chess::{BitBoard, Board, Color, Move, Piece, PieceMoves, Rank, Square};

use crate::eval::{self, DRAW, INFINITY, MATE, MATE_THRESHOLD};
use crate::memory::Histories;
use crate::nnue::{Accumulators, Network, RefreshCache};
use crate::position::{Position, piece_at, repetitions};
use crate::see;
use crate::tt::{Bound, Hit, QS_DEPTH, TranspositionTable, pack_move, unpack_move};

/// Un entier écrit en décimal, lu À LA COMPILATION — la valeur d'un
/// [`reglage!`] remplacée par sa variable d'environnement (n° 19). Une valeur
/// illisible arrête la compilation au lieu de jouer avec un défaut.
const fn reglage_lu(texte: &str) -> i64 {
    let octets = texte.as_bytes();
    let (signe, mut i) = if !octets.is_empty() && octets[0] == b'-' {
        (-1, 1)
    } else {
        (1, 0)
    };
    assert!(i < octets.len(), "réglage vide");
    let mut valeur: i64 = 0;
    while i < octets.len() {
        let chiffre = octets[i];
        assert!(chiffre.is_ascii_digit(), "réglage illisible");
        assert!(valeur < i64::MAX / 100, "réglage trop grand");
        valeur = valeur * 10 + (chiffre - b'0') as i64;
        i += 1;
    }
    signe * valeur
}

/// Une constante de la recherche que le réglage automatique (n° 19) peut
/// remplacer : sans la variable d'environnement `SR_<NOM>`, elle vaut son
/// défaut, et le binaire est celui d'avant au bit près ; avec elle, sa valeur
/// est lue au moment de compiler.
///
/// **À la compilation, jamais en option UCI** : une constante se plie dans le
/// code machine, une option se lirait à chaque nœud, et l'arbre par défaut ne
/// peut pas bouger — aucun chemin de lecture ne s'ajoute à la recherche. Un
/// jeu de paramètres coûte un binaire ; le pilote (`tools/src/bin/spsa.rs`)
/// en construit deux par perturbation. Une valeur qui ne tient pas dans le
/// type arrête la compilation. Chaque paramètre d'un état de
/// `tools/spsa/` nomme une de ces constantes, à son défaut : un test du
/// pilote le vérifie, sans quoi un nom mal écrit serait ignoré en silence et
/// la campagne réglerait un paramètre fantôme.
macro_rules! reglage {
    ($(#[$doc:meta])* $nom:ident: $type:ty = $defaut:expr) => {
        $(#[$doc])*
        const $nom: $type = match option_env!(concat!("SR_", stringify!($nom))) {
            Some(texte) => {
                let valeur = reglage_lu(texte);
                // Par `i128` : un aller-retour par `i64` laisserait passer un
                // négatif replié dans un type non signé.
                assert!(
                    <$type>::MIN as i128 <= valeur as i128 && valeur as i128 <= <$type>::MAX as i128,
                    "réglage hors du type"
                );
                valeur as $type
            }
            None => $defaut,
        };
    };
}

reglage! {
    /// L'échelle matérielle (B-0118) : l'évaluation du réseau se multiplie par
    /// `(EVAL_MATERIAL_BASE + phase) / (EVAL_MATERIAL_BASE + 100)`, la phase
    /// valant cent au départ. Plus elle est petite, plus les finales se tassent.
    EVAL_MATERIAL_BASE: i32 = 230
}

reglage! {
    /// Ce que gagne dans l'ordre, en fois la valeur de sa pièce, un tranquille
    /// qui la retire d'une case qu'une pièce de moindre valeur attaque, et que
    /// perd celui qui l'y pose — voir [`lesser_attacks`] (T-0171 ; 20 chez
    /// Stockfish 19).
    ESCAPE_WEIGHT: i32 = 20
}

reglage! {
    /// Ce que la gravité de la continuation amortit du papillon, sur 128 — voir
    /// [`Search::continuation_base`].
    GRAVITY_BUTTERFLY: i32 = 64
}

reglage! {
    /// La même, de chacune de ses deux notes de contexte.
    GRAVITY_CONTEXT: i32 = 128
}

/// Une base négative sous −100 diviserait par zéro ou retournerait le signe.
const _: () = assert!(EVAL_MATERIAL_BASE >= 0, "EVAL_MATERIAL_BASE >= 0");

/// Profondeur maximale de la recherche principale.
pub const MAX_DEPTH: u32 = 64;

/// Nombre de « pièce colorée × case d'arrivée » : ce qui identifie un coup
/// dans l'historique de continuation, douze pièces sur soixante-quatre cases.
pub(crate) const PIECE_TO: usize = 12 * 64;

/// Les deux coups qui précèdent un nœud, pour l'historique de continuation :
/// aucun, à la racine ou après un coup nul.
#[cfg(test)]
const NO_CONTEXT: [Option<usize>; 2] = [None, None];

/// Plafond de profondeur, quiescence comprise. Borne les tableaux indexés par
/// ply et empêche une quiescence pathologique de déborder la pile.
pub const MAX_PLY: usize = 128;

/// Nombre maximal de fils de recherche, l'option UCI `Threads`.
///
/// **1 024, comme Stockfish** (`max(1024, 4 × fils matériels)`), et non une
/// borne tirée de nos machines : c'est l'organisateur d'une compétition qui
/// règle `Threads`, et ses serveurs offrent des centaines de fils — TCEC en
/// donne 512 à sa saison 28, selon des sources secondaires. La borne n'existe
/// que pour qu'une valeur aberrante ne crée pas des millions de recherches :
/// chaque auxiliaire occupe **4,7 Mio** de mémoire résidente, ses historiques
/// surtout (mesuré le 22 déc. 2026), soit ~4,7 Gio à 1 024 fils.
///
/// **L'échelle n'est mesurée qu'à deux fils** — +42 Elo contre un, B6 —, les
/// runners de mesure n'ayant que deux cœurs physiques. 64 jusqu'au verdict.
pub const MAX_THREADS: usize = 1024;

/// Profondeur maximale à laquelle on ose la futilité inverse.
///
/// Au-delà, le score statique cesse de prédire ce que la recherche trouverait :
/// il reste trop de coups à jouer pour qu'une évaluation immobile fasse foi.
const RFP_MAX_DEPTH: i32 = 8;

reglage! {
    /// Marge de la futilité inverse, par unité de profondeur restante.
    ///
    /// Elle croît avec la profondeur parce que plus il reste de coups, plus le
    /// score peut encore bouger. **Mesuré le 15 sept. 2026 sur des positions tirées
    /// de vraies parties** : la condition se déclenche sur 44,7 % des nœuds
    /// candidats à 100 par profondeur, 47,4 % à 75, 40,0 % à 150 — la sensibilité à
    /// la marge est faible. 100 par profondeur, la valeur conventionnelle, a
    /// tenu jusqu'au θ de la première campagne SPSA (J-2026-12-03-B), qui la
    /// porte à 99 ; celui de la deuxième (J-2026-12-12-N), à 97 ; celui de la
    /// campagne élargie (J-2026-12-27-D), à 98.
    RFP_MARGIN: i32 = 98
}

reglage! {
    /// Ce que [`RFP_MARGIN`] perd, par pli, quand la position s'améliore
    /// (T-0179). Sous le plancher de [`RFP_MARGIN`] : la coupure rend toujours
    /// au moins bêta.
    RFP_IMPROVING: i32 = 6
}

/// Profondeur maximale de la futilité aux nœuds frontières (C39) — celle
/// jusqu'où la sonde a mesuré ses dégâts.
const FP_MAX_DEPTH: i32 = 6;

/// Profondeur restante sous laquelle ProbCut ne tente rien : la quiescence et
/// la futilité inverse y décident déjà.
const PROBCUT_MIN_DEPTH: i32 = 3;

reglage! {
    /// L'écart au-dessus de bêta que ProbCut exige d'une capture, en unités du
    /// réseau (T-0154).
    ///
    /// À l'écran de la profondeur 16, 180 rend l'arbre × 0,951, 241 — la
    /// valeur de Stockfish 19 — × 0,954, et 320 × 0,984 : rien ne sépare les
    /// deux premières, la plus petite prend le match.
    PROBCUT_MARGIN: i32 = 180
}

reglage! {
    /// Ce que [`PROBCUT_MARGIN`] perd quand la position s'améliore. 64, la
    /// valeur de Stockfish 19, jusqu'au θ de la campagne élargie
    /// (J-2026-12-27-D).
    PROBCUT_IMPROVING: i32 = 63
}

reglage! {
    /// Marge de la futilité aux nœuds frontières : `FP_BASE + FP_PER_DEPTH × d`,
    /// en unités du RÉSEAU — mesurée à son échelle, pas transposée d'une autre
    /// (n° 9, troisième écran, 5 oct. 2026). Sur 5 276 recherches de parties
    /// rejouées, à chaque profondeur, la plus petite marge qui détruit au plus
    /// 2 % des montées d'`alpha` des coups tranquilles cherchés, puis la droite
    /// la plus proche par-dessus : elle saute environ 60 % de ces coups, et
    /// retire 29 % de l'arbre à la profondeur 12. Cette droite valait 140 et
    /// 20 ; le θ de la première campagne SPSA (J-2026-12-03-B) la porte à 135
    /// et 19, celui de la deuxième (J-2026-12-12-N) à 137 et 19, celui de la
    /// campagne élargie (J-2026-12-27-D) à 144 et 20.
    FP_BASE: i32 = 144
}

reglage! {
    /// Pente de la marge de la futilité aux nœuds frontières — voir [`FP_BASE`].
    FP_PER_DEPTH: i32 = 20
}

reglage! {
    /// La perte qu'une capture de la quiescence peut montrer à l'échange avant
    /// d'être sautée, en valeurs de pièces — voir [`quiescence_see_prunable`]
    /// (T-0179).
    SEE_QS_MARGIN: i32 = -20
}

/// Profondeur minimale pour tenter un coup nul.
///
/// En dessous, la recherche réduite serait si courte que l'élagage ne
/// rapporterait rien tout en pouvant tromper.
const NULL_MOVE_MIN_DEPTH: i32 = 3;

/// Les fractions d'un pli où se comptent les réductions.
const PLY_FRACTION: i32 = 1_024;

reglage! {
    /// Réduction de base de la recherche qui suit un coup nul, en 1/1024 de
    /// pli — voir [`null_move_reduction`].
    NULL_MOVE_BASE: i32 = 3_237
}

reglage! {
    /// Ce que cette réduction gagne par pli de profondeur restante, en 1/1024 :
    /// 342 rendait `depth / 3` à toute profondeur du moteur ; le θ de la campagne
    /// élargie (J-2026-12-27-D) l'en éloigne.
    NULL_MOVE_SLOPE: i32 = 378
}

reglage! {
    /// Ce qu'elle gagne quand l'évaluation dépasse bêta de 256 unités du
    /// réseau, en 1/1024 de pli, trois plis au plus (T-0179).
    NULL_MOVE_EVAL: i32 = -52
}

/// Profondeur restante à partir de laquelle un nœud sans coup de la table
/// se cherche un pli moins profond — voir [`iir_depth`].
const IIR_MIN_DEPTH: i32 = 4;

/// Profondeur restante maximale à laquelle une capture perdante se saute
/// dans la recherche principale — voir [`see_prunable_main`].
const SEE_PRUNE_MAX_DEPTH: i32 = 6;

reglage! {
    /// Ce qu'une capture peut perdre au compte de l'échange statique, par pli de
    /// profondeur restante, avant d'être sautée — voir [`see_prunable_main`].
    SEE_PRUNE_MARGIN: i32 = 74
}

/// Profondeur restante minimale des extensions singulières — voir
/// [`singular_beta`].
const SINGULAR_MIN_DEPTH: i32 = 8;

reglage! {
    /// La marge des extensions singulières, par pli de profondeur restante, en
    /// unités du réseau — voir [`singular_beta`].
    SINGULAR_MARGIN: i32 = 4
}

reglage! {
    /// Ce qui s'ajoute à [`SINGULAR_MARGIN`], en seizièmes par pli (T-0179) :
    /// quatre unités entières sont trop grosses pour se régler. À −30, la marge
    /// vaut 2,1 par pli, le θ de la campagne élargie (J-2026-12-27-D).
    SINGULAR_SIXTEENTHS: i32 = -30
}

reglage! {
    /// De combien il faut que les autres coups tombent sous `sbeta`, en unités
    /// du réseau, pour que le coup singulier gagne un DEUXIÈME pli, hors de la
    /// variante principale — voir [`extra_singular_plies`] (T-0178).
    SINGULAR_DOUBLE_MARGIN: i32 = 12
}

reglage! {
    /// La même, pour un troisième pli.
    SINGULAR_TRIPLE_MARGIN: i32 = 100
}

/// Au plus tant d'extensions doubles ou triples par chemin : sans borne, une
/// suite de coups singuliers s'approfondirait à chaque pas au lieu de finir.
const MAX_DOUBLE_EXTENSIONS: u32 = 6;

/// Profondeur minimale pour réduire un coup tardif.
const LMR_MIN_DEPTH: i32 = 3;

/// Rang à partir duquel un coup est considéré comme tardif.
///
/// Les premiers coups sont ceux que l'ordonnancement juge les plus
/// prometteurs — coup de la table, captures. Les réduire reviendrait à saboter
/// le travail de l'ordonnancement.
const LMR_FIRST_REDUCED: usize = 3;

/// Profondeur restante maximale à laquelle l'élagage par compte de coups
/// s'applique.
///
/// **Choisi par la mesure, pas par convention.** Instrumenté le 15 sept. 2026
/// sur 150 positions tirées de vraies parties, recherche à profondeur 10 :
/// **75,6 % des nœuds éligibles sont à la profondeur 1**, et passer de 3 à 8
/// change l'élagage de 0,2 point et le risque de 0,005. Il y a un vrai
/// plateau ; 3 est là où il commence.
const LMP_MAX_DEPTH: i32 = 3;

/// Les plis que perd un coup de la table qui n'est pas seul à tenir, là où une
/// coupure s'attend — voir [`table_move_extension`]. Un pli à son entrée (C47),
/// aux seuls nœuds où la table la promettait ; trois, et aux nœuds de coupure
/// aussi, rendent l'arbre à × 0,896 au rejeu de 4 071 positions de parties,
/// profondeur 12 (J-2026-12-23-AG).
const NEGATIVE_EXTENSION: i32 = 3;

reglage! {
    /// Nombre de coups tranquilles toujours examinés, avant le terme quadratique.
    ///
    /// **La mesure a borné le risque, elle n'a pas choisi cette valeur** — et c'est
    /// la différence avec `RFP_MARGIN`, dont la sensibilité mesurée était faible.
    /// Ici le compromis est **monotone et sans genou** : au seuil `base + d²`, sur
    /// le même échantillon, la part des coups tranquilles élagués et celle des
    /// montées d'`alpha` détruites tombent ensemble, continûment.
    ///
    /// | base | tranquilles élagués | montées d'`alpha` détruites |
    /// |---|---|---|
    /// | 3 (conventionnel) | 68,5 % | **6,1 %** |
    /// | **6** | **58,4 %** | **3,8 %** |
    /// | 8 | 52,0 % | 3,0 % |
    /// | 12 | 39,8 % | 2,0 % |
    ///
    /// 6 est le premier candidat soumis au SPRT : il garde l'essentiel de
    /// l'élagage disponible en divisant par 1,6 le risque de la valeur
    /// conventionnelle. **Si le verdict est H0, bissecter par le seuil avant de
    /// conclure quoi que ce soit sur LMP lui-même.** 5 depuis le θ de la
    /// première campagne SPSA (J-2026-12-03-B).
    LMP_BASE: usize = 5
}

reglage! {
    /// Ce qui s'ajoute à [`LMP_BASE`], en seizièmes de coup (T-0179).
    LMP_SIXTEENTHS: i32 = 5
}

reglage! {
    /// Ce que le seuil de compte gagne par pli au carré, en seizièmes.
    LMP_SLOPE: i32 = 13
}

/// Profondeur à partir de laquelle on ose une fenêtre étroite.
///
/// En dessous, le score d'une itération à l'autre bouge trop pour qu'une
/// prédiction serve à quoi que ce soit : on chercherait étroit pour rien et
/// l'on paierait des recherches répétées.
const ASPIRATION_MIN_DEPTH: u32 = 4;

reglage! {
    /// Demi-largeur initiale de la fenêtre, en centièmes de pion.
    ///
    /// Trop étroite, la fenêtre échoue sans cesse et chaque échec coûte une
    /// recherche complète ; trop large, elle ne coupe plus rien. 25, la valeur
    /// conventionnelle ; 18 depuis le θ de la première campagne SPSA
    /// (J-2026-12-03-B), 14 depuis celui de la deuxième (J-2026-12-12-N), 9
    /// depuis celui de la campagne élargie (J-2026-12-27-D).
    ASPIRATION_DELTA: i32 = 9
}

reglage! {
    /// L'élargissement de la fenêtre d'aspiration à chaque échec, en pour cent.
    ASPIRATION_GROWTH: i32 = 55
}

/// Taille du tampon de coups d'un nœud.
///
/// **218 est le nombre maximal de coups légaux d'une position d'échecs**, borne
/// établie par recherche exhaustive et non par estimation. 256 laisse donc une
/// marge confortable tout en gardant une puissance de deux.
///
/// L'ardoise complète pèse `MAX_PLY × MAX_MOVES × 12` octets, soit 384 Ko,
/// alloués une fois pour toutes avec la recherche.
const MAX_MOVES: usize = 256;

/// La tranche d'ardoise d'un ply : tout ce qu'un nœud écrit de ses coups.
#[derive(Clone)]
struct Slate {
    /// Les coups notés, triés par étage — tous sauf les tranquilles de
    /// `negamax`.
    moves: [(Move, i32); MAX_MOVES],
    /// Les tranquilles de `negamax`, une clé chacun : voir [`quiet_key`].
    keys: [i32; MAX_MOVES],
}

impl Slate {
    const BLANK: Self = Self {
        moves: [(NO_MOVE, 0); MAX_MOVES],
        keys: [NO_KEY; MAX_MOVES],
    };

    /// L'ardoise entière, une tranche par ply.
    fn stack() -> Vec<Self> {
        vec![Self::BLANK; MAX_PLY]
    }
}

/// Aucun coup : sous toute clé de [`quiet_key`].
const NO_KEY: i32 = 0;

/// Ce qui rend positive la note d'un tranquille, somme de trois historiques en
/// `i16`, de l'historique de pions sous son poids et de la fuite sous le sien :
/// les bornes se vérifient à la compilation.
const QUIET_NOTE_BIAS: i32 = 1 << 18;
const QUIET_NOTE_PAWNS: i32 = PAWN_HISTORY_128 * PAWN_HISTORY_CAP as i32 / 128;
const _: () = assert!(PAWN_HISTORY_128 >= 0, "PAWN_HISTORY_128 >= 0");
const QUIET_NOTE_ESCAPE: i32 = ESCAPE_WEIGHT * ESCAPE_VALUE[Piece::Queen as usize];
const _: () = assert!(ESCAPE_WEIGHT >= 0, "ESCAPE_WEIGHT >= 0");
const QUIET_NOTE_EXTRA: i32 = QUIET_NOTE_PAWNS + QUIET_NOTE_ESCAPE;
const _: () = assert!(3 * (i16::MIN as i32) - QUIET_NOTE_EXTRA + QUIET_NOTE_BIAS > 0);
const _: () = assert!(3 * (i16::MAX as i32) + QUIET_NOTE_EXTRA + QUIET_NOTE_BIAS < 1 << 19);

/// Un coup tranquille en une clé de 32 bits : sa note au-dessus, ses cases
/// au-dessous.
///
/// Deux coups d'un même nœud n'ont jamais la même clé, puisqu'un tranquille ne
/// promeut pas : ses deux cases le nomment. L'ordre des clés est donc total —
/// à note égale, la case de départ la plus proche d'a1, puis l'arrivée — et
/// « la clé suivante » a un sens sans rien retenir des coups déjà rendus.
fn quiet_key(note: i32, from: Square, to: Square) -> i32 {
    let squares = from as i32 * 64 + to as i32;
    ((note + QUIET_NOTE_BIAS) << 12) + (4_095 - squares)
}

/// Le coup d'une clé de [`quiet_key`].
fn key_move(key: i32) -> Move {
    let squares = 4_095 - (key & 4_095);
    Move {
        from: Square::index((squares >> 6) as usize),
        to: Square::index((squares & 63) as usize),
        promotion: None,
    }
}

/// La plus grande clé strictement sous `last`, ou [`NO_KEY`].
///
/// C'est ce qui remplace le tri de l'étage des tranquilles. La plupart des
/// nœuds n'en demandent que quelques-uns avant de couper ou de cesser par
/// l'élagage par compte ; et le compilateur compare huit clés à la fois, par
/// paquets de taille fixe, sans `unsafe`. `keys` est donc fait de paquets
/// entiers, ce que [`Search::quiet_keys`] garantit : le bout d'un paquet
/// entamé ne serait pas lu.
fn next_key(keys: &[i32], last: i32) -> i32 {
    let mut top = [NO_KEY; KEY_LANES];
    for lanes in keys.as_chunks::<KEY_LANES>().0 {
        for (top, &key) in top.iter_mut().zip(lanes) {
            *top = (*top).max(if key < last { key } else { NO_KEY });
        }
    }
    top.into_iter().fold(NO_KEY, i32::max)
}

/// Les clés comparées à la fois : un registre AVX2.
const KEY_LANES: usize = 8;

/// Coup sentinelle servant à remplir l'ardoise à sa seule initialisation.
///
/// `a1a1` n'est jamais légal — c'est déjà ce que [`crate::tt::pack_move`]
/// emploie comme marqueur d'absence, et la même valeur sert ici pour la même
/// raison. Ces cases ne sont jamais lues : seules les `count` premières le sont.
///
/// **Mesuré le 15 sept. 2026** : remplir un tel tampon *à chaque nœud*, sur la
/// pile, coûte **3,5 % du temps de recherche** — plus cher que l'allocation
/// qu'il devait remplacer. Le tampon est donc rempli **une seule fois**, à la
/// construction de [`Search`], et découpé par ply le long de la récursion.
const NO_MOVE: Move = Move {
    from: Square::A1,
    to: Square::A1,
    promotion: None,
};

reglage! {
    /// Marge de l'élagage delta en quiescence, en centièmes de pion.
    ///
    /// Une capture ne rapporte, au mieux, que la pièce prise. Si le score statique
    /// plus cette pièce plus une marge reste sous `alpha`, la capture ne peut pas
    /// sauver la position et son sous-arbre est inutile.
    ///
    /// La marge couvre ce que la valeur de la pièce ne dit pas : un gain positionnel
    /// consécutif à la capture, ou une erreur de l'évaluation statique. Trop
    /// étroite, elle élague des captures qui sauvaient la position ; trop large,
    /// elle n'élague plus rien. La portée de l'élagage s'est mesurée à 200, la
    /// valeur conventionnelle, avant de l'écrire ; le θ de la première campagne
    /// SPSA (J-2026-12-03-B) la porte à 199, celui de la deuxième
    /// (J-2026-12-12-N) à 194, celui de la campagne élargie (J-2026-12-27-D) à
    /// 200.
    DELTA_MARGIN: i32 = 200
}

/// Le facteur, en centièmes, des marges d'aspiration et d'élagage delta quand
/// le réseau joue.
///
/// Ces deux marges ont été posées et mesurées en unités de l'évaluation faite
/// main. Le réseau porte des nombres ~2,2 fois plus grands là où elles
/// tranchent, et **mesuré en partie le 30 sept. 2026** (B8) : l'élagage delta
/// s'y trompait 24 fois plus souvent — la valeur faite main de la pièce prise
/// y compte deux fois trop peu —, l'aspiration y échouait 2,7 fois plus, et
/// dépensait 34 % des nœuds en recherches échouées contre 12 %. Les facteurs
/// qui ramènent ces taux sur ceux de la faite main valent 2,5 et 2,0 ; celui-ci
/// est leur moyenne géométrique. **La futilité inverse n'en prend pas** : au
/// réseau, elle coupait plus et se trompait moins.
///
/// **Le facteur appartient au réseau** : en embarquer un autre demande de
/// relancer la sonde (`tools/attic/b8-sonde-marges.patch`). Celui de N5l,
/// mesuré le 14 oct. 2026 (n° 17) : delta × 2,9, aspiration × 2,80, sa
/// moyenne géométrique 2,85 — hors de la plage où le facteur de N2 suffisait.
const NETWORK_MARGIN_PERCENT: i32 = 285;

/// Le facteur, en centièmes, qui ramène à la faite main une marge MESURÉE au
/// réseau — voir [`Search::network_margin`]. Il vaut le facteur en place quand
/// ces marges ont été posées (C39, C41), et il est figé : il ne suit pas
/// [`NETWORK_MARGIN_PERCENT`], parce qu'embarquer un autre réseau ne doit rien
/// changer à l'arbre de la faite main — le banc et les tests de recherche.
const HANDCRAFTED_MARGIN_PERCENT: i32 = 224;

/// Nombre de nœuds entre deux consultations de l'horloge et du drapeau d'arrêt.
///
/// Interroger `Instant::now()` à chaque nœud coûte plus cher que la recherche
/// elle-même ; ne jamais l'interroger fait perdre au temps.
const CHECK_INTERVAL: u64 = 2_048;

/// Contraintes transmises par `go`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limits {
    /// Temps restant aux blancs, en millisecondes.
    pub wtime: Option<u64>,
    /// Temps restant aux noirs, en millisecondes.
    pub btime: Option<u64>,
    /// Incrément des blancs, en millisecondes.
    pub winc: Option<u64>,
    /// Incrément des noirs, en millisecondes.
    pub binc: Option<u64>,
    /// Nombre de coups avant le prochain contrôle de pendule.
    pub movestogo: Option<u32>,
    /// Temps imposé pour ce coup, en millisecondes.
    pub movetime: Option<u64>,
    /// Profondeur maximale.
    pub depth: Option<u32>,
    /// Budget de nœuds.
    pub nodes: Option<u64>,
    /// Chercher jusqu'à réception de `stop`.
    pub infinite: bool,
    /// `go ponder` : chercher sur le temps de l'adversaire, la position qui
    /// suivrait le coup qu'on a parié. Les échéances sont posées comme pour un
    /// `go` ordinaire, mais ne s'appliquent qu'après `ponderhit`.
    pub ponder: bool,
}

/// Le score d'une position, tel qu'UCI le distingue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    /// Avantage en centièmes de pion, du point de vue du camp au trait.
    Cp(i32),
    /// Mat dans ce nombre de **coups** — positif pour le camp au trait.
    Mate(i32),
}

impl Score {
    /// Traduit un score interne, où un mat vaut `±(MATE - ply)`.
    #[must_use]
    pub fn from_internal(score: i32) -> Self {
        if score.abs() > MATE_THRESHOLD {
            // `MATE - |score|` est le nombre de demi-coups jusqu'au mat ;
            // UCI compte en coups, d'où l'arrondi supérieur de la moitié.
            let plies = MATE - score.abs();
            let moves = (plies + 1) / 2;
            Self::Mate(if score > 0 { moves } else { -moves })
        } else {
            Self::Cp(score)
        }
    }
}

/// Une ligne `info` prête à être émise par la couche UCI.
#[derive(Debug, Clone)]
pub struct Info {
    /// Profondeur atteinte.
    pub depth: u32,
    /// Score de la position.
    pub score: Score,
    /// Nœuds visités depuis le début de la recherche.
    pub nodes: u64,
    /// Durée écoulée, en millisecondes.
    pub time_ms: u64,
    /// Variante principale, en notation interne — à convertir pour UCI.
    pub pv: Vec<Move>,
    /// Remplissage de la table de transposition, en pour mille.
    pub hashfull: u32,
}

/// Table triangulaire de variante principale.
///
/// À chaque amélioration de `alpha`, le coup joué est préfixé à la variante
/// remontée par le nœud fils. La variante complète se lit alors au ply 0.
struct PvTable {
    moves: Vec<Option<Move>>,
    lengths: Vec<usize>,
}

impl PvTable {
    fn new() -> Self {
        Self {
            moves: vec![None; MAX_PLY * MAX_PLY],
            lengths: vec![0; MAX_PLY],
        }
    }

    fn clear(&mut self, ply: usize) {
        if ply < MAX_PLY {
            self.lengths[ply] = 0;
        }
    }

    fn push(&mut self, ply: usize, mv: Move) {
        if ply + 1 >= MAX_PLY {
            return;
        }
        self.moves[ply * MAX_PLY] = Some(mv);
        let child = self.lengths[ply + 1].min(MAX_PLY - 1);
        for index in 0..child {
            self.moves[ply * MAX_PLY + index + 1] = self.moves[(ply + 1) * MAX_PLY + index];
        }
        self.lengths[ply] = child + 1;
    }

    fn line(&self) -> Vec<Move> {
        (0..self.lengths[0])
            .filter_map(|index| self.moves[index])
            .collect()
    }
}

/// L'état d'une recherche.
pub struct Search {
    stop: Arc<AtomicBool>,
    nodes: u64,
    started: Instant,
    /// Instant au-delà duquel la recherche s'interrompt en cours d'itération.
    hard_deadline: Option<Instant>,
    /// Instants au-delà desquels on n'entame pas d'itération supplémentaire,
    /// un par classe de stabilité du coup — voir [`deadlines_ms`] et
    /// [`stability_class`].
    soft_deadlines: Option<[Instant; STABILITY_CLASSES]>,
    /// Vrai quand la pendule du coup rend un incrément, sans contrôle annoncé :
    /// la seule que [`soft_factor`] module — voir [`increment_clock`].
    modulated: bool,
    /// Les nœuds passés sous chaque coup de la racine pendant l'itération en
    /// cours, fenêtres d'aspiration comprises : l'effort que lit
    /// [`soft_factor`].
    root_effort: Vec<(Move, u64)>,
    /// Ce que la dernière itération achevée dit à la pendule — voir
    /// [`Self::soft_passed`].
    signals: Signals,
    /// Le score rendu par la recherche d'avant, du même camp puisque chacun
    /// ne cherche qu'à son tour : la chute se mesure contre lui. Oublié par
    /// `ucinewgame`.
    last_score: Option<i32>,
    /// Budget de nœuds, quand `go nodes` en impose un.
    node_limit: Option<u64>,
    /// Vrai tant que la recherche PONDÈRE : lancée par `go ponder`, pas encore
    /// confirmée par `ponderhit`. Partagé avec la couche UCI, qui seule
    /// l'écrit — à vrai AVANT de lancer le fil, à faux sur `ponderhit` ou
    /// `stop`. L'écrire depuis le fil de recherche ouvrirait une course : un
    /// `ponderhit` arrivé avant le démarrage du fil serait perdu, et le moteur
    /// pondérerait jusqu'à perdre au temps.
    pondering: Arc<AtomicBool>,
    /// La variante de la dernière itération ACHEVÉE. Son deuxième coup est le
    /// pari annoncé par `bestmove … ponder …`. On ne la relit pas dans la
    /// table de variante après coup : une itération interrompue l'a peut-être
    /// déjà écrasée en partie.
    last_pv: Vec<Move>,
    aborted: bool,
    /// Clés Zobrist de la partie puis du chemin courant dans l'arbre.
    path: Vec<u64>,
    /// La longueur de `path` à l'entrée de la racine : `negamax` y confronte
    /// chaque `ply` en test — voir son début.
    #[cfg(test)]
    path_base: Option<usize>,
    /// Indices, dans `path`, des positions atteintes par un coup nul — une
    /// pile, puisque les coups nuls s'emboîtent.
    ///
    /// Une répétition ne se cherche jamais au-delà du dernier. Un coup nul
    /// n'existe dans aucune vraie partie : une « répétition » qui le traverse
    /// compare la ligne supposée à une position qu'elle ne peut pas retrouver.
    /// Le cas courant est bête — deux coups nuls de suite recréent la position
    /// de départ, au même trait, et la recherche y voyait une nulle. Mesuré en
    /// partie le 23 sept. 2026, c'étaient **87,8 %** des répétitions qu'elle
    /// détectait (C23, `tools/README.md`). Stockfish borne sa fenêtre de même
    /// (`pliesFromNull`).
    null_marks: Vec<usize>,
    pv: PvTable,
    root_best: Option<Move>,
    /// Mémoire des positions déjà évaluées, conservée entre les coups — et
    /// PARTAGÉE entre les fils d'une même recherche : c'est tout Lazy SMP
    /// (B6). Ses entrées sont atomiques depuis B9, `store` prend `&self`.
    tt: Arc<TranspositionTable>,
    /// Nombre de fils de recherche, l'option UCI `Threads`. Un par défaut.
    threads: usize,
    /// Les fils auxiliaires : `threads - 1` recherches complètes, chacune avec
    /// ses killers, son historique et son ardoise, qui cherchent la même
    /// position que celle-ci et ne communiquent avec elle QUE par la table.
    /// Vide avec un seul fil — le cas par défaut, le moteur d'avant B6 au
    /// nœud près.
    helpers: Vec<Search>,
    /// Le drapeau d'arrêt des auxiliaires, distinct de `stop`, qui appartient
    /// à l'interface : c'est la fin de la recherche PRINCIPALE qui les arrête,
    /// et elle a ses raisons à elle — profondeur atteinte, mat, échéance.
    helper_stop: Arc<AtomicBool>,
    /// Les nœuds que TOUS les fils — principal compris — ont publiés pendant
    /// la recherche en cours. Chacun y verse son compte tous les
    /// `CHECK_INTERVAL` nœuds, et le reste en finissant : un compteur partagé
    /// incrémenté à chaque nœud coûterait une instruction verrouillée par
    /// nœud, et sa ligne de cache ferait la navette entre les cœurs.
    ///
    /// Le fil principal y publie AUSSI, et c'est ce qui permet à chaque fil de
    /// tenir le budget de `go nodes` lui-même. Tenu par le seul fil principal,
    /// le budget débordait sans borne dès qu'il manquait de CPU : les
    /// auxiliaires cherchaient sans rien vérifier — 66 792 et 68 177 nœuds pour
    /// un budget de 50 000, reproduits en serrant les trois fils sur un seul
    /// cœur (`taskset -c 0`), 24 sept. 2026.
    published_nodes: Arc<AtomicU64>,
    /// Les nœuds de CE fil déjà versés dans `published_nodes`.
    published: u64,
    /// Vrai pour un auxiliaire. Il publie ses nœuds, ne rapporte rien, ne
    /// consulte aucune pendule et ne touche pas à la génération de la table.
    is_helper: bool,
    /// Deux coups tranquilles par ply ayant provoqué une coupure bêta.
    ///
    /// Un coup qui réfute une variante à un ply donné en réfute souvent
    /// d'autres au même ply : l'essayer tôt coûte un test et rapporte beaucoup.
    killers: Vec<[u16; 2]>,
    /// Ce que les recherches ont appris : le papillon, la continuation et
    /// l'historique de correction, en un seul bloc — voir [`Histories`].
    histories: Box<Histories>,
    /// Par ply : la pièce et la case d'arrivée du coup qui y a mené, `None`
    /// après un coup nul. Chaque case est écrite par le nœud parent avant
    /// d'être lue par l'enfant, et la racine n'est jamais écrite : aucune
    /// remise à zéro n'est nécessaire entre deux recherches.
    moved: Vec<Option<usize>>,
    /// L'évaluation statique de chaque ply du chemin, `None` quand le nœud
    /// était en échec : le point de comparaison du drapeau `improving` —
    /// voir [`is_improving`]. Écrite à chaque nœud de `negamax` avant ses
    /// enfants, donc ses entrées des plis au-dessus sont toujours celles du
    /// chemin courant.
    evals: Vec<Option<i32>>,
    /// Les extensions doubles ou triples du chemin courant, bornées par
    /// [`MAX_DOUBLE_EXTENSIONS`].
    double_extensions: u32,
    /// Par ply, le coup EXCLU d'une recherche singulière (C41) : elle cherche
    /// le nœud sans le coup de la table, pour savoir s'il est seul à tenir.
    /// Écrit et effacé par le nœud qui teste, au MÊME ply — la recherche
    /// singulière n'est pas un enfant, c'est le nœud privé d'un coup.
    excluded: Vec<Option<Move>>,
    /// Réductions précalculées, en 1/1024 de pli, indexées par profondeur puis
    /// par rang du coup.
    lmr: Vec<i32>,
    /// Ardoise de coups, une tranche par ply.
    ///
    /// Allouée une fois avec la recherche. Chaque nœud reçoit sa tranche et
    /// passe le reste à ses fils, ce qui donne à chacun un espace disjoint sans
    /// allocation ni remplissage par nœud.
    scratch: Vec<Slate>,
    /// Les valeurs que consulte l'évaluation. Le moteur emploie toujours les
    /// valeurs par défaut ; seul le tuner en substitue d'autres.
    params: eval::Params,
    /// Le réseau NNUE, quand l'option `EvalFile` en a chargé un (A21). Sans
    /// lui, l'évaluation faite main — et pas un nœud de différence avec le
    /// moteur d'avant. Partagé en lecture seule entre les fils.
    network: Option<Arc<Network>>,
    /// Les accumulateurs NNUE, un couple par ply : ceux du ply `p` sont ceux
    /// de la position cherchée à ce ply. C'est la pile que la contrainte
    /// d'architecture réservait depuis le copy-make (A5) — jamais dans le
    /// `Board`, qu'on copie à chaque nœud.
    ///
    /// Seuls ceux de la racine se recalculent ; tous les autres sont DÉRIVÉS
    /// par le nœud parent, du coup et du plateau d'avant, juste avant de
    /// descendre — comme `moved`, écrit par le parent avant d'être lu par
    /// l'enfant. Vide sans réseau.
    accumulators: Vec<Accumulators>,
    /// Le cache des recalculs du réseau, propre à ce fil : quand un roi
    /// change de bloc, son camp repart de ce que ce bloc gardait au lieu de
    /// tout recalculer. Recréé avec le réseau, absent sans lui.
    refresh_cache: Option<RefreshCache>,
    /// Permet à un test de désactiver la seule futilité inverse.
    ///
    /// Hors test, la constante `true` est connue du compilateur : la condition
    /// disparaît à l'optimisation et ne coûte rien.
    #[cfg(test)]
    reverse_futility: bool,
    /// Permet à un test de désactiver le seul élagage delta, pour comparer deux
    /// recherches qui ne diffèrent que par lui.
    ///
    /// Sans ce commutateur, un test « le changement fait quelque chose » ne peut
    /// que comparer deux appels identiques — faute déjà commise sur ce projet le
    /// 14 sept. 2026, et qui rend le test creux.
    #[cfg(test)]
    delta_pruning: bool,
    /// Permet à un test de désactiver le seul élagage par compte de coups.
    #[cfg(test)]
    late_move_pruning: bool,
    /// Permet à un test de désactiver la seule futilité aux nœuds frontières.
    #[cfg(test)]
    frontier_futility: bool,
    /// Permet à un test de désactiver les seules extensions singulières.
    #[cfg(test)]
    singular_extensions: bool,
    /// Permet à un test de couper la seule modulation de la LMR par la note.
    #[cfg(test)]
    lmr_history: bool,
    /// Les profondeurs auxquelles la boucle d'aspiration a cherché la racine.
    #[cfg(test)]
    aspiration_depths: Vec<i32>,
    /// Permet à un test de désactiver la seule extension négative (C47),
    /// les extensions singulières restant actives.
    #[cfg(test)]
    negative_extensions: bool,
    /// Passe à vrai dès qu'un coup reçoit l'extension négative : le seul moyen
    /// pour un test de vérifier que `negative_extensions` la coupe sans reste,
    /// ce dont dépendent les recherches sans extension négative
    /// (`search_sans_neg`) des tests d'arbre.
    #[cfg(test)]
    negative_extended: bool,
    /// Le plus grand compte d'extensions doubles vu sur un chemin.
    #[cfg(test)]
    most_doubled: u32,
    /// Fait vérifier à chaque évaluation que les accumulateurs dérivés coup
    /// par coup sont ceux d'un recalcul complet, et compte les vérifications
    /// — sans ce compte, un test qui ne passerait jamais par là resterait
    /// vert.
    #[cfg(test)]
    checked_accumulators: Option<std::cell::Cell<u64>>,
}

impl Search {
    /// Crée une recherche pilotée par le drapeau d'arrêt fourni.
    #[must_use]
    pub fn new(stop: Arc<AtomicBool>) -> Self {
        Self::with_table(stop, Arc::new(TranspositionTable::default()))
    }

    /// Une recherche sur une table donnée — la sienne, ou celle qu'elle
    /// partage avec la recherche principale si c'est un auxiliaire.
    fn with_table(stop: Arc<AtomicBool>, tt: Arc<TranspositionTable>) -> Self {
        Self {
            stop,
            nodes: 0,
            started: Instant::now(),
            hard_deadline: None,
            soft_deadlines: None,
            modulated: false,
            root_effort: Vec::with_capacity(MAX_MOVES),
            signals: Signals::default(),
            last_score: None,
            pondering: Arc::new(AtomicBool::new(false)),
            last_pv: Vec::new(),
            node_limit: None,
            aborted: false,
            path: Vec::new(),
            #[cfg(test)]
            path_base: None,
            null_marks: Vec::new(),
            pv: PvTable::new(),
            root_best: None,
            tt,
            threads: 1,
            helpers: Vec::new(),
            helper_stop: Arc::new(AtomicBool::new(false)),
            published_nodes: Arc::new(AtomicU64::new(0)),
            published: 0,
            is_helper: false,
            killers: vec![[0; 2]; MAX_PLY],
            histories: Histories::new(),
            lmr: build_lmr_table(),
            moved: vec![None; MAX_PLY + 1],
            evals: vec![None; MAX_PLY + 1],
            double_extensions: 0,
            excluded: vec![None; MAX_PLY + 1],
            scratch: Slate::stack(),
            params: eval::Params::DEFAULT,
            network: None,
            accumulators: Vec::new(),
            refresh_cache: None,
            #[cfg(test)]
            reverse_futility: true,
            #[cfg(test)]
            delta_pruning: true,
            #[cfg(test)]
            late_move_pruning: true,
            #[cfg(test)]
            frontier_futility: true,
            #[cfg(test)]
            singular_extensions: true,
            #[cfg(test)]
            lmr_history: true,
            #[cfg(test)]
            aspiration_depths: Vec::new(),
            #[cfg(test)]
            negative_extensions: true,
            #[cfg(test)]
            negative_extended: false,
            #[cfg(test)]
            most_doubled: 0,
            #[cfg(test)]
            checked_accumulators: None,
        }
    }

    /// Redimensionne la table de transposition et la vide.
    pub fn resize_table(&mut self, megabytes: usize) {
        self.tt = Arc::new(TranspositionTable::new(megabytes));
        // Les auxiliaires tiennent encore l'ancienne : on les refait sur la
        // nouvelle, sans quoi chacun chercherait dans sa propre table.
        self.set_threads(self.threads);
    }

    /// Règle le nombre de fils de recherche — l'option UCI `Threads`, bornée
    /// à `[1, MAX_THREADS]`.
    ///
    /// Les auxiliaires se créent ici, une fois, et non à chaque coup : chacun
    /// porte une ardoise de 256 Kio, et la remplir à chaque `go` serait le
    /// coût d'initialisation que C15 a déjà payé une fois.
    pub fn set_threads(&mut self, threads: usize) {
        self.threads = thread_count(threads);
        let helpers = (1..self.threads).map(|_| self.new_helper()).collect();
        self.helpers = helpers;
    }

    /// Nombre de fils de recherche.
    #[must_use]
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// Un auxiliaire : même table, compteur de nœuds commun, et le drapeau
    /// d'arrêt que lève la recherche principale.
    fn new_helper(&self) -> Self {
        let mut helper = Self::with_table(Arc::clone(&self.helper_stop), Arc::clone(&self.tt));
        helper.published_nodes = Arc::clone(&self.published_nodes);
        helper.is_helper = true;
        helper.set_network(self.network.clone());
        helper
    }

    /// Branche un réseau NNUE, ou revient à l'évaluation faite main avec
    /// `None` — l'option UCI `EvalFile`. Les auxiliaires suivent : un fil qui
    /// évaluerait autrement que les autres remplirait la table partagée de
    /// scores d'une autre échelle.
    ///
    /// **Et la table se vide** : ses entrées portent l'évaluation brute du
    /// réseau d'avant (B-0054), que la recherche relirait pour celle du
    /// nouveau. Un auxiliaire n'y touche pas : il naît avec le réseau de la
    /// recherche principale, sur une table qu'elle remplit déjà.
    pub fn set_network(&mut self, network: Option<Arc<Network>>) {
        if !self.is_helper {
            self.tt.clear();
        }
        self.accumulators = if network.is_some() {
            vec![Accumulators::default(); MAX_PLY + 1]
        } else {
            Vec::new()
        };
        self.refresh_cache = network.as_deref().map(Network::refresh_cache);
        for helper in &mut self.helpers {
            helper.set_network(network.clone());
        }
        self.network = network;
    }

    /// Vrai si l'évaluation passe par un réseau NNUE.
    #[must_use]
    pub fn uses_network(&self) -> bool {
        self.network.is_some()
    }

    /// L'évaluation statique d'une position isolée, du point de vue du camp
    /// au trait — la commande `eval`. Celle qu'emploie la recherche, réseau
    /// compris, mais ses accumulateurs recalculés de zéro.
    #[must_use]
    pub fn evaluate(&self, board: &Board) -> i32 {
        match &self.network {
            Some(network) => network_eval(network, &network.refresh(board), board),
            None => eval::evaluate(board, &self.params),
        }
    }

    /// Une marge écrite en unités de la faite main, dans celles de
    /// l'évaluation qui joue : portée à l'échelle du réseau quand il y en a
    /// un, intacte sinon — voir [`NETWORK_MARGIN_PERCENT`].
    fn scaled_margin(&self, margin: i32) -> i32 {
        if self.network.is_some() {
            margin.saturating_mul(NETWORK_MARGIN_PERCENT) / 100
        } else {
            margin
        }
    }

    /// Une marge MESURÉE en unités du réseau, dans celles de l'évaluation qui
    /// joue : intacte quand un réseau joue, ramenée à l'échelle de la faite
    /// main sinon — l'inverse de [`Search::scaled_margin`], par le facteur
    /// figé [`HANDCRAFTED_MARGIN_PERCENT`]. La futilité aux nœuds frontières
    /// (C39) a été mesurée au réseau ; la faite main n'en reçoit que
    /// l'analogue.
    fn network_margin(&self, margin: i32) -> i32 {
        if self.network.is_some() {
            margin
        } else {
            margin.saturating_mul(100) / HANDCRAFTED_MARGIN_PERCENT
        }
    }

    /// Vrai si la futilité aux nœuds frontières est active : toujours, hors
    /// test.
    fn frontier_futility_on(&self) -> bool {
        #[cfg(test)]
        {
            self.frontier_futility
        }
        #[cfg(not(test))]
        {
            true
        }
    }

    /// La note qui module la LMR : celle du coup, toujours, hors test.
    fn lmr_note(&self, note: i32) -> i32 {
        #[cfg(test)]
        {
            if self.lmr_history { note } else { 0 }
        }
        #[cfg(not(test))]
        {
            note
        }
    }

    /// Vrai si les extensions singulières sont actives : toujours, hors test.
    fn singular_extensions_on(&self) -> bool {
        #[cfg(test)]
        {
            self.singular_extensions
        }
        #[cfg(not(test))]
        {
            true
        }
    }

    /// Vrai si l'extension négative est active : toujours, hors test.
    fn negative_extensions_on(&self) -> bool {
        #[cfg(test)]
        {
            self.negative_extensions
        }
        #[cfg(not(test))]
        {
            true
        }
    }

    /// L'évaluation statique de `board`, cherché au ply `ply`, corrigée de
    /// ce que les recherches ont appris de son erreur (n° 23). Le seul point
    /// d'entrée de l'évaluation dans la recherche : élagages, *improving*,
    /// quiescence, tous lisent l'évaluation corrigée — Stockfish 17.1.
    fn static_eval(&self, board: &Board, ply: usize) -> i32 {
        corrected(self.raw_eval(board, ply), self.correction(board, ply))
    }

    /// Ce que l'historique de correction ajoute à l'évaluation de `board`
    /// au ply `ply`.
    fn correction(&self, board: &Board, ply: usize) -> i32 {
        let us = board.side_to_move() as usize;
        let keys = correction_keys(board);
        let read = |table: &[i16], index: usize| table.get(index).copied().unwrap_or(0);
        correction_sum(
            read(
                &self.histories.pawn_correction,
                us * CORRECTION_SIZE + keys.pawn,
            ),
            read(
                &self.histories.minor_correction,
                us * CORRECTION_SIZE + keys.minor,
            ),
            [
                read(
                    &self.histories.non_pawn_correction,
                    us * CORRECTION_SIZE + keys.non_pawn[0],
                ),
                read(
                    &self.histories.non_pawn_correction,
                    (2 + us) * CORRECTION_SIZE + keys.non_pawn[1],
                ),
            ],
            self.continuation_correction_index(ply).map_or(0, |index| {
                read(&self.histories.continuation_correction, index)
            }),
        )
    }

    /// L'entrée de continuation du nœud au ply `ply` : l'avant-dernier coup,
    /// puis le dernier. Aucune après un coup nul, ni à la racine.
    fn continuation_correction_index(&self, ply: usize) -> Option<usize> {
        let last = self.moved.get(ply).copied().flatten()?;
        let before = self.moved.get(ply.checked_sub(1)?).copied().flatten()?;
        Some(before * PIECE_TO + last)
    }

    /// Apprend `bonus` — l'écart signé du résultat à l'évaluation, pondéré
    /// par la profondeur — dans chaque table, aux poids de Stockfish 17.1.
    fn update_correction(&mut self, board: &Board, ply: usize, bonus: i32) {
        let us = board.side_to_move() as usize;
        let keys = correction_keys(board);
        let continuation = self.continuation_correction_index(ply);
        let learn = |table: &mut [i16], index: usize, weight: i32| {
            if let Some(entry) = table.get_mut(index) {
                *entry = correction_gravity(*entry, bonus * weight / 128);
            }
        };
        learn(
            &mut self.histories.pawn_correction,
            us * CORRECTION_SIZE + keys.pawn,
            111,
        );
        learn(
            &mut self.histories.minor_correction,
            us * CORRECTION_SIZE + keys.minor,
            146,
        );
        learn(
            &mut self.histories.non_pawn_correction,
            us * CORRECTION_SIZE + keys.non_pawn[0],
            162,
        );
        learn(
            &mut self.histories.non_pawn_correction,
            (2 + us) * CORRECTION_SIZE + keys.non_pawn[1],
            162,
        );
        if let Some(index) = continuation {
            learn(&mut self.histories.continuation_correction, index, 143);
        }
    }

    /// L'évaluation statique BRUTE de `board` au ply `ply` : celle du réseau
    /// sur les accumulateurs de ce ply quand il y en a un, sinon la faite
    /// main.
    fn raw_eval(&self, board: &Board, ply: usize) -> i32 {
        let Some(network) = &self.network else {
            return eval::evaluate(board, &self.params);
        };
        let Some(accumulators) = self.accumulators.get(ply) else {
            // Hors de la pile — impossible, le ply étant borné par `MAX_PLY`
            // comme la pile elle-même. Le recalcul rend la fonction totale
            // sans jamais mêler les deux évaluations.
            return self.evaluate(board);
        };
        #[cfg(test)]
        if let Some(count) = &self.checked_accumulators {
            assert_eq!(
                *accumulators,
                network.refresh(board),
                "accumulateurs dérivés faux au ply {ply} sur {board}"
            );
            count.set(count.get() + 1);
        }
        network_eval(network, accumulators, board)
    }

    /// L'évaluation brute de `board` au ply `ply`, lue dans l'entrée de la
    /// table quand elle la porte, calculée sinon (B-0054) : la dernière
    /// couche du réseau épargnée, à arbre identique. Sous les tests, chaque
    /// valeur relue se confronte à celle qu'on recalcule, dans toute la suite.
    fn known_eval(&self, board: &Board, ply: usize, hit: Option<Hit>) -> i32 {
        let Some(stored) = hit.and_then(|hit| hit.eval) else {
            return self.raw_eval(board, ply);
        };
        #[cfg(test)]
        assert_eq!(
            stored,
            self.raw_eval(board, ply),
            "évaluation rangée fausse sur {board}"
        );
        stored
    }

    /// Dérive les accumulateurs du ply `ply + 1` pour `mv`, joué depuis
    /// `board` au ply `ply`. Sans réseau, rien.
    fn push_move(&mut self, board: &Board, mv: Move, ply: usize) {
        if let Some(network) = &self.network
            && let Some(cache) = &mut self.refresh_cache
            && let Some([before, after]) = self.accumulators.get_mut(ply..=ply + 1)
        {
            network.apply_move(before, after, board, mv, cache);
        }
    }

    /// Le coup nul ne déplace aucune pièce : les accumulateurs du ply suivant
    /// sont ceux-ci. Rangés par camp et non par trait, ils n'ont pas même à
    /// s'échanger.
    fn push_null(&mut self, ply: usize) {
        if let Some([before, after]) = self.accumulators.get_mut(ply..=ply + 1) {
            *after = *before;
        }
    }

    /// Vide la table de transposition. À appeler sur `ucinewgame`.
    pub fn clear_table(&mut self) {
        self.tt.clear();
        self.last_score = None;
        self.killers.fill([0; 2]);
        self.histories.butterfly.fill(0);
        self.histories.continuation.fill(0);
        self.histories.pawn.fill(0);
        self.clear_correction();
        for helper in &mut self.helpers {
            helper.histories.continuation.fill(0);
            helper.histories.pawn.fill(0);
            helper.clear_correction();
        }
    }

    /// Vide l'historique de correction.
    fn clear_correction(&mut self) {
        self.histories.pawn_correction.fill(0);
        self.histories.minor_correction.fill(0);
        self.histories.non_pawn_correction.fill(0);
        self.histories.continuation_correction.fill(0);
    }

    /// Taux de remplissage de la table, en pour mille.
    #[must_use]
    pub fn table_permille(&self) -> u32 {
        self.tt.permille_used()
    }

    /// Nombre de nœuds visités par la dernière recherche, tous fils compris.
    ///
    /// Pendant la recherche, les auxiliaires n'ont versé que ce qu'ils ont
    /// publié — à `CHECK_INTERVAL` nœuds près chacun ; après, le compte est
    /// exact, chacun publiant son reste en finissant.
    #[must_use]
    pub fn nodes(&self) -> u64 {
        // Les siens au nœud près, ceux des autres fils tels que publiés : le
        // compteur commun contient déjà la part publiée de ce fil-ci.
        self.nodes + self.published_nodes.load(Ordering::Relaxed) - self.published
    }

    /// Branche le drapeau de ponder que la couche UCI écrira.
    ///
    /// Séparé de [`Search::new`] pour ne pas changer une signature que tous
    /// les tests emploient : une recherche qu'on ne branche pas garde son
    /// propre drapeau, toujours faux, donc ne pondère jamais.
    pub fn set_ponder_flag(&mut self, pondering: Arc<AtomicBool>) {
        self.pondering = pondering;
    }

    fn is_pondering(&self) -> bool {
        self.pondering.load(Ordering::Relaxed)
    }

    /// Le coup qu'on parie que l'adversaire jouera après `best`.
    ///
    /// Le deuxième coup de la dernière variante ACHEVÉE, s'il prolonge bien
    /// `best`. Sinon — variante d'un seul coup, 3,42 % des recherches mesurées
    /// — le coup que la table retient pour la position d'après, comme le fait
    /// Stockfish (`extract_ponder_from_tt`, lu dans son source). Sinon rien :
    /// `bestmove` part alors sans `ponder`, et l'interface ne pondère pas ce
    /// coup-là.
    ///
    /// Le coup rendu est LÉGAL sur la position d'après `best` : le contrôle
    /// couvre une variante incohérente comme une collision de clés.
    #[must_use]
    pub fn ponder_move(&self, board: &Board, best: Move) -> Option<Move> {
        if !board.is_legal(best) {
            return None;
        }
        let mut child = board.clone();
        child.play_unchecked(best);

        let from_pv = match self.last_pv.as_slice() {
            [first, second, ..] if *first == best => Some(*second),
            _ => None,
        };
        from_pv
            .or_else(|| self.tt.probe(child.hash(), 0).and_then(|hit| hit.mv))
            .filter(|&mv| child.is_legal(mv))
    }

    /// Cherche le meilleur coup de la position.
    ///
    /// Renvoie `None` si la position n'a aucun coup légal, auquel cas la couche
    /// UCI répond `bestmove 0000`.
    pub fn go(
        &mut self,
        position: &Position,
        limits: &Limits,
        mut report: impl FnMut(&Info),
    ) -> Option<Move> {
        self.started = Instant::now();
        self.nodes = 0;
        self.published = 0;
        self.published_nodes.store(0, Ordering::Relaxed);
        self.aborted = false;
        self.root_best = None;
        self.last_pv.clear();
        self.path = position.history().to_vec();
        self.tt.new_search();
        // Les killers valent pour un ply donné d'une recherche donnée : les
        // garder d'un coup à l'autre proposerait des coups sans rapport.
        self.killers.fill([0; 2]);
        // Le papillon passe d'un coup à l'autre, comme la continuation : la
        // gravité oublie ce qui ne sert plus (n° 23). `ucinewgame` le vide.
        self.node_limit = limits.nodes;
        self.set_deadlines(limits, position.board().side_to_move());

        let board = position.board().clone();
        let max_depth = limits.depth.unwrap_or(MAX_DEPTH).clamp(1, MAX_DEPTH);

        // L'ardoise sort de `self` le temps de la recherche : sans cela, en
        // garder une tranche empruntée interdirait tout appel `&mut self`.
        // Elle y retourne juste après la boucle d'approfondissement.
        let mut scratch = std::mem::take(&mut self.scratch);
        // Une recherche précédente interrompue par une panique n'aurait pas
        // rendu l'ardoise. Sans cette reprise, toutes les recherches suivantes
        // s'arrêteraient au premier nœud en rendant le score statique — une
        // dégradation silencieuse, bien pire qu'un arrêt franc.
        if scratch.len() < MAX_PLY {
            scratch = Slate::stack();
        }

        // LAZY SMP (B6). Les auxiliaires cherchent la même position sur la
        // même table, sans pendule ni rapport ; seul ce fil-ci décide du coup.
        // Avec un seul fil, `helpers` est vide : aucun fil lancé, et pas un
        // nœud de différence avec le moteur d'avant B6.
        self.helper_stop.store(false, Ordering::Relaxed);
        let helper_stop = Arc::clone(&self.helper_stop);
        let history = position.history();
        let mut helpers = std::mem::take(&mut self.helpers);
        let best = std::thread::scope(|scope| {
            // Lève `helper_stop` en sortant de ce bloc, PANIQUE COMPRISE :
            // `scope` attend tous ses fils avant de rendre la main, et des
            // auxiliaires jamais arrêtés le feraient attendre pour toujours.
            let _stop = StopOnDrop(&helper_stop);
            for helper in &mut helpers {
                let board = &board;
                let node_limit = self.node_limit;
                scope.spawn(move || {
                    helper.search_as_helper(board, history, max_depth, node_limit);
                });
            }
            self.iterate(&board, max_depth, &mut scratch, &mut report)
        });
        self.helpers = helpers;
        self.scratch = scratch;

        // Filet de sécurité : si la toute première itération a été interrompue,
        // il faut tout de même jouer un coup légal plutôt que d'abandonner.
        let best = best.or_else(|| first_legal_move(&board));

        if limits.infinite {
            while !self.stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        // Une recherche qui FINIT pendant le ponder — mat trouvé, profondeur
        // maximale atteinte — n'a pas le droit de rendre son coup : l'interface
        // n'attend `bestmove` qu'après `ponderhit` ou `stop`, et le recevoir
        // pendant le tour adverse est une faute de protocole. C'est le piège
        // que l'on rate, et Stockfish l'écrit explicitement (« we simply wait
        // here »).
        while self.is_pondering() && !self.stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(1));
        }

        best
    }

    /// L'approfondissement itératif, commun à la recherche principale et aux
    /// auxiliaires. Rend le coup de la dernière itération ACHEVÉE.
    fn iterate(
        &mut self,
        board: &Board,
        max_depth: u32,
        scratch: &mut [Slate],
        report: &mut impl FnMut(&Info),
    ) -> Option<Move> {
        let mut best = None;
        let mut previous = DRAW;
        // Itérations achevées de suite sur le même coup, celle-ci comprise.
        let mut stable = 0;
        let mut steadiness = ScoreSteadiness::default();
        let before = self.last_score;
        // Les seuls accumulateurs recalculés de zéro : tout le reste de
        // l'arbre en dérive, coup par coup.
        if let (Some(network), Some(root)) = (&self.network, self.accumulators.first_mut()) {
            *root = network.refresh(board);
        }
        for depth in 1..=max_depth {
            self.root_effort.clear();
            let score = self.search_root(
                board,
                i32::try_from(depth).unwrap_or(1),
                depth,
                previous,
                scratch,
            );

            // Une itération interrompue a exploré ses coups dans le désordre :
            // son résultat est partiel et ne remplace pas le précédent.
            if self.aborted {
                break;
            }

            let Some(mv) = self.root_best else { break };
            stable = if best == Some(mv) { stable + 1 } else { 1 };
            best = Some(mv);
            previous = score;
            steadiness.push(score);
            self.last_score = Some(score);
            self.signals = Signals {
                stable,
                steady: steadiness.steps,
                effort: effort_permille(&self.root_effort, mv),
                drop: before.map_or(0, |before| before.saturating_sub(score)),
            };
            self.last_pv = self.pv.line();
            report(&Info {
                depth,
                score: Score::from_internal(score),
                nodes: self.nodes(),
                time_ms: self.elapsed_ms(),
                pv: self.last_pv.clone(),
                hashfull: self.tt.permille_used(),
            });

            // Un mat trouvé ne s'améliore pas en cherchant plus loin.
            if score.abs() > MATE_THRESHOLD {
                break;
            }
            // En ponder, l'échéance douce ne vaut pas : c'est le temps de
            // l'adversaire, on approfondit tant qu'il réfléchit. Elle
            // s'appliquera dès `ponderhit`, à la fin de l'itération en cours.
            // Laquelle s'applique dépend de la stabilité du coup (C25) : un
            // coup qui vient de changer mérite une itération de plus bien plus
            // qu'un coup inchangé depuis sept.
            if !self.is_pondering() && self.soft_passed(Instant::now()) {
                break;
            }
        }
        best
    }

    /// Ce que cherche un fil auxiliaire : la même position que la recherche
    /// principale, par le même approfondissement, sans pendule ni rapport. Il
    /// s'arrête quand elle lève `helper_stop`, ou de lui-même s'il atteint la
    /// profondeur maximale avant elle — ou le budget de nœuds, qu'il tient
    /// comme elle, sur le total de tous les fils.
    ///
    /// Aucun décalage de profondeur entre les fils. C'est une variante connue
    /// de Lazy SMP ; elle se mesurera à part si la version la plus simple ne
    /// rend pas ce qu'on attend — pas recopiée d'avance.
    fn search_as_helper(
        &mut self,
        board: &Board,
        history: &[u64],
        max_depth: u32,
        node_limit: Option<u64>,
    ) {
        self.nodes = 0;
        self.published = 0;
        self.node_limit = node_limit;
        self.aborted = false;
        self.root_best = None;
        self.path = history.to_vec();
        self.killers.fill([0; 2]);
        // Pas de reprise d'une ardoise perdue, contrairement à `go` : un
        // auxiliaire qui panique emporte toute la recherche avec lui.
        let mut scratch = std::mem::take(&mut self.scratch);
        self.iterate(board, max_depth, &mut scratch, &mut |_| {});
        self.scratch = scratch;
        self.publish_nodes();
    }

    /// Verse dans `published_nodes` ce que ce fil n'a pas encore publié.
    fn publish_nodes(&mut self) {
        self.published_nodes
            .fetch_add(self.nodes - self.published, Ordering::Relaxed);
        self.published = self.nodes;
    }

    /// Recherche la racine à une profondeur donnée, en pariant sur la stabilité
    /// du score.
    ///
    /// D'une itération à l'autre, le score bouge peu. On cherche donc dans une
    /// fenêtre étroite centrée sur le score précédent : plus la fenêtre est
    /// serrée, plus l'élagage alpha-bêta coupe tôt. Quand le pari échoue —
    /// score hors fenêtre — on élargit et l'on recommence, ce qui coûte une
    /// recherche mais reste rentable en moyenne.
    ///
    /// Un échec par le haut dit que le coup est meilleur que prévu, pas de
    /// combien : le confirmer à pleine profondeur coûte cher et ne change
    /// presque jamais le coup. Chaque échec par le haut de suite se recherche
    /// donc un pli moins profond ([`aspiration_depth`], T-0142) ; un échec par
    /// le bas, où le coup est en cause, rend toute la profondeur.
    ///
    /// Pas de pari aux premières profondeurs, ni autour d'un score de mat :
    /// dans les deux cas le score précédent ne prédit rien.
    fn search_root(
        &mut self,
        board: &Board,
        depth: i32,
        iteration: u32,
        previous: i32,
        scratch: &mut [Slate],
    ) -> i32 {
        if iteration <= ASPIRATION_MIN_DEPTH || previous.abs() > MATE_THRESHOLD {
            return self.negamax(board, depth, 0, -INFINITY, INFINITY, scratch);
        }

        let mut delta = self.scaled_margin(ASPIRATION_DELTA);
        let mut alpha = previous.saturating_sub(delta).max(-INFINITY);
        let mut beta = previous.saturating_add(delta).min(INFINITY);
        let mut failed_high = 0;

        loop {
            let depth = aspiration_depth(depth, failed_high);
            #[cfg(test)]
            self.aspiration_depths.push(depth);
            let score = self.negamax(board, depth, 0, alpha, beta, scratch);
            if self.aborted {
                return score;
            }
            failed_high = consecutive_fail_highs(failed_high, score, beta);

            if score <= alpha {
                // Échec par le bas : la position est pire que prévu. On abaisse
                // le plancher et l'on ramène le plafond vers le centre, sans
                // quoi la fenêtre grandirait des deux côtés pour rien.
                beta = alpha.midpoint(beta);
                alpha = score.saturating_sub(delta).max(-INFINITY);
            } else if score >= beta {
                beta = score.saturating_add(delta).min(INFINITY);
            } else {
                return score;
            }

            // Élargissement géométrique : garantit qu'on finit par retomber sur
            // une fenêtre pleine, donc que la boucle se termine.
            // Une unité au moins : une fenêtre qui ne s'élargit plus tourne en
            // rond.
            delta = delta.saturating_add((delta * ASPIRATION_GROWTH / 100).max(1));
            if delta > MATE_THRESHOLD {
                return self.negamax(board, depth, 0, -INFINITY, INFINITY, scratch);
            }
        }
    }

    fn elapsed_ms(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Pose les deux échéances du coup à partir des pendules — voir
    /// [`deadlines_ms`], qui en porte l'arithmétique et ses raisons.
    fn set_deadlines(&mut self, limits: &Limits, side: Color) {
        self.modulated = increment_clock(limits, side);
        let Some(deadlines) = deadlines_ms(limits, side) else {
            self.hard_deadline = None;
            self.soft_deadlines = None;
            return;
        };

        let now = Instant::now();
        self.hard_deadline = Some(now + Duration::from_millis(deadlines.hard));
        self.soft_deadlines = Some(deadlines.soft.map(|ms| now + Duration::from_millis(ms)));
    }

    /// Vrai si, à l'instant `now`, l'échéance douce que désignent les signaux
    /// de la dernière itération est passée : on n'en entame pas d'autre.
    fn soft_passed(&self, now: Instant) -> bool {
        let Signals {
            stable,
            steady,
            effort,
            drop,
        } = self.signals;
        self.soft_deadlines.is_some_and(|at| {
            let factor = soft_factor(&SOFT_SHAPE, stable, steady, effort, drop);
            now >= self.modulated_soft(at[stability_class(stable)], factor)
        })
    }

    /// L'échéance douce `at`, sa durée depuis le début de la recherche
    /// multipliée par `factor` dix-millièmes, jamais au-delà de la dure. Hors
    /// d'une pendule à incrément, ou au facteur un, c'est `at`.
    fn modulated_soft(&self, at: Instant, factor: u32) -> Instant {
        if !self.modulated || factor == FACTOR_ONE {
            return at;
        }
        let soft = self.started + at.saturating_duration_since(self.started) * factor / FACTOR_ONE;
        self.hard_deadline.map_or(soft, |hard| soft.min(hard))
    }

    /// Vrai si la recherche doit cesser.
    ///
    /// L'horloge ne se consulte que par intervalles — `Instant::now()` coûte
    /// plus cher qu'un nœud. Le **budget de nœuds**, lui, se vérifie à chaque
    /// nœud : c'est une comparaison d'entiers, pas un appel système, et
    /// dépasser de deux mille nœuds fausserait un match à nœuds fixes, qui est
    /// précisément le protocole choisi pour mesurer sans bruit d'horloge.
    fn should_abort(&mut self) -> bool {
        if self.aborted {
            return true;
        }
        if self.node_limit.is_some_and(|limit| self.nodes() >= limit) {
            self.aborted = true;
            return true;
        }
        if self.nodes.is_multiple_of(CHECK_INTERVAL) {
            self.publish_nodes();
            // En ponder, la pendule ne court pas pour nous : seule l'interface
            // arrête la recherche. Après `ponderhit`, l'échéance posée au
            // `go ponder` s'applique — le temps passé à pondérer compte comme
            // déjà dépensé sur ce coup, et un ponder plus long que le budget
            // fait jouer aussitôt, en gardant la pendule pour la suite.
            self.aborted = self.stop.load(Ordering::Relaxed)
                || (!self.is_pondering()
                    && self.hard_deadline.is_some_and(|at| Instant::now() >= at));
        }
        self.aborted
    }

    /// La réduction à appliquer à un coup tardif, en plis entiers.
    fn reduction(&self, depth: i32, index: usize) -> i32 {
        (self.fine_reduction(depth, index) / PLY_FRACTION).max(1)
    }

    /// La même, en 1/1024 de pli.
    fn fine_reduction(&self, depth: i32, index: usize) -> i32 {
        let depth = (depth.max(0) as usize).min(LMR_TABLE_SIDE - 1);
        let index = index.min(LMR_TABLE_SIDE - 1);
        self.lmr
            .get(depth * LMR_TABLE_SIDE + index)
            .copied()
            .unwrap_or(PLY_FRACTION)
    }

    fn is_repetition(&self, board: &Board) -> bool {
        // La fenêtre commence au dernier coup nul, position d'après comprise :
        // les positions qui le suivent forment une ligne cohérente entre
        // elles, pas avec celles d'avant. Voir `null_marks`.
        let from = self.null_marks.last().copied().unwrap_or(0);
        self.path
            .get(from..)
            .is_some_and(|window| repetitions(window, board.hash(), board.halfmove_clock()) > 0)
    }

    /// Vrai si la position est nulle PAR RÈGLE, vue depuis la recherche.
    ///
    /// Une seule répétition suffit — c'est le critère de recherche, voir
    /// [`Position::is_repetition`]. La règle des cinquante coups, elle, cède
    /// devant le mat : le mat termine la partie à l'instant où il est donné,
    /// la règle des cinquante coups demande qu'on la réclame. Un mat donné au
    /// centième demi-coup reste donc un mat, et le rendre nul ferait jouer au
    /// moteur un coup qui perd en croyant tenir.
    fn is_rule_draw(&self, board: &Board) -> bool {
        self.is_repetition(board)
            || (board.halfmove_clock() >= 100 && !is_checkmate(board))
            || eval::is_insufficient_material(board)
    }

    /// Retient un coup tranquille qui vient de provoquer une coupure bêta,
    /// joué depuis `board`, les deux coups qui précèdent le nœud étant
    /// `context`.
    ///
    /// Les captures en sont exclues : elles sont déjà ordonnées par MVV-LVA, et
    /// les mêler à l'historique noierait le signal des coups tranquilles.
    fn remember_quiet(
        &mut self,
        board: &Board,
        mv: Move,
        ply: usize,
        depth: i32,
        context: [Option<usize>; 2],
    ) {
        let bonus = history_bonus(depth);
        let target = piece_to(board, mv);
        let index = butterfly_index(board.side_to_move(), attacked_squares(board), mv);
        let base = self.continuation_base(index, target, context);
        for previous in context.into_iter().flatten() {
            if let Some(value) = self
                .histories
                .continuation
                .get_mut(previous * PIECE_TO + target)
            {
                learn_continuation(value, bonus, base);
            }
        }

        self.remember_killer(mv, ply);
        if let Some(value) = self.histories.butterfly.get_mut(index) {
            learn(value, bonus, BUTTERFLY_CAP);
        }
        let index = pawn_history_start(board) + target;
        if let Some(value) = self.histories.pawn.get_mut(index) {
            learn(value, bonus, PAWN_HISTORY_CAP);
        }
    }

    /// Retient `mv` parmi les deux killers du ply, le plus récent devant.
    fn remember_killer(&mut self, mv: Move, ply: usize) {
        let packed = pack_move(mv);
        if let Some(slot) = self.killers.get_mut(ply)
            && slot[0] != packed
        {
            slot[1] = slot[0];
            slot[0] = packed;
        }
    }

    /// Note un coup pour l'ordonnancement.
    ///
    /// Un bon ordre ne change pas le résultat de la recherche, seulement le
    /// nombre de nœuds visités — mais il le change d'un ordre de grandeur.
    ///
    /// Ne sert plus qu'à la quiescence en échec, par [`Search::ordered_moves`] :
    /// `negamax` ordonne par étages ([`MovePicker`]), et la quiescence met le
    /// coup de la table en tête après ce tri, pas par une note. `attacked` est
    /// [`attacked_squares`] de `board`.
    fn note_move(&self, board: &Board, mv: Move, ply: usize, attacked: BitBoard) -> i32 {
        let score = tactical_score(board, mv);
        if score > 0 {
            return score;
        }

        let packed = pack_move(mv);
        if let Some(slot) = self.killers.get(ply) {
            if slot[0] == packed {
                return SCORE_KILLER_1;
            }
            if slot[1] == packed {
                return SCORE_KILLER_2;
            }
        }
        self.history_score(butterfly_index(board.side_to_move(), attacked, mv))
    }

    /// [`Search::note_move`] pour un coup seul, ses cases attaquées comprises.
    #[cfg(test)]
    fn score_move(&self, board: &Board, mv: Move, ply: usize) -> i32 {
        self.note_move(board, mv, ply, attacked_squares(board))
    }

    /// LE MALUS D'HISTORIQUE (C49) : à une coupure par un coup tranquille,
    /// les tranquilles cherchés avant lui depuis `board` perdent au papillon
    /// et à la continuation ce que le coupeur gagne. Sans lui, l'historique
    /// ne recevait que des bonus : un coup souvent essayé et jamais coupeur
    /// gardait sa note, et aucune n'était négative. La gravité le borne
    /// comme le bonus, dans l'autre sens (n° 23).
    fn punish_quiets(
        &mut self,
        board: &Board,
        tried: &[Move],
        depth: i32,
        context: [Option<usize>; 2],
    ) {
        let malus = history_malus(depth, MALUS_PERCENT);
        let (side, attacked) = (board.side_to_move(), attacked_squares(board));
        let pawns = pawn_history_start(board);
        for &mv in tried {
            let target = piece_to(board, mv);
            let index = butterfly_index(side, attacked, mv);
            let base = self.continuation_base(index, target, context);
            if let Some(value) = self.histories.butterfly.get_mut(index) {
                learn(value, -malus, BUTTERFLY_CAP);
            }
            if let Some(value) = self.histories.pawn.get_mut(pawns + target) {
                learn(value, -malus, PAWN_HISTORY_CAP);
            }
            for previous in context.into_iter().flatten() {
                if let Some(value) = self
                    .histories
                    .continuation
                    .get_mut(previous * PIECE_TO + target)
                {
                    learn_continuation(value, -malus, base);
                }
            }
        }
    }

    /// La note d'historique d'un coup tranquille, à son [`butterfly_index`].
    fn history_score(&self, index: usize) -> i32 {
        self.histories
            .butterfly
            .get(index)
            .copied()
            .map_or(0, i32::from)
    }

    /// La note d'un coup tranquille que lit la LMR : le papillon, plus la
    /// continuation sachant chacun des deux coups qui précèdent. `butterfly`
    /// est l'index [`butterfly_index`] du coup, `target` son index
    /// [`piece_to`]. L'ordre y ajoute l'historique de pions, que la LMR ne lit
    /// pas ([`Search::quiet_keys`]).
    fn quiet_score(&self, butterfly: usize, target: usize, context: [Option<usize>; 2]) -> i32 {
        weigh_quiet(self.quiet_notes(butterfly, target, context), QUIET_WEIGHTS)
    }

    /// Ce que la gravité de la continuation amortit : la somme de ses notes de
    /// contexte, et la moitié de celle du papillon, au lieu de chaque note sur
    /// elle-même (T-0186 ; Stormphrax `06d5691`, Integral `917f00c`).
    fn continuation_base(
        &self,
        butterfly: usize,
        target: usize,
        context: [Option<usize>; 2],
    ) -> i32 {
        weigh_quiet(
            self.quiet_notes(butterfly, target, context),
            [GRAVITY_BUTTERFLY, GRAVITY_CONTEXT, GRAVITY_CONTEXT],
        )
    }

    /// Les trois notes de [`Search::quiet_score`], avant leurs poids.
    fn quiet_notes(
        &self,
        butterfly: usize,
        target: usize,
        context: [Option<usize>; 2],
    ) -> [i32; 3] {
        let [reply, follow] = context.map(|previous| {
            previous
                .and_then(|previous| {
                    self.histories
                        .continuation
                        .get(previous * PIECE_TO + target)
                        .copied()
                })
                .map_or(0, i32::from)
        });
        [self.history_score(butterfly), reply, follow]
    }

    /// Les lignes dont la somme, à la case d'arrivée, vaut
    /// [`Search::quiet_score`] : le papillon de `from`, vers une case tranquille
    /// puis vers une case de `attacked`, et la continuation de la pièce sous
    /// chacun des deux coups qui précèdent. Prises une fois par pièce : l'étage
    /// des tranquilles note une trentaine de coups, et trois recherches par coup
    /// y coûtaient plus que les notes (B-0162).
    fn quiet_rows(
        &self,
        side: Color,
        piece: Piece,
        from: Square,
        attacked: BitBoard,
        context: [Option<usize>; 2],
    ) -> [&[i16; 64]; 4] {
        let first = piece_to_index(side, piece, Square::A1);
        let [theirs, ours] = context.map(|previous| {
            previous
                .and_then(|previous| row(&self.histories.continuation, previous * PIECE_TO + first))
                .unwrap_or(NOTHING)
        });
        let [spared, hit] = [false, true].map(|to| {
            let start = butterfly_row(side, attacked.has(from), to, from);
            row(&self.histories.butterfly, start).unwrap_or(NOTHING)
        });
        [spared, hit, theirs, ours]
    }

    /// Écrit dans `keys` une clé par coup TRANQUILLE du nœud ([`quiet_key`]),
    /// dans l'ordre du générateur, complète le dernier paquet de
    /// [`KEY_LANES`] par des [`NO_KEY`], et rend la longueur écrite. Les coups
    /// de `skip`, déjà rendus par un étage précédent, sont omis ; la note est
    /// celle de [`Search::quiet_score`] sous `context`, plus celle de
    /// l'historique de pions, qui n'entre que dans l'ordre. `attacked` est
    /// [`attacked_squares`] de `board`.
    ///
    /// Rien n'est trié : [`next_key`] cherche chaque coup quand on le demande.
    fn quiet_keys(
        &self,
        board: &Board,
        skip: &[Option<Move>],
        keys: &mut [i32],
        context: [Option<usize>; 2],
        attacked: BitBoard,
    ) -> usize {
        let side = board.side_to_move();
        let material = material_targets(board);
        let pawns = pawn_history_start(board);
        let lesser = lesser_attacks(board);
        let mut count = 0;
        board.generate_moves(|piece_moves| {
            let (piece, from) = (piece_moves.piece, piece_moves.from);
            let mut quiets = piece_moves.to ^ material(&piece_moves);
            for mv in skip.iter().flatten() {
                // La promotion compte : un killer venu d'une autre position
                // peut en porter une, sans être le coup qui part d'ici.
                if mv.from == from && mv.promotion.is_none() {
                    quiets &= !mv.to.bitboard();
                }
            }
            let [spared, hit, theirs, ours] = self.quiet_rows(side, piece, from, attacked, context);
            let first = piece_to_index(side, piece, Square::A1);
            let structure = row(&self.histories.pawn, pawns + first).unwrap_or(NOTHING);
            for to in quiets {
                let index = to as usize;
                let butterfly = if attacked.has(to) { hit } else { spared };
                let notes = [butterfly[index], theirs[index], ours[index]].map(i32::from);
                let note = weigh_quiet(notes, QUIET_WEIGHTS)
                    + PAWN_HISTORY_128 * i32::from(structure[index]) / 128
                    + ESCAPE_WEIGHT * escape(lesser[piece as usize], piece, from, to);
                // Même garde que dans `ordered_moves` : inatteignable, mais
                // déborder en silence perdrait des coups.
                debug_assert!(count < keys.len(), "tampon de coups débordé");
                if let Some(slot) = keys.get_mut(count) {
                    *slot = quiet_key(note, from, to);
                    count += 1;
                }
            }
            false
        });
        let end = count.next_multiple_of(KEY_LANES).min(keys.len());
        keys[count..end].fill(NO_KEY);
        end
    }

    /// Écrit TOUS les coups légaux dans `buffer`, du plus prometteur au moins
    /// prometteur, et rend leur nombre.
    ///
    /// Ne sert plus qu'à la quiescence en échec, où toute parade doit être
    /// examinée. `negamax` passe par [`MovePicker`], la quiescence hors échec
    /// par [`tactical_moves`] seul.
    ///
    /// # Pourquoi un tampon fourni par l'appelant
    ///
    /// Cette fonction rendait un `Vec`, donc **allouait dans le tas à chaque
    /// nœud** — et 90 % des nœuds de ce moteur sont des nœuds de quiescence.
    /// Le précédent était connu sur ce dépôt : la première version de
    /// `nnue_probe` allouait par nœud et faisait paraître sa mesure 2,8 fois
    /// plus chère qu'elle ne l'est.
    ///
    /// Le tampon appartient à l'appelant plutôt qu'à `Search` pour une raison
    /// d'invariant : une fonction qui répond à une question ne mute rien, donc
    /// `&self` et non `&mut self`. Une pile de tampons indexée par ply aurait
    /// exigé `&mut self` sur un chemin de pure lecture.
    fn ordered_moves(&self, board: &Board, ply: usize, buffer: &mut [(Move, i32)]) -> usize {
        let mut count = 0;
        // Une fois par nœud, qu'aucun coup ne change : recalculées à chaque
        // parade, elles y prenaient trois calculs sur dix (T-0215).
        let attacked = attacked_squares(board);
        board.generate_moves(|piece_moves| {
            for mv in piece_moves {
                // Inatteignable : une position d'échecs a au plus 218 coups
                // légaux et le tampon en porte 256. La garde est là parce que
                // déborder en silence perdrait des coups — donc peut-être le
                // meilleur — sans que rien ne le signale.
                debug_assert!(count < buffer.len(), "tampon de coups débordé");
                if count < buffer.len() {
                    buffer[count] = (mv, self.note_move(board, mv, ply, attacked));
                    count += 1;
                }
            }
            false
        });
        buffer[..count].sort_unstable_by_key(|&(_, score)| Reverse(score));
        count
    }

    /// Negamax avec élagage alpha-bêta.
    ///
    /// Le score rendu est du point de vue du camp au trait dans `board`.
    /// `negamax` hors de tout type de nœud : la racine, et les tests qui
    /// cherchent une position comme une racine.
    fn negamax(
        &mut self,
        board: &Board,
        depth: i32,
        ply: usize,
        alpha: i32,
        beta: i32,
        scratch: &mut [Slate],
    ) -> i32 {
        self.search_node(board, depth, ply, alpha, beta, false, scratch)
    }

    /// LE TYPE DE NŒUD (n° 23, comme Stockfish 16, `search.cpp`) : un nœud
    /// de coupure attendu (`cut_node`) est l'enfant d'une recherche réduite
    /// à fenêtre nulle, ou d'un nœud dont le type s'inverse — la re-recherche
    /// à profondeur pleine et le coup nul passent `!cut_node`, la variante
    /// principale `false`, la vérification singulière le type du nœud.
    #[allow(clippy::too_many_arguments)]
    fn search_node(
        &mut self,
        board: &Board,
        depth: i32,
        ply: usize,
        mut alpha: i32,
        beta: i32,
        cut_node: bool,
        scratch: &mut [Slate],
    ) -> i32 {
        let pv_node = i64::from(beta) - i64::from(alpha) > 1;
        // Le `ply` d'un nœud est sa distance à la racine, et tout s'y indexe :
        // killers, évaluations d'*improving*, coup précédent, accumulateurs,
        // distance au mat. Le chemin en est la mesure indépendante — chaque
        // appel récursif y empile la position qu'il cherche, coup nul
        // compris. Un appel qui décale le `ply` ne fait rien planter : il
        // déplace l'arbre, ou rien du tout quand l'élagage masque ce qu'il
        // déplace. Deux bancs figés de suite ont cessé de voir celui du coup
        // nul — A18 à la profondeur 5, C32 à la 6 et à la 7 (issue #142).
        // La confrontation, elle, ne dépend d'aucun arbre.
        #[cfg(test)]
        if ply == 0 {
            self.path_base = Some(self.path.len());
        } else if let Some(base) = self.path_base {
            assert_eq!(
                self.path.len(),
                base + ply,
                "le ply {ply} ne suit pas la profondeur réelle de la récursion"
            );
            // Le coup qui a mené ici, que lit la continuation : `None` si et
            // seulement si le parent a passé son tour — c'est-à-dire si la
            // dernière marque de coup nul désigne cette position du chemin.
            // Même faute, même sort : le coup nul qui écrivait au mauvais ply
            // laissait à son enfant le coup d'un cousin, et le banc figé ne le
            // voyait plus sous le groupe du n° 9 — l'enfant d'un coup nul y
            // tombe en quiescence ou sous la futilité (balayage du 6 oct.
            // 2026).
            let by_null = self.null_marks.last() == Some(&(self.path.len() - 1));
            assert_eq!(
                self.moved.get(ply).copied().flatten().is_none(),
                by_null,
                "le coup qui mène au ply {ply} est mal noté (coup nul : {by_null})"
            );
        }

        self.pv.clear(ply);
        // Le coup exclu, quand ce nœud est une recherche singulière (C41).
        let excluded = self.excluded.get(ply).copied().flatten();

        // Une répétition, la règle des cinquante coups ou un matériel
        // insuffisant font nulle. Jamais à la racine : la position de départ
        // n'est pas un résultat, il faut jouer.
        //
        // Le test se fait AVANT l'aiguillage vers la quiescence, et c'est tout
        // son sens (C22). Placé après, il ne voyait que les nœuds intérieurs :
        // une position nulle atteinte à l'HORIZON était évaluée par la
        // quiescence comme si la partie continuait. Mesuré le 23 sept. 2026
        // en rejouant le régime réel d'un match : 0,68 % des entrées en
        // quiescence, soit 40 % de toutes les positions nulles que la
        // recherche rencontre. L'arbitre le signalait depuis toujours — « PV
        // continues after threefold repetition » — et la variante le montrait :
        // à la profondeur 1, `f8e8 e6f6` pour un coup qui termine la partie.
        //
        // La quiescence elle-même n'a pas à le refaire : ses coups sont des
        // captures et des promotions, qui remettent la pendule des cinquante
        // coups à zéro et interdisent toute répétition en aval. Seul son nœud
        // d'ENTRÉE, atteint par un coup tranquille, pouvait être une nulle.
        //
        // Le matériel insuffisant est déjà rendu à zéro par `evaluate` ; le
        // tester **aussi** ici n'est pas une redondance mais une coupure. Sans
        // elle, on parcourrait tout le sous-arbre d'une position morte pour
        // que chacune de ses feuilles rende le même zéro.
        if ply > 0 && self.is_rule_draw(board) {
            self.nodes += 1;
            return DRAW;
        }

        // ÉLAGAGE PAR DISTANCE AU MAT (C27). Au ply `ply`, le mieux atteignable
        // est de mater au ply suivant, `MATE - ply - 1`, et le pire d'être maté
        // ici même, `-MATE + ply`. Une borne héritée d'un ply moins profond
        // peut promettre davantage : un mat en deux trouvé ailleurs fait de
        // `MATE - 2` l'alpha d'un nœud du ply 3, où `MATE - 4` est le maximum.
        // Tout retour de BORNE — la quiescence rend `alpha` quand rien ne
        // l'améliore — la faisait alors remonter comme un score, et
        // `score_to_tt` la poussait hors de ±MATE : −30 002 stocké au ply 4,
        // trouvé le 25 sept. 2026 par les tests du générateur NNUE. Bornée ici,
        // AVANT l'aiguillage vers la quiescence, la fenêtre ne promet plus que
        // l'atteignable, et tout ce que la table reçoit reste représentable.
        //
        // Sans mat dans la fenêtre, les bornes sont déjà à l'intérieur de
        // l'atteignable — un score réel l'est toujours — et rien ne change.
        // Jamais à la racine : il y faut un coup à jouer.
        let mut beta = beta;
        if ply > 0 {
            (alpha, beta) = mate_distance_window(alpha, beta, ply);
            if alpha >= beta {
                return alpha;
            }
        }

        if !has_depth_left(depth) {
            return self.quiescence(board, alpha, beta, ply, scratch);
        }

        // L'ardoise porte une tranche par ply jusqu'à `MAX_PLY`. L'épuiser
        // signifierait avoir dépassé cette borne ; la garde rend la fonction
        // totale au lieu de reposer sur un raisonnement de profondeur.
        let Some((slate, rest)) = scratch.split_first_mut() else {
            return self.static_eval(board, ply);
        };

        self.nodes += 1;
        if self.should_abort() {
            return 0;
        }

        let key = board.hash();
        let ply_i32 = i32::try_from(ply).unwrap_or(0);
        let hit = self.tt.probe(key, ply_i32);

        // Coupure par la table, jamais à la racine : il y faut un coup à jouer,
        // pas seulement un score. Ni dans une recherche singulière : la table
        // parle du nœud entier, la recherche du nœud privé de son coup.
        if ply > 0
            && excluded.is_none()
            && let Some(hit) = hit
            && i32::from(hit.depth) >= depth
        {
            let usable = match hit.bound {
                Bound::Exact => true,
                Bound::Lower => hit.score >= beta,
                Bound::Upper => hit.score <= alpha,
            };
            if usable {
                return hit.score;
            }
        }

        // Même quand son score est inutilisable, le coup stocké reste le
        // meilleur candidat connu. Le contrôle de légalité couvre le cas d'une
        // collision de clés Zobrist, astronomiquement rare mais pas impossible.
        let tt_move = hit.and_then(|hit| hit.mv).filter(|&mv| board.is_legal(mv));

        // Futilité inverse.
        //
        // Le pendant du coup nul, appliqué au nœud lui-même plutôt qu'à son
        // sous-arbre : si la position est déjà si bonne que même en concédant
        // `RFP_MARGIN` par unité de profondeur restante elle dépasse `beta`,
        // la recherche ne fera que confirmer la coupure.
        //
        // Les gardes, et ce qu'elles écartent :
        // - **en échec**, le score statique ment : il ignore que le roi est
        //   attaqué et qu'un coup est obligatoire ;
        // - **contre une borne de mat**, la marge n'a plus de sens, `beta` n'y
        //   mesurant plus du matériel ;
        // - **jamais à la racine**, où il faut rendre un coup, pas un score ;
        // - **au-delà de `RFP_MAX_DEPTH`**, le score statique ne prédit plus.
        //
        // Mesuré avant d'être écrit : la condition porte sur 9,8 % des nœuds et
        // se déclenche sur 4,4 % d'entre eux — concentrée à la profondeur 1, où
        // couper épargne tout un étage de quiescence.
        // L'évaluation statique du nœud, hors échec, calculée une fois : la
        // futilité inverse, celle des nœuds frontières (C39) et la garde du
        // coup nul (C33) la lisent, et le drapeau `improving` la compare à
        // celle de notre nœud précédent sur le chemin (voir `is_improving`).
        // La correction se lit AVANT que le réseau évalue : ses tables manquent
        // souvent au cache, et leurs lectures se recouvrent alors avec
        // l'évaluation au lieu de la suivre. Même arbre, moins de temps (T-0187).
        let calm = board.checkers().is_empty();
        let correction = calm.then(|| self.correction(board, ply));
        let raw = calm.then(|| self.known_eval(board, ply, hit));
        let mut static_eval = raw
            .zip(correction)
            .map(|(raw, correction)| corrected(raw, correction));
        // Nulle en échec, où rien ne la lit ; la LMR s'en sert plus bas.
        let correction = correction.unwrap_or(0);
        if let Some(slot) = self.evals.get_mut(ply) {
            *slot = static_eval;
        }
        let back = |k: usize| {
            ply.checked_sub(k)
                .and_then(|p| self.evals.get(p).copied().flatten())
        };
        let improving = is_improving(static_eval, back(2), back(4));
        // La valeur de la table à la place de l'évaluation, quand sa borne la
        // dit plus juste (B-0112) : pour cette coupure seulement.
        let mut futility_eval = futility_eval(static_eval, hit, excluded.is_some());
        let relief = if improving { RFP_IMPROVING * depth } else { 0 };
        if let Some(score) = self.reverse_futility_cut(
            board,
            depth,
            ply,
            beta.saturating_sub(relief),
            &mut futility_eval,
        ) {
            return score;
        }

        // Élagage par coup nul.
        //
        // Dans presque toute position, avoir le trait est un avantage. Si l'on
        // passe son tour et que la position reste assez bonne pour couper,
        // alors elle l'est a fortiori en jouant : le sous-arbre est inutile.
        //
        // Les gardes ne sont pas décoratives :
        // - en échec, passer est illégal, et `null_move` rend `None` ;
        // - sans pièce autre que pions et roi, le zugzwang devient fréquent et
        //   l'hypothèse de base s'inverse — passer serait un cadeau, donc la
        //   coupure serait fausse (voir `has_non_pawn_material`) ;
        // - contre une borne de mat, la coupure produirait un mat imaginaire ;
        // - jamais à la racine, où il faut rendre un coup ;
        // - **sous bêta à l'évaluation statique**, l'hypothèse « ma position
        //   est déjà assez bonne » n'a presque aucune chance — voir
        //   `null_move_worth_trying` (C33).
        if ply > 0
            && excluded.is_none()
            && depth >= NULL_MOVE_MIN_DEPTH
            && board.checkers().is_empty()
            && beta.abs() < MATE_THRESHOLD
            && has_non_pawn_material(board)
            && null_move_worth_trying(
                *static_eval.get_or_insert_with(|| self.static_eval(board, ply)),
                beta,
            )
            && let Some(passed) = board.null_move()
        {
            self.null_marks.push(self.path.len());
            self.path.push(passed.hash());
            if let Some(slot) = self.moved.get_mut(ply + 1) {
                *slot = None;
            }
            self.push_null(ply);
            let score = -self.search_node(
                &passed,
                depth
                    - 1
                    - null_move_reduction(depth)
                    - null_move_excess(static_eval, beta, NULL_MOVE_EVAL),
                ply + 1,
                -beta,
                -beta + 1,
                !cut_node,
                rest,
            );
            self.path.pop();
            self.null_marks.pop();

            if self.aborted {
                return 0;
            }
            if score >= beta {
                // Un score de mat obtenu grâce à un coup qu'on n'a pas le droit
                // de jouer est faux : on rend la borne, pas le mat.
                return if score.abs() > MATE_THRESHOLD {
                    beta
                } else {
                    score
                };
            }
        }

        // GÉNÉRATION PAR ÉTAPES (A18). Les coups sortent un par un, et chaque
        // étage n'est généré qu'au moment où l'on en a besoin : un nœud qui
        // coupe sur le coup de la table ou sur une capture ne génère, ne note
        // ni ne trie jamais ses coups tranquilles. Mesuré le 22 sept. 2026 :
        // 85 % des coups générés ici n'étaient jamais cherchés, et 49 % des
        // nœuds ne cherchaient aucun coup tranquille.
        // RÉDUCTION ITÉRATIVE INTERNE (C34) — voir `iir_depth`. Jamais à la
        // racine : l'approfondissement itératif y garde toujours un coup.
        let mut depth = if ply > 0 {
            // Une recherche singulière a son coup de la table : exclu.
            iir_depth(depth, has_search_move(hit, tt_move) || excluded.is_some())
        } else {
            depth
        };

        let node = ProbCutNode {
            depth,
            ply,
            beta,
            cut_node,
            improving,
            static_eval,
            raw,
            hit,
            tt_move,
            excluded,
        };
        if let Some(score) = self.prob_cut(board, &node, &mut slate.moves, rest) {
            return score;
        }

        let killers = self.killers.get(ply).copied().unwrap_or([0; 2]);
        // Les deux coups qui précèdent ce nœud : celui de l'adversaire, et le
        // nôtre avant lui. La continuation note chaque tranquille sachant
        // l'un et l'autre.
        let context = [
            self.moved.get(ply).copied().flatten(),
            ply.checked_sub(1)
                .and_then(|p| self.moved.get(p).copied().flatten()),
        ];
        let mut picker = MovePicker::new(slate, tt_move, killers, context);

        let original_alpha = alpha;
        let mut best = -INFINITY;
        let mut best_move = None;
        let in_check = !board.checkers().is_empty();

        let mut quiets_seen = 0usize;
        let mut moves = 0usize;
        // Le premier coup réellement cherché l'est sous la fenêtre pleine,
        // les suivants sous la fenêtre nulle (C45). Un drapeau et non un
        // compteur : seul « le premier ou non » compte, et un compteur
        // décrémenté par erreur rendait le même arbre — il débordait sans
        // paniquer, et ne se comparait qu'à zéro (balayage du 7 oct.).
        let mut first = true;
        // Les tranquilles réellement cherchés, que punira une coupure (C49).
        let mut tried = [NO_MOVE; MALUS_QUIETS];
        let mut tried_count = 0usize;
        // Ni la profondeur ni le drapeau ne changent d'un coup à l'autre.
        let mut prune_threshold = lmp_threshold(depth, improving);
        let tt_capture = tt_move.is_some_and(|mv| captured_piece(board, mv).is_some());

        while let Some(mv) = picker.next_move(self, board) {
            // Compté AVANT toute coupure : `moves` dit après la boucle s'il
            // existait un coup légal, et une coupure bêta sur le premier coup
            // ne doit pas faire croire à un mat.
            if Some(mv) == excluded {
                continue;
            }
            let index = moves;
            moves += 1;
            let quiet = captured_piece(board, mv).is_none() && mv.promotion.is_none();

            // EXTENSIONS SINGULIÈRES (C41) — voir `singular_beta`. Le nœud se
            // cherche sans le coup de la table, à mi-profondeur, sous une
            // fenêtre nulle : si rien n'y atteint `sbeta`, ce coup est seul à
            // tenir et gagne un pli.
            let mut extension = 0;
            if ply > 0
                && excluded.is_none()
                && depth >= SINGULAR_MIN_DEPTH
                && Some(mv) == tt_move
                && self.singular_extensions_on()
                && let Some(sbeta) = hit.and_then(|hit| {
                    singular_beta(hit, depth, self.network_margin(singular_margin(depth)))
                })
            {
                // Seul le coup de la table se vérifie, `sbeta` venant de SON
                // score, et le sélecteur le rend toujours le premier. Les
                // tests d'arbre ne voient pas une vérification portée par un
                // autre coup : celui des singulières n'exige que « plus de
                // nœuds avec que sans », et la voyait à la profondeur 9 par
                // hasard, plus à la 11 (balayage du 3 déc. 2026, D-0057).
                #[cfg(test)]
                assert_eq!(
                    index, 0,
                    "la vérification singulière ne porte que sur le coup de la table"
                );
                if let Some(slot) = self.excluded.get_mut(ply) {
                    *slot = Some(mv);
                }
                let score = self.search_node(
                    board,
                    (depth - 1) / 2,
                    ply,
                    sbeta - 1,
                    sbeta,
                    cut_node,
                    rest,
                );
                if let Some(slot) = self.excluded.get_mut(ply) {
                    *slot = None;
                }
                // La recherche singulière a écrit sa variante à ce ply.
                self.pv.clear(ply);
                if self.aborted {
                    return 0;
                }
                extension = verified_extension(
                    score,
                    sbeta,
                    self.negative_extensions_on() && expects_cut(cut_node, hit, beta),
                    pv_node,
                    self.double_extensions,
                    [
                        self.network_margin(SINGULAR_DOUBLE_MARGIN),
                        self.network_margin(SINGULAR_TRIPLE_MARGIN),
                    ],
                );
                #[cfg(test)]
                {
                    self.negative_extended |= extension < 0;
                }
            }

            // L'échange statique dans la recherche principale (C38) — voir
            // `see_prunable_main`. `continue` : le coup suivant peut valoir
            // mieux, l'ordre des captures n'est pas celui de l'échange.
            if !quiet
                && ply > 0
                && !in_check
                && depth <= SEE_PRUNE_MAX_DEPTH
                && best > -MATE_THRESHOLD
                && Some(mv) != tt_move
                && see_prunable_main(board, mv, depth)
            {
                continue;
            }

            // Élagage par compte de coups : on abandonne les coups tranquilles
            // restants. `break` et non `continue`, parce que l'ordonnancement
            // place toutes les captures avant les tranquilles que l'historique
            // classe — ce qui reste derrière est tranquille, et moins bien
            // classé encore. Seuls les killers passent devant les captures
            // perdantes, et le compte ne se déclenche pas si tôt : trois
            // tranquilles vus au moins, la table et un killer n'en font que
            // deux.
            if self.late_move_prune(quiet, in_check, ply, best, quiets_seen, prune_threshold) {
                #[cfg(test)]
                assert!(
                    !picker.pending_tactical(),
                    "l'élagage par compte saute une capture perdante"
                );
                break;
            }
            if quiet {
                quiets_seen += 1;
            }

            let mut child = board.clone();
            child.play_unchecked(mv);

            // Futilité aux nœuds frontières (C39) : un coup tranquille dont
            // l'évaluation du nœud, plus une marge, n'atteint pas `alpha` se
            // saute. Compté par l'élagage par compte comme s'il avait été
            // cherché, ce qui laisse celui-ci tel quel. Les gardes, et ce
            // qu'elles écartent :
            // - **en échec**, l'évaluation statique ment, et toute parade est
            //   obligatoire ;
            // - **un coup qui donne échec** peut tout changer, la quiescence en
            //   témoigne ;
            // - **jamais à la racine**, ni avant un premier coup qui ne soit pas
            //   une défaite matée — on ne saute rien quand on se fait mater ;
            // - **quand `alpha` est un mat**, sauter ne raccourcirait plus rien.
            if quiet
                && !in_check
                && ply > 0
                && depth <= FP_MAX_DEPTH
                && best > -MATE_THRESHOLD
                && alpha < MATE_THRESHOLD
                && child.checkers().is_empty()
                && self.frontier_futility_on()
                && frontier_futile(
                    *static_eval.get_or_insert_with(|| self.static_eval(board, ply)),
                    self.network_margin(futility_margin(depth)),
                    alpha,
                )
            {
                continue;
            }

            // Le seau de l'enfant, préchargé avant la dérivation de son
            // accumulateur (T-0089) : `search_node` comme la quiescence le
            // sonderont (B-0108).
            let new_depth = depth - 1 + extension;
            self.tt.prefetch(child.hash());
            if let Some(slot) = self.moved.get_mut(ply + 1) {
                *slot = Some(piece_to(board, mv));
            }
            self.push_move(board, mv, ply);

            // Réduction des coups tardifs.
            //
            // L'ordonnancement place en tête les coups les plus prometteurs :
            // passé les premiers, la probabilité qu'un coup soit le meilleur
            // s'effondre. On les cherche donc moins profondément, quitte à
            // recommencer à profondeur pleine si la réduction s'est trompée.
            //
            // Ce qu'on ne réduit jamais, et pourquoi :
            // - les captures et promotions, qui changent le matériel et dont
            //   l'évaluation superficielle est trompeuse ;
            // - les coups qui donnent échec, forcés par nature ;
            // - les positions où l'on est soi-même en échec, où tout coup est
            //   une parade obligée ;
            // - les premiers coups, qui sont ceux que l'ordonnancement a jugés
            //   bons — les réduire saboterait son travail.
            let reduction = if quiet
                && !in_check
                && child.checkers().is_empty()
                && depth >= LMR_MIN_DEPTH
                && index >= LMR_FIRST_REDUCED
            {
                // LA LMR MODULÉE (n° 23) : un tranquille bien noté se réduit
                // moins, un mal noté davantage — la note bornée par la
                // gravité, qui a désormais une échelle.
                let attacked = picker.attacked(board);
                let note = self.quiet_score(
                    butterfly_index(board.side_to_move(), attacked, mv),
                    piece_to(board, mv),
                    context,
                );
                let note = self.lmr_note(note + LMR_NOTE_OFFSET);
                if LMR_FINE != 0 {
                    let fine = self.fine_reduction(depth, index)
                        + i32::from(cut_node) * LMR_CUT_FINE
                        + i32::from(!improving) * LMR_WORSENING
                        + i32::from(tt_capture) * LMR_TT_CAPTURE
                        - i32::from(pv_node) * LMR_PV
                        - correction.abs().min(1_024) * LMR_CORRECTION / 16;
                    fine_modulated_reduction(fine, note, depth)
                } else {
                    modulated_reduction(
                        self.reduction(depth, index) + i32::from(cut_node) * LMR_CUT_NODE,
                        note,
                        depth,
                    )
                }
            } else {
                0
            };

            let nodes_before = self.nodes;
            let doubled = u32::from(extension > 1);
            self.double_extensions += doubled;
            #[cfg(test)]
            {
                self.most_doubled = self.most_doubled.max(self.double_extensions);
            }
            self.path.push(child.hash());
            // RECHERCHE À FENÊTRE NULLE — PVS (C45). Le premier coup cherché
            // l'est sous la fenêtre pleine ; chacun des suivants n'a qu'à
            // prouver qu'il ne fait pas mieux que `alpha`, sous la fenêtre
            // nulle `(alpha, alpha + 1)`, bien moins chère. S'il y échoue par
            // le haut et tombe sous `bêta`, il a peut-être une valeur exacte
            // à rendre : on le recherche sous la fenêtre pleine.
            //
            // La réduction a menti : ce coup mérite la profondeur pleine — sous
            // la fenêtre du coup, nulle ou pleine.
            //
            // `!self.aborted` n'est pas décoratif : une recherche interrompue
            // rend 0, et zéro dépasse `alpha` dans toute position perdante. La
            // re-recherche partait alors sur un score qui ne veut rien dire,
            // pour un résultat de toute façon jeté. Trouvé par le test du
            // budget de nœuds, qui dépassait d'exactement un nœud.
            //
            // Une seule re-recherche après réduction, pour le premier coup
            // comme pour les suivants. Le premier coup cherché n'est réduit
            // que si tous ceux d'avant ont été élagués : une branche qui lui
            // était propre n'était presque jamais atteinte, et onze mutants y
            // survivaient (balayage du 7 oct.). Partagée, la règle « une
            // réduction se rattrape toujours » est exercée à chaque coup.
            let (low, high) = if first {
                (-beta, -alpha)
            } else {
                (-alpha - 1, -alpha)
            };
            // Le type de l'enfant : la variante principale n'en a pas, une
            // recherche réduite attend une coupure, une recherche pleine à
            // fenêtre nulle inverse le type du nœud.
            let full_cut = !(first && pv_node) && !cut_node;
            let reduced_cut = if reduction > 0 { true } else { full_cut };
            let mut score = -self.search_node(
                &child,
                new_depth - reduction,
                ply + 1,
                low,
                high,
                reduced_cut,
                rest,
            );
            if reduction > 0 && !self.aborted && score > alpha {
                score = -self.search_node(&child, new_depth, ply + 1, low, high, full_cut, rest);
            }
            if !first && !self.aborted && score > alpha && score < beta {
                score = -self.search_node(&child, new_depth, ply + 1, -beta, -alpha, false, rest);
            }
            first = false;
            self.path.pop();
            self.double_extensions -= doubled;
            if ply == 0 {
                add_effort(&mut self.root_effort, mv, self.nodes - nodes_before);
            }

            if self.aborted {
                return 0;
            }

            if score > best {
                best = score;
                best_move = Some(mv);
                if ply == 0 {
                    self.root_best = Some(mv);
                }
                if score > alpha {
                    alpha = score;
                    self.pv.push(ply, mv);
                    if alpha >= beta {
                        // Un coup tranquille qui réfute une variante en réfute
                        // souvent d'autres : on s'en souvient. Une coupure
                        // triviale n'apprend que le killer.
                        if quiet && is_trivial_cut(tried_count, depth) {
                            self.remember_killer(mv, ply);
                        } else if quiet {
                            self.remember_quiet(board, mv, ply, depth, context);
                            self.punish_quiets(board, &tried[..tried_count], depth, context);
                        }
                        break;
                    }
                    // LA PROFONDEUR ABAISSÉE (T-0135, Stockfish 19) : un coup
                    // a relevé `alpha` sans couper, ce que seule la variante
                    // principale permet ; les suivants, qui devraient faire
                    // mieux encore, se cherchent moins profond, et la table
                    // reçoit cette profondeur-là.
                    depth = depth_after_raise(depth, score);
                    prune_threshold = lmp_threshold(depth, improving);
                }
            }
            // Au-delà de `MALUS_QUIETS` tranquilles, les suivants ne sont plus
            // retenus : `get_mut` tient la borne sans comparaison qu'aucun
            // test n'atteindrait.
            if quiet && let Some(slot) = tried.get_mut(tried_count) {
                *slot = mv;
                tried_count += 1;
            }
        }

        // Aucun coup rendu : il n'y en a aucun de légal. L'élagage par compte
        // de coups ne peut pas en être la cause — il ne coupe qu'après avoir vu
        // des coups tranquilles, donc jamais avant le premier coup.
        if moves == 0 {
            // Une recherche singulière sans autre coup légal : rien ne tient à
            // côté du coup exclu, qui est donc singulier.
            if excluded.is_some() {
                return alpha;
            }
            return if in_check {
                // Un mat proche vaut mieux qu'un mat lointain : soustraire le
                // ply fait préférer la ligne la plus courte.
                -MATE + ply_i32
            } else {
                DRAW // pat
            };
        }

        // Le type de borne dit ce que le score garantit : exact si tous les
        // coups ont été examinés sans coupure, minorant après une coupure bêta,
        // majorant si aucun coup n'a amélioré alpha.
        let bound = if best >= beta {
            Bound::Lower
        } else if best > original_alpha {
            Bound::Exact
        } else {
            Bound::Upper
        };
        // Le résultat d'une recherche singulière n'est pas celui du nœud : il
        // y manque son meilleur coup.
        if excluded.is_none() {
            self.tt
                .store_eval(key, best_move, best, depth, bound, ply_i32, raw, pv_node);
        }
        // L'erreur de l'évaluation, apprise quand la recherche en dit le
        // sens : sous l'évaluation sans coupure bêta, au-dessus avec un
        // meilleur coup. Ni en échec, où il n'y a pas d'évaluation, ni
        // quand le meilleur coup capture — l'écart y tient au matériel
        // pris, pas à la position (Stockfish 17.1).
        if let Some(estimate) = static_eval
            && !best_move.is_some_and(|mv| captured_piece(board, mv).is_some())
            && informs_correction(best, estimate, beta, best_move.is_some())
        {
            self.update_correction(board, ply, correction_bonus(best, estimate, depth));
        }

        best
    }

    /// Recherche de quiescence : ne s'arrête que sur une position calme.
    ///
    /// En dehors d'un échec, seules les captures et les promotions sont
    /// explorées. En échec, tous les coups le sont : ignorer les parades ferait
    /// évaluer une position perdue comme tranquille.
    fn quiescence(
        &mut self,
        board: &Board,
        mut alpha: i32,
        beta: i32,
        ply: usize,
        scratch: &mut [Slate],
    ) -> i32 {
        // Le coup qui a mené ici, que lit la continuation de la correction,
        // confronté à la position elle-même : la quiescence n'empile rien sur
        // le chemin, et la garde du ply de `search_node` ne la voit pas. Son
        // `ply + 1` en `ply * 1` — survivant du balayage du 4 nov. 2026 —
        // écrasait le coup du nœud par celui de l'enfant, et laissait à
        // l'enfant le coup d'un cousin, sans qu'aucun arbre ne bouge aux
        // profondeurs du banc.
        #[cfg(test)]
        if let Some(index) = self.moved.get(ply).copied().flatten() {
            assert!(
                piece_to_lands(board, index),
                "le coup noté au ply {ply} ({index}) n'a pas mené à {board}"
            );
        }
        self.pv.clear(ply);
        self.nodes += 1;
        if self.should_abort() {
            return 0;
        }
        if ply + 1 >= MAX_PLY {
            return self.static_eval(board, ply);
        }
        let Some((Slate { moves: buffer, .. }, rest)) = scratch.split_first_mut() else {
            return self.static_eval(board, ply);
        };

        // La fenêtre bornée à la distance au mat, comme à l'entrée de
        // `search_node` (C27) : la quiescence ÉCRIT dans la table, et elle
        // rend `alpha` quand rien ne le monte. Sans cette borne, un `alpha`
        // de mat hérité d'un ply moins profond y serait écrit comme un score,
        // et `score_to_tt` le pousserait hors de ±MATE.
        let (bounded_alpha, beta) = mate_distance_window(alpha, beta, ply);
        alpha = bounded_alpha;
        if alpha >= beta {
            return alpha;
        }

        // LA TABLE DANS LA QUIESCENCE (B-0108, T-0093), dans la forme de
        // Stockfish 19 (`qsearch`, étapes 3, 4 et 10) : la sonde à l'entrée,
        // la coupure hors variante principale, le coup de la table en tête,
        // sa valeur au stand pat, et l'écriture en sortie. À l'écran, sur
        // 5 104 positions de soixante parties, l'arbre −13,0 % à la
        // profondeur 10 et −14,2 % à la 12 (J-2026-12-21-AB). La coupure,
        // hors de la variante principale seulement, comme chez Stockfish :
        // une variante principale coupée ici perdrait sa suite.
        let key = board.hash();
        let ply_i32 = i32::try_from(ply).unwrap_or(0);
        let pv_node = i64::from(beta) - i64::from(alpha) > 1;
        let hit = self.tt.probe(key, ply_i32);
        if !pv_node
            && let Some(hit) = hit
            && match hit.bound {
                Bound::Exact => true,
                Bound::Lower => hit.score >= beta,
                Bound::Upper => hit.score <= alpha,
            }
        {
            return hit.score;
        }

        let in_check = !board.checkers().is_empty();
        let mut stand_pat = -INFINITY;
        let mut raw = None;

        if !in_check {
            // « Stand pat » : ne rien jouer est une option, et la plupart des
            // positions sont déjà au moins aussi bonnes que ce qu'une capture
            // forcée donnerait. La valeur de la table remplace l'évaluation
            // quand sa borne la dit plus juste (`refined_stand_pat`) ; jamais
            // un mat, qu'une évaluation n'annonce pas. L'élagage delta garde
            // l'évaluation : il majore le gain d'une capture depuis la
            // position telle qu'elle est.
            // La correction d'abord, comme dans `search_node` (T-0187).
            let correction = self.correction(board, ply);
            let known = self.known_eval(board, ply, hit);
            raw = Some(known);
            stand_pat = corrected(known, correction);
            let stand = refined_stand_pat(hit, stand_pat);
            if stand >= beta {
                return stand;
            }
            if stand > alpha {
                alpha = stand;
            }
        }

        let count = if in_check {
            self.ordered_moves(board, ply, buffer)
        } else {
            tactical_moves(board, None, buffer)
        };
        if count == 0 {
            if in_check {
                return -MATE + ply_i32;
            }
            if only_king_moves_quietly(board) && !board.generate_moves(|_| true) {
                // Le pat (B-0121). Sans lui, la quiescence rendait l'évaluation
                // d'un camp qui n'a plus de coup : prendre sa dernière pièce,
                // ou l'enfermer à l'horizon, valait un gain écrasant au lieu
                // de la nulle que `negamax` aurait rendue un ply plus tôt.
                // Deux des trois filtres de Stockfish 19 (`qsearch`, étape 9)
                // gardent la génération rare, et la réduisent au roi ; le
                // troisième, le dernier coup a pris une pièce, n'est qu'un coût
                // de plus, qui demanderait ici un état par ply : sans lui, le
                // pat se voit aussi après un coup tranquille ou une prise de
                // pion, et jamais à tort — la génération seule décide.
                //
                // Rien n'est écrit dans la table : la borne supérieure `alpha`
                // que la quiescence écrit plus bas quand aucun coup ne reste
                // serait fausse ici, la nulle pouvant la dépasser, et le pat,
                // rare et filtré, se redécouvre pour presque rien.
                return DRAW;
            }
            self.tt.store_eval(
                key,
                None,
                alpha,
                QS_DEPTH,
                Bound::Upper,
                ply_i32,
                raw,
                false,
            );
            return alpha;
        }

        // Le coup de la table en tête, s'il est parmi les coups que la
        // quiescence cherche : une capture ou une promotion hors échec, toute
        // parade en échec. Le tampon ne porte que des coups légaux, ce qui
        // tient lieu de contrôle de légalité.
        if let Some(mv) = hit.and_then(|hit| hit.mv)
            && let Some(index) = buffer[..count].iter().position(|&(m, _)| m == mv)
        {
            buffer[..=index].rotate_right(1);
        }

        let mut best = if in_check { -INFINITY } else { alpha };
        let mut best_move = None;
        for &(mv, _) in &buffer[..count] {
            if self.delta_prunable(board, mv, in_check, stand_pat, alpha) {
                // Sauter et non rompre : l'ordre MVV-LVA mêle la valeur de la
                // victime, celle de l'agresseur et la promotion, donc une
                // capture élagable peut en précéder une qui ne l'est pas.
                continue;
            }
            if quiescence_see_prunable(board, mv, in_check) {
                continue;
            }

            // Le coup qui mène à l'enfant, que lit la continuation de la
            // correction de son évaluation.
            if let Some(slot) = self.moved.get_mut(ply + 1) {
                *slot = Some(piece_to(board, mv));
            }
            let mut child = board.clone();
            child.play_unchecked(mv);
            // Le seau de l'enfant, préchargé avant la dérivation de son
            // accumulateur : la quiescence le sondera (T-0089).
            self.tt.prefetch(child.hash());
            self.push_move(board, mv, ply);

            let score = -self.quiescence(&child, -beta, -alpha, ply + 1, rest);

            if self.aborted {
                return 0;
            }
            if score > best {
                best = score;
                if score > alpha {
                    alpha = score;
                    best_move = Some(mv);
                    self.pv.push(ply, mv);
                    if alpha >= beta {
                        break;
                    }
                }
            }
        }
        // Une borne, jamais une valeur exacte, comme Stockfish : inférieure si
        // la quiescence a coupé, supérieure sinon — elle part de `alpha` et
        // ses élagages sautent des captures, son score n'est donc jamais sûr
        // des deux côtés.
        let bound = if best >= beta {
            Bound::Lower
        } else {
            Bound::Upper
        };
        self.tt
            .store_eval(key, best_move, best, QS_DEPTH, bound, ply_i32, raw, false);
        best
    }

    /// Le score à rendre si la futilité inverse coupe ici, sinon `None`.
    ///
    /// Isolée en méthode pour que le commutateur de test tienne dans un seul
    /// endroit, et que `negamax` reste lisible.
    fn reverse_futility_cut(
        &self,
        board: &Board,
        depth: i32,
        ply: usize,
        beta: i32,
        static_eval: &mut Option<i32>,
    ) -> Option<i32> {
        #[cfg(test)]
        if !self.reverse_futility {
            return None;
        }

        if ply == 0
            || depth > RFP_MAX_DEPTH
            || !board.checkers().is_empty()
            || beta.abs() >= MATE_THRESHOLD
        {
            return None;
        }

        let static_eval = *static_eval.get_or_insert_with(|| self.static_eval(board, ply));
        (static_eval - RFP_MARGIN * depth >= beta).then_some(static_eval)
    }

    /// Le score à rendre si ProbCut coupe ici, sinon `None` (T-0154, B-0029).
    ///
    /// Le pari : une capture qui, cherchée moins profondément, dépasse bêta
    /// d'une bonne marge le dépasserait aussi à pleine profondeur. Chaque
    /// capture dont l'échange couvre l'écart passe d'abord par la quiescence,
    /// bon marché, puis par une recherche réduite de trois plis — cinq si la
    /// position s'améliore. Si les deux tiennent, le nœud coupe.
    ///
    /// **Mesuré le 25 déc. 2026**, à l'écran de la profondeur 16 : il cherche
    /// dans 3,7 % des nœuds, coupe trois fois sur quatre, et rend l'arbre
    /// × 0,951. À la marge de 241, la recherche entière contredit 0,18 % de ses
    /// coupures ; à celle d'ici, 180, rien ne l'a mesuré. Son épargne croît avec
    /// la profondeur : la forme de septembre, fermée à la 12, n'y rendait rien.
    /// **+4,84 ± 2,55 Elo à `8+0,08`** (J-2026-12-25-BN). Repris de Stockfish 19
    /// (`sf_19`, étape 12).
    fn prob_cut(
        &mut self,
        board: &Board,
        node: &ProbCutNode,
        buffer: &mut [(Move, i32)],
        rest: &mut [Slate],
    ) -> Option<i32> {
        let &ProbCutNode {
            depth, ply, beta, ..
        } = node;
        // En échec, il n'y a pas d'évaluation ; contre une borne de mat, la
        // marge ne mesure plus rien ; à la racine, il faut rendre un coup.
        let eval = node.static_eval?;
        if ply == 0 || depth < PROBCUT_MIN_DEPTH || beta.abs() >= MATE_THRESHOLD {
            return None;
        }

        let improving = node.improving || eval >= beta;
        let raised = beta + self.network_margin(prob_cut_margin(improving));
        // La table a déjà vu ce nœud sous la borne relevée : rien à tenter.
        if node.hit.is_some_and(|hit| hit.score < raised) {
            return None;
        }

        // L'échange compte en pièces, l'évaluation à l'échelle du réseau.
        let gain = (raised - eval) * 100 / self.scaled_margin(100);
        let reduced = depth - prob_cut_reduction(improving);
        // Le coup de la table d'abord, sans regarder son échange : la table
        // l'a jugé, et sa note vaut mieux.
        let first = node
            .tt_move
            .filter(|&mv| captured_piece(board, mv).is_some() || mv.promotion.is_some());
        let count = tactical_moves(board, node.tt_move, buffer);

        for i in 0..=count {
            let mv = if let Some(i) = i.checked_sub(1) {
                buffer
                    .get(i)
                    .map(|&(mv, _)| mv)
                    .filter(|&mv| see::see(board, mv) >= gain)
            } else {
                first
            };
            let Some(mv) = mv.filter(|_| mv != node.excluded) else {
                continue;
            };

            let mut child = board.clone();
            child.play_unchecked(mv);
            if let Some(slot) = self.moved.get_mut(ply + 1) {
                *slot = Some(piece_to(board, mv));
            }
            self.push_move(board, mv, ply);
            self.path.push(child.hash());
            let mut score = -self.quiescence(&child, -raised, -raised + 1, ply + 1, rest);
            if score >= raised && reduced > 0 && !self.aborted {
                score = -self.search_node(
                    &child,
                    reduced,
                    ply + 1,
                    -raised,
                    -raised + 1,
                    !node.cut_node,
                    rest,
                );
            }
            self.path.pop();
            // Interrompue, l'itération entière sera jetée.
            if self.aborted {
                return Some(0);
            }

            if score >= raised {
                // Une recherche singulière parle du nœud privé d'un coup : son
                // résultat ne vaut pas pour la position.
                if node.excluded.is_none() {
                    self.tt.store_eval(
                        board.hash(),
                        Some(mv),
                        score,
                        reduced.max(0) + 1,
                        Bound::Lower,
                        i32::try_from(ply).unwrap_or(0),
                        node.raw,
                        false,
                    );
                }
                // Un mat trouvé à profondeur réduite n'est pas rendu, comme
                // celui d'un coup nul. Sinon, la marge se retire du score :
                // elle était la prudence du pari, pas un gain vu.
                if score.abs() < MATE_THRESHOLD {
                    return Some(score - (raised - beta));
                }
            }
        }
        None
    }

    /// Vrai si les coups tranquilles restants doivent être abandonnés.
    ///
    /// # Ce que ça fait, et en quoi c'est différent de LMR
    ///
    /// La réduction des coups tardifs cherche moins profondément **et se
    /// rattrape** : si la recherche réduite dépasse `alpha`, on recommence à
    /// profondeur pleine. L'élagage par compte de coups, lui, **ne regarde
    /// pas**. Un bon coup mal classé est perdu sans trace.
    ///
    /// # Ce que ça coûte, mesuré avant d'être écrit
    ///
    /// C'est le **premier élagage du projet sans argument de borne**. L'élagage
    /// delta *majore* le gain d'une capture, donc il ne coupe que ce qui ne
    /// pouvait pas atteindre `alpha` ; la futilité inverse compare à une borne ;
    /// le coup nul a son hypothèse et sa garde. Ici, le seul appui est
    /// « l'ordonnancement a probablement raison ».
    ///
    /// Instrumenté le 15 sept. 2026 sur des positions tirées de vraies parties :
    /// au seuil retenu, LMP élague **58,4 %** des coups tranquilles et détruit
    /// **3,8 %** des montées d'`alpha`. Ce taux ne tombe jamais à zéro, à aucun
    /// réglage. **Confiance sur le signe du gain : inconnue.**
    ///
    /// # Les gardes, et ce que chacune écarte
    ///
    /// - **les captures et promotions ne sont jamais élaguées** — et la garde
    ///   est double : la condition exige un coup tranquille, et l'ordonnancement
    ///   place *toutes* les captures avant *tous* les coups tranquilles, si bien
    ///   qu'interrompre la boucle n'en saute aucune. Un test vérifie cet ordre,
    ///   sans quoi la sûreté reposerait sur une lecture des barèmes ;
    /// - **en échec**, toute parade est obligatoire : compter les coups n'a
    ///   aucun sens quand ils sont tous forcés ;
    /// - **jamais à la racine**, où il faut rendre un coup et pas un score ;
    /// - **au-delà de `LMP_MAX_DEPTH`** — [`lmp_threshold`] n'y rend aucun
    ///   seuil —, un coup tardif a encore la place de se révéler bon ;
    /// - **tant qu'aucun coup n'a rendu mieux qu'une borne de mat** — ce qui
    ///   couvre deux cas d'un coup : on ne coupe pas quand on se fait mater, où
    ///   la seule défense peut être un coup tranquille très mal classé ; et
    ///   `best` valant `-INFINITY` avant le premier coup, on n'élague jamais un
    ///   nœud dont aucun coup n'a encore été cherché.
    ///
    /// # Ce que l'élagage fait au score rendu
    ///
    /// Le nœud n'a pas examiné tous ses coups : `best` est un **minorant** de sa
    /// vraie valeur, et la borne stockée dans la table devient une estimation.
    /// C'est déjà le cas après une coupure par coup nul ou par futilité inverse,
    /// et pour la même raison — **un élagage vers l'avant a troqué la sûreté
    /// contre de la profondeur bien avant d'arriver à la table**. Traiter LMP
    /// autrement mesurerait autre chose que ce que mesurent les moteurs qui
    /// l'emploient.
    fn late_move_prune(
        &self,
        quiet: bool,
        in_check: bool,
        ply: usize,
        best: i32,
        quiets_seen: usize,
        threshold: Option<usize>,
    ) -> bool {
        #[cfg(test)]
        if !self.late_move_pruning {
            return false;
        }

        quiet
            && !in_check
            && ply > 0
            && best > -MATE_THRESHOLD
            && threshold.is_some_and(|t| quiets_seen >= t)
    }

    /// Vrai si cette capture ne peut pas ramener la position jusqu'à `alpha`.
    ///
    /// Mesuré avant d'être écrit, le 14 sept. 2026 : **90 % des nœuds du moteur
    /// sont des nœuds de quiescence**, et ce test atteint **39 % des captures
    /// qu'elle examine** sur des positions tirées de vraies parties (60 % sur le
    /// banc — l'écart est le piège déjà consigné).
    ///
    /// Trois gardes, et aucune n'est décorative :
    /// - **en échec**, toute parade est obligatoire : élaguer ferait évaluer une
    ///   position perdue comme tranquille, ce que la quiescence existe pour
    ///   empêcher ;
    /// - **une promotion** gagne bien plus que la pièce prise — jusqu'à une dame
    ///   — et la valeur de la victime ne le dit pas ;
    /// - **autour d'un score de mat**, l'arithmétique de la marge n'a plus de
    ///   sens : `alpha` n'y mesure plus du matériel.
    ///
    /// La valeur retenue pour la victime est le **maximum** de ses valeurs de
    /// milieu de partie et de finale. L'élagage n'est licite que si l'on est sûr
    /// que la capture ne suffit pas : il faut donc majorer son gain, jamais le
    /// minorer.
    fn delta_prunable(
        &self,
        board: &Board,
        mv: Move,
        in_check: bool,
        stand_pat: i32,
        alpha: i32,
    ) -> bool {
        #[cfg(test)]
        if !self.delta_pruning {
            return false;
        }

        if in_check || mv.promotion.is_some() || alpha.abs() >= MATE_THRESHOLD {
            return false;
        }
        let Some(victim) = captured_piece(board, mv) else {
            return false;
        };
        let gain = self.params.mg_value[victim as usize].max(self.params.eg_value[victim as usize]);
        stand_pat.saturating_add(self.scaled_margin(gain.saturating_add(DELTA_MARGIN))) <= alpha
    }
}

/// L'évaluation du réseau sur des accumulateurs donnés. Une position morte
/// vaut zéro quoi qu'en pense le réseau : la règle de l'évaluation faite
/// main, et pour la même raison — aucun appelant ne doit pouvoir l'oublier.
fn network_eval(network: &Network, accumulators: &Accumulators, board: &Board) -> i32 {
    if eval::is_insufficient_material(board) {
        return DRAW;
    }
    let eval = network.evaluate(accumulators, board);
    material_scaled(eval, material_phase(board), EVAL_MATERIAL_BASE)
}

/// La phase de l'échelle matérielle : cent au départ, zéro sans matériel —
/// Obsidian, `2P + 3C + 3F + 5T + 12D`.
fn material_phase(board: &Board) -> i32 {
    [
        (Piece::Pawn, 2),
        (Piece::Knight, 3),
        (Piece::Bishop, 3),
        (Piece::Rook, 5),
        (Piece::Queen, 12),
    ]
    .iter()
    .map(|&(piece, weight)| weight * i32::try_from(board.pieces(piece).len()).unwrap_or(0))
    .sum()
}

/// L'évaluation `eval` à l'échelle du matériel restant.
fn material_scaled(eval: i32, phase: i32, base: i32) -> i32 {
    let scaled = i64::from(eval) * i64::from(base + phase) / i64::from(base + 100);
    i32::try_from(scaled).unwrap_or(eval)
}

/// Le nombre de fils retenu pour une demande : au moins un, au plus
/// [`MAX_THREADS`]. Hors de `set_threads` pour se tester sans créer mille
/// auxiliaires de 4,7 Mio chacun.
fn thread_count(requested: usize) -> usize {
    requested.clamp(1, MAX_THREADS)
}

/// Lève un drapeau en sortant de portée — y compris quand on en sort par une
/// panique. C'est ce qui arrête les auxiliaires de Lazy SMP quoi qu'il arrive
/// à la recherche principale.
struct StopOnDrop<'a>(&'a AtomicBool);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Les étages de la génération par étapes, dans l'ordre où ils rendent leurs
/// coups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    TtMove,
    Tactical,
    Killers,
    Losing,
    Quiet,
    /// Les tranquilles notés, chacun cherché quand on le demande.
    Keys,
}

/// Rend les coups d'un nœud de `negamax` un à un, en ne générant chaque étage
/// qu'au moment où on en a besoin : le coup de la table, puis les tactiques
/// par MVV-LVA, puis les killers, puis les captures PERDANTES, puis les
/// tranquilles par historique.
///
/// **Une capture que l'échange statique dit perdante passe derrière les
/// killers** (T-0111, la C19 rejugée) : 54 % des captures classées, et un
/// coup qui vient de réfuter la position voisine vaut mieux qu'elles. Mesuré
/// au rejeu de 6 951 positions, profondeur 12 : la part des coupures au
/// premier coup passe de 79 à 85 % ; +7,36 ± 2,62 Elo à `8+0,08`
/// (J-2026-12-23-O). L'échange se calcule quand la capture sort, jamais
/// avant : un nœud coupé par la première n'en paie qu'un. Les perdantes
/// attendent au bout du tampon, sans allocation.
///
/// **Elles restent DEVANT les tranquilles**, et c'est un invariant : l'élagage
/// par compte quitte la boucle sur un tranquille, donc tout ce qui suit doit
/// l'être aussi. Il ne peut pas la quitter sur un killer — voir
/// [`MovePicker::pending_tactical`].
///
/// Les tranquilles sont notés quand leur étage arrive, donc avec un
/// historique mis à jour par la recherche des coups précédents, et non tel
/// qu'il était à l'entrée du nœud. Leur étage ne se trie pas : le suivant est
/// la plus grande clé sous la dernière rendue ([`next_key`]).
///
/// Le sélecteur ne tient aucun emprunt sur `Search` : il le reçoit à chaque
/// appel, en lecture, ce qui laisse `negamax` libre de se rappeler entre
/// deux coups.
struct MovePicker<'b> {
    slate: &'b mut Slate,
    tt_move: Option<Move>,
    killers: [Option<Move>; 2],
    stage: Stage,
    next: usize,
    len: usize,
    /// Les clés de l'étage tranquille, paquet entamé compris.
    quiets: usize,
    /// La dernière clé rendue : les suivantes sont dessous.
    last: i32,
    /// Les captures perdantes mises de côté : la k-ième, dans l'ordre
    /// MVV-LVA, est à la k-ième place avant la fin du tampon.
    losing: usize,
    /// Les deux coups qui précèdent le nœud, pour noter les tranquilles.
    context: [Option<usize>; 2],
    /// Voir [`MovePicker::attacked`].
    attacked: Option<BitBoard>,
}

impl<'b> MovePicker<'b> {
    /// `tt_move` doit être légal : `negamax` le vérifie déjà, à cause des
    /// collisions de clés.
    fn new(
        slate: &'b mut Slate,
        tt_move: Option<Move>,
        killers: [u16; 2],
        context: [Option<usize>; 2],
    ) -> Self {
        Self {
            slate,
            tt_move,
            killers: killers.map(unpack_move),
            stage: Stage::TtMove,
            next: 0,
            len: 0,
            quiets: 0,
            last: i32::MAX,
            losing: 0,
            context,
            attacked: None,
        }
    }

    /// Les [`attacked_squares`] du nœud, qu'aucun coup ne change : calculées
    /// une fois, quand l'étage tranquille ou la LMR les demande.
    fn attacked(&mut self, board: &Board) -> BitBoard {
        *self.attacked.get_or_insert_with(|| attacked_squares(board))
    }

    /// Vrai si une capture perdante attend encore son tour : quitter la boucle
    /// des coups la sauterait. `negamax` le vérifie en test quand l'élagage par
    /// compte la quitte.
    #[cfg(test)]
    fn pending_tactical(&self) -> bool {
        self.losing > 0
    }

    /// Le coup suivant, ou `None` quand tous les coups légaux ont été rendus
    /// — chacun exactement une fois.
    fn next_move(&mut self, search: &Search, board: &Board) -> Option<Move> {
        loop {
            if self.next < self.len {
                let (mv, score) = self.slate.moves[self.next];
                self.next += 1;
                // Les tactiques sortent, l'étage suivant déjà posé.
                if self.stage == Stage::Killers && see_prunable(board, mv, false) {
                    // Jamais de chevauchement : 218 coups légaux au plus, dont
                    // chacun n'est ici qu'une fois, et le tampon en tient 256.
                    self.losing += 1;
                    let end = self.slate.moves.len() - self.losing;
                    self.slate.moves[end] = (mv, score);
                    continue;
                }
                return Some(mv);
            }
            self.next = 0;
            self.len = 0;
            match self.stage {
                Stage::TtMove => {
                    self.stage = Stage::Tactical;
                    if self.tt_move.is_some() {
                        return self.tt_move;
                    }
                }
                Stage::Tactical => {
                    self.len = tactical_moves(board, self.tt_move, &mut self.slate.moves);
                    self.stage = Stage::Killers;
                }
                Stage::Killers => {
                    // Un killer vient d'une AUTRE position au même ply : il
                    // peut y être illégal, ou y changer le matériel — auquel
                    // cas l'étage tactique l'a déjà rendu. `remember_quiet`
                    // ne retient jamais de promotion ; le sélecteur ne s'y
                    // fie pas pour autant, et un test lui en passe. Les deux
                    // emplacements sont distincts par construction, donc
                    // aucun ne double l'autre.
                    for killer in self.killers.into_iter().flatten() {
                        if Some(killer) != self.tt_move
                            && captured_piece(board, killer).is_none()
                            && killer.promotion.is_none()
                            && board.is_legal(killer)
                            && let Some(slot) = self.slate.moves.get_mut(self.len)
                        {
                            *slot = (killer, 0);
                            self.len += 1;
                        }
                    }
                    self.stage = Stage::Losing;
                }
                Stage::Losing => {
                    self.len = self.losing;
                    self.losing = 0;
                    let last = self.slate.moves.len() - 1;
                    for k in 0..self.len {
                        self.slate.moves[k] = self.slate.moves[last - k];
                    }
                    self.stage = Stage::Quiet;
                }
                Stage::Quiet => {
                    // Les killers sont omis qu'ils aient été rendus ou non : un
                    // killer non rendu est illégal, tactique ou déjà rendu
                    // comme coup de la table — dans les trois cas, l'étage
                    // tranquille ne le produirait pas une seconde fois.
                    let skip = [self.tt_move, self.killers[0], self.killers[1]];
                    let attacked = self.attacked(board);
                    let keys = &mut self.slate.keys;
                    self.quiets = search.quiet_keys(board, &skip, keys, self.context, attacked);
                    self.stage = Stage::Keys;
                }
                Stage::Keys => {
                    self.last = next_key(&self.slate.keys[..self.quiets], self.last);
                    return (self.last != NO_KEY).then(|| key_move(self.last));
                }
            }
        }
    }
}

/// Une ligne de notes nulles, celle d'un contexte absent.
const NOTHING: &[i16; 64] = &[0; 64];

/// Les soixante-quatre notes de `table` à partir de `start`.
fn row(table: &[i16], start: usize) -> Option<&[i16; 64]> {
    table.get(start..).and_then(<[i16]>::first_chunk)
}

/// L'index d'un coup dans l'historique de continuation : la pièce colorée
/// qui bouge, puis sa case d'arrivée.
fn piece_to_index(side: Color, piece: Piece, to: Square) -> usize {
    (side as usize * 6 + piece as usize) * 64 + to as usize
}

/// [`piece_to_index`] d'un coup joué depuis `board`.
///
/// Le roque, codé roi-prend-tour par `cozy-chess`, arrive sur la case de sa
/// tour : l'index reste le même d'un roque identique à l'autre, et c'est tout
/// ce qu'une table demande. La case de départ d'un coup légal porte toujours
/// une pièce ; le pion n'est qu'un repli de totalité.
fn piece_to(board: &Board, mv: Move) -> usize {
    piece_to_index(
        board.side_to_move(),
        piece_at(board, mv.from).unwrap_or(Piece::Pawn),
        mv.to,
    )
}

/// `index` — un [`piece_to_index`] — peut-il être le coup qui vient de mener
/// à `board` ? Le camp qui l'a joué n'a plus le trait, et sa pièce est sur la
/// case d'arrivée. Deux exceptions, que seule la lecture de la case
/// manquerait : un pion promu y a changé de nature, et le roque, codé
/// roi-prend-tour, y a laissé la case de sa tour — un coup de roi ne se juge
/// donc qu'à son camp.
#[cfg(test)]
fn piece_to_lands(board: &Board, index: usize) -> bool {
    let side = Color::ALL[index / (6 * 64)];
    let piece = Piece::ALL[index / 64 % 6];
    let to = Square::index(index % 64);
    if side == board.side_to_move() {
        return false;
    }
    match piece {
        Piece::King => true,
        Piece::Pawn => board.color_on(to) == Some(side),
        _ => board.color_on(to) == Some(side) && board.piece_on(to) == Some(piece),
    }
}

/// La pièce réellement capturée par un coup, s'il y en a une.
///
/// Trois cas qu'une simple lecture de la case d'arrivée manquerait :
/// - le **roque** est encodé roi-prend-tour par `cozy-chess`, donc la case
///   d'arrivée porte notre propre tour et ce n'est pas une capture ;
/// - la **prise en passant** laisse la case d'arrivée vide alors qu'un pion
///   disparaît ;
/// - un coup tranquille n'a pas de victime.
#[must_use]
pub fn captured_piece(board: &Board, mv: Move) -> Option<Piece> {
    if board.colors(board.side_to_move()).has(mv.to) {
        return None; // roque
    }
    if let Some(piece) = piece_at(board, mv.to) {
        return Some(piece);
    }
    let is_pawn = piece_at(board, mv.from) == Some(Piece::Pawn);
    if is_pawn && mv.from.file() != mv.to.file() {
        return Some(Piece::Pawn); // prise en passant
    }
    None
}

/// La note d'ordonnancement d'un coup qui change le matériel — MVV-LVA pour
/// une capture, la pièce promue pour une promotion, les deux s'il fait les
/// deux —, et zéro pour tout autre coup.
fn tactical_score(board: &Board, mv: Move) -> i32 {
    let attacker = piece_at(board, mv.from).unwrap_or(Piece::Pawn);
    tactical_note(attacker, captured_piece(board, mv), mv.promotion)
}

/// Les destinations TACTIQUES des coups d'une pièce — captures, prises en
/// passant, promotions — parmi celles que le générateur lui donne. Les autres
/// sont tranquilles.
///
/// Le partage est exact : un coup est tactique si et seulement s'il change
/// le matériel, c'est-à-dire exactement le contraire de `quiet` dans
/// `negamax` — un test le vérifie coup par coup. `cozy-chess` le rend bon
/// marché : `PieceMoves.to` est un `BitBoard` public, donc séparer les
/// destinations coûte un `AND` par pièce.
///
/// **La case de prise en passant n'est une cible que pour un pion.** Le
/// filtre de la quiescence l'ajoutait aux cibles de TOUTES les pièces :
/// un cavalier ou un fou qui s'y posait — une case vide, rien de pris —
/// passait pour une capture, et la quiescence cherchait ce coup
/// tranquille. `cozy-chess` pose la case après CHAQUE double pas de pion,
/// qu'un pion adverse puisse prendre ou non. Corrigé avec la génération
/// par étapes, le 24 sept. 2026, où l'écart aurait en plus rendu un
/// killer deux fois.
fn material_targets(board: &Board) -> impl Fn(&PieceMoves) -> BitBoard {
    let side = board.side_to_move();
    let enemies = board.colors(!side);
    let mut pawn_targets = enemies;
    if let Some(square) = en_passant_square(board) {
        pawn_targets |= square.bitboard();
    }
    let promotion_rank = Rank::Seventh.relative_to(side);
    move |piece_moves| match piece_moves.piece {
        // Un pion sur la 7e rangée promeut quel que soit son coup : toutes
        // ses destinations sont tactiques.
        Piece::Pawn if piece_moves.from.rank() == promotion_rank => piece_moves.to,
        Piece::Pawn => piece_moves.to & pawn_targets,
        // Le roque, codé roi-prend-tour, arrive sur NOTRE tour : il tombe du
        // côté tranquille.
        _ => piece_moves.to & enemies,
    }
}

/// Écrit dans `buffer` les coups tactiques du nœud, notés par
/// [`tactical_note`] et triés, et rend leur nombre. `skip`, le coup de la
/// table, déjà rendu, est omis.
fn tactical_moves(board: &Board, skip: Option<Move>, buffer: &mut [(Move, i32)]) -> usize {
    let material = material_targets(board);
    let mut count = 0;
    board.generate_moves(|mut piece_moves| {
        let (piece, from) = (piece_moves.piece, piece_moves.from);
        piece_moves.to = material(&piece_moves);
        for mv in piece_moves {
            if Some(mv) == skip {
                continue;
            }
            // Une case vide, et un coup qui change le matériel : un pion qui
            // change de colonne prend en passant, les autres promeuvent.
            let victim =
                piece_at(board, mv.to).or((mv.to.file() != from.file()).then_some(Piece::Pawn));
            // Même garde que dans `ordered_moves` : inatteignable, mais
            // déborder en silence perdrait des coups.
            debug_assert!(count < buffer.len(), "tampon de coups débordé");
            if let Some(slot) = buffer.get_mut(count) {
                *slot = (mv, tactical_note(piece, victim, mv.promotion));
                count += 1;
            }
        }
        false
    });
    buffer[..count].sort_unstable_by_key(|&(_, score)| Reverse(score));
    count
}

/// [`tactical_score`], les pièces connues : celle qui joue, celle qu'elle
/// prend, celle qu'elle devient. Le générateur dit déjà la première, et
/// l'étage tactique n'a plus qu'à chercher la deuxième (B-0162).
fn tactical_note(attacker: Piece, victim: Option<Piece>, promotion: Option<Piece>) -> i32 {
    let mut score = 0;
    if let Some(victim) = victim {
        score +=
            SCORE_CAPTURE + 1_000 * ORDER_VALUE[victim as usize] - ORDER_VALUE[attacker as usize];
    }
    if let Some(promotion) = promotion {
        score += SCORE_PROMOTION + 1_000 * ORDER_VALUE[promotion as usize];
    }
    score
}

fn see_prunable(board: &Board, mv: Move, in_check: bool) -> bool {
    if in_check {
        return false;
    }
    let Some(victim) = captured_piece(board, mv) else {
        return false;
    };
    mv.promotion.is_none() && may_lose_material(board, mv, victim) && see::see(board, mv) < 0
}

/// Vrai si la capture `mv`, cherchée à la profondeur restante `depth` dans la
/// recherche principale, perd à l'échange statique plus de
/// [`SEE_PRUNE_MARGIN`] centièmes par pli : elle se saute (C38). Les gardes de
/// nœud — hors racine, hors échec, après un premier coup, jamais le coup de
/// la table, à la profondeur ≤ [`SEE_PRUNE_MAX_DEPTH`] — sont dans `negamax`.
///
/// **Pourquoi** : la quiescence saute déjà toute capture perdante
/// (`see_prunable`) ; la recherche principale les cherchait toutes, à pleine
/// profondeur, une fois passé le premier coup. Mesuré le 5 oct. 2026, rejeu de
/// 5 276 positions de parties du moteur qui joue : **53 % des captures
/// éligibles** perdent plus que la marge, et **0,5 %** d'entre elles,
/// cherchées, montent `alpha` ; l'arbre −11,8 % à la profondeur 10, −10,0 % à
/// la 12. La marge croît avec la profondeur : plus il reste à chercher, plus
/// une perte apparente a de place pour se racheter. **En unités de l'échange,
/// pas de l'évaluation** — `see` compte en valeurs de pièces fixes, que le
/// réseau ne change pas (`AGENTS.md`, « une marge … se mesure à l'échelle de
/// l'évaluation qui joue », ne s'applique pas ici).
fn see_prunable_main(board: &Board, mv: Move, depth: i32) -> bool {
    let Some(victim) = captured_piece(board, mv) else {
        return false;
    };
    mv.promotion.is_none()
        && may_lose_material(board, mv, victim)
        && loses_beyond_see_margin(see::see(board, mv), depth)
}

/// Vrai si une capture qui rend `see` à l'échange perd strictement plus que
/// la marge de la profondeur restante `depth`. Une perte exactement à la
/// marge se cherche. Extraite pour que sa borne se teste quelle que soit la
/// marge, qui change à chaque campagne SPSA : à 94, aucune perte d'un échange
/// ordinaire n'en était un multiple ; à 90, une tour qui prend un cavalier
/// défendu par un pion perd 180, la marge de la profondeur 2 (exécuté sur
/// `4k3/3p4/4n3/8/8/8/8/4RK2 w - - 0 1`, J-2026-12-12-W).
fn loses_beyond_see_margin(see: i32, depth: i32) -> bool {
    see < -SEE_PRUNE_MARGIN * depth
}

/// Vrai si la quiescence saute cette capture : elle perd plus que
/// [`SEE_QS_MARGIN`] à l'échange. Le tri des captures perdantes de la recherche
/// principale garde son seuil, zéro ([`see_prunable`]) : un réglage, une
/// décision.
fn quiescence_see_prunable(board: &Board, mv: Move, in_check: bool) -> bool {
    if SEE_QS_MARGIN == 0 {
        return see_prunable(board, mv, in_check);
    }
    !in_check
        && mv.promotion.is_none()
        && captured_piece(board, mv).is_some_and(|victim| {
            may_lose_material(board, mv, victim) && see::see(board, mv) < -SEE_QS_MARGIN
        })
}

/// La borne de la recherche singulière d'un nœud de profondeur restante
/// `depth`, dont la table a l'entrée `hit` : `score − margin`, si l'entrée est
/// assez profonde — au moins `depth − 3` —, borne basse ou exacte, et pas un
/// mat ; `None` sinon, et le coup de la table se cherche sans test (C41).
///
/// **Pourquoi** : un coup de la table qui est SEUL à tenir — tous les autres
/// restent sous son score moins la marge, à mi-profondeur — est un coup
/// forcé, et la ligne qu'il ouvre mérite un pli de plus. Mesuré le 6 oct.
/// 2026, rejeu de 6 203 positions de parties du moteur qui joue, profondeur
/// 12 : les conditions tiennent dans 69 % des nœuds de profondeur ≥ 8 ; à la
/// marge de Stockfish, 2 par pli, le coup est singulier dans 53 % des tests
/// et l'arbre grossit de 65 % — rien n'y est plus « seul ». À 10 par pli,
/// 38 % et +18 % ; à 20, 30 % et +10 %. **Un arbre qui grossit n'est pas un
/// gain** : le prix d'une justesse que seul un match chiffre
/// (`tools/README.md`, n° 9, quatrième écran).
fn singular_beta(hit: crate::tt::Hit, depth: i32, margin: i32) -> Option<i32> {
    (i32::from(hit.depth) >= depth - 3
        && hit.bound != Bound::Upper
        && hit.score.abs() < MATE_THRESHOLD)
        .then(|| hit.score - margin)
}

/// La marge des extensions singulières à la profondeur `depth`, en unités du
/// réseau.
fn singular_margin(depth: i32) -> i32 {
    (SINGULAR_MARGIN * 16 + SINGULAR_SIXTEENTHS) * depth / 16
}

/// Le coup de la table est-il seul à tenir ? Oui si la recherche qui
/// l'exclut, sous la fenêtre nulle `(sbeta − 1, sbeta)`, échoue par le bas.
///
/// **La frontière est stricte, et c'est la définition** : sous cette fenêtre,
/// un échec par le bas rend au plus `sbeta − 1`, un échec par le haut au
/// moins `sbeta` — un autre coup atteint alors la borne, et le coup de la
/// table n'est plus seul. Extraite de `negamax` pour qu'un test en lise la
/// borne : le balayage du 6 oct. 2026 laissait passer `<=` et `==`.
fn is_singular(score: i32, sbeta: i32) -> bool {
    score < sbeta
}

/// Les plis que gagne un coup singulier AU-DELÀ du premier, `score` étant ce
/// que rend la recherche qui l'exclut : un de plus sous `sbeta - double`, un
/// second sous `sbeta - triple`.
///
/// À l'écran, elle n'agit que sur 1,8 nœud sur mille et grossit l'arbre de
/// 19 % à la profondeur 16 (J-2026-12-26-K) ; elle rend pourtant
/// +6,56 ± 2,56 Elo à `8+0,08` sur 16 800 parties (J-2026-12-30-B).
fn extra_singular_plies(score: i32, sbeta: i32, double: i32, triple: i32) -> i32 {
    i32::from(score < sbeta - double) + i32::from(score < sbeta - triple)
}

/// Le nœud attend-il une coupure ? Oui si son type l'annonce, ou si la valeur
/// de la table atteint déjà `beta`. L'un des deux suffit : à son entrée,
/// l'extension négative n'écoutait que la table (C47) ; les nœuds de coupure
/// s'y ajoutent depuis T-0131.
fn expects_cut(cut_node: bool, hit: Option<Hit>, beta: i32) -> bool {
    cut_node || hit.is_some_and(|hit| hit.score >= beta)
}

/// Les plis que gagne le coup de la table après sa vérification singulière :
/// un s'il est seul à tenir (C41) ; [`NEGATIVE_EXTENSION`] de MOINS s'il ne
/// l'est pas là où une coupure s'attend — un autre coup atteint `sbeta`, le
/// nœud coupera vraisemblablement sans lui (C47 ; Stockfish 19, B-0115).
///
/// Extraite de `search_node` pour qu'un test en lise le signe : le crible du
/// 24 déc. 2026 laissait vivre trois plis de PLUS au lieu de moins, les tests
/// d'arbre ne demandant à la suite de debug qu'un arbre différent.
fn table_move_extension(singular: bool, expects_cut: bool) -> i32 {
    if singular {
        1
    } else if expects_cut {
        -NEGATIVE_EXTENSION
    } else {
        0
    }
}

/// Les plis du coup de la table, vérification faite : ceux de
/// [`table_move_extension`], plus ceux d'[`extra_singular_plies`] s'il est
/// singulier, hors de la variante principale, et si le chemin porte moins de
/// [`MAX_DOUBLE_EXTENSIONS`] extensions doubles (`doubled`). `score` est ce que
/// rend la recherche qui l'exclut, sous la borne `sbeta`.
///
/// Extraite de `search_node` pour qu'un test en lise chaque condition : le
/// balayage du 31 déc. 2026 laissait vivre l'extension double en variante
/// principale, et un pli singulier perdu (issue 522).
fn verified_extension(
    score: i32,
    sbeta: i32,
    expects_cut: bool,
    pv_node: bool,
    doubled: u32,
    [double, triple]: [i32; 2],
) -> i32 {
    let singular = is_singular(score, sbeta);
    let extension = table_move_extension(singular, expects_cut);
    if singular && !pv_node && doubled < MAX_DOUBLE_EXTENSIONS {
        extension + extra_singular_plies(score, sbeta, double, triple)
    } else {
        extension
    }
}

/// Cette capture peut-elle perdre du matériel ?
///
/// **Une pure économie, jamais une garde de correction.** Se tromper ne peut
/// pas faire sauter une capture à tort : rendre `true` à tort mène à `see`, qui
/// rend alors un score positif et n'élague pas. Rendre `false` à tort ne fait
/// que manquer un élagage. C'est ce qui autorise un filtre approximatif ici,
/// alors qu'il serait inacceptable dans `see`.
///
/// Son rôle est d'éviter l'appel à `see` — une suite d'échanges — quand sa
/// réponse est connue d'avance. Deux cas se décident sans calculer :
///
/// - **La victime vaut au moins l'agresseur.** Les deux camps peuvent s'arrêter
///   à tout moment dans `see` : on peut toujours encaisser la victime, subir la
///   reprise et cesser, donc `see(mv) >= valeur(victime) − valeur(agresseur)`.
///   Le membre de droite étant positif ou nul, l'échange l'est aussi.
/// - **Le roi capture.** Un coup de roi produit par le générateur est légal,
///   donc la case n'est attaquée par personne après coup — une pièce clouée
///   défend quand même contre le roi, la règle du jeu est de notre côté ici.
///   `see` rendrait donc la valeur de la victime ; l'appeler ne servirait qu'à
///   payer la géométrie.
///
/// Un test éprouve l'économie sur une marche déterministe de milliers de
/// positions : `false` n'y est jamais rendu sur une capture perdante.
fn may_lose_material(board: &Board, mv: Move, victim: Piece) -> bool {
    let Some(attacker) = piece_at(board, mv.from) else {
        return false;
    };
    attacker != Piece::King && see::piece_value(victim) < see::piece_value(attacker)
}

/// Côté de la table de réductions, en profondeur comme en rang de coup.
/// Nombre de coups tranquilles examinés avant d'abandonner les suivants.
///
/// Fonction à part, et non une expression enfouie dans la boucle : c'est ce qui
/// la rend **assertable**. Le motif a déjà servi trois fois sur ce projet —
/// `parse_go`, `random_seed`, `time_budget_ms` — et chaque fois pour la même
/// raison : un invariant qu'on ne peut pas appeler est un invariant qu'aucun
/// test ne protège.
///
/// Le terme quadratique dit que plus il reste de profondeur, plus un coup tardif
/// a de chances de se révéler bon, donc plus on en examine avant de renoncer.
fn lmp_limit(depth: i32) -> usize {
    let limit = LMP_BASE as i32 * 16 + LMP_SIXTEENTHS + LMP_SLOPE * depth.max(0).pow(2);
    (limit / 16).max(0) as usize
}

/// Le plus petit seuil de l'élagage par compte. En dessous, il se déclencherait
/// sur un killer, avant l'étage des captures perdantes, et les sauterait
/// (T-0111) : aucun réglage ne doit y descendre (revue de L-0091).
const LMP_FLOOR: usize = 3;

/// Le seuil de l'élagage par compte de coups d'un nœud : aucun au-delà de
/// `LMP_MAX_DEPTH`, où l'on n'élague pas ; [`lmp_limit`] quand la position
/// s'améliore, la moitié sinon — comme chez Stockfish,
/// `(3 + d²) / (2 − improving)` (C36). Une position qui se dégrade depuis
/// notre dernier coup se cherche moins large.
fn lmp_threshold(depth: i32, improving: bool) -> Option<usize> {
    (depth <= LMP_MAX_DEPTH).then(|| {
        let limit = lmp_limit(depth);
        let limit = if improving { limit } else { limit / 2 };
        limit.max(LMP_FLOOR)
    })
}

/// La marge de la futilité aux nœuds frontières à la profondeur `depth`, en
/// unités du réseau — voir [`FP_BASE`].
fn futility_margin(depth: i32) -> i32 {
    FP_BASE + FP_PER_DEPTH * depth
}

/// La profondeur de la racine après `failed_high` échecs de suite de
/// l'aspiration par le haut : un pli de moins à chacun, jamais sous 1
/// (T-0142 ; Stockfish `081af908`, `failedHighCnt`).
fn aspiration_depth(depth: i32, failed_high: i32) -> i32 {
    (depth - failed_high).max(1)
}

/// Le nombre d'échecs de suite par le haut après une recherche de la racine
/// qui a rendu `score` sous le plafond `beta` : un échec par le bas le remet à
/// zéro.
fn consecutive_fail_highs(before: i32, score: i32, beta: i32) -> i32 {
    if score >= beta { before + 1 } else { 0 }
}

/// Vrai si un coup tranquille est futile à la frontière : l'évaluation
/// statique du nœud, plus la marge, n'atteint pas `alpha` (C39). Le pari de
/// la futilité inverse, côté `alpha` : un coup tranquille fait rarement
/// bouger l'évaluation de plus que la marge à si peu de profondeur, et la
/// sonde a compté combien de fois il le fait.
fn frontier_futile(static_eval: i32, margin: i32, alpha: i32) -> bool {
    static_eval + margin <= alpha
}

/// La fenêtre de l'élagage par distance au mat au ply `ply` (C27) : rien de
/// mieux que mater au ply suivant, `MATE - ply - 1`, rien de pire qu'être maté
/// ici même, `-MATE + ply`.
///
/// Extraite de `negamax` pour la même raison que `lmp_limit` : le seul test de
/// partie ne voyait presque rien de ces deux bornes — le crible du 25 sept.
/// 2026 laissait survivre sept mutants sur onze dans ces trois lignes. Une
/// fonction pure se teste par ses valeurs, à plusieurs plis et des deux côtés.
fn mate_distance_window(alpha: i32, beta: i32, ply: usize) -> (i32, i32) {
    let reach = i32::try_from(ply).unwrap_or(0);
    (alpha.max(-MATE + reach), beta.min(MATE - reach - 1))
}

/// Vrai si le nœud a un coup de la table qu'une RECHERCHE a laissé, ce
/// qu'attend la réduction itérative interne (C34) pour ne pas réduire. Le
/// coup d'une entrée de quiescence ne compte pas : avant que la quiescence
/// n'écrive (B-0108), ces nœuds n'avaient aucun coup et se réduisaient ; le
/// compter grossissait l'arbre de 1,3 % à la profondeur 12, à l'écran
/// (J-2026-12-21-AB).
fn has_search_move(hit: Option<Hit>, tt_move: Option<Move>) -> bool {
    tt_move.is_some() && !hit.is_some_and(|hit| i32::from(hit.depth) == QS_DEPTH)
}

/// Le stand pat, dit par la table quand elle le dit mieux que l'évaluation
/// `stand` : une valeur exacte la remplace, une borne inférieure ne peut que
/// la relever, une borne supérieure que l'abaisser — le sens où la borne
/// garantit ce qu'elle avance (Stockfish 19, `qsearch`, étape 4). Jamais un
/// score de mat, qu'une évaluation n'annonce pas.
fn refined_stand_pat(hit: Option<Hit>, stand: i32) -> i32 {
    match hit {
        Some(hit) if hit.score.abs() < MATE_THRESHOLD => match hit.bound {
            Bound::Exact => hit.score,
            Bound::Lower => stand.max(hit.score),
            Bound::Upper => stand.min(hit.score),
        },
        _ => stand,
    }
}

/// L'évaluation que lit la futilité inverse : l'évaluation statique, que la
/// valeur de la table remplace dans le sens de sa borne ([`refined_stand_pat`],
/// la règle de la quiescence). Une entrée trop peu profonde pour couper en sait
/// encore plus qu'une évaluation sans recherche (B-0112).
///
/// **Jamais dans une recherche singulière** : la table y parle du nœud entier,
/// la recherche du nœud privé de son meilleur coup — la même garde que la
/// coupure par la table. Hors échec seulement : `static_eval` y vaut `None`.
fn futility_eval(static_eval: Option<i32>, hit: Option<Hit>, singular: bool) -> Option<i32> {
    static_eval.map(|eval| {
        if singular {
            eval
        } else {
            refined_stand_pat(hit, eval)
        }
    })
}

/// Un nœud qui garde de la profondeur se cherche en entier ; sans elle, il
/// passe en quiescence. Les deux sondent la table (B-0108), et une entrée
/// de la quiescence porte [`QS_DEPTH`], sous toute profondeur d'un nœud qui
/// en garde : c'est ce qui empêche la recherche d'y couper.
fn has_depth_left(depth: i32) -> bool {
    depth > 0
}

const LMR_TABLE_SIDE: usize = 64;

reglage! {
    /// Le terme constant de la réduction des coups tardifs, en centièmes de
    /// pli — voir [`build_lmr_table`] : 82, soit 0,82, le θ de la campagne
    /// SPSA élargie (J-2026-12-28-A) ; 78 depuis la deuxième
    /// (J-2026-12-12-N), 76 depuis la première, 75 avant elle.
    LMR_BASE: i32 = 82
}

reglage! {
    /// Le diviseur du produit des logarithmes de la réduction des coups
    /// tardifs, en centièmes — voir [`build_lmr_table`] : 227, soit 2,27, le
    /// θ de la campagne SPSA élargie (J-2026-12-28-A) ; 225 depuis la
    /// deuxième (J-2026-12-12-N), 232 depuis la première, 225 avant elle.
    LMR_DIVISEUR: i32 = 227
}

/// Précalcule les réductions.
///
/// La croissance est logarithmique dans les deux dimensions : réduire d'autant
/// plus que la profondeur restante est grande — il y aura de quoi rattraper —
/// et que le coup est tardif — il est d'autant moins probable qu'il soit bon.
/// Une croissance linéaire réduirait trop vite en profondeur moyenne.
///
/// Les constantes sont conventionnelles, pas réglées pour ce moteur : elles
/// sont à améliorer par SPRT, comme les valeurs de l'évaluation.
fn build_lmr_table() -> Vec<i32> {
    let base = f64::from(LMR_BASE) / 100.0;
    let divisor = f64::from(LMR_DIVISEUR) / 100.0;
    let mut table = vec![0; LMR_TABLE_SIDE * LMR_TABLE_SIDE];
    for depth in 1..LMR_TABLE_SIDE {
        for index in 1..LMR_TABLE_SIDE {
            let value = base + (depth as f64).ln() * (index as f64).ln() / divisor;
            table[depth * LMR_TABLE_SIDE + index] = (value * f64::from(PLY_FRACTION)) as i32;
        }
    }
    table
}

/// Ce que [`Search::prob_cut`] lit du nœud qui l'appelle.
struct ProbCutNode {
    depth: i32,
    ply: usize,
    beta: i32,
    cut_node: bool,
    improving: bool,
    /// L'évaluation corrigée ; `None` en échec.
    static_eval: Option<i32>,
    /// L'évaluation brute, que la table garde.
    raw: Option<i32>,
    hit: Option<Hit>,
    tt_move: Option<Move>,
    excluded: Option<Move>,
}

/// De combien une capture doit dépasser bêta pour que ProbCut coupe, en unités
/// du réseau : moins quand la position s'améliore, où bêta sera plus
/// probablement dépassé.
fn prob_cut_margin(improving: bool) -> i32 {
    PROBCUT_MARGIN - if improving { PROBCUT_IMPROVING } else { 0 }
}

/// De combien de plis ProbCut raccourcit sa recherche.
fn prob_cut_reduction(improving: bool) -> i32 {
    if improving { 5 } else { 3 }
}

/// Réduction de la recherche qui suit un coup nul, à la profondeur restante
/// `depth` : 3,16 + 0,37 × `depth`, tronqué, le θ de la campagne SPSA élargie
/// (J-2026-12-28-A) — 4 à la profondeur 3, 7 à la profondeur 12, comme le
/// `3 + depth / 3` d'avant (C32), 5 au lieu de 4 à la profondeur 5.
///
/// C'est ce qui rend l'élagage bon marché : on vérifie l'hypothèse « ma
/// position est bonne » à profondeur réduite, et on ne paye le prix fort que
/// si elle échoue. **Pourquoi elle croît avec la profondeur** : la réduction
/// fixe d'origine, 2, posée le 13 sept. 2026 à `1+0,01`, quand le moteur
/// cherchait ~8 plis, laissait au coup nul un sous-arbre de profondeur
/// `depth − 3` — 9 plis pour vérifier une hypothèse à la profondeur 12, où
/// le moteur joue désormais. Mesuré le 5 oct. 2026, rejeu à la profondeur 10
/// de 5 276 positions de parties : les recherches de coup nul y pèsent
/// 20,0 % des nœuds, et cette réduction rend l'arbre 18,5 % plus petit. Ce
/// que l'élagage plus agressif coûte en justesse, seul un match le dit
/// (`tools/README.md`, n° 9).
#[must_use]
pub fn null_move_reduction(depth: i32) -> i32 {
    (NULL_MOVE_BASE + NULL_MOVE_SLOPE * depth) / PLY_FRACTION
}

/// Les plis que la réduction du coup nul gagne quand l'évaluation dépasse
/// bêta : `weight`, en 1/1024 de pli, par 256 unités du réseau, trois au plus ;
/// ce qu'elle perd, deux au plus, si le poids est négatif.
fn null_move_excess(static_eval: Option<i32>, beta: i32, weight: i32) -> i32 {
    let above = static_eval.map_or(0, |eval| eval.saturating_sub(beta).clamp(0, 4_096));
    (above * weight / 256 / PLY_FRACTION).clamp(-2, 3)
}

/// Vrai si le coup nul vaut d'être essayé à un nœud d'évaluation statique
/// `static_eval`, contre `beta` : seulement si la position, telle qu'elle
/// s'évalue, atteint déjà bêta (C33).
///
/// **Pourquoi** : le coup nul parie que passer son tour laisse la position
/// assez bonne pour couper. Sous bêta, le pari ne tient presque jamais.
/// Mesuré le 5 oct. 2026, rejeu de 5 276 positions de parties du moteur qui
/// joue, profondeur 12 : **52 % des essais** partaient sous bêta, et ils
/// coupaient **1,8 % du temps** — contre 54 % au-dessus —, pour 8,4 % des
/// nœuds et 3,5 % des coupures du coup nul. Ces coupures-là sont les plus
/// douteuses : la garde les rend à une recherche entière.
#[must_use]
pub fn null_move_worth_trying(static_eval: i32, beta: i32) -> bool {
    static_eval >= beta
}

/// La profondeur à laquelle chercher un nœud de profondeur restante `depth` :
/// un pli de moins quand la table n'y a pas de coup, à partir de
/// [`IIR_MIN_DEPTH`] — la réduction itérative interne (IIR, C34).
///
/// **Pourquoi** : sans coup de la table, l'ordonnancement n'a pas son meilleur
/// indice, et le premier coup essayé — celui qui porte huit coupures sur dix,
/// mesuré pour A20 — est une supposition. Chercher ce nœud moins loin coûte moins cher ; s'il compte,
/// l'itération suivante le retrouve AVEC un coup de la table, rangé par celle-ci.
/// Mesuré le 5 oct. 2026, rejeu à la profondeur 10 de 5 276 positions de
/// parties : 9,3 % des nœuds de profondeur ≥ 4 n'ont pas de coup de la table,
/// et la réduction rend l'arbre 2,8 % plus petit. Ce qu'elle coûte en justesse,
/// seul un match le dit (`tools/README.md`, n° 9).
#[must_use]
pub fn iir_depth(depth: i32, has_tt_move: bool) -> i32 {
    if !has_tt_move && depth >= IIR_MIN_DEPTH {
        depth - 1
    } else {
        depth
    }
}

/// Le drapeau `improving` : vrai si l'évaluation statique `now` du nœud
/// dépasse celle de notre nœud précédent sur le chemin, deux plis plus haut,
/// même camp au trait — ou quatre plis plus haut si celui-là était en échec,
/// sans évaluation. Vrai faute de point de comparaison, et en échec, comme
/// chez Stockfish (`improving`, `src/search.cpp`).
///
/// **Ce qu'il dit** : une position qui s'améliore depuis notre dernier coup a
/// moins de chances de cacher une menace ; une qui se dégrade, davantage. Les
/// élagages s'en servent pour couper plus franchement dans le premier cas, et
/// avec plus de prudence dans le second. Mesuré le 5 oct. 2026, rejeu de
/// 5 276 positions de parties du moteur qui joue : vrai dans 78 % des nœuds
/// hors échec (`tools/README.md`, n° 9).
fn is_improving(now: Option<i32>, two_back: Option<i32>, four_back: Option<i32>) -> bool {
    match (now, two_back.or(four_back)) {
        (Some(now), Some(before)) => now > before,
        _ => true,
    }
}

/// Vrai si le camp au trait possède autre chose que des pions et son roi.
///
/// C'est la garde du coup nul. Le zugzwang — être perdu *parce qu'on doit
/// jouer* — est rare tant qu'il reste des pièces, parce qu'il existe presque
/// toujours un coup d'attente inoffensif. Dans une finale de pions, chaque
/// coup de pion est irréversible et chaque coup de roi concède du terrain :
/// le zugzwang devient courant, et l'hypothèse du coup nul s'inverse.
#[must_use]
pub fn has_non_pawn_material(board: &Board) -> bool {
    let side = board.side_to_move();
    let pieces = board.colors(side) & !board.pieces(Piece::Pawn) & !board.pieces(Piece::King);
    !pieces.is_empty()
}

/// Vrai si, hors des captures et des promotions, seul le roi du camp au
/// trait peut encore bouger : ni pièce autre que pions et roi, ni pion qui
/// avance d'une case — l'avance de deux cases passe par la première.
///
/// Le filtre du pat de la quiescence (B-0121). Il ne dit rien de la
/// légalité : il dit qu'un pat y est assez probable pour payer une
/// génération de coups, qui n'y trouve plus que ceux du roi. Une avance
/// géométriquement libre mais illégale, d'un pion cloué, suffit à
/// l'écarter : le pat qu'elle cacherait se manque, comme chez
/// Stockfish.
#[must_use]
fn only_king_moves_quietly(board: &Board) -> bool {
    let side = board.side_to_move();
    let pawns = board.colored_pieces(side, Piece::Pawn).0;
    let ahead = match side {
        Color::White => pawns << 8,
        Color::Black => pawns >> 8,
    };
    !has_non_pawn_material(board) && (BitBoard(ahead) & !board.occupied()).is_empty()
}

/// La case d'arrivée d'une prise en passant, si elle est disponible.
fn en_passant_square(board: &Board) -> Option<Square> {
    board
        .en_passant()
        .map(|file| Square::new(file, Rank::Sixth.relative_to(board.side_to_move())))
}

/// Ordre de valeur des pièces pour l'ordonnancement, du pion au roi.
const ORDER_VALUE: [i32; Piece::NUM] = [1, 2, 3, 4, 5, 6];

// Paliers d'ordonnancement. Les écarts sont larges pour qu'aucune catégorie ne
// puisse en dépasser une autre, quelle que soit la valeur accumulée par
// l'heuristique d'historique.
const SCORE_CAPTURE: i32 = 4_000_000;
const SCORE_PROMOTION: i32 = 2_000_000;
const SCORE_KILLER_1: i32 = 1_000_000;
const SCORE_KILLER_2: i32 = 900_000;
/// LA GRAVITÉ (n° 23) : une note d'historique s'approche de sa borne sans
/// jamais la passer — `note += b − note·|b| / plafond`. Sans elle, une note
/// gagnait `d²` par coupure et ne se divisait qu'à 800 000 : son échelle
/// grandissait avec la profondeur cherchée, et aucun seuil fixe ne pouvait
/// la lire (n° 12, « L'échelle de l'historique n'est pas bornée »). Le bonus
/// devient grand devant le plafond : l'historique se souvient du récent.
/// Échelles de Stockfish 16, lues dans son source (`sf_16`, `movepick.h`
/// et `search.cpp`), son bonus borné à 1 à la profondeur 1, où le sien est
/// négatif.
const BUTTERFLY_CAP: i16 = 7_183;
/// Le plafond de la continuation, quatre fois celui du papillon : une
/// entrée ne voit que les coupures de son contexte.
const CONTINUATION_CAP: i16 = 29_952;

reglage! {
    /// Le diviseur de la note dans la LMR modulée : une note au plafond du
    /// papillon et des deux continuations, ~67 000, vaut onze plis. 6 000,
    /// choisi au rejeu, où il change un tiers des réductions à arbre égal
    /// (n° 23) ; 5 960 depuis le θ de la première campagne SPSA
    /// (J-2026-12-03-B), 5 699 depuis celui de la deuxième (J-2026-12-12-N),
    /// 5 887 depuis celui de la campagne élargie (J-2026-12-28-A).
    LMR_HISTORY_DIVISOR: i32 = 5_887
}

// Un diviseur nul ou négatif ne se règle pas : il arrête la compilation.
const _: () = assert!(LMR_HISTORY_DIVISOR > 0, "LMR_HISTORY_DIVISOR > 0");

/// Plis de réduction en plus aux nœuds de coupure attendus (n° 23 ;
/// Stockfish 16 en ajoute deux).
const LMR_CUT_NODE: i32 = 2;

reglage! {
    /// À un, la LMR somme ses termes en 1/1024 de pli et n'arrondit qu'à la fin
    /// ([`fine_modulated_reduction`]) ; à zéro, chaque terme s'arrondit seul
    /// ([`modulated_reduction`]).
    LMR_FINE: i32 = 1
}

reglage! {
    /// [`LMR_CUT_NODE`], en 1/1024 de pli : comme les suivants, lu par la seule
    /// LMR fine (T-0179).
    LMR_CUT_FINE: i32 = 2_039
}

reglage! {
    /// Ce que la réduction gagne quand la position ne s'améliore pas.
    LMR_WORSENING: i32 = -5
}

reglage! {
    /// Ce qu'elle gagne quand le coup de la table est une capture.
    LMR_TT_CAPTURE: i32 = 67
}

reglage! {
    /// Ce qu'elle perd aux nœuds de la variante principale.
    LMR_PV: i32 = 165
}

reglage! {
    /// Ce qu'elle perd par tranche de seize unités de correction de
    /// l'évaluation, dans un sens ou l'autre : une position que l'évaluation
    /// juge mal se cherche mieux.
    LMR_CORRECTION: i32 = 40
}

reglage! {
    /// Ce que toute note gagne avant de moduler la LMR (T-0118) : sans le bonus des
    /// coupures triviales ([`is_trivial_cut`]), les notes baissent et la LMR
    /// réduirait davantage. Ce décalage rend la réduction MOYENNE d'avant, 2,430
    /// plis contre 2,439 au rejeu de 6 951 positions (J-2026-12-22-BP) ; et
    /// 1 950 au lieu de 2 050 la tient sous la continuation amortie sur sa somme
    /// et la profondeur abaissée (J-2027-01-01-D).
    LMR_NOTE_OFFSET: i32 = 1_950
}

/// Les profondeurs où un relèvement d'`alpha` abaisse la suite — voir
/// [`depth_after_raise`].
const RAISE_DEPTHS: std::ops::RangeInclusive<i32> = 4..=11;

reglage! {
    /// De combien de plis il l'abaisse (T-0135).
    RAISE_PLIES: i32 = 2
}

/// La profondeur des coups qui suivent un relèvement d'`alpha` sans coupure
/// (T-0135) : [`RAISE_PLIES`] de moins aux profondeurs [`RAISE_DEPTHS`], la même
/// ailleurs, et sur un score de mat, dont la distance se cherche jusqu'au bout.
fn depth_after_raise(depth: i32, score: i32) -> i32 {
    if RAISE_DEPTHS.contains(&depth) && score.abs() < MATE_THRESHOLD {
        depth - RAISE_PLIES
    } else {
        depth
    }
}

/// La réduction d'un tranquille, modulée par sa note : `note / diviseur`
/// plis de moins, ou de plus si elle est négative ; jamais sous zéro, ni
/// au point de sauter la profondeur restante.
/// Les entrées d'une table de correction, par camp au trait.
pub(crate) const CORRECTION_SIZE: usize = 1 << 15;

/// La borne d'une entrée de correction (Stockfish 17.1).
const CORRECTION_LIMIT: i32 = 1_024;

reglage! {
    /// La part de la correction de Stockfish 17.1 qu'on applique, en pour cent.
    CORRECTION_WEIGHT: i64 = 81
}

reglage! {
    /// Le poids de la table des pions dans la correction, sur 2¹⁷.
    CORRECTION_PAWN: i64 = 7_313
}

reglage! {
    /// Celui des cavaliers et des fous.
    CORRECTION_MINOR: i64 = 7_168
}

reglage! {
    /// Celui des pièces hors pions de chaque camp.
    CORRECTION_NON_PAWN: i64 = 8_796
}

reglage! {
    /// Celui de la continuation.
    CORRECTION_CONTINUATION: i64 = 5_732
}

/// Les clés des tables de correction : la structure de pions ; les
/// cavaliers et fous des deux camps ; les pièces hors pions de chaque camp,
/// roi compris. Chacune ne lit que ses pièces — deux positions qui ne
/// diffèrent qu'ailleurs partagent l'entrée, c'est ce qu'elle généralise.
struct CorrectionKeys {
    pawn: usize,
    minor: usize,
    non_pawn: [usize; 2],
}

/// Un mélange multiplicatif de bitboards, ses quinze bits de poids fort.
fn mix(boards: &[u64]) -> usize {
    const K: [u64; 6] = [
        0x9E37_79B9_7F4A_7C15,
        0xC2B2_AE3D_27D4_EB4F,
        0x1656_67B1_9E37_79F9,
        0xD6E8_FEB8_6659_FD93,
        0xA076_1D64_78BD_642F,
        0xE703_7ED1_A0B4_28DB,
    ];
    let mut h = 0u64;
    for (i, (&b, &k)) in boards.iter().zip(K.iter()).enumerate() {
        h ^= b.wrapping_mul(k).rotate_left(7 * i as u32);
    }
    (h.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 49) as usize
}

/// Le trait « structure de pions » d'une position, que lisent l'historique de
/// correction et l'historique de pions.
fn pawn_key(board: &Board) -> usize {
    mix(&[Color::White, Color::Black].map(|color| board.colored_pieces(color, Piece::Pawn).0))
}

/// Voir [`CorrectionKeys`] et [`mix`].
fn correction_keys(board: &Board) -> CorrectionKeys {
    let bb = |color: Color, piece: Piece| board.colored_pieces(color, piece).0;
    let side = |color: Color| {
        mix(&[
            bb(color, Piece::Knight),
            bb(color, Piece::Bishop),
            bb(color, Piece::Rook),
            bb(color, Piece::Queen),
            bb(color, Piece::King),
        ])
    };
    let (white, black) = (Color::White, Color::Black);
    CorrectionKeys {
        pawn: pawn_key(board),
        minor: mix(&[
            bb(white, Piece::Knight),
            bb(white, Piece::Bishop),
            bb(black, Piece::Knight),
            bb(black, Piece::Bishop),
        ]),
        non_pawn: [side(white), side(black)],
    }
}

/// Une entrée de correction rapprochée de `bonus`, d'autant moins qu'elle
/// est déjà près de la borne : la gravité de Stockfish, bornée par
/// [`CORRECTION_LIMIT`].
fn correction_gravity(entry: i16, bonus: i32) -> i16 {
    let bonus = bonus.clamp(-CORRECTION_LIMIT, CORRECTION_LIMIT);
    let entry = i32::from(entry);
    let next = entry + bonus - entry * bonus.abs() / CORRECTION_LIMIT;
    i16::try_from(next.clamp(-CORRECTION_LIMIT, CORRECTION_LIMIT)).unwrap_or(0)
}

/// La correction d'une évaluation, des entrées de ses tables : les poids de
/// Stockfish 17.1, réglés depuis par SPSA (J-2026-12-28-A), ramenés à l'unité d'évaluation par 2¹⁷, puis à
/// [`CORRECTION_WEIGHT`].
fn correction_sum(pawn: i16, minor: i16, non_pawn: [i16; 2], continuation: i16) -> i32 {
    let sum = CORRECTION_PAWN * i64::from(pawn)
        + CORRECTION_MINOR * i64::from(minor)
        + CORRECTION_NON_PAWN * (i64::from(non_pawn[0]) + i64::from(non_pawn[1]))
        + CORRECTION_CONTINUATION * i64::from(continuation);
    i32::try_from(sum * CORRECTION_WEIGHT / 100 / 131_072).unwrap_or(0)
}

/// L'évaluation corrigée, jamais un mat.
fn corrected(raw: i32, correction: i32) -> i32 {
    raw.saturating_add(correction)
        .clamp(-(MATE_THRESHOLD - 1), MATE_THRESHOLD - 1)
}

/// La recherche dit-elle le sens de l'erreur ? Sous l'évaluation sans
/// coupure bêta — la vraie valeur est au plus `best` —, ou au-dessus avec
/// un meilleur coup — elle est au moins `best`.
fn informs_correction(best: i32, estimate: i32, beta: i32, has_move: bool) -> bool {
    (best < estimate && best < beta) || (best > estimate && has_move)
}

/// Ce qu'apprend une recherche de profondeur `depth` : l'écart, pondéré
/// par la profondeur, borné au quart de [`CORRECTION_LIMIT`].
fn correction_bonus(best: i32, estimate: i32, depth: i32) -> i32 {
    let raw = (i64::from(best) - i64::from(estimate)) * i64::from(depth) / 8;
    let limit = i64::from(CORRECTION_LIMIT / 4);
    i32::try_from(raw.clamp(-limit, limit)).unwrap_or(0)
}

fn modulated_reduction(base: i32, note: i32, depth: i32) -> i32 {
    (base - note / LMR_HISTORY_DIVISOR).min(depth - 2).max(0)
}

reglage! {
    /// La mémoire de l'historique : le bonus d'une coupure rapporté aux
    /// plafonds, en pour cent de celui de Stockfish 16 — plus grand, le
    /// récent efface plus vite l'ancien (n° 23, C59 et C60). Ses trois
    /// termes suivent ensemble, en entiers : à 100, ce sont ceux d'avant
    /// au bit près.
    HISTORY_BONUS_PERCENT: i32 = 103
}

reglage! {
    /// La pente du bonus avant [`HISTORY_BONUS_PERCENT`].
    HISTORY_SLOPE: i32 = 361
}

reglage! {
    /// Son décalage, de même.
    HISTORY_OFFSET: i32 = 487
}

reglage! {
    /// Son plafond, de même.
    HISTORY_MAX: i32 = 1_552
}

reglage! {
    /// Le malus des tranquilles cherchés avant une coupure, en pour cent du
    /// bonus (T-0179).
    MALUS_PERCENT: i32 = 77
}

reglage! {
    /// Le poids du papillon dans la note d'un tranquille, sur 128.
    BUTTERFLY_WEIGHT: i32 = 145
}

reglage! {
    /// Celui de la continuation sachant le coup adverse.
    REPLY_WEIGHT: i32 = 124
}

reglage! {
    /// Celui de la continuation sachant notre coup d'avant.
    FOLLOW_WEIGHT: i32 = 122
}

/// Les poids de [`weigh_quiet`].
const QUIET_WEIGHTS: [i32; 3] = [BUTTERFLY_WEIGHT, REPLY_WEIGHT, FOLLOW_WEIGHT];

// La note pondérée tient dans la clé d'un tranquille ([`quiet_key`]).
const _: () = assert!(
    BUTTERFLY_CAP as i32 * BUTTERFLY_WEIGHT
        + CONTINUATION_CAP as i32 * (REPLY_WEIGHT + FOLLOW_WEIGHT)
        < 128 * QUIET_NOTE_BIAS,
    "les poids des historiques débordent la clé"
);

/// La pente du bonus d'historique — voir [`history_bonus`].
const HISTORY_BONUS_SLOPE: i32 = HISTORY_SLOPE * HISTORY_BONUS_PERCENT / 100;
/// Le décalage du bonus d'historique — voir [`history_bonus`].
const HISTORY_BONUS_OFFSET: i32 = HISTORY_OFFSET * HISTORY_BONUS_PERCENT / 100;
/// Le plafond du bonus d'historique — voir [`history_bonus`].
const HISTORY_BONUS_MAX: i32 = HISTORY_MAX * HISTORY_BONUS_PERCENT / 100;

// `clamp(1, max)` panique si `max < 1`, et un bonus plus grand que le
// plafond du papillon cesserait d'être amorti par la gravité.
const _: () = assert!(
    1 <= HISTORY_BONUS_MAX && HISTORY_BONUS_MAX <= BUTTERFLY_CAP as i32,
    "HISTORY_BONUS_PERCENT hors de sa plage"
);

/// Le bonus — et le malus — d'une coupure à la profondeur `depth`.
fn history_bonus(depth: i32) -> i16 {
    (HISTORY_BONUS_SLOPE * depth - HISTORY_BONUS_OFFSET).clamp(1, HISTORY_BONUS_MAX) as i16
}

/// Le malus d'un tranquille cherché avant une coupure à la profondeur `depth`.
fn history_malus(depth: i32, percent: i32) -> i16 {
    let malus = i32::from(history_bonus(depth)) * percent / 100;
    malus.clamp(1, i32::from(BUTTERFLY_CAP)) as i16
}

/// La note d'un tranquille, de ses trois historiques — le papillon, la réponse
/// au coup adverse, la suite de notre coup d'avant — sous leurs poids sur 128.
/// À poids égaux de 128, la somme seule : rien à payer par coup.
fn weigh_quiet(notes: [i32; 3], weights: [i32; 3]) -> i32 {
    if weights == [128; 3] {
        return notes[0] + notes[1] + notes[2];
    }
    (notes[0] * weights[0] + notes[1] * weights[1] + notes[2] * weights[2]) / 128
}

/// La profondeur jusqu'à laquelle une coupure du PREMIER tranquille cherché
/// n'apprend rien — voir [`is_trivial_cut`].
const TRIVIAL_CUT_MAX_DEPTH: i32 = 4;

/// Vrai si la coupure d'un tranquille ne dit rien de lui : aucun autre
/// tranquille n'a été cherché avant lui, `tried` à zéro, et la recherche est
/// courte (B-0110 ; Berserk `3e475ed`). L'ordre l'avait déjà mis en tête ;
/// lui donner un bonus à chaque fois ne ferait que saturer sa note, et la LMR
/// lit cette note.
fn is_trivial_cut(tried: usize, depth: i32) -> bool {
    tried == 0 && depth <= TRIVIAL_CUT_MAX_DEPTH
}

/// La même réduction, sommée en 1/1024 de pli et arrondie une seule fois, vers
/// le bas (T-0179) : chaque terme pèse alors sa fraction, et se règle.
fn fine_modulated_reduction(fine: i32, note: i32, depth: i32) -> i32 {
    let note = i64::from(note) * i64::from(PLY_FRACTION) / i64::from(LMR_HISTORY_DIVISOR);
    (fine - note as i32)
        .div_euclid(PLY_FRACTION)
        .min(depth - 2)
        .max(0)
}

/// Applique `delta` à une note bornée par `cap`, la gravité comprise. Le
/// produit passe par 64 bits : `|note| ≤ cap` et `|delta| ≤ cap`, donc
/// l'amortissement tient sur 32 bits, pas le produit.
fn gravity(value: &mut i32, delta: i32, cap: i32) {
    let delta = delta.clamp(-cap, cap);
    let decay = i64::from(*value) * i64::from(delta.abs()) / i64::from(cap);
    *value += delta - decay as i32;
}

/// [`gravity`] sur une note rangée sur seize bits : bornée par `cap`, elle y
/// tient toujours.
fn learn(note: &mut i16, delta: i16, cap: i16) {
    let mut value = i32::from(*note);
    gravity(&mut value, i32::from(delta), i32::from(cap));
    *note = value as i16;
}

/// [`learn`] sur une note de continuation, dont la gravité amortit `base`
/// (voir [`Search::continuation_base`]) et non la note elle-même. Une somme de
/// notes passe le plafond d'une seule, la note se borne donc à lui.
fn learn_continuation(note: &mut i16, delta: i16, base: i32) {
    let cap = i32::from(CONTINUATION_CAP);
    let delta = i32::from(delta);
    let decay = i64::from(base) * i64::from(delta.abs()) / i64::from(cap);
    let value = i32::from(*note) + delta - decay as i32;
    *note = value.clamp(-cap, cap) as i16;
}

/// La case du papillon d'un coup du camp `side`, `attacked` étant les cases que
/// l'adversaire attaque : une table par camp, puis selon que le départ et
/// l'arrivée sont attaqués (T-0171 ; Berserk). Fuir une case attaquée et s'y
/// poser ne disent pas la même chose d'un même coup. +5,13 ± 2,50 Elo à
/// `8+0,08` (J-2026-12-30-L).
fn butterfly_index(side: Color, attacked: BitBoard, mv: Move) -> usize {
    butterfly_row(side, attacked.has(mv.from), attacked.has(mv.to), mv.from) + mv.to as usize
}

/// Où commencent, dans le papillon, les coups du camp `side` qui partent de
/// `square`, attaquée ou non (`from`), vers une case attaquée ou non (`to`).
fn butterfly_row(side: Color, from: bool, to: bool, square: Square) -> usize {
    let table = 4 * side as usize + 2 * usize::from(from) + usize::from(to);
    (table * 64 + square as usize) * 64
}

/// Le nombre de cases du papillon, que lit [`butterfly_index`].
pub(crate) const BUTTERFLY_SIZE: usize = 8 * 64 * 64;

/// Les cases qu'attaquent les pièces adverses de ce type.
fn attacked_by(board: &Board, piece: Piece) -> BitBoard {
    let them = !board.side_to_move();
    let occupied = board.occupied();
    let mut set = BitBoard::EMPTY;
    for from in board.colored_pieces(them, piece) {
        set |= match piece {
            Piece::Pawn => cozy_chess::get_pawn_attacks(from, them),
            Piece::Knight => cozy_chess::get_knight_moves(from),
            Piece::Bishop => cozy_chess::get_bishop_moves(from, occupied),
            Piece::Rook => cozy_chess::get_rook_moves(from, occupied),
            Piece::Queen | Piece::King => BitBoard::EMPTY,
        };
    }
    set
}

/// Par pièce, les cases qu'une pièce adverse de moindre valeur attaque : le
/// pion pour les mineures, elles et lui pour la tour, la tour en plus pour la
/// dame. Rien pour le pion ni pour le roi.
fn lesser_attacks(board: &Board) -> [BitBoard; Piece::NUM] {
    let pawn = attacked_by(board, Piece::Pawn);
    let minor = pawn | attacked_by(board, Piece::Knight) | attacked_by(board, Piece::Bishop);
    let rook = minor | attacked_by(board, Piece::Rook);
    [BitBoard::EMPTY, pawn, pawn, minor, rook, BitBoard::EMPTY]
}

/// Les valeurs de Stockfish 19, à l'échelle de ses historiques.
const ESCAPE_VALUE: [i32; Piece::NUM] = [0, 781, 825, 1_276, 2_538, 0];

/// La valeur de la pièce, positive si le coup la retire d'une case de
/// `attacked`, négative s'il l'y pose, nulle s'il ne change rien à l'affaire.
fn escape(attacked: BitBoard, piece: Piece, from: Square, to: Square) -> i32 {
    ESCAPE_VALUE[piece as usize] * (i32::from(attacked.has(from)) - i32::from(attacked.has(to)))
}

/// Les cases qu'attaquent les pièces de l'adversaire du camp au trait.
fn attacked_squares(board: &Board) -> BitBoard {
    let them = !board.side_to_move();
    let occupied = board.occupied();
    let queens = board.pieces(Piece::Queen);
    let theirs = |pieces: BitBoard| pieces & board.colors(them);
    let mut set = cozy_chess::get_king_moves(board.king(them));
    for from in board.colored_pieces(them, Piece::Pawn) {
        set |= cozy_chess::get_pawn_attacks(from, them);
    }
    for from in board.colored_pieces(them, Piece::Knight) {
        set |= cozy_chess::get_knight_moves(from);
    }
    for from in theirs(board.pieces(Piece::Bishop) | queens) {
        set |= cozy_chess::get_bishop_moves(from, occupied);
    }
    for from in theirs(board.pieces(Piece::Rook) | queens) {
        set |= cozy_chess::get_rook_moves(from, occupied);
    }
    set
}

reglage! {
    /// Le poids, dans l'ordre des tranquilles et là seulement, de leur note
    /// SACHANT la structure de pions (T-0172 ; 2 chez Stockfish 19).
    /// +4,45 ± 2,56 Elo à `8+0,08` (J-2026-12-30-T).
    PAWN_HISTORY_WEIGHT: i32 = 2
}

reglage! {
    /// Ce qui s'y ajoute, en 1/128, pour que SPSA le règle (T-0222).
    PAWN_HISTORY_FINE: i32 = 0
}

/// [`PAWN_HISTORY_WEIGHT`] et [`PAWN_HISTORY_FINE`] ensemble, en 1/128.
const PAWN_HISTORY_128: i32 = PAWN_HISTORY_WEIGHT * 128 + PAWN_HISTORY_FINE;

/// Les structures de pions que l'historique de pions distingue, 512 comme
/// Stockfish 16.
pub(crate) const PAWN_STRUCTURES: usize = 512;

/// Le plafond d'une note de l'historique de pions (Stockfish 19).
const PAWN_HISTORY_CAP: i16 = 8_192;

/// Où commencent, dans l'historique de pions, les notes de la structure de
/// `board` ; s'y ajoute le [`piece_to`] du coup.
fn pawn_history_start(board: &Board) -> usize {
    pawn_key(board) % PAWN_STRUCTURES * PIECE_TO
}

/// Les tranquilles cherchés avant une coupure que le malus d'historique
/// retient, au plus (C49). Au-delà, rare, les suivants ne sont pas punis.
const MALUS_QUIETS: usize = 64;

/// Vrai si le camp au trait est mat.
///
/// La génération de coups ne s'exécute qu'en échec, donc presque jamais : cette
/// fonction ne sert qu'à la règle des cinquante coups, où elle départage une
/// nulle d'un mat.
fn is_checkmate(board: &Board) -> bool {
    !board.checkers().is_empty() && first_legal_move(board).is_none()
}

/// Le premier coup légal de la position, dans l'ordre de génération.
fn first_legal_move(board: &Board) -> Option<Move> {
    let mut found = None;
    board.generate_moves(|piece_moves| {
        found = piece_moves.into_iter().next();
        found.is_some()
    });
    found
}

/// Tire un coup légal de façon reproductible, sans aucune évaluation.
///
/// Conservé comme adversaire de référence : un moteur qui ne bat pas
/// systématiquement le hasard n'a pas de recherche qui fonctionne.
///
/// La graine est le hash Zobrist de la position, donc deux appels sur la même
/// position rendent le même coup. Aucun hasard non seedé n'entre dans le
/// moteur — c'est un invariant, pas une commodité.
#[must_use]
pub fn random_legal_move(board: &Board) -> Option<Move> {
    let mut legal = Vec::new();
    board.generate_moves(|moves| {
        legal.extend(moves);
        false
    });
    if legal.is_empty() {
        return None;
    }
    let mut state = random_seed(board.hash());
    let index = (next_random(&mut state) % legal.len() as u64) as usize;
    legal.get(index).copied()
}

/// Le budget de temps du coup à jouer, en millisecondes.
///
/// `None` quand aucune horloge ne contraint la recherche : `go infinite`, ou
/// une recherche à profondeur ou à nœuds imposés.
///
/// Fonction pure, séparée de `set_deadlines` pour la même raison que
/// `random_seed` : tant que cette arithmétique vivait au milieu d'une fonction
/// qui pose des `Instant`, aucun test ne pouvait en asserter le résultat, et
/// sept mutants y survivaient. Se tromper ici ne coûte pas de l'Elo — **ça perd
/// des parties au temps**, ce qu'aucun SPRT ne distingue d'une faiblesse de
/// jeu.
///
/// # Pourquoi `MOVES_TO_GO_DEFAUT` a quitté trente pour douze (C21)
///
/// Il valait **trente**, et le moteur finissait ses parties avec **48 % de sa
/// pendule inutilisée** — mesuré sur des parties entières, pas supposé. La
/// formule suppose qu'il reste trente coups *toujours*, dans des parties qui
/// en font quatre-vingt-dix-sept.
///
/// Douze était le **point de saturation**, l'incrément compté pour moitié :
/// le plafond d'une allocation *plate* vaut `(pendule + coups × inc) / coups`,
/// soit 280 ms pour quarante coups par camp à `8+0,08` — et le diviseur douze
/// alloue 285 ms là où le trente n'en alloue que 216. En dessous de douze, le
/// budget ne monte plus : dix en alloue 283. **Un diviseur est une famille à
/// un paramètre qui bute sur la physique du problème.**
///
/// Ce que ça achète : × 1,32 sur le budget par coup, soit **+0,54 pli** par la
/// courbe profondeur/temps du projet, et +0,70 pli mesuré directement.
/// Attention au piège qui a coûté un chiffre publié : *× 1,9 sur la ressource
/// TOTALE consommée ne fait pas × 1,9 sur l'allocation par coup*, le budget
/// étant proportionnel à ce qui reste.
///
/// **Zéro perte au temps** aux deux cadences (`8+0,08` et `1+0,01`) et à tous
/// les diviseurs jusqu'à dix — c'est structurel, `restant / d` est une
/// décroissance géométrique qui n'atteint jamais zéro.
///
/// # Pourquoi quinze, et l'incrément entier (T-0149)
///
/// L'incrément revient à chaque coup : n'en compter que la moitié en laissait
/// l'autre dormir jusqu'à la fin de partie. Le compter en entier vide la
/// pendule plus vite, et l'horizon s'allonge à quinze coups pour le payer. La
/// dure monte à quatre budgets, jamais plus de la moitié de la pendule :
/// [`deadlines_ms`]. Les quatre valeurs sortent d'une simulation sur des
/// parties enregistrées, et se sont mesurées ENSEMBLE, jamais une à une :
/// **+5,23 ± 2,50 Elo à `8+0,08`**, +1,74 ± 5,59 à `30+0,3`, et
/// **+21,68 ± 4,82 à `12+0`**, où seuls l'horizon et la dure jouent ; aucune
/// perte au temps sur ces 25 200 parties.
///
/// Quand l'interface FOURNIT `movestogo` — cadence de tournoi, « quarante
/// coups en deux heures » — c'est le vrai nombre de coups avant le prochain
/// contrôle, et on l'honore tel quel, avec l'incrément entier
/// ([`CONTROL_INCREMENT_PERCENT`]). Ces quatre valeurs ne sont que le défaut.
/// Sans incrément, l'horizon est le sien ([`MOVES_TO_GO_SANS_INCREMENT`]) :
/// vingt coups, mesurés à part.
///
/// # Pourquoi l'incrément a ses propres réglages (T-0190)
///
/// Une campagne SPSA de 16 000 paires a réglé ensemble treize grandeurs de la
/// seule pendule à incrément sans contrôle annoncé ([`increment_clock`]) :
/// **+2,93 ± 1,79 Elo à `8+0,08`** sur 33 600 parties, quand aucune n'avait
/// bougé d'un pas entier. Leur contrôle à `60+0,6`, −3,16 ± 5,16 sur 2 640
/// parties, ne démontre ni perte ni gain. Elles se tiennent ensemble : aucune
/// n'a son verdict à elle. La mort subite et le contrôle annoncé gardent les
/// leurs.
///
/// Le budget reste plat ; c'est la façon de le DÉPENSER qui ne l'est plus —
/// voir [`deadlines_ms`] : laisser finir l'itération entamée donne déjà plus
/// de temps aux positions difficiles.
#[must_use]
fn time_budget_ms(limits: &Limits, side: Color) -> Option<u64> {
    if limits.infinite {
        return None;
    }
    if let Some(movetime) = limits.movetime {
        // La marge couvre le trajet de la réponse jusqu'à l'interface.
        return Some(movetime.saturating_sub(20).max(1));
    }

    let (remaining, increment) = match side {
        Color::White => (limits.wtime, limits.winc),
        Color::Black => (limits.btime, limits.binc),
    };
    let remaining = remaining?;
    let increment = increment.unwrap_or(0);
    if increment_clock(limits, side) {
        return Some(fine_budget_ms(
            remaining,
            increment_horizon_sixteenths(INC_HORIZON_SIXTEENTHS),
            increment,
            INC_INCREMENT_PERCENT,
        ));
    }
    let (moves_to_go, percent) = match limits.movestogo {
        Some(announced) => (announced, CONTROL_INCREMENT_PERCENT),
        // Rien ne revient à cette pendule-ci : son incrément est nul.
        None => (MOVES_TO_GO_SANS_INCREMENT, 0),
    };
    let moves_to_go = u64::from(moves_to_go).max(1);
    Some(flat_budget_ms(remaining, moves_to_go, increment, percent))
}

/// La part plate d'un coup : `remaining / moves`, plus `percent` pour cent de
/// l'incrément. Fonction pure, pour qu'un test la lise à d'autres valeurs que
/// les défauts.
fn flat_budget_ms(remaining: u64, moves: u64, increment: u64, percent: u64) -> u64 {
    fine_budget_ms(remaining, moves.saturating_mul(16), increment, percent)
}

/// Vrai quand rien n'est imposé ni annoncé et qu'un incrément revient à chaque
/// coup : la pendule que règle la campagne de B-0167. La mort subite et le
/// contrôle annoncé ont leurs réglages, mesurés à leur cadence.
fn increment_clock(limits: &Limits, side: Color) -> bool {
    let (remaining, increment) = match side {
        Color::White => (limits.wtime, limits.winc),
        Color::Black => (limits.btime, limits.binc),
    };
    !limits.infinite
        && limits.movetime.is_none()
        && limits.movestogo.is_none()
        && remaining.is_some()
        && increment.is_some_and(|increment| increment > 0)
}

/// L'horizon d'une pendule à incrément, en seizièmes de coup : les coups de
/// [`MOVES_TO_GO_DEFAUT`], décalés de `offset`, jamais moins d'un coup.
fn increment_horizon_sixteenths(offset: i64) -> u64 {
    u64::try_from(i64::from(MOVES_TO_GO_DEFAUT) * 16 + offset).map_or(16, |n| n.max(16))
}

/// [`flat_budget_ms`], l'horizon compté en seizièmes de coup.
fn fine_budget_ms(remaining: u64, sixteenths: u64, increment: u64, percent: u64) -> u64 {
    let budget = (remaining.saturating_mul(16) / sixteenths)
        .saturating_add(increment.saturating_mul(percent) / 100);
    // Toujours garder une marge : une pendule à zéro perd la partie, quelle
    // que soit la position.
    budget.clamp(1, remaining.saturating_sub(50).max(1))
}

/// La dure d'un coup : `percent` pour cent du budget, jamais plus de
/// `clock_percent` pour cent de la pendule ni que la marge n'en laisse.
fn hard_deadline_ms(budget: u64, remaining: u64, percent: u64, clock_percent: u64) -> u64 {
    (budget.saturating_mul(percent) / 100)
        .min(remaining.saturating_mul(clock_percent) / 100)
        .clamp(1, remaining.saturating_sub(50).max(1))
}

/// Les échéances d'un coup, en millisecondes depuis le début de la recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DeadlinesMs {
    /// Au-delà, on n'entame pas d'itération — une valeur par classe de
    /// stabilité du coup, dans l'ordre de [`stability_class`].
    soft: [u64; STABILITY_CLASSES],
    /// Au-delà, l'itération qui court est interrompue, et jetée.
    hard: u64,
}

/// Les échéances d'un coup.
///
/// La DOUCE interdit d'entamer une itération ; la DURE interrompt celle qui
/// court — et une itération interrompue est jetée, jamais acceptée.
///
/// # Pourquoi la dure tombe si loin du budget (C24)
///
/// Elle tombait AU budget, et la douce à sa moitié : une itération entamée
/// juste avant la douce devait finir dans l'autre moitié, et une fois sur
/// cinq elle n'y arrivait pas. Mesuré le 24 sept. 2026 en régime réel — sonde
/// `alloc-probe`, parties entières à `8+0,08`, une table par camp : **18,8 % du
/// temps dépensé était jeté** dans des itérations interrompues, une perte
/// sèche. C24 a mis la douce à 0,44 budget et la dure à 2,2 : une itération
/// entamée finit presque toujours, et le temps moyen dépensé par coup ne
/// bouge pas. **+44,64 ± 6,24 Elo à `8+0,08`**, sans chercher plus profond en
/// moyenne : laisser finir l'itération est déjà une allocation inégale — une
/// itération dure longtemps quand la position est difficile.
///
/// # Pourquoi une douce par classe de stabilité (C25)
///
/// La même sonde mesure, sur 107 000 itérations, la probabilité qu'une
/// itération de plus change le coup : **26 %** quand il vient de changer,
/// 13 % stable depuis 2 à 3 itérations, 7 % depuis 4 à 6, **4 %** depuis 7 et
/// plus. Poursuivre tant que cette probabilité, rapportée au coût de
/// l'itération suivante, dépasse un seuil revient à une douce proportionnelle
/// à elle : c'est [`SOFT_PERMILLE`], dont l'échelle est calibrée pour que le
/// temps moyen dépensé par coup soit celui de C24. La dure passe à trois
/// budgets, pour que les itérations longues qu'autorise une douce tardive
/// puissent finir.
///
/// La dure reste bornée par la pendule, avec la même marge que le budget, et
/// aucune douce ne la dépasse. Un `movetime` n'en change rien : un temps
/// imposé se respecte, la douce y reste la moitié du temps demandé et la dure
/// le temps demandé, quelle que soit la stabilité.
///
/// # Pourquoi une borne de plus quand l'interface annonce `movestogo` (C26)
///
/// À deux coups d'un contrôle, le budget vaut la moitié de la pendule, et
/// trois budgets la dépassent : la dure tombait à `restant − 50`. Mesuré le
/// 24 sept. 2026 en partie, à `40/8` : dans un cycle sur vingt, le 39ᵉ coup
/// dépensait jusqu'à 97 % de sa pendule et le 40ᵉ se jouait avec 50 ms, à la
/// profondeur 2 à 4 ; à trois coups du contrôle, un coup en a dépensé 96,7 %,
/// affamant les deux suivants. Loin du contrôle, la dure de C25 laisse à
/// chaque coup restant au moins la moitié de sa part plate — à cinq coups,
/// exactement la moitié. La borne étend cette garantie jusqu'au contrôle :
/// [`CONTROL_RESERVE_PERCENT`].
///
/// Seulement quand `movestogo` est ANNONCÉ : sans lui, les quinze coups de
/// `MOVES_TO_GO_DEFAUT` sont un horizon, pas un contrôle, et rien n'arrive
/// après eux qu'il faille protéger. La mort subite, où C24 et C25 ont été
/// mesurés, n'en change pas d'une milliseconde.
///
/// # Pourquoi une autre dure sans contrôle annoncé (T-0149)
///
/// Quatre budgets au lieu de trois laissent finir plus d'itérations. Mais
/// l'incrément y compte en entier : sur une pendule de deux ou trois
/// incréments, quatre budgets la videraient d'un coup. Un coup n'en prend
/// donc jamais plus de la moitié ([`OPEN_CLOCK_PERCENT`], et
/// [`INC_CLOCK_PERCENT`] avec incrément).
#[must_use]
fn deadlines_ms(limits: &Limits, side: Color) -> Option<DeadlinesMs> {
    let budget = time_budget_ms(limits, side)?;
    if limits.movetime.is_some() {
        return Some(DeadlinesMs {
            soft: [budget / 2; STABILITY_CLASSES],
            hard: budget,
        });
    }
    let (remaining, increment) = match side {
        Color::White => (limits.wtime, limits.winc),
        Color::Black => (limits.btime, limits.binc),
    };
    let remaining = remaining.unwrap_or(budget);
    let (percent, clock_percent) = match (limits.movestogo, increment.unwrap_or(0)) {
        (None, 0) => (OPEN_HARD_PERCENT, OPEN_CLOCK_PERCENT),
        (None, _) => (INC_HARD_PERCENT, INC_CLOCK_PERCENT),
        (Some(_), 0) => (HARD_PERCENT, 100),
        // La réserve des coups suivants, plus bas, tient lieu du plafond.
        (Some(_), _) => (CONTROL_HARD_PERCENT, 100),
    };
    let mut hard = hard_deadline_ms(budget, remaining, percent, clock_percent);
    if let Some(moves_to_go) = limits.movestogo.map(u64::from).filter(|&n| n >= 2) {
        // Ce que les coups suivants gardent avant le contrôle : la moitié de
        // leur part plate chacun, arrondie vers le haut — la garantie tient
        // à la milliseconde près. Le calcul sature au lieu de déborder sur
        // une pendule absurde ; une réserve sous-estimée n'y fait que rendre
        // la borne plus lâche.
        let reserve = remaining
            .saturating_mul(moves_to_go - 1)
            .saturating_mul(CONTROL_RESERVE_PERCENT)
            .div_ceil(100 * moves_to_go);
        hard = hard.min(remaining.saturating_sub(reserve).max(1));
    }
    if !increment_clock(limits, side) {
        let soft = SOFT_PERMILLE.map(|permille| (budget * permille / 1000).min(hard));
        return Some(DeadlinesMs { soft, hard });
    }
    let theirs = match side {
        Color::White => limits.btime,
        Color::Black => limits.wtime,
    };
    let soft = INC_SOFT_PERMILLE.map(|permille| {
        let soft = budget * permille / 1000;
        behind_soft_ms(soft, remaining, theirs, INC_BEHIND_PERCENT).min(hard)
    });
    Some(DeadlinesMs { soft, hard })
}

/// La douce `soft`, changée quand on est en RETARD à la pendule : fois
/// `1 − percent % × (eux − nous) / (1 + nous + eux)`, jamais quand on est en
/// avance (Caissa `eee9530`, T-0188). Un `percent` négatif la rallonge. Il en
/// reste toujours un quart : une douce tombée à zéro ferait jouer à la
/// profondeur 1. Une pendule adverse inconnue, ou un réglage nul, n'y change
/// rien.
fn behind_soft_ms(soft: u64, ours: u64, theirs: Option<u64>, percent: i64) -> u64 {
    let behind = i128::from(theirs.map_or(0, |theirs| theirs.saturating_sub(ours)));
    let soft = i128::from(soft);
    // Sature au lieu de déborder sur une pendule absurde.
    let lost = soft
        .saturating_mul(behind)
        .saturating_mul(i128::from(percent))
        / (100 * (1 + 2 * i128::from(ours) + behind));
    u64::try_from((soft - lost).max(soft / 4)).unwrap_or(u64::MAX)
}

/// À l'approche d'un contrôle annoncé, la part de sa part plate que chaque
/// coup restant avant le contrôle garde au moins, en pour cent — voir
/// [`deadlines_ms`]. Cinquante, parce que c'est ce que la dure de C25
/// garantit déjà à cinq coups du contrôle : sans incrément, la borne ne mord
/// qu'à deux, trois et quatre coups. Elle ne compte pas les incréments que
/// recevront les coups suivants, donc un incrément la fait mordre un peu
/// plus loin du contrôle — du côté prudent.
const CONTROL_RESERVE_PERCENT: u64 = 50;

/// Le nombre de classes de stabilité du coup — voir [`stability_class`].
const STABILITY_CLASSES: usize = 4;

/// La classe de stabilité du coup, d'après le nombre d'itérations achevées de
/// suite sur le même coup, la dernière comprise : il vient de changer (1),
/// stable depuis 2 à 3, depuis 4 à 6, depuis 7 et plus.
///
/// Les bornes sont celles de la sonde qui a mesuré les probabilités de
/// [`SOFT_PERMILLE`] : les changer sans remesurer ferait mentir la table.
#[must_use]
fn stability_class(stable: u32) -> usize {
    match stable {
        0 | 1 => 0,
        2 | 3 => 1,
        4..=6 => 2,
        _ => 3,
    }
}

/// Les échéances douces, en pour mille du budget, par classe de stabilité :
/// le coup vient de changer, stable depuis 2 à 3 itérations, 4 à 6, 7 et plus.
///
/// Proportionnelles à la probabilité mesurée qu'une itération de plus change
/// le coup (26,1 %, 12,7 %, 7,3 %, 3,7 %), à l'échelle qui rend le temps moyen
/// de C24 sur les parties de la sonde. Mesurées, pas choisies : voir
/// [`deadlines_ms`].
const SOFT_PERMILLE: [u64; STABILITY_CLASSES] = [1825, 885, 513, 257];

/// L'échéance dure, en pour cent du budget. Mesurée, pas choisie : voir
/// [`deadlines_ms`].
const HARD_PERCENT: u64 = 300;

reglage! {
    /// Les douces d'une pendule à incrément sans contrôle annoncé, en pour
    /// mille du budget : le coup vient de changer. Celles de [`SOFT_PERMILLE`]
    /// jouent partout ailleurs. Ces treize réglages sortent ensemble de la
    /// campagne SPSA de la pendule (T-0190) — voir [`time_budget_ms`].
    INC_SOFT_CHANGED: u64 = 1829
}

reglage! {
    /// … stable depuis deux ou trois itérations.
    INC_SOFT_RECENT: u64 = 896
}

reglage! {
    /// … depuis quatre à six.
    INC_SOFT_SETTLED: u64 = 499
}

reglage! {
    /// … depuis sept à onze.
    INC_SOFT_STABLE: u64 = 266
}

reglage! {
    /// … depuis douze et plus : une cinquième classe — voir [`soft_factor`].
    INC_SOFT_LONG: u64 = 276
}

reglage! {
    /// Ce que l'horizon d'une pendule à incrément ajoute à
    /// [`MOVES_TO_GO_DEFAUT`], en seizièmes de coup.
    INC_HORIZON_SIXTEENTHS: i64 = 3
}

reglage! {
    /// [`OPEN_HARD_PERCENT`], pour une pendule à incrément.
    INC_HARD_PERCENT: u64 = 406
}

reglage! {
    /// [`OPEN_CLOCK_PERCENT`], pour une pendule à incrément.
    INC_CLOCK_PERCENT: u64 = 49
}

reglage! {
    /// Ce que le budget compte de l'incrément, en pour cent : entier, il
    /// revient à chaque coup.
    INC_INCREMENT_PERCENT: u64 = 100
}

reglage! {
    /// Ce que les douces perdent en retard à la pendule, en pour cent de
    /// l'écart relatif — voir [`behind_soft_ms`].
    INC_BEHIND_PERCENT: i64 = 10
}

reglage! {
    /// La stabilité du SCORE : ce que la douce perd, en dix-millièmes, par
    /// itération de suite sans que le score bouge — voir [`soft_factor`].
    INC_SCORE_SLOPE: i64 = 7
}

reglage! {
    /// La part des nœuds du meilleur coup : ce que la douce perd, en pour
    /// cent, de zéro nœud à tous.
    INC_EFFORT_SLOPE: i64 = 18
}

reglage! {
    /// La chute du score depuis le coup d'avant : ce que la douce gagne, en
    /// dix-millièmes, par centième perdu.
    INC_DROP_SLOPE: i64 = 20
}

/// Les quatre premières douces d'une pendule à incrément.
const INC_SOFT_PERMILLE: [u64; STABILITY_CLASSES] = [
    INC_SOFT_CHANGED,
    INC_SOFT_RECENT,
    INC_SOFT_SETTLED,
    INC_SOFT_STABLE,
];

/// Le nombre d'itérations stables où commence la cinquième classe.
const LONG_STABLE: u32 = 12;

/// Un, dans l'unité de [`soft_factor`] : le dix-millième.
const FACTOR_ONE: u32 = 10_000;

/// En deçà de cet écart à la moyenne glissante, en centièmes, un score n'a
/// pas bougé (Reckless `8d7d1dd`).
const SCORE_STEADY_WITHIN: i32 = 12;

/// La stabilité du SCORE d'une itération à l'autre, à côté de celle du coup.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ScoreSteadiness {
    /// La moyenne glissante, chaque itération y pesant pour moitié.
    average: Option<i32>,
    /// Les itérations de suite à moins de [`SCORE_STEADY_WITHIN`] d'elle.
    steps: u32,
}

impl ScoreSteadiness {
    fn push(&mut self, score: i32) {
        let average = self.average.map_or(score, |a| (a + score) / 2);
        self.average = Some(average);
        self.steps = if (score - average).abs() < SCORE_STEADY_WITHIN {
            self.steps + 1
        } else {
            0
        };
    }
}

/// Ajoute `nodes` à l'effort du coup `mv` de la racine.
fn add_effort(effort: &mut Vec<(Move, u64)>, mv: Move, nodes: u64) {
    match effort.iter_mut().find(|(m, _)| *m == mv) {
        Some((_, n)) => *n += nodes,
        None => effort.push((mv, nodes)),
    }
}

/// La part des nœuds de l'itération passée sous `best`, en pour mille.
fn effort_permille(effort: &[(Move, u64)], best: Move) -> i64 {
    let total: u64 = effort.iter().map(|&(_, n)| n).sum();
    let on_best = effort
        .iter()
        .find(|&&(m, _)| m == best)
        .map_or(0, |&(_, n)| n);
    (on_best * 1_000)
        .checked_div(total)
        .and_then(|part| i64::try_from(part).ok())
        .unwrap_or(0)
}

/// Ce que la pendule lit d'une itération achevée — voir [`soft_factor`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Signals {
    /// Itérations achevées de suite sur le même coup, celle-ci comprise.
    stable: u32,
    /// Itérations de suite sans que le score bouge : [`ScoreSteadiness`].
    steady: u32,
    /// La part des nœuds de l'itération passée sous son coup, en pour mille.
    effort: i64,
    /// Ce que le score a perdu depuis le coup d'avant, en centièmes ; négatif
    /// quand il monte.
    drop: i32,
}

/// Ce qui module la douce d'une pendule à incrément — voir [`soft_factor`].
struct SoftShape {
    /// La douce des coups stables depuis sept à onze itérations, puis celle
    /// des plus stables, dans la même unité.
    stable: [u64; 2],
    /// [`INC_SCORE_SLOPE`].
    score: i64,
    /// [`INC_EFFORT_SLOPE`].
    effort: i64,
    /// [`INC_DROP_SLOPE`].
    drop: i64,
}

/// La forme qui joue.
const SOFT_SHAPE: SoftShape = SoftShape {
    stable: [INC_SOFT_STABLE, INC_SOFT_LONG],
    score: INC_SCORE_SLOPE,
    effort: INC_EFFORT_SLOPE,
    drop: INC_DROP_SLOPE,
};

/// Ce que multiplie la douce d'une classe, en dix-millièmes : le rapport de la
/// cinquième classe à la quatrième, passé [`LONG_STABLE`] itérations stables,
/// fois trois signaux — le score (`steady` itérations sans bouger), la part des
/// nœuds du meilleur coup (`effort`, en pour mille), la chute depuis le coup
/// d'avant (`drop`, en centièmes, positive quand il baisse).
///
/// **Chaque signal est RECENTRÉ sur sa moyenne au moment où la pendule arrête**,
/// lue sur les parties de `tools/references/` : cinq itérations, 800 pour
/// mille, zéro centième. Une pente nulle éteint son signal ; une autre déplace
/// le temps d'un coup à l'autre plus qu'elle n'en change la somme.
/// Ensemble, ils ne sortent pas du quart au quadruple.
fn soft_factor(shape: &SoftShape, stable: u32, steady: u32, effort: i64, drop: i32) -> u32 {
    let one = i64::from(FACTOR_ONE);
    let score = one + shape.score * (5 - i64::from(steady.min(10)));
    let nodes = one + shape.effort * (800 - effort) / 10;
    let falling = one + shape.drop * i64::from(drop.clamp(-20, 20));
    let signals = [score, nodes, falling]
        .iter()
        .fold(one, |all, part| all * (*part).max(0) / one)
        .clamp(one / 4, one * 4);
    let [settled, long] = shape.stable;
    let class = if stable >= LONG_STABLE {
        i64::try_from(u64::from(FACTOR_ONE) * long / settled.max(1)).unwrap_or(one)
    } else {
        one
    };
    u32::try_from(signals * class / one).unwrap_or(FACTOR_ONE)
}

reglage! {
    /// Ce que le budget compte de l'incrément avant un contrôle annoncé, en
    /// pour cent. Se mesure avec [`CONTROL_HARD_PERCENT`], jamais seule : de la
    /// moitié à l'entier, et la dure de trois à quatre budgets, +3,27 ± 2,52
    /// Elo à `40/8+0,04`, puis +5,36 ± 5,16 à `40/60+0,3`, sans une perte au
    /// temps (T-0174).
    CONTROL_INCREMENT_PERCENT: u64 = 100
}

reglage! {
    /// L'échéance dure avant un contrôle annoncé, quand un incrément revient à
    /// chaque coup, en pour cent du budget. Sans incrément, c'est
    /// [`HARD_PERCENT`] : quarante coups en N secondes ne change pas avec elle.
    CONTROL_HARD_PERCENT: u64 = 400
}

reglage! {
    /// L'échéance dure en mort subite, en pour cent du budget — voir
    /// [`deadlines_ms`].
    OPEN_HARD_PERCENT: u64 = 400
}

reglage! {
    /// En mort subite, la part de la pendule qu'un seul coup peut prendre au
    /// plus, en pour cent : cent ne bornerait rien, la marge restant seule.
    OPEN_CLOCK_PERCENT: u64 = 50
}

reglage! {
    /// Coups supposés restants quand l'interface n'annonce pas `movestogo`.
    ///
    /// Mesuré, pas choisi : voir `time_budget_ms`. Valait trente, ce qui laissait
    /// 48 % de la pendule inutilisée en fin de partie, puis douze.
    MOVES_TO_GO_DEFAUT: u32 = 15
}

reglage! {
    /// Le même horizon, quand aucun incrément ne revient à la pendule.
    ///
    /// Un réglage à part : rien ne revenant à la pendule, chaque coup joué
    /// trop lentement se paie jusqu'à la fin. De douze à quinze coups, avec la
    /// dure à quatre budgets, `12+0` a gagné +21,68 ± 4,82 Elo (T-0158) ; de
    /// quinze à vingt-cinq, +7,32 ± 4,67 à la même cadence, et −1,32 ± 8,02 à
    /// `60+0`, sans une perte au temps (T-0162). En direct, vingt a battu
    /// vingt-cinq deux fois à `12+0`, +4,34 ± 4,41 puis +4,28 ± 4,37 (T-0176) :
    /// au meilleur point, aucun des deux matchs ne le démontrant seul.
    MOVES_TO_GO_SANS_INCREMENT: u32 = 20
}

/// La graine du tirage : le hash Zobrist, forcé impair.
///
/// **Zéro est un point fixe de xorshift64** — un état nul y reste et rend
/// toujours zéro, donc toujours le premier coup de la liste. Forcer le bit de
/// poids faible est ce qui empêche l'adversaire de référence de dégénérer, et
/// avec lui le tournoi de vingt-quatre parties qui sert de critère
/// d'acceptation.
///
/// Fonction nommée plutôt qu'expression en ligne : un invariant qu'on ne peut
/// pas appeler est un invariant qu'aucun test ne peut protéger.
#[must_use]
fn random_seed(hash: u64) -> u64 {
    hash | 1
}

/// xorshift64*, suffisant pour un tirage de coup et entièrement déterministe.
fn next_random(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

#[cfg(test)]
/// Une marche déterministe depuis la position initiale.
///
/// Les positions de `bench` ne sont pas un échantillon de jeu — le projet
/// l'a mesuré, un facteur 3 à 5 sur la fréquence d'un phénomène. Une marche
/// couvre l'ouverture, le milieu et la finale, et le xorshift la rend
/// rejouable : un échec se reproduit à l'identique.
fn marche(parties: u32, plis: u32, mut visiter: impl FnMut(&Board)) {
    for graine in 1..=parties {
        let mut etat = (u64::from(graine) * 2_654_435_761) | 1;
        let mut board = Board::default();
        for _ in 0..plis {
            let mut coups = Vec::new();
            board.generate_moves(|set| {
                coups.extend(set);
                false
            });
            if coups.is_empty() {
                break;
            }
            visiter(&board);
            etat ^= etat << 13;
            etat ^= etat >> 7;
            etat ^= etat << 17;
            let mv = coups[(etat as usize) % coups.len()];
            board.play_unchecked(mv);
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::*;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    fn search() -> Search {
        Search::new(Arc::new(AtomicBool::new(false)))
    }

    /// Le lecteur des réglages (n° 19) : décimal signé, et rien d'autre.
    #[test]
    fn un_reglage_se_lit_en_decimal_signe() {
        assert_eq!(reglage_lu("0"), 0);
        assert_eq!(reglage_lu("7"), 7);
        assert_eq!(reglage_lu("137"), 137);
        assert_eq!(reglage_lu("-12"), -12);
        assert_eq!(reglage_lu("2147483648"), 2_147_483_648);
    }

    #[test]
    #[should_panic(expected = "réglage illisible")]
    fn un_reglage_illisible_arrete_tout() {
        let _ = reglage_lu("1x");
    }

    #[test]
    #[should_panic(expected = "réglage illisible")]
    fn un_signe_plus_n_est_pas_lu() {
        let _ = reglage_lu("+5");
    }

    #[test]
    #[should_panic(expected = "réglage vide")]
    fn un_reglage_vide_arrete_tout() {
        let _ = reglage_lu("-");
    }

    #[test]
    #[should_panic(expected = "réglage trop grand")]
    fn un_reglage_demesure_arrete_tout() {
        let _ = reglage_lu("99999999999999999999");
    }

    /// La garde de débordement à sa borne exacte : un préfixe de
    /// `i64::MAX / 100` refuse un chiffre de plus, un préfixe d'un de moins
    /// l'accepte.
    #[test]
    fn la_garde_de_debordement_tient_a_sa_borne() {
        assert_eq!(reglage_lu("922337203685477570"), 922_337_203_685_477_570);
        let refus = std::panic::catch_unwind(|| reglage_lu("922337203685477580"));
        assert!(refus.is_err());
    }

    /// Sans variable d'environnement, chaque réglage vaut le défaut qu'écrit
    /// la documentation : c'est ce qui rend le binaire par défaut identique à
    /// celui d'avant le n° 19. Un binaire de réglage, lui, ne passe pas ses
    /// tests — il n'est pas fait pour.
    #[test]
    fn sans_variable_les_reglages_valent_leur_defaut() {
        let defauts: [(Option<&str>, i64, i64); 10] = [
            (option_env!("SR_RFP_MARGIN"), i64::from(RFP_MARGIN), 98),
            (option_env!("SR_FP_BASE"), i64::from(FP_BASE), 144),
            (option_env!("SR_FP_PER_DEPTH"), i64::from(FP_PER_DEPTH), 20),
            (
                option_env!("SR_SEE_PRUNE_MARGIN"),
                i64::from(SEE_PRUNE_MARGIN),
                74,
            ),
            (
                option_env!("SR_SINGULAR_MARGIN"),
                i64::from(SINGULAR_MARGIN),
                4,
            ),
            (
                option_env!("SR_ASPIRATION_DELTA"),
                i64::from(ASPIRATION_DELTA),
                9,
            ),
            (option_env!("SR_DELTA_MARGIN"), i64::from(DELTA_MARGIN), 200),
            (option_env!("SR_LMR_BASE"), i64::from(LMR_BASE), 82),
            (option_env!("SR_LMR_DIVISEUR"), i64::from(LMR_DIVISEUR), 227),
            (option_env!("SR_LMP_BASE"), LMP_BASE as i64, 5),
        ];
        for (variable, valeur, defaut) in defauts {
            if variable.is_none() {
                assert_eq!(valeur, defaut);
            }
        }
    }

    /// Une ardoise jetable, pour les tests qui appellent la recherche
    /// directement au lieu de passer par `go`.
    fn ardoise() -> Vec<Slate> {
        Slate::stack()
    }

    fn best(fen: &str, depth: u32) -> String {
        let position = Position::from_fen(fen).unwrap();
        let limits = Limits {
            depth: Some(depth),
            ..Limits::default()
        };
        let mv = search().go(&position, &limits, |_| {}).unwrap();
        cozy_chess::util::display_uci_move(position.board(), mv).to_string()
    }

    #[test]
    fn le_roque_nest_pas_compte_comme_une_capture() {
        // cozy-chess encode le roque roi-prend-tour : la case d'arrivée porte
        // NOTRE tour. Lire naïvement la case ferait noter le roque comme la
        // capture de sa propre tour, ce qui corromprait tout l'ordonnancement.
        let b = board("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let roque = cozy_chess::util::parse_uci_move(&b, "e1g1").unwrap();
        assert_eq!(captured_piece(&b, roque), None);
        assert_eq!(search().score_move(&b, roque, 0), 0);
        assert_eq!(tactical_score(&b, roque), 0);
    }

    #[test]
    fn la_prise_en_passant_est_reconnue_comme_capture() {
        // La case d'arrivée est vide, mais un pion disparaît tout de même.
        let b = board("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3");
        let prise = cozy_chess::util::parse_uci_move(&b, "e5f6").unwrap();
        assert_eq!(captured_piece(&b, prise), Some(Piece::Pawn));
        assert!(search().score_move(&b, prise, 0) > 0);
    }

    #[test]
    fn une_capture_ordinaire_est_notee_selon_mvv_lva() {
        let b = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
        let prise = cozy_chess::util::parse_uci_move(&b, "e4d5").unwrap();
        assert_eq!(captured_piece(&b, prise), Some(Piece::Pawn));
        let tranquille = cozy_chess::util::parse_uci_move(&b, "d2d3").unwrap();
        let s = search();
        assert!(s.score_move(&b, prise, 0) > s.score_move(&b, tranquille, 0));
    }

    #[test]
    fn les_coups_tactiques_seuls_excluent_les_coups_tranquilles() {
        let b = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
        let s = search();
        let mut buffer = [(NO_MOVE, 0); MAX_MOVES];
        let tactiques = tactical_moves(&b, None, &mut buffer);
        assert_eq!(tactiques, 1, "seule exd5 change le matériel");
        assert!(s.ordered_moves(&b, 0, &mut buffer) > 1);
    }

    #[test]
    fn le_tampon_de_coups_couvre_la_position_la_plus_riche_connue() {
        // 218 est le maximum de coups légaux d'une position d'échecs, établi
        // par recherche exhaustive. Cette position en produit 218 — la valider
        // ici, c'est vérifier que MAX_MOVES n'est pas une estimation.
        let b = board("R6R/3Q4/1Q4Q1/4Q3/2Q4Q/Q4Q2/pp1Q4/kBNN1KB1 w - - 0 1");
        let s = search();
        let mut buffer = [(NO_MOVE, 0); MAX_MOVES];
        let count = s.ordered_moves(&b, 0, &mut buffer);
        assert_eq!(
            count, 218,
            "la position de référence doit produire 218 coups"
        );
        assert!(
            count < MAX_MOVES,
            "le tampon doit rester plus grand que le maximum"
        );
        // Le sélecteur de `negamax` écrit dans le même tampon, un étage à la
        // fois : il doit rendre les 218 aussi.
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, None, [0; 2], NO_CONTEXT);
        let mut rendus = 0;
        while picker.next_move(&s, &b).is_some() {
            rendus += 1;
        }
        assert_eq!(rendus, 218);
    }

    #[test]
    fn un_mat_en_un_est_trouve() {
        // Mat du berger : Dxf7 est mat.
        assert_eq!(
            best(
                "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
                3
            ),
            "f3f7"
        );
        // Mat du lion : après 1.f3 e5 2.g4, Dh4 est mat.
        assert_eq!(
            best(
                "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2",
                3
            ),
            "d8h4"
        );
    }

    #[test]
    fn le_score_dun_mat_est_annonce_comme_tel() {
        let position = Position::from_fen(
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
        )
        .unwrap();
        let mut vu = None;
        search().go(
            &position,
            &Limits {
                depth: Some(3),
                ..Limits::default()
            },
            |info| {
                if vu.is_none() {
                    vu = Some(info.score);
                }
            },
        );
        assert_eq!(vu, Some(Score::Mate(1)));
    }

    #[test]
    fn le_camp_qui_subit_le_mat_voit_un_score_negatif() {
        // Roi noir a8, roi blanc c7, tour b1. Les Noirs n'ont qu'un coup légal,
        // Ka7, après quoi Ta1 est mat. Vérifié par `go perft 1` : un seul coup.
        let position = Position::from_fen("k7/2K5/8/8/8/8/8/1R6 b - - 0 1").unwrap();
        let mut dernier = None;
        search().go(
            &position,
            &Limits {
                depth: Some(5),
                ..Limits::default()
            },
            |info| dernier = Some(info.score),
        );
        assert_eq!(
            dernier,
            Some(Score::Mate(-1)),
            "un mat subi s'annonce avec un nombre de coups négatif"
        );
    }

    #[test]
    fn une_piece_en_prise_gratuite_est_capturee() {
        // Tour d2, dame noire d5 sans défense sur la même colonne.
        assert_eq!(best("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 3), "d2d5");
    }

    /// Construit une recherche dont le seul élagage delta est désactivé.
    fn search_sans_delta() -> Search {
        let mut s = search();
        s.delta_pruning = false;
        s
    }

    /// Le score statique de la position, du point de vue du camp au trait.
    fn stand_pat(fen: &str) -> i32 {
        eval::evaluate(&board(fen), &eval::Params::DEFAULT)
    }

    /// Construit une recherche dont la seule futilité inverse est désactivée.
    fn search_sans_rfp() -> Search {
        let mut s = search();
        s.reverse_futility = false;
        s
    }

    /// Construit une recherche dont la seule futilité aux nœuds frontières est
    /// désactivée.
    fn search_sans_fp() -> Search {
        let mut s = search();
        s.frontier_futility = false;
        s
    }

    #[test]
    fn la_marge_de_futilite_croit_avec_la_profondeur() {
        // Valeurs relevées sur la formule, pas recopiées d'une intention.
        assert_eq!(futility_margin(1), 164);
        assert_eq!(futility_margin(FP_MAX_DEPTH), 264);
        for d in 1..FP_MAX_DEPTH {
            assert!(futility_margin(d) < futility_margin(d + 1));
        }
    }

    #[test]
    fn un_coup_est_futile_quand_l_evaluation_plus_la_marge_n_atteint_pas_alpha() {
        // L'égalité coupe : la marge atteint `alpha` sans le dépasser.
        assert!(frontier_futile(0, 160, 160));
        assert!(frontier_futile(-100, 160, 60));
        assert!(!frontier_futile(0, 160, 159));
        assert!(!frontier_futile(1, 160, 160));
    }

    /// Un nœud au ply 1, hors échec, comme `search_node` le tend à ProbCut.
    fn prob_cut_node(s: &Search, b: &Board, depth: i32, beta: i32) -> ProbCutNode {
        ProbCutNode {
            depth,
            ply: 1,
            beta,
            cut_node: true,
            improving: false,
            static_eval: b.checkers().is_empty().then(|| s.evaluate(b)),
            raw: None,
            hit: None,
            tt_move: None,
            excluded: None,
        }
    }

    fn prob_cut(s: &mut Search, b: &Board, node: &ProbCutNode) -> Option<i32> {
        let mut scratch = ardoise();
        let (slate, rest) = scratch.split_first_mut().unwrap();
        s.prob_cut(b, node, &mut slate.moves, rest)
    }

    /// Une tour prend une dame sans défense : ce que ProbCut cherche.
    const DAME_EN_PRISE: &str = "4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1";

    #[test]
    fn prob_cut_coupe_sur_une_capture_et_range_sa_borne() {
        let b = board(DAME_EN_PRISE);
        let mut s = search();
        let node = prob_cut_node(&s, &b, 6, 0);
        let score = prob_cut(&mut s, &b, &node).unwrap();
        assert!(
            score >= node.beta,
            "une coupure rend au moins bêta : {score}"
        );

        let hit = s.tt.probe(b.hash(), 1).unwrap();
        assert_eq!(hit.mv, Some("d2d5".parse().unwrap()));
        assert_eq!(hit.bound, Bound::Lower);
        // Trois plis de moins, plus celui de la capture.
        assert_eq!(i32::from(hit.depth), 6 - 3 + 1);
        // La table garde ce que la recherche a vu, le nœud rend la marge en moins.
        assert_eq!(hit.score - score, s.network_margin(PROBCUT_MARGIN));

        // Témoin : aucune capture n'atteint ce bêta-là.
        let node = prob_cut_node(&s, &b, 6, 3_000);
        let mut s = search();
        assert_eq!(prob_cut(&mut s, &b, &node), None);
        assert!(s.tt.probe(b.hash(), 1).is_none());
    }

    #[test]
    fn prob_cut_reduit_davantage_quand_la_position_s_ameliore() {
        assert_eq!(
            prob_cut_margin(false) - prob_cut_margin(true),
            PROBCUT_IMPROVING
        );
        // Bêta au-dessus de l'évaluation, que la tour contre dame ne dépasse pas.
        let b = board(DAME_EN_PRISE);
        for (improving, depth) in [(false, 5), (true, 3)] {
            let mut s = search();
            let node = ProbCutNode {
                improving,
                ..prob_cut_node(&s, &b, 7, 0)
            };
            assert!(prob_cut(&mut s, &b, &node).is_some());
            assert_eq!(i32::from(s.tt.probe(b.hash(), 1).unwrap().depth), depth);
        }
    }

    #[test]
    fn prob_cut_ne_tente_rien_la_ou_son_pari_ne_vaut_pas() {
        let b = board(DAME_EN_PRISE);
        let refuse = |change: &dyn Fn(ProbCutNode) -> ProbCutNode| {
            let mut s = search();
            let node = change(prob_cut_node(&s, &b, 6, 0));
            let nodes = s.nodes;
            prob_cut(&mut s, &b, &node).is_none() && s.nodes == nodes
        };
        assert!(!refuse(&|node| node), "témoin : ce nœud-ci est tenté");
        assert!(refuse(&|node| ProbCutNode { ply: 0, ..node }), "la racine");
        assert!(
            refuse(&|node| ProbCutNode { depth: 2, ..node }),
            "l'horizon"
        );
        assert!(!refuse(&|node| ProbCutNode { depth: 3, ..node }));
        let en_echec = |node| ProbCutNode {
            static_eval: None,
            ..node
        };
        assert!(refuse(&en_echec), "en échec");
        for beta in [MATE_THRESHOLD, -MATE_THRESHOLD] {
            assert!(refuse(&|node| ProbCutNode { beta, ..node }), "borne de mat");
        }

        // La table l'a déjà vu sous la borne relevée, à un point près.
        let raised = search().network_margin(PROBCUT_MARGIN);
        for (score, tried) in [(raised - 1, false), (raised, true)] {
            let hit = Some(Hit {
                mv: None,
                score,
                depth: 1,
                bound: Bound::Upper,
                eval: None,
            });
            assert_eq!(!refuse(&|node| ProbCutNode { hit, ..node }), tried);
        }
    }

    #[test]
    fn prob_cut_ne_joue_ni_le_coup_exclu_ni_un_echange_trop_court() {
        let b = board(DAME_EN_PRISE);
        let dame: Move = "d2d5".parse().unwrap();
        let mut s = search();
        let node = ProbCutNode {
            excluded: Some(dame),
            ..prob_cut_node(&s, &b, 6, 0)
        };
        assert_eq!(prob_cut(&mut s, &b, &node), None);

        // Une recherche singulière coupe par une AUTRE capture, sans rien ranger.
        let b = board("4k3/8/8/3q4/4P3/8/3R4/4K3 w - - 0 1");
        let mut s = search();
        let node = ProbCutNode {
            excluded: Some(dame),
            ..prob_cut_node(&s, &b, 6, 0)
        };
        assert!(prob_cut(&mut s, &b, &node).is_some());
        assert!(s.tt.probe(b.hash(), 1).is_none());

        // Un pion défendu, pris par la tour : l'échange perd, rien ne se cherche.
        let b = board("4k3/8/4p3/3p4/8/8/3R4/4K3 w - - 0 1");
        let perdante: Move = "d2d5".parse().unwrap();
        let mut s = search();
        let eval = s.evaluate(&b);
        let node = prob_cut_node(&s, &b, 6, eval);
        assert_eq!(prob_cut(&mut s, &b, &node), None);
        assert_eq!(s.nodes, 0);
        // Coup de la table, la même prise se cherche sans regarder l'échange.
        let node = ProbCutNode {
            tt_move: Some(perdante),
            ..node
        };
        assert_eq!(prob_cut(&mut s, &b, &node), None);
        assert!(s.nodes > 0);
    }

    #[test]
    fn prob_cut_pese_l_echange_a_l_echelle_du_reseau() {
        // L'échange compte en pièces, l'écart à combler en unités du réseau.
        // La prise du pion vaut 100 : elle couvre un écart de 100 à la faite
        // main, de 285 au réseau, et rien au-delà.
        let b = board("4k3/8/8/3p4/8/8/3R4/4K3 w - - 0 1");
        let tente = |reseau: bool, ecart: i32| {
            let mut s = search();
            if reseau {
                s.set_network(Some(Arc::new(crate::nnue::testing::random_network(1))));
            }
            let marge = s.network_margin(PROBCUT_MARGIN);
            let node = ProbCutNode {
                static_eval: Some(0),
                ..prob_cut_node(&s, &b, 6, ecart - marge)
            };
            let nodes = s.nodes;
            let _ = prob_cut(&mut s, &b, &node);
            s.nodes > nodes
        };
        assert!(tente(false, 100) && !tente(false, 101), "faite main");
        assert!(tente(true, 285) && !tente(true, 288), "réseau : × 2,85");
    }

    #[test]
    fn prob_cut_cherche_un_enfant_du_type_oppose() {
        // L'enfant d'un nœud de coupure est un nœud où tout se cherche, et
        // l'inverse : son type règle ses réductions. Le témoin est la même
        // recherche, refaite à la main, au nœud près.
        let b = board("r2qk2r/ppp2ppp/2n2n2/3pp3/1b1P4/2N1PN2/PPP1BPPP/R1BQK2R w KQkq - 0 7");
        let (depth, beta, improving) = (14, 100, true);
        for cut_node in [false, true] {
            let mut s = search();
            let node = ProbCutNode {
                cut_node,
                improving,
                static_eval: Some(beta + 100),
                ..prob_cut_node(&s, &b, depth, beta)
            };
            assert!(prob_cut(&mut s, &b, &node).is_some());
            let prise = s.tt.probe(b.hash(), 1).unwrap().mv.unwrap();

            let a_la_main = |type_de_l_enfant: bool| {
                let mut s = search();
                let raised = beta + s.network_margin(prob_cut_margin(improving));
                let mut scratch = ardoise();
                let mut child = b.clone();
                child.play_unchecked(prise);
                s.moved[2] = Some(piece_to(&b, prise));
                s.push_move(&b, prise, 1);
                s.path.push(child.hash());
                let _ = s.quiescence(&child, -raised, -raised + 1, 2, &mut scratch);
                let reduced = depth - prob_cut_reduction(improving);
                let _ = s.search_node(
                    &child,
                    reduced,
                    2,
                    -raised,
                    -raised + 1,
                    type_de_l_enfant,
                    &mut scratch,
                );
                s.nodes
            };
            assert_eq!(
                s.nodes,
                a_la_main(!cut_node),
                "nœud de coupure : {cut_node}"
            );
            assert_ne!(s.nodes, a_la_main(cut_node), "témoin : le type compte");
        }
    }

    #[test]
    fn prob_cut_ne_rend_jamais_un_mat() {
        // La tour prend et mate sur la dernière rangée. Vu à profondeur
        // réduite, ce mat n'est pas rendu : le nœud se cherche en entier, et la
        // table garde ce qui a été vu.
        let b = board("3r2k1/5ppp/8/8/8/8/8/K2R4 w - - 0 1");
        let mut s = search();
        let node = ProbCutNode {
            static_eval: Some(0),
            ..prob_cut_node(&s, &b, 6, 0)
        };
        assert_eq!(prob_cut(&mut s, &b, &node), None);
        let vu = s.tt.probe(b.hash(), 1).unwrap();
        assert!(vu.score >= MATE_THRESHOLD, "témoin : le mat est vu");
    }

    #[test]
    fn prob_cut_interrompu_rend_la_main() {
        let b = board(DAME_EN_PRISE);
        let mut s = search();
        let node = prob_cut_node(&s, &b, 6, 0);
        s.aborted = true;
        assert_eq!(prob_cut(&mut s, &b, &node), Some(0));
        assert!(s.tt.probe(b.hash(), 1).is_none());
    }

    #[test]
    fn une_marge_mesuree_au_reseau_se_ramene_a_la_faite_main() {
        let mut s = search();
        assert_eq!(s.network_margin(224), 100);
        assert_eq!(s.network_margin(160), 71);
        s.set_network(Some(Arc::new(crate::nnue::testing::random_network(1))));
        assert_eq!(s.network_margin(160), 160);
    }

    #[test]
    fn la_futilite_aux_noeuds_frontieres_retire_des_noeuds() {
        // Au TOTAL sur les six positions du banc, jamais sur une seule : une
        // propriété générale assertée sur une position ne tient que par le
        // choix de la position (C36, 5 oct. 2026).
        let limits = Limits {
            depth: Some(7),
            ..Limits::default()
        };
        let (mut avec, mut sans) = (0, 0);
        for fen in crate::bench::BENCH_FENS {
            let position = Position::from_fen(fen).unwrap();
            let mut s = search();
            s.go(&position, &limits, |_| {});
            avec += s.nodes();
            let mut s = search_sans_fp();
            s.go(&position, &limits, |_| {});
            sans += s.nodes();
        }
        assert!(
            avec < sans,
            "la futilité aux nœuds frontières ne retire rien : {avec} avec, {sans} sans, sur le banc"
        );
    }

    /// Construit une recherche sans extensions singulières.
    ///
    /// L'extension négative vit dans la recherche singulière : la couper
    /// aussi rend « sans » indépendant de l'interrupteur des singulières.
    /// Sinon, un mutant qui les force allumées faisait de « sans » la
    /// recherche entière, plus courte que « avec » — l'extension négative
    /// raccourcit l'arbre —, et le test passait (balayage du 7 oct.).
    fn search_sans_se() -> Search {
        let mut s = search();
        s.singular_extensions = false;
        s.negative_extensions = false;
        s
    }

    /// Les extensions singulières sans l'extension négative (C47).
    fn search_sans_neg() -> Search {
        let mut s = search();
        s.negative_extensions = false;
        s
    }

    #[test]
    fn un_coup_n_est_singulier_que_si_l_exclusion_echoue_sous_la_borne() {
        // Un échec par le bas sous la fenêtre nulle : singulier.
        assert!(is_singular(99, 100));
        assert!(is_singular(-500, 100));
        // À la borne, un autre coup l'atteint : plus seul.
        assert!(!is_singular(100, 100));
        assert!(!is_singular(101, 100));
    }

    #[test]
    fn un_coup_de_table_qui_n_est_pas_seul_perd_des_plis_la_ou_une_coupure_s_attend() {
        assert_eq!(table_move_extension(true, false), 1);
        assert_eq!(table_move_extension(true, true), 1, "seul à tenir : le pli");
        assert_eq!(table_move_extension(false, false), 0);
        assert!(
            table_move_extension(false, true) < 0,
            "l'extension négative allonge la recherche"
        );
        assert_eq!(table_move_extension(false, true), -NEGATIVE_EXTENSION);
    }

    #[test]
    fn les_plis_singuliers_de_plus_suivent_leurs_deux_marges() {
        let plis = |score| extra_singular_plies(score, 100, 12, 60);
        assert_eq!(
            [plis(99), plis(88), plis(87)],
            [0, 0, 1],
            "la première marge est stricte"
        );
        assert_eq!([plis(40), plis(39)], [1, 2], "la seconde aussi");
    }

    #[test]
    fn les_plis_de_plus_sont_aux_seuls_singuliers_hors_variante_et_sous_la_borne() {
        // `gap` : ce qui manque au meilleur autre coup pour atteindre `sbeta`.
        let plis = |gap, pv_node, doubled| {
            [false, true]
                .map(|cut| verified_extension(100 - gap, 100, cut, pv_node, doubled, [12, 60]))
        };
        // Un, deux, trois plis selon l'écart, qu'une coupure s'attende ou non.
        assert_eq!(plis(1, false, 0), [1, 1]);
        assert_eq!(plis(13, false, 0), [2, 2]);
        assert_eq!(plis(61, false, 0), [3, 3]);
        // En variante principale, ou le chemin à sa borne : le premier seul.
        assert_eq!(plis(61, true, 0), [1, 1]);
        assert_eq!(plis(61, false, MAX_DOUBLE_EXTENSIONS - 1), [3, 3]);
        assert_eq!(plis(61, false, MAX_DOUBLE_EXTENSIONS), [1, 1]);
        // Pas singulier : jamais un pli de plus.
        assert_eq!(plis(0, false, 0), [0, -NEGATIVE_EXTENSION]);
    }

    #[test]
    fn la_borne_de_la_note_des_pions_est_celle_que_l_historique_atteint() {
        // Des bonus sans fin mènent la note à son plafond, sous son poids la
        // plus grande que lise l'ordre des tranquilles : `QUIET_NOTE_PAWNS`,
        // dont les bornes de `QUIET_NOTE_BIAS` se tirent à la compilation.
        let mut note = 0;
        for _ in 0..10_000 {
            learn(&mut note, 1_000, PAWN_HISTORY_CAP);
        }
        assert_eq!(PAWN_HISTORY_WEIGHT * i32::from(note), QUIET_NOTE_PAWNS);
    }

    #[test]
    fn les_extensions_doubles_s_arretent_a_leur_borne_et_se_rendent() {
        // La position et la profondeur de
        // `le_commutateur_coupe_toute_extension_negative`.
        let limits = Limits {
            depth: Some(10),
            ..Limits::default()
        };
        let position =
            Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8")
                .unwrap();
        let mut libre = search();
        libre.go(&position, &limits, |_| {});
        assert!(
            libre.most_doubled > 0,
            "témoin : une extension double doit servir sur cette position"
        );
        assert_eq!(
            libre.double_extensions, 0,
            "un chemin quitté rend ses extensions"
        );
        // Le chemin déjà à sa borne : plus aucune.
        let mut plein = search();
        plein.double_extensions = MAX_DOUBLE_EXTENSIONS;
        plein.go(&position, &limits, |_| {});
        assert_eq!(plein.most_doubled, MAX_DOUBLE_EXTENSIONS);
        assert_ne!(libre.nodes(), plein.nodes());
    }

    #[test]
    fn une_coupure_s_attend_au_noeud_de_coupure_ou_quand_la_table_la_promet() {
        let hit = |score| {
            Some(Hit {
                mv: None,
                score,
                depth: 8,
                bound: Bound::Lower,
                eval: None,
            })
        };
        assert!(expects_cut(false, hit(50), 50), "la table atteint bêta");
        assert!(expects_cut(false, hit(51), 50), "la table dépasse bêta");
        assert!(!expects_cut(false, hit(49), 50));
        assert!(!expects_cut(false, None, 50));
        // Le type du nœud suffit, quoi que dise la table.
        assert!(expects_cut(true, hit(49), 50));
        assert!(expects_cut(true, None, 50));
    }

    #[test]
    fn la_racine_ne_s_etend_jamais() {
        // L'itération cherche la profondeur qu'elle annonce : ni l'IIR ni les
        // extensions singulières ne touchent la racine. Une recherche à
        // SINGULAR_MIN_DEPTH depuis la racine n'a qu'un nœud au seuil — la
        // racine, ses enfants cherchent un pli plus bas —, donc les
        // extensions n'y changent RIEN, tant que la racine en est exclue. La
        // table est remplie d'abord un pli plus bas, où aucun nœud n'atteint
        // le seuil ; la racine y reçoit ensuite son entrée à cette profondeur,
        // que la profondeur abaissée n'écrit plus d'elle-même : un coup de
        // table profond, exact, pas un mat — tout ce que demande
        // `singular_beta`. Le balayage du 6 oct.
        // 2026 laissait passer la garde `ply > 0` en `>=` comme en `==`.
        let position = Position::startpos();
        let b = Board::default();
        let noeuds = |mut s: Search| {
            let avant = Limits {
                depth: Some((SINGULAR_MIN_DEPTH - 1) as u32),
                ..Limits::default()
            };
            s.go(&position, &avant, |_| {});
            let hit = s.tt.probe(b.hash(), 0).unwrap();
            let profondeur = SINGULAR_MIN_DEPTH - 1;
            s.tt.store(b.hash(), hit.mv, hit.score, profondeur, Bound::Exact, 0);
            let hit = s.tt.probe(b.hash(), 0).unwrap();
            assert!(singular_beta(hit, SINGULAR_MIN_DEPTH, 0).is_some());
            let debut = s.nodes();
            s.negamax(
                &b,
                SINGULAR_MIN_DEPTH,
                0,
                -INFINITY,
                INFINITY,
                &mut ardoise(),
            );
            s.nodes() - debut
        };
        assert_eq!(noeuds(search()), noeuds(search_sans_se()));
    }

    #[test]
    fn la_borne_singuliere_exige_une_entree_profonde_basse_et_non_matee() {
        let entree = |depth: i8, bound: Bound, score: i32| crate::tt::Hit {
            mv: None,
            score,
            depth,
            bound,
            eval: None,
        };
        // Profondeur 10 : l'entrée doit valoir au moins 7.
        assert_eq!(
            singular_beta(entree(7, Bound::Lower, 50), 10, 100),
            Some(-50)
        );
        assert_eq!(
            singular_beta(entree(9, Bound::Exact, 50), 10, 100),
            Some(-50)
        );
        assert_eq!(singular_beta(entree(6, Bound::Lower, 50), 10, 100), None);
        // Une borne haute ne dit pas que le coup tient.
        assert_eq!(singular_beta(entree(9, Bound::Upper, 50), 10, 100), None);
        // Un score de mat ne se compare pas à une marge.
        assert_eq!(
            singular_beta(entree(9, Bound::Lower, MATE_THRESHOLD), 10, 100),
            None
        );
        assert_eq!(
            singular_beta(entree(9, Bound::Lower, MATE_THRESHOLD - 1), 10, 100),
            Some(MATE_THRESHOLD - 101)
        );
    }

    #[test]
    fn une_recherche_singuliere_sans_autre_coup_rend_alpha() {
        // Les noirs, en échec par la tour a8, n'ont qu'un coup légal — g7 est
        // tenue par le cavalier ; exclu, il ne reste rien, et la recherche
        // rend sa borne basse au lieu d'un mat.
        let b = board("R6k/8/4N3/8/8/8/8/K7 b - - 0 1");
        let mut coups = Vec::new();
        b.generate_moves(|set| {
            coups.extend(set);
            false
        });
        assert_eq!(coups.len(), 1, "la position doit n'avoir qu'un coup légal");
        let mut s = search();
        s.excluded[1] = coups.first().copied();
        let mut scratch = ardoise();
        assert_eq!(s.negamax(&b, 3, 1, -100, -99, &mut scratch), -100);
        // Le témoin : sans exclusion, le même appel cherche le coup.
        let mut s = search();
        assert_ne!(s.negamax(&b, 3, 1, -100, -99, &mut scratch), -100);
    }

    /// Les nœuds de la recherche à la profondeur `depth`, au TOTAL sur les
    /// six positions du banc : il faut des nœuds de profondeur ≥ 8 hors
    /// racine, donc `depth` ≥ 9.
    fn noeuds_du_banc(depth: u32, make: fn() -> Search) -> u64 {
        let limits = Limits {
            depth: Some(depth as _),
            ..Limits::default()
        };
        crate::bench::BENCH_FENS
            .iter()
            .map(|fen| {
                let position = Position::from_fen(fen).unwrap();
                let mut s = make();
                s.go(&position, &limits, |_| {});
                s.nodes()
            })
            .sum()
    }

    /// Les 96 positions du livre de l'échantillon élargi de B-0100 : une ligne
    /// sur 156 de `tools/book.epd`, depuis la première, au commit `4e3faa4`,
    /// recopiées ici pour qu'une régénération du livre ne change pas en
    /// silence ce que mesurent les deux tests de mécanisme des extensions.
    /// Exécutées par la sonde de J-2026-12-12-Q avant d'entrer.
    const ECHANTILLON_DU_LIVRE: [&str; 96] = [
        "r1bqkbnr/ppp1ppp1/3p3p/2n5/3P4/N3B3/PPP1PPPP/R2QKBNR w KQkq - 0 1",
        "rnbqkbnr/1ppppp2/p7/7p/5Pp1/5N2/PPPPP1PP/RNBQKB1R w KQkq - 0 1",
        "rnbq1bnr/pppkppp1/7p/3p3P/P4P2/8/1PPPP1P1/RNBQKBNR w KQ - 0 1",
        "rn1qkbnr/pbppp1pp/8/1p3p2/1P1P1P2/8/P1P1P1PP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/p1pppppp/8/1p6/5P2/P1N4P/1PPPP1P1/R1BQKBNR w KQkq - 0 1",
        "rn1qkbnr/1pp1ppp1/3p4/p4b1p/2P1P3/PP6/3P1PPP/RNBQKBNR w KQkq - 0 1",
        "rnbqk1nr/pp1p1pbp/2p1p3/2B3p1/4P3/1P6/P1PP1PPP/RN1QKBNR w KQkq - 0 1",
        "rnbqk1nr/p1pp1pbp/1p4p1/4p3/6P1/5P1P/PPPPP1B1/RNBQK1NR w KQkq e6 0 1",
        "rnbqkb1r/p2pppp1/1p3n1p/1Pp5/2P1P3/8/P2P1PPP/RNBQKBNR w KQkq c6 0 1",
        "r1bqkbnr/pppppp2/6Pp/2n5/6P1/8/PPPPP2P/RNBQKBNR w KQkq - 0 1",
        "r1bqkbnr/pppn2pp/3p4/4pp2/2B5/2P1P3/PP1P1PPP/RNBQK1NR w KQkq - 0 1",
        "r1bqkb1r/pp2pppp/n4n2/2pp4/8/3N2P1/PPPPPP1P/RNBQKB1R w KQkq - 0 1",
        "r2qkbnr/pp2pppp/n1p5/3p4/5Pb1/2NP4/PPP1P1PP/1RBQKBNR w Kkq - 0 1",
        "r2qkbnr/ppp1ppp1/n3b2p/3p4/3P2P1/1P6/PBP1PP1P/RN1QKBNR w KQkq - 0 1",
        "rnbqkbnr/p1pp1pp1/1p5p/4p3/P1P4P/2N5/1P1PPPP1/R1BQKBNR w KQkq - 0 1",
        "rnbqkbnr/pp1ppp1p/6p1/2p5/1P5P/4P3/P1PP1PPR/RNBQKBN1 w Qkq c6 0 1",
        "r1bqkbnr/p1ppppp1/7p/1p6/P2n2P1/3P3N/1PP1PP1P/RNBQKB1R w KQkq - 0 1",
        "rnbqkbnr/p1pp2p1/1p2p3/5p1p/P7/NP4P1/2PPPP1P/R1BQKBNR w KQkq - 0 1",
        "rnbqkbnr/p1pp1p2/1p4p1/4p2p/1P6/5N2/P1PPPPPP/RNBQKB1R w KQkq - 0 1",
        "r1bqkb1r/pp1p1ppp/2n4n/2p1p3/4P3/N6N/PPPP1PPP/1RBQKB1R w Kkq - 0 1",
        "rnb1kbnr/pp1pp1pp/5p2/2p5/q3P3/6PP/PPPP1PB1/RNBQK1NR w KQkq - 0 1",
        "rnbqkbnr/p1p1pppp/1p1p4/8/4P3/6PP/PPPPBP2/RNBQK1NR w KQkq - 0 1",
        "rnbqkbnr/pp1p2pp/5p2/4p3/P1p1P3/R2P4/1PP2PPP/1NBQKBNR w Kkq - 0 1",
        "rnbqkb1r/pp1pppp1/7p/2p4n/1P6/P3P3/1BPP1PPP/RN1QKBNR w KQkq - 0 1",
        "rnbqkbnr/1p3ppp/p2pp3/2p3N1/8/3P4/PPPQPPPP/RNB1KB1R w KQkq - 0 1",
        "r1bqkb1r/ppp1p1pp/2np3n/5pN1/6P1/2P5/PP1PPP1P/RNBQKB1R w KQkq - 0 1",
        "1rbqkbnr/ppppp1p1/n4p2/7p/7N/P5P1/1PPPPP1P/RNBQKB1R w KQk - 0 1",
        "rn1qkbnr/1bppppp1/8/pp5p/2PP4/6PP/PP2PP2/RNBQKBNR w KQkq h6 0 1",
        "rnbqkb1r/1p2pppp/p2p3n/2p5/P7/4PP1N/1PPP2PP/RNBQKB1R w KQkq - 0 1",
        "rnbqkbnr/ppppp3/6p1/5p1p/8/4P2N/PPPP1PPP/RNBQKB1R w KQkq - 0 1",
        "rn1qkbnr/p1p1ppp1/b6p/1p1p4/P3P1P1/8/1PPP1PBP/RNBQK1NR w KQkq - 0 1",
        "rnbqkb1r/1p1pp1pp/2p2n2/p4p2/5P2/P2P3N/1PP1P1PP/RNBQKB1R w KQkq - 0 1",
        "r1bqkbnr/pppnpp1p/6p1/8/P2p3P/R3P3/1PPP1PP1/1NBQKBNR w Kkq - 0 1",
        "rnbqkb1r/ppppnppp/4p3/8/1P1P4/B4P2/P1P1P1PP/RN1QKBNR w KQkq - 0 1",
        "r1bqkbnr/ppppp1p1/7p/4nP2/5P2/7P/PPPPP3/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/1pp3pp/3ppp2/p7/8/2PP4/PPQ1PPPP/RNB1KBNR w KQkq - 0 1",
        "rnb1kb1r/ppp2ppp/4p2n/3p2q1/P2P4/5P1N/1PP1P1PP/RNBQKB1R w KQkq d6 0 1",
        "1nbqkbr1/rppppppp/5n2/p7/1PP4P/4P3/P2P1PP1/RNBQKBNR w KQ - 0 1",
        "rnb1kbnr/1pppqpp1/p7/1N2p2p/8/1P5P/P1PPPPP1/R1BQKBNR w KQkq - 0 1",
        "rnb1kbnr/pp1pp2p/1q4p1/2p2p2/3P4/1P6/P1PQPPPP/RNB1KBNR w KQkq - 0 1",
        "rn1qkbnr/pp2pppp/2ppb3/8/6P1/1PN4P/P1PPPP2/R1BQKBNR w KQkq - 0 1",
        "rnbqkbnr/1p2pp1p/p2p4/2p3p1/1P2P3/5P2/P1PPN1PP/RNBQKB1R w KQkq - 0 1",
        "rnbqkbnr/ppp1pp2/8/6pp/2Pp4/4P1P1/PP1P1P1P/RNBQKBNR w KQkq g6 0 1",
        "rnbqkbnr/p4ppp/1pppp3/8/7P/3P4/PPPBPPP1/RN1QKBNR w KQkq - 0 1",
        "rnb1kbnr/1p1pqppp/p1p5/4p3/Q1P5/P4P2/1P1PP1PP/RNB1KBNR w KQkq - 0 1",
        "r1bqkbnr/p2ppppp/n6B/1p6/2p5/2PPP3/PP3PPP/RN1QKBNR w KQkq b6 0 1",
        "rnbqkbnr/pp2p2p/5pp1/2pp4/P4P2/R1P5/1P1PP1PP/1NBQKBNR w Kkq c6 0 1",
        "rnb1kbnr/p2ppppp/1p6/q7/P1p5/2PP4/1PQ1PPPP/RNB1KBNR w KQkq - 0 1",
        "rn1qkb1r/p2ppppp/bpp2n2/8/4P3/P2B1P2/1PPP2PP/RNBQK1NR w KQkq - 0 1",
        "r1bqk1nr/pppppp1p/7b/2n3p1/QPP3P1/8/P2PPP1P/RNB1KBNR w KQkq - 0 1",
        "rnbqkbr1/ppppp1pp/5p2/5n2/8/3BP2P/PPPP1PPR/RNBQK1N1 w Qq - 0 1",
        "rnb1kbnr/p1qpp1pp/1p6/2p2p2/8/P1N3P1/RPPPPP1P/2BQKBNR w Kkq f6 0 1",
        "rnbq1bnr/pppk1pp1/7p/3pp3/3P1B2/N2Q4/PPP1PPPP/R3KBNR w KQ e6 0 1",
        "r2qkbnr/ppp1pp1p/n2p4/6p1/P5bP/3P4/1PP1PPPR/RNBQKBN1 w Qkq - 0 1",
        "rn1qkbnr/1bppppp1/7p/pp6/P7/R1N4N/1PPPPPPP/2BQKB1R w Kkq - 0 1",
        "1rbqkb1r/ppppppp1/2n2n2/7p/P7/2N4P/1PPPPPP1/1RBQKBNR w Kk h6 0 1",
        "r1bqkbnr/ppp2ppp/3p4/n3p3/2P5/1Q2P3/PP1PNPPP/RNB1KB1R w KQkq - 0 1",
        "rnb1kbnr/ppp3pp/3pp3/5pq1/3PP1P1/P7/1PP2P1P/RNBQKBNR w KQkq - 0 1",
        "rnbqk1nr/pp1pppbp/8/1Pp3p1/2P5/3P4/P3PPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkb1r/1pp1p1pp/p2p1p1n/8/5P2/N2P2P1/PPP1P2P/R1BQKBNR w KQkq - 0 1",
        "rnbqkb1r/pp1ppppp/8/8/2p1P1nP/5P2/PPPP2P1/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pp1pp1p1/7p/2p2p2/6P1/4P3/PPPP1P1P/RNBQKBNR w kq - 0 1",
        "r1bq1bnr/1ppppkpp/p1n5/5p2/P7/4P1P1/1PPP1P1P/RNBQKBNR w KQ - 0 1",
        "rnbq1bnr/1pppkpp1/p2N4/4p2p/6P1/8/PPPPPP1P/R1BQKBNR w KQ h6 0 1",
        "rnbqkb1r/pppp1pp1/4pn2/7p/1P4PP/5N2/P1PPPP2/RNBQKB1R w KQkq - 0 1",
        "1rbqkbnr/p1pppppp/1p6/8/1n2P3/2N4N/PPPPKPPP/R1BQ1B1R w k - 0 1",
        "rnbqkbnr/1pp3pp/p2p1p2/4p3/3P4/NQP5/PP2PPPP/R1B1KBNR w KQkq - 0 1",
        "rnbqkb1r/1p2pppp/p6n/2pp4/5P2/7P/PPPPP1P1/RNBQKBNR w KQkq c6 0 1",
        "rnbqkbnr/1p1pppp1/8/p1p4p/P4P2/5N2/RPPPP1PP/1NBQKB1R w Kkq c6 0 1",
        "r2qkbnr/p1pbpppp/2n5/1B1p4/P3P2P/8/1PPP1PP1/RNBQK1NR w KQkq - 0 1",
        "1nbqk1nr/1pppbppp/r7/p3p3/P2PP1P1/8/1PP2P1P/RNBQKBNR w KQk - 0 1",
        "rnbqkbnr/1p1ppNpp/p7/2p5/1P3p2/8/P1PPPPPP/RNBQKB1R w KQkq c6 0 1",
        "rnbqkb1r/3ppppp/p6n/1pp5/8/5N1P/PPPPPPP1/RNBQKB1R w KQkq b6 0 1",
        "rnbqkb1r/ppppp2p/6p1/2B2p2/6n1/1P6/P1PPPPPP/RN1QKBNR w KQkq - 0 1",
        "r1bqkbnr/pp2pppp/3p4/2pNn1B1/3P4/8/PPP1PPPP/R2QKBNR w KQkq - 0 1",
        "r1bqkbnr/p1pp2pp/n4p2/1p2p3/6P1/5P1B/PPPPP2P/RNBQ1KNR w kq b6 0 1",
        "rn1qkb1r/ppp1pp1p/6pn/3p2N1/6bP/4P3/PPPP1PP1/RNBQKB1R w KQkq - 0 1",
        "rnbq1bnr/1ppkpppp/3p4/8/p2P4/N7/PPPKPPPP/R1BQ1BNR w - - 0 1",
        "rn1qkbnr/pp2ppp1/7p/2pp4/4PPb1/1P1P4/P1P3PP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/p1pppp2/Bp6/6p1/6p1/4P3/PPPP1P1P/RNBQK1NR w KQkq g6 0 1",
        "r1bqkbnr/pp1ppppp/n7/2p5/7P/1P4PN/P1PPPP2/RNBQKB1R w KQk c6 0 1",
        "rnbqkbnr/1pppp1p1/p4p2/8/P6p/N4P2/1PPPPKPP/R1BQ1BNR w kq - 0 1",
        "rnb1kb1r/pp1p1ppp/1q3n2/2p1p3/1PP1P3/8/P2PBPPP/RNBQK1NR w KQkq e6 0 1",
        "rnb1kbr1/pp1ppppp/1q5n/2p5/5P1P/2PP4/PP2P1P1/RNBQKBNR w KQq - 0 1",
        "r2qkbnr/pp1npppp/3p4/2p5/3N1Pb1/4P3/PPPP2PP/RNBQKB1R w KQkq - 0 1",
        "rnbqkbnr/pp1p2pp/2p5/4pp2/1P5P/5N2/P1PPPPP1/RNBQKBR1 w Qkq e6 0 1",
        "rnbqkbnr/p3ppp1/3p4/1pp4p/5P1P/1PP5/P2PP1P1/RNBQKBNR w KQkq - 0 1",
        "rnbqkb1r/2ppnppp/8/pp2p3/8/1PN5/P1PPPPPP/R1BQKBNR w KQkq - 0 1",
        "rnbq1b1r/ppppp1pp/4kn2/5p2/8/3N4/PPPPPPPP/RNBQKBR1 w Q - 0 1",
        "rnbqkbnr/2p1pp1p/1p1p4/p5p1/3P1P2/P3P3/1PP3PP/RNBQKBNR w KQkq - 0 1",
        "rnbqk1nr/p1ppbpp1/1p2p2p/8/1P6/P1N4N/2PPPPPP/R1BQKB1R w KQkq - 0 1",
        "rnbqkbnr/2p1pp1p/3p4/pp4p1/N6P/P7/1PPPPPP1/R1BQKBNR w KQkq g6 0 1",
        "rn1q1bnr/pp1kpppp/2p5/3p1b2/7P/2NP4/PPP1PPP1/1RBQKBNR w K - 0 1",
        "rnbqkb1r/p1pp1p1p/1p2pn2/6p1/1P6/4P3/PBPP1PPP/RNQ1KBNR w KQkq - 0 1",
        "rnbqkbnr/p1ppppp1/6N1/7p/1p6/8/PPPPPPPP/R1BQKBNR w KQkq - 0 1",
        "rnbqk2r/pppp1pp1/4pn1p/8/4P3/b2B4/PPPPNPPP/RNBQKR2 w Qkq - 0 1",
    ];

    /// Les nœuds à la profondeur `depth`, au TOTAL sur l'échantillon élargi :
    /// les six positions du banc puis les 96 du livre.
    fn noeuds_de_l_echantillon(depth: u32, make: fn() -> Search) -> u64 {
        let limits = Limits {
            depth: Some(depth as _),
            ..Limits::default()
        };
        crate::bench::BENCH_FENS
            .iter()
            .chain(ECHANTILLON_DU_LIVRE.iter())
            .map(|fen| {
                let position = Position::from_fen(fen).unwrap();
                let mut s = make();
                s.go(&position, &limits, |_| {});
                s.nodes()
            })
            .sum()
    }

    #[test]
    #[ignore = "~5 M nœuds : critère d'acceptation, à exécuter en release"]
    fn les_extensions_singulieres_allongent_l_arbre() {
        // Sans l'extension négative, qui raccourcit l'arbre en sens inverse
        // (C47) : chaque mécanisme se juge à son propre sens. Sur 102
        // positions et non sur les six du banc, où le signe tenait de ce que
        // les réglages déplacent (J-2026-12-12-K) : sur cet échantillon, à la
        // profondeur 9, avec contre sans vaut 1,082 sur les défauts d'avant la
        // première campagne SPSA, 1,131 et 1,157 sous ses deux θ, la majorité
        // des positions dans le même sens à chaque fois (J-2026-12-12-Q).
        let (avec, sans) = (
            noeuds_de_l_echantillon(9, search_sans_neg),
            noeuds_de_l_echantillon(9, search_sans_se),
        );
        assert!(
            avec > sans,
            "les extensions singulières n'étendent rien : {avec} avec, {sans} sans, sur l'échantillon"
        );
    }

    #[test]
    #[ignore = "~10 M nœuds : critère d'acceptation, à exécuter en release"]
    fn l_extension_negative_raccourcit_l_arbre() {
        // Le coup de la table qui n'est pas seul à tenir, quand la table
        // promet la coupure, se cherche un pli plus court (C47). Sur 102
        // positions, à la profondeur 10 : avec contre sans vaut 0,941, 0,965
        // et 0,928 sur les trois jeux de réglages, quand à la 9 la marge
        // tombe à 1,5 % (J-2026-12-12-Q).
        let (avec, sans) = (
            noeuds_de_l_echantillon(10, search),
            noeuds_de_l_echantillon(10, search_sans_neg),
        );
        assert!(
            avec < sans,
            "l'extension négative ne raccourcit rien : {avec} avec, {sans} sans, sur l'échantillon"
        );
    }

    #[test]
    fn chaque_extension_change_l_arbre_du_banc() {
        // Le pendant des deux critères d'acceptation dans la suite de debug,
        // la seule que lance le balayage de mutation : à la profondeur 9, la
        // moins chère qui atteigne des nœuds de profondeur 8, où les
        // extensions s'appliquent, chacune change le compte du banc. Un
        // mécanisme débranché le laisserait égal ; son sens, ce test ne le
        // garde pas, les deux d'au-dessus si.
        let sans_neg = noeuds_du_banc(9, search_sans_neg);
        assert_ne!(
            noeuds_du_banc(9, search),
            sans_neg,
            "l'extension négative ne change rien au banc"
        );
        assert_ne!(
            sans_neg,
            noeuds_du_banc(9, search_sans_se),
            "les extensions singulières ne changent rien au banc"
        );
    }

    #[test]
    fn le_commutateur_coupe_toute_extension_negative() {
        // `search_sans_neg` repose sur lui, et avec elle
        // `l_extension_negative_raccourcit_l_arbre`, dont elle est le témoin,
        // et `les_extensions_singulieres_allongent_l_arbre`, dont elle est
        // le côté « avec » : s'il laissait passer une extension négative,
        // chacun comparerait l'arbre à un autre que celui qu'il nomme, et
        // pouvait passer quand même. Le balayage du 3 déc. 2026 laissait vivre `&&`
        // en `||` devant la condition de l'extension : le commutateur coupé,
        // elle tombait encore là où la table promet la coupure. Les deux
        // recherches sont identiques jusqu'à la première extension négative,
        // donc le témoin, qui en voit une, prouve que la recherche sans
        // atteint le nœud où elle tomberait.
        //
        // Sondé sur les six positions du banc, le 3 déc. 2026 : à la
        // profondeur 9, celle-ci et une autre seulement en voient une ; à la
        // 10, toutes. Celle-ci à la 10, la moins chère, garde un pli de marge
        // au témoin.
        let limits = Limits {
            depth: Some(10),
            ..Limits::default()
        };
        let position =
            Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8")
                .unwrap();
        let etend = |mut s: Search| {
            s.go(&position, &limits, |_| {});
            s.negative_extended
        };
        assert!(
            etend(search()),
            "témoin : l'extension négative doit servir sur cette position"
        );
        assert!(
            !etend(search_sans_neg()),
            "le commutateur coupé laisse passer une extension négative"
        );
    }

    /// Construit une recherche dont le seul élagage par compte de coups est
    /// désactivé.
    fn search_sans_lmp() -> Search {
        let mut s = search();
        s.late_move_pruning = false;
        s
    }

    #[test]
    fn le_seuil_de_compte_croit_avec_la_profondeur() {
        // Valeurs relevées sur la formule, pas recopiées d'une intention :
        // plus il reste de profondeur, plus un coup tardif a la place de se
        // révéler bon, donc plus on en examine avant de renoncer.
        assert_eq!(lmp_limit(1), LMP_BASE + 1);
        assert_eq!(lmp_limit(2), LMP_BASE + 3);
        assert_eq!(lmp_limit(3), LMP_BASE + 7);
        // Strictement croissante : sans quoi une profondeur plus grande
        // élaguerait plus tôt, ce qui est l'inverse de l'intention.
        for d in 1..LMP_MAX_DEPTH {
            assert!(
                lmp_limit(d) < lmp_limit(d + 1),
                "le seuil doit croître : {} à d={d}, {} à d={}",
                lmp_limit(d),
                lmp_limit(d + 1),
                d + 1
            );
        }
    }

    #[test]
    fn lelagage_par_compte_retire_des_noeuds() {
        // Au TOTAL sur trente-six positions de parties, ni sur une seule ni
        // sur les six du banc. Mesuré sur `main` (5 oct. 2026,
        // `tools/README.md`, n° 9, la composition) : l'élagage par compte
        // grossit l'arbre d'une position de partie sur sept, jusqu'à × 4,6,
        // et une somme sur six positions tirées au hasard bascule 2,7 % des
        // fois ; sur trente-six, moins d'une fois sur dix mille.
        let (avec, sans) = noeuds_avec_et_sans(search_sans_lmp);
        assert!(
            avec < sans,
            "l'élagage par compte ne retire rien : {avec} avec, {sans} sans, sur les positions de partie"
        );
    }

    #[test]
    fn seuls_les_coups_tranquilles_sont_elagues() {
        // Une capture n'est jamais élaguée, quel que soit le compte atteint.
        let s = search();
        assert!(!s.late_move_prune(false, false, 1, 0, 1_000, lmp_threshold(1, true)));
        // Le même appel sur un coup tranquille coupe, lui : c'est ce qui prouve
        // que le test mesure la garde et non l'absence de condition.
        assert!(s.late_move_prune(true, false, 1, 0, 1_000, lmp_threshold(1, true)));
    }

    #[test]
    fn toutes_les_captures_precedent_tous_les_coups_tranquilles() {
        // C'est l'invariant qui rend `break` licite plutôt que `continue` :
        // interrompre la boucle ne saute jamais une capture. Il repose sur
        // l'ordre des étages du sélecteur, donc il se vérifie au lieu de se
        // lire — ici sur une position, et sur toute une marche dans
        // `move_picker_tests`.
        let b = board("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4");
        let s = search();
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, None, [0; 2], NO_CONTEXT);
        let mut tranquille_vu = false;
        let mut captures = 0;
        while let Some(mv) = picker.next_move(&s, &b) {
            let quiet = captured_piece(&b, mv).is_none() && mv.promotion.is_none();
            if quiet {
                tranquille_vu = true;
            } else {
                captures += 1;
                assert!(
                    !tranquille_vu,
                    "une capture ({mv}) arrive après un coup tranquille : `break` sauterait une capture"
                );
            }
        }
        assert!(captures > 0, "la position doit offrir des captures");
        assert!(
            tranquille_vu,
            "la position doit offrir des coups tranquilles"
        );
    }

    #[test]
    fn en_echec_lelagage_par_compte_ne_coupe_jamais() {
        // Toute parade est obligatoire : compter les coups n'a aucun sens
        // quand ils sont tous forcés.
        let s = search();
        assert!(!s.late_move_prune(true, true, 1, 0, 1_000, lmp_threshold(1, true)));
        assert!(s.late_move_prune(true, false, 1, 0, 1_000, lmp_threshold(1, true)));
    }

    #[test]
    fn a_la_racine_lelagage_par_compte_ne_coupe_jamais() {
        // Il y faut un coup à jouer, pas seulement un score.
        let s = search();
        assert!(!s.late_move_prune(true, false, 0, 0, 1_000, lmp_threshold(1, true)));
        assert!(s.late_move_prune(true, false, 1, 0, 1_000, lmp_threshold(1, true)));
    }

    #[test]
    fn au_dela_de_la_profondeur_maximale_lelagage_par_compte_ne_coupe_jamais() {
        // Un coup tardif a encore la place de se révéler bon.
        let s = search();
        assert!(!s.late_move_prune(
            true,
            false,
            1,
            0,
            1_000,
            lmp_threshold(LMP_MAX_DEPTH + 1, true)
        ));
        // Et il coupe pile à la borne : sans ce second appel, le test passerait
        // aussi avec une borne posée n'importe où plus bas.
        assert!(s.late_move_prune(true, false, 1, 0, 1_000, lmp_threshold(LMP_MAX_DEPTH, true)));
    }

    #[test]
    fn contre_un_mat_subi_lelagage_par_compte_ne_coupe_jamais() {
        // La seule défense peut être un coup tranquille très mal classé.
        let s = search();
        assert!(!s.late_move_prune(true, false, 1, -MATE + 5, 1_000, lmp_threshold(1, true)));
        assert!(s.late_move_prune(
            true,
            false,
            1,
            -MATE_THRESHOLD + 1,
            1_000,
            lmp_threshold(1, true)
        ));
    }

    #[test]
    fn aucun_elagage_avant_davoir_cherche_un_coup() {
        // `best` vaut `-INFINITY` tant qu'aucun coup n'a été cherché : le nœud
        // rendrait alors `-INFINITY` sans coup, ce qui empoisonnerait la table.
        // La garde de mat couvre ce cas, et ce test est ce qui l'établit.
        let s = search();
        assert!(!s.late_move_prune(true, false, 1, -INFINITY, 1_000, lmp_threshold(1, true)));
    }

    #[test]
    fn le_compte_doit_etre_atteint_pour_elaguer() {
        // Un coup en deçà du seuil : rien n'est élagué.
        let s = search();
        let seuil = lmp_limit(1);
        assert!(!s.late_move_prune(true, false, 1, 0, seuil - 1, lmp_threshold(1, true)));
        assert!(s.late_move_prune(true, false, 1, 0, seuil, lmp_threshold(1, true)));
    }

    #[test]
    fn la_futilite_inverse_agit_dans_la_recherche() {
        // Le branchement, pas le SENS : sans l'appel de `negamax`, ou si
        // elle ne coupait jamais, l'arbre serait celui de
        // `search_sans_rfp` au nœud près.
        //
        // Ce test s'appelait `la_futilite_inverse_retire_des_noeuds` et
        // assertait `avec < sans` sur ces trente-six positions. Le sens ne
        // tient plus dans un test unitaire, mesuré sur `main` sans aucun
        // changement (7 oct. 2026, `tools/README.md`, n° 12, la
        // composition) : sur les 4 684 positions du journal du n° 9, à la
        // faite main et à froid, la futilité inverse ne retire plus que
        // 6,3 % de l'arbre — 26 % le 5 oct., et un tiers au réseau en
        // partie — et le grossit sur 670 positions ; une somme sur
        // trente-six bascule 6,5 % des fois, et il en faudrait près de
        // deux cents pour descendre sous un millième. Ce qu'elle rapporte
        // se mesure par la sonde de l'attic et par le match, pas ici.
        let (avec, sans) = noeuds_avec_et_sans(search_sans_rfp);
        assert_ne!(
            avec, sans,
            "la futilité inverse ne coupe nulle part sur les positions de partie"
        );
    }

    /// Trente-six positions de parties du moteur, tirées par une règle fixe
    /// du journal de l'écran du n° 9 — voir l'en-tête du fichier.
    fn positions_de_partie() -> Vec<Position> {
        include_str!("../tests/donnees/positions-de-partie.txt")
            .lines()
            .filter(|ligne| !ligne.is_empty() && !ligne.starts_with('#'))
            .map(|ligne| {
                let jetons: Vec<&str> = ligne.split_whitespace().collect();
                assert_eq!(jetons[0], "fen", "ligne illisible : {ligne}");
                let fin = jetons
                    .iter()
                    .position(|j| *j == "moves")
                    .unwrap_or(jetons.len());
                let mut position = Position::from_fen(&jetons[1..fin].join(" ")).unwrap();
                for coup in jetons.iter().skip(fin + 1) {
                    position.play_uci(coup).unwrap();
                }
                position
            })
            .collect()
    }

    /// Les nœuds de recherches froides à la profondeur 7, à l'évaluation
    /// faite main, avec tous les élagages puis avec la recherche que rend
    /// `sans`, sommés sur les positions de partie.
    fn noeuds_avec_et_sans(sans: fn() -> Search) -> (u64, u64) {
        let limits = Limits {
            depth: Some(7),
            ..Limits::default()
        };
        let (mut total_avec, mut total_sans) = (0, 0);
        for position in positions_de_partie() {
            let mut s = search();
            s.go(&position, &limits, |_| {});
            total_avec += s.nodes();
            let mut s = sans();
            s.go(&position, &limits, |_| {});
            total_sans += s.nodes();
        }
        (total_avec, total_sans)
    }

    #[test]
    fn en_echec_la_futilite_inverse_ne_coupe_jamais() {
        // Le score statique ment en échec : il ignore que le roi est attaqué
        // et qu'un coup est obligatoire. Position vérifiée par exécution :
        // blancs en échec par la tour h1, malgré une dame d'avance.
        let b = board("4k3/8/8/8/8/8/6Q1/4K2r w - - 0 1");
        assert!(!b.checkers().is_empty(), "la position doit être un échec");
        assert_eq!(
            search().reverse_futility_cut(&b, 1, 1, -5_000, &mut None),
            None
        );
    }

    #[test]
    fn a_la_racine_la_futilite_inverse_ne_coupe_jamais() {
        // Il y faut un coup à jouer, pas seulement un score.
        let b = board("4k3/8/8/8/8/8/6Q1/4K3 w - - 0 1");
        assert_eq!(
            search().reverse_futility_cut(&b, 1, 0, -5_000, &mut None),
            None
        );
        // Le même nœud hors racine coupe, lui : c'est ce qui prouve que le
        // test ci-dessus mesure la garde et non l'absence de condition.
        assert!(
            search()
                .reverse_futility_cut(&b, 1, 1, -5_000, &mut None)
                .is_some()
        );
    }

    #[test]
    fn autour_dun_mat_la_futilite_inverse_ne_coupe_jamais() {
        // La marge suppose que `beta` mesure du matériel ; un mat ne le fait pas.
        let b = board("4k3/8/8/8/8/8/6Q1/4K3 w - - 0 1");
        assert_eq!(
            search().reverse_futility_cut(&b, 1, 1, MATE - 5, &mut None),
            None,
            "borne de mat positive"
        );
        assert_eq!(
            search().reverse_futility_cut(&b, 1, 1, -MATE + 5, &mut None),
            None,
            "borne de mat négative"
        );
    }

    #[test]
    fn au_dela_de_sa_profondeur_la_futilite_inverse_ne_coupe_pas() {
        let b = board("4k3/8/8/8/8/8/6Q1/4K3 w - - 0 1");
        assert!(
            search()
                .reverse_futility_cut(&b, RFP_MAX_DEPTH, 1, -5_000, &mut None)
                .is_some()
        );
        assert_eq!(
            search().reverse_futility_cut(&b, RFP_MAX_DEPTH + 1, 1, -5_000, &mut None),
            None
        );
    }

    #[test]
    fn lelagage_delta_retire_des_noeuds() {
        // Le commutateur isole le seul élagage delta : les deux recherches sont
        // identiques à cela près. Comparer deux appels identiques ne prouverait
        // rien — faute déjà commise sur ce projet.
        let position = Position::from_fen(crate::bench::BENCH_FENS[1]).unwrap();
        let limits = Limits {
            depth: Some(6),
            ..Limits::default()
        };

        let mut avec = search();
        avec.go(&position, &limits, |_| {});
        let mut sans = search_sans_delta();
        sans.go(&position, &limits, |_| {});

        assert!(
            avec.nodes() < sans.nodes(),
            "l'élagage delta ne retire rien : {} nœuds avec, {} sans",
            avec.nodes(),
            sans.nodes()
        );
    }

    #[test]
    fn en_echec_aucune_capture_nest_elaguee() {
        // Toute parade est obligatoire : élaguer ferait évaluer une position
        // perdue comme tranquille, ce que la quiescence existe pour empêcher.
        // Position vérifiée par exécution : roi blanc d1 en échec par la dame
        // d5, unique capture Ta5xd5.
        let fen = "3k4/8/8/R2q4/8/8/8/3K4 w - - 0 1";
        let b = board(fen);
        assert!(!b.checkers().is_empty(), "la position doit être un échec");
        let mv = "a5d5".parse().unwrap();

        // Même avec un alpha écrasant, la garde d'échec l'emporte.
        assert!(!search().delta_prunable(&b, mv, true, stand_pat(fen), INFINITY / 2));
    }

    #[test]
    fn une_promotion_nest_jamais_elaguee() {
        // Une promotion gagne jusqu'à une dame, ce que la valeur de la pièce
        // prise ne dit pas. Position vérifiée : pion b7 prend en a8 ou c8.
        let fen = "r1r1k3/1P6/8/8/8/8/8/4K3 w - - 0 1";
        let b = board(fen);
        let sp = stand_pat(fen);
        for uci in ["b7a8q", "b7c8q"] {
            let mv = cozy_chess::util::parse_uci_move(&b, uci).unwrap();
            assert!(mv.promotion.is_some(), "{uci} doit être une promotion");
            assert!(
                !search().delta_prunable(&b, mv, false, sp, INFINITY / 2),
                "{uci} a été élaguée"
            );
        }
    }

    #[test]
    fn autour_dun_score_de_mat_rien_nest_elague() {
        // L'arithmétique de la marge suppose qu'alpha mesure du matériel.
        // Un score de mat ne mesure plus cela.
        let fen = "4k3/p7/8/8/8/8/6Q1/R3K3 w - - 0 1";
        let b = board(fen);
        let mv = "a1a7".parse().unwrap();
        assert!(!search().delta_prunable(&b, mv, false, stand_pat(fen), MATE - 5));
    }

    #[test]
    fn une_capture_trop_petite_pour_rattraper_est_elaguee() {
        // Le cas nominal : prendre un pion ne comble pas un retard écrasant.
        // Position vérifiée par exécution, unique capture Ta1xa7.
        let fen = "4k3/p7/8/8/8/8/6Q1/R3K3 w - - 0 1";
        let b = board(fen);
        let mv = "a1a7".parse().unwrap();
        let sp = stand_pat(fen);
        // Un alpha hors de portée d'un pion plus la marge.
        assert!(search().delta_prunable(&b, mv, false, sp, sp + 2_000));
        // Un alpha atteignable ne déclenche rien.
        assert!(!search().delta_prunable(&b, mv, false, sp, sp - 100));
    }

    #[test]
    fn la_quiescence_refuse_une_capture_perdante() {
        // Dd2 peut prendre le pion d5, mais c6 reprend : la dame est perdue.
        // Sans quiescence, une recherche à profondeur 1 croirait gagner un pion.
        let coup = best("4k3/8/2p5/3p4/8/8/3Q4/4K3 w - - 0 1", 1);
        assert_ne!(
            coup, "d2d5",
            "la dame ne doit pas se jeter sur un pion défendu"
        );
    }

    #[test]
    fn la_recherche_est_deterministe() {
        let fen = "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 0 1";
        // socle: voulu — déterminisme : à un fil, deux recherches identiques rendent le même coup.
        assert_eq!(best(fen, 4), best(fen, 4));

        // Et AU NŒUD PRÈS (`AGENTS.md`) : un hasard non seedé glissé dans la
        // note des tranquilles change le coup une fois sur deux, le compte de
        // nœuds à chaque fois (T-0185). Deux moteurs neufs suivent la même
        // suite de positions sans rien vider : la table et les historiques
        // restent égaux eux aussi.
        let (mut un, mut autre) = (search(), search());
        let banc = crate::bench::BENCH_FENS;
        for fen in [fen, banc[0], banc[2], banc[5]] {
            let position = Position::from_fen(fen).unwrap();
            let limits = Limits {
                depth: Some(5),
                ..Limits::default()
            };
            let cherche = |moteur: &mut Search| {
                let mut dernier = None;
                let coup = moteur.go(&position, &limits, |info| dernier = Some(info.score));
                (coup, dernier, moteur.nodes())
            };
            assert_eq!(cherche(&mut un), cherche(&mut autre), "sur {fen}");
        }
    }

    #[test]
    fn une_position_matee_ne_rend_aucun_coup() {
        let position = Position::from_fen(
            "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4",
        )
        .unwrap();
        assert!(search().go(&position, &Limits::default(), |_| {}).is_none());
    }

    /// La variante principale se joue coup après coup depuis la racine.
    ///
    /// **Sur un échantillon, pas sur une position.** Jusqu'au 24 sept. 2026,
    /// ce test ne cherchait que la première position ci-dessous, et il a
    /// cessé de voir un enfant de quiescence posé au ply de son parent
    /// (`ply + 1` changé en `ply`) : la PV y est corrompue, mais la
    /// génération par étapes (A18) a changé l'arbre de cette position-là, et
    /// sa PV finale ne passait plus par la quiescence fautive. Le balayage de
    /// mutation qui a suivi la fusion l'a rendu survivant. Une propriété
    /// générale assertée sur UNE position passe par chance (`AGENTS.md`).
    ///
    /// Une seule recherche pour tout l'échantillon : la table reste chaude
    /// d'une position à l'autre, comme en partie, et le test coûte 0,4 s en
    /// debug au lieu de 2 s — une table neuve par position se paie en
    /// remplissage de mémoire.
    #[test]
    fn la_variante_principale_est_legale_depuis_la_racine() {
        fn verifier(recherche: &mut Search, position: &Position, profondeur: u32) {
            let mut pv = Vec::new();
            recherche.go(
                position,
                &Limits {
                    depth: Some(profondeur),
                    ..Limits::default()
                },
                |info| pv.clone_from(&info.pv),
            );
            assert!(!pv.is_empty(), "la variante ne doit pas être vide");
            let mut b = position.board().clone();
            for mv in pv {
                assert!(
                    b.is_legal(mv),
                    "coup illégal dans la variante : {mv} sur {}",
                    position.board()
                );
                b.play_unchecked(mv);
            }
        }

        let position =
            Position::from_fen("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 0 1")
                .unwrap();
        let mut recherche = search();
        verifier(&mut recherche, &position, 5);

        let mut plis = 0u32;
        let mut vues = 0u32;
        marche(10, 60, |board| {
            plis += 1;
            if plis.is_multiple_of(15) {
                verifier(&mut recherche, &Position::from_board(board.clone()), 3);
                vues += 1;
            }
        });
        // Un test qui n'a rien regardé passe aussi. Le compte le dit.
        assert!(vues >= 30, "échantillon trop maigre : {vues} positions");
    }

    #[test]
    fn le_budget_de_temps_est_respecte() {
        let position = Position::startpos();
        let limits = Limits {
            movetime: Some(120),
            ..Limits::default()
        };
        // La recherche se construit AVANT le chronomètre : allouer la table
        // par défaut coûte ~0,3 s en debug, et sous la charge d'une suite
        // parallèle, assez pour faire tomber le test sans que la recherche
        // ait dépassé quoi que ce soit (14 oct. 2026).
        let mut recherche = search();
        let at = Instant::now();
        assert!(recherche.go(&position, &limits, |_| {}).is_some());
        let elapsed = at.elapsed();
        assert!(
            elapsed < Duration::from_millis(900),
            "dépassement du budget : {elapsed:?}"
        );
    }

    #[test]
    fn le_budget_de_noeuds_est_respecte() {
        // `go nodes` était analysé par la couche UCI et ignoré par la
        // recherche jusqu'au 14 sept. 2026 : le moteur cherchait jusqu'à sa
        // limite de temps ou de profondeur. Sans ce budget, pas de match à
        // nœuds fixes — donc pas de mesure sans bruit d'horloge.
        for budget in [1, 1_000, 50_000] {
            let limits = Limits {
                nodes: Some(budget),
                ..Limits::default()
            };
            let mut s = search();
            let best = s.go(&Position::startpos(), &limits, |_| {});
            assert!(best.is_some(), "un coup légal est dû même à {budget} nœuds");
            assert!(
                s.nodes() <= budget,
                "budget {budget} dépassé : {} nœuds",
                s.nodes()
            );
        }
    }

    #[test]
    fn un_budget_de_noeuds_rend_un_coup_legal() {
        // À un seul nœud, aucune itération ne s'achève : le coup vient du
        // filet de sécurité, et il doit rester légal.
        let limits = Limits {
            nodes: Some(1),
            ..Limits::default()
        };
        let position = Position::startpos();
        let best = search().go(&position, &limits, |_| {}).unwrap();
        assert!(position.board().is_legal(best));
    }

    #[test]
    fn un_budget_large_ne_bride_pas_la_profondeur_demandee() {
        // La garde ne doit pas se déclencher quand le budget est hors de
        // portée : sinon elle raccourcirait toutes les recherches.
        let limits = Limits {
            depth: Some(6),
            nodes: Some(u64::MAX),
            ..Limits::default()
        };
        let mut avec = search();
        avec.go(&Position::startpos(), &limits, |_| {});

        let mut sans = search();
        sans.go(
            &Position::startpos(),
            &Limits {
                depth: Some(6),
                ..Limits::default()
            },
            |_| {},
        );
        assert_eq!(avec.nodes(), sans.nodes());
    }

    #[test]
    fn une_ardoise_perdue_se_reconstruit() {
        // Seule une panique peut laisser l'ardoise hors de `Search`. La
        // simuler ici vérifie que la recherche suivante repart entière, au
        // lieu de rendre le score statique à chaque nœud sans rien signaler.
        let mut s = search();
        s.scratch = Vec::new();
        let limits = Limits {
            depth: Some(5),
            ..Limits::default()
        };
        assert!(s.go(&Position::startpos(), &limits, |_| {}).is_some());
        assert_eq!(s.scratch.len(), MAX_PLY);

        // Et le résultat est celui d'une recherche normale, pas d'une recherche
        // amputée : même nombre de nœuds qu'une recherche jamais abîmée.
        let mut neuve = search();
        neuve.go(&Position::startpos(), &limits, |_| {});
        assert_eq!(s.nodes(), neuve.nodes());
    }

    // ---- Ponder ----
    //
    // Chaque test lance la recherche dans un fil et ne regarde que ce que
    // l'interface verrait : QUAND le coup revient. Les marges sont larges —
    // plusieurs centaines de millisecondes — parce qu'un test de temps serré
    // tombe sur une machine chargée sans que le code ait changé.

    /// Lance `go` sur son propre fil, drapeau de ponder branché et levé.
    fn pondere(
        position: Position,
        limites: Limits,
    ) -> (
        Arc<AtomicBool>,
        Arc<AtomicBool>,
        std::thread::JoinHandle<Option<Move>>,
    ) {
        let stop = Arc::new(AtomicBool::new(false));
        let ponder = Arc::new(AtomicBool::new(true));
        let mut s = Search::new(Arc::clone(&stop));
        s.set_ponder_flag(Arc::clone(&ponder));
        let fil = std::thread::spawn(move || s.go(&position, &limites, |_| {}));
        (stop, ponder, fil)
    }

    fn attend_la_fin(fil: &std::thread::JoinHandle<Option<Move>>, limite: Duration) -> bool {
        let debut = Instant::now();
        while !fil.is_finished() && debut.elapsed() < limite {
            std::thread::sleep(Duration::from_millis(2));
        }
        fil.is_finished()
    }

    #[test]
    fn une_recherche_finie_pendant_le_ponder_attend_ponderhit() {
        // Profondeur 1 : la recherche est finie en une milliseconde. Elle ne
        // doit pas rendre son coup pour autant — l'interface n'attend
        // `bestmove` qu'après `ponderhit` ou `stop`.
        let limites = Limits {
            ponder: true,
            depth: Some(1),
            ..Limits::default()
        };
        let (_stop, ponder, fil) = pondere(Position::startpos(), limites);
        std::thread::sleep(Duration::from_millis(150));
        assert!(!fil.is_finished(), "aucun coup avant ponderhit");
        ponder.store(false, Ordering::Relaxed);
        assert!(
            attend_la_fin(&fil, Duration::from_secs(5)),
            "ponderhit libère le coup"
        );
        assert!(fil.join().unwrap().is_some());
    }

    #[test]
    fn en_ponder_lecheance_ne_court_pas() {
        // Budget d'une milliseconde : sans ponder, la recherche serait rendue
        // depuis longtemps. En ponder, c'est le temps de l'adversaire — elle
        // doit continuer d'APPROFONDIR.
        //
        // « Le fil n'a pas fini » ne suffit pas à le prouver : une recherche
        // qui s'arrêterait à l'échéance puis ATTENDRAIT ponderhit ne finirait
        // pas non plus. Et comparer sa profondeur à celle d'une recherche
        // ordinaire au même budget ne suffit pas davantage — éprouvé par
        // mutation : la recherche ordinaire s'arrête à l'échéance DOUCE,
        // vérifiée à chaque fin d'itération, quand la dure ne se vérifie que
        // tous les `CHECK_INTERVAL` nœuds ; le mutant allait donc plus loin que
        // la référence. La grandeur qui tranche est l'instant où la dernière
        // itération S'ACHÈVE : sous le mutant, plus rien ne s'achève après
        // quelques millisecondes.
        let achevee_a = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let vue = Arc::clone(&achevee_a);
        let stop = Arc::new(AtomicBool::new(false));
        let ponder = Arc::new(AtomicBool::new(true));
        let mut s = Search::new(Arc::clone(&stop));
        s.set_ponder_flag(Arc::clone(&ponder));
        let limites = Limits {
            ponder: true,
            movetime: Some(1),
            ..Limits::default()
        };
        let fil = std::thread::spawn(move || {
            s.go(&Position::startpos(), &limites, |info| {
                vue.store(info.time_ms, Ordering::Relaxed);
            })
        });
        std::thread::sleep(Duration::from_millis(400));
        assert!(!fil.is_finished(), "l'échéance ne vaut pas en ponder");
        assert!(
            achevee_a.load(Ordering::Relaxed) >= 50,
            "en 400 ms de ponder, une itération doit s'achever bien après \
             l'échéance d'une milliseconde — la dernière s'est achevée à {} ms",
            achevee_a.load(Ordering::Relaxed)
        );
        // Après ponderhit, l'échéance posée au `go ponder` est dépassée
        // depuis longtemps : le temps de ponder compte comme déjà dépensé,
        // et le coup part aussitôt.
        ponder.store(false, Ordering::Relaxed);
        assert!(
            attend_la_fin(&fil, Duration::from_millis(1_000)),
            "un ponder plus long que le budget fait jouer aussitôt"
        );
        assert!(fil.join().unwrap().is_some());
    }

    #[test]
    fn un_ponderhit_precoce_laisse_chercher_jusqua_lecheance() {
        // Le pendant du test précédent : si ponderhit arrive tôt, la recherche
        // ne s'arrête pas là — elle va jusqu'à l'échéance du `go ponder`.
        // Sans ce test, un code qui jouerait dès ponderhit passerait.
        let limites = Limits {
            ponder: true,
            movetime: Some(1_500),
            ..Limits::default()
        };
        let (_stop, ponder, fil) = pondere(Position::startpos(), limites);
        std::thread::sleep(Duration::from_millis(50));
        ponder.store(false, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(400));
        assert!(!fil.is_finished(), "ponderhit n'est pas un stop");
        assert!(attend_la_fin(&fil, Duration::from_secs(10)));
    }

    #[test]
    fn stop_pendant_le_ponder_rend_un_coup_tout_de_suite() {
        let limites = Limits {
            ponder: true,
            ..Limits::default()
        };
        let (stop, _ponder, fil) = pondere(Position::startpos(), limites);
        std::thread::sleep(Duration::from_millis(100));
        stop.store(true, Ordering::Relaxed);
        assert!(attend_la_fin(&fil, Duration::from_millis(1_000)));
        assert!(fil.join().unwrap().is_some(), "l'interface attend un coup");
    }

    #[test]
    fn le_pari_est_le_deuxieme_coup_de_la_variante_puis_celui_de_la_table() {
        let b = Board::default();
        let mut s = search();
        let limites = Limits {
            depth: Some(6),
            ..Limits::default()
        };
        let meilleur = s.go(&Position::startpos(), &limites, |_| {}).unwrap();
        let variante = s.last_pv.clone();
        assert!(
            variante.len() >= 2,
            "à la profondeur 6, la variante a un pari"
        );
        assert_eq!(variante[0], meilleur);
        assert_eq!(
            s.ponder_move(&b, meilleur),
            Some(variante[1]),
            "le pari est le deuxième coup de la dernière variante achevée"
        );

        // Variante réduite à un coup : le pari vient de la table, et il est
        // légal sur la position d'après — jamais un coup de la racine.
        s.last_pv.truncate(1);
        let mut apres = b.clone();
        apres.play_unchecked(meilleur);
        let pari = s.ponder_move(&b, meilleur);
        assert!(pari.is_some(), "la table connaît la réponse");
        assert!(apres.is_legal(pari.unwrap()));

        // Un « meilleur coup » illégal ne produit aucun pari.
        let illegal = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let mut noirs = b.clone();
        noirs.play_unchecked(illegal);
        assert_eq!(s.ponder_move(&noirs, illegal), None);
    }

    #[test]
    fn le_pari_ne_vient_que_dune_variante_qui_commence_par_le_coup_joue() {
        // Le test voisin ne sépare pas les deux sources du pari : après une
        // vraie recherche, la variante et la table proposent le même coup, et
        // trois mutants de la garde `*first == best` survivaient au balayage
        // du 23 sept. 2026. Table vide ici, donc seule la variante peut parier.
        let b = Board::default();
        let mut s = search();
        let e4 = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let d4 = cozy_chess::util::parse_uci_move(&b, "d2d4").unwrap();
        let mut apres = b.clone();
        apres.play_unchecked(e4);
        let e5 = cozy_chess::util::parse_uci_move(&apres, "e7e5").unwrap();

        s.last_pv = vec![e4, e5];
        assert_eq!(
            s.ponder_move(&b, e4),
            Some(e5),
            "une variante qui commence par le coup joué donne son deuxième coup"
        );

        // `e7e5` répond aussi bien à `d2d4` : sans la garde, il passerait le
        // contrôle de légalité et partirait comme pari d'un autre coup.
        s.last_pv = vec![d4, e5];
        assert_eq!(
            s.ponder_move(&b, e4),
            None,
            "la variante d'un autre coup ne parie pas pour celui-ci"
        );
    }

    #[test]
    fn go_infinite_sarrete_sur_le_drapeau() {
        let stop = Arc::new(AtomicBool::new(false));
        let mut s = Search::new(Arc::clone(&stop));
        let flag = Arc::clone(&stop);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            flag.store(true, Ordering::Relaxed);
        });
        let limits = Limits {
            infinite: true,
            depth: Some(4),
            ..Limits::default()
        };
        assert!(s.go(&Position::startpos(), &limits, |_| {}).is_some());
        assert!(stop.load(Ordering::Relaxed));
    }

    #[test]
    fn la_conversion_des_scores_de_mat_est_correcte() {
        assert_eq!(Score::from_internal(0), Score::Cp(0));
        assert_eq!(Score::from_internal(-45), Score::Cp(-45));
        assert_eq!(Score::from_internal(MATE - 1), Score::Mate(1));
        assert_eq!(Score::from_internal(MATE - 2), Score::Mate(1));
        assert_eq!(Score::from_internal(MATE - 3), Score::Mate(2));
        assert_eq!(Score::from_internal(-(MATE - 3)), Score::Mate(-2));
    }

    #[test]
    fn le_coup_de_la_table_passe_devant_tous_les_autres() {
        // Même un coup tranquille, et même devant une capture : c'est le
        // meilleur coup connu de cette position.
        let b = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
        let tranquille = cozy_chess::util::parse_uci_move(&b, "a2a3").unwrap();
        let prise = cozy_chess::util::parse_uci_move(&b, "e4d5").unwrap();
        let s = search();
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, Some(tranquille), [0; 2], NO_CONTEXT);
        assert_eq!(picker.next_move(&s, &b), Some(tranquille));
        assert_eq!(picker.next_move(&s, &b), Some(prise));
    }

    #[test]
    fn un_killer_passe_devant_un_coup_tranquille_ordinaire() {
        let b = Board::default();
        let killer = cozy_chess::util::parse_uci_move(&b, "a2a3").unwrap();
        let autre = cozy_chess::util::parse_uci_move(&b, "h2h3").unwrap();
        let mut s = search();
        s.remember_quiet(&b, killer, 3, 4, NO_CONTEXT);
        // Dans la quiescence en échec, par la note…
        assert!(s.score_move(&b, killer, 3) > s.score_move(&b, autre, 3));
        // … mais pas à un autre ply : les killers sont propres à leur
        // profondeur. L'historique, lui, est commun à tous les plies ; on le
        // remet à zéro pour ne comparer que le killer.
        s.histories.butterfly.fill(0);
        assert_eq!(s.score_move(&b, killer, 5), s.score_move(&b, autre, 5));
        // Dans `negamax`, par l'étage des killers, qui passe devant tous les
        // tranquilles — y compris ceux dont l'historique est meilleur.
        s.histories.butterfly[autre.from as usize * 64 + autre.to as usize] = BUTTERFLY_CAP;
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, None, s.killers[3], NO_CONTEXT);
        assert_eq!(picker.next_move(&s, &b), Some(killer));
        assert_eq!(picker.next_move(&s, &b), Some(autre));
    }

    #[test]
    fn l_index_de_continuation_distingue_la_piece_sa_couleur_et_sa_case() {
        // Douze pièces colorées sur soixante-quatre cases : autant d'index
        // distincts, tous sous `PIECE_TO`.
        let mut vus = std::collections::HashSet::new();
        for side in Color::ALL {
            for piece in Piece::ALL {
                for to in Square::ALL {
                    let index = piece_to_index(side, piece, to);
                    assert!(
                        index < PIECE_TO,
                        "{side:?} {piece:?} {to:?} hors de la table"
                    );
                    vus.insert(index);
                }
            }
        }
        assert_eq!(
            vus.len(),
            PIECE_TO,
            "deux coups différents partagent un index"
        );
        // `piece_to` lit la pièce qui bouge sur sa case de départ, du camp
        // au trait.
        let b = Board::default();
        let cavalier = cozy_chess::util::parse_uci_move(&b, "g1f3").unwrap();
        assert_eq!(
            piece_to(&b, cavalier),
            piece_to_index(Color::White, Piece::Knight, Square::F3)
        );
        let noirs = board("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
        let fou = cozy_chess::util::parse_uci_move(&noirs, "e7e5").unwrap();
        assert_eq!(
            piece_to(&noirs, fou),
            piece_to_index(Color::Black, Piece::Pawn, Square::E5)
        );
    }

    #[test]
    fn une_coupure_tranquille_nourrit_la_continuation_de_ses_deux_contextes() {
        let b = Board::default();
        let coup = cozy_chess::util::parse_uci_move(&b, "g1f3").unwrap();
        let cible = piece_to(&b, coup);
        let (adverse, notre) = (5, 77);
        let mut s = search();
        s.remember_quiet(&b, coup, 2, 3, [Some(adverse), Some(notre)]);
        // Le bonus de la profondeur 3, dans chacun des deux contextes…
        let bonus = history_bonus(3);
        assert_eq!(s.histories.continuation[adverse * PIECE_TO + cible], bonus);
        assert_eq!(s.histories.continuation[notre * PIECE_TO + cible], bonus);
        // … et nulle part ailleurs : ni pour un autre contexte, ni pour un
        // autre coup de ces contextes.
        assert_eq!(
            s.histories.continuation.iter().filter(|&&v| v != 0).count(),
            2
        );
        // Sans contexte — la racine, l'enfant d'un coup nul —, rien.
        let mut t = search();
        t.remember_quiet(&b, coup, 2, 3, NO_CONTEXT);
        assert!(t.histories.continuation.iter().all(|&v| v == 0));
    }

    #[test]
    fn le_malus_punit_les_tranquilles_essayes_et_reste_borne() {
        let b = Board::default();
        let coup = |uci: &str| cozy_chess::util::parse_uci_move(&b, uci).unwrap();
        let (e4, d4, f3) = (coup("e2e4"), coup("d2d4"), coup("g1f3"));
        let papillon = |mv: Move| mv.from as usize * 64 + mv.to as usize;
        let (adverse, notre) = (5, 9);
        let mut s = search();
        s.punish_quiets(&b, &[e4, d4], 3, [Some(adverse), Some(notre)]);
        // Le malus de la profondeur 3, 77 % de son bonus, 612, au papillon et
        // sous chacun des deux contextes, par coup essayé…
        let malus = -471;
        for mv in [e4, d4] {
            let cible = piece_to(&b, mv);
            assert_eq!(s.histories.butterfly[papillon(mv)], malus);
            assert_eq!(s.histories.continuation[adverse * PIECE_TO + cible], malus);
            assert_eq!(s.histories.continuation[notre * PIECE_TO + cible], malus);
        }
        // … et à eux seuls : le coup qui n'a pas été essayé n'y perd rien.
        assert_eq!(s.histories.butterfly[papillon(f3)], 0);
        assert_eq!(s.histories.butterfly.iter().filter(|&&v| v != 0).count(), 2);
        assert_eq!(
            s.histories.continuation.iter().filter(|&&v| v != 0).count(),
            4
        );

        // À la borne, le malus n'enfonce plus rien — et ne touche à aucune
        // autre note : la gravité remplace la division de toute la table.
        let temoin = 300;
        let entree = adverse * PIECE_TO + piece_to(&b, e4);
        let mut t = search();
        t.histories.butterfly[papillon(e4)] = -BUTTERFLY_CAP;
        t.histories.butterfly[papillon(f3)] = 1000;
        t.histories.continuation[entree] = -CONTINUATION_CAP;
        t.histories.continuation[temoin] = 1000;
        t.punish_quiets(&b, &[e4], 20, [Some(adverse), None]);
        assert_eq!(t.histories.butterfly[papillon(e4)], -BUTTERFLY_CAP);
        // La base amortie compte aussi la moitié du papillon : la note remonte.
        assert_eq!(t.histories.continuation[entree], -29_805);
        assert_eq!(
            t.histories.butterfly[papillon(f3)],
            1000,
            "le reste du papillon"
        );
        assert_eq!(
            t.histories.continuation[temoin], 1000,
            "le reste de la continuation"
        );
    }

    #[test]
    fn le_papillon_separe_les_camps_et_les_cases_attaquees() {
        // Huit tables disjointes, dont la dernière case est la dernière du
        // papillon, et un coup ne lit que la sienne.
        let mv: Move = "h8h8".parse().unwrap();
        let toutes = BitBoard::FULL;
        assert_eq!(
            butterfly_index(Color::Black, toutes, mv),
            BUTTERFLY_SIZE - 1
        );
        let mv: Move = "b1c3".parse().unwrap();
        let (depart, arrivee) = (mv.from.bitboard(), mv.to.bitboard());
        let mut vus = std::collections::HashSet::new();
        for side in Color::ALL {
            for attacked in [BitBoard::EMPTY, depart, arrivee, depart | arrivee] {
                let index = butterfly_index(side, attacked, mv);
                assert_eq!(index % (64 * 64), mv.from as usize * 64 + mv.to as usize);
                assert_eq!(
                    index,
                    butterfly_index(side, attacked | Square::E5.bitboard(), mv),
                    "une autre case attaquée n'y change rien"
                );
                vus.insert(index);
            }
        }
        assert_eq!(vus.len(), 8, "deux situations partagent une note");
    }

    #[test]
    fn la_continuation_amortit_la_base_qu_on_lui_donne() {
        let cap = i32::from(CONTINUATION_CAP);
        // Sa propre note pour base rend la gravité d'une note sur elle-même.
        let (mut b, mut c) = (9_000i16, 9_000i16);
        learn(&mut b, 1_000, CONTINUATION_CAP);
        learn_continuation(&mut c, 1_000, 9_000);
        assert_eq!(c, b);
        // Une somme deux fois plus grande amortit deux fois plus, dans les deux
        // sens du bonus.
        let mut d = 9_000i16;
        learn_continuation(&mut d, 1_000, 18_000);
        assert_eq!(i32::from(d), 9_000 + 1_000 - 18_000 * 1_000 / cap);
        let mut e = 9_000i16;
        learn_continuation(&mut e, -1_000, 18_000);
        assert_eq!(i32::from(e), 9_000 - 1_000 - 18_000 * 1_000 / cap);
        // Une base de l'autre signe pousse la note : elle s'arrête au plafond.
        let mut f = CONTINUATION_CAP;
        learn_continuation(&mut f, 1_000, -60_000);
        assert_eq!(f, CONTINUATION_CAP);
        let mut g = -CONTINUATION_CAP;
        learn_continuation(&mut g, -1_000, 60_000);
        assert_eq!(g, -CONTINUATION_CAP);
    }

    #[test]
    fn la_base_de_la_continuation_compte_la_moitie_du_papillon() {
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let e4: Move = "e2e4".parse().unwrap();
        let target = piece_to(&b, e4);
        let mut s = search();
        let papillon = butterfly_index(Color::White, attacked_squares(&b), e4);
        s.histories.butterfly[papillon] = 600;
        s.histories.continuation[7 * PIECE_TO + target] = 5_000;
        s.histories.continuation[8 * PIECE_TO + target] = -1_000;
        let context = [Some(7), Some(8)];
        assert_eq!(s.continuation_base(papillon, target, context), 4_300);
        assert_eq!(s.continuation_base(papillon, target, NO_CONTEXT), 300);
    }

    #[test]
    fn la_phase_vaut_cent_au_depart_et_zero_entre_deux_rois() {
        assert_eq!(material_phase(&Board::default()), 100);
        assert_eq!(material_phase(&board("4k3/8/8/8/8/8/8/4K3 w - - 0 1")), 0);
        assert_eq!(
            material_phase(&board("4k3/p7/8/8/8/8/8/QRBNK3 w - - 0 1")),
            25
        );
    }

    #[test]
    fn l_evaluation_du_reseau_passe_par_l_echelle_materielle() {
        // Une tour et un pion contre rien : sept points de phase sur cent.
        let b = board("4k3/8/8/8/8/8/4P3/R3K3 w - - 0 1");
        let network = crate::nnue::embedded().unwrap();
        let accumulators = network.refresh(&b);
        let brut = network.evaluate(&accumulators, &b);
        assert!(brut > 300, "{brut} : trop peu pour voir l'échelle");
        assert_eq!(material_phase(&b), 7);
        assert_eq!(network_eval(&network, &accumulators, &b), brut * 237 / 330);
    }

    #[test]
    fn l_echelle_materielle_laisse_le_depart_et_tasse_les_finales() {
        assert_eq!(
            material_scaled(330, 100, 230),
            330,
            "au départ, rien ne change"
        );
        assert_eq!(material_scaled(330, 0, 230), 230);
        assert_eq!(
            material_scaled(-330, 0, 230),
            -230,
            "les deux camps de même"
        );
    }

    #[test]
    fn une_piece_ne_fuit_que_ce_qui_vaut_moins_qu_elle() {
        // Le pion noir d5 attaque c4 et e4, le cavalier noir f6 aussi e4 et g4.
        let b = board("4k3/8/5n2/3p4/2N3R1/8/8/3QK3 w - - 0 1");
        let moindre = lesser_attacks(&b);
        let note = |piece: Piece, uci: &str| {
            let mv: Move = uci.parse().unwrap();
            escape(moindre[piece as usize], piece, mv.from, mv.to)
        };
        assert_eq!(note(Piece::Knight, "c4e3"), 781, "fuit le pion");
        assert_eq!(note(Piece::Knight, "c4d2"), 781);
        assert_eq!(note(Piece::Rook, "g4g3"), 1_276, "fuit le cavalier");
        assert_eq!(note(Piece::Rook, "g4e4"), 0, "attaquée avant et après");
        assert_eq!(note(Piece::Queen, "d1g1"), 0, "ni avant ni après");
        assert_eq!(note(Piece::Queen, "d1e2"), 0);
        assert_eq!(note(Piece::Queen, "d1d5"), -2_538, "le cavalier tient d5");
        assert_eq!(note(Piece::Pawn, "e2e4"), 0, "le pion ne fuit rien");
    }

    #[test]
    fn un_relevement_d_alpha_abaisse_la_suite() {
        assert_eq!(depth_after_raise(3, 0), 3);
        assert_eq!(depth_after_raise(4, 0), 2);
        assert_eq!(depth_after_raise(11, 0), 9);
        assert_eq!(depth_after_raise(12, 0), 12);
        // Un mat, trouvé ou subi, garde sa profondeur.
        assert_eq!(depth_after_raise(8, MATE_THRESHOLD - 1), 6);
        assert_eq!(depth_after_raise(8, MATE_THRESHOLD), 8);
        assert_eq!(depth_after_raise(8, 1 - MATE_THRESHOLD), 6);
        assert_eq!(depth_after_raise(8, -MATE_THRESHOLD), 8);
    }

    #[test]
    fn les_cases_attaquees_sont_celles_ou_l_adversaire_prendrait() {
        // L'oracle : la géométrie de chaque pièce adverse, sans table
        // d'attaque. Un clou ne compte pas, et une pièce défend les siennes.
        let mut attaquees = 0;
        marche(10, 120, |b| {
            let set = attacked_squares(b);
            let avant = if b.side_to_move() == Color::White {
                -1
            } else {
                1
            };
            for case in Square::ALL {
                let attendu = b.colors(!b.side_to_move()).into_iter().any(|de| {
                    let entre = cozy_chess::get_between_rays(de, case) & b.occupied();
                    let dx = case.file() as i32 - de.file() as i32;
                    let dy = case.rank() as i32 - de.rank() as i32;
                    let droit = (dx == 0) != (dy == 0) && entre.is_empty();
                    let diagonal = dx != 0 && dx.abs() == dy.abs() && entre.is_empty();
                    match b.piece_on(de).unwrap() {
                        Piece::Pawn => dx.abs() == 1 && dy == avant,
                        Piece::Knight => dx.abs() * dy.abs() == 2,
                        Piece::Bishop => diagonal,
                        Piece::Rook => droit,
                        Piece::Queen => droit || diagonal,
                        Piece::King => dx.abs().max(dy.abs()) == 1,
                    }
                });
                assert_eq!(set.has(case), attendu, "{case} dans {b}");
                attaquees += usize::from(attendu);
            }
        });
        assert!(attaquees > 10_000, "{attaquees}");
    }

    #[test]
    fn l_historique_de_pions_ne_change_que_l_ordre_et_sa_structure() {
        let b = Board::default();
        let coup = |uci: &str| cozy_chess::util::parse_uci_move(&b, uci).unwrap();
        let (e4, a3) = (coup("e2e4"), coup("a2a3"));
        let mut s = search();
        s.remember_quiet(&b, e4, 3, 5, NO_CONTEXT);
        s.punish_quiets(&b, &[a3], 5, NO_CONTEXT);
        // Le papillon oublié, il ne reste que la note de la structure.
        s.histories.butterfly.fill(0);
        let notes = |s: &Search, b: &Board| {
            let mut slate = Slate::BLANK;
            let len = s.quiet_keys(b, &[], &mut slate.keys, NO_CONTEXT, attacked_squares(b));
            let note = |mv: Move| {
                let cle = slate.keys[..len].iter().find(|&&key| key_move(key) == mv);
                (cle.unwrap() >> 12) - QUIET_NOTE_BIAS
            };
            [note(e4), note(a3)]
        };
        let bonus = i32::from(history_bonus(5));
        let malus = i32::from(history_malus(5, MALUS_PERCENT));
        assert_eq!(
            notes(&s, &b),
            [PAWN_HISTORY_WEIGHT * bonus, -PAWN_HISTORY_WEIGHT * malus]
        );
        assert_eq!(s.histories.pawn.iter().filter(|&&v| v != 0).count(), 2);
        // La LMR ne la lit pas.
        let papillon = butterfly_index(Color::White, attacked_squares(&b), e4);
        assert_eq!(s.quiet_score(papillon, piece_to(&b, e4), NO_CONTEXT), 0);
        // Le pion c4 change la structure : les mêmes coups n'y savent plus rien.
        let autre = board("rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(notes(&s, &autre), [0, 0]);
        // Un cavalier de plus en jeu, non.
        let cavalier = board("rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 0 1");
        assert_eq!(notes(&s, &cavalier)[1], notes(&s, &b)[1]);
        // `ucinewgame` l'oublie.
        s.clear_table();
        assert!(s.histories.pawn.iter().all(|&v| v == 0));
    }

    #[test]
    fn une_recherche_punit_des_tranquilles() {
        // Le branchement : sans l'appel du nœud qui coupe, aucune note ne
        // serait jamais négative — l'historique ne recevait que des bonus.
        let limits = Limits {
            depth: Some(6),
            ..Limits::default()
        };
        let mut s = search();
        s.go(&Position::startpos(), &limits, |_| {});
        assert!(
            s.histories.butterfly.iter().any(|&v| v < 0),
            "aucun tranquille puni"
        );
        assert!(
            s.histories.continuation.iter().any(|&v| v < 0),
            "aucune continuation punie"
        );
    }

    #[test]
    fn la_gravite_borne_chaque_note_sans_toucher_aux_autres() {
        let b = Board::default();
        let coup = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let cible = piece_to(&b, coup);
        let papillon = coup.from as usize * 64 + coup.to as usize;
        let temoin = 300;
        // À la borne, un bonus ne la passe pas, dans les deux tables et les
        // deux contextes ; les autres notes n'en savent rien. La continuation
        // amortit la somme de ses notes et la moitié du papillon : deux notes à
        // la borne en redescendent.
        let mut s = search();
        s.histories.butterfly[papillon] = BUTTERFLY_CAP;
        s.histories.continuation[7 * PIECE_TO + cible] = CONTINUATION_CAP;
        s.histories.continuation[8 * PIECE_TO + cible] = CONTINUATION_CAP;
        s.histories.continuation[temoin] = 1000;
        s.remember_quiet(&b, coup, 0, 20, [Some(7), Some(8)]);
        assert_eq!(s.histories.butterfly[papillon], BUTTERFLY_CAP);
        assert_eq!(s.histories.continuation[7 * PIECE_TO + cible], 28_163);
        assert_eq!(s.histories.continuation[8 * PIECE_TO + cible], 28_163);
        assert_eq!(
            s.histories.continuation[temoin], 1000,
            "une note voisine bouge"
        );
        // Des milliers de coupures de suite ne la passent pas non plus.
        let mut t = search();
        for _ in 0..5_000 {
            t.remember_quiet(&b, coup, 0, 30, [Some(7), None]);
        }
        assert!(t.histories.butterfly[papillon] <= BUTTERFLY_CAP);
        assert!(t.histories.continuation[7 * PIECE_TO + cible] <= CONTINUATION_CAP);
        assert!(
            t.histories.butterfly[papillon] > BUTTERFLY_CAP / 2,
            "elle s'en approche"
        );
    }

    #[test]
    fn le_bonus_d_historique_suit_la_profondeur_et_se_borne() {
        // 371 × profondeur − 501, à 1 598 au plus, 103 % compris
        // (`HISTORY_BONUS_PERCENT`) ; la profondeur 1 bornée à 1.
        assert_eq!(history_bonus(1), 1);
        assert_eq!(history_bonus(2), 241);
        assert_eq!(history_bonus(3), 612);
        assert_eq!(history_bonus(5), 1_354);
        assert_eq!(history_bonus(6), 1_598);
        assert_eq!(history_bonus(7), 1_598);
        assert_eq!(history_bonus(100), 1_598);
        assert!(history_bonus(127) <= BUTTERFLY_CAP);
    }

    #[test]
    fn chaque_cle_de_correction_ne_lit_que_ses_pieces() {
        let base = correction_keys(&board("4k3/pp6/2n5/8/8/2N5/PPQ5/4K2R w K - 0 1"));
        // Une dame des Blancs de plus : ni les pions ni les mineures ne
        // bougent, les pièces des Blancs oui, celles des Noirs non.
        let dame = correction_keys(&board("4k3/pp6/2n5/8/8/2N5/PPQ5/3QK2R w K - 0 1"));
        assert_eq!(dame.pawn, base.pawn);
        assert_eq!(dame.minor, base.minor);
        assert_ne!(dame.non_pawn[0], base.non_pawn[0]);
        assert_eq!(dame.non_pawn[1], base.non_pawn[1]);
        // Un pion noir de plus : seule la structure de pions.
        let pion = correction_keys(&board("4k3/ppp5/2n5/8/8/2N5/PPQ5/4K2R w K - 0 1"));
        assert_ne!(pion.pawn, base.pawn);
        assert_eq!(pion.minor, base.minor);
        assert_eq!(pion.non_pawn, base.non_pawn);
        // Le cavalier noir déplacé : les mineures et les pièces des Noirs.
        let cavalier = correction_keys(&board("4k3/pp6/8/3n4/8/2N5/PPQ5/4K2R w K - 0 1"));
        assert_eq!(cavalier.pawn, base.pawn);
        assert_ne!(cavalier.minor, base.minor);
        assert_eq!(cavalier.non_pawn[0], base.non_pawn[0]);
        assert_ne!(cavalier.non_pawn[1], base.non_pawn[1]);
        // Les mêmes pièces, l'autre camp au trait : les mêmes clés — le camp
        // choisit la moitié de la table, pas l'entrée.
        let trait_noir = correction_keys(&board("4k3/pp6/2n5/8/8/2N5/PPQ5/4K2R b K - 0 1"));
        assert_eq!(trait_noir.pawn, base.pawn);
        assert_eq!(trait_noir.non_pawn, base.non_pawn);
        for key in [base.pawn, base.minor, base.non_pawn[0], base.non_pawn[1]] {
            assert!(key < CORRECTION_SIZE);
        }
    }

    #[test]
    fn la_correction_s_approche_de_sa_borne_sans_la_franchir() {
        assert_eq!(correction_gravity(0, 100), 100);
        assert_eq!(correction_gravity(0, -100), -100);
        // À mi-borne, la moitié du pas.
        assert_eq!(correction_gravity(512, 100), 512 + 100 - 50);
        assert_eq!(correction_gravity(-512, -100), -512 - 100 + 50);
        // Un bonus démesuré est borné avant d'agir.
        assert_eq!(correction_gravity(0, 5_000), 1_024);
        let (mut haut, mut bas) = (0, 0);
        for _ in 0..1_000 {
            haut = correction_gravity(haut, 256);
            bas = correction_gravity(bas, -256);
        }
        assert!((1_001..=1_024).contains(&haut), "{haut}");
        assert!((-1_024..=-1_001).contains(&bas), "{bas}");
    }

    #[test]
    fn la_correction_somme_ses_tables_a_leurs_poids() {
        assert_eq!(correction_sum(0, 0, [0, 0], 0), 0);
        let un = |p: i16, m: i16, w: i16, b: i16, c: i16| correction_sum(p, m, [w, b], c);
        let attendu =
            |poids: i64| i32::try_from(poids * 1_024 * CORRECTION_WEIGHT / 100 / 131_072).unwrap();
        assert_eq!(un(1_024, 0, 0, 0, 0), attendu(7_313));
        assert_eq!(un(0, 1_024, 0, 0, 0), attendu(7_168));
        assert_eq!(un(0, 0, 1_024, 0, 0), attendu(8_796));
        assert_eq!(un(0, 0, 0, 1_024, 0), attendu(8_796));
        assert_eq!(un(0, 0, 0, 0, 1_024), attendu(5_732));
        assert_eq!(un(-1_024, 0, 0, 0, 0), -attendu(7_313));
        assert!(un(1_024, 1_024, 1_024, 1_024, 1_024) > un(1_024, 1_024, 1_024, 1_024, 0));
    }

    #[test]
    fn une_evaluation_corrigee_n_annonce_jamais_un_mat() {
        assert_eq!(corrected(100, 17), 117);
        assert_eq!(corrected(100, -17), 83);
        assert_eq!(corrected(MATE_THRESHOLD - 10, 300), MATE_THRESHOLD - 1);
        assert_eq!(
            corrected(-(MATE_THRESHOLD - 10), -300),
            -(MATE_THRESHOLD - 1)
        );
    }

    #[test]
    fn seule_une_recherche_qui_dit_le_sens_corrige() {
        // Sous l'évaluation, sans coupure bêta : oui ; avec : non.
        assert!(informs_correction(10, 20, 50, false));
        assert!(!informs_correction(10, 20, 10, true));
        assert!(!informs_correction(10, 20, 5, true));
        // Au-dessus, avec un meilleur coup : oui ; sans : non.
        assert!(informs_correction(30, 20, 50, true));
        assert!(!informs_correction(30, 20, 50, false));
        // Égal : rien à apprendre.
        assert!(!informs_correction(20, 20, 50, true));
    }

    #[test]
    fn le_bonus_de_correction_croit_avec_la_profondeur_et_se_borne() {
        assert_eq!(correction_bonus(120, 100, 8), 20);
        assert_eq!(correction_bonus(100, 120, 4), -10);
        assert_eq!(correction_bonus(10_000, 0, 20), 256);
        assert_eq!(correction_bonus(-10_000, 0, 20), -256);
        assert_eq!(correction_bonus(-INFINITY, INFINITY, 127), -256);
    }

    #[test]
    fn la_correction_apprise_deplace_l_evaluation_jusqu_a_ucinewgame() {
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3");
        let mut s = search();
        let brute = s.static_eval(&b, 0);
        s.update_correction(&b, 0, 256);
        let haut = s.static_eval(&b, 0);
        assert!(haut > brute, "{haut} contre {brute}");
        // Les deux coups qui précèdent le nœud ajoutent leur part.
        s.moved[1] = Some(piece_to_index(Color::Black, Piece::Knight, Square::C6));
        s.moved[0] = Some(piece_to_index(Color::White, Piece::Knight, Square::F3));
        let sans_continuation = s.static_eval(&b, 1);
        s.update_correction(&b, 1, 256);
        assert!(s.static_eval(&b, 1) > sans_continuation);
        s.clear_table();
        assert_eq!(s.static_eval(&b, 0), brute);
        assert_eq!(s.static_eval(&b, 1), brute);
    }

    #[test]
    fn la_lmr_modulee_reduit_moins_les_bien_notes() {
        // Une note égale au diviseur vaut un pli de moins, son opposée un
        // pli de plus ; la division tronque vers zéro. Écrit en fonction du
        // diviseur, pour que le régler ne touche qu'une ligne.
        let k = LMR_HISTORY_DIVISOR;
        assert!(
            (1..=30_000).contains(&k),
            "les bornes ci-dessous supposent k ≤ 30 000"
        );
        assert_eq!(modulated_reduction(3, 0, 10), 3);
        assert_eq!(modulated_reduction(3, k, 10), 2);
        assert_eq!(modulated_reduction(3, k - 1, 10), 3);
        assert_eq!(modulated_reduction(3, -k, 10), 4);
        assert_eq!(modulated_reduction(3, -(k - 1), 10), 3);
        // Bornée : jamais sous zéro, jamais au-delà de d − 2.
        assert_eq!(modulated_reduction(1, 60_000, 10), 0);
        assert_eq!(modulated_reduction(3, -60_000, 6), 4);
    }

    #[test]
    fn la_lmr_lit_la_note_des_tranquilles() {
        // Le branchement : sans la note, la LMR ne cherche pas le même
        // arbre. Au TOTAL sur le banc, à la profondeur 8, jamais sur une
        // position (C36).
        let limits = Limits {
            depth: Some(8),
            ..Limits::default()
        };
        let (mut avec, mut sans) = (0, 0);
        for fen in crate::bench::BENCH_FENS {
            let position = Position::from_fen(fen).unwrap();
            let mut s = search();
            s.go(&position, &limits, |_| {});
            avec += s.nodes();
            let mut s = search();
            s.lmr_history = false;
            s.go(&position, &limits, |_| {});
            sans += s.nodes();
        }
        assert_ne!(avec, sans, "la note ne change aucune réduction du banc");
    }

    #[test]
    fn les_fractions_de_la_campagne_se_lisent_a_leur_unite() {
        // Les grandeurs que la campagne élargie règle en fractions, à sa valeur :
        // la marge singulière, (4 × 16 − 30) / 16 par pli ; le seuil de compte,
        // en seizièmes ; le malus, une part du bonus.
        assert_eq!(singular_margin(8), 17);
        assert_eq!(singular_margin(16), 34);
        assert_eq!(lmp_limit(0), LMP_BASE);
        assert_eq!(lmp_limit(8), 57);
        assert_eq!(history_malus(3, 100), history_bonus(3));
        assert_eq!(history_malus(3, MALUS_PERCENT), 471);
        // Un quart de pli par 256 unités au-dessus de bêta, à ce poids-là ; la
        // valeur de la campagne, elle, n'atteint jamais un pli.
        assert_eq!(null_move_excess(Some(1_024), 0, 256), 1);
        assert_eq!(null_move_excess(Some(5_000), 0, NULL_MOVE_EVAL), 0);
    }

    #[test]
    fn aucun_reglage_ne_descend_l_elagage_par_compte_sous_son_plancher() {
        // Vaut pour tout binaire, quels que soient ses réglages : c'est ce qui
        // garde les captures perdantes devant l'élagage.
        for depth in 0..=LMP_MAX_DEPTH {
            for improving in [false, true] {
                assert!(lmp_threshold(depth, improving).unwrap() >= 3);
            }
        }
    }

    #[test]
    fn le_coup_nul_se_reduit_selon_l_ecart_a_beta() {
        // Un pli par 256 unités : le poids 1 024.
        let plis = |eval, beta| null_move_excess(Some(eval), beta, 1_024);
        assert_eq!([plis(355, 100), plis(356, 100), plis(612, 100)], [0, 1, 2]);
        // Trois plis au plus, rien sous bêta, rien sans évaluation.
        assert_eq!(plis(9_000, 100), 3);
        assert_eq!(plis(-900, 100), 0);
        assert_eq!(null_move_excess(None, 100, 1_024), 0);
        // Un poids négatif retire, deux plis au plus.
        assert_eq!(null_move_excess(Some(356), 100, -1_024), -1);
        assert_eq!(null_move_excess(Some(9_000), 100, -1_024), -2);
    }

    #[test]
    fn la_note_d_un_tranquille_suit_ses_poids() {
        let notes = [1_000, -2_000, 400];
        assert_eq!(weigh_quiet(notes, [128; 3]), -600);
        assert_eq!(weigh_quiet(notes, [256, 64, 128]), 2_000 - 1_000 + 400);
        assert_eq!(weigh_quiet(notes, [0, 0, 128]), 400);
    }

    #[test]
    fn le_malus_se_regle_a_part_du_bonus() {
        assert_eq!(history_malus(6, 200), 2 * history_bonus(6));
        assert_eq!(history_malus(6, 50), history_bonus(6) / 2);
        // Jamais nul, jamais au-delà du plafond du papillon.
        assert_eq!(history_malus(1, 30), 1);
        assert_eq!(history_malus(100, 900), BUTTERFLY_CAP);
    }

    #[test]
    fn la_lmr_fine_n_arrondit_qu_une_fois() {
        // Deux plis et demi ; une note d'un demi-diviseur en retire un demi.
        let fine = 5 * PLY_FRACTION / 2;
        let demi = LMR_HISTORY_DIVISOR / 2 + 1;
        assert_eq!(fine_modulated_reduction(fine, 0, 10), 2);
        assert_eq!(fine_modulated_reduction(fine, 2 * demi, 10), 1);
        assert_eq!(fine_modulated_reduction(fine, -demi, 10), 3);
        assert_eq!(fine_modulated_reduction(fine, -2 * demi, 10), 3);
        // Un quart de pli de plus et un quart d'une note franchissent le pli que
        // ni l'un ni l'autre ne franchit seul.
        let quart = PLY_FRACTION / 4;
        assert_eq!(fine_modulated_reduction(fine + quart, 0, 10), 2);
        assert_eq!(fine_modulated_reduction(fine, -(demi / 2 + 1), 10), 2);
        assert_eq!(
            fine_modulated_reduction(fine + quart, -(demi / 2 + 1), 10),
            3
        );
        // Jamais sous zéro, ni au point de vider la recherche.
        assert_eq!(fine_modulated_reduction(fine, 60_000, 10), 0);
        assert_eq!(fine_modulated_reduction(9 * PLY_FRACTION, 0, 5), 3);
    }

    #[test]
    fn la_gravite_amortit_d_autant_que_la_note_est_grande() {
        // note += b − note·|b|/plafond, au bit près, dans les deux sens.
        let mut v = 0;
        gravity(&mut v, 100, 1000);
        assert_eq!(v, 100, "depuis zéro, le bonus entier");
        gravity(&mut v, 100, 1000);
        assert_eq!(v, 190, "100 + 100 − 100·100/1000");
        gravity(&mut v, -100, 1000);
        assert_eq!(v, 71, "190 − 100 − 190·100/1000");
        let mut w = -500;
        gravity(&mut w, -200, 1000);
        assert_eq!(w, -600, "−500 − 200 + 500·200/1000");
        gravity(&mut w, 200, 1000);
        assert_eq!(w, -280, "−600 + 200 + 600·200/1000");
        // Un écart plus grand que le plafond se ramène au plafond.
        let mut x = 0;
        gravity(&mut x, 5000, 1000);
        assert_eq!(x, 1000);
        gravity(&mut x, -5000, 1000);
        assert_eq!(x, -1000);
        // Le produit ne déborde pas sur 32 bits.
        let mut y = 40_000;
        gravity(&mut y, 60_000, 60_000);
        assert_eq!(y, 60_000);
    }

    #[test]
    fn une_note_sur_seize_bits_suit_la_gravite_jusqu_a_son_plafond() {
        for cap in [BUTTERFLY_CAP, CONTINUATION_CAP] {
            for note in [-cap, -cap / 3, 0, 1, cap / 2, cap] {
                for delta in [-cap, -1_607, -1, 1, 1_607, cap] {
                    let mut attendu = i32::from(note);
                    gravity(&mut attendu, i32::from(delta), i32::from(cap));
                    let mut rangee = note;
                    learn(&mut rangee, delta, cap);
                    assert_eq!(i32::from(rangee), attendu, "{note}, {delta}, {cap}");
                }
            }
        }
    }

    #[test]
    fn l_etage_tranquille_ordonne_par_papillon_plus_continuation() {
        let b = Board::default();
        let favori = cozy_chess::util::parse_uci_move(&b, "b1c3").unwrap();
        let rival = cozy_chess::util::parse_uci_move(&b, "g1f3").unwrap();
        let contexte = 42;
        let mut s = search();
        // Le papillon préfère le rival, la continuation le favori, un peu
        // plus une fois chacun à son poids : c'est la somme qui classe.
        s.histories.butterfly[rival.from as usize * 64 + rival.to as usize] = 100;
        s.histories.continuation[contexte * PIECE_TO + piece_to(&b, favori)] = 120;
        for context in [[Some(contexte), None], [None, Some(contexte)]] {
            let mut slate = Slate::BLANK;
            let mut picker = MovePicker::new(&mut slate, None, [0; 2], context);
            assert_eq!(
                picker.next_move(&s, &b),
                Some(favori),
                "contexte {context:?}"
            );
            assert_eq!(
                picker.next_move(&s, &b),
                Some(rival),
                "contexte {context:?}"
            );
        }
        // Sans contexte, le papillon seul : le rival repasse devant.
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, None, [0; 2], NO_CONTEXT);
        assert_eq!(picker.next_move(&s, &b), Some(rival));
    }

    #[test]
    fn la_continuation_survit_a_go_et_se_vide_a_ucinewgame() {
        let mut s = search();
        s.set_threads(2);
        s.histories.continuation[123] = 4567;
        // b1-d8, qu'aucune pièce ne joue : `go` ne peut que la garder ou tout
        // vider. Attendre une note de la recherche dépendait de l'ordre des
        // fils, les coupures triviales n'en écrivant plus (T-0118).
        s.histories.butterfly[123] = 4567;
        s.helpers[0].histories.continuation[89] = 10;
        s.helpers[0].histories.pawn[89] = 10;
        let position =
            Position::from_fen("r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3")
                .unwrap();
        let limits = Limits {
            depth: Some(4),
            ..Limits::default()
        };
        s.go(&position, &limits, |_| {});
        // Une recherche ne vide pas la continuation — ni le papillon depuis
        // le n° 23, que la gravité amortit au lieu de l'oublier.
        assert!(
            s.histories.continuation[123] >= 4567 / 2,
            "la continuation a été vidée par go"
        );
        assert!(
            s.histories.butterfly.iter().any(|&v| v != 0),
            "le papillon vidé par go"
        );
        assert!(
            s.histories.butterfly[123] >= 4567 / 2,
            "une note du papillon perdue par go"
        );
        assert!(
            s.helpers[0].histories.continuation[89] >= 10 / 2,
            "celle de l'auxiliaire aussi"
        );
        s.clear_table();
        assert!(
            s.histories.continuation.iter().all(|&v| v == 0),
            "ucinewgame doit la vider"
        );
        assert!(
            s.histories.butterfly.iter().all(|&v| v == 0),
            "et le papillon"
        );
        assert!(
            s.helpers
                .iter()
                .all(|h| h.histories.continuation.iter().all(|&v| v == 0)),
            "et celle des auxiliaires, qui la conservent aussi"
        );
        assert!(
            s.helpers
                .iter()
                .all(|h| h.histories.pawn.iter().all(|&v| v == 0)),
            "et leur historique de pions"
        );
    }

    #[test]
    fn la_table_ne_change_pas_le_coup_trouve_sur_un_mat() {
        // Une table de transposition doit accélérer la recherche, jamais
        // changer son résultat sur une position à solution unique.
        assert_eq!(
            best(
                "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
                6
            ),
            "f3f7"
        );
    }

    #[test]
    fn vider_la_table_restaure_letat_initial() {
        let mut s = search();
        // Une petite table, sans quoi le remplissage serait indétectable :
        // `table_permille` n'échantillonne que les mille premières entrées, et
        // une recherche courte n'en touche presque aucune sur un million.
        s.resize_table(1);
        let position = Position::startpos();
        s.go(
            &position,
            &Limits {
                depth: Some(6),
                ..Limits::default()
            },
            |_| {},
        );
        assert!(s.table_permille() > 0, "la table doit s'être remplie");
        s.clear_table();
        assert_eq!(s.table_permille(), 0);
    }

    #[test]
    fn la_reduction_du_coup_nul_croit_avec_la_profondeur() {
        // (3 237 + 378 × profondeur) / 1 024 : les valeurs exactes, que la
        // formule se lise sans calcul — et qu'un opérateur muté ne passe pas.
        assert_eq!(null_move_reduction(3), 4);
        assert_eq!(null_move_reduction(5), 5);
        assert_eq!(null_move_reduction(6), 5);
        assert_eq!(null_move_reduction(12), 7);
        assert_eq!(null_move_reduction(20), 10);
        // Jamais décroissante : un sous-arbre de coup nul ne s'approfondit
        // pas quand on cherche moins loin.
        for depth in NULL_MOVE_MIN_DEPTH..=i32::try_from(MAX_PLY).unwrap() {
            assert!(null_move_reduction(depth + 1) >= null_move_reduction(depth));
        }
        // À la profondeur minimale, le coup nul se vérifie en quiescence.
        assert!(NULL_MOVE_MIN_DEPTH - 1 - null_move_reduction(NULL_MOVE_MIN_DEPTH) <= 0);
    }

    #[test]
    fn le_coup_nul_ne_s_essaie_qu_a_partir_de_beta() {
        // À bêta exactement, l'hypothèse tient déjà : on essaie.
        assert!(null_move_worth_trying(30, 30));
        assert!(null_move_worth_trying(31, 30));
        // Un centième dessous, non.
        assert!(!null_move_worth_trying(29, 30));
        assert!(!null_move_worth_trying(-500, 30));
    }

    #[test]
    fn l_iir_ne_reduit_que_sans_coup_de_la_table_et_assez_profond() {
        // Sans coup de la table, à partir de la profondeur 4 : un pli de moins.
        assert_eq!(iir_depth(IIR_MIN_DEPTH, false), IIR_MIN_DEPTH - 1);
        assert_eq!(iir_depth(10, false), 9);
        // En dessous, rien : la recherche y est déjà courte.
        assert_eq!(iir_depth(IIR_MIN_DEPTH - 1, false), IIR_MIN_DEPTH - 1);
        assert_eq!(iir_depth(1, false), 1);
        // Avec un coup de la table, jamais.
        assert_eq!(iir_depth(IIR_MIN_DEPTH, true), IIR_MIN_DEPTH);
        assert_eq!(iir_depth(10, true), 10);
    }

    #[test]
    fn le_seuil_de_compte_se_divise_par_deux_quand_la_position_se_degrade() {
        assert_eq!(lmp_threshold(1, true), Some(lmp_limit(1)));
        assert_eq!(lmp_threshold(1, false), Some(lmp_limit(1) / 2));
        assert_eq!(lmp_threshold(3, false), Some((LMP_BASE + 7) / 2));
        // Au-delà de la profondeur maximale, aucun seuil, quel que soit le drapeau.
        assert_eq!(lmp_threshold(LMP_MAX_DEPTH + 1, true), None);
        assert_eq!(lmp_threshold(LMP_MAX_DEPTH + 1, false), None);
        // Une position qui se dégrade se coupe plus tôt, jamais plus tard.
        for d in 0..=LMP_MAX_DEPTH {
            assert!(lmp_threshold(d, false) < lmp_threshold(d, true));
        }
    }

    #[test]
    fn la_position_s_ameliore_par_rapport_a_notre_noeud_precedent() {
        // Deux plis plus haut, même camp au trait.
        assert!(is_improving(Some(10), Some(5), None));
        assert!(!is_improving(Some(5), Some(10), None));
        // Égalité : pas d'amélioration.
        assert!(!is_improving(Some(5), Some(5), None));
        // Deux plis plus haut en échec : quatre plis plus haut.
        assert!(is_improving(Some(5), None, Some(1)));
        assert!(!is_improving(Some(5), None, Some(10)));
        // Le point de deux plis prime sur celui de quatre.
        assert!(!is_improving(Some(5), Some(10), Some(0)));
        // Faute de point de comparaison, ou en échec : vrai.
        assert!(is_improving(Some(5), None, None));
        assert!(is_improving(None, Some(100), Some(100)));
    }

    #[test]
    fn une_capture_perdante_se_saute_selon_la_profondeur() {
        // Dame blanche en d1 prend le pion d7, défendu par le roi : elle perd
        // 980 contre 100, soit −880 à l'échange (valeurs de `see`).
        let b = board("4k3/3p4/8/8/8/8/8/3QK3 w - - 0 1");
        let qxd7 = Move {
            from: Square::D1,
            to: Square::D7,
            promotion: None,
        };
        assert_eq!(see::see(&b, qxd7), -880);
        // −880 est sous −74 × profondeur jusqu'à la profondeur 11 comprise.
        assert!(see_prunable_main(&b, qxd7, 1));
        assert!(see_prunable_main(&b, qxd7, 11));
        assert!(!see_prunable_main(&b, qxd7, 12));
        // La tour prend le pion défendu : −400, sous −370 à la profondeur 5,
        // au-dessus de −444 à la 6.
        let b = board("4k3/3p4/8/8/8/8/8/3RK3 w - - 0 1");
        let rxd7 = Move {
            from: Square::D1,
            to: Square::D7,
            promotion: None,
        };
        assert_eq!(see::see(&b, rxd7), -400);
        assert!(see_prunable_main(&b, rxd7, 5));
        assert!(!see_prunable_main(&b, rxd7, 6));
        // Une perte exactement à la marge se cherche, un centième de plus
        // s'élague, à chaque profondeur où la règle s'applique.
        for depth in 1..=SEE_PRUNE_MAX_DEPTH {
            assert!(!loses_beyond_see_margin(-SEE_PRUNE_MARGIN * depth, depth));
            assert!(loses_beyond_see_margin(
                -SEE_PRUNE_MARGIN * depth - 1,
                depth
            ));
        }
        // Une capture gagnante ou égale ne se saute jamais.
        let b = board("4k3/3q4/8/8/8/8/8/3QK3 w - - 0 1");
        let qxd7 = Move {
            from: Square::D1,
            to: Square::D7,
            promotion: None,
        };
        assert!(!see_prunable_main(&b, qxd7, 1));
        // Un coup tranquille non plus.
        let b = board("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
        let qd2 = Move {
            from: Square::D1,
            to: Square::D2,
            promotion: None,
        };
        assert!(!see_prunable_main(&b, qd2, 1));
    }

    #[test]
    fn le_compte_de_coups_ne_saute_jamais_une_capture_perdante() {
        // Devant les perdantes, deux tranquilles seulement peuvent avoir été
        // vus quand un troisième arrive : le coup de la table et un killer. Le
        // plus petit seuil ne doit pas descendre à deux.
        for depth in 1..=LMP_MAX_DEPTH {
            for improving in [false, true] {
                assert!(lmp_threshold(depth, improving).unwrap() > 2);
            }
        }
        // Et en vraie recherche : `negamax` vérifie en test, à chaque sortie
        // par le compte, qu'aucune perdante n'attend.
        for position in positions_de_partie() {
            let limits = Limits {
                depth: Some(6),
                ..Limits::default()
            };
            search().go(&position, &limits, |_| {});
        }
    }

    #[test]
    fn la_garde_du_coup_nul_distingue_les_finales_de_pions() {
        // Avec des pièces : le coup d'attente existe, le zugzwang est rare.
        assert!(has_non_pawn_material(&Board::default()));
        assert!(has_non_pawn_material(&board(
            "4k3/8/8/8/8/8/4P3/3RK3 w - - 0 1"
        )));
        // Rois et pions seuls : le zugzwang devient courant, coup nul interdit.
        assert!(!has_non_pawn_material(&board(
            "4k3/4p3/8/8/8/8/4P3/4K3 w - - 0 1"
        )));
        // La garde regarde le camp AU TRAIT, pas le matériel total : ici les
        // Blancs n'ont que des pions, les Noirs ont une tour.
        assert!(!has_non_pawn_material(&board(
            "3rk3/4p3/8/8/8/8/4P3/4K3 w - - 0 1"
        )));
        assert!(has_non_pawn_material(&board(
            "3rk3/4p3/8/8/8/8/4P3/4K3 b - - 0 1"
        )));
    }

    #[test]
    fn le_coup_nul_ne_casse_pas_la_detection_de_mat() {
        // Profondeur 5 : le coup nul est actif. Le mat doit rester trouvé, et
        // annoncé comme mat — un coup nul qui produirait un mat imaginaire se
        // verrait ici.
        let position = Position::from_fen(
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
        )
        .unwrap();
        let mut dernier = None;
        let mv = search().go(
            &position,
            &Limits {
                depth: Some(5),
                ..Limits::default()
            },
            |info| dernier = Some(info.score),
        );
        assert_eq!(
            cozy_chess::util::display_uci_move(position.board(), mv.unwrap()).to_string(),
            "f3f7"
        );
        assert_eq!(dernier, Some(Score::Mate(1)));
    }

    #[test]
    fn le_coup_nul_ne_sapplique_pas_en_echec() {
        // Roi blanc en e1, tour noire en e8 : échec sur la colonne, quatre
        // fuites seulement (e2 est interdite). `null_move` rend None en échec —
        // passer serait illégal — et la recherche doit tout de même jouer.
        let position = Position::from_fen("4r2k/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        assert!(
            !position.board().checkers().is_empty(),
            "la position doit bien être un échec, sinon le test ne teste rien"
        );
        let mv = search()
            .go(
                &position,
                &Limits {
                    depth: Some(4),
                    ..Limits::default()
                },
                |_| {},
            )
            .unwrap();
        assert!(position.board().is_legal(mv));
    }

    #[test]
    fn toute_recherche_arme_la_confrontation_du_ply() {
        // La confrontation du début de `negamax` ne vaut que si une vraie
        // recherche en pose la base : sans elle, elle se tait, et toute la
        // suite resterait verte — la faute d'un compteur que rien ne fait
        // passer (`AGENTS.md`, A21). La racine la pose ; ce test le vérifie.
        let position = Position::startpos();
        let mut s = search();
        s.go(
            &position,
            &Limits {
                depth: Some(3),
                ..Limits::default()
            },
            |_| {},
        );
        assert_eq!(s.path_base, Some(position.history().len()));
    }

    #[test]
    #[should_panic(expected = "ne suit pas la profondeur réelle de la récursion")]
    fn un_ply_decale_du_chemin_fait_tomber_la_recherche() {
        // Ce que ferait un appel récursif qui ne compte pas son ply — celui
        // du coup nul en `ply * 1`, survivant du balayage du 5 oct. 2026
        // (issue #142) : un nœud au ply 1 sur un chemin resté à la racine.
        let mut s = search();
        s.path_base = Some(0);
        s.negamax(&Board::default(), 1, 1, -INFINITY, INFINITY, &mut ardoise());
    }

    #[test]
    #[should_panic(expected = "est mal noté (coup nul : true)")]
    fn un_coup_nul_qui_laisse_un_coup_perime_fait_tomber_la_recherche() {
        // Ce que ferait le coup nul qui écrit au mauvais ply — `ply - 1` au
        // lieu de `ply + 1`, survivant du balayage du 6 oct. 2026 : l'enfant
        // atteint par un coup nul hérite du coup qu'un cousin y avait noté.
        let mut s = search();
        let b = Board::default();
        s.path_base = Some(0);
        s.null_marks.push(s.path.len());
        s.path.push(b.hash());
        s.moved[1] = Some(piece_to(&b, "e2e4".parse().unwrap()));
        s.negamax(&b, 1, 1, -INFINITY, INFINITY, &mut ardoise());
    }

    #[test]
    #[should_panic(expected = "est mal noté (coup nul : false)")]
    fn un_coup_joue_sans_etre_note_fait_tomber_la_recherche() {
        // Le cas symétrique : un vrai coup mène ici, et rien ne l'a noté.
        let mut s = search();
        let b = Board::default();
        s.path_base = Some(0);
        s.path.push(b.hash());
        s.negamax(&b, 1, 1, -INFINITY, INFINITY, &mut ardoise());
    }

    #[test]
    fn la_continuation_de_la_correction_range_chaque_paire_dans_sa_table() {
        // Deux coups, une entrée à eux : chaque paire tombe dans la table, et
        // deux paires ne partagent jamais la leur. Un index hors table ne
        // ferait rien planter — la lecture rend zéro, l'écriture se tait —,
        // et la correction perdrait sa continuation sans bruit : le `+` en
        // `-`, survivant du balayage du 4 nov. 2026, envoyait hors table
        // toute paire dont le premier coup vaut zéro.
        let mut s = search();
        let mut vues = std::collections::HashSet::new();
        for avant in (0..PIECE_TO).step_by(37).chain([PIECE_TO - 1]) {
            for dernier in (0..PIECE_TO).step_by(41).chain([PIECE_TO - 1]) {
                s.moved[0] = Some(avant);
                s.moved[1] = Some(dernier);
                let index = s.continuation_correction_index(1);
                let Some(index) = index else {
                    panic!("deux coups notés sans entrée : {avant}, {dernier}");
                };
                assert!(
                    index < s.histories.continuation_correction.len(),
                    "{avant}, {dernier} : {index} hors table"
                );
                assert!(vues.insert(index), "{avant}, {dernier} : {index} partagé");
            }
        }
    }

    #[test]
    fn le_coup_note_se_lit_sur_la_position_qu_il_a_produite() {
        let joue = |fen: &str, uci: &str| {
            let avant = board(fen);
            let mv = cozy_chess::util::parse_uci_move(&avant, uci).unwrap();
            let mut apres = avant.clone();
            apres.play(mv);
            (piece_to(&avant, mv), apres)
        };
        // Une capture, la pièce sur sa case.
        let (index, b) = joue(
            "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
            "f3e5",
        );
        assert!(piece_to_lands(&b, index));
        // Le même coup ne mène pas à la position d'avant, ni à celle d'un
        // autre coup.
        let (_, ailleurs) = joue(
            "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
            "f1c4",
        );
        assert!(!piece_to_lands(&ailleurs, index));
        assert!(!piece_to_lands(
            &board("r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3"),
            index
        ));
        // La promotion change la pièce, la prise en passant vide une autre
        // case, le roque laisse vide la case de sa tour.
        let (index, b) = joue("8/1P2k3/8/8/8/8/8/4K3 w - - 0 1", "b7b8q");
        assert!(piece_to_lands(&b, index));
        let (index, b) = joue("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6");
        assert!(piece_to_lands(&b, index));
        let (index, b) = joue("4k3/8/8/8/8/8/8/4K2R w K - 0 1", "e1g1");
        assert!(piece_to_lands(&b, index));
    }

    #[test]
    #[should_panic(expected = "n'a pas mené à")]
    fn un_coup_perime_en_quiescence_fait_tomber_la_recherche() {
        // Ce que faisait la quiescence qui notait au mauvais ply : l'enfant
        // lit le coup qu'un cousin avait laissé, ici un cavalier qui n'est
        // pas sur sa case.
        let mut s = search();
        let b = board("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
        s.moved[1] = Some(piece_to_index(Color::White, Piece::Knight, Square::F3));
        s.quiescence(&b, -INFINITY, INFINITY, 1, &mut ardoise());
    }

    #[test]
    fn la_table_ne_coupe_jamais_a_la_racine() {
        // Il y faut un coup à jouer, pas seulement un score. Une entrée exacte,
        // plus profonde que la recherche, porte un score que rien d'autre ne
        // rendrait : la racine cherche quand même, et laisse une variante. Le
        // `ply > 0` en `ply >= 0` — survivant des balayages du 3 et du 5 nov.
        // 2026, jamais gardé par un test — rendait ce score sans coup ; en
        // partie, une racine déjà vue plus profond au coup d'avant.
        let b = Board::default();
        let bidon = 777;
        let mut racine = search();
        racine.tt.store(b.hash(), None, bidon, 100, Bound::Exact, 0);
        let score = racine.negamax(&b, 2, 0, -INFINITY, INFINITY, &mut ardoise());
        assert_ne!(score, bidon, "la racine a rendu le score de la table");
        assert!(
            !racine.pv.line().is_empty(),
            "la racine n'a rendu aucun coup"
        );
        // Témoin : au ply 1, la même entrée coupe — elle est donc lisible, et
        // c'est la garde de la racine qui la refuse.
        let mut interieur = search();
        interieur
            .tt
            .store(b.hash(), None, bidon, 100, Bound::Exact, 1);
        let score = interieur.negamax(&b, 2, 1, -INFINITY, INFINITY, &mut ardoise());
        assert_eq!(score, bidon);
    }

    /// Une fenêtre nulle qu'aucun coup du départ n'atteint.
    const UNREACHABLE: (i32, i32) = (5_000, 5_001);

    #[test]
    fn la_profondeur_stockee_suit_le_relevement_d_alpha() {
        // Le branchement de la profondeur abaissée (T-0135) : à pleine fenêtre,
        // un coup relève alpha sans couper, et la table reçoit la profondeur
        // où les suivants se sont cherchés ; sans relèvement, celle demandée.
        let b = Board::default();
        let stockee = |alpha, beta| {
            let mut s = search();
            s.negamax(&b, 4, 0, alpha, beta, &mut ardoise());
            s.tt.probe(b.hash(), 0).unwrap().depth
        };
        assert_eq!(stockee(-INFINITY, INFINITY), 2);
        assert_eq!(stockee(UNREACHABLE.0, UNREACHABLE.1), 4);
    }

    #[test]
    fn la_racine_se_cherche_a_sa_profondeur_meme_sans_coup_de_la_table() {
        // L'IIR retranche un pli à un nœud sans coup de la table — jamais à la
        // racine, où l'itération doit chercher la profondeur qu'elle annonce.
        // La garde ne décide rien en partie, l'itération précédente laissant
        // toujours son coup ; elle décide dans une table vide, et la
        // profondeur stockée le dit — sous une fenêtre hors d'atteinte, où
        // aucun relèvement d'alpha ne l'abaisse.
        let b = Board::default();
        let (alpha, beta) = UNREACHABLE;
        let mut racine = search();
        racine.negamax(&b, IIR_MIN_DEPTH, 0, alpha, beta, &mut ardoise());
        let hit = racine.tt.probe(b.hash(), 0).unwrap();
        assert_eq!(i32::from(hit.depth), IIR_MIN_DEPTH);
        // Témoin : la même position au ply 1, sans coup de la table, perd son
        // pli — la profondeur stockée voit donc bien l'IIR.
        let mut interieur = search();
        interieur.negamax(&b, IIR_MIN_DEPTH, 1, alpha, beta, &mut ardoise());
        let hit = interieur.tt.probe(b.hash(), 1).unwrap();
        assert_eq!(i32::from(hit.depth), IIR_MIN_DEPTH - 1);
    }

    #[test]
    fn le_coup_d_une_entree_de_quiescence_n_empeche_pas_l_iir() {
        // B-0108 : la quiescence écrit son meilleur coup, et la recherche le
        // lit comme coup de la table. L'IIR ne le compte pas : la profondeur
        // stockée le dit, comme pour la garde de la racine ci-dessus.
        let b = Board::default();
        let e4 = Some("e2e4".parse().unwrap());
        let profondeur_stockee = |depth| {
            let mut s = search();
            s.tt.store(b.hash(), e4, 0, depth, Bound::Upper, 1);
            let (alpha, beta) = UNREACHABLE;
            s.negamax(&b, IIR_MIN_DEPTH, 1, alpha, beta, &mut ardoise());
            i32::from(s.tt.probe(b.hash(), 1).unwrap().depth)
        };
        assert_eq!(profondeur_stockee(QS_DEPTH), IIR_MIN_DEPTH - 1);
        // Témoin : le coup d'une entrée de la recherche retient l'IIR.
        assert_eq!(profondeur_stockee(1), IIR_MIN_DEPTH);
    }

    #[test]
    fn la_quiescence_ecrit_une_borne_superieure_quand_rien_n_atteint_beta() {
        // B-0108 : la quiescence écrit en sortie, à `QS_DEPTH`, une borne
        // jamais exacte, au score qu'elle rend.
        let b = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
        let mut s = search();
        let score = s.quiescence(&b, -INFINITY, INFINITY, 1, &mut ardoise());
        let hit = s.tt.probe(b.hash(), 1).unwrap();
        assert_eq!(i32::from(hit.depth), QS_DEPTH);
        assert_eq!(hit.bound, Bound::Upper);
        assert_eq!(hit.score, score);
    }

    #[test]
    fn la_quiescence_ecrit_une_borne_inferieure_et_son_coup_quand_elle_coupe() {
        // Les Blancs, une dame de moins, la prennent : le stand pat reste
        // sous `beta`, la capture l'atteint.
        let b = board("4k3/8/8/3q4/4P3/8/8/4K3 w - - 0 1");
        let mut s = search();
        let score = s.quiescence(&b, 0, 1, 1, &mut ardoise());
        assert!(score >= 1, "prendre la dame coupe : {score}");
        let hit = s.tt.probe(b.hash(), 1).unwrap();
        assert_eq!(i32::from(hit.depth), QS_DEPTH);
        assert_eq!(hit.bound, Bound::Lower);
        assert_eq!(hit.mv, Some("e4d5".parse().unwrap()));
    }

    #[test]
    fn la_quiescence_coupe_sur_la_table_hors_variante_principale_seulement() {
        // Un mat, que le stand pat n'emprunte jamais à la table : seule la
        // coupure peut le rendre.
        let b = Board::default();
        let mate = MATE - 50;
        let mut nulle = search();
        nulle
            .tt
            .store(b.hash(), None, mate, QS_DEPTH, Bound::Exact, 1);
        assert_eq!(nulle.quiescence(&b, 0, 1, 1, &mut ardoise()), mate);
        assert_eq!(nulle.nodes, 1, "la coupure n'a rien cherché");
        // Témoin : en variante principale, la même entrée ne coupe pas.
        let mut pv = search();
        pv.tt.store(b.hash(), None, mate, QS_DEPTH, Bound::Exact, 1);
        assert_ne!(pv.quiescence(&b, -1_000, 1_000, 1, &mut ardoise()), mate);
    }

    #[test]
    fn la_valeur_de_la_table_remplace_le_stand_pat_dans_le_sens_de_sa_borne() {
        // La position de départ n'a aucune capture : la quiescence rend son
        // stand pat. Fenêtre de variante principale : aucune coupure.
        let b = Board::default();
        let eval = search().quiescence(&b, -1_000, 1_000, 1, &mut ardoise());
        assert!(eval.abs() < 300, "{eval}");
        let rend = |score, bound| {
            let mut s = search();
            s.tt.store(b.hash(), None, score, QS_DEPTH, bound, 1);
            s.quiescence(&b, -1_000, 1_000, 1, &mut ardoise())
        };
        assert_eq!(rend(123, Bound::Exact), 123, "une valeur exacte");
        assert_eq!(rend(300, Bound::Lower), 300, "un minorant au-dessus");
        assert_eq!(rend(-300, Bound::Upper), -300, "un majorant au-dessous");
        assert_eq!(
            rend(300, Bound::Upper),
            eval,
            "un majorant au-dessus ne dit rien"
        );
        assert_eq!(
            rend(-300, Bound::Lower),
            eval,
            "un minorant au-dessous non plus"
        );
        assert_eq!(rend(MATE - 50, Bound::Lower), eval, "jamais un mat");
    }

    #[test]
    fn le_stand_pat_de_la_table_s_arrete_au_seuil_des_mats() {
        // Une évaluation est bornée à `MATE_THRESHOLD - 1` : c'est la dernière
        // valeur que la table peut prêter, dans les deux signes. En recherche,
        // aucun score ne tombe assez près du seuil pour le voir.
        let hit = |score, bound| {
            Some(Hit {
                mv: None,
                score,
                depth: 0,
                bound,
                eval: None,
            })
        };
        for bound in [Bound::Exact, Bound::Lower] {
            let sous = hit(MATE_THRESHOLD - 1, bound);
            assert_eq!(refined_stand_pat(sous, 12), MATE_THRESHOLD - 1);
            assert_eq!(refined_stand_pat(hit(MATE_THRESHOLD, bound), 12), 12);
        }
        for bound in [Bound::Exact, Bound::Upper] {
            let sous = hit(1 - MATE_THRESHOLD, bound);
            assert_eq!(refined_stand_pat(sous, 12), 1 - MATE_THRESHOLD);
            assert_eq!(refined_stand_pat(hit(-MATE_THRESHOLD, bound), 12), 12);
        }
        assert_eq!(refined_stand_pat(None, 12), 12, "aucune entrée");
    }

    #[test]
    fn la_futilite_inverse_lit_la_valeur_de_la_table_dans_le_sens_de_sa_borne() {
        let b = Board::default();
        let depth = 2;
        // Sans nœud précédent, la position compte comme s'améliorant.
        let margin = (RFP_MARGIN - RFP_IMPROVING) * depth;
        let eval = search().static_eval(&b, 1);
        // Le score rendu si le nœud coupe sans rien chercher. L'entrée porte
        // la profondeur de la quiescence : trop peu pour couper par la table.
        let coupe = |beta, entree: Option<(i32, Bound)>| {
            let mut s = search();
            if let Some((score, bound)) = entree {
                s.tt.store(b.hash(), None, score, QS_DEPTH, bound, 1);
            }
            let rendu = s.negamax(&b, depth, 1, beta - 1, beta, &mut ardoise());
            (s.nodes == 1).then_some(rendu)
        };
        // Un point au-dessus de ce que l'évaluation seule permet de couper.
        let juste_trop = eval - margin + 1;
        let mieux = eval + 1;
        assert_eq!(coupe(juste_trop, None), None, "le témoin, sans entrée");
        assert_eq!(
            coupe(juste_trop, Some((mieux, Bound::Lower))),
            Some(mieux),
            "un minorant au-dessus de l'évaluation fait couper"
        );
        assert_eq!(
            coupe(juste_trop, Some((mieux, Bound::Upper))),
            None,
            "un majorant au-dessus ne dit rien"
        );
        // Là où l'évaluation seule coupe, un majorant plus bas l'en empêche.
        let juste_assez = eval - margin;
        assert_eq!(
            coupe(juste_assez, None),
            Some(eval),
            "le témoin, sans entrée"
        );
        assert_eq!(coupe(juste_assez, Some((eval - 1, Bound::Upper))), None);
    }

    #[test]
    fn une_recherche_singuliere_ne_lit_pas_la_table_pour_la_futilite_inverse() {
        let hit = Some(Hit {
            mv: None,
            score: 300,
            depth: 0,
            bound: Bound::Lower,
            eval: None,
        });
        assert_eq!(futility_eval(Some(12), hit, false), Some(300));
        assert_eq!(futility_eval(Some(12), hit, true), Some(12));
        assert_eq!(futility_eval(None, hit, false), None, "en échec");
    }

    #[test]
    fn la_quiescence_n_ecrit_jamais_une_borne_de_mat_hors_de_portee() {
        // Au ply 6, une fenêtre héritée de mats plus proches que possible.
        // Sans borne à l'entrée, la quiescence rendait `alpha` sans rien
        // améliorer et l'écrivait ; `score_to_tt` le poussait au-delà de
        // MATE (C27).
        let b = Board::default();
        let mut s = search();
        s.quiescence(&b, MATE - 3, MATE - 2, 6, &mut ardoise());
        let stored = s.tt.max_abs_stored_score();
        assert!(stored <= MATE, "score stocké hors de ±MATE : {stored}");
    }

    #[test]
    fn la_table_de_reduction_croit_avec_la_profondeur_et_le_rang() {
        let s = search();
        // Toujours au moins un demi-coup de réduction là où elle s'applique.
        assert!(s.reduction(3, 3) >= 1);
        // Croissante dans les deux dimensions.
        assert!(s.reduction(20, 3) >= s.reduction(4, 3));
        assert!(s.reduction(8, 30) >= s.reduction(8, 4));
        // Bornée : jamais au point de rendre la recherche vide.
        for depth in 3..40 {
            for index in 3..40 {
                let r = s.reduction(depth, index);
                assert!(
                    r >= 1 && r < depth,
                    "profondeur {depth}, rang {index} : r={r}"
                );
            }
        }
    }

    #[test]
    fn une_coupure_triviale_ne_dit_rien_du_coup() {
        assert!(is_trivial_cut(0, 1));
        assert!(is_trivial_cut(0, TRIVIAL_CUT_MAX_DEPTH));
        assert!(!is_trivial_cut(0, TRIVIAL_CUT_MAX_DEPTH + 1));
        assert!(!is_trivial_cut(1, 1));
    }

    /// Un roi en échec dont toutes les parades sont tranquilles, et un `bêta`
    /// que la première dépasse. En échec, ni futilité inverse ni coup nul :
    /// seule la coupure écrit dans les historiques.
    fn premiere_parade_qui_coupe(depth: i32) -> (Search, Move) {
        let b = board("k3r3/8/8/8/8/8/8/4K3 w - - 0 1");
        let mut s = search();
        let score = s.negamax(&b, depth, 1, -5_001, -5_000, &mut ardoise());
        assert!(score >= -5_000, "la première parade doit couper : {score}");
        let coupeur = unpack_move(s.killers[1][0]).unwrap();
        assert!(captured_piece(&b, coupeur).is_none());
        (s, coupeur)
    }

    #[test]
    fn une_coupure_triviale_retient_le_killer_et_laisse_les_historiques() {
        let (s, _) = premiere_parade_qui_coupe(2);
        assert!(
            s.histories.butterfly.iter().all(|&v| v == 0),
            "une coupure triviale a nourri le papillon"
        );
        // Le témoin : plus profond, le même coup gagne sa note. Deux plis de
        // plus, la réduction interne en ôtant un au nœud sans coup de table.
        let (s, coupeur) = premiere_parade_qui_coupe(TRIVIAL_CUT_MAX_DEPTH + 2);
        let b = board("k3r3/8/8/8/8/8/8/4K3 w - - 0 1");
        let papillon = butterfly_index(Color::White, attacked_squares(&b), coupeur);
        assert!(s.histories.butterfly[papillon] > 0);
    }

    #[test]
    fn la_reduction_ne_casse_pas_la_detection_de_mat() {
        // Profondeur 6 : LMR et coup nul sont tous deux actifs. Un mat forcé
        // doit rester trouvé — une réduction non rattrapée le manquerait.
        assert_eq!(
            best(
                "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
                6
            ),
            "f3f7"
        );
        assert_eq!(
            best(
                "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2",
                6
            ),
            "d8h4"
        );
    }

    #[test]
    fn un_echec_par_le_haut_raccourcit_la_recherche_suivante_d_un_pli() {
        assert_eq!(aspiration_depth(8, 0), 8);
        assert_eq!(aspiration_depth(8, 1), 7);
        assert_eq!(aspiration_depth(8, 3), 5);
        assert_eq!(aspiration_depth(2, 5), 1, "jamais sous un pli");
        assert_eq!(
            consecutive_fail_highs(0, 50, 50),
            1,
            "à bêta, c'est un échec"
        );
        assert_eq!(consecutive_fail_highs(2, 80, 50), 3);
        assert_eq!(consecutive_fail_highs(2, 49, 50), 0, "sinon, tout repart");

        // Le branchement : un pari bien trop bas échoue par le haut, un pari
        // bien trop haut par le bas.
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 0 1");
        let mut bas = search();
        bas.search_root(&b, 6, 8, -400, &mut ardoise());
        assert_eq!(bas.aspiration_depths[..2], [6, 5], "échec par le haut");
        let mut haut = search();
        haut.search_root(&b, 6, 8, 400, &mut ardoise());
        assert_eq!(haut.aspiration_depths[..2], [6, 6], "échec par le bas");
    }

    #[test]
    fn sous_la_profondeur_minimale_la_fenetre_reste_pleine() {
        // Le pari ne doit pas s'appliquer aux premières itérations : même un
        // score précédent absurde doit donner exactement le résultat d'une
        // recherche à fenêtre pleine. Deux instances neuves pour que les deux
        // mesures partent de la même table vide.
        //
        // Le test comparait seulement les scores, ce qui ne prouvait rien : la
        // boucle d'élargissement converge de toute façon vers le score exact.
        // C'est le NOMBRE DE NŒUDS qui distingue les deux chemins — une
        // fenêtre pleine cherche une fois, un pari raté recommence.
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 0 1");

        let mut avec = search();
        let pari = avec.search_root(&b, 4, ASPIRATION_MIN_DEPTH, 4_000, &mut ardoise());
        let mut sans = search();
        let plein = sans.negamax(&b, 4, 0, -INFINITY, INFINITY, &mut ardoise());

        assert_eq!(pari, plein, "le score doit être identique");
        assert_eq!(
            avec.nodes(),
            sans.nodes(),
            "sous la profondeur minimale, aucun pari ne doit être tenté"
        );
    }

    #[test]
    fn autour_dun_score_de_mat_la_fenetre_reste_pleine() {
        // Un mat annoncé ne prédit pas le score de l'itération suivante : la
        // fenêtre étroite n'a rien à y gagner et tout à y perdre.
        //
        // Même correction que le test précédent : c'est le nombre de nœuds qui
        // dit si la garde s'est déclenchée, pas le score.
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 0 1");
        let mut sans = search();
        let plein = sans.negamax(&b, 5, 0, -INFINITY, INFINITY, &mut ardoise());

        // `MATE_THRESHOLD + 1` pince la borne : à `MATE_THRESHOLD` exactement,
        // le score n'est pas encore un mat et le pari reste permis.
        for previous in [MATE - 5, MATE_THRESHOLD + 1, -(MATE_THRESHOLD + 1)] {
            let mut avec = search();
            let pari = avec.search_root(&b, 5, 8, previous, &mut ardoise());
            assert_eq!(pari, plein, "pari {previous} : score");
            assert_eq!(
                avec.nodes(),
                sans.nodes(),
                "pari {previous} : la fenêtre devait rester pleine"
            );
        }
    }

    #[test]
    fn un_pari_faux_converge_tout_de_meme() {
        // Ce que ce test protège, et que son nom dit : **la boucle
        // d'élargissement**. Sans le recentrage du plafond elle tournerait
        // longtemps ; sans l'élargissement géométrique elle ne terminerait pas ;
        // et elle ne doit rendre qu'un score tombé STRICTEMENT dans sa fenêtre,
        // jamais une borne.
        //
        // **Mesuré avec l'élagage par compte désactivé, et c'est délibéré.**
        // Le 16 sept. 2026, C17 a fait tomber ce test : l'assertion
        // `score == reference` comparait une recherche à fenêtre étroite à une
        // recherche à fenêtre pleine, et LMP rend les deux différentes — voir
        // `lelagage_par_compte_rend_le_score_dependant_du_pari`. La propriété
        // que ce test-ci vise n'a jamais été celle-là : c'est la convergence de
        // la boucle, et LMP n'y est qu'un facteur confondant. Le désactiver
        // rend le test PLUS net, pas plus indulgent — la propriété perdue est
        // inscrite dans le test voisin plutôt qu'effacée d'ici.
        // **Ce que ce test N'ASSERTE PLUS, et pourquoi.** Il portait
        // `assert_eq!(score, reference)` — « la fenêtre ne décide pas, elle
        // accélère ». <b>C'est faux, et ça l'était déjà avant PVS.</b> Mesuré
        // le 21 sept. 2026 sur `main`, 153 positions d'une marche seedée et
        // trois paris chacune : LMP désactivé, le score de la boucle diffère
        // de la fenêtre pleine **38 fois sur 459, soit 8,3 %**, écart maximal
        // 100 centièmes de pion. L'assertion passait parce que la position
        // ci-dessous tombe dans les 91,7 % stables.
        //
        // Ce n'était donc pas un garde-fou : c'était un tirage heureux. La
        // propriété mesurée vit maintenant dans le test voisin, qui la compte
        // au lieu de la supposer.
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 0 1");

        for previous in [MATE_THRESHOLD - 1, -(MATE_THRESHOLD - 1), 5_000, -5_000] {
            let mut s = search_sans_lmp();
            let score = s.search_root(&b, 5, 8, previous, &mut ardoise());
            assert!(
                score.abs() < MATE_THRESHOLD,
                "pari {previous} : score {score} hors de toute vraisemblance"
            );
            assert!(
                s.root_best.is_some_and(|mv| b.is_legal(mv)),
                "pari {previous} : aucun coup légal retenu"
            );
        }
    }

    /// Compte, sans LMP puis avec, combien de recherches à fenêtre
    /// d'aspiration rendent un score différent de la fenêtre pleine.
    ///
    /// Un échantillon de positions jouées — une marche pseudo-aléatoire
    /// seedée, donc déterministe — et non une position choisie à la main :
    /// c'est exactement la différence entre mesurer et tomber juste. L'unique
    /// position qui servait de contrôle avant le 21 sept. 2026 était stable,
    /// et l'assertion qu'elle portait était fausse en général.
    fn compte_les_scores_dependants_du_pari() -> (u32, u32) {
        let mut positions = Vec::new();
        for graine in 1..=4u64 {
            let mut etat = (graine * 2_654_435_761) | 1;
            let mut b = Board::default();
            for pli in 0..60 {
                let mut coups = Vec::new();
                b.generate_moves(|set| {
                    coups.extend(set);
                    false
                });
                if coups.is_empty() {
                    break;
                }
                if pli % 15 == 14 && b.checkers().is_empty() {
                    positions.push(b.clone());
                }
                etat ^= etat << 13;
                etat ^= etat >> 7;
                etat ^= etat << 17;
                let mv = coups[(etat as usize) % coups.len()];
                b.play_unchecked(mv);
            }
        }
        // Quatre graines, seize positions, quarante-huit tirages : DIMENSIONNÉ
        // et non deviné. Relevé le 21 sept. 2026 sur `main` — sans LMP 8
        // tirages sur 48, avec LMP 15. Douze graines coûtaient 16 secondes en
        // debug pour la même conclusion ; quatre en coûtent trois.
        assert!(
            positions.len() >= 12,
            "échantillon trop maigre : {} positions",
            positions.len()
        );

        let mut comptes = [0u32; 2];
        for (i, avec_lmp) in [false, true].into_iter().enumerate() {
            let neuve = || {
                if avec_lmp {
                    search()
                } else {
                    search_sans_lmp()
                }
            };
            for b in &positions {
                let reference = neuve().negamax(b, 5, 0, -INFINITY, INFINITY, &mut ardoise());
                for pari in [5_000, -5_000, 0] {
                    if neuve().search_root(b, 5, 8, pari, &mut ardoise()) != reference {
                        comptes[i] += 1;
                    }
                }
            }
        }
        (comptes[0], comptes[1])
    }

    #[test]
    fn lelagage_par_compte_rend_le_score_dependant_du_pari() {
        // **Ce que C17 coûte, inscrit plutôt que subi.** Un élagage vers
        // l'avant qui dépend de l'endroit où les coupures tombent dépend donc
        // de la fenêtre : deux paris d'aspiration différents explorent des
        // arbres différents et rendent des scores différents. Sans LMP le score
        // était le même pour tous les paris ; avec lui il ne l'est plus.
        //
        // Ce test existe pour qu'une session future ne « redécouvre » pas ce
        // fait comme un bug. Il n'affirme pas que c'est bon — seul le SPRT en
        // juge — il affirme que c'est CONNU.
        // **Corrigé DEUX FOIS le 21 sept. 2026, et la seconde fois sur moi.**
        //
        // Ce test portait son affirmation principale sur une seule position :
        // « avec LMP, les trois paris ne rendent pas le même score ». J'ai
        // remplacé son *contrôle* par un comptage sur échantillon après avoir
        // montré que la prémisse du contrôle était fausse — et j'ai laissé
        // l'affirmation principale telle quelle, avec exactement le même
        // défaut. Elle est tombée dès la combinaison suivante, sur la branche
        // qui empile C18 et PVS : `[52, 52, 52]`.
        //
        // C'est attendu, et c'est le point : la dépendance au pari touche
        // **25,1 % des positions** avec LMP. Trois quarts des positions
        // auraient fait échouer cette assertion ; celle-ci tombait dans le bon
        // quart, jusqu'à ce qu'un changement d'arbre l'en fasse sortir.
        //
        // Les deux moitiés du test comptent donc maintenant sur le même
        // échantillon.

        // **Le contrôle, et c'est lui qui a changé le 21 sept. 2026.**
        //
        // Il assertait que SANS LMP le score ne dépend pas du pari, sur cette
        // seule position — censé prouver que l'assertion ci-dessus mesure LMP
        // et non le bruit de la recherche. **La prémisse est fausse** : sur
        // 153 positions d'une marche seedée, LMP désactivé, le score diffère
        // déjà de la fenêtre pleine 8,3 % du temps. Cette position-ci tombait
        // dans les 91,7 % stables, et l'assertion passait par chance.
        //
        // Le contrôle COMPTE donc maintenant au lieu de supposer, sur un
        // échantillon et non sur un point. Ce qu'il affirme est ce que ce test
        // doit protéger : la dépendance au pari **n'est nulle ni avec LMP, ni
        // sans**.
        //
        // **Il n'affirme plus que LMP l'augmente** (D-0121). C'était vrai le
        // 21 sept. 2026, 8,3 % contre 25,1 % à l'échantillon complet. Le
        // 25 déc., sur 1 536 tirages, la dépendance est de sept sur dix des
        // deux côtés, 1 088 sans LMP et 1 095 avec : la comparaison ne tenait
        // plus que par le hasard de seize positions (J-2026-12-25-BP).
        //
        // Les deux bornes sont qualitatives et non chiffrées, délibérément :
        // figer un taux ferait échouer ce test au premier changement de
        // recherche, et c'est le SPRT qui juge les changements de recherche.
        let (sans_lmp, avec_lmp) = compte_les_scores_dependants_du_pari();
        assert!(
            avec_lmp > 0,
            "avec LMP la dépendance au pari devrait être non nulle ({avec_lmp})"
        );
        assert!(
            sans_lmp > 0,
            "sans LMP la dépendance au pari devrait rester non nulle ({sans_lmp}) — \
             si elle est devenue nulle, c'est un fait nouveau sur la recherche, \
             pas un test à réparer"
        );

        // Ce qui tient dans les deux cas, et qui est ce qu'on livre : la boucle
        // rend toujours un coup légal. Une position suffit ici, parce que c'est
        // une propriété du coup rendu et non une propriété de la position.
        let b = board("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 0 1");
        for previous in [5_000, -5_000, 0] {
            let mut s = search();
            s.search_root(&b, 5, 8, previous, &mut ardoise());
            assert!(
                s.root_best.is_some_and(|mv| b.is_legal(mv)),
                "pari {previous} : aucun coup légal retenu"
            );
        }
    }

    #[test]
    fn la_fenetre_etroite_ne_casse_pas_la_detection_de_mat() {
        // Profondeur 6 : aspiration, coup nul et LMR sont tous trois actifs.
        // Un échec par le haut mal rattrapé ferait manquer le mat.
        assert_eq!(
            best(
                "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
                6
            ),
            "f3f7"
        );
        // Mat subi : le score plonge d'une itération à l'autre, donc la fenêtre
        // échoue par le bas. Le coup doit rester le meilleur disponible.
        let position = Position::from_fen("k7/2K5/8/8/8/8/8/1R6 b - - 0 1").unwrap();
        let limits = Limits {
            depth: Some(6),
            ..Limits::default()
        };
        let mut annonces = Vec::new();
        let mv = search()
            .go(&position, &limits, |info| annonces.push(info.score))
            .unwrap();
        assert!(position.board().is_legal(mv));
        assert!(
            matches!(annonces.last(), Some(Score::Mate(n)) if *n < 0),
            "le camp maté doit voir un mat négatif : {annonces:?}"
        );
    }

    #[test]
    fn le_tirage_au_sort_reste_disponible_et_legal() {
        let b = Board::default();
        let a = random_legal_move(&b).unwrap();
        assert_eq!(Some(a), random_legal_move(&b), "doit rester déterministe");
        assert!(b.is_legal(a));
    }

    // ---------------------------------------------------------------------
    // Ce qui suit ferme des trous trouvés par `tools/mutants.sh` : des lignes
    // qu'on pouvait altérer sans qu'un seul test bronche. Toutes portent sur
    // une règle du jeu ou un invariant de recherche, jamais sur un réglage de
    // force — le SPRT juge les seconds, aucun test unitaire ne le peut.
    // ---------------------------------------------------------------------

    #[test]
    fn le_tirage_au_sort_ne_degenere_pas() {
        // `board.hash() | 1` force un état impair. Ce n'est pas cosmétique :
        // zéro est un point fixe de xorshift64, donc un état nul rendrait
        // toujours zéro, donc toujours le premier coup. Remplacer le `|` par
        // un `&` bornerait l'état à {0, 1} et l'adversaire de référence
        // deviendrait presque déterministe — le tournoi de la CI mesurerait
        // alors la victoire contre un adversaire dégénéré, pas contre le
        // hasard.
        assert_eq!(next_random(&mut 0), 0, "zéro est bien un point fixe");

        // La graine se teste directement. Un `&` à la place du `|` bornerait
        // l'état à {0, 1} ; un `^` inverserait le bit au lieu de le poser.
        assert_eq!(random_seed(0), 1, "un hash nul ne doit pas rester nul");
        assert_eq!(random_seed(2), 3, "le bit de poids faible se pose");
        assert_eq!(
            random_seed(3),
            3,
            "et ne s'inverse pas quand il est déjà là"
        );
        assert_eq!(random_seed(u64::MAX), u64::MAX, "le reste est intact");

        // Et le tirage lui-même doit visiter des RANGS différents de la liste.
        // La première version de ce test comptait les cases de départ : elles
        // varient d'une position à l'autre même quand le rang tiré ne varie
        // pas, donc elle ne mesurait rien.
        let mut position = Position::default();
        let mut rangs = std::collections::HashSet::new();
        for _ in 0..20 {
            let board = position.board().clone();
            let mut legaux = Vec::new();
            board.generate_moves(|m| {
                legaux.extend(m);
                false
            });
            let mv = random_legal_move(&board).unwrap();
            rangs.insert(legaux.iter().position(|c| *c == mv).unwrap());
            position.play(mv);
            if board.status() != cozy_chess::GameStatus::Ongoing {
                break;
            }
        }
        assert!(
            rangs.len() >= 8,
            "le tirage doit visiter des rangs variés : {} distinct(s)",
            rangs.len()
        );
    }

    #[test]
    fn le_generateur_pseudo_aleatoire_rend_une_suite_connue() {
        // Valeurs relevées par exécution, jamais dérivées de tête.
        //
        // **La graine doit être dense.** La première version de ce test
        // partait de 1, et deux mutants y survivaient : avec des bits aussi
        // épars, `x ^= x >> 12` et `x |= x >> 12` calculent la même chose,
        // le décalage ne rendant que des zéros. Un XOR ne se distingue d'un
        // OR que sur des bits qui se recouvrent.
        let mut dense = 0xDEAD_BEEF_CAFE_1234_u64;
        assert_eq!(next_random(&mut dense), 9_195_287_788_668_050_452);
        assert_eq!(next_random(&mut dense), 8_999_892_485_905_921_430);

        let mut etat = 1_u64;
        assert_eq!(next_random(&mut etat), 5_180_492_295_206_395_165);
        assert_eq!(next_random(&mut etat), 12_380_297_144_915_551_517);
    }

    #[test]
    fn le_seuil_de_mat_est_une_borne_stricte() {
        // À `MATE_THRESHOLD` exactement, le score est encore des centièmes de
        // pion. Relâcher la comparaison ferait annoncer un mat en 500 coups
        // sur une position ordinaire — un mensonge visible dans l'interface.
        assert_eq!(
            Score::from_internal(MATE_THRESHOLD),
            Score::Cp(MATE_THRESHOLD)
        );
        assert_eq!(
            Score::from_internal(-MATE_THRESHOLD),
            Score::Cp(-MATE_THRESHOLD)
        );
        assert!(matches!(
            Score::from_internal(MATE_THRESHOLD + 1),
            Score::Mate(_)
        ));
    }

    #[test]
    fn la_recherche_voit_une_repetition_de_son_chemin() {
        // `is_repetition` est le seul point où la recherche consulte
        // l'historique. Le remplacer par `false` ne faisait tomber aucun test,
        // alors que la nulle par répétition est une règle du jeu.
        //
        // La fenêtre examinée est bornée par la pendule des cinquante coups et
        // saute le coup de l'adversaire : une position ne peut se répéter que
        // deux demi-coups plus tôt au minimum. D'où la pendule à 4 et les deux
        // entrées intercalaires.
        let mut s = search();
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4 3");
        assert!(!s.is_repetition(&b), "un chemin vide ne répète rien");
        s.path = vec![b.hash(), 0xAAAA, 0xBBBB];
        assert!(s.is_repetition(&b), "la position doit être reconnue");
        s.path = vec![b.hash() ^ 1, 0xAAAA, 0xBBBB];
        assert!(!s.is_repetition(&b), "une autre position ne compte pas");
    }

    #[test]
    fn deux_coups_nuls_de_suite_ne_font_pas_une_repetition() {
        // Chacun passe son tour : la position de départ revient, au même
        // trait, donc avec la même clé. Ce n'est pas une nulle — aucune partie
        // ne peut y arriver. Mesuré en partie, ce cas faisait à lui seul
        // 86,8 % des fausses répétitions (C23).
        let mut s = search();
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4 3");
        s.path = vec![b.hash(), 0xAAAA, b.hash()];
        s.null_marks = vec![1, 2];
        assert!(!s.is_repetition(&b), "deux coups nuls ne répètent rien");
        // Témoin : le même chemin sans coup nul EST une répétition. Sans lui,
        // l'assertion ci-dessus pourrait passer pour une autre raison.
        s.null_marks.clear();
        assert!(s.is_repetition(&b));
    }

    #[test]
    fn une_repetition_ne_traverse_pas_un_coup_nul() {
        // Le cas moins bête : un camp passe, l'autre joue et revient, le
        // premier repasse. Deux coups nuls, SÉPARÉS, et la position d'avant le
        // premier revient — le reste des fausses répétitions mesurées.
        let mut s = search();
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4 3");
        s.path = vec![b.hash(), 0xA1, 0xB2, 0xC3, b.hash()];
        s.null_marks = vec![1, 3];
        assert!(
            !s.is_repetition(&b),
            "la fenêtre s'arrête au dernier coup nul"
        );
        s.null_marks.clear();
        assert!(
            s.is_repetition(&b),
            "témoin : sans coup nul, c'est une répétition"
        );
    }

    #[test]
    fn un_second_coup_nul_ne_rend_pas_une_nulle() {
        // Le même défaut, mais par la recherche elle-même : les tests voisins
        // posent la pile des coups nuls à la main, et ne diraient rien si
        // `negamax` cessait de l'alimenter.
        //
        // Les Blancs ont une dame et une tour de plus. Les Noirs sont au trait
        // juste après un coup nul blanc, avec une tour, donc en droit de passer
        // à leur tour — et leur coup nul recrée la position blanche, au même
        // trait. Sans borne, la recherche y voit une répétition, rend 0, et ce
        // 0 suffit à couper : les Noirs « tiennent la nulle » avec une dame et
        // une tour de moins. Vérifié : l'ancien code rend 0 ici.
        let mut s = search();
        let blancs = board("r3k3/8/8/8/8/8/8/3QK2R w - - 0 1");
        let noirs = blancs.null_move().unwrap();
        s.path = vec![blancs.hash(), noirs.hash()];
        let score = s.negamax(&noirs, 4, 1, -1, 0, &mut ardoise());
        assert!(
            score < 0,
            "les Noirs sont perdus, la recherche a rendu {score}"
        );
        // Et la pile se vide en remontant. Une marque oubliée survivrait à
        // son coup nul et désignerait, plus tard, une position sans rapport :
        // la fenêtre y serait coupée, et de VRAIES répétitions manquées. Ce
        // défaut passait toute la suite avant cette ligne.
        assert!(s.null_marks.is_empty());
    }

    #[test]
    fn une_repetition_apres_le_coup_nul_compte_toujours() {
        // La borne ne doit pas aller plus loin que le coup nul : les positions
        // qui le suivent se répètent entre elles comme n'importe où ailleurs.
        // Un correctif trop zélé — ignorer les répétitions sous un coup nul —
        // ferait tomber ce test.
        let mut s = search();
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4 3");
        s.path = vec![0x11, b.hash(), 0xA1, 0xB2, 0xC3, b.hash()];
        s.null_marks = vec![1];
        assert!(s.is_repetition(&b));
    }

    #[test]
    fn une_echeance_deja_passee_arrete_la_recherche() {
        // Sans cette borne, `go movetime` et `go infinite` ne rendraient la
        // main qu'à l'épuisement de la profondeur. Le test porte sur la
        // comparaison elle-même : une échéance dans le passé doit couper au
        // tout premier contrôle.
        let mut s = search();
        s.hard_deadline = Some(Instant::now() - Duration::from_secs(1));
        s.nodes = 0;
        assert!(s.should_abort(), "une échéance passée arrête tout de suite");
        assert!(s.aborted);
    }

    #[test]
    fn redimensionner_la_table_change_vraiment_sa_taille() {
        // `resize_table` sert l'option UCI `Hash`. La remplacer par une
        // fonction vide laissait l'interface croire qu'elle avait été obéie.
        let mut s = search();
        s.resize_table(1);
        let petite = s.tt.capacity();
        s.resize_table(64);
        assert!(
            s.tt.capacity() > petite,
            "64 Mio doit porter plus d'entrées que 1 Mio ({} contre {})",
            s.tt.capacity(),
            petite
        );
    }

    #[test]
    fn la_prise_en_passant_est_un_coup_tactique() {
        // Le filtre tactique de la quiescence restreint les destinations aux
        // cases occupées par l'adversaire. La prise en passant arrive sur une
        // case VIDE : sans l'ajout explicite de cette case aux cibles, la
        // quiescence ne la verrait jamais. C'est exactement le cas qu'on rate.
        let b = board("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3");
        let prise = cozy_chess::util::parse_uci_move(&b, "e5f6").unwrap();
        let mut buffer = [(NO_MOVE, 0); MAX_MOVES];
        let count = tactical_moves(&b, None, &mut buffer);
        assert!(
            buffer[..count].iter().any(|(mv, _)| *mv == prise),
            "la prise en passant doit figurer parmi les coups tactiques"
        );
    }

    #[test]
    fn le_budget_dhorloge_est_exact() {
        // Sept mutants survivaient dans cette arithmétique, et aucun n'aurait
        // coûté de l'Elo : ils font perdre au TEMPS, ce qu'un SPRT ne
        // distingue pas d'une faiblesse de jeu.
        let pendule = |remaining, increment, movestogo| Limits {
            wtime: Some(remaining),
            winc: Some(increment),
            movestogo,
            ..Limits::default()
        };

        // Une minute, trente coups à jouer, cent millisecondes d'incrément :
        // 60000/30 + 100.
        assert_eq!(
            time_budget_ms(&pendule(60_000, 100, Some(30)), Color::White),
            Some(2_100)
        );
        // Sans `movestogo`, la convention du moteur est quinze coups et trois
        // seizièmes, et l'incrément entier — mesurés, pas choisis : à trente,
        // 48 % de la pendule restait inutilisée en fin de partie.
        // 60000 × 16/243 + 100.
        assert_eq!(
            time_budget_ms(&pendule(60_000, 100, None), Color::White),
            Some(4_050)
        );
        // Et la valeur fournie par l'interface prime sur le défaut : une
        // cadence de tournoi annonce le vrai nombre de coups restants.
        assert_ne!(
            time_budget_ms(&pendule(60_000, 100, Some(30)), Color::White),
            time_budget_ms(&pendule(60_000, 100, None), Color::White)
        );
        // Avant un contrôle annoncé, l'incrément compte pour moitié, et rien
        // d'autre ne bouge.
        assert_eq!(
            time_budget_ms(&pendule(60_000, 0, Some(30)), Color::White),
            Some(2_000)
        );
        // Un seul coup à jouer : toute la pendule, moins la marge.
        assert_eq!(
            time_budget_ms(&pendule(60_000, 0, Some(1)), Color::White),
            Some(59_950)
        );

        // Une pendule presque vide avec un gros incrément : le budget est
        // ramené sous la pendule, jamais au-dessus. Sans le `+`, la
        // soustraction déborderait ; sans la borne, le moteur jouerait
        // dix secondes avec trente millisecondes au compteur.
        assert_eq!(
            time_budget_ms(&pendule(30, 10_000, None), Color::White),
            Some(1)
        );

        // `movetime` court-circuite la pendule, marge de transmission déduite.
        assert_eq!(
            time_budget_ms(
                &Limits {
                    movetime: Some(1_000),
                    wtime: Some(60_000),
                    ..Limits::default()
                },
                Color::White
            ),
            Some(980)
        );
        // Et ne descend jamais à zéro, qui voudrait dire « pas de limite ».
        assert_eq!(
            time_budget_ms(
                &Limits {
                    movetime: Some(5),
                    ..Limits::default()
                },
                Color::White
            ),
            Some(1)
        );

        // La pendule lue est celle du camp au trait.
        let noirs = Limits {
            btime: Some(60_000),
            movestogo: Some(30),
            ..Limits::default()
        };
        assert_eq!(time_budget_ms(&noirs, Color::Black), Some(2_000));
        assert_eq!(
            time_budget_ms(&noirs, Color::White),
            None,
            "sans pendule blanche, rien ne contraint les blancs"
        );

        // Aucune contrainte d'horloge.
        assert_eq!(
            time_budget_ms(
                &Limits {
                    infinite: true,
                    wtime: Some(60_000),
                    ..Limits::default()
                },
                Color::White
            ),
            None,
            "`go infinite` ignore la pendule"
        );
        assert_eq!(
            time_budget_ms(
                &Limits {
                    depth: Some(8),
                    ..Limits::default()
                },
                Color::White
            ),
            None,
            "une recherche à profondeur imposée n'a pas d'échéance"
        );
    }

    #[test]
    fn sans_increment_la_pendule_suit_son_propre_horizon() {
        // Un incrément absent et un incrément nul sont la même pendule. Le
        // nombre s'écrit par son réglage : le test vaut encore pour un binaire
        // bâti avec un autre horizon, et tomberait si les deux s'échangeaient.
        let pendule = |winc| Limits {
            wtime: Some(60_000),
            winc,
            ..Limits::default()
        };
        let attendu = Some(60_000 / u64::from(MOVES_TO_GO_SANS_INCREMENT));
        assert_eq!(time_budget_ms(&pendule(None), Color::White), attendu);
        assert_eq!(time_budget_ms(&pendule(Some(0)), Color::White), attendu);
        // Une milliseconde d'incrément suffit à prendre l'autre horizon.
        let horizon = increment_horizon_sixteenths(INC_HORIZON_SIXTEENTHS);
        for winc in [1, 100] {
            assert_eq!(
                time_budget_ms(&pendule(Some(winc)), Color::White),
                Some(60_000 * 16 / horizon + winc * INC_INCREMENT_PERCENT / 100)
            );
        }
    }

    #[test]
    fn la_part_plate_et_la_dure_suivent_leurs_reglages() {
        // Quinze coups et l'incrément entier : 60000/15 + 1000.
        assert_eq!(flat_budget_ms(60_000, 15, 1_000, 100), 5_000);
        // La moitié s'arrondit vers le bas, comme `increment / 2`.
        assert_eq!(flat_budget_ms(60_000, 12, 101, 50), 5_050);
        // Jamais plus que la pendule moins la marge, jamais zéro.
        assert_eq!(flat_budget_ms(300, 15, 1_000, 100), 250);
        assert_eq!(flat_budget_ms(30, 15, 0, 100), 1);
        // Un incrément absurde sature au lieu de déborder.
        assert_eq!(flat_budget_ms(1_000, 15, u64::MAX, 100), 950);

        // Quatre budgets, tant que la moitié de la pendule les couvre.
        assert_eq!(hard_deadline_ms(5_000, 60_000, 400, 50), 20_000);
        assert_eq!(hard_deadline_ms(12_000, 60_000, 400, 50), 30_000);
        // À cent pour cent de la pendule, la marge seule la borne.
        assert_eq!(hard_deadline_ms(250, 300, 400, 100), 250);
        assert_eq!(hard_deadline_ms(1, 30, 400, 50), 1);
    }

    #[test]
    fn avant_un_controle_lincrement_a_sa_propre_dure() {
        // Les nombres s'écrivent par leurs réglages : le test vaut pour un
        // binaire bâti avec d'autres, et tombe si l'incrément est ignoré ou si
        // la règle déborde sur quarante coups sans incrément.
        let pendule = |increment, movestogo| Limits {
            btime: Some(60_000),
            binc: increment,
            // Le camp au trait seul compte : une pendule blanche sans incrément
            // ne doit rien changer à celle des noirs.
            wtime: Some(60_000),
            movestogo,
            ..Limits::default()
        };
        let dure = |l: &Limits| deadlines_ms(l, Color::Black).map(|d| d.hard);

        let budget = 2_000 + 1_000 * CONTROL_INCREMENT_PERCENT / 100;
        let avec = pendule(Some(1_000), Some(30));
        assert_eq!(time_budget_ms(&avec, Color::Black), Some(budget));
        assert_eq!(dure(&avec), Some(budget * CONTROL_HARD_PERCENT / 100));

        // Témoins : sans incrément, trois budgets, absent comme nul.
        assert_eq!(dure(&pendule(None, Some(30))), Some(6_000));
        assert_eq!(dure(&pendule(Some(0), Some(30))), Some(6_000));

        // À deux coups du contrôle, la réserve prime quelle que soit la dure :
        // la moitié de la part plate du dernier coup, un quart de la pendule.
        assert_eq!(dure(&pendule(Some(1_000), Some(2))), Some(45_000));
    }

    /// La forme neutre, dont un test n'allume qu'un terme.
    const NEUTRE: SoftShape = SoftShape {
        stable: [257, 257],
        score: 0,
        effort: 0,
        drop: 0,
    };

    #[test]
    fn la_forme_neutre_ne_touche_pas_a_la_pendule() {
        for stable in [0, 1, 11, 12, 63] {
            for steady in [0, 5, 10, 63] {
                for effort in [0, 500, 800, 1_000] {
                    for drop in [i32::MIN, -40, 0, 40, i32::MAX] {
                        let factor = soft_factor(&NEUTRE, stable, steady, effort, drop);
                        assert_eq!(factor, FACTOR_ONE);
                    }
                }
            }
        }
    }

    #[test]
    fn chaque_signal_de_la_douce_suit_sa_droite_autour_de_sa_moyenne() {
        let score = SoftShape {
            score: 400,
            ..NEUTRE
        };
        let lire = |steady| soft_factor(&score, 3, steady, 100, 90);
        assert_eq!(
            [lire(0), lire(4), lire(5), lire(10), lire(40)],
            [12_000, 10_400, 10_000, 8_000, 8_000],
            "cinq itérations sans bouger valent un, et rien ne bouge passé dix"
        );

        let effort = SoftShape {
            effort: 250,
            ..NEUTRE
        };
        let lire = |part| soft_factor(&effort, 3, 0, part, 90);
        assert_eq!(
            [lire(0), lire(500), lire(800), lire(1_000)],
            [30_000, 17_500, 10_000, 5_000]
        );

        let drop = SoftShape {
            drop: 100,
            ..NEUTRE
        };
        let lire = |centiemes| soft_factor(&drop, 3, 0, 100, centiemes);
        assert_eq!(
            [lire(-500), lire(-10), lire(0), lire(20), lire(500)],
            [8_000, 9_000, 10_000, 12_000, 12_000]
        );
    }

    #[test]
    fn les_signaux_de_la_douce_se_multiplient_et_restent_bornes() {
        let tous = SoftShape {
            score: 400,
            effort: 250,
            drop: 100,
            ..NEUTRE
        };
        // 1,2 × 1,75 × 1,2.
        assert_eq!(soft_factor(&tous, 3, 0, 500, 20), 25_200);
        // 1,2 × 3 × 1,2 dépasserait quatre ; deux pentes démesurées passeraient
        // sous zéro, et leur produit au-dessus : le plancher reste un quart.
        assert_eq!(soft_factor(&tous, 3, 0, 0, 20), 40_000);
        let folle = SoftShape {
            score: 4_000,
            effort: 2_000,
            ..NEUTRE
        };
        assert_eq!(soft_factor(&folle, 3, 10, 1_000, 0), 2_500);
    }

    #[test]
    fn la_cinquieme_classe_commence_a_douze_iterations_stables() {
        let longue = SoftShape {
            stable: [200, 150],
            ..NEUTRE
        };
        let lire = |stable| soft_factor(&longue, stable, 5, 800, 0);
        assert_eq!(
            [lire(1), lire(7), lire(11), lire(12), lire(40)],
            [10_000, 10_000, 10_000, 7_500, 7_500]
        );
        // Elle se compose avec les signaux, et la borne ne porte que sur eux.
        let ensemble = SoftShape {
            score: -4_000,
            ..longue
        };
        assert_eq!(soft_factor(&ensemble, 12, 10, 800, 0), 22_500);
    }

    #[test]
    fn un_score_est_stable_tant_qu_il_reste_pres_de_sa_moyenne() {
        let mut s = ScoreSteadiness::default();
        let mut suite = Vec::new();
        // Moyennes : 40, 40, 51, 40, 40.
        for score in [40, 41, 62, 30, 41] {
            s.push(score);
            suite.push(s.steps);
        }
        assert_eq!(suite, [1, 2, 3, 4, 5]);
        // À onze d'écart de la moyenne le score tient, à douze non.
        s.push(63);
        assert_eq!((s.average, s.steps), (Some(51), 0), "douze ont bougé");
        s.push(73);
        assert_eq!((s.average, s.steps), (Some(62), 1), "onze, non");
        s.push(38);
        assert_eq!((s.average, s.steps), (Some(50), 0), "vers le bas aussi");
    }

    #[test]
    fn l_effort_cumule_par_coup_et_se_lit_en_pour_mille() {
        let [a, b] = ["e2e4", "d2d4"].map(|m| m.parse::<Move>().unwrap());
        let mut effort = Vec::new();
        assert_eq!(effort_permille(&effort, a), 0, "aucun nœud : aucune part");
        add_effort(&mut effort, a, 300);
        add_effort(&mut effort, b, 100);
        add_effort(&mut effort, a, 600);
        assert_eq!(effort.len(), 2, "un coup cherché deux fois, une ligne");
        assert_eq!(
            (effort_permille(&effort, a), effort_permille(&effort, b)),
            (900, 100)
        );
    }

    #[test]
    fn l_effort_de_la_racine_compte_les_noeuds_de_la_derniere_iteration() {
        let mut s = search();
        let (mut avant, mut dernier) = (0, 0);
        let limits = Limits {
            depth: Some(6),
            ..Limits::default()
        };
        s.go(&Position::startpos(), &limits, |info| {
            dernier = info.nodes - avant;
            avant = info.nodes;
        });
        let total: u64 = s.root_effort.iter().map(|&(_, n)| n).sum();
        assert_eq!(s.root_effort.len(), 20, "les vingt coups du départ");
        // La racine elle-même compte un nœud par fenêtre d'aspiration.
        assert!(
            total < dernier && total + 10 > dernier,
            "{total} nœuds sous les coups, {dernier} en tout"
        );
    }

    #[test]
    fn le_score_d_avant_se_garde_d_un_coup_a_l_autre_et_s_oublie_a_la_partie_suivante() {
        let mut s = search();
        let mut rendu = None;
        let limits = Limits {
            depth: Some(3),
            ..Limits::default()
        };
        s.go(&Position::startpos(), &limits, |info| {
            rendu = Some(info.score);
        });
        assert_eq!(s.last_score.map(Score::from_internal), rendu);
        assert!(rendu.is_some());
        s.clear_table();
        assert_eq!(s.last_score, None);
    }

    #[test]
    fn la_pendule_lit_les_signaux_de_la_derniere_iteration() {
        // Un signal mal branché ne fait rien planter : il donne du temps aux
        // mauvais coups. Chacun se recompte ici de ce que la recherche rapporte.
        let mut s = search();
        let mut dernier = None;
        let mut chercher = |s: &mut Search, fen: &str, depth| {
            let mut iterations = Vec::new();
            let limits = Limits {
                depth: Some(depth),
                ..Limits::default()
            };
            let position = Position::from_fen(fen).unwrap();
            s.go(&position, &limits, |info| {
                let Score::Cp(score) = info.score else {
                    panic!("un mat arrêterait la recherche");
                };
                iterations.push((info.pv[0], score));
            });
            let (coup, score) = *iterations.last().unwrap();
            let stable = iterations.iter().rev().take_while(|i| i.0 == coup).count();
            let mut score_stable = ScoreSteadiness::default();
            for &(_, score) in &iterations {
                score_stable.push(score);
            }
            let sous = |mv: Move| s.root_effort.iter().find(|e| e.0 == mv).unwrap().1;
            let total: u64 = s.root_effort.iter().map(|e| e.1).sum();
            let attendu = Signals {
                stable: u32::try_from(stable).unwrap(),
                steady: score_stable.steps,
                effort: i64::try_from(sous(coup) * 1_000 / total).unwrap(),
                drop: dernier.map_or(0, |dernier: i32| dernier - score),
            };
            dernier = Some(score);
            attendu
        };
        let mut vus = Vec::new();
        for (fen, depth) in [
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                7,
            ),
            (
                "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
                7,
            ),
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
                6,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 10),
        ] {
            let attendu = chercher(&mut s, fen, depth);
            assert_eq!(s.signals, attendu, "{fen}");
            vus.push(attendu);
        }
        // Témoins : aucun signal n'est resté à sa valeur de repos, et le score
        // a baissé comme monté.
        assert_eq!(vus[0].drop, 0, "aucun coup d'avant");
        assert!(vus.iter().all(|v| v.stable != v.steady && v.effort > 0));
        assert!(vus.iter().any(|v| v.drop > 0) && vus.iter().any(|v| v.drop < 0));
    }

    #[test]
    fn la_douce_se_juge_au_facteur_des_signaux() {
        // L'instant est donné, donc rien n'attend : une milliseconde avant
        // l'échéance modulée on continue, à elle on s'arrête.
        let mut s = search();
        s.modulated = true;
        let apres = |s: &Search, ms: u64| s.started + Duration::from_millis(ms);
        let douces = [80_000, 40_000, 20_000, 10_000];
        s.soft_deadlines = Some(douces.map(|ms| apres(&s, ms)));
        s.hard_deadline = Some(apres(&s, 1_000_000));
        let mut facteurs = std::collections::BTreeSet::new();
        for (stable, steady, effort, drop) in [
            (1, 5, 800, 0),
            (3, 0, 800, 0),
            (3, 10, 800, 0),
            (5, 5, 0, 0),
            (5, 5, 1_000, 0),
            (8, 5, 800, 20),
            (8, 5, 800, -20),
            (12, 0, 300, 15),
        ] {
            s.signals = Signals {
                stable,
                steady,
                effort,
                drop,
            };
            let facteur = soft_factor(&SOFT_SHAPE, stable, steady, effort, drop);
            let douce = douces[stability_class(stable)] * u64::from(facteur) / 10_000;
            assert!(!s.soft_passed(apres(&s, douce - 1)), "{:?}", s.signals);
            assert!(s.soft_passed(apres(&s, douce)), "{:?}", s.signals);
            facteurs.insert(facteur);
        }
        assert!(facteurs.len() > 1, "témoin : les signaux pèsent");
        s.soft_deadlines = None;
        assert!(!s.soft_passed(apres(&s, 1_000_000)), "sans pendule");
    }

    #[test]
    fn seule_une_pendule_a_increment_sans_controle_est_modulee() {
        let pendule = Limits {
            wtime: Some(60_000),
            btime: Some(60_000),
            winc: Some(600),
            ..Limits::default()
        };
        assert!(increment_clock(&pendule, Color::White));
        assert!(
            !increment_clock(&pendule, Color::Black),
            "les noirs n'ont pas d'incrément"
        );
        for autre in [
            Limits {
                winc: Some(0),
                ..pendule
            },
            Limits {
                movestogo: Some(20),
                ..pendule
            },
            Limits {
                movetime: Some(500),
                ..pendule
            },
            Limits {
                wtime: None,
                ..pendule
            },
            Limits {
                infinite: true,
                ..pendule
            },
        ] {
            assert!(!increment_clock(&autre, Color::White), "{autre:?}");
            let mut s = search();
            s.modulated = true;
            s.set_deadlines(&autre, Color::White);
            assert!(!s.modulated, "{autre:?}");
        }
        let mut s = search();
        s.set_deadlines(&pendule, Color::White);
        assert!(s.modulated);
    }

    #[test]
    fn une_douce_modulee_part_du_debut_et_ne_passe_pas_la_dure() {
        let mut s = search();
        let apres = |s: &Search, ms| s.started + Duration::from_millis(ms);
        let at = apres(&s, 400);
        assert_eq!(s.modulated_soft(at, 15_000), at, "pas cette pendule");
        s.modulated = true;
        s.hard_deadline = Some(apres(&s, 700));
        assert_eq!(s.modulated_soft(at, FACTOR_ONE), at);
        assert_eq!(s.modulated_soft(at, 15_000), apres(&s, 600));
        assert_eq!(s.modulated_soft(at, 2_500), apres(&s, 100));
        assert_eq!(s.modulated_soft(at, 40_000), apres(&s, 700), "la dure");
    }

    #[test]
    fn l_horizon_se_regle_au_seizieme_de_coup() {
        let quinze = u64::from(MOVES_TO_GO_DEFAUT) * 16;
        assert_eq!(increment_horizon_sixteenths(0), quinze);
        assert_eq!(increment_horizon_sixteenths(-8), quinze - 8);
        assert_eq!(increment_horizon_sixteenths(24), quinze + 24);
        assert_eq!(
            increment_horizon_sixteenths(-10_000),
            16,
            "un coup au moins"
        );
        // Quinze coups et demi : 62 000 / 15,5, plus l'incrément entier.
        assert_eq!(fine_budget_ms(62_000, 248, 1_000, 100), 5_000);
        // Une pendule absurde sature au lieu de déborder.
        assert!(fine_budget_ms(u64::MAX, 240, 0, 100) > 0);
    }

    #[test]
    fn la_douce_change_en_retard_et_jamais_en_avance() {
        let douce = |ours, theirs, percent| behind_soft_ms(1_000, ours, theirs, percent);
        // Trois secondes contre cinq : l'écart relatif vaut 2000/8001, dont
        // les trois quarts partent.
        assert_eq!(douce(3_000, Some(5_000), 75), 813);
        assert_eq!(douce(3_000, Some(5_000), -75), 1_187, "ou s'ajoutent");
        // En avance, à égalité, sans pendule adverse, réglage éteint : rien.
        assert_eq!(douce(5_000, Some(3_000), 75), 1_000);
        assert_eq!(douce(5_000, Some(5_000), 75), 1_000);
        assert_eq!(douce(5_000, None, 75), 1_000);
        assert_eq!(douce(1, Some(900_000), 0), 1_000);
        // Deux pendules à zéro : rien à diviser, et rien ne change.
        assert_eq!(douce(0, Some(0), 75), 1_000);
        assert_eq!(douce(0, None, 75), 1_000);
        // Il en reste un quart, si forte soit la pente ; une pendule absurde
        // sature.
        assert_eq!(douce(1, Some(900_000), 300), 250);
        assert!(behind_soft_ms(u64::MAX, u64::MAX, Some(u64::MAX), 200) > 0);
        behind_soft_ms(u64::MAX, 0, Some(u64::MAX), -200);
    }

    #[test]
    fn le_retard_a_la_pendule_ne_touche_ni_la_dure_ni_les_autres_pendules() {
        // Écrit par le réglage : le test vaut éteint comme allumé.
        let pendule = |wtime, btime, winc, movestogo| Limits {
            wtime: Some(wtime),
            btime: Some(btime),
            winc: Some(winc),
            binc: Some(winc),
            movestogo,
            ..Limits::default()
        };
        let lire = |l: &Limits, side| deadlines_ms(l, side).unwrap();
        let egal = lire(&pendule(3_000, 3_000, 80, None), Color::White);
        let retard = lire(&pendule(3_000, 5_000, 80, None), Color::White);
        let avance = lire(&pendule(3_000, 1_000, 80, None), Color::White);
        assert_eq!(avance, egal, "l'avance ne se dépense pas");
        assert_eq!(retard.hard, egal.hard, "la dure ne lit que notre pendule");
        assert_eq!(
            retard.soft,
            egal.soft
                .map(|soft| behind_soft_ms(soft, 3_000, Some(5_000), INC_BEHIND_PERCENT)),
        );
        // Le camp au trait est bien celui dont la pendule retarde.
        assert_eq!(
            lire(&pendule(5_000, 3_000, 80, None), Color::Black),
            retard,
            "les noirs lisent la pendule des blancs"
        );
        for (winc, movestogo) in [(80, Some(20)), (0, None)] {
            assert_eq!(
                lire(&pendule(3_000, 5_000, winc, movestogo), Color::White),
                lire(&pendule(3_000, 3_000, winc, movestogo), Color::White)
            );
        }
    }

    #[test]
    fn les_echeances_laissent_finir_une_iteration_entamee() {
        // C24 : la dure loin du budget, pour qu'une itération entamée ne soit
        // presque jamais jetée. C25 : la douce dépend de la stabilité du coup,
        // de 1,829 budget quand il vient de changer à 0,266 quand il est
        // stable depuis sept itérations. T-0149 : la dure à quatre budgets,
        // que T-0190 porte à 4,06 avec incrément.
        let pendule = Limits {
            wtime: Some(60_000),
            winc: Some(600),
            ..Limits::default()
        };
        assert_eq!(time_budget_ms(&pendule, Color::White), Some(4_550));
        assert_eq!(
            deadlines_ms(&pendule, Color::White),
            Some(DeadlinesMs {
                soft: [8_321, 4_076, 2_270, 1_210],
                hard: 18_473
            })
        );

        // La pendule lue est celle du camp au trait.
        let noirs = Limits {
            btime: Some(24_000),
            ..Limits::default()
        };
        assert_eq!(
            deadlines_ms(&noirs, Color::Black),
            Some(DeadlinesMs {
                soft: [2_190, 1_062, 615, 308],
                hard: 4_800
            })
        );

        // La dure reste bornée par la pendule : à 300 ms, elle n'en prend pas
        // plus de 49 % quel que soit l'incrément — et aucune douce ne la
        // dépasse.
        let serre = Limits {
            wtime: Some(300),
            winc: Some(1_000),
            ..Limits::default()
        };
        assert_eq!(
            deadlines_ms(&serre, Color::White),
            Some(DeadlinesMs {
                soft: [147, 147, 124, 66],
                hard: 147
            })
        );

        // Un temps imposé se respecte : la douce à sa moitié, la dure au
        // temps demandé, quelle que soit la stabilité.
        let impose = Limits {
            movetime: Some(1_000),
            ..Limits::default()
        };
        assert_eq!(
            deadlines_ms(&impose, Color::White),
            Some(DeadlinesMs {
                soft: [490; STABILITY_CLASSES],
                hard: 980
            })
        );

        // Sans pendule, pas d'échéance.
        assert_eq!(
            deadlines_ms(
                &Limits {
                    infinite: true,
                    ..Limits::default()
                },
                Color::White
            ),
            None
        );
    }

    #[test]
    fn a_lapproche_dun_controle_la_dure_laisse_leur_part_aux_coups_suivants() {
        // C26 : dix secondes à la pendule, sans incrément, à N coups d'un
        // contrôle annoncé. Chacun des N − 1 coups suivants garde au moins la
        // moitié de sa part plate, 10 000 / N.
        let avant_controle = |movestogo| Limits {
            wtime: Some(10_000),
            movestogo: Some(movestogo),
            ..Limits::default()
        };
        let attendu = [
            // Le dernier coup avant le contrôle : rien à protéger après lui,
            // la marge seule — témoin, inchangé par C26.
            (1, [9_950, 8_805, 5_104, 2_557], 9_950),
            // Avant C26, la dure valait 9 950 aux deux coups suivants : le
            // 40ᵉ se jouait avec 50 ms. La douce du coup instable, 1,825
            // budget, reste sous la dure.
            (2, [7_500, 4_425, 2_565, 1_285], 7_500),
            (3, [6_082, 2_949, 1_709, 856], 6_666),
            (4, [4_562, 2_212, 1_282, 642], 6_250),
            // À cinq coups, trois budgets laissent déjà la moitié : la borne
            // tombe pile sur la dure de C25 — témoin, inchangé.
            (5, [3_650, 1_770, 1_026, 514], 6_000),
        ];
        for (movestogo, soft, hard) in attendu {
            assert_eq!(
                deadlines_ms(&avant_controle(movestogo), Color::White),
                Some(DeadlinesMs { soft, hard }),
                "movestogo {movestogo}"
            );
        }

        // La garantie elle-même, sur une grille : ce que la dure laisse
        // couvre la moitié de la part plate de chaque coup suivant.
        for movestogo in 2..=60_u32 {
            for remaining in [700, 10_000, 123_457, 900_000] {
                let limits = Limits {
                    btime: Some(remaining),
                    movestogo: Some(movestogo),
                    ..Limits::default()
                };
                let Some(deadlines) = deadlines_ms(&limits, Color::Black) else {
                    panic!("une pendule donne des échéances");
                };
                let n = u64::from(movestogo);
                assert!(
                    (remaining - deadlines.hard) * 2 * n >= remaining * (n - 1),
                    "movestogo {movestogo}, pendule {remaining} : dure {}",
                    deadlines.hard
                );
            }
        }

        // Sans `movestogo`, les quinze coups du défaut sont un horizon, pas un
        // contrôle : la réserve ne s'applique pas. À 300 ms et une seconde
        // d'incrément, elle rendrait 160 ; la dure est à 147, 49 % de la
        // pendule.
        let serre = Limits {
            wtime: Some(300),
            winc: Some(1_000),
            ..Limits::default()
        };
        assert_eq!(
            deadlines_ms(&serre, Color::White).map(|d| d.hard),
            Some(147)
        );
    }

    #[test]
    fn la_classe_de_stabilite_suit_les_bornes_de_la_sonde() {
        // Les probabilités de `SOFT_PERMILLE` ont été mesurées par classe :
        // déplacer une borne ferait appliquer à une classe la douce d'une
        // autre, sans que rien d'autre ne bronche.
        let classes: Vec<usize> = (1..=9).map(stability_class).collect();
        assert_eq!(classes, [0, 1, 1, 2, 2, 2, 3, 3, 3]);
        assert_eq!(stability_class(0), 0, "avant tout coup, rien n'est stable");
        assert_eq!(stability_class(u32::MAX), 3);
        // Plus le coup est stable, plus tôt tombe la douce.
        assert!(SOFT_PERMILLE.windows(2).all(|w| w[0] > w[1]));
        assert!(SOFT_PERMILLE[0] < HARD_PERCENT * 10);
    }

    #[test]
    fn la_douce_en_vigueur_est_celle_de_la_stabilite_du_coup() {
        // Seule la douce du coup qui vient de changer est dans le futur : la
        // recherche doit continuer tant que le coup change, et s'arrêter à la
        // PREMIÈRE itération qui le confirme. Si `iterate` ignorait la
        // stabilité, ou ne la tenait plus à jour, elle irait au bout de la
        // profondeur ; si elle la surestimait, elle s'arrêterait dès la
        // première itération.
        let position = Position::startpos();
        let mut s = search();
        s.started = Instant::now();
        s.path = position.history().to_vec();
        let passe = Instant::now() - Duration::from_secs(1);
        let futur = Instant::now() + Duration::from_secs(3_600);
        s.soft_deadlines = Some([futur, passe, passe, passe]);
        let profondeur = 12;
        let mut coups = Vec::new();
        let mut a = Slate::stack();
        s.iterate(position.board(), profondeur, &mut a, &mut |info: &Info| {
            coups.push(info.pv[0]);
        });

        assert!(
            coups.len() >= 2,
            "arrêtée avant de pouvoir confirmer un coup"
        );
        let dernier = coups.len() - 1;
        for i in 1..dernier {
            assert_ne!(
                coups[i],
                coups[i - 1],
                "le coup était confirmé à l'itération {} et la recherche a continué",
                i + 1
            );
        }
        if coups.len() < profondeur as usize {
            assert_eq!(
                coups[dernier],
                coups[dernier - 1],
                "arrêtée sans que le coup soit confirmé"
            );
        }
    }

    #[test]
    fn lecheance_douce_precede_toujours_la_dure() {
        // Si la douce passait après la dure, elle ne se déclencherait jamais :
        // chaque itération irait au bout du budget et serait jetée, et le
        // moteur jouerait le coup de l'itération PRÉCÉDENTE.
        let mut s = search();
        s.set_deadlines(
            &Limits {
                wtime: Some(60_000),
                ..Limits::default()
            },
            Color::White,
        );
        let (douces, dure) = (s.soft_deadlines.unwrap(), s.hard_deadline.unwrap());
        for douce in douces {
            assert!(douce < dure, "chaque échéance douce doit précéder la dure");
        }
    }

    #[test]
    fn une_pendule_genereuse_ne_bride_pas_lapprofondissement() {
        // L'échéance douce interrompt l'approfondissement quand plus de la
        // moitié du budget est consommée. Inverser sa comparaison la ferait
        // se déclencher tant que le budget N'EST PAS dépassé : le moteur
        // s'arrêterait à la profondeur 1 dès qu'une pendule est présente, et
        // jouerait toute une partie en un ply — sans rien signaler.
        //
        // Aucun test ne voyait ça : ceux du budget vérifient qu'on s'arrête à
        // temps, jamais qu'on ne s'arrête pas trop tôt.
        let limits = Limits {
            depth: Some(6),
            movetime: Some(10_000),
            ..Limits::default()
        };
        let mut atteinte = 0;
        search().go(&Position::startpos(), &limits, |info| {
            atteinte = atteinte.max(info.depth);
        });
        assert_eq!(
            atteinte, 6,
            "dix secondes pour six plies depuis la position initiale : \
             l'approfondissement doit aller au bout"
        );
    }

    #[test]
    fn un_mat_au_fond_de_larbre_rend_le_score_exact() {
        // Le mat détecté PAR NEGAMAX, et non par la quiescence. Les tests de
        // mat existants cherchent à faible profondeur : le mat y tombe à
        // `depth <= 0`, donc dans la quiescence, et la branche de negamax
        // n'était jamais exécutée. Deux mutants y survivaient — l'un
        // supprimait le signe et faisait d'une position matée un gain écrasant.
        //
        // Positions vérifiées par exécution : la première rend `Won` avec zéro
        // coup légal et un roi en échec, la seconde `Drawn` avec zéro coup et
        // aucun échec.
        let mut s = search();
        let mut a = ardoise();

        let mat = board("7k/5QQ1/8/8/8/8/8/7K b - - 0 1");
        assert_eq!(
            s.negamax(&mat, 3, 2, -INFINITY, INFINITY, &mut a),
            -MATE + 2,
            "un mat vaut -(MATE - ply), et le ply compte depuis la racine"
        );
        assert_eq!(
            s.negamax(&mat, 3, 5, -INFINITY, INFINITY, &mut a),
            -MATE + 5,
            "un mat plus lointain vaut moins cher"
        );

        let pat = board("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        assert_eq!(
            s.negamax(&pat, 3, 2, -INFINITY, INFINITY, &mut a),
            DRAW,
            "zéro coup sans échec est un pat, pas un mat"
        );
    }

    /// B-0121 : la quiescence voit le pat. Le même pat que ci-dessus, roi
    /// noir seul, et un autre avec un pion bloqué : sans capture à jouer, la
    /// quiescence rendait l'évaluation d'un camp sans coup — écrasante contre
    /// lui au premier — au lieu de la nulle. Témoin : le même roi et le même pion, le roi
    /// libre de bouger, rend son évaluation, pas zéro.
    #[test]
    fn la_quiescence_voit_le_pat() {
        let mut s = search();
        for fen in [
            "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",
            "k7/p1K5/P7/8/8/8/8/8 b - - 0 1",
        ] {
            let pat = board(fen);
            assert_eq!(pat.status(), cozy_chess::GameStatus::Drawn, "{fen}");
            assert_ne!(
                stand_pat(fen),
                DRAW,
                "{fen} : le témoin doit valoir autre chose"
            );
            assert_eq!(
                s.quiescence(&pat, -INFINITY, INFINITY, 1, &mut ardoise()),
                DRAW,
                "{fen} : zéro coup sans échec est un pat"
            );
        }
        let libre = "k7/p7/P7/8/8/8/8/7K b - - 0 1";
        assert_eq!(board(libre).status(), cozy_chess::GameStatus::Ongoing);
        assert_eq!(
            s.quiescence(&board(libre), -INFINITY, INFINITY, 1, &mut ardoise()),
            stand_pat(libre),
            "un roi qui peut bouger n'est pas pat"
        );
    }

    /// B-0108 sur B-0121 : au pat, la quiescence rend la nulle et n'écrit
    /// rien dans la table. La borne supérieure qu'elle y écrit quand aucun
    /// coup ne reste serait fausse ici, la nulle pouvant la dépasser. Le
    /// témoin, un roi qui peut bouger, y écrit la sienne.
    #[test]
    fn la_quiescence_n_ecrit_rien_au_pat() {
        let mut s = search();
        let pat = board("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        assert_eq!(
            s.quiescence(&pat, -INFINITY, INFINITY, 1, &mut ardoise()),
            DRAW
        );
        assert!(s.tt.probe(pat.hash(), 1).is_none(), "le pat n'écrit rien");
        let libre = board("k7/p7/P7/8/8/8/8/7K b - - 0 1");
        let score = s.quiescence(&libre, -INFINITY, INFINITY, 1, &mut ardoise());
        let hit = s.tt.probe(libre.hash(), 1);
        assert_eq!(
            hit.map(|hit| (hit.bound, hit.score)),
            Some((Bound::Upper, score))
        );
    }

    /// B-0121, le cas réel : prendre la dernière pièce adverse pate. Les
    /// Blancs, au trait, n'ont qu'une capture, Dxf7, qui laisse le roi noir
    /// sans coup. L'ancienne quiescence la croyait gagnante — l'évaluation
    /// d'une dame contre un roi seul, au-dessus de celle d'une dame contre une
    /// tour ; elle vaut la nulle, et la quiescence se tient à son évaluation.
    /// À la profondeur 1, la recherche ne la joue plus : c'est la feuille
    /// d'horizon qui la voyait gagnante.
    #[test]
    fn prendre_la_derniere_piece_qui_pate_ne_gagne_rien() {
        let fen = "7k/5r2/8/8/8/8/8/K4Q2 w - - 0 1";
        let b = board(fen);
        let mut captures = Vec::new();
        b.generate_moves(|set| {
            captures.extend(
                set.into_iter()
                    .filter(|&mv| captured_piece(&b, mv).is_some()),
            );
            false
        });
        assert_eq!(captures, ["f1f7".parse::<Move>().unwrap()]);
        let mut apres = b.clone();
        apres.play_unchecked(captures[0]);
        assert_eq!(apres.status(), cozy_chess::GameStatus::Drawn);
        assert!(stand_pat(fen) > 0, "la dame contre la tour mène");

        let score = search().quiescence(&b, -INFINITY, INFINITY, 1, &mut ardoise());
        assert_eq!(
            score,
            stand_pat(fen),
            "le pat ne vaut rien de plus que zéro"
        );
        assert_ne!(best(fen, 1), "f1f7", "la recherche pate à l'horizon");
    }

    /// Le filtre du pat de la quiescence : seul le roi peut bouger hors des
    /// captures. Une pièce, ou un pion qui avance d'une case, dans chaque sens
    /// selon le camp, l'écartent ; le pion bloqué devant, non, et la case
    /// derrière lui ne compte pas.
    #[test]
    fn seul_le_roi_bouge_sans_piece_ni_avance_de_pion() {
        for (fen, attendu) in [
            ("7k/8/8/8/8/8/8/K7 w - - 0 1", true),
            ("7k/8/8/8/8/8/8/KN6 w - - 0 1", false),
            ("7k/8/8/4p3/4P3/4K3/8/8 w - - 0 1", true),
            ("7k/8/8/8/4P3/4K3/8/8 w - - 0 1", false),
            ("8/8/4k3/4p3/4P3/8/8/K7 b - - 0 1", true),
            ("8/8/4k3/4p3/8/8/8/K7 b - - 0 1", false),
        ] {
            assert_eq!(only_king_moves_quietly(&board(fen)), attendu, "{fen}");
        }
    }

    /// C27 : ce qui est stocké dans la table reste dans ±MATE, même quand un
    /// mat trouvé ailleurs fait hériter aux nœuds profonds une borne qu'ils ne
    /// peuvent pas atteindre. Les Noirs, au trait, sont matés en un quoi
    /// qu'ils jouent : la première réponse trouvée fait de `MATE - 2` l'alpha
    /// des nœuds blancs du ply 3, où `MATE - 4` est le mieux atteignable, et
    /// la quiescence rendait cette borne comme un score.
    ///
    /// Témoin, dans les deux profils : sans l'élagage par distance au mat, la
    /// table porte −30 002 — en release la valeur est stockée telle quelle, en
    /// debug l'assertion de `pack_data` panique. La position vient d'une
    /// partie du générateur NNUE, dont les tests l'ont rencontrée.
    #[test]
    fn une_borne_de_mat_heritee_ne_sort_jamais_de_la_plage() {
        let mut s = search();
        let position = Position::from_fen("5Q2/R4B1k/1p6/4P1pp/8/4K3/1BP3PP/8 b - - 0 34").unwrap();
        let limits = Limits {
            depth: Some(9),
            ..Limits::default()
        };
        let mut last = None;
        s.go(&position, &limits, |info| last = Some(info.score));
        assert_eq!(last, Some(Score::Mate(-1)), "matés en un, quoi qu'on joue");
        let stored = s.tt.max_abs_stored_score();
        assert!(stored <= MATE, "score stocké hors de ±MATE : {stored}");
    }

    // Le test ci-dessus est une partie, et une partie ne voit que les bornes
    // qu'elle traverse : le crible du 25 sept. 2026 laissait survivre sept
    // mutants sur onze dans l'élagage par distance au mat. Les bornes se
    // testent donc par leur valeur, et la garde de la racine par son effet.

    #[test]
    fn la_fenetre_ne_promet_que_le_mat_atteignable() {
        // Au ply 3 : au pire maté ici même, au mieux matant au ply 4.
        assert_eq!(
            mate_distance_window(-INFINITY, INFINITY, 3),
            (-MATE + 3, MATE - 4)
        );
        // Les deux bornes suivent le ply.
        assert_eq!(
            mate_distance_window(-INFINITY, INFINITY, 1),
            (-MATE + 1, MATE - 2)
        );
        assert_eq!(
            mate_distance_window(-INFINITY, INFINITY, 8),
            (-MATE + 8, MATE - 9)
        );
        // Sans mat dans la fenêtre, rien ne bouge — c'est pourquoi le banc
        // est identique au nœud près.
        assert_eq!(mate_distance_window(-120, 350, 5), (-120, 350));
    }

    #[test]
    fn a_la_racine_la_fenetre_n_est_jamais_bornee() {
        // Une fenêtre au-dessus de tout mat atteignable : hors racine, le
        // bornage la vide et `negamax` rend `alpha` sans rien chercher.
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut temoin = search();
        temoin.negamax(&b, 2, 1, MATE - 1, INFINITY, &mut ardoise());
        assert_eq!(
            temoin.nodes, 0,
            "témoin : au ply 1, la fenêtre vide coupe tout"
        );

        // À la racine il faut un coup à jouer : la recherche a lieu.
        let mut s = search();
        s.negamax(&b, 2, 0, MATE - 1, INFINITY, &mut ardoise());
        assert!(s.nodes > 0, "la racine n'a rien cherché");
    }

    // ---- Une nulle se détecte à l'intérieur ET à l'horizon (C22) ----
    //
    // Même leçon que le mat : deux branches, et un test qui n'en couvre
    // qu'une laisse l'autre fausse sans bruit. Le test de nulle était placé
    // APRÈS l'aiguillage vers la quiescence, donc invisible à `depth <= 0`.
    // L'arbitre l'avait signalé des centaines de fois — « PV continues after
    // threefold repetition » — et personne n'avait lu l'avertissement.
    //
    // Chaque test porte un TÉMOIN : la même position hors de la règle doit
    // valoir autre chose que zéro. Sans lui, une position qui vaudrait déjà
    // zéro ferait passer le test quelle que soit la branche empruntée — un
    // test vrai qui ne mesure rien.

    #[test]
    fn une_repetition_se_voit_aussi_a_lhorizon() {
        // Les blancs ont une dame de plus : la quiescence rend ~900, jamais 0.
        let b = board("7k/8/8/8/8/8/8/1Q5K w - - 4 3");
        let mut a = ardoise();

        let mut temoin = search();
        assert!(
            temoin.negamax(&b, 0, 1, -INFINITY, INFINITY, &mut a) > 500,
            "témoin : sans répétition, la position ne vaut pas zéro"
        );

        // Le dernier élément du chemin est la position courante elle-même,
        // comme dans la recherche, qui empile l'enfant avant de descendre.
        let mut s = search();
        s.path = vec![b.hash(), 0xAAAA, b.hash()];
        assert_eq!(
            s.negamax(&b, 0, 1, -INFINITY, INFINITY, &mut a),
            DRAW,
            "à l'horizon, une répétition est une nulle — pas une évaluation"
        );
        assert_eq!(
            s.negamax(&b, 1, 1, -INFINITY, INFINITY, &mut a),
            DRAW,
            "à l'intérieur aussi, comme avant"
        );
    }

    #[test]
    fn la_regle_des_cinquante_coups_se_voit_aussi_a_lhorizon() {
        let mut a = ardoise();
        let temoin = board("7k/8/8/8/8/8/8/1Q5K w - - 99 80");
        assert!(
            search().negamax(&temoin, 0, 1, -INFINITY, INFINITY, &mut a) > 500,
            "témoin : à 99 demi-coups, la partie continue"
        );
        let b = board("7k/8/8/8/8/8/8/1Q5K w - - 100 80");
        assert_eq!(
            search().negamax(&b, 0, 1, -INFINITY, INFINITY, &mut a),
            DRAW,
            "à 100 demi-coups, c'est nul — à l'horizon comme ailleurs"
        );
        assert_eq!(
            search().negamax(&b, 2, 1, -INFINITY, INFINITY, &mut a),
            DRAW,
            "et à l'intérieur"
        );
    }

    #[test]
    fn un_mat_au_centieme_demi_coup_reste_un_mat() {
        // Mat du couloir, donné au centième demi-coup. Le mat termine la
        // partie à l'instant où il est donné ; la règle des cinquante coups
        // demande qu'on la réclame. Rendre cette position nulle ferait jouer
        // au moteur, du côté qui mate, un coup qu'il croirait sans valeur, et
        // du côté maté, une ligne perdue qu'il croirait tenir.
        let mut a = ardoise();
        let mat = board("3R2k1/5ppp/8/8/8/8/5PPP/6K1 b - - 100 80");
        assert_eq!(
            search().negamax(&mat, 3, 2, -INFINITY, INFINITY, &mut a),
            -MATE + 2,
            "à l'intérieur, le mat l'emporte sur la règle des cinquante coups"
        );
        assert_eq!(
            search().negamax(&mat, 0, 2, -INFINITY, INFINITY, &mut a),
            -MATE + 2,
            "à l'horizon aussi"
        );

        // Le contre-cas : en échec mais PAS mat — le roi s'échappe en g7.
        // L'exception ne vaut que pour le mat ; ici la règle s'applique.
        let echec = board("3R3k/7p/8/8/8/8/5PPP/6K1 b - - 100 80");
        assert_eq!(
            search().negamax(&echec, 3, 2, -INFINITY, INFINITY, &mut a),
            DRAW,
            "un simple échec ne suspend pas la règle des cinquante coups"
        );
    }

    #[test]
    fn un_echec_au_centieme_demi_coup_est_nul_meme_quand_la_parade_remet_la_pendule_a_zero() {
        // Le contre-cas ci-dessus ne distingue pas « échec ET pas de coup »
        // de « échec OU pas de coup » : son roi s'échappe par un coup
        // tranquille, la pendule court encore, et la nulle arrive un ply plus
        // tard — même score. Le balayage de mutation du 24 sept. 2026 l'a
        // montré : `&&` en `||` dans `is_checkmate` survivait. Ici la seule
        // parade est une PRISE, qui remet la pendule à zéro : sans la règle au
        // nœud même, les noirs gagnent une tour. Position validée par
        // exécution : un seul coup légal, d2d8.
        let mut a = ardoise();
        let temoin = board("3R3k/6pp/8/8/8/8/3r1PPP/6K1 b - - 99 80");
        assert!(
            search().negamax(&temoin, 3, 2, -INFINITY, INFINITY, &mut a) > 300,
            "témoin : à 99 demi-coups, la prise de la tour gagne"
        );
        let b = board("3R3k/6pp/8/8/8/8/3r1PPP/6K1 b - - 100 80");
        assert_eq!(
            search().negamax(&b, 3, 2, -INFINITY, INFINITY, &mut a),
            DRAW,
            "en échec sans être mat, à 100 demi-coups, c'est nul — au nœud même"
        );
    }

    #[test]
    fn les_marges_suivent_l_echelle_de_l_evaluation_qui_joue() {
        // B8 : l'aspiration et l'élagage delta ont été posés en unités de la
        // faite main ; au réseau, ils prennent le facteur de
        // `NETWORK_MARGIN_PERCENT`, et la faite main garde les siennes au bit
        // près — le banc et les tests de recherche n'en bougent pas.
        let mut s = search();
        assert_eq!(s.scaled_margin(ASPIRATION_DELTA), 9, "faite main : intacte");
        assert_eq!(s.scaled_margin(1_000), 1_000, "faite main : intacte");
        s.set_network(Some(Arc::new(crate::nnue::testing::random_network(1))));
        assert_eq!(s.scaled_margin(ASPIRATION_DELTA), 25, "réseau : 9 × 2,85");
        assert_eq!(s.scaled_margin(1_000), 2_850, "réseau : 1 000 × 2,85");
        s.set_network(None);
        assert_eq!(
            s.scaled_margin(ASPIRATION_DELTA),
            9,
            "retour à la faite main"
        );
    }

    #[test]
    fn l_elagage_delta_compte_la_piece_prise_a_l_echelle_du_reseau() {
        // Le cavalier prend le pion d5. À la faite main, `alpha` au ras de
        // `stand_pat + gain + DELTA_MARGIN` : la prise ne peut pas le
        // rejoindre, elle s'élague. Au réseau, le même pion vaut 2,85 fois
        // plus : elle ne s'élague plus.
        let b = board("4k3/8/8/3p4/8/4N3/8/4K3 w - - 0 1");
        let mv = Move {
            from: Square::E3,
            to: Square::D5,
            promotion: None,
        };
        let mut s = search();
        let gain =
            s.params.mg_value[Piece::Pawn as usize].max(s.params.eg_value[Piece::Pawn as usize]);
        let stand_pat = -1_000;
        let alpha = stand_pat + gain + DELTA_MARGIN;
        assert!(
            s.delta_prunable(&b, mv, false, stand_pat, alpha),
            "faite main : élaguée"
        );
        assert!(
            !s.delta_prunable(&b, mv, false, stand_pat, alpha - 1),
            "témoin : sous le seuil, elle ne s'élague pas"
        );
        s.set_network(Some(Arc::new(crate::nnue::testing::random_network(1))));
        assert!(
            !s.delta_prunable(&b, mv, false, stand_pat, alpha),
            "réseau : le pion compte 2,85 fois, la prise reste"
        );
        let seuil = stand_pat + (gain + DELTA_MARGIN) * NETWORK_MARGIN_PERCENT / 100;
        assert!(
            s.delta_prunable(&b, mv, false, stand_pat, seuil),
            "réseau : au ras du seuil mis à l'échelle"
        );
        assert!(
            !s.delta_prunable(&b, mv, false, stand_pat, seuil - 1),
            "réseau : juste sous lui"
        );
    }

    #[test]
    fn jamais_de_nulle_a_la_racine_meme_au_centieme_demi_coup() {
        // Au centième demi-coup la position est nulle PAR RÈGLE — pour qui la
        // réclame. À la racine, le moteur doit jouer : prendre la dame remet
        // la pendule à zéro et gagne. Appliquer la règle à la racine rendrait
        // une nulle sans coup, aucune itération ne s'achèverait, et `go`
        // jouerait le premier coup légal venu. Le balayage de mutation du
        // 24 sept. 2026 l'a montré : `ply > 0` en `ply >= 0` survivait.
        // Position validée par exécution : 17 coups légaux, d1d5 gagne.
        assert_eq!(best("4k3/8/8/3q4/8/8/8/3QK3 w - - 100 80", 3), "d1d5");

        let position = Position::from_fen("4k3/8/8/3q4/8/8/8/3QK3 w - - 100 80").unwrap();
        let limits = Limits {
            depth: Some(3),
            ..Limits::default()
        };
        let mut scores = Vec::new();
        search().go(&position, &limits, |info| scores.push(info.score));
        assert!(
            matches!(scores.last(), Some(Score::Cp(cp)) if *cp > 500),
            "la racine se cherche et rend le gain : {scores:?}"
        );
    }

    #[test]
    fn une_nulle_compte_pour_un_noeud() {
        // Le test de nulle passe AVANT l'aiguillage vers la quiescence et
        // avant l'incrément de `negamax`, qui comptent chacun leur nœud : sans
        // le sien, une position nulle ne compterait plus du tout. Rien
        // d'autre ne le voit — le banc à la profondeur 5 ne passe jamais par
        // cette branche, et rend 31 637 nœuds avec ou sans l'incrément
        // (mesuré le 24 sept. 2026). Or un nombre de nœuds est ce que lisent
        // `go nodes`, le banc et chaque comparaison d'arbre de ce dépôt.
        let b = board("7k/8/8/8/8/8/8/1Q5K w - - 4 3");
        let mut a = ardoise();
        for profondeur in [0, 1] {
            let mut s = search();
            s.path = vec![b.hash(), 0xAAAA, b.hash()];
            assert_eq!(
                s.negamax(&b, profondeur, 1, -INFINITY, INFINITY, &mut a),
                DRAW
            );
            assert_eq!(
                s.nodes(),
                1,
                "profondeur {profondeur} : une nulle est un nœud visité, ni plus ni moins"
            );
        }
    }

    // ---- Lazy SMP (B6) ----
    //
    // Plusieurs fils sont NON DÉTERMINISTES par nature : l'ordonnanceur
    // décide qui écrit le premier dans la table. Ces tests n'assertent donc
    // jamais un arbre ni un score, seulement ce qui doit tenir quel que soit
    // l'ordre — un coup légal, un arrêt, un compte de nœuds. Avec un seul fil,
    // le banc garde l'arbre au nœud près, comme avant.

    #[test]
    fn un_seul_fil_ne_cree_aucun_auxiliaire() {
        let mut s = search();
        assert_eq!((s.threads(), s.helpers.len()), (1, 0));

        s.set_threads(3);
        assert_eq!((s.threads(), s.helpers.len()), (3, 2));

        s.set_threads(0);
        assert_eq!((s.threads(), s.helpers.len()), (1, 0), "borné à un fil");

        // La borne haute se vérifie sur la fonction pure : la traverser par
        // `set_threads` créerait mille auxiliaires, ~4,7 Gio.
        assert_eq!(thread_count(0), 1);
        assert_eq!(thread_count(7), 7);
        assert_eq!(thread_count(MAX_THREADS), MAX_THREADS);
        assert_eq!(
            thread_count(MAX_THREADS + 10),
            MAX_THREADS,
            "borné à MAX_THREADS"
        );
    }

    #[test]
    fn les_auxiliaires_partagent_la_table_meme_apres_un_redimensionnement() {
        let mut s = search();
        s.set_threads(3);
        s.resize_table(1);
        assert!(!s.is_helper);
        for aux in &s.helpers {
            assert!(aux.is_helper);
            assert!(
                Arc::ptr_eq(&aux.tt, &s.tt),
                "un auxiliaire qui cherche dans sa propre table n'aide personne"
            );
            assert!(Arc::ptr_eq(&aux.published_nodes, &s.published_nodes));
            assert!(Arc::ptr_eq(&aux.stop, &s.helper_stop));
        }
    }

    #[test]
    fn un_auxiliaire_publie_tous_ses_noeuds() {
        // Appelé directement, sans fil : le compte est alors déterministe.
        let mut s = search();
        s.set_threads(2);
        let mut aux = s.helpers.pop().unwrap();
        let position = Position::startpos();

        aux.search_as_helper(position.board(), position.history(), 4, None);

        assert!(aux.nodes > 0);
        assert_eq!(
            s.published_nodes.load(Ordering::Relaxed),
            aux.nodes,
            "publié = visité, ni plus ni moins"
        );
        assert_eq!(s.nodes(), aux.nodes, "le total compte l'auxiliaire");
        assert_eq!(
            aux.nodes(),
            aux.nodes,
            "et l'auxiliaire ne se compte qu'une fois"
        );
    }

    #[test]
    fn le_fil_principal_publie_ses_noeuds_lui_aussi() {
        // Sans quoi un auxiliaire tiendrait le budget sans compter les nœuds
        // du fil principal. Un seul fil : le compte est déterministe.
        // Profondeur 9 : la recherche doit franchir plusieurs intervalles
        // de publication, et l'arbre rétrécit à chaque élagage ajouté — à
        // la 7, le groupe du n° 9 n'en cherchait plus que 6 944 nœuds.
        let mut s = search();
        let limits = Limits {
            depth: Some(9),
            ..Limits::default()
        };
        s.go(&Position::startpos(), &limits, |_| {});
        assert!(
            s.nodes > 4 * CHECK_INTERVAL,
            "la recherche doit franchir plusieurs intervalles : {}",
            s.nodes
        );
        assert!(
            s.published + 2 * CHECK_INTERVAL > s.nodes,
            "publié {} sur {}",
            s.published,
            s.nodes
        );
        assert_eq!(s.published_nodes.load(Ordering::Relaxed), s.published);
        assert_eq!(s.nodes(), s.nodes, "un seul fil ne se compte qu'une fois");
    }

    #[test]
    fn un_auxiliaire_tient_le_budget_sur_le_total_de_tous_les_fils() {
        // Le défaut du 24 sept. 2026 : le budget n'était vérifié que par le
        // fil principal. Privé de CPU, il laissait les auxiliaires chercher
        // sans borne. Appelé ici sans fil, donc déterministe : les autres
        // fils ont déjà publié 40 000 nœuds, et l'auxiliaire doit s'arrêter
        // après les 10 000 qui restent — pas chercher ses neuf plis entiers.
        let mut s = search();
        s.set_threads(2);
        let mut aux = s.helpers.pop().unwrap();
        let position = Position::startpos();
        s.published_nodes.store(40_000, Ordering::Relaxed);

        aux.search_as_helper(position.board(), position.history(), 9, Some(50_000));

        assert!(
            (10_000..=10_001).contains(&aux.nodes),
            "l'auxiliaire a cherché {} nœuds sur les 10 000 restants",
            aux.nodes
        );
        assert_eq!(s.nodes(), 40_000 + aux.nodes);
    }

    #[test]
    fn plusieurs_fils_rendent_un_coup_legal_et_comptent_tous_leurs_noeuds() {
        let position = Position::startpos();
        let mut s = search();
        s.set_threads(3);
        let limits = Limits {
            depth: Some(6),
            ..Limits::default()
        };

        let best = s.go(&position, &limits, |_| {}).unwrap();

        assert!(position.board().is_legal(best));
        // Toujours vrai, pas seulement probable : un auxiliaire ne regarde
        // le drapeau d'arrêt que tous les `CHECK_INTERVAL` nœuds, donc il en
        // visite au moins un même lancé après la fin de la recherche.
        let aux = s.helpers.iter().map(|h| h.nodes).sum::<u64>();
        assert!(aux > 0, "les auxiliaires n'ont rien cherché");
        assert_eq!(
            s.published_nodes.load(Ordering::Relaxed),
            s.published + aux,
            "chaque auxiliaire a publié son reste en finissant"
        );
        assert_eq!(s.nodes(), s.nodes + aux);
    }

    #[test]
    fn larret_de_linterface_arrete_aussi_les_auxiliaires() {
        let stop = Arc::new(AtomicBool::new(false));
        let mut s = Search::new(Arc::clone(&stop));
        s.set_threads(3);
        let (tx, rx) = std::sync::mpsc::channel();
        let fil = std::thread::spawn(move || {
            let limits = Limits {
                infinite: true,
                ..Limits::default()
            };
            tx.send(s.go(&Position::startpos(), &limits, |_| {}))
                .unwrap();
        });

        std::thread::sleep(Duration::from_millis(50));
        stop.store(true, Ordering::Relaxed);

        // Un délai et non un `join` nu : si un auxiliaire ne s'arrêtait pas,
        // `go` ne rendrait jamais la main et le test pendrait au lieu
        // d'échouer.
        let best = rx
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|_| {
                panic!("la recherche ne rend pas la main : un auxiliaire tourne encore")
            });
        assert!(best.is_some());
        fil.join().unwrap();
    }

    #[test]
    fn le_budget_de_noeuds_compte_tous_les_fils() {
        let mut s = search();
        s.set_threads(3);
        let budget = 50_000;
        let limits = Limits {
            nodes: Some(budget),
            ..Limits::default()
        };

        s.go(&Position::startpos(), &limits, |_| {});

        // Chaque fil s'arrête dès que ses propres nœuds et ceux que les autres
        // ont publiés atteignent le budget. Ce qu'il ne voit pas, ce sont les
        // nœuds non publiés des AUTRES : au plus deux intervalles chacun — la
        // branche de nulle compte un nœud sans consulter le drapeau, et peut
        // sauter un multiple. La borne ne dépend donc pas de l'ordonnancement,
        // ce qui n'était pas le cas quand seul le fil principal tenait le
        // budget : privé de CPU, il laissait les auxiliaires chercher sans
        // limite. Compter la seule recherche principale rendrait environ
        // trois fois le budget.
        let marge = (3 - 1) * 2 * CHECK_INTERVAL;
        assert!(
            s.nodes() <= budget + marge,
            "{} nœuds pour un budget de {budget}",
            s.nodes()
        );
    }

    // ---- Table de variante principale ----
    //
    // Dix mutants y survivaient : toute l'arithmétique d'indexation pouvait
    // être altérée sans qu'un test bronche. Une variante fausse est un
    // mensonge émis à chaque ligne `info`, et c'est ce que l'interface
    // affichera.

    #[test]
    fn une_variante_dun_seul_coup_se_lit() {
        let mut pv = PvTable::new();
        let b = Board::default();
        let mv = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        pv.clear(1);
        pv.push(0, mv);
        assert_eq!(pv.line(), vec![mv]);
    }

    #[test]
    fn une_variante_enchaine_les_plies() {
        // Trois niveaux, parce que deux suffisent à masquer une faute sur le
        // facteur `ply * MAX_PLY` : à ply 0 il vaut zéro.
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let e2e4 = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let g1f3 = cozy_chess::util::parse_uci_move(&b, "g1f3").unwrap();
        let b1c3 = cozy_chess::util::parse_uci_move(&b, "b1c3").unwrap();

        let mut pv = PvTable::new();
        pv.clear(3);
        pv.push(2, b1c3);
        pv.push(1, g1f3);
        pv.push(0, e2e4);
        assert_eq!(
            pv.line(),
            vec![e2e4, g1f3, b1c3],
            "la variante doit se lire de la racine vers les feuilles"
        );
    }

    #[test]
    fn vider_un_ply_coupe_la_variante_a_cet_endroit() {
        let b = Board::default();
        let e2e4 = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let g1f3 = cozy_chess::util::parse_uci_move(&b, "g1f3").unwrap();

        let mut pv = PvTable::new();
        pv.clear(2);
        pv.push(1, g1f3);
        pv.clear(1);
        pv.push(0, e2e4);
        assert_eq!(pv.line(), vec![e2e4], "le fils vidé ne doit plus suivre");
    }

    #[test]
    fn la_variante_ne_depasse_jamais_sa_rangee() {
        // `.min(MAX_PLY - 1)` borne la longueur héritée du fils. Sans cette
        // borne, la copie déborderait sur la rangée du ply suivant et la
        // variante annoncée mélangerait deux profondeurs. Aucun test ne
        // construisait de variante assez longue pour l'atteindre : il faut
        // poser la longueur du fils à la main.
        let b = Board::default();
        let mv = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let mut pv = PvTable::new();
        pv.lengths[1] = MAX_PLY;
        pv.push(0, mv);
        assert_eq!(
            pv.lengths[0], MAX_PLY,
            "la longueur reste dans la rangée, elle ne la dépasse pas"
        );
    }

    #[test]
    fn la_variante_supporte_les_bornes_du_tableau() {
        // Les gardes de `clear` et `push` ne sont pas décoratives : sans
        // elles, un ply à la limite indexerait hors du tableau. Le test les
        // appelle exactement là où ça déborderait.
        let b = Board::default();
        let mv = cozy_chess::util::parse_uci_move(&b, "e2e4").unwrap();
        let mut pv = PvTable::new();
        pv.clear(MAX_PLY);
        pv.clear(MAX_PLY + 7);
        pv.push(MAX_PLY - 1, mv);
        pv.push(MAX_PLY, mv);
        assert_eq!(pv.line(), Vec::new(), "rien n'a été écrit à la racine");
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod see_pruning_tests {
    use super::*;
    use cozy_chess::util::parse_uci_move;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    /// L'économie de `may_lose_material` ne doit jamais coûter un élagage.
    ///
    /// Rendre `false` à tort ne casse rien — on n'élague pas — mais cela
    /// voudrait dire que le raisonnement des deux cas est faux, et ce
    /// raisonnement est le seul garant qu'on ne paie pas `see` pour rien.
    /// Le vérifier sur des milliers de positions coûte une seconde.
    #[test]
    fn economie_jamais_a_tort() {
        let mut vus = 0u64;
        marche(60, 80, |board| {
            let mut coups = Vec::new();
            board.generate_moves(|set| {
                coups.extend(set);
                false
            });
            for mv in coups {
                let Some(victim) = captured_piece(board, mv) else {
                    continue;
                };
                if mv.promotion.is_some() {
                    continue;
                }
                vus += 1;
                if !may_lose_material(board, mv, victim) {
                    let exchange = see::see(board, mv);
                    assert!(
                        exchange >= 0,
                        "économie fausse : {mv} vaut {exchange} sur {board}"
                    );
                }
            }
        });
        // Un test qui n'a rien regardé passe aussi. Le compte le dit.
        assert!(vus > 10_000, "corpus trop maigre : {vus} captures");
    }

    /// L'autre direction, que le test ci-dessus ne peut pas voir.
    ///
    /// `economie_jamais_a_tort` n'éprouve que le `false` : quand
    /// `may_lose_material` renvoie `false`, l'échange doit être positif. Rien
    /// n'y regarde le `true`, et c'est là que vit le garde du roi.
    ///
    /// **Pourquoi ce garde n'est pas décoratif.** `see` ignore la légalité —
    /// limite assumée et documentée du module. Sur une prise de roi il compte
    /// donc une reprise par une pièce clouée, et peut rendre un score négatif
    /// pour une capture que les règles du jeu rendent sûre : un coup de roi
    /// produit par le générateur est légal, donc la case d'arrivée n'est
    /// attaquée par personne après coup. Sans le garde, la quiescence
    /// élaguerait une prise de roi gagnante sur une valeur connue pour fausse.
    ///
    /// Deux mutants survivaient ici au balayage du 21 sept. 2026 : rendre
    /// `true` sans condition, et remplacer le `ET` par un `OU`. Les deux
    /// suppriment le garde, et aucun test ne bronchait.
    #[test]
    fn le_roi_ne_passe_jamais_par_lechange_statique() {
        let mut vus = 0u64;
        marche(60, 80, |board| {
            let mut coups = Vec::new();
            board.generate_moves(|set| {
                coups.extend(set);
                false
            });
            for mv in coups {
                if board.piece_on(mv.from) != Some(Piece::King) {
                    continue;
                }
                let Some(victim) = captured_piece(board, mv) else {
                    continue;
                };
                vus += 1;
                assert!(
                    !may_lose_material(board, mv, victim),
                    "prise de roi {mv} envoyée à `see`, qui ignore la légalité : {board}"
                );
            }
        });
        // Sans ce compte, un parcours qui ne rencontre aucune prise de roi
        // rendrait un test vert qui ne mesure rien.
        assert!(vus > 100, "corpus trop maigre : {vus} prises de roi");
    }

    /// Une capture franchement perdante est sautée.
    ///
    /// Position et coup vérifiés par exécution, valeur lue sur l'oracle : la
    /// dame prend en f6 un cavalier défendu et perd 660.
    #[test]
    fn capture_perdante_sautee() {
        let b = board("r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w KQ - 2 13");
        let mv = parse_uci_move(&b, "c3f6").unwrap();
        assert_eq!(see::see(&b, mv), -660);
        assert!(see_prunable(&b, mv, false));
    }

    /// **En échec, rien n'est sauté.** La quiescence produit alors toutes les
    /// évasions, et en élaguer une rendrait un mat qui n'existe pas — dans la
    /// branche de mat que ne couvre aucun test de mat en un.
    #[test]
    fn jamais_en_echec() {
        let b = board("r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w KQ - 2 13");
        let mv = parse_uci_move(&b, "c3f6").unwrap();
        assert!(see_prunable(&b, mv, false));
        assert!(!see_prunable(&b, mv, true));
    }

    /// Un coup tranquille n'est pas une capture, et l'élagage ne le regarde pas.
    #[test]
    fn coup_tranquille_intact() {
        let b = board("r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w KQ - 2 13");
        let mv = parse_uci_move(&b, "h3h4").unwrap();
        assert_eq!(captured_piece(&b, mv), None);
        assert!(!see_prunable(&b, mv, false));
    }

    /// Une capture gagnante survit, et **une capture égale aussi**.
    ///
    /// Les deux valeurs sont lues sur l'oracle : `f3e5` gagne un pion, `e4d5`
    /// vaut exactement zéro. Ce zéro est le vrai objet du test — il distingue
    /// `< 0` de `<= 0`, et sans lui l'élagage pourrait jeter tous les échanges
    /// égaux sans qu'un seul test bronche. Sans cette garde non plus, un
    /// élagage qui rendrait `true` partout passerait les tests précédents.
    #[test]
    fn capture_gagnante_et_capture_egale_conservees() {
        let b = board("rnbqkbnr/ppp2ppp/8/3pp3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 3");

        let gagnante = parse_uci_move(&b, "f3e5").unwrap();
        assert_eq!(see::see(&b, gagnante), 100);
        assert!(!see_prunable(&b, gagnante, false));

        let egale = parse_uci_move(&b, "e4d5").unwrap();
        assert_eq!(see::see(&b, egale), 0);
        assert!(!see_prunable(&b, egale, false));
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod move_picker_tests {
    use super::*;
    use cozy_chess::util::parse_uci_move;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    fn search() -> Search {
        Search::new(Arc::new(AtomicBool::new(false)))
    }

    fn legal_moves(board: &Board) -> Vec<Move> {
        let mut moves = Vec::new();
        board.generate_moves(|set| {
            moves.extend(set);
            false
        });
        moves
    }

    /// Le contraire exact de `quiet` dans `negamax`.
    fn changes_material(board: &Board, mv: Move) -> bool {
        captured_piece(board, mv).is_some() || mv.promotion.is_some()
    }

    /// Les tranquilles qu'écrit leur étage, chacun avec sa note, dans l'ordre
    /// du générateur. Le bout du dernier paquet ne porte aucun coup.
    fn quiets(
        search: &Search,
        board: &Board,
        keys: &mut [i32],
        context: [Option<usize>; 2],
    ) -> Vec<(Move, i32)> {
        let len = search.quiet_keys(board, &[], keys, context, attacked_squares(board));
        assert_eq!(len % KEY_LANES, 0, "un paquet entamé ne serait pas lu");
        keys[..len]
            .iter()
            .filter(|&&key| key != NO_KEY)
            .map(|&key| (key_move(key), (key >> 12) - QUIET_NOTE_BIAS))
            .collect()
    }

    /// Tous les coups que rend le sélecteur, dans l'ordre.
    fn picked(
        search: &Search,
        board: &Board,
        tt_move: Option<Move>,
        killers: [u16; 2],
    ) -> Vec<Move> {
        let mut slate = Slate::BLANK;
        let mut picker = MovePicker::new(&mut slate, tt_move, killers, NO_CONTEXT);
        let mut moves = Vec::new();
        while let Some(mv) = picker.next_move(search, board) {
            moves.push(mv);
            assert!(moves.len() <= MAX_MOVES, "le sélecteur ne termine pas");
        }
        moves
    }

    /// Les positions où le partage se trompe le plus facilement.
    const PIEGES: [&str; 6] = [
        // Un CAVALIER atteint la case de prise en passant : Cd6+ ne prend
        // rien. L'ancien filtre de la quiescence le comptait comme capture.
        "rnbqkbnr/1pp1pppp/p7/3p4/4N3/8/PPPPPPPP/R1BQKBNR w KQkq d6 0 3",
        // Une vraie prise en passant, sur une case vide.
        "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
        // Côté noir : prise en passant, un FOU qui atteint la case, et une
        // promotion avec et sans capture.
        "4k3/8/8/6b1/3pP3/8/6p1/4K2R b K e3 0 1",
        // Promotions blanches avec et sans capture, et les deux roques.
        "r3k2r/1P4P1/8/8/8/8/8/R3K2R w KQkq - 0 1",
        // Échec : parades par capture, interposition et fuite.
        "rnbqkbnr/ppp2ppp/8/1B1pp3/4P3/8/PPPP1PPP/RNBQK1NR b KQkq - 1 3",
        // Échec double : seul le roi bouge.
        "4k3/8/8/4r3/8/3n4/8/4K3 w - - 0 1",
    ];

    /// Chaque position de `PIEGES`, puis toute une marche seedée.
    fn partout(mut visiter: impl FnMut(&Board)) {
        for fen in PIEGES {
            visiter(&board(fen));
        }
        marche(60, 80, visiter);
    }

    #[test]
    fn le_partage_tactique_est_exact() {
        // Le témoin : l'ancien filtre donnait ce coup tactique.
        let b = board(PIEGES[0]);
        let cavalier = parse_uci_move(&b, "e4d6").unwrap();
        assert!(legal_moves(&b).contains(&cavalier));
        assert!(!changes_material(&b, cavalier));

        let s = search();
        let mut slate = Slate::BLANK;
        partout(|b| {
            let count = tactical_moves(b, None, &mut slate.moves);
            let tactiques: Vec<Move> = slate.moves[..count].iter().map(|&(mv, _)| mv).collect();
            let tranquilles: Vec<Move> = quiets(&s, b, &mut slate.keys, NO_CONTEXT)
                .into_iter()
                .map(|(mv, _)| mv)
                .collect();
            let legaux = legal_moves(b);
            assert_eq!(tactiques.len() + tranquilles.len(), legaux.len(), "{b}");
            for mv in legaux {
                let attendu = changes_material(b, mv);
                assert_eq!(tactiques.contains(&mv), attendu, "{b} : {mv}");
                assert_eq!(tranquilles.contains(&mv), !attendu, "{b} : {mv}");
            }
        });
    }

    /// Les configurations de coup de table et de killers éprouvées sur
    /// chaque position — dont les trois où un killer ne doit PAS être rendu
    /// par son étage : il capture ici, il est le coup de la table, ou il est
    /// illégal ici. Un killer vient d'une autre position au même ply.
    fn configurations(b: &Board) -> Vec<(Option<Move>, [u16; 2])> {
        let legaux = legal_moves(b);
        let tranquilles: Vec<Move> = legaux
            .iter()
            .copied()
            .filter(|&mv| !changes_material(b, mv))
            .collect();
        let tactiques: Vec<Move> = legaux
            .iter()
            .copied()
            .filter(|&mv| changes_material(b, mv))
            .collect();
        let q = |i: usize| tranquilles.get(i).copied();
        let t = |i: usize| tactiques.get(i).copied();
        let pack = |mv: Option<Move>| mv.map_or(0, pack_move);
        // D'une case vide : illégal dans toute position.
        let vide = Square::ALL
            .into_iter()
            .find(|&square| b.piece_on(square).is_none())
            .unwrap();
        let illegal = Move {
            from: vide,
            to: if vide == Square::H8 {
                Square::A1
            } else {
                Square::H8
            },
            promotion: None,
        };
        vec![
            (None, [0, 0]),
            (q(0), [pack(q(1)), pack(q(2))]),
            (t(0), [pack(t(1)), pack(q(0))]),
            (q(0), [pack(q(0)), pack(q(1))]),
            (None, [pack(Some(illegal)), pack(q(3))]),
        ]
    }

    #[test]
    fn chaque_coup_legal_est_rendu_exactement_une_fois() {
        let s = search();
        let mut cas = 0u32;
        partout(|b| {
            let mut attendus = legal_moves(b);
            attendus.sort_by_key(|&mv| pack_move(mv));
            for (tt_move, killers) in configurations(b) {
                let mut rendus = picked(&s, b, tt_move, killers);
                rendus.sort_by_key(|&mv| pack_move(mv));
                assert_eq!(
                    rendus, attendus,
                    "{b}, table {tt_move:?}, killers {killers:?}"
                );
                cas += 1;
            }
        });
        assert!(cas > 10_000, "la marche doit couvrir assez de cas : {cas}");
    }

    /// Ce que la fuite ajoute à la note d'un tranquille dans l'ordre.
    fn escape_note(b: &Board, mv: Move) -> i32 {
        let piece = b.piece_on(mv.from).unwrap();
        ESCAPE_WEIGHT * escape(lesser_attacks(b)[piece as usize], piece, mv.from, mv.to)
    }

    #[test]
    fn les_etages_rendent_leurs_coups_dans_lordre() {
        // Coup de la table, tactiques qui ne perdent rien à l'échange par
        // MVV-LVA décroissant, killers dans l'ordre de leurs emplacements,
        // captures perdantes par MVV-LVA décroissant, tranquilles par
        // historique décroissant, la fuite comprise (T-0111, D-0102) — et jamais un coup tactique
        // après un tranquille de l'historique, ce qui rend licite le `break`
        // de l'élagage par compte de coups.
        let mut s = search();
        for (index, value) in s.histories.butterfly.iter_mut().enumerate() {
            *value = i16::try_from(index * 7_919 % 1_000).unwrap();
        }
        let mut perdantes = 0u32;
        partout(|b| {
            for (tt_move, killers) in configurations(b) {
                let rendus = picked(&s, b, tt_move, killers);
                let mut i = 0;
                if let Some(tt) = tt_move {
                    assert_eq!(rendus[0], tt, "{b}");
                    i = 1;
                }
                let perd = |mv: Move| see_prunable(b, mv, false);
                let mut precedente = i32::MAX;
                while i < rendus.len() && changes_material(b, rendus[i]) && !perd(rendus[i]) {
                    let note = tactical_score(b, rendus[i]);
                    assert!(note <= precedente, "{b} : tactiques hors d'ordre");
                    precedente = note;
                    i += 1;
                }
                for killer in killers.map(unpack_move).into_iter().flatten() {
                    if Some(killer) != tt_move && !changes_material(b, killer) && b.is_legal(killer)
                    {
                        assert_eq!(rendus[i], killer, "{b} : killer attendu");
                        i += 1;
                    }
                }
                let mut precedente = i32::MAX;
                while i < rendus.len() && changes_material(b, rendus[i]) {
                    let note = tactical_score(b, rendus[i]);
                    assert!(perd(rendus[i]), "{b} : une bonne capture après les killers");
                    assert!(note <= precedente, "{b} : perdantes hors d'ordre");
                    precedente = note;
                    perdantes += 1;
                    i += 1;
                }
                let mut precedente = i32::MAX;
                for &mv in &rendus[i..] {
                    assert!(
                        !changes_material(b, mv),
                        "{b} : {mv} tactique après les tranquilles"
                    );
                    let index = butterfly_index(b.side_to_move(), attacked_squares(b), mv);
                    let note =
                        s.quiet_score(index, piece_to(b, mv), NO_CONTEXT) + escape_note(b, mv);
                    assert!(note <= precedente, "{b} : tranquilles hors d'ordre");
                    precedente = note;
                }
            }
        });
        assert!(perdantes > 1_000, "trop peu de perdantes : {perdantes}");
    }

    #[test]
    fn chaque_etage_note_ses_coups_comme_la_regle() {
        // Les étages lisent leurs notes par lignes et pièces connues
        // (`quiet_rows`, `tactical_note`), le reste de la recherche coup par
        // coup : les deux chemins doivent dire la même note, sous deux
        // contextes, un seul ou aucun.
        let mut s = search();
        for (index, value) in s.histories.butterfly.iter_mut().enumerate() {
            *value = i16::try_from(index * 7_919 % 1_000).unwrap() - 500;
        }
        for (index, value) in s.histories.continuation.iter_mut().enumerate() {
            *value = i16::try_from(index * 7_919 % 50_021).unwrap_or(-9_000);
        }
        let mut notes = [0u32; 2];
        partout(|b| {
            let mut slate = Slate::BLANK;
            for context in [[Some(700), Some(43)], [None, Some(512)], NO_CONTEXT] {
                for (mv, note) in quiets(&s, b, &mut slate.keys, context) {
                    let papillon = butterfly_index(b.side_to_move(), attacked_squares(b), mv);
                    let attendu =
                        s.quiet_score(papillon, piece_to(b, mv), context) + escape_note(b, mv);
                    assert_eq!(note, attendu, "{b} : {mv}, contexte {context:?}");
                    notes[0] += 1;
                }
            }
            let count = tactical_moves(b, None, &mut slate.moves);
            for &(mv, note) in &slate.moves[..count] {
                assert_eq!(note, tactical_score(b, mv), "{b} : {mv}");
                notes[1] += 1;
            }
        });
        assert!(
            notes.iter().all(|&n| n > 1_000),
            "trop peu de cas : {notes:?}"
        );
    }

    #[test]
    fn une_cle_garde_la_note_et_les_deux_cases() {
        // Aux deux bornes que trois historiques en `i16` peuvent atteindre, et
        // pour chaque paire de cases : la clé rend son coup, dépasse
        // `NO_KEY`, et la note l'emporte toujours sur les cases.
        let bornes = [3 * i32::from(i16::MIN), -1, 0, 3 * i32::from(i16::MAX)];
        for from in Square::ALL {
            for to in Square::ALL {
                let coup = Move {
                    from,
                    to,
                    promotion: None,
                };
                for note in bornes {
                    let key = quiet_key(note, from, to);
                    assert_eq!(key_move(key), coup);
                    assert!(key > NO_KEY, "{coup}, note {note}");
                    assert!(quiet_key(note - 1, Square::A1, Square::A1) < key);
                }
            }
        }
        // À note égale, la case de départ puis celle d'arrivée départagent.
        let [a, b, c] = [
            (Square::B1, Square::A3),
            (Square::B1, Square::C3),
            (Square::G1, Square::A1),
        ]
        .map(|(from, to)| quiet_key(7, from, to));
        assert!(a > b && b > c);
    }

    #[test]
    fn les_tranquilles_sortent_dans_l_ordre_du_tri_de_leurs_cles() {
        // Le témoin est le tri que `next_key` remplace. L'ardoise garde les
        // clés du nœud d'avant, plus grandes que toutes les siennes : lues,
        // elles rendraient des coups d'une autre position. Peu de notes
        // distinctes, donc beaucoup d'ex æquo.
        let mut s = search();
        for (index, value) in s.histories.butterfly.iter_mut().enumerate() {
            *value = i16::try_from(index * 7_919 % 5).unwrap() - 2;
        }
        let mut slate = Slate::BLANK;
        let mut paquets = std::collections::HashSet::new();
        partout(|b| {
            let mut attendus = quiets(&s, b, &mut slate.keys, NO_CONTEXT);
            attendus.sort_by_key(|&(mv, note)| Reverse(quiet_key(note, mv.from, mv.to)));
            paquets.insert(attendus.len() % KEY_LANES);
            slate
                .keys
                .fill(quiet_key(3 * i32::from(i16::MAX), Square::A1, Square::A1));
            let mut picker = MovePicker::new(&mut slate, None, [0; 2], NO_CONTEXT);
            let mut rendus = Vec::new();
            while let Some(mv) = picker.next_move(&s, b) {
                if !changes_material(b, mv) {
                    rendus.push(mv);
                }
                assert!(rendus.len() <= MAX_MOVES, "le sélecteur ne termine pas");
            }
            assert_eq!(picker.next_move(&s, b), None, "{b} : épuisé, il le reste");
            let attendus: Vec<Move> = attendus.into_iter().map(|(mv, _)| mv).collect();
            assert_eq!(rendus, attendus, "{b}");
        });
        assert_eq!(
            paquets.len(),
            KEY_LANES,
            "chaque bout de paquet doit servir"
        );
    }

    #[test]
    fn un_killer_qui_promeut_ailleurs_ne_retire_pas_le_coup_d_ici() {
        // Le pion y promouvait, une tour y joue ici les mêmes cases : ce n'est
        // pas le même coup, et l'étage des tranquilles doit le rendre.
        let b = board("k7/4R3/8/8/8/8/8/4K3 w - - 0 1");
        let ici = parse_uci_move(&b, "e7e8").unwrap();
        let ailleurs = Move {
            promotion: Some(Piece::Queen),
            ..ici
        };
        let rendus = picked(&search(), &b, None, [pack_move(ailleurs), 0]);
        assert_eq!(rendus.iter().filter(|&&mv| mv == ici).count(), 1);
    }

    #[test]
    fn un_killer_qui_capture_ici_nest_rendu_quune_fois() {
        // Tranquille là où il a coupé, il capture ici : l'étage tactique le
        // rend, celui des killers ne doit pas le rendre une seconde fois.
        let b = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
        let prise = parse_uci_move(&b, "e4d5").unwrap();
        let rendus = picked(&search(), &b, None, [pack_move(prise), 0]);
        assert_eq!(rendus.iter().filter(|&&mv| mv == prise).count(), 1);
    }

    #[test]
    fn une_coupure_sur_le_premier_coup_nest_pas_un_mat() {
        // `negamax` décide « aucun coup légal » APRÈS la boucle, sur le compte
        // des coups rendus. Compté après la coupure, ce compte vaudrait zéro
        // quand le premier coup coupe — et un roi en échec qui prend la dame
        // adverse serait déclaré mat.
        let b = board("4k3/8/8/8/8/8/3q4/R3K3 w - - 0 1");
        let mut s = search();
        let score = s.negamax(&b, 2, 1, 99, 100, &mut Slate::stack());
        assert!(
            (100..MATE_THRESHOLD).contains(&score),
            "Rxd2 gagne une tour d'avance, la recherche a rendu {score}"
        );
    }
}

/// La recherche évaluée par un réseau NNUE (A21) : la pile d'accumulateurs,
/// les auxiliaires, et le retour à l'évaluation faite main.
#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod nnue_tests {
    use super::*;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    fn search() -> Search {
        Search::new(Arc::new(AtomicBool::new(false)))
    }

    fn ardoise() -> Vec<Slate> {
        Slate::stack()
    }

    /// Une recherche qui évalue par un réseau aléatoire, et vérifie à chaque
    /// évaluation que ses accumulateurs sont ceux d'un recalcul complet.
    fn verifiee_par_un_reseau(graine: u64) -> Search {
        verifiee_par(crate::nnue::testing::small_network(graine))
    }

    /// La même, par un réseau donné.
    fn verifiee_par(reseau: Network) -> Search {
        let mut s = search();
        s.set_network(Some(Arc::new(reseau)));
        s.checked_accumulators = Some(std::cell::Cell::new(0));
        s
    }

    #[test]
    fn les_menaces_suivent_la_recherche_a_chaque_noeud() {
        // Le test d'à côté, sur un réseau à menaces : leurs accumulateurs
        // vivent dans la même pile, et le coup nul, qui ne déplace rien, les
        // passe comme ceux des pièces.
        use crate::nnue::testing::{THREATENED, random_file_with};
        let octets = random_file_with(THREATENED, 27, 40, 20);
        let mut s = verifiee_par(Network::from_bytes_with(&octets, THREATENED).unwrap());
        let limites = Limits {
            depth: Some(8),
            nodes: Some(1_500),
            ..Limits::default()
        };
        for fen in [
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
        ] {
            let position = Position::from_fen(fen).unwrap();
            let coup = s.go(&position, &limites, |_| {});
            assert!(coup.is_some_and(|mv| position.board().is_legal(mv)));
        }
        let verifiees = s.checked_accumulators.as_ref().unwrap().get();
        assert!(verifiees > 500, "évaluations vérifiées : {verifiees}");
    }

    #[test]
    fn avec_un_reseau_chaque_evaluation_part_d_accumulateurs_justes() {
        // Tout ce que la recherche fait à la pile — coups, captures de
        // quiescence, coups nuls, re-recherches de LMR, ply après ply — doit
        // laisser à chaque nœud les accumulateurs de SA position. Un couple
        // oublié ou décalé d'un ply ne ferait rien planter : il évaluerait
        // une autre position que celle qu'on cherche, et aucun autre test ne
        // le verrait.
        //
        // Un budget de nœuds plutôt qu'une profondeur : le recalcul complet
        // qui vérifie chaque évaluation est cher en debug, et c'est le nombre
        // de nœuds qui le paie. L'approfondissement s'arrête où il peut.
        let limites = Limits {
            depth: Some(8),
            nodes: Some(1_500),
            ..Limits::default()
        };
        let mut s = verifiee_par_un_reseau(21);
        let mut noeuds = 0;
        for fen in [
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
            "r3k2r/pP4P1/8/8/8/8/1p4p1/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        ] {
            // La même recherche d'une position à l'autre : chacune part d'une
            // pile déjà écrite par la précédente, que seule la racine remet
            // à zéro.
            let position = Position::from_fen(fen).unwrap();
            let coup = s.go(&position, &limites, |_| {});
            assert!(coup.is_some_and(|mv| position.board().is_legal(mv)));
            noeuds += s.nodes();
        }
        // Deux bornes. Assez de vérifications pour que le test dise quelque
        // chose — et pas plus que de nœuds, un nœud évaluant au plus une fois
        // (stand pat ou futilité inverse). La seconde garde le compteur
        // lui-même : décrémenté au lieu d'incrémenté, il déborde sans
        // paniquer en profil release et passait « ≥ 1 000 » (crible du
        // 26 sept. 2026, run 36210591242).
        let verifiees = s.checked_accumulators.as_ref().unwrap().get();
        assert!(
            (1_000..=noeuds).contains(&verifiees),
            "évaluations vérifiées : {verifiees} pour {noeuds} nœuds"
        );
    }

    #[test]
    fn le_coup_nul_passe_les_accumulateurs_tels_quels() {
        // Appelé directement, pour que le chemin soit parcouru à COUP SÛR :
        // hors échec, pièces présentes, fenêtre finie, profondeur 3 au ply 1,
        // table vide, et la futilité inverse coupée — sans quoi elle rend la
        // main avant le coup nul dès que l'évaluation dépasse `beta`. Le fils
        // du coup nul part en quiescence au ply 2 et y évalue : sur la pile
        // d'un autre coup, la vérification tombe.
        let mut s = verifiee_par_un_reseau(21);
        s.reverse_futility = false;
        let b = board("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
        // Le ply 2 porte d'abord une pile qui n'est pas celle du coup nul.
        s.accumulators[1] = s.network.as_ref().unwrap().refresh(&b);
        s.accumulators[2] = Accumulators::default();
        let score = s.negamax(&b, 3, 1, -100, 100, &mut ardoise());
        assert!(score.abs() < MATE_THRESHOLD);
        let verifiees = s.checked_accumulators.as_ref().unwrap().get();
        assert!((1..=s.nodes()).contains(&verifiees), "{verifiees}");
    }

    #[test]
    fn le_reseau_decide_et_son_retrait_rend_l_evaluation_faite_main() {
        let limites = Limits {
            depth: Some(5),
            ..Limits::default()
        };
        let position = Position::from_fen(crate::bench::BENCH_FENS[1]).unwrap();
        let noeuds = |s: &mut Search| {
            s.go(&position, &limites, |_| {});
            s.nodes()
        };
        let faite_main = noeuds(&mut search());

        let mut avec = search();
        avec.set_network(Some(Arc::new(crate::nnue::testing::random_network(21))));
        assert!(avec.uses_network());
        assert_ne!(noeuds(&mut avec), faite_main, "le réseau doit décider");

        let mut retire = search();
        retire.set_network(Some(Arc::new(crate::nnue::testing::random_network(21))));
        retire.set_network(None);
        assert!(!retire.uses_network());
        assert!(retire.accumulators.is_empty(), "la pile se libère");
        assert!(
            retire.refresh_cache.is_none(),
            "le cache des recalculs aussi"
        );
        assert_eq!(noeuds(&mut retire), faite_main, "pas un nœud de différence");
    }

    /// Une évaluation rangée dans la table appartient à son réseau (B-0054) :
    /// en changer vide la table, et la recherche rend ce qu'en rend une
    /// neuve. Sans le vidage, `known_eval` relirait l'évaluation de l'ancien,
    /// et sa confrontation au recalcul tombe.
    #[test]
    fn changer_de_reseau_vide_les_evaluations_rangees() {
        let reseau = |graine| Some(Arc::new(crate::nnue::testing::small_network(graine)));
        let position = Position::startpos();
        let limites = Limits {
            depth: Some(3),
            ..Limits::default()
        };
        let racine = position.board().hash();

        let mut s = search();
        s.set_network(reseau(1));
        s.go(&position, &limites, |_| {});
        let rangee = s.tt.probe(racine, 0).unwrap().eval;
        assert_eq!(rangee, Some(s.evaluate(position.board())));

        // Un auxiliaire naît sur une table qui sert : il ne la vide pas.
        drop(s.new_helper());
        assert!(s.tt.probe(racine, 0).is_some());

        s.set_network(reseau(2));
        assert!(s.tt.probe(racine, 0).is_none(), "la table se vide");
        s.clear_table();
        let coup = s.go(&position, &limites, |_| {});
        let mut neuve = search();
        neuve.set_network(reseau(2));
        assert_eq!(coup, neuve.go(&position, &limites, |_| {}));
        assert_eq!(s.nodes(), neuve.nodes());
    }

    #[test]
    fn les_auxiliaires_evaluent_par_le_meme_reseau() {
        // Dans les deux ordres : le réseau puis les fils, les fils puis le
        // réseau. Un fil qui évaluerait autrement que les autres remplirait
        // la table partagée de scores d'une autre échelle.
        let reseau = Arc::new(crate::nnue::testing::random_network(21));
        // Sans son cache, un fil garderait le réseau sans jamais dériver ses
        // accumulateurs (`push_move`) : la pile et le cache vont ensemble.
        let pile = |s: &Search| {
            s.uses_network() && s.accumulators.len() == MAX_PLY + 1 && s.refresh_cache.is_some()
        };

        let mut s = search();
        s.set_network(Some(Arc::clone(&reseau)));
        s.set_threads(3);
        assert_eq!(s.helpers.len(), 2);
        assert!(pile(&s) && s.helpers.iter().all(pile));

        let mut t = search();
        t.set_threads(3);
        t.set_network(Some(reseau));
        assert!(pile(&t) && t.helpers.iter().all(pile));
        t.set_network(None);
        assert!(
            t.helpers
                .iter()
                .all(|h| !h.uses_network() && h.accumulators.is_empty())
        );

        // Et la recherche à plusieurs fils joue : un coup légal, rien de plus
        // à asserter quand l'ordonnanceur décide de l'arbre.
        let mut u = search();
        u.set_threads(2);
        u.set_network(Some(Arc::new(crate::nnue::testing::random_network(5))));
        let position = Position::from_fen(crate::bench::BENCH_FENS[5]).unwrap();
        let limites = Limits {
            depth: Some(4),
            ..Limits::default()
        };
        let coup = u.go(&position, &limites, |_| {});
        assert!(coup.is_some_and(|mv| position.board().is_legal(mv)));
    }

    #[test]
    fn l_evaluation_statique_suit_le_reseau_sauf_sur_une_position_morte() {
        let reseau = crate::nnue::testing::random_network(21);
        let depart = board(crate::bench::BENCH_FENS[0]);
        let morte = board("8/8/4k3/8/8/2BK4/8/8 w - - 0 1");
        // Le témoin : le réseau seul ne dirait pas zéro sur la position morte.
        assert_ne!(reseau.evaluate(&reseau.refresh(&morte), &morte), DRAW);

        let faite_main = search();
        assert_eq!(
            faite_main.evaluate(&depart),
            eval::evaluate(&depart, &eval::Params::DEFAULT)
        );

        let mut s = search();
        s.set_network(Some(Arc::new(crate::nnue::testing::random_network(21))));
        assert_eq!(
            s.evaluate(&depart),
            reseau.evaluate(&reseau.refresh(&depart), &depart)
        );
        assert_eq!(s.evaluate(&morte), DRAW, "une position morte vaut zéro");
        // Hors de la pile — inatteignable par la recherche —, le recalcul.
        s.accumulators[0] = reseau.refresh(&depart);
        assert_eq!(s.static_eval(&depart, 0), s.evaluate(&depart));
        assert_eq!(s.static_eval(&depart, MAX_PLY + 5), s.evaluate(&depart));
        assert_eq!(s.static_eval(&morte, MAX_PLY + 5), DRAW);
    }
}
