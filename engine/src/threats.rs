//! Les entrées de menaces d'un réseau NNUE (B-0117) : une par couple « telle
//! pièce, sur telle case, attaque telle autre, sur telle case ».
//!
//! À côté des entrées des pièces ([`crate::nnue::feature`]), qui disent où
//! sont les pièces, celles-ci disent lesquelles en attaquent d'autres. C'est
//! le jeu d'entrées de Stockfish depuis novembre 2025
//! (`src/nnue/features/full_threats.h`), repris par l'exemple avancé de bullet
//! `10e7e82` (`examples/advanced/inputs.rs`, `Threats`) : [`THREATS`] entrées,
//! 59 808, le même compte que les leurs.
//!
//! **Une seule définition**, celle-ci : l'entraîneur (`tools/nnue-train`)
//! l'emploie telle quelle. Pour les pièces, le moteur recopie bullet et un
//! test les confronte ; ici il n'y a rien à recopier, donc rien qui puisse
//! diverger.
//!
//! # Qui menace qui
//!
//! - Le roi n'attaque ni n'est attaqué : son échec se lit ailleurs, et ses
//!   lignes bougeraient à chaque coup de roi.
//! - Un pion menace les cavaliers et les tours ; un fou et une tour, tout
//!   sauf la dame ; un cavalier et une dame, tout. Les paires qui manquent
//!   sont celles que Stockfish et bullet ont retirées.
//! - Des deux camps : une pièce qui en défend une autre compte aussi.
//! - Deux pièces du même type qui s'attaquent s'attaquent l'une l'autre : un
//!   seul couple, compté une fois.
//!
//! # Une menace tassée
//!
//! [`Threat`] tient sur vingt bits : l'attaquant, l'attaqué, le départ,
//! l'arrivée, vus de l'échiquier réel. Passer dans le repère d'un camp est un
//! seul « ou exclusif » ([`View`]), le même pour toutes : les cases se
//! retournent, les couleurs s'échangent.

use cozy_chess::{
    BitBoard, Board, Color, Piece, Square, get_bishop_moves, get_knight_moves, get_pawn_attacks,
    get_rook_moves,
};

use crate::nnue::Change;

/// Le nombre d'entrées de menaces.
pub const THREATS: usize = 59_808;

/// Le plus de menaces qu'un échiquier puisse porter : trente pièces hors les
/// rois, chacune sur au plus huit cases. Une borne, jamais approchée.
pub const MAX_ACTIVE: usize = 30 * 8;

/// Le plus de menaces qu'un coup ajoute, ou retire, sans que la dérivation
/// renonce : une puissance de deux, voir [`Changed::push`].
pub(crate) const MAX_CHANGED: usize = 32;

/// Les types d'attaquants, du pion à la dame : ceux de [`Piece`], le roi ôté.
const ATTACKERS: usize = 5;

/// Par type d'attaquant, les types qu'il menace, un bit par type.
const VICTIMS: [u32; ATTACKERS] = [0b01010, 0b11111, 0b01111, 0b01111, 0b11111];

/// Une menace vue de l'échiquier réel, tassée sur vingt bits : l'attaquant en
/// tête, l'attaqué, la case de départ, la case d'arrivée. Une pièce tient sur
/// quatre bits : son type, et 8 si elle est noire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Threat(u32);

impl Threat {
    const fn new(attacker: u32, victim: u32, from: u32, to: u32) -> Self {
        Self(attacker << 16 | victim << 12 | from << 6 | to)
    }

    const fn attacker(self) -> u32 {
        self.0 >> 16
    }

    const fn victim(self) -> u32 {
        self.0 >> 12 & 15
    }

    const fn from(self) -> u32 {
        self.0 >> 6 & 63
    }

    const fn to(self) -> u32 {
        self.0 & 63
    }

    /// La même menace dans le repère d'un camp.
    #[must_use]
    const fn seen_by(self, view: View) -> Self {
        Self(self.0 ^ view.0)
    }

    /// La menace qui porte les poids de celle-ci : elle-même, ou, entre deux
    /// pièces du même type, celle des deux qui part de la case la plus haute.
    /// L'entraîneur n'apprend que celle-là, comme bullet et Stockfish.
    #[must_use]
    const fn canonical(self) -> Self {
        let (attacker, victim) = (self.attacker(), self.victim());
        if (attacker ^ victim) & 7 == 0 && self.from() < self.to() {
            Self::new(victim, attacker, self.to(), self.from())
        } else {
            self
        }
    }

    /// L'entrée de cette menace pour l'entraîneur, vue par un camp : dans
    /// `[0, THREATS)`, la même pour les deux sens d'un couple du même type.
    #[must_use]
    pub const fn feature(self, view: View) -> usize {
        row(self.seen_by(view).canonical())
    }

    /// La ligne de poids de cette menace dans la table du moteur, vue par un
    /// camp : sa place ([`place`]), sans chercher lequel des deux sens porte
    /// les poids, recopiés dans l'autre au chargement ([`twins`]).
    #[must_use]
    #[inline(always)]
    pub(crate) const fn row(self, view: View) -> usize {
        place(self.seen_by(view))
    }
}

/// Le repère d'un camp, en un masque : ses cases retournées s'il est noir, et
/// en miroir si son roi est sur e à h, comme pour les entrées des pièces ; les
/// deux couleurs échangées s'il est noir, si bien que le bit 8 dit toujours
/// « adverse ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View(u32);

impl View {
    /// Le repère de `perspective`, dont le roi est sur `king`.
    #[must_use]
    pub const fn new(perspective: Color, king: Square) -> Self {
        let black = matches!(perspective, Color::Black);
        let (ranks, colors) = if black { (56, 0x88 << 12) } else { (0, 0) };
        let files = if king as u32 % 8 > 3 { 7 } else { 0 };
        let squares = ranks | files;
        Self(colors | squares << 6 | squares)
    }
}

/// Une marche en ligne droite depuis `from`, la case de départ exclue,
/// jusqu'au bord.
const fn ray(from: usize, files: i32, ranks: i32) -> u64 {
    let mut file = (from % 8) as i32 + files;
    let mut rank = (from / 8) as i32 + ranks;
    let mut bits = 0;
    while file >= 0 && file < 8 && rank >= 0 && rank < 8 {
        bits |= 1 << (8 * rank + file);
        file += files;
        rank += ranks;
    }
    bits
}

/// Une seule case, à un pas donné ; rien hors de l'échiquier.
const fn step(from: usize, files: i32, ranks: i32) -> u64 {
    let file = (from % 8) as i32 + files;
    let rank = (from / 8) as i32 + ranks;
    if file >= 0 && file < 8 && rank >= 0 && rank < 8 {
        1 << (8 * rank + file)
    } else {
        0
    }
}

/// Les huit directions d'une dame : les quatre d'une tour, puis les quatre
/// d'un fou.
const DIRECTIONS: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

/// Les huit sauts d'un cavalier.
const JUMPS: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

/// Les marches d'un attaquant, de quoi numéroter ses menaces : ses attaques
/// sur l'échiquier vide, et le nombre d'attaques des cases d'avant.
#[derive(Clone, Copy)]
struct Origin {
    attacks: u64,
    first: u16,
}

/// Les familles de marches : un pion adverse prend vers le bas du repère, les
/// autres pièces marchent pareil dans les deux camps.
const MARCHES: usize = ATTACKERS + 1;

/// La famille de marches d'une pièce tassée, dans le repère d'un camp.
const fn march(piece: u32) -> usize {
    let kind = piece & 7;
    if kind == 0 {
        (piece >> 3) as usize
    } else {
        kind as usize + 1
    }
}

/// Ce qu'une famille attaque depuis une case d'un échiquier vide. Un pion n'est
/// jamais sur une rangée du bord : il n'y a pas de menace à y compter.
const fn empty_board_attacks(march: usize, from: usize) -> u64 {
    let (first, last) = match march {
        0 | 1 => {
            let up = if march == 0 { 1 } else { -1 };
            return if from < 8 || from >= 56 {
                0
            } else {
                step(from, -1, up) | step(from, 1, up)
            };
        }
        2 => {
            let mut bits = 0;
            let mut index = 0;
            while index < JUMPS.len() {
                bits |= step(from, JUMPS[index].0, JUMPS[index].1);
                index += 1;
            }
            return bits;
        }
        3 => (4, 8),
        4 => (0, 4),
        _ => (0, 8),
    };
    let mut bits = 0;
    let mut index = first;
    while index < last {
        bits |= ray(from, DIRECTIONS[index].0, DIRECTIONS[index].1);
        index += 1;
    }
    bits
}

/// Par famille de marches et par case de départ.
static ORIGINS: [[Origin; 64]; MARCHES] = ORIGIN_TABLE;

const ORIGIN_TABLE: [[Origin; 64]; MARCHES] = {
    let blank = Origin {
        attacks: 0,
        first: 0,
    };
    let mut table = [[blank; 64]; MARCHES];
    let mut march = 0;
    while march < MARCHES {
        let mut first = 0;
        let mut from = 0;
        while from < 64 {
            let attacks = empty_board_attacks(march, from);
            table[march][from] = Origin { attacks, first };
            first += attacks.count_ones() as u16;
            from += 1;
        }
        march += 1;
    }
    table
};

/// Le nombre de couples (départ, arrivée) d'une famille de marches.
const fn squares(march: usize) -> usize {
    let last = ORIGIN_TABLE[march][63];
    last.first as usize + last.attacks.count_ones() as usize
}

/// Si une pièce de type `attacker` menace une pièce de type `victim`, l'un et
/// l'autre tassés.
const fn threatens(attacker: u32, victim: u32) -> bool {
    (attacker & 7) < ATTACKERS as u32 && VICTIMS[(attacker & 7) as usize] >> (victim & 7) & 1 == 1
}

/// Le premier numéro de chaque couple (attaquant, attaqué), par leurs huit
/// bits, et le total : camp de l'attaquant, son type, camp de l'attaqué, son
/// type.
const PAIRS: ([u16; 256], usize) = {
    let mut table = [0; 256];
    let mut next = 0;
    let mut attacker = 0;
    while attacker < 16 {
        let mut victim = 0;
        while victim < 16 {
            if threatens(attacker, victim) {
                table[(attacker << 4 | victim) as usize] = next as u16;
                next += squares(march(attacker));
            }
            victim += 1;
        }
        attacker += 1;
    }
    (table, next)
};

static FIRST_OF_PAIR: [u16; 256] = PAIRS.0;

// Le compte de Stockfish et de bullet, et des numéros qui tiennent sur seize
// bits.
const _: () = assert!(PAIRS.1 == THREATS && THREATS <= 1 << 16);

/// Le numéro d'une menace dans le repère d'un camp : le premier de son couple
/// de pièces, celui de sa case de départ, puis son rang parmi les arrivées.
const fn row(threat: Threat) -> usize {
    let pair = FIRST_OF_PAIR[(threat.0 >> 12 & 255) as usize];
    let origin = &ORIGINS[march(threat.attacker())][threat.from() as usize];
    let below = origin.attacks & ((1 << threat.to()) - 1);
    pair as usize + origin.first as usize + below.count_ones() as usize
}

/// Le rang de chaque couple qui se menace, par leurs huit bits, et leur nombre.
const COUPLES: ([u8; 256], usize) = {
    let mut table = [0; 256];
    let mut next = 0;
    let mut pair = 0;
    while pair < 256 {
        if threatens(pair >> 4, pair & 15) {
            table[pair as usize] = next as u8;
            next += 1;
        }
        pair += 1;
    }
    (table, next)
};

static COUPLE: [u8; 256] = COUPLES.0;

/// Les lignes de la table du moteur : 4 096 par couple.
pub(crate) const PLACES: usize = COUPLES.1 << 12;

/// La place d'une menace dans la table du moteur, dans le repère d'un camp : le
/// rang de son couple de pièces, puis ses deux cases telles quelles. Quatre
/// places sur cinq restent vides, et c'est voulu : le numéro serré de [`row`],
/// celui de l'entraîneur, demande une marche et un compte de bits par menace
/// et par camp, que cette adresse-ci épargne (T-0209).
#[inline(always)]
const fn place(threat: Threat) -> usize {
    (COUPLE[(threat.0 >> 12 & 255) as usize] as usize) << 12 | (threat.0 & 4095) as usize
}

/// Chaque place occupée, avec le numéro de sa menace.
pub(crate) fn places() -> impl Iterator<Item = (usize, usize)> {
    (0..256_u32)
        .filter(|&pair| threatens(pair >> 4, pair & 15))
        .flat_map(|pair| {
            (0..64).flat_map(move |from| {
                let attacks = ORIGINS[march(pair >> 4)][from as usize].attacks;
                BitBoard(attacks)
                    .into_iter()
                    .map(move |to| Threat::new(pair >> 4, pair & 15, from, to as u32))
            })
        })
        .map(|threat| (place(threat), row(threat)))
}

/// Les lignes que l'entraîneur n'apprend pas, chacune avec celle qui porte ses
/// poids : l'autre sens des couples du même type ([`Threat::canonical`]).
pub(crate) fn twins() -> impl Iterator<Item = (usize, usize)> {
    let colors = [0, 8];
    (1..ATTACKERS as u32)
        .flat_map(move |kind| {
            colors.into_iter().flat_map(move |ours| {
                colors
                    .into_iter()
                    .map(move |theirs| (kind | ours, kind | theirs))
            })
        })
        .filter(|&(attacker, victim)| threatens(attacker, victim))
        .flat_map(|(attacker, victim)| {
            (0..64).flat_map(move |from| {
                let attacks = ORIGINS[march(attacker)][from as usize].attacks;
                BitBoard(attacks)
                    .into_iter()
                    .map(move |to| Threat::new(attacker, victim, from, to as u32))
            })
        })
        .filter(|&threat| threat.canonical() != threat)
        .map(|threat| (row(threat), row(threat.canonical())))
}

/// Les pièces d'un échiquier, sous la forme que les menaces lisent.
#[derive(Clone, Copy, Debug)]
pub struct Pieces {
    pawns: u64,
    knights: u64,
    bishops: u64,
    rooks: u64,
    queens: u64,
    black: u64,
    occupied: u64,
}

impl Pieces {
    /// Celles d'une position.
    #[must_use]
    pub fn of(board: &Board) -> Self {
        Self::new(
            Piece::ALL.map(|piece| board.pieces(piece)),
            board.colors(Color::Black),
        )
    }

    /// Celles de six bitboards par type, dans l'ordre de [`Piece`], et de
    /// celui des pièces noires : l'entraîneur n'a pas de [`Board`].
    #[must_use]
    pub fn new(by_piece: [BitBoard; Piece::NUM], black: BitBoard) -> Self {
        let [pawns, knights, bishops, rooks, queens, kings] = by_piece.map(|bits| bits.0);
        Self {
            pawns,
            knights,
            bishops,
            rooks,
            queens,
            black: black.0,
            occupied: pawns | knights | bishops | rooks | queens | kings,
        }
    }

    /// La pièce tassée d'une case occupée ; jamais lue sur un roi.
    #[inline(always)]
    fn on(&self, square: u32) -> u32 {
        let at = |bits: u64| (bits >> square) as u32 & 1;
        at(self.knights | self.rooks)
            | at(self.bishops | self.rooks) << 1
            | at(self.queens) << 2
            | at(self.black) << 3
    }

    /// Les pièces que ce type menace, où qu'elles soient.
    #[inline(always)]
    fn victims_of(&self, attacker: u32) -> u64 {
        let all_but_queens = self.pawns | self.knights | self.bishops | self.rooks;
        match attacker & 7 {
            0 => self.knights | self.rooks,
            2 | 3 => all_but_queens,
            1 | 4 => all_but_queens | self.queens,
            _ => 0,
        }
    }

    /// Les pions et les cavaliers qui attaquent une case.
    #[inline(always)]
    fn steps_to(&self, square: Square) -> u64 {
        let white = get_pawn_attacks(square, Color::Black).0 & self.pawns & !self.black;
        let black = get_pawn_attacks(square, Color::White).0 & self.pawns & self.black;
        white | black | get_knight_moves(square).0 & self.knights
    }
}

/// La pièce tassée d'un [`Change`].
#[inline(always)]
const fn packed(change: &Change) -> u32 {
    change.piece as u32 | (change.color as u32) << 3
}

/// Chaque case d'un bitboard, de la plus basse à la plus haute.
#[inline(always)]
fn each(mut bits: u64, mut visit: impl FnMut(u32)) {
    while bits != 0 {
        visit(bits.trailing_zeros());
        bits &= bits - 1;
    }
}

/// Ce qu'une pièce tassée attaque depuis `from`, ses deux jeux de rayons
/// donnés.
#[inline(always)]
fn attacks(piece: u32, from: Square, diagonals: u64, lines: u64) -> u64 {
    match piece & 7 {
        0 => {
            let color = if piece & 8 == 0 {
                Color::White
            } else {
                Color::Black
            };
            get_pawn_attacks(from, color).0
        }
        1 => get_knight_moves(from).0,
        2 => diagonals,
        3 => lines,
        4 => diagonals | lines,
        _ => 0,
    }
}

/// Si un couple se compte dans ce sens : deux pièces du même type se voient
/// l'une l'autre, et n'en font qu'un.
#[inline(always)]
const fn counted(threat: Threat) -> bool {
    (threat.attacker() ^ threat.victim()) & 7 != 0 || threat.from() < threat.to()
}

/// Toutes les menaces d'une position, sans ordre promis.
pub fn active(pieces: &Pieces, mut found: impl FnMut(Threat)) {
    let occupied = BitBoard(pieces.occupied);
    let kings = pieces.occupied
        & !(pieces.pawns | pieces.knights | pieces.bishops | pieces.rooks | pieces.queens);
    for from in occupied - BitBoard(kings) {
        let attacker = pieces.on(from as u32);
        let (diagonals, lines) = match attacker & 7 {
            0 | 1 => (0, 0),
            _ => (
                get_bishop_moves(from, occupied).0,
                get_rook_moves(from, occupied).0,
            ),
        };
        let seen = attacks(attacker, from, diagonals, lines) & pieces.victims_of(attacker);
        each(seen, |to| {
            let threat = Threat::new(attacker, pieces.on(to), from as u32, to);
            if counted(threat) {
                found(threat);
            }
        });
    }
}

/// Les menaces qu'un coup retire, ou qu'il ajoute.
pub(crate) struct Changed {
    threats: [Threat; MAX_CHANGED],
    len: usize,
}

impl Changed {
    pub(crate) const fn new() -> Self {
        Self {
            threats: [Threat(0); MAX_CHANGED],
            len: 0,
        }
    }

    /// Écrit toujours, ne compte que ce qui se compte : sans branche. Au-delà
    /// de la place, les menaces s'écrasent et [`Changed::get`] le dit.
    #[inline(always)]
    fn push(&mut self, attacker: u32, victim: u32, from: u32, to: u32) {
        let threat = Threat::new(attacker, victim, from, to);
        self.threats[self.len % MAX_CHANGED] = threat;
        self.len += usize::from(counted(threat));
    }

    /// Les menaces, ou `None` si le coup en change plus que la place.
    pub(crate) fn get(&self) -> Option<&[Threat]> {
        self.threats.get(..self.len)
    }
}

/// Ce qui est au-delà de `through`, vu de `from`, sur leur ligne commune ;
/// vide si elles n'en ont pas.
static BEYOND: [[u64; 64]; 64] = {
    let mut table = [[0; 64]; 64];
    let mut from = 0;
    while from < 64 {
        let mut index = 0;
        while index < DIRECTIONS.len() {
            let (files, ranks) = DIRECTIONS[index];
            let seen = ray(from, files, ranks);
            let mut through = 0;
            while through < 64 {
                if seen >> through & 1 == 1 {
                    table[from][through] = ray(through, files, ranks);
                }
                through += 1;
            }
            index += 1;
        }
        from += 1;
    }
    table
};

/// Les menaces qu'un coup retire et celles qu'il ajoute, dérivées des seuls
/// rayons qui passent par ses deux cases. `false`, et rien d'utilisable, pour
/// un roque ou une prise en passant, qui en touchent davantage : l'appelant
/// recalcule.
///
/// `changes` est ce que [`crate::nnue::changes`] rend pour ce coup, `pieces`
/// la position d'AVANT. Du prototype de T-0183, confronté au recalcul sur
/// 286 769 coups ; le test du même nom qu'ici le refait.
#[inline(always)]
pub(crate) fn changed(
    pieces: &Pieces,
    changes: &[Change],
    removed: &mut Changed,
    added: &mut Changed,
) -> bool {
    // `changes` rend la pièce qui part d'abord, puis la prise, puis l'arrivée.
    let (gone, taken, placed) = match changes {
        [gone, placed] if placed.added => (gone, None, placed),
        [gone, taken, placed] if placed.added && taken.square == placed.square => {
            (gone, Some(taken), placed)
        }
        _ => return false,
    };
    let (start, end) = (gone.square, placed.square);
    let (start_index, end_index) = (start as u32, end as u32);
    let (start_bit, end_bit) = (1u64 << start_index, 1u64 << end_index);
    let occupied = BitBoard(pieces.occupied);
    // Les pièces que le coup ne touche pas.
    let still = pieces.occupied & !start_bit & !end_bit;
    let (leaves, lands) = (packed(gone), packed(placed));
    let on_diagonals = (pieces.bishops | pieces.queens) & still;
    let on_lines = (pieces.rooks | pieces.queens) & still;
    let start_diagonals = get_bishop_moves(start, occupied).0;
    let start_lines = get_rook_moves(start, occupied).0;
    let end_diagonals = get_bishop_moves(end, occupied).0;
    let end_lines = get_rook_moves(end, occupied).0;
    let from_start = start_diagonals | start_lines;
    let from_end = end_diagonals | end_lines;

    // Ce que la case de départ, une fois vide, laisse voir depuis l'arrivée :
    // rien pour un cavalier, dont les deux cases n'ont pas de ligne commune,
    // et rien n'est entre elles pour les autres pièces.
    let slides_diagonally = start_diagonals & end_bit != 0;
    let behind = BEYOND[end as usize][start as usize] & from_start & still;

    // La pièce part, et tout ce qu'elle attaquait, la prise comprise.
    each(
        attacks(leaves, start, start_diagonals, start_lines) & pieces.victims_of(leaves),
        |to| removed.push(leaves, pieces.on(to), start_index, to),
    );
    // Elle arrive : les rayons de l'arrivée avant le coup, plus ce que son
    // départ a découvert derrière elle.
    let mut seen = attacks(lands, end, end_diagonals, end_lines) & still;
    let sees_behind = match lands & 7 {
        2 => slides_diagonally,
        3 => !slides_diagonally,
        4 => true,
        _ => false,
    };
    if sees_behind {
        seen |= behind;
    }
    each(seen & pieces.victims_of(lands), |to| {
        added.push(lands, pieces.on(to), end_index, to);
    });

    // Ceux qui restent et qui attaquaient la pièce sur son départ.
    let sliders_to_start = start_diagonals & on_diagonals | start_lines & on_lines;
    each(pieces.steps_to(start) & still | sliders_to_start, |from| {
        let attacker = pieces.on(from);
        if threatens(attacker, leaves) {
            removed.push(attacker, leaves, from, start_index);
        }
    });
    // Ceux dont le rayon traverse désormais le départ : la première pièce
    // au-delà, sauf si l'arrivée est sur ce rayon, d'un côté ou de l'autre.
    each(sliders_to_start, |from| {
        let beyond = BEYOND[from as usize][start as usize] & from_start;
        let first = beyond & pieces.occupied;
        let passes_end = BEYOND[from as usize][end as usize] & start_bit != 0;
        if beyond & end_bit == 0 && !passes_end && first != 0 {
            let attacker = pieces.on(from);
            if pieces.victims_of(attacker) & first != 0 {
                let to = first.trailing_zeros();
                added.push(attacker, pieces.on(to), from, to);
            }
        }
    });

    // Ceux qui attaquent la pièce sur son arrivée, dont ceux que son départ a
    // découverts derrière elle.
    let sliders_to_end = end_diagonals & on_diagonals | end_lines & on_lines;
    let attackers_of_end = pieces.steps_to(end) & still | sliders_to_end;
    let uncovered = behind
        & if slides_diagonally {
            on_diagonals
        } else {
            on_lines
        };
    each(attackers_of_end | uncovered, |from| {
        let attacker = pieces.on(from);
        if threatens(attacker, lands) {
            added.push(attacker, lands, from, end_index);
        }
    });
    if let Some(taken) = taken {
        // La prise disparaît : ce qu'elle attaquait, et ce qui l'attaquait. La
        // pièce qui l'a prise a déjà rendu la sienne plus haut.
        let victim = packed(taken);
        each(
            attacks(victim, end, end_diagonals, end_lines) & pieces.victims_of(victim),
            |to| removed.push(victim, pieces.on(to), end_index, to),
        );
        each(attackers_of_end, |from| {
            let attacker = pieces.on(from);
            if threatens(attacker, victim) {
                removed.push(attacker, victim, from, end_index);
            }
        });
    } else {
        // L'arrivée était vide : ceux dont le rayon la traversait s'arrêtent.
        each(sliders_to_end, |from| {
            let first =
                BEYOND[from as usize][end as usize] & from_end & pieces.occupied & !start_bit;
            let attacker = pieces.on(from);
            if first != 0 && pieces.victims_of(attacker) & first != 0 {
                let to = first.trailing_zeros();
                removed.push(attacker, pieces.on(to), from, to);
            }
        });
    }
    true
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use std::collections::{BTreeSet, HashMap, HashSet};

    use cozy_chess::Move;

    use super::*;
    use crate::nnue::testing::Rng;
    use crate::nnue::{BLANK, changes};
    use crate::position::piece_at;

    /// Les coups d'une position, dans l'ordre du générateur.
    fn moves_of(board: &Board) -> Vec<Move> {
        let mut moves = Vec::new();
        board.generate_moves(|piece_moves| {
            moves.extend(piece_moves);
            false
        });
        moves
    }

    /// Chaque position de `games` parties au hasard, avec le coup joué.
    fn random_walk(seed: u64, games: usize, mut visit: impl FnMut(&Board, Move)) {
        let mut rng = Rng(seed);
        for _ in 0..games {
            let mut board = Board::default();
            for _ in 0..200 {
                let moves = moves_of(&board);
                if moves.is_empty() {
                    break;
                }
                let mv = moves[usize::try_from(rng.next()).unwrap() % moves.len()];
                visit(&board, mv);
                board.play_unchecked(mv);
            }
        }
    }

    fn active_set(board: &Board) -> BTreeSet<Threat> {
        let mut set = BTreeSet::new();
        active(&Pieces::of(board), |threat| {
            assert!(set.insert(threat), "{threat:?} en double, {board}");
        });
        set
    }

    /// Les menaces d'une position par la définition, case par case et pas à
    /// pas : ni bitboard d'attaque, ni table de ce module.
    fn naive(board: &Board) -> BTreeSet<Threat> {
        let on = |square: Square| Some((piece_at(board, square)?, board.color_on(square)?));
        let at = |file: i32, rank: i32| {
            let inside = (0..8).contains(&file) && (0..8).contains(&rank);
            inside.then(|| Square::index(usize::try_from(8 * rank + file).unwrap()))
        };
        let menaced: [&[Piece]; ATTACKERS] = {
            use Piece::{Bishop, Knight, Pawn, Queen, Rook};
            [
                &[Knight, Rook],
                &[Pawn, Knight, Bishop, Rook, Queen],
                &[Pawn, Knight, Bishop, Rook],
                &[Pawn, Knight, Bishop, Rook],
                &[Pawn, Knight, Bishop, Rook, Queen],
            ]
        };
        let mut set = BTreeSet::new();
        for from in Square::ALL {
            let Some((piece, color)) = on(from) else {
                continue;
            };
            let up = if color == Color::White { 1 } else { -1 };
            let (steps, reach): (Vec<(i32, i32)>, i32) = match piece {
                Piece::Pawn => (vec![(-1, up), (1, up)], 1),
                Piece::Knight => (JUMPS.to_vec(), 1),
                Piece::Bishop => (vec![(1, 1), (1, -1), (-1, 1), (-1, -1)], 8),
                Piece::Rook => (vec![(1, 0), (-1, 0), (0, 1), (0, -1)], 8),
                Piece::Queen => (DIRECTIONS.to_vec(), 8),
                Piece::King => continue,
            };
            let (file, rank) = (from as i32 % 8, from as i32 / 8);
            for (files, ranks) in steps {
                let hit = (1..=reach)
                    .map_while(|n| at(file + n * files, rank + n * ranks))
                    .find_map(|to| Some((to, on(to)?)));
                let Some((to, (victim, theirs))) = hit else {
                    continue;
                };
                let same_pair_seen_from_the_other_end = victim == piece && from > to;
                if menaced[piece as usize].contains(&victim) && !same_pair_seen_from_the_other_end {
                    let code = |piece: Piece, color: Color| piece as u32 + 8 * color as u32;
                    set.insert(Threat::new(
                        code(piece, color),
                        code(victim, theirs),
                        from as u32,
                        to as u32,
                    ));
                }
            }
        }
        set
    }

    #[test]
    fn les_menaces_d_une_position_sont_celles_de_leur_definition() {
        let (mut positions, mut threats, mut most) = (0, 0, 0);
        random_walk(0xB117, 40, |board, _| {
            let set = active_set(board);
            assert_eq!(set, naive(board), "{board}");
            positions += 1;
            threats += set.len();
            most = most.max(set.len());
        });
        // Le témoin : des milliers de positions, plusieurs menaces chacune, et
        // loin sous la borne.
        assert!(
            positions > 5_000 && threats > 10 * positions,
            "{positions} positions, {threats} menaces"
        );
        assert!(most < MAX_ACTIVE, "{most}");
        // Comptées à la main, la position de départ n'a que des défenses. Par
        // camp : chaque tour garde un cavalier et un pion, chaque cavalier un
        // pion, chaque fou deux pions, la dame un fou et trois pions.
        assert_eq!(active_set(&Board::default()).len(), 2 * (4 + 2 + 4 + 4));
    }

    #[test]
    fn chaque_couple_a_son_numero_et_les_jumeaux_partagent_le_leur() {
        let mut rows = HashSet::new();
        let mut twins_seen = 0;
        for attacker in 0..16 {
            for victim in (0..16).filter(|&victim| threatens(attacker, victim)) {
                for from in 0..64 {
                    let attacks = ORIGINS[march(attacker)][from as usize].attacks;
                    each(attacks, |to| {
                        let threat = Threat::new(attacker, victim, from, to);
                        assert!(rows.insert(row(threat)), "{threat:?} : numéro déjà pris");
                        let twin = threat.canonical();
                        assert_eq!(twin.canonical(), twin);
                        // Le sens gardé part de la case la plus haute, celui
                        // de bullet et de Stockfish.
                        assert!((attacker ^ victim) & 7 != 0 || twin.from() > twin.to());
                        twins_seen += usize::from(twin != threat);
                    });
                }
            }
        }
        assert_eq!(rows.len(), THREATS);
        assert_eq!(rows.iter().max(), Some(&(THREATS - 1)));
        // Chaque ligne muette une seule fois, sa source jamais muette. Leur
        // nombre : la moitié des couples du même type, dans les quatre paires
        // de camps, pour le cavalier, le fou, la tour et la dame.
        let twins: Vec<_> = twins().collect();
        let silent: HashSet<_> = twins.iter().map(|&(silent, _)| silent).collect();
        assert_eq!((silent.len(), twins.len()), (twins_seen, twins_seen));
        assert_eq!(twins_seen, 4 * (336 + 560 + 896 + 1456) / 2);
        assert!(twins.iter().all(|(_, source)| !silent.contains(source)));
    }

    /// Le test d'avant énumère les menaces par `ORIGINS`, donc il ne voit pas
    /// une table où les pions d'un camp prendraient dans le sens de l'autre :
    /// leurs deux prises auraient alors le même numéro. Celles de vraies
    /// parties le disent.
    #[test]
    fn une_menace_jouee_est_dans_les_marches_qui_la_numerotent() {
        let mut pawns = [0; 2];
        random_walk(0x7E57, 20, |board, _| {
            active(&Pieces::of(board), |threat| {
                for color in Color::ALL {
                    let seen = threat.seen_by(View::new(color, board.king(color)));
                    let march = march(seen.attacker());
                    let attacks = ORIGINS[march][seen.from() as usize].attacks;
                    assert_eq!(attacks >> seen.to() & 1, 1, "{seen:?}, {board}");
                    if march < 2 {
                        pawns[march] += 1;
                    }
                }
            });
        });
        assert!(pawns.iter().all(|&seen| seen > 500), "{pawns:?}");
    }

    /// La table du moteur : une place à chaque menace, aucune partagée, toutes
    /// dedans, et la recherche y lit la ligne du numéro de l'entraîneur.
    #[test]
    fn chaque_menace_a_une_place_a_elle_dans_la_table() {
        let numbers: HashMap<_, _> = places().collect();
        assert_eq!((places().count(), numbers.len()), (THREATS, THREATS));
        assert_eq!(numbers.values().collect::<HashSet<_>>().len(), THREATS);
        assert!(numbers.keys().all(|&place| place < PLACES));
        let mut read = 0;
        random_walk(0x5EA7, 10, |board, _| {
            active(&Pieces::of(board), |threat| {
                for color in Color::ALL {
                    let view = View::new(color, board.king(color));
                    let number = row(threat.seen_by(view));
                    assert_eq!(numbers.get(&threat.row(view)), Some(&number), "{board}");
                    read += 1;
                }
            });
        });
        assert!(read > 10_000, "{read}");
    }

    /// Échiquier retourné et couleurs échangées : le même, vu par l'autre
    /// camp. Et le miroir des colonnes : les mêmes entrées, puisque le roi
    /// passe de l'autre côté.
    #[test]
    fn chaque_camp_se_voit_comme_l_autre_a_sa_place() {
        let entries = |pieces: &Pieces, view: View| {
            let mut entries = BTreeSet::new();
            active(pieces, |threat| {
                assert!(entries.insert(threat.feature(view)));
            });
            entries
        };
        let turned = |board: &Board, flip: u32, swap: bool| {
            let map = |bits: BitBoard| {
                BitBoard(
                    bits.into_iter()
                        .fold(0, |map, square| map | 1 << (square as u32 ^ flip)),
                )
            };
            let black = if swap { Color::White } else { Color::Black };
            Pieces::new(
                Piece::ALL.map(|piece| map(board.pieces(piece))),
                map(board.colors(black)),
            )
        };
        let mut seen = 0;
        random_walk(0x51D3, 6, |board, _| {
            let square =
                |color: Color, flip: usize| Square::index(board.king(color) as usize ^ flip);
            for color in Color::ALL {
                let own = entries(&Pieces::of(board), View::new(color, square(color, 0)));
                let swapped = View::new(!color, square(color, 56));
                assert_eq!(own, entries(&turned(board, 56, true), swapped), "{board}");
                let mirrored = View::new(color, square(color, 7));
                assert_eq!(own, entries(&turned(board, 7, false), mirrored), "{board}");
                seen += own.len();
            }
        });
        assert!(seen > 10_000, "{seen}");
    }

    #[test]
    fn la_derivation_d_un_coup_rend_les_menaces_de_l_enfant() {
        let (mut derived, mut taken, mut promoted, mut given_up, mut full) = (0, 0, 0, 0, 0);
        random_walk(0x9E37_79B9, 400, |board, mv| {
            let mut buffer = [BLANK; 4];
            let count = changes(board, mv, &mut buffer);
            let (mut removed, mut added) = (Changed::new(), Changed::new());
            if !changed(
                &Pieces::of(board),
                &buffer[..count],
                &mut removed,
                &mut added,
            ) {
                // Un roque ou une prise en passant, et rien d'autre.
                let castle = count == 4;
                let en_passant = count == 3 && buffer[1].square != buffer[2].square;
                assert!(castle || en_passant, "{board} {mv}");
                given_up += 1;
                return;
            }
            let (Some(removed), Some(added)) = (removed.get(), added.get()) else {
                full += 1;
                return;
            };
            let mut child = board.clone();
            child.play_unchecked(mv);
            let mut set = active_set(board);
            for threat in removed {
                assert!(
                    set.remove(threat),
                    "{threat:?} retirée sans y être, {board} {mv}"
                );
            }
            for threat in added {
                assert!(
                    set.insert(*threat),
                    "{threat:?} ajoutée deux fois, {board} {mv}"
                );
            }
            assert_eq!(set, active_set(&child), "{board} {mv}");
            derived += 1;
            taken += usize::from(count == 3);
            promoted += usize::from(mv.promotion.is_some());
        });
        // Le témoin : chaque sorte de coup y passe.
        assert!(
            derived > 40_000 && taken > 2_000 && promoted > 200 && given_up > 20,
            "{derived} coups, {taken} prises, {promoted} promotions, {given_up} rendus"
        );
        assert!(
            full * 1_000 < derived,
            "{full} coups au-delà de la place, sur {derived}"
        );
    }

    /// Un coup qui dépasse la place le dit au lieu de rendre une liste
    /// tronquée.
    #[test]
    fn une_liste_trop_courte_ne_se_lit_pas() {
        let mut list = Changed::new();
        for to in 0..u32::try_from(MAX_CHANGED).unwrap() {
            assert_eq!(list.get().unwrap().len(), to as usize);
            list.push(0, 1, 0, to);
        }
        assert_eq!(list.get().unwrap().len(), MAX_CHANGED);
        list.push(0, 1, 0, 63);
        assert!(list.get().is_none());
    }
}
