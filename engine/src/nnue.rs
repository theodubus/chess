//! Évaluation NNUE (B4, chantier A21) : un petit réseau `(768 → 128) × 2 → 1`,
//! embarqué dans le binaire ([`embedded`]) et employé par défaut par la couche
//! UCI ; l'option `EvalFile` en charge un autre, ou rend l'évaluation faite
//! main. La recherche seule (`Search::new`) évalue à la main : sans réseau,
//! rien ne change, pas un nœud de différence.
//!
//! # Tout ce qui suit est lu au source, au commit qu'on épingle
//!
//! L'entraîneur est bullet, lu au commit `10e7e82` (24 sept. 2026) ; ses
//! données passent par `viriformat` 2.0.1 et `bulletformat` 1.8.0, les
//! versions qu'il emploie à ce commit. Un réseau ne vaut que si le moteur
//! calcule EXACTEMENT les entrées sur lesquelles il a été entraîné : une case
//! retournée d'un côté et pas de l'autre ne fait rien planter, elle donne un
//! réseau qui évalue une autre position que celle qu'on lui montre. Aucun
//! test du moteur seul ne le verrait ; c'est pourquoi un test de `tools/`
//! confronte [`feature`] au code même de `bulletformat`.
//!
//! - **Les entrées** (`Chess768`, `bullet_lib/src/game/inputs/chess768.rs`) :
//!   une par (camp, pièce, case), vue par chacun des deux camps.
//!   `bulletformat` retourne l'échiquier quand les Noirs ont le trait —
//!   `ChessBoard::from_raw` échange les couleurs et applique `swap_bytes` à
//!   chaque bitboard. Ramené aux cases réelles, l'indice vu par un camp est
//!   `384 × (pièce adverse) + 64 × type + case`, la case retournée (`^ 56`)
//!   quand ce camp est noir : chacun se voit « blanc », son roque en bas.
//! - **Le fichier** (`examples/simple.rs`, `SavedFormat`,
//!   `to_quantised_buffer`) : les poids de la couche cachée, une ligne de 128
//!   par entrée, quantifiés par `QA` ; ses biais, par `QA` ; les 256 poids de
//!   sortie — ceux du camp au trait d'abord —, par `QB` ; le biais de sortie,
//!   par `QA × QB`. Des `i16` petit-boutistes, arrondis, puis un bourrage
//!   jusqu'au multiple de 64 octets.
//! - **Les seaux** (n° 17 ; [`Arch`]) : avec des seaux de roi
//!   (`ChessBucketsMirrored`), chaque camp lit ses entrées dans le bloc de
//!   768 que choisit la case de son roi, dans son propre repère, la colonne
//!   retournée si ce roi est sur e à h ; avec des seaux de sortie
//!   (`MaterialCount`), un jeu de poids de sortie par tranche du nombre de
//!   pièces. Le fichier range les lignes bloc par bloc, et les poids de
//!   sortie seau par seau — la transposée de la matrice de bullet. Sans
//!   seaux, tout cela vaut l'identité : un bloc, pas de retournement, un
//!   seau.
//! - **La sortie** (`Network::evaluate` de l'exemple) : SCReLU — l'entrée
//!   bornée à `[0, QA]` puis élevée au carré —, produit scalaire, division par
//!   `QA`, biais, × `SCALE`, division par `QA × QB`. Les mêmes étapes et les
//!   mêmes troncatures ici.
//! - **Les menaces** (B-0117 ; [`crate::threats`]), si l'architecture en a :
//!   59 808 entrées de plus, à côté de celles des pièces, dans le même
//!   accumulateur pour l'entraîneur. Leurs poids sont en `i8`, quantifiés par
//!   `QA` aussi, une ligne de `HIDDEN` octets par menace, au bout du fichier
//!   avant le bourrage. Aucun réseau embarqué n'en a encore.
//!
//! # Ce qu'un réseau chargé ne peut pas faire
//!
//! **Déborder**, et c'est garanti AU CHARGEMENT, pas espéré. Un accumulateur
//! est le biais plus au plus 32 lignes — autant que de pièces sur un
//! échiquier légal —, et [`Network::from_bytes`] refuse un réseau dont une
//! unité, avec ses 32 plus grands poids, sortirait d'un `i16`. Il refuse
//! aussi un poids de sortie au-delà de `i16::MAX / QA` = 128 en valeur
//! absolue : le produit d'une activation bornée par son poids tient alors
//! sur seize bits, ce dont le produit scalaire a besoin pour se vectoriser
//! (voir `dot`). Cette borne suffit au produit scalaire lui-même, à toute
//! largeur : il se somme en `i32` par tranches de 256 termes d'au plus
//! `QA² × 128` — une tranche tient, ce qu'une assertion vérifie à la
//! COMPILATION —, puis en `i64`, comme le reste. Un réseau entraîné par
//! bullet avec ses réglages par défaut passe les deux : `AdamW` y borne les
//! poids à ±1,98, soit 505 et 127 une fois quantifiés — 16 665 au plus dans
//! un accumulateur, 127 par poids de sortie.
//!
//! La première couche dense d'un réseau multicouche suit la même règle : un
//! poids au-delà de `2 × QL1` = 1 024 est refusé au chargement — bullet en
//! écrit au plus 1 014 —, et elle se somme en `i32` par tranches de 32
//! termes d'au plus `QA² × 1 024`, qu'une assertion à la compilation garde
//! de même, puis en `i64` (ADR-0048). Elle ne lit que les poids de ses
//! activations non nulles, le produit creux de Stockfish 19 : une somme
//! entière ne dépend pas de l'ordre de ses termes, donc le même arbre que le
//! produit dense, que les tests gardent pour le lui confronter (T-0071).
//!
//! **Et elle joue à huit bits** quand elle a seize sorties
//! ([`Network::in_bytes`], ADR-0058) : activations `u8`, poids `i8`, quatre
//! produits à la fois. Une paire de produits peut y passer seize bits ; elle
//! se borne, de la même façon en AVX2 et en Rust ordinaire, puis tout se somme
//! en `i32`, loin de sa borne : 2 × 32 768 au plus par groupe de quatre.
//!
//! Les menaces ont leur accumulateur à elles, qui ne peut pas déborder, quels
//! que soient ses poids : au plus 240 menaces de 127 au plus, 30 480. Les
//! deux se somment à l'évaluation, par une addition qui sature : bornée
//! ensuite à `[0, QA]`, une somme saturée rend la valeur exacte (ADR-0057).
//!
//! **Sortir de la plage des scores ordinaires** : la sortie est bornée à
//! `MATE_THRESHOLD - 1`, sans quoi un réseau exotique annoncerait un mat.
//!
//! # Où vivent les accumulateurs
//!
//! Dans une pile indexée par ply qui appartient à la recherche, jamais dans le
//! `Board` : c'est la contrainte d'architecture posée avec le copy-make (A5),
//! et la raison pour laquelle [`Network::apply_move`] dérive tout du plateau
//! PARENT et du coup, sans rien demander au `play_unchecked` opaque de
//! `cozy-chess`. La dérivation est celle que `tools/src/bin/nnue_probe.rs`
//! avait confrontée à la vérité terrain le 14 sept. 2026 — 283 677 coups,
//! roques, prises en passant et promotions compris, sans un écart — et elle
//! vit désormais ici, seule copie.

use std::sync::{Arc, OnceLock};

use cozy_chess::{BitBoard, Board, Color, File, Move, Piece, Square};

use crate::eval::MATE_THRESHOLD;
use crate::position::piece_at;
use crate::threats::{self, Changed, Pieces, THREATS, View};

/// Nombre d'entrées : 2 camps relatifs × 6 pièces × 64 cases.
pub const INPUTS: usize = 768;

/// Taille de la couche cachée, pour chacune des deux perspectives.
pub const HIDDEN: usize = 384;

/// Quantification de la couche cachée, poids et biais.
pub const QA: i32 = 255;

/// Quantification des poids de sortie.
pub const QB: i32 = 64;

/// Échelle : la sortie du réseau, multipliée par elle, est en centièmes de
/// pion. C'est l'`eval_scale` de l'entraînement, qui y convertit les scores
/// de la recherche en probabilités de gain par `sigmoïde(score / SCALE)`.
pub const SCALE: i32 = 400;

/// Le plus de pièces qu'un échiquier légal puisse porter : la borne sur
/// laquelle repose la garantie de non-débordement de l'accumulateur.
const MAX_PIECES: usize = 32;

/// L'architecture d'un réseau au-delà de sa largeur : ce que son fichier ne
/// dit pas, et que le moteur doit savoir pour le lire (n° 17). Lue au source
/// de bullet `10e7e82` — `ChessBucketsMirrored`
/// (`bullet_lib/src/game/inputs/chess_buckets.rs`) et `MaterialCount`
/// (`bullet_lib/src/game/outputs.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arch {
    /// Les seaux de roi : une disposition de 32 cases — les colonnes a à d
    /// de chaque rangée, la rangée 1 d'abord —, que bullet étend en miroir
    /// aux colonnes e à h. `None` : les entrées `Chess768`, un seul bloc et
    /// pas de miroir.
    pub king_buckets: Option<[u8; 32]>,
    /// Le nombre de seaux de sortie, de 1 à 32 : un jeu de poids de sortie
    /// par tranche du nombre de pièces sur l'échiquier.
    pub output_buckets: usize,
    /// Les entrées de menaces ([`crate::threats`]) à côté de celles des
    /// pièces. Un binaire qui n'en porte pas le calcul — [`WITH_THREATS`] —
    /// refuse un réseau qui en a.
    pub threats: bool,
    /// Les couches denses après l'accumulateur. `None` : la sortie lit
    /// directement les deux accumulateurs activés, comme tous les réseaux
    /// embarqués jusqu'ici.
    pub layers: Option<Layers>,
}

/// Les couches denses d'un réseau multicouche (n° 23, feuille de route du
/// 31 oct., point 3) : la pile de l'exemple de bullet,
/// `examples/progression/4_multi_layer.rs` au commit `10e7e82`. Chaque
/// accumulateur passe par `CReLU`, et ses deux moitiés se multiplient terme
/// à terme — `HIDDEN / 2` produits par camp, le camp au trait d'abord ;
/// puis `HIDDEN → l1`, l'activation que dit `dual`, `→ l2`, `SCReLU`,
/// `l2 → 1`, chaque couche avec un jeu de poids par seau de sortie. La première est
/// quantifiée en `i16` par [`QL1`], les deux suivantes restent en
/// flottants, comme bullet les écrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layers {
    /// Les sorties de la première couche dense, par seau.
    pub l1: usize,
    /// Les sorties de la deuxième, par seau.
    pub l2: usize,
    /// Ce que la deuxième couche lit de chaque sortie `x` de la première.
    /// `false` : son `SCReLU`, comme l'exemple. `true` : `x` puis `x²`, bornés
    /// chacun à `[0, 1]`, comme `examples/advanced/main.rs` du même commit —
    /// toutes les sorties d'abord, puis tous leurs carrés. Une sortie négative
    /// partout y garde un gradient, quand `SCReLU` la laisse mourir : 47 des
    /// 128 de n10r16h512l (ADR-0059).
    pub dual: bool,
}

impl Layers {
    /// Les entrées de la deuxième couche, par seau.
    #[must_use]
    pub const fn second_inputs(&self) -> usize {
        if self.dual { 2 * self.l1 } else { self.l1 }
    }
}

/// Quantification des poids de la première couche dense d'un réseau
/// multicouche : `quantise::<i16>(512)`. L'exemple de bullet écrit
/// `quantise::<i8>(64)`, dont le pas, 1/64, est du même ordre que le poids
/// médian qu'il arrondit : n10r16h512l s'en écartait de l'entraîneur
/// jusqu'à 98 centièmes, quand `i16` à × 512 rejoint presque le plancher
/// que laisse l'accumulateur (ADR-0048, J-2026-12-17-K).
pub const QL1: i32 = 512;

/// Le plus grand poids de la première couche dense admis au chargement, en
/// valeur absolue : 2,0 en flottant, quand bullet borne ses poids à ±1,98.
/// C'est la borne sur laquelle repose [`L1_CHUNK`].
const MAX_L1_WEIGHT: i32 = 2 * QL1;

/// Les plus grandes couches denses que le moteur sait évaluer : leurs
/// sorties vivent sur la pile, sans allocation par évaluation. Publiques
/// pour le test de `tools/candidat-reseau.py`, qui refuse au-delà (T-0075).
pub const MAX_L1: usize = 64;
/// La plus grande deuxième couche dense, comme [`MAX_L1`].
pub const MAX_L2: usize = 64;

/// Les entrées de la plus grande deuxième couche : chaque sortie de la première,
/// et son carré.
const MAX_SECOND_INPUTS: usize = 2 * MAX_L1;

impl Arch {
    /// Le nombre de blocs de [`INPUTS`] entrées : un par seau de roi.
    #[must_use]
    pub const fn input_buckets(&self) -> usize {
        let Some(layout) = self.king_buckets else {
            return 1;
        };
        let mut highest = 0;
        let mut index = 0;
        while index < layout.len() {
            if layout[index] > highest {
                highest = layout[index];
            }
            index += 1;
        }
        highest as usize + 1
    }

    /// Le nombre de `i16` du fichier, dans l'ordre où bullet les écrit : les
    /// lignes de la couche cachée, ses biais, puis pour chaque seau de sortie
    /// ses `2 × HIDDEN` poids, et enfin un biais par seau.
    #[must_use]
    pub const fn values(&self) -> usize {
        INPUTS * self.input_buckets() * HIDDEN + HIDDEN + self.output_buckets * (2 * HIDDEN + 1)
    }

    /// Les octets que bullet écrit avant son bourrage. Sans couches denses :
    /// les `i16` de [`Arch::values`]. Avec : l'accumulateur en `i16`, la
    /// première couche dense en `i16`, ses biais et les deux couches
    /// suivantes en `f32` — `l1w`, `l1b`, `l2w`, `l2b`, `l3w`, `l3b`, dans
    /// l'ordre de `SavedFormat`. Les lignes de menaces viennent en dernier.
    #[must_use]
    pub const fn bytes(&self) -> usize {
        self.bytes_before_threats() + self.threat_bytes()
    }

    /// Les octets des lignes de menaces, à la fin du fichier : un par poids.
    const fn threat_bytes(&self) -> usize {
        if self.threats { THREATS * HIDDEN } else { 0 }
    }

    /// Ceux de tout le reste : le fichier d'un réseau sans menaces.
    #[must_use]
    pub const fn bytes_before_threats(&self) -> usize {
        let Some(layers) = self.layers else {
            return 2 * self.values();
        };
        let buckets = self.output_buckets;
        let floats = buckets * layers.l1
            + buckets * layers.l2 * layers.second_inputs()
            + buckets * layers.l2
            + buckets * layers.l2
            + buckets;
        2 * (INPUTS * self.input_buckets() * HIDDEN + HIDDEN)
            + 2 * buckets * layers.l1 * HIDDEN
            + 4 * floats
    }

    /// Taille exacte d'un fichier de ce réseau : ses octets, puis le
    /// bourrage de bullet jusqu'au multiple de 64.
    #[must_use]
    pub const fn file_bytes(&self) -> usize {
        self.bytes().div_ceil(64) * 64
    }

    /// Le bloc d'entrées et le retournement de colonne que choisit le roi de
    /// `perspective` sur `king` : l'entrée `f` de ce camp devient
    /// `décalage + (f ^ masque)`. Dans le repère du camp — son roque en bas,
    /// `our_ksq` et `opp_ksq ^ 56` de `bulletformat` —, le seau est celui de
    /// la disposition, et un roi sur les colonnes e à h retourne la colonne
    /// de chaque entrée (`^ 7`), comme `ChessBucketsMirrored::map_features`.
    #[must_use]
    pub fn king_key(&self, perspective: Color, king: Square) -> (usize, usize) {
        let Some(layout) = self.king_buckets else {
            return (0, 0);
        };
        let square = relative(perspective, king);
        let (file, rank) = (square % 8, square / 8);
        let mirrored = file > 3;
        let column = if mirrored { 7 - file } else { file };
        let bucket = usize::from(layout[4 * rank + column]);
        (INPUTS * bucket, if mirrored { 7 } else { 0 })
    }

    /// L'indice d'une pièce vue par `perspective`, dont le roi est sur
    /// `king` : l'entrée `Chess768` de [`feature`], déplacée dans le bloc du
    /// seau et retournée s'il le faut.
    #[must_use]
    pub fn feature(
        &self,
        perspective: Color,
        king: Square,
        color: Color,
        piece: Piece,
        square: Square,
    ) -> usize {
        bucketed(
            self.king_key(perspective, king),
            perspective,
            color,
            piece,
            square,
        )
    }

    /// Le seau de sortie d'une position qui porte `pieces` pièces, rois
    /// compris : `(pièces − 2) / ⌈32 / seaux⌉`, comme `MaterialCount::bucket`.
    #[must_use]
    pub const fn output_bucket(&self, pieces: usize) -> usize {
        pieces.saturating_sub(2) / 32usize.div_ceil(self.output_buckets)
    }
}

/// La disposition à dix seaux de roi de l'exemple de bullet,
/// `examples/progression/3_input_buckets.rs` au commit `10e7e82` : la rangée
/// 1 case par case, la 2 par paires de colonnes, puis une rangée, une
/// rangée, deux rangées, deux rangées (n° 17, N5r10).
#[rustfmt::skip]
pub const KING_BUCKETS_10: [u8; 32] = [
    0, 1, 2, 3,
    4, 4, 5, 5,
    6, 6, 6, 6,
    7, 7, 7, 7,
    8, 8, 8, 8,
    8, 8, 8, 8,
    9, 9, 9, 9,
    9, 9, 9, 9,
];

/// La disposition à seize seaux de roi de l'exemple avancé de bullet,
/// `examples/advanced/main.rs` au commit `10e7e82` : les rangées 1 et 2 case
/// par case, puis une rangée, une rangée, deux rangées, deux rangées, chacune
/// par paires de colonnes (B-0020, la séance C4). Elle raffine
/// [`KING_BUCKETS_10`] sans rien en défaire — chacun de ses seaux tient dans
/// un seul des dix —, si bien qu'un réseau à seize seaux ne diffère de son
/// prédécesseur que par la résolution, là où le roi passe le plus de temps.
#[rustfmt::skip]
pub const KING_BUCKETS_16: [u8; 32] = [
     0,  1,  2,  3,
     4,  5,  6,  7,
     8,  8,  9,  9,
    10, 10, 11, 11,
    12, 12, 13, 13,
    12, 12, 13, 13,
    14, 14, 15, 15,
    14, 14, 15, 15,
];

/// La même, grossie à quatre seaux : la rangée 1 par paires de colonnes, la
/// rangée 2, puis tout le reste. Lue nulle part — un choix (n° 17, N5r4).
#[rustfmt::skip]
pub const KING_BUCKETS_4: [u8; 32] = [
    0, 0, 1, 1,
    2, 2, 2, 2,
    3, 3, 3, 3,
    3, 3, 3, 3,
    3, 3, 3, 3,
    3, 3, 3, 3,
    3, 3, 3, 3,
    3, 3, 3, 3,
];

/// L'architecture des réseaux de ce binaire, l'embarqué comme ceux
/// qu'`EvalFile` charge : N6r4, quatre seaux de roi en miroir, huit seaux de sortie.
///
/// Un champ par ligne, même long : `tools/candidat-reseau.py` les relit ainsi.
#[rustfmt::skip]
pub const ARCH: Arch = Arch {
    king_buckets: Some(KING_BUCKETS_16),
    output_buckets: 8,
    threats: true,
    layers: None,
};

/// Si ce binaire sait calculer des menaces : l'architecture qu'il embarque en
/// a, ou les tests, ou l'entraîneur le demandent par la fonctionnalité
/// `threats`. Une constante : le binaire qui joue sans menaces ne porte ni
/// leurs accumulateurs, ni une branche pour elles.
pub const WITH_THREATS: bool = ARCH.threats || cfg!(test) || cfg!(feature = "threats");

// Une couche dense multiplie les deux moitiés d'un accumulateur : il en
// faut deux.
const _: () = assert!(ARCH.layers.is_none() || HIDDEN.is_multiple_of(2));

// Un seau de sortie par tranche du nombre de pièces : de 1 à 32 seaux, le
// plus haut — 32 pièces — tombant toujours sous `output_buckets`.
const _: () = assert!(ARCH.output_buckets >= 1 && ARCH.output_buckets <= MAX_PIECES);

/// Taille exacte d'un fichier de réseau de ce binaire. Un réseau d'une autre
/// architecture a une autre taille de fichier, et il est refusé.
pub const FILE_BYTES: usize = ARCH.file_bytes();

/// Le plus grand poids de sortie admis, en valeur absolue : `QA` fois lui
/// tient dans un `i16`, si bien que [`dot`] peut multiplier sur seize bits.
const MAX_OUTPUT_WEIGHT: i32 = i16::MAX as i32 / QA;

/// Le nombre de termes que [`dot`] somme en `i32` avant de passer en `i64`.
const DOT_CHUNK: usize = 256;

// Une tranche de `DOT_CHUNK` termes d'au plus `QA² × 128` chacun tient dans
// un `i32` — 2 130 739 200, sous `i32::MAX` — dès que chaque poids de sortie
// respecte la borne. Vérifié à la compilation. Les tranches, et les deux
// camps, se somment en `i64` : aucune largeur de couche ne fait déborder le
// produit, la borne par poids suffit, et rien ne reste à vérifier à
// l'exécution (n° 17, étape 1). Avant, la largeur entière se sommait en
// `i32`, et une couche de plus de 128 unités cessait de compiler.
const _: () = assert!(
    DOT_CHUNK as i64 * MAX_OUTPUT_WEIGHT as i64 * (QA as i64 * QA as i64) <= i32::MAX as i64
);

/// `QA` en `i16`, la borne de l'activation dans [`dot`].
const QA_I16: i16 = {
    assert!(QA <= i16::MAX as i32);
    QA as i16
};

// Les recalculs d'un camp dans `apply_move`, comptés par fil pour les tests :
// un recalcul fait à la place d'une mise à jour rend le même accumulateur, et
// seul ce compte distingue l'un de l'autre.
#[cfg(test)]
thread_local! {
    static REFRESHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Les lignes ajoutées ou retirées par les recalculs repris du cache, comptées
// par fil pour les tests : un cache ignoré rend le même accumulateur qu'un
// cache servi, et seul ce compte distingue l'un de l'autre.
#[cfg(test)]
thread_local! {
    static CACHED_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Les recalculs des menaces d'un camp dans `apply_move`, comptés comme
// `REFRESHES` et pour la même raison.
#[cfg(test)]
thread_local! {
    static THREAT_REFRESHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Les mises à jour fondues en un seul passage ([`Network::update_side`]),
// comptées par fil pour les tests : le chemin général rend le même
// accumulateur, plus lentement, et seul ce compte distingue l'un de l'autre.
#[cfg(test)]
thread_local! {
    static MERGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Une ligne de poids, au début d'une ligne de cache.
///
/// Un `Box<[[i16; N]]>` ne promet que deux octets d'alignement, et la grande
/// réserve d'un allocateur commence à seize octets d'une page : une lecture
/// de 256 bits sur deux chevauchait alors deux lignes de cache. Avec la mise
/// à jour en un passage de [`Network::update_side`], × 0,945 du temps à arbre
/// identique sur quatre runners, de × 0,932 à × 0,965 (J-2026-12-25-K).
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Row<const N: usize>([i16; N]);

/// Les lignes de `weights`, chacune au début d'une ligne de cache.
fn rows<const N: usize>(weights: &[i16]) -> Box<[Row<N>]> {
    let (chunks, _) = weights.as_chunks::<N>();
    let mut rows = crate::memory::vec_with_capacity(chunks.len());
    rows.extend(chunks.iter().map(|&chunk| Row(chunk)));
    rows.into_boxed_slice()
}

/// Une ligne de poids de menaces, au début d'une ligne de cache comme
/// [`Row`]. **Ses octets ne sont pas dans l'ordre des unités** : par blocs de
/// [`THREAT_BLOCK`], dans celui que rend l'entrelacement d'AVX2
/// ([`BLOCK_ORDER`]), qui n'a alors rien à remettre en place.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(align(64))]
struct ThreatRow([i8; HIDDEN]);

/// La ligne qui ne change rien : de quoi remplir les places vides.
static NOTHING: ThreatRow = ThreatRow([0; HIDDEN]);

/// Les octets d'un bloc de [`ThreatRow`] : un registre AVX2.
const THREAT_BLOCK: usize = 32;

// Toute la ligne se lit par blocs, et les tuiles d'AVX2 en font huit registres
// de seize sommes.
const _: () = assert!(!WITH_THREATS || HIDDEN.is_multiple_of(4 * THREAT_BLOCK));

/// Où va chaque groupe de huit octets d'un bloc : `vpunpcklbw` et
/// `vpunpckhbw` entrelacent deux lignes moitié par moitié de registre, si bien
/// que le premier rend les octets 0 à 7 et 16 à 23, le second les autres.
const BLOCK_ORDER: [usize; 4] = [0, 16, 8, 24];

/// Les lignes de menaces d'un fichier, prêtes pour le calcul : chacune à sa
/// place ([`threats::places`]), ses blocs dans l'ordre de [`BLOCK_ORDER`], et
/// celles que l'entraîneur n'apprend pas remplies de celle qui porte leurs
/// poids ([`threats::twins`]).
fn threat_rows(weights: &[i8]) -> Box<[ThreatRow]> {
    let mut rows = crate::memory::vec_with_capacity(threats::PLACES);
    rows.resize(threats::PLACES, NOTHING);
    let weights = weights.as_chunks::<HIDDEN>().0;
    // Un numéro que l'entraîneur n'apprend pas prend les poids de l'autre sens.
    let mut learned: Vec<usize> = (0..THREATS).collect();
    for (silent, source) in threats::twins() {
        learned[silent] = source;
    }
    for (place, number) in threats::places() {
        for (packed, units) in rows[place]
            .0
            .as_chunks_mut::<THREAT_BLOCK>()
            .0
            .iter_mut()
            .zip(weights[learned[number]].as_chunks::<THREAT_BLOCK>().0)
        {
            for (eight, &first) in packed.as_chunks_mut::<8>().0.iter_mut().zip(&BLOCK_ORDER) {
                eight.copy_from_slice(&units[first..first + 8]);
            }
        }
    }
    rows.into_boxed_slice()
}

/// Une moitié de la couche cachée : ce que voit un camp, avant activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(align(64))]
pub struct Accumulator([i16; HIDDEN]);

impl Default for Accumulator {
    fn default() -> Self {
        Self([0; HIDDEN])
    }
}

impl Accumulator {
    /// Ajoute une ligne de poids. L'arithmétique est modulaire : elle ne
    /// déborde jamais sur un réseau accepté et un échiquier légal, et sur une
    /// position qui ne l'est pas elle rend une valeur fausse plutôt que de
    /// paniquer — l'ajout et le retrait restent l'un l'inverse de l'autre.
    fn add(&mut self, row: &[i16; HIDDEN]) {
        for (value, &weight) in self.0.iter_mut().zip(row) {
            *value = value.wrapping_add(weight);
        }
    }

    /// Sa somme avec l'accumulateur des menaces du même camp, SATURÉE : aucun
    /// des deux ne déborde, mais leur somme le pourrait. L'activation borne
    /// ensuite à `[0, QA]`, loin des deux bornes d'un `i16` : une valeur
    /// saturée et la valeur exacte y donnent le même résultat.
    fn with_threats(&self, threats: &Self) -> Self {
        let mut sum = *self;
        for (value, &threat) in sum.0.iter_mut().zip(&threats.0) {
            *value = value.saturating_add(threat);
        }
        sum
    }

    /// Retire une ligne de poids, l'inverse exact de [`Accumulator::add`].
    fn sub(&mut self, row: &[i16; HIDDEN]) {
        for (value, &weight) in self.0.iter_mut().zip(row) {
            *value = value.wrapping_sub(weight);
        }
    }
}

/// Les deux moitiés d'une position, indexées par camp : `[Blancs, Noirs]`.
///
/// Rangées par camp et non par trait : un coup nul change le trait sans
/// déplacer une pièce, et les laisse donc telles quelles. Un binaire qui sait
/// les menaces ([`WITH_THREATS`]) y garde aussi les deux accumulateurs des
/// menaces, `[Blancs, Noirs]`, à partir de [`THREAT_SIDES`].
pub type Accumulators = [Accumulator; if WITH_THREATS { 4 } else { 2 }];

/// Un accumulateur par camp, le camp au trait d'abord : ce que lit la première
/// couche dense.
type Sides<'a> = [&'a Accumulator; 2];

/// Où commencent les accumulateurs des menaces dans [`Accumulators`].
const THREAT_SIDES: usize = 2;

// L'accumulateur des menaces ne déborde JAMAIS, quels que soient ses poids :
// il n'y a rien à refuser au chargement. Et ses retraits non plus, chaque
// valeur intermédiaire étant modulaire.
const _: () = assert!(threats::MAX_ACTIVE * 128 <= i16::MAX as usize);

/// Le cache des recalculs — la « finny table » des moteurs à seaux de roi :
/// pour chaque camp et chaque bloc de roi, seau et retournement compris, le
/// dernier accumulateur calculé dans ce bloc et les pièces qu'il compte.
///
/// Quand un roi change de bloc, toutes les entrées de son camp changent de
/// ligne, et un recalcul de zéro ajoute une ligne par pièce — jusqu'à 32. Le
/// bloc d'arrivée a presque toujours servi peu avant, sur une position
/// voisine : on repart de ce qu'il gardait, et seules les pièces qui diffèrent
/// s'ajoutent ou se retirent. L'arithmétique étant modulaire, l'ordre des
/// lignes ne change rien : l'accumulateur rendu est celui du recalcul au bit
/// près, donc l'arbre aussi (la file du 20 oct. 2026, phase 2).
///
/// Propre à UN réseau — [`Network::refresh_cache`] — et à un fil : la
/// recherche en garde un par fil et le recrée quand elle change de réseau.
/// Neuve, chaque entrée vaut l'échiquier vide, le biais et aucune pièce : son
/// premier emploi est un recalcul ordinaire, sans cas particulier.
pub struct RefreshCache {
    /// Par camp, puis par bloc : `2 × seau + retourné`.
    entries: Box<[CachedSide]>,
}

/// Une entrée du cache : un accumulateur et les pièces qu'il compte.
#[derive(Clone, Copy)]
struct CachedSide {
    accumulator: Accumulator,
    /// Par camp et par type, comme [`Board::colored_pieces`].
    pieces: [[BitBoard; Piece::NUM]; Color::NUM],
}

/// L'indice de l'entrée d'une pièce, vue par `perspective`.
///
/// Voir l'en-tête du module pour la dérivation depuis `bulletformat`.
#[must_use]
pub fn feature(perspective: Color, color: Color, piece: Piece, square: Square) -> usize {
    let side = if color == perspective { 0 } else { 384 };
    side + 64 * piece as usize + relative(perspective, square)
}

/// L'entrée `Chess768` d'une pièce, placée dans le bloc et sous le
/// retournement `(offset, flip)` que choisit le roi du camp
/// ([`Arch::king_key`]) : la seule écriture de cette règle, que l'indice
/// d'[`Arch::feature`], le recalcul et la mise à jour empruntent tous.
fn bucketed(
    (offset, flip): (usize, usize),
    perspective: Color,
    color: Color,
    piece: Piece,
    square: Square,
) -> usize {
    offset + (feature(perspective, color, piece, square) ^ flip)
}

/// Une case dans le repère de `perspective` : retournée (`^ 56`) pour les
/// Noirs, chacun se voyant « blanc », son roque en bas.
fn relative(perspective: Color, square: Square) -> usize {
    if perspective == Color::White {
        square as usize
    } else {
        square as usize ^ 56
    }
}

/// Une pièce qui apparaît ou disparaît d'une case : tout ce qu'un coup fait à
/// un accumulateur, qui n'est qu'une somme de contributions par (camp, pièce,
/// case).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    /// `true` si la pièce apparaît, `false` si elle disparaît.
    pub added: bool,
    /// Le type de la pièce — après promotion le cas échéant.
    pub piece: Piece,
    /// Le camp qui la possède.
    pub color: Color,
    /// La case où elle apparaît ou disparaît.
    pub square: Square,
}

/// Valeur de remplissage d'un tampon de [`Change`] : jamais lue au-delà du
/// compte que rend [`changes`].
pub const BLANK: Change = Change {
    added: false,
    piece: Piece::Pawn,
    color: Color::White,
    square: Square::A1,
};

/// Dérive du plateau parent et du coup ce que le coup fait aux pièces, SANS le
/// jouer. Rend le nombre de modifications écrites dans `out` : au plus
/// quatre — le roque en fait quatre, la promotion avec capture trois. **Les
/// pièces qui partent d'abord**, celles qui arrivent ensuite :
/// [`Network::update_side`] lit cet ordre.
///
/// Les deux cas qu'on rate, et que la vérité terrain a vérifiés :
/// - **le roque**, que `cozy-chess` note roi-prend-tour : la case d'arrivée
///   porte NOTRE tour, et roi et tour finissent sur des cases fixées par le
///   côté du roque, pas par le coup ;
/// - **la prise en passant**, dont la case d'arrivée est vide : le pion pris
///   est sur la rangée de départ du pion qui prend.
pub fn changes(board: &Board, mv: Move, out: &mut [Change; 4]) -> usize {
    debug_assert!(
        piece_at(board, mv.from).is_some(),
        "coup {mv} sans pièce sur sa case de départ"
    );
    let Some(moving) = piece_at(board, mv.from) else {
        return 0;
    };
    let us = board.side_to_move();
    let them = !us;
    let mut count = 0;
    let mut push = |added: bool, piece: Piece, color: Color, square: Square| {
        if let Some(slot) = out.get_mut(count) {
            *slot = Change {
                added,
                piece,
                color,
                square,
            };
            count += 1;
        }
    };

    if moving == Piece::King && board.colors(us).has(mv.to) {
        let rank = mv.from.rank();
        let (king_to, rook_to) = if mv.to.file() > mv.from.file() {
            (Square::new(File::G, rank), Square::new(File::F, rank))
        } else {
            (Square::new(File::C, rank), Square::new(File::D, rank))
        };
        push(false, Piece::King, us, mv.from);
        push(false, Piece::Rook, us, mv.to);
        push(true, Piece::King, us, king_to);
        push(true, Piece::Rook, us, rook_to);
        return count;
    }

    push(false, moving, us, mv.from);
    if let Some(taken) = piece_at(board, mv.to) {
        push(false, taken, them, mv.to);
    } else if moving == Piece::Pawn && mv.from.file() != mv.to.file() {
        push(
            false,
            Piece::Pawn,
            them,
            Square::new(mv.to.file(), mv.from.rank()),
        );
    }
    push(true, mv.promotion.unwrap_or(moving), us, mv.to);
    count
}

/// Le produit scalaire d'une moitié activée par SCReLU — l'entrée bornée à
/// `[0, QA]` puis élevée au carré — et de ses poids de sortie.
///
/// `c² · w` s'écrit `(c · w) · c`, et ce n'est pas une coquetterie : `c · w`
/// tient sur seize bits — `c ≤ QA`, `|w| ≤ MAX_OUTPUT_WEIGHT`, vérifié au
/// chargement —, et cette forme laisse le compilateur employer la
/// multiplication seize bits puis la multiplication-addition par paires
/// (`vpmullw`, `vpmaddwd` en AVX2) là où `c² · w` lui faisait faire deux
/// multiplications trente-deux bits par terme. Même valeur au bit près — des
/// entiers, sans arrondi —, donc même arbre (n° 16, chemin A).
///
/// La somme se fait en `i32` par tranches de [`DOT_CHUNK`] termes, puis en
/// `i64` : à 128 unités, une seule tranche par camp, les mêmes entiers.
///
/// Sur un processeur AVX2, le calcul passe par [`avx2`] : le compilateur ne
/// sort de cette forme que des instructions de 128 bits (lu au code machine
/// le 20 oct. 2026), quand AVX2 en traite 256. Les mêmes entiers, sommés dans
/// un autre ordre — exact, sans débordement possible (voir [`DOT_CHUNK`]).
fn dot(values: &[i16], weights: &[i16]) -> i64 {
    #[cfg(target_arch = "x86_64")]
    if let Some(sum) = avx2::dot(values, weights) {
        return sum;
    }
    dot_scalar(values, weights)
}

/// [`dot`] sur la somme de l'accumulateur des pièces et de celui des menaces,
/// [`Accumulator::with_threats`] : en AVX2, les deux se somment registre par
/// registre dans le produit même. Une passe à part, écrite puis relue, coûtait
/// 2 à 3 % du temps d'un nœud à 256 unités.
fn dot_with_threats(pieces: &Accumulator, threats: &Accumulator, weights: &[i16]) -> i64 {
    #[cfg(target_arch = "x86_64")]
    if let Some(sum) = avx2::dot_with_threats(&pieces.0, &threats.0, weights) {
        return sum;
    }
    dot_scalar(&pieces.with_threats(threats).0, weights)
}

/// Le produit scalaire de [`dot`] en Rust ordinaire : la définition, que le
/// chemin AVX2 doit rendre au bit près, et le calcul de tout processeur qui
/// n'a pas AVX2.
fn dot_scalar(values: &[i16], weights: &[i16]) -> i64 {
    values
        .chunks(DOT_CHUNK)
        .zip(weights.chunks(DOT_CHUNK))
        .map(|(values, weights)| {
            let chunk: i32 = values
                .iter()
                .zip(weights)
                .map(|(&value, &weight)| {
                    let clipped = value.clamp(0, QA_I16);
                    i32::from(clipped.wrapping_mul(weight)) * i32::from(clipped)
                })
                .sum();
            i64::from(chunk)
        })
        .sum()
}

/// Le produit scalaire en instructions AVX2 écrites à la main — avec le
/// préchargement de `TranspositionTable::prefetch` (ADR-0050) et les grandes
/// pages de `memory` (ADR-0052), le seul `unsafe` du dépôt. Théo, 20 oct. 2026 : « *Si annuler cette décision
/// augmente l'elo long terme, je le fais. Le but absolu est la perf* ». Les
/// conditions écrites le même jour (`AGENTS.md`, Style) : confiné à ce
/// module, derrière la détection du jeu d'instructions, confronté en test au
/// calcul scalaire, entré seulement s'il rend du temps à arbre identique.
///
/// Par 16 termes : l'entrée bornée à `[0, QA]` (`vpmaxsw`, `vpminsw`), son
/// produit seize bits par le poids (`vpmullw`) — exact, `|c · w| ≤ 32 640` —,
/// puis la multiplication-addition par paires avec l'entrée (`vpmaddwd`), qui
/// rend huit sommes `i32` de deux termes `c² · w`.
///
/// Le produit creux de la première couche dense (`avx2::sparse_product`, et
/// [`sparse_product_scalar`] la définition), aux mêmes conditions :
/// par colonne de `W` poids, `W / 8` registres de huit sommes `i32`.
#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod avx2 {
    use std::arch::x86_64::{
        __m128i, __m256, __m256i, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32, _mm_loadu_si128,
        _mm_movehdup_ps, _mm_movehl_ps, _mm256_add_epi16, _mm256_add_epi32, _mm256_add_epi64,
        _mm256_add_ps, _mm256_adds_epi16, _mm256_castps256_ps128, _mm256_castsi256_ps,
        _mm256_castsi256_si128, _mm256_cmpeq_epi32, _mm256_cvtepi16_epi32, _mm256_cvtepi32_epi64,
        _mm256_cvtepi32_ps, _mm256_extractf128_ps, _mm256_extracti128_si256, _mm256_load_si256,
        _mm256_loadu_ps, _mm256_loadu_si256, _mm256_madd_epi16, _mm256_maddubs_epi16,
        _mm256_max_epi16, _mm256_max_ps, _mm256_min_epi16, _mm256_min_ps, _mm256_movemask_ps,
        _mm256_mul_ps, _mm256_mulhrs_epi16, _mm256_mullo_epi16, _mm256_mullo_epi32,
        _mm256_packus_epi16, _mm256_permute4x64_epi64, _mm256_set1_epi8, _mm256_set1_epi16,
        _mm256_set1_epi32, _mm256_set1_ps, _mm256_setzero_ps, _mm256_setzero_si256,
        _mm256_slli_epi16, _mm256_store_si256, _mm256_storeu_ps, _mm256_storeu_si256,
        _mm256_sub_epi16, _mm256_unpackhi_epi8, _mm256_unpacklo_epi8,
    };

    use super::{
        BYTE_OUTPUTS, ByteActivations, ByteTail, DOT_CHUNK, GROUP, GROUPS, GroupWeights, HIDDEN,
        L1_CHUNK, MAX_L1, NOTHING, QA_I16, Sides, THREAT_BLOCK, ThreatRow,
    };

    /// Les termes d'un registre AVX2 : seize `i16`.
    const LANES: usize = 16;

    // Les produits scalaires passés par AVX2, et les termes laissés au
    // reste scalaire, comptés par fil pour les tests : un chemin AVX2 jamais
    // pris, ou qui laisse au reste un registre qu'il pouvait traiter, rend
    // le même résultat que le scalaire, et seuls ces comptes le distinguent.
    #[cfg(test)]
    thread_local! {
        pub(super) static DOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static TAIL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static SPARSE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static THREATS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static TAILS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// Le produit scalaire de [`super::dot_scalar`] en AVX2, ou `None` si le
    /// processeur ne l'a pas. Compilé pour AVX2 (`x86-64-v3`), la détection
    /// est une constante ; sinon une lecture mise en cache par la
    /// bibliothèque standard.
    pub(super) fn dot(values: &[i16], weights: &[i16]) -> Option<i64> {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return None;
        }
        #[cfg(test)]
        DOTS.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        Some(unsafe { dot_avx2(values, weights) })
    }

    /// # Safety
    /// Le processeur doit porter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn dot_avx2(values: &[i16], weights: &[i16]) -> i64 {
        let len = values.len().min(weights.len());
        let zero = _mm256_setzero_si256();
        let qa = _mm256_set1_epi16(QA_I16);
        let mut total = 0_i64;
        let mut start = 0;
        while start < len {
            let end = (start + DOT_CHUNK).min(len);
            let mut lanes = zero;
            let mut index = start;
            while index + LANES <= end {
                // SAFETY : `index + LANES ≤ end ≤ len`, la longueur de la
                // plus courte des deux tranches ; les lectures non alignées
                // n'exigent rien de plus.
                let (value, weight) = unsafe {
                    (
                        _mm256_loadu_si256(values.as_ptr().add(index).cast::<__m256i>()),
                        _mm256_loadu_si256(weights.as_ptr().add(index).cast::<__m256i>()),
                    )
                };
                let clipped = _mm256_min_epi16(_mm256_max_epi16(value, zero), qa);
                let products = _mm256_mullo_epi16(clipped, weight);
                lanes = _mm256_add_epi32(lanes, _mm256_madd_epi16(products, clipped));
                index += LANES;
            }
            let mut sums = [0_i32; 8];
            // SAFETY : `sums` tient exactement un registre de 256 bits.
            unsafe { _mm256_storeu_si256(sums.as_mut_ptr().cast::<__m256i>(), lanes) };
            let mut chunk: i32 = sums.iter().sum();
            for (&value, &weight) in values[index..end].iter().zip(&weights[index..end]) {
                let clipped = value.clamp(0, QA_I16);
                chunk += i32::from(clipped.wrapping_mul(weight)) * i32::from(clipped);
                #[cfg(test)]
                TAIL.with(|count| count.set(count.get() + 1));
            }
            total += i64::from(chunk);
            start = end;
        }
        total
    }

    /// [`dot`] sur la somme saturée de deux accumulateurs, ou `None` si le
    /// processeur n'a pas AVX2.
    pub(super) fn dot_with_threats(
        pieces: &[i16; HIDDEN],
        threats: &[i16; HIDDEN],
        weights: &[i16],
    ) -> Option<i64> {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return None;
        }
        #[cfg(test)]
        DOTS.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        Some(unsafe { dot_with_threats_avx2(pieces, threats, weights) })
    }

    /// Le produit de [`dot_avx2`], sur des registres pleins : la largeur est un
    /// multiple de 128.
    ///
    /// # Safety
    /// Le processeur doit porter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn dot_with_threats_avx2(
        pieces: &[i16; HIDDEN],
        threats: &[i16; HIDDEN],
        weights: &[i16],
    ) -> i64 {
        let zero = _mm256_setzero_si256();
        let qa = _mm256_set1_epi16(QA_I16);
        let chunks = pieces
            .chunks(DOT_CHUNK)
            .zip(threats.chunks(DOT_CHUNK))
            .zip(weights.chunks(DOT_CHUNK));
        let mut total = 0_i64;
        for ((pieces, threats), weights) in chunks {
            let mut lanes = zero;
            let registers = pieces
                .as_chunks::<LANES>()
                .0
                .iter()
                .zip(threats.as_chunks::<LANES>().0)
                .zip(weights.as_chunks::<LANES>().0);
            for ((pieces, threats), weights) in registers {
                // SAFETY : chacun tient exactement un registre de 256 bits.
                let (pieces, threats, weights) = unsafe {
                    (
                        _mm256_loadu_si256(pieces.as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(threats.as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(weights.as_ptr().cast::<__m256i>()),
                    )
                };
                let value = _mm256_adds_epi16(pieces, threats);
                let clipped = _mm256_min_epi16(_mm256_max_epi16(value, zero), qa);
                let products = _mm256_mullo_epi16(clipped, weights);
                lanes = _mm256_add_epi32(lanes, _mm256_madd_epi16(products, clipped));
            }
            let mut sums = [0_i32; 8];
            // SAFETY : `sums` tient exactement un registre de 256 bits.
            unsafe { _mm256_storeu_si256(sums.as_mut_ptr().cast::<__m256i>(), lanes) };
            total += i64::from(sums.iter().sum::<i32>());
        }
        total
    }

    /// Les registres d'une tuile de [`apply_threats_avx2`] : la moitié des
    /// seize du jeu d'instructions, le reste aux lignes et à leurs sommes.
    const TILE: usize = 8;

    /// Les unités d'une tuile.
    const TILE_UNITS: usize = TILE * LANES;

    /// [`super::apply_threats_scalar`] en AVX2, ou `false`, rien d'écrit, si
    /// le processeur ne l'a pas.
    pub(super) fn apply_threats(
        source: &[i16; HIDDEN],
        target: &mut [i16; HIDDEN],
        removed: &[&ThreatRow],
        added: &[&ThreatRow],
    ) -> bool {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return false;
        }
        #[cfg(test)]
        THREATS.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        unsafe { apply_threats_avx2(source, target, removed, added) };
        true
    }

    /// Par tuiles de [`TILE`] registres : chacune lit la source une fois,
    /// passe toutes les lignes, et s'écrit une fois. Deux lignes d'octets
    /// s'entrelacent et se somment par paires (`vpunpck`, `vpmaddubsw`) : la
    /// moitié des extensions de signe, et l'ordre rendu est celui dans lequel
    /// [`ThreatRow`] range ses octets.
    ///
    /// # Safety
    /// Le processeur doit porter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn apply_threats_avx2(
        source: &[i16; HIDDEN],
        target: &mut [i16; HIDDEN],
        removed: &[&ThreatRow],
        added: &[&ThreatRow],
    ) {
        let ones = _mm256_set1_epi8(1);
        let sources = source.as_chunks::<TILE_UNITS>().0;
        let targets = target.as_chunks_mut::<TILE_UNITS>().0;
        for (index, (source, target)) in sources.iter().zip(targets).enumerate() {
            let mut tile = [_mm256_setzero_si256(); TILE];
            for (lanes, units) in tile.iter_mut().zip(source.as_chunks::<LANES>().0) {
                // SAFETY : `units` tient exactement un registre de 256 bits.
                *lanes = unsafe { _mm256_loadu_si256(units.as_ptr().cast::<__m256i>()) };
            }
            for (rows, minus) in [(removed, true), (added, false)] {
                for pair in rows.chunks(2) {
                    let two = pair.get(1).copied().unwrap_or(&NOTHING);
                    let one = &pair[0].0.as_chunks::<TILE_UNITS>().0[index];
                    let two = &two.0.as_chunks::<TILE_UNITS>().0[index];
                    for ((lanes, one), two) in tile
                        .as_chunks_mut::<2>()
                        .0
                        .iter_mut()
                        .zip(one.as_chunks::<THREAT_BLOCK>().0)
                        .zip(two.as_chunks::<THREAT_BLOCK>().0)
                    {
                        // SAFETY : chaque bloc tient exactement un registre de
                        // 256 bits ; ces lectures n'exigent pas d'alignement.
                        let (one, two) = unsafe {
                            (
                                _mm256_loadu_si256(one.as_ptr().cast::<__m256i>()),
                                _mm256_loadu_si256(two.as_ptr().cast::<__m256i>()),
                            )
                        };
                        let low = _mm256_maddubs_epi16(ones, _mm256_unpacklo_epi8(one, two));
                        let high = _mm256_maddubs_epi16(ones, _mm256_unpackhi_epi8(one, two));
                        if minus {
                            lanes[0] = _mm256_sub_epi16(lanes[0], low);
                            lanes[1] = _mm256_sub_epi16(lanes[1], high);
                        } else {
                            lanes[0] = _mm256_add_epi16(lanes[0], low);
                            lanes[1] = _mm256_add_epi16(lanes[1], high);
                        }
                    }
                }
            }
            for (lanes, units) in tile.iter().zip(target.as_chunks_mut::<LANES>().0) {
                // SAFETY : `units` tient exactement un registre de 256 bits.
                unsafe { _mm256_storeu_si256(units.as_mut_ptr().cast::<__m256i>(), *lanes) };
            }
        }
    }

    /// Les sommes de [`super::byte_sums_scalar`] en AVX2, ou `None` si le
    /// processeur ne l'a pas.
    pub(super) fn byte_sums(
        pieces: Sides,
        threats: Option<Sides>,
        groups: &[GroupWeights],
    ) -> Option<[i32; BYTE_OUTPUTS]> {
        let groups: &[GroupWeights; GROUPS] = groups.try_into().ok()?;
        if !std::arch::is_x86_feature_detected!("avx2") {
            return None;
        }
        #[cfg(test)]
        BYTES.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        Some(unsafe {
            match threats {
                None => byte_sums_avx2::<false>(pieces, pieces, groups),
                Some(threats) => byte_sums_avx2::<true>(pieces, threats, groups),
            }
        })
    }

    /// Les unités qu'un masque de 64 groupes couvre : huit registres d'octets.
    const PART: usize = 64 * GROUP;

    /// Les activations d'abord, 32 par registre : les deux moitiés, sommées à
    /// celles des menaces si `THREATS` ; bornées, leur produit arrondi et
    /// décalé de huit bits (`vpmulhrsw`, l'une d'elles décalée de sept vers le
    /// haut), puis la mise en octets, qui ramène à zéro le produit d'une moitié
    /// négative (`vpackuswb`). Ensuite, pour chaque groupe non nul,
    /// `vpbroadcastd`, puis `vpmaddubsw`, `vpmaddwd` et `vpaddd` sur les deux
    /// registres de ses sorties.
    ///
    /// # Safety
    /// Le processeur doit porter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn byte_sums_avx2<const THREATS: bool>(
        pieces: Sides,
        threats: Sides,
        groups: &[GroupWeights; GROUPS],
    ) -> [i32; BYTE_OUTPUTS] {
        const HALF: usize = HIDDEN / 2;
        let zero = _mm256_setzero_si256();
        let ones = _mm256_set1_epi16(1);
        let qa = _mm256_set1_epi16(QA_I16);
        let mut bytes = ByteActivations([0; HIDDEN]);
        let mut sums = [zero; 2];
        for (side, (pieces, threats)) in pieces.into_iter().zip(threats).enumerate() {
            let value = |at: usize| {
                let (pieces, threats) = (&pieces.0[at..at + LANES], &threats.0[at..at + LANES]);
                // SAFETY : chaque tranche tient exactement un registre ; une
                // lecture non alignée n'exige rien de plus.
                unsafe {
                    let lanes = _mm256_loadu_si256(pieces.as_ptr().cast::<__m256i>());
                    if THREATS {
                        let threats = _mm256_loadu_si256(threats.as_ptr().cast::<__m256i>());
                        _mm256_adds_epi16(lanes, threats)
                    } else {
                        lanes
                    }
                }
            };
            let products = |at: usize| {
                let low = _mm256_min_epi16(_mm256_max_epi16(value(at), zero), qa);
                let high = _mm256_min_epi16(value(HALF + at), qa);
                _mm256_mulhrs_epi16(_mm256_slli_epi16::<7>(low), high)
            };
            let units = &mut bytes.0[side * HALF..][..HALF];
            let weights = &groups[side * GROUPS / 2..][..GROUPS / 2];
            let parts = units.chunks_mut(PART).zip(weights.chunks(PART / GROUP));
            for (part, (units, weights)) in parts.enumerate() {
                let mut live = 0_u64;
                let blocks = units.as_chunks_mut::<{ 2 * LANES }>().0;
                for (block, units) in blocks.iter_mut().enumerate() {
                    let at = part * PART + block * 2 * LANES;
                    let packed = _mm256_packus_epi16(products(at), products(at + LANES));
                    // `vpackuswb` entrelace ses deux moitiés de registre.
                    let packed = _mm256_permute4x64_epi64::<0b11_01_10_00>(packed);
                    // SAFETY : `units` tient un registre, aligné comme le tableau.
                    unsafe { _mm256_store_si256(units.as_mut_ptr().cast::<__m256i>(), packed) };
                    let dead = _mm256_castsi256_ps(_mm256_cmpeq_epi32(packed, zero));
                    live |= u64::from(!_mm256_movemask_ps(dead) as u8) << (8 * block);
                }
                let units = units.as_chunks::<GROUP>().0;
                while live != 0 {
                    let group = live.trailing_zeros() as usize;
                    live &= live - 1;
                    let units = _mm256_set1_epi32(i32::from_le_bytes(units[group]));
                    let weights = weights[group].0.as_ptr().cast::<__m256i>();
                    for (half, sum) in sums.iter_mut().enumerate() {
                        // SAFETY : les 64 octets d'un groupe, alignés sur 64.
                        let weights = unsafe { _mm256_load_si256(weights.add(half)) };
                        let pairs = _mm256_maddubs_epi16(units, weights);
                        *sum = _mm256_add_epi32(*sum, _mm256_madd_epi16(pairs, ones));
                    }
                }
            }
        }
        let mut out = [0; BYTE_OUTPUTS];
        for (out, sum) in out.as_chunks_mut::<8>().0.iter_mut().zip(sums) {
            // SAFETY : `out` tient exactement un registre de 256 bits.
            unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast::<__m256i>(), sum) };
        }
        out
    }

    /// La fin du passage avant, [`super::Dense::byte_tail_scalar`] en AVX2, ou
    /// `None` si le processeur ne l'a pas.
    ///
    /// `INPUTS` : les entrées de la deuxième couche, [`BYTE_OUTPUTS`] ou, avec
    /// leurs carrés, le double.
    pub(super) fn byte_tail<const INPUTS: usize>(
        sums: &[i32; BYTE_OUTPUTS],
        tail: &ByteTail<INPUTS>,
    ) -> Option<f32> {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return None;
        }
        #[cfg(test)]
        TAILS.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        Some(unsafe { byte_tail_avx2(sums, tail) })
    }

    /// `CReLU` sur huit voies.
    #[target_feature(enable = "avx2")]
    fn crelu(x: __m256) -> __m256 {
        _mm256_min_ps(_mm256_max_ps(x, _mm256_setzero_ps()), _mm256_set1_ps(1.0))
    }

    /// `SCReLU` sur huit voies.
    #[target_feature(enable = "avx2")]
    fn screlu(x: __m256) -> __m256 {
        let y = crelu(x);
        _mm256_mul_ps(y, y)
    }

    /// Les quatre groupes de la deuxième couche avancent ensemble, une entrée
    /// après l'autre : chaque sortie se somme dans l'ordre de la définition,
    /// et quatre chaînes indépendantes se recouvrent. La sortie se réduit dans
    /// l'ordre d'ADR-0049, sans multiplication-addition fusionnée.
    ///
    /// # Safety
    /// Le processeur doit porter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn byte_tail_avx2<const INPUTS: usize>(
        sums: &[i32; BYTE_OUTPUTS],
        tail: &ByteTail<INPUTS>,
    ) -> f32 {
        const { assert!(INPUTS == BYTE_OUTPUTS || INPUTS == 2 * BYTE_OUTPUTS) };
        // SAFETY : chaque lecture prend un tableau de huit `f32` ou `i32`.
        let load = |lanes: &[f32; 8]| unsafe { _mm256_loadu_ps(lanes.as_ptr()) };
        let dual = INPUTS > BYTE_OUTPUTS;
        let mut first = [0f32; INPUTS];
        let (values, squares) = first.split_at_mut(BYTE_OUTPUTS);
        for (half, out) in values.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let sums = &sums.as_chunks::<8>().0[half];
            // SAFETY : comme ci-dessus.
            let sums = unsafe { _mm256_loadu_si256(sums.as_ptr().cast::<__m256i>()) };
            let scaled = _mm256_mul_ps(
                _mm256_cvtepi32_ps(sums),
                load(&tail.scales.as_chunks::<8>().0[half]),
            );
            let value = _mm256_add_ps(scaled, load(&tail.l1_bias.as_chunks::<8>().0[half]));
            let activated = if dual { crelu(value) } else { screlu(value) };
            // SAFETY : `out` tient un registre.
            unsafe { _mm256_storeu_ps(out.as_mut_ptr(), activated) };
            if let Some(out) = squares.as_chunks_mut::<8>().0.get_mut(half) {
                // SAFETY : de même.
                unsafe { _mm256_storeu_ps(out.as_mut_ptr(), crelu(_mm256_mul_ps(value, value))) };
            }
        }
        let [g0, g1, g2, g3] = tail.l2_groups;
        let mut a = load(&tail.l2_bias[0]);
        let mut b = load(&tail.l2_bias[1]);
        let mut c = load(&tail.l2_bias[2]);
        let mut d = load(&tail.l2_bias[3]);
        for input in 0..INPUTS {
            let x = _mm256_set1_ps(first[input]);
            a = _mm256_add_ps(a, _mm256_mul_ps(x, load(&g0[input])));
            b = _mm256_add_ps(b, _mm256_mul_ps(x, load(&g1[input])));
            c = _mm256_add_ps(c, _mm256_mul_ps(x, load(&g2[input])));
            d = _mm256_add_ps(d, _mm256_mul_ps(x, load(&g3[input])));
        }
        let mut lanes = _mm256_setzero_ps();
        for (second, weights) in [a, b, c, d].into_iter().zip(tail.l3_weights) {
            lanes = _mm256_add_ps(lanes, _mm256_mul_ps(screlu(second), load(weights)));
        }
        let four = _mm_add_ps(
            _mm256_castps256_ps128(lanes),
            _mm256_extractf128_ps::<1>(lanes),
        );
        let two = _mm_add_ps(four, _mm_movehl_ps(four, four));
        _mm_cvtss_f32(_mm_add_ss(two, _mm_movehdup_ps(two))) + tail.l3_bias
    }

    /// Les registres de sommes d'une colonne, au plus : `W` = 32.
    const MAX_REGISTERS: usize = 4;

    /// Le produit creux de [`super::sparse_product_scalar`] en AVX2, ou
    /// `false`, sans toucher à `sums`, si le processeur ne l'a pas ou si la
    /// colonne n'est pas de 8, 16 ou 32 poids. Le compilateur multipliait une
    /// colonne de seize poids en quatre `vpmulld` sur 128 bits ; ici, deux sur
    /// 256 : −5,3 % du temps d'un nœud de n10r16h512l au rejeu, au même
    /// arbre (T-0086).
    pub(super) fn sparse_product<const W: usize>(
        columns: &[i16],
        activations: &[i32; HIDDEN],
        nonzero: &[u16],
        sums: &mut [i64; MAX_L1],
    ) -> bool {
        if !matches!(W, 8 | 16 | 32) || !std::arch::is_x86_feature_detected!("avx2") {
            return false;
        }
        #[cfg(test)]
        SPARSE.with(|count| count.set(count.get() + 1));
        // SAFETY : AVX2 vient d'être détecté sur le processeur qui exécute.
        unsafe { sparse_product_avx2::<W>(columns, activations, nonzero, sums) };
        true
    }

    /// Pour chaque activation non nulle, son produit par les `W` poids de sa
    /// colonne, huit sommes `i32` par registre : `vpbroadcastd`, puis, huit
    /// poids à la fois, `vpmovsxwd`, `vpmulld`, `vpaddd`. Chaque tranche de
    /// [`L1_CHUNK`] activations passe en `i64` (`vpmovsxdq`), comme le
    /// scalaire : la même somme entière, donc le même arbre.
    ///
    /// # Safety
    /// Le processeur doit porter AVX2, et `W` valoir 8, 16 ou 32.
    #[target_feature(enable = "avx2")]
    unsafe fn sparse_product_avx2<const W: usize>(
        columns: &[i16],
        activations: &[i32; HIDDEN],
        nonzero: &[u16],
        sums: &mut [i64; MAX_L1],
    ) {
        let registers = W / 8;
        let columns = columns.as_chunks::<W>().0;
        let zero = _mm256_setzero_si256();
        // Quatre sommes `i64` par registre : deux registres par registre de
        // sommes `i32`, sa moitié basse puis sa moitié haute.
        let mut wide = [zero; 2 * MAX_REGISTERS];
        for part in nonzero.chunks(L1_CHUNK) {
            let mut partial = [zero; MAX_REGISTERS];
            for &index in part {
                let index = usize::from(index);
                let activation = _mm256_set1_epi32(activations[index]);
                let column = &columns[index];
                for (register, lanes) in partial[..registers].iter_mut().enumerate() {
                    // SAFETY : `8 × register + 8 ≤ W`, la longueur de la
                    // colonne ; une lecture non alignée n'exige rien de plus.
                    let weights = unsafe {
                        _mm_loadu_si128(column.as_ptr().add(8 * register).cast::<__m128i>())
                    };
                    let products = _mm256_mullo_epi32(activation, _mm256_cvtepi16_epi32(weights));
                    *lanes = _mm256_add_epi32(*lanes, products);
                }
            }
            for (pair, lanes) in wide
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(&partial[..registers])
            {
                let low = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(*lanes));
                let high = _mm256_cvtepi32_epi64(_mm256_extracti128_si256::<1>(*lanes));
                pair[0] = _mm256_add_epi64(pair[0], low);
                pair[1] = _mm256_add_epi64(pair[1], high);
            }
        }
        let mut totals = [0_i64; 8 * MAX_REGISTERS];
        for (out, lanes) in totals.as_chunks_mut::<4>().0.iter_mut().zip(&wide) {
            // SAFETY : `out` tient exactement un registre de 256 bits.
            unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast::<__m256i>(), *lanes) };
        }
        for (sum, &total) in sums.iter_mut().zip(&totals[..W]) {
            *sum += total;
        }
    }
}

/// Un réseau quantifié, tel que bullet l'écrit.
pub struct Network {
    /// Son architecture.
    arch: Arch,
    /// Pour chaque camp et chaque case de son roi, le bloc et le
    /// retournement de [`Arch::king_key`], calculés une fois au chargement.
    king_keys: [[(usize, usize); 64]; 2],
    /// Le seau de sortie de chaque nombre de pièces, de 0 à 32 — calculé une
    /// fois, pour qu'une évaluation ne paie pas une division.
    output_buckets: [usize; MAX_PIECES + 1],
    /// Une ligne de `HIDDEN` poids par entrée, bloc de roi par bloc de roi,
    /// quantifiés par `QA`.
    feature_weights: Box<[Row<HIDDEN>]>,
    /// Les biais de la couche cachée, quantifiés par `QA`.
    feature_bias: [i16; HIDDEN],
    /// Pour chaque seau de sortie, les poids du camp au trait puis ceux de
    /// l'autre, quantifiés par `QB`.
    output_weights: Box<[Row<{ 2 * HIDDEN }>]>,
    /// Un biais de sortie par seau, quantifié par `QA × QB`.
    output_bias: Box<[i16]>,
    /// Les couches denses d'un réseau multicouche ; `None`, la sortie lit
    /// les accumulateurs.
    dense: Option<Dense>,
    /// Une ligne de `HIDDEN` poids `i8` par menace, quantifiés par `QA` ;
    /// `None` si l'architecture n'en a pas.
    threat_weights: Option<Box<[ThreatRow]>>,
}

/// Les poids des couches denses, seau par seau, chaque matrice rangée pour
/// la somme qui joue : la première en colonnes pour le produit creux, la
/// deuxième par groupes de sorties, la troisième complétée de zéros. Le
/// format de bullet, en lignes de sortie, ne reste que pour les tests, là
/// où il sert de référence.
struct Dense {
    layers: Layers,
    /// `[seau][l1][HIDDEN]`, quantifiés par [`QL1`] : le format de bullet,
    /// que lit le produit dense, la référence des tests.
    #[cfg(test)]
    l1_weights: Box<[i16]>,
    /// La même matrice en colonnes, `[seau][HIDDEN][width]` : pour chaque
    /// activation, les poids de ses `l1` sorties côte à côte, complétés de
    /// zéros jusqu'à `width` ([`column_width`]). Le produit creux, celui qui
    /// joue, ne lit que les colonnes des activations non nulles : −18,2 %
    /// de temps contre le dense, au rejeu sur n10r16h512l (T-0071).
    l1_columns: Box<[i16]>,
    /// La largeur d'une colonne de `l1_columns`.
    width: usize,
    /// `[seau][l1]`.
    l1_bias: Box<[f32]>,
    /// `[seau][l2][entrée]`, le format de bullet : la somme séquentielle de
    /// [`Dense::second_layer_sequential`], la référence des tests.
    #[cfg(test)]
    l2_weights: Box<[f32]>,
    /// La même matrice par groupes de [`LANES`] sorties,
    /// `[seau][groupe][entrée][LANES]` : pour chaque groupe et chaque entrée, les
    /// poids de ses sorties côte à côte, le dernier groupe complété de
    /// zéros. La deuxième couche se somme ainsi un groupe à la fois, chaque
    /// sortie dans l'ordre de la somme séquentielle ([`Dense::second_layer`]).
    l2_groups: Box<[f32]>,
    /// `[seau][l2]`.
    l2_bias: Box<[f32]>,
    /// `[seau][l2]`, chaque seau complété de zéros jusqu'au multiple de
    /// [`LANES`] : la troisième couche se somme par groupes pleins
    /// ([`Dense::output`]).
    l3_weights: Box<[f32]>,
    /// `[seau]`.
    l3_bias: Box<[f32]>,
    /// La première couche à huit bits, quand [`Network::in_bytes`] l'a
    /// préparée : c'est elle qui joue. Sans elle, le produit en `i16`.
    bytes: Option<ByteLayer>,
}

/// Les sorties d'une première couche dense que [`ByteLayer`] sait calculer :
/// deux registres AVX2 de huit sommes `i32`.
const BYTE_OUTPUTS: usize = 16;

/// Les sorties de la deuxième couche que [`avx2::byte_tail`] sait calculer :
/// quatre registres de huit flottants.
#[cfg(target_arch = "x86_64")]
const BYTE_SECOND: usize = 32;

/// Les poids d'un seau après la première couche à huit bits, à leurs tailles
/// exactes : [`avx2::byte_tail`] les lit sans autre vérification.
#[cfg(target_arch = "x86_64")]
struct ByteTail<'a, const INPUTS: usize> {
    scales: &'a [f32; BYTE_OUTPUTS],
    l1_bias: &'a [f32; BYTE_OUTPUTS],
    l2_groups: &'a [[[f32; LANES]; INPUTS]; BYTE_SECOND / LANES],
    l2_bias: &'a [[f32; LANES]; BYTE_SECOND / LANES],
    l3_weights: &'a [[f32; LANES]; BYTE_SECOND / LANES],
    l3_bias: f32,
}

/// Les activations voisines que `vpmaddubsw` puis `vpmaddwd` multiplient et
/// somment ensemble.
const GROUP: usize = 4;

/// Les groupes d'activations d'une évaluation, les deux camps ensemble.
const GROUPS: usize = HIDDEN / GROUP;

/// Les poids d'un groupe d'activations, `[sortie][activation du groupe]`, au
/// début d'une ligne de cache.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct GroupWeights([i8; GROUP * BYTE_OUTPUTS]);

/// Les activations sur un octet, alignées pour s'écrire par registre.
#[repr(align(64))]
struct ByteActivations([u8; HIDDEN]);

/// La première couche dense à huit bits (ADR-0058) : des activations `u8`, des
/// poids `i8`, quatre produits à la fois.
///
/// Le fichier garde ses poids en `i16` à [`QL1`] ; ils se réduisent ici, une
/// échelle par sortie, prise pour que son plus grand poids vaille 127. Elle ne
/// coûte rien : la somme se multiplie de toute façon par une échelle en
/// devenant un flottant. Plus ce plus grand poids est petit, plus le pas est
/// fin : c'est pourquoi l'entraîneur borne ces poids à [`BYTE_RANGE`].
struct ByteLayer {
    /// `[seau][groupe]`.
    groups: Box<[GroupWeights]>,
    /// `[seau]` : ce qui ramène la somme de chaque sortie à l'échelle de bullet.
    scales: Box<[[f32; BYTE_OUTPUTS]]>,
}

impl ByteLayer {
    /// Réduit à huit bits `columns`, `[seau][HIDDEN][sortie]` à [`QL1`] : le
    /// rangement de [`Dense::l1_columns`].
    fn new(columns: &[i16]) -> Self {
        let buckets = columns.len() / (BYTE_OUTPUTS * HIDDEN);
        let empty = GroupWeights([0; GROUP * BYTE_OUTPUTS]);
        let mut groups = vec![empty; buckets * GROUPS].into_boxed_slice();
        let mut scales = vec![[0.0; BYTE_OUTPUTS]; buckets].into_boxed_slice();
        for index in 0..buckets * BYTE_OUTPUTS {
            let (bucket, out) = (index / BYTE_OUTPUTS, index % BYTE_OUTPUTS);
            let column = &columns[bucket * BYTE_OUTPUTS * HIDDEN + out..];
            let row = column.iter().step_by(BYTE_OUTPUTS).take(HIDDEN);
            let largest = row.clone().map(|w| i32::from(*w).abs()).max();
            // Une ligne nulle garde une échelle finie.
            let largest = largest.unwrap_or(0).max(1) as f32;
            for (unit, &weight) in row.enumerate() {
                let reduced = (f32::from(weight) * 127.0 / largest).round() as i8;
                groups[bucket * GROUPS + unit / GROUP].0[out * GROUP + unit % GROUP] = reduced;
            }
            scales[bucket][out] = BYTE_UNIT * largest / (L1_SCALE * 127.0);
        }
        Self { groups, scales }
    }

    /// Les sommes entières de chaque sortie pour le seau `bucket`, en AVX2
    /// quand le processeur l'a, sinon par [`byte_sums_scalar`] : les mêmes.
    /// Les menaces s'ajoutent registre par registre, comme dans
    /// [`dot_with_threats`].
    fn sums(&self, pieces: Sides, threats: Option<Sides>, bucket: usize) -> [i32; BYTE_OUTPUTS] {
        let groups = &self.groups[bucket * GROUPS..(bucket + 1) * GROUPS];
        #[cfg(target_arch = "x86_64")]
        if let Some(sums) = avx2::byte_sums(pieces, threats, groups) {
            return sums;
        }
        byte_sums_scalar(&byte_activations(pieces, threats), groups)
    }
}

/// Ce que vaut une unité d'activation `u8`, en produit de deux `CReLU` à
/// [`QA`] : `QA²` = 65 025 devient 254, et tient dans un octet.
const BYTE_UNIT: f32 = 256.0;

/// Le plus grand poids que l'entraîneur donne à la première couche dense, en
/// flottant : deux fois moins que ce que le chargeur admet, donc un pas deux
/// fois plus fin au plus grossier. La borne de `examples/advanced` de bullet,
/// à l'arrondi près ; celle de n10r16h512l était ±1,98 (ADR-0058).
pub const BYTE_RANGE: f32 = 0.99;

/// Les activations de [`activations`] sur un octet, arrondies au plus proche,
/// les menaces ajoutées aux pièces ([`Accumulator::with_threats`]).
fn byte_activations(pieces: Sides, threats: Option<Sides>) -> ByteActivations {
    let wide = match threats {
        None => activations(pieces[0], pieces[1]),
        Some(threats) => activations(
            &pieces[0].with_threats(threats[0]),
            &pieces[1].with_threats(threats[1]),
        ),
    };
    ByteActivations(std::array::from_fn(|unit| ((wide[unit] + 128) >> 8) as u8))
}

/// Les sommes de [`ByteLayer`] en Rust ordinaire : la définition, que
/// l'AVX2 doit rendre à l'unité.
///
/// Chaque paire de produits se borne à seize bits avant de se sommer, comme
/// le fait `vpmaddubsw` : deux fois 254 × 127 n'y tient pas. Borner ici aussi
/// garde le même arbre sur tous les systèmes, et n'arrive que si deux
/// activations voisines et leurs deux poids sont grands à la fois.
fn byte_sums_scalar(activations: &ByteActivations, groups: &[GroupWeights]) -> [i32; BYTE_OUTPUTS] {
    let mut sums = [0; BYTE_OUTPUTS];
    for (units, weights) in activations.0.as_chunks::<GROUP>().0.iter().zip(groups) {
        for (sum, weights) in sums.iter_mut().zip(weights.0.as_chunks::<GROUP>().0) {
            let product = |i: usize| i32::from(units[i]) * i32::from(weights[i]);
            let pair = |i: usize| (product(i) + product(i + 1)).clamp(-32_768, 32_767);
            *sum += pair(0) + pair(2);
        }
    }
    sums
}

/// `SCReLU` : `clamp(x, 0, 1)²`.
fn screlu(x: f32) -> f32 {
    let y = x.clamp(0.0, 1.0);
    y * y
}

impl Dense {
    /// Lit les couches denses à la suite de l'accumulateur, et refuse un
    /// flottant qui n'est pas fini — un NaN ne fait rien planter, il rend
    /// des évaluations qui ne veulent rien dire —, comme un poids de la
    /// première couche au-delà de [`MAX_L1_WEIGHT`], dont le produit
    /// pourrait déborder une tranche de [`L1_CHUNK`].
    fn read(bytes: &[u8], layers: Layers, buckets: usize) -> Result<Self, String> {
        if layers.l1 == 0 || layers.l1 > MAX_L1 || layers.l2 == 0 || layers.l2 > MAX_L2 {
            return Err(format!(
                "couches denses {} et {} : de 1 à {MAX_L1} et de 1 à {MAX_L2} sorties",
                layers.l1, layers.l2
            ));
        }
        let l1_count = buckets * layers.l1 * HIDDEN;
        let (l1, rest) = bytes
            .split_at_checked(2 * l1_count)
            .ok_or("couches denses tronquées")?;
        let l1: Vec<i16> = l1
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| i16::from_le_bytes(pair))
            .collect();
        if let Some(&weight) = l1
            .iter()
            .find(|&&weight| i32::from(weight).abs() > MAX_L1_WEIGHT)
        {
            return Err(format!(
                "un poids de la première couche dense vaut {weight}, au-delà des \
                 ±{MAX_L1_WEIGHT} dont le produit par une tranche d'activations tient sur \
                 trente-deux bits"
            ));
        }
        let (floats, _) = rest.as_chunks::<4>();
        let mut floats = floats.iter().map(|&b| f32::from_le_bytes(b));
        let mut take = |n: usize| -> Result<Box<[f32]>, String> {
            let v: Vec<f32> = floats.by_ref().take(n).collect();
            if v.len() != n {
                return Err("couches denses tronquées".to_owned());
            }
            if let Some(x) = v.iter().find(|x| !x.is_finite()) {
                return Err(format!("un poids dense vaut {x}"));
            }
            Ok(v.into_boxed_slice())
        };
        let width = column_width(layers.l1);
        let l1_columns = {
            let mut columns = vec![0i16; buckets * HIDDEN * width].into_boxed_slice();
            for (index, &weight) in l1.iter().enumerate() {
                let (row, unit) = (index / HIDDEN, index % HIDDEN);
                let (bucket, out) = (row / layers.l1, row % layers.l1);
                columns[(bucket * HIDDEN + unit) * width + out] = weight;
            }
            columns
        };
        let l1_bias = take(buckets * layers.l1)?;
        let inputs = layers.second_inputs();
        let l2_weights = take(buckets * layers.l2 * inputs)?;
        let groups = layers.l2.div_ceil(LANES);
        let l2_groups = {
            let mut grouped = vec![0f32; buckets * groups * inputs * LANES].into_boxed_slice();
            for (index, &weight) in l2_weights.iter().enumerate() {
                let (row, input) = (index / inputs, index % inputs);
                let (bucket, out) = (row / layers.l2, row % layers.l2);
                let (group, lane) = (out / LANES, out % LANES);
                grouped[((bucket * groups + group) * inputs + input) * LANES + lane] = weight;
            }
            grouped
        };
        let l2_bias = take(buckets * layers.l2)?;
        let padded = layers.l2.next_multiple_of(LANES);
        let mut l3_weights = vec![0f32; buckets * padded].into_boxed_slice();
        for (lanes, weights) in l3_weights
            .chunks_exact_mut(padded)
            .zip(take(buckets * layers.l2)?.chunks_exact(layers.l2))
        {
            lanes[..layers.l2].copy_from_slice(weights);
        }
        let l3_bias = take(buckets)?;
        Ok(Self {
            layers,
            bytes: None,
            #[cfg(test)]
            l1_weights: l1.into_boxed_slice(),
            l1_columns,
            width,
            l1_bias,
            #[cfg(test)]
            l2_weights,
            l2_groups,
            l2_bias,
            l3_weights,
            l3_bias,
        })
    }

    /// Ce que [`avx2::byte_tail`] lit du seau `bucket`, si la deuxième couche
    /// a les [`BYTE_SECOND`] sorties qu'il sait calculer.
    #[cfg(target_arch = "x86_64")]
    fn byte_tail<'a, const INPUTS: usize>(
        &'a self,
        bytes: &'a ByteLayer,
        bucket: usize,
    ) -> Option<ByteTail<'a, INPUTS>> {
        if self.layers.l2 != BYTE_SECOND || self.layers.second_inputs() != INPUTS {
            return None;
        }
        let groups = BYTE_SECOND / LANES;
        let (l2_groups, _) = self.l2_groups.as_chunks::<LANES>();
        let (l2_groups, _) = l2_groups.as_chunks::<INPUTS>();
        let (l2_groups, _) = l2_groups.as_chunks::<{ BYTE_SECOND / LANES }>();
        let (l2_bias, _) = self.l2_bias.as_chunks::<LANES>();
        let (l3_weights, _) = self.l3_weights.as_chunks::<LANES>();
        Some(ByteTail {
            scales: &bytes.scales[bucket],
            l1_bias: self.l1_bias.as_chunks().0.get(bucket)?,
            l2_groups: l2_groups.get(bucket)?,
            l2_bias: l2_bias[bucket * groups..].first_chunk()?,
            l3_weights: l3_weights[bucket * groups..].first_chunk()?,
            l3_bias: self.l3_bias[bucket],
        })
    }

    /// La sortie du réseau pour le seau `bucket`, en unités de la sortie de
    /// bullet — avant `× SCALE`. La première couche se calcule en entiers
    /// exacts, par le produit creux ([`Dense::first_layer`]), que les tests
    /// confrontent au produit dense au bit près ; les couches suivantes,
    /// dix fois plus petites, en `f32`, dans un ordre fixe : le compilateur
    /// ne réordonne pas des additions flottantes, donc tous les binaires
    /// rendent la même évaluation. Il joue depuis son rejeu sur
    /// n10r16h512l, −18,2 % de temps au même arbre (T-0071).
    fn forward(&self, us: &Accumulator, them: &Accumulator, bucket: usize) -> f32 {
        match &self.bytes {
            Some(bytes) => self.forward_bytes(bytes, [us, them], None, bucket),
            None => self.hidden_layers(&self.first_layer(&activations(us, them), bucket), bucket),
        }
    }

    /// [`Dense::forward`] pour un réseau à menaces : la première couche lit la
    /// somme de l'accumulateur des pièces et de celui des menaces.
    fn forward_with_threats(&self, pieces: Sides, threats: Sides, bucket: usize) -> f32 {
        if let Some(bytes) = &self.bytes {
            return self.forward_bytes(bytes, pieces, Some(threats), bucket);
        }
        let [us, them] = [0, 1].map(|side| pieces[side].with_threats(threats[side]));
        self.forward(&us, &them, bucket)
    }

    /// Le passage avant dont la première couche est à huit bits.
    fn forward_bytes(
        &self,
        bytes: &ByteLayer,
        pieces: Sides,
        threats: Option<Sides>,
        bucket: usize,
    ) -> f32 {
        let sums = bytes.sums(pieces, threats, bucket);
        #[cfg(target_arch = "x86_64")]
        if let Some(output) = if self.layers.dual {
            self.byte_tail::<{ 2 * BYTE_OUTPUTS }>(bytes, bucket)
                .and_then(|tail| avx2::byte_tail(&sums, &tail))
        } else {
            self.byte_tail::<BYTE_OUTPUTS>(bytes, bucket)
                .and_then(|tail| avx2::byte_tail(&sums, &tail))
        } {
            return output;
        }
        self.byte_tail_scalar(bytes, &sums, bucket)
    }

    /// Des sommes de la première couche à huit bits à la sortie, en Rust
    /// ordinaire : la définition, dans l'ordre d'ADR-0049, que l'AVX2 doit
    /// rendre au bit près.
    fn byte_tail_scalar(
        &self,
        bytes: &ByteLayer,
        sums: &[i32; BYTE_OUTPUTS],
        bucket: usize,
    ) -> f32 {
        let mut values = [0f32; MAX_L1];
        for (out, value) in values[..BYTE_OUTPUTS].iter_mut().enumerate() {
            let bias = self.l1_bias[bucket * BYTE_OUTPUTS + out];
            *value = sums[out] as f32 * bytes.scales[bucket][out] + bias;
        }
        self.output(&self.second_layer(&self.activate(&values), bucket), bucket)
    }

    /// Les sommes entières de la première couche dense, sortie par sortie,
    /// par le produit creux de Stockfish 19 (`nnz_helper.h`) : seules les
    /// colonnes des activations non nulles se lisent. Une somme d'entiers
    /// ne dépend pas de l'ordre de ses termes tant qu'elle ne déborde pas :
    /// chaque tranche d'au plus [`L1_CHUNK`] activations se somme en `i32`
    /// (la borne est vérifiée à la compilation, plus bas), les tranches en
    /// `i64`, et le résultat est celui du produit dense au bit près — le
    /// même arbre (T-0071).
    fn first_layer(&self, activations: &[i32; HIDDEN], bucket: usize) -> [i64; MAX_L1] {
        let mut nonzero = [0u16; HIDDEN];
        let count = nonzero_indices(activations, &mut nonzero);
        let nonzero = &nonzero[..count];
        let stride = HIDDEN * self.width;
        let columns = &self.l1_columns[bucket * stride..(bucket + 1) * stride];
        let mut sums = [0i64; MAX_L1];
        // Une largeur fixée à la compilation : les sommes d'une colonne
        // tiennent dans des registres, et chaque colonne se lit d'un bloc.
        match self.width {
            8 => sparse_product::<8>(columns, activations, nonzero, &mut sums),
            16 => sparse_product::<16>(columns, activations, nonzero, &mut sums),
            32 => sparse_product::<32>(columns, activations, nonzero, &mut sums),
            _ => sparse_product::<MAX_L1>(columns, activations, nonzero, &mut sums),
        }
        sums
    }

    /// Le produit dense de la première couche, ligne par ligne au format de
    /// bullet : chaque activation est le produit de deux `CReLU` quantifiées
    /// par `QA`, au plus 65 025, et une tranche de [`L1_CHUNK`] termes tient
    /// dans un `i32` (vérifié à la compilation, plus bas). La référence du
    /// produit creux, en test seulement depuis que celui-ci joue (T-0071).
    #[cfg(test)]
    fn first_layer_dense(&self, activations: &[i32; HIDDEN], bucket: usize) -> [i64; MAX_L1] {
        let l1 = self.layers.l1;
        let mut sums = [0i64; MAX_L1];
        let rows = self
            .l1_weights
            .as_chunks::<HIDDEN>()
            .0
            .iter()
            .skip(bucket * l1);
        for (out, row) in sums[..l1].iter_mut().zip(rows) {
            for (a, w) in activations.chunks(L1_CHUNK).zip(row.chunks(L1_CHUNK)) {
                let part: i32 = a.iter().zip(w).map(|(&a, &w)| a * i32::from(w)).sum();
                *out += i64::from(part);
            }
        }
        sums
    }

    /// Le passage avant de [`Dense::forward`] par le produit dense : la
    /// référence des tests.
    #[cfg(test)]
    fn forward_dense(&self, us: &Accumulator, them: &Accumulator, bucket: usize) -> f32 {
        self.hidden_layers(
            &self.first_layer_dense(&activations(us, them), bucket),
            bucket,
        )
    }

    /// Des sommes de la première couche à la sortie : `SCReLU`, puis les
    /// deux couches flottantes.
    fn hidden_layers(&self, sums: &[i64; MAX_L1], bucket: usize) -> f32 {
        let first = self.first_activations(sums, bucket);
        self.output(&self.second_layer(&first, bucket), bucket)
    }

    /// Le passage avant de [`Dense::hidden_layers`] par la somme
    /// séquentielle de la deuxième couche : la référence des tests.
    #[cfg(test)]
    fn hidden_layers_sequential(&self, sums: &[i64; MAX_L1], bucket: usize) -> f32 {
        let first = self.first_activations(sums, bucket);
        self.output(&self.second_layer_sequential(&first, bucket), bucket)
    }

    /// Les entrées de la deuxième couche, depuis les sommes de la première.
    fn first_activations(&self, sums: &[i64; MAX_L1], bucket: usize) -> [f32; MAX_SECOND_INPUTS] {
        let l1 = self.layers.l1;
        let mut values = [0f32; MAX_L1];
        for ((out, &sum), &bias) in values[..l1]
            .iter_mut()
            .zip(sums)
            .zip(&self.l1_bias[bucket * l1..])
        {
            *out = sum as f32 / L1_SCALE + bias;
        }
        self.activate(&values)
    }

    /// Ce que la deuxième couche lit des sorties `values` de la première : leur
    /// `SCReLU`, ou, si [`Layers::dual`], chacune puis son carré, bornés à
    /// `[0, 1]`.
    fn activate(&self, values: &[f32; MAX_L1]) -> [f32; MAX_SECOND_INPUTS] {
        let Layers { l1, dual, .. } = self.layers;
        let mut first = [0f32; MAX_SECOND_INPUTS];
        for (unit, &x) in values[..l1].iter().enumerate() {
            if dual {
                first[unit] = x.clamp(0.0, 1.0);
                first[l1 + unit] = (x * x).min(1.0);
            } else {
                first[unit] = screlu(x);
            }
        }
        first
    }

    /// La deuxième couche dense, passée par `SCReLU`, par groupes de
    /// [`LANES`] sorties : pour chaque groupe, une entrée après l'autre,
    /// chaque sortie reçoit son terme. Chacune se somme donc dans l'ordre
    /// de la somme séquentielle — le biais, puis les entrées dans l'ordre —,
    /// en `f32`, sans `mul_add` : le même arrondi au bit près, donc le même
    /// arbre, que les tests confrontent à [`Dense::second_layer_sequential`].
    /// Ce qui change est le sens du parcours : la somme séquentielle
    /// enchaînait ses additions sortie par sortie, en scalaire ; ici, le
    /// compilateur fait les huit sorties d'un groupe en une instruction, et
    /// le groupe tient dans un registre de 256 bits pendant toute sa somme
    /// (T-0087). Les sorties d'une colonne entière à la fois, il les gardait
    /// en scalaire sur 32 sorties.
    fn second_layer(&self, first: &[f32], bucket: usize) -> [f32; MAX_L2] {
        let (inputs, l2) = (self.layers.second_inputs(), self.layers.l2);
        let groups = l2.div_ceil(LANES);
        let mut sums = [[0f32; LANES]; MAX_L2 / LANES];
        for (out, &bias) in self.l2_bias[bucket * l2..(bucket + 1) * l2]
            .iter()
            .enumerate()
        {
            sums[out / LANES][out % LANES] = bias;
        }
        let stride = inputs * LANES;
        let grouped = &self.l2_groups[bucket * groups * stride..(bucket + 1) * groups * stride];
        for (group, weights) in sums.iter_mut().zip(grouped.chunks_exact(stride)) {
            for (&x, weights) in first[..inputs].iter().zip(weights.as_chunks::<LANES>().0) {
                for (sum, &w) in group.iter_mut().zip(weights) {
                    *sum += x * w;
                }
            }
        }
        let mut second = [0f32; MAX_L2];
        for (out, &sum) in second[..l2].iter_mut().zip(sums.as_flattened()) {
            *out = screlu(sum);
        }
        second
    }

    /// La deuxième couche, sortie par sortie, au format de bullet : la
    /// somme séquentielle qui jouait avant T-0087, la référence des tests.
    #[cfg(test)]
    fn second_layer_sequential(&self, first: &[f32], bucket: usize) -> [f32; MAX_L2] {
        let (inputs, l2) = (self.layers.second_inputs(), self.layers.l2);
        let mut second = [0f32; MAX_L2];
        let rows = self.l2_weights.chunks_exact(inputs).skip(bucket * l2);
        for ((out, row), &bias) in second[..l2]
            .iter_mut()
            .zip(rows)
            .zip(&self.l2_bias[bucket * l2..])
        {
            let mut sum = bias;
            for (&x, &w) in first[..inputs].iter().zip(row) {
                sum += x * w;
            }
            *out = screlu(sum);
        }
        second
    }

    /// La troisième couche, la sortie, sur huit voies : la voie `v` somme
    /// dans l'ordre les termes `v`, `v + 8`, `v + 16`…, en partant de zéro ;
    /// puis chaque voie de la moitié basse reçoit sa voisine de la moitié
    /// haute — huit voies, quatre, deux, une —, et le biais s'ajoute en
    /// dernier. Un ordre fixe, écrit ici, en `f32`, sans `mul_add` : tous
    /// les binaires rendent la même sortie. Ce n'est pas celle de la somme
    /// séquentielle qui jouait avant, une chaîne de 32 additions dépendantes
    /// que rien ne pouvait vectoriser sans changer l'arrondi : ici, en
    /// `x86-64-v3`, le compilateur tient les huit voies dans quatre registres
    /// de 128 bits indépendants, deux voies chacun, puis réduit — une chaîne
    /// d'environ neuf additions dépendantes, × 1,011 de nœuds par seconde au
    /// rejeu (T-0087, ADR-0049). Les tests confrontent la
    /// sortie à la somme exacte, prise en `f64`, sous une borne écrite avant.
    /// Les termes au-delà de `l2` valent zéro des deux côtés : les sorties
    /// de [`Dense::second_layer`] et les poids complétés au chargement.
    fn output(&self, second: &[f32; MAX_L2], bucket: usize) -> f32 {
        let padded = self.layers.l2.next_multiple_of(LANES);
        let weights = &self.l3_weights[bucket * padded..(bucket + 1) * padded];
        let mut lanes = [0f32; LANES];
        for (xs, ws) in second[..padded]
            .as_chunks::<LANES>()
            .0
            .iter()
            .zip(weights.as_chunks::<LANES>().0)
        {
            for (lane, (&x, &w)) in lanes.iter_mut().zip(xs.iter().zip(ws)) {
                *lane += x * w;
            }
        }
        // Les réductions écrites une à une, et non par une boucle : leur
        // ordre fait partie de l'arrondi, donc de l'arbre.
        let [a, b, c, d, e, f, g, h] = lanes;
        let (a, b, c, d) = (a + e, b + f, c + g, d + h);
        let (a, b) = (a + c, b + d);
        a + b + self.l3_bias[bucket]
    }
}

/// Les activations de la première couche dense : chaque accumulateur passe
/// par `CReLU`, quantifiée par `QA`, et ses deux moitiés se multiplient
/// terme à terme, au plus `QA²` = 65 025 ; le camp au trait d'abord.
fn activations(us: &Accumulator, them: &Accumulator) -> [i32; HIDDEN] {
    const HALF: usize = HIDDEN / 2;
    let crelu = |v: i16| i32::from(v.clamp(0, QA_I16));
    let mut activations = [0i32; HIDDEN];
    for (side, accumulator) in [us, them].into_iter().enumerate() {
        let (low, high) = accumulator.0.split_at(HALF);
        for (j, (&a, &b)) in low.iter().zip(high).enumerate() {
            activations[side * HALF + j] = crelu(a) * crelu(b);
        }
    }
    activations
}

/// La largeur d'une colonne de la première couche dense : la plus petite de
/// 8, 16, 32 et [`MAX_L1`] qui tienne `l1` sorties, pour que
/// [`sparse_product`] travaille sur une largeur fixée à la compilation.
const fn column_width(l1: usize) -> usize {
    if l1 <= 8 {
        8
    } else if l1 <= 16 {
        16
    } else if l1 <= 32 {
        32
    } else {
        MAX_L1
    }
}

const _: () = assert!(MAX_L2.is_multiple_of(LANES));

/// Les sorties de la deuxième couche dense qu'une addition vectorielle
/// traite à la fois, huit `f32` d'un registre de 256 bits ; et les voies de
/// la troisième. Là, ce nombre fait partie de l'ordre de la somme, donc de
/// l'arrondi et de l'arbre d'un réseau à couches (ADR-0049) : ses
/// réductions s'écrivent pour huit voies, et ne compileraient pas pour un
/// autre.
const LANES: usize = 8;

// Les indices du produit creux tiennent dans un `u16`, et les activations se
// lisent par blocs de 64, un masque de 64 bits chacun.
const _: () = assert!(HIDDEN <= u16::MAX as usize && HIDDEN.is_multiple_of(64));

/// Range dans `out` les indices des activations non nulles, dans l'ordre,
/// et rend leur nombre. Un masque de 64 bits par bloc, parcouru bit à bit :
/// le coût suit le nombre d'activations non nulles, pas leur total.
fn nonzero_indices(activations: &[i32; HIDDEN], out: &mut [u16; HIDDEN]) -> usize {
    let mut count = 0;
    for (block, chunk) in activations.as_chunks::<64>().0.iter().enumerate() {
        // Une addition et non un `|` : chaque terme pose un bit encore nul,
        // et les deux rendent le même masque, mais `|` changé en `^` aussi —
        // un mutant équivalent que le balayage compterait survivant. Le
        // binaire AVX2 n'en change que des `vpor` en `vpaddq` dans la
        // réduction, autant d'instructions d'un cycle (T-0071).
        let mut mask = chunk
            .iter()
            .enumerate()
            .fold(0u64, |mask, (bit, &a)| mask + (u64::from(a != 0) << bit));
        let base = (block * 64) as u16;
        while mask != 0 {
            out[count] = base + mask.trailing_zeros() as u16;
            count += 1;
            mask &= mask - 1;
        }
    }
    count
}

/// Ajoute à `sums` le produit des activations d'indices `nonzero` par leurs
/// colonnes de `W` poids, en AVX2 quand le processeur l'a et que la largeur
/// s'y prête, sinon par [`sparse_product_scalar`] : la même somme entière.
fn sparse_product<const W: usize>(
    columns: &[i16],
    activations: &[i32; HIDDEN],
    nonzero: &[u16],
    sums: &mut [i64; MAX_L1],
) {
    #[cfg(target_arch = "x86_64")]
    if avx2::sparse_product::<W>(columns, activations, nonzero, sums) {
        return;
    }
    sparse_product_scalar::<W>(columns, activations, nonzero, sums);
}

/// Le produit creux en Rust ordinaire, la définition que le chemin AVX2 doit
/// rendre au bit près : une tranche d'au plus [`L1_CHUNK`] indices en `i32`,
/// puis en `i64`, comme le produit dense — la même somme entière.
fn sparse_product_scalar<const W: usize>(
    columns: &[i16],
    activations: &[i32; HIDDEN],
    nonzero: &[u16],
    sums: &mut [i64; MAX_L1],
) {
    let columns = columns.as_chunks::<W>().0;
    for part in nonzero.chunks(L1_CHUNK) {
        let mut partial = [0i32; W];
        for &index in part {
            let index = usize::from(index);
            let a = activations[index];
            for (sum, &w) in partial.iter_mut().zip(&columns[index]) {
                *sum += a * i32::from(w);
            }
        }
        for (sum, part) in sums.iter_mut().zip(partial) {
            *sum += i64::from(part);
        }
    }
}

/// Ce qui ramène le produit entier de la première couche dense à l'échelle
/// de bullet : chaque `CReLU` est quantifiée par `QA`, chaque poids par
/// [`QL1`].
const L1_SCALE: f32 = (QA * QA * QL1) as f32;

/// Le nombre de termes que la première couche dense somme en `i32` avant de
/// passer en `i64`. Ses poids `i16` vont jusqu'à [`MAX_L1_WEIGHT`] = 1 024,
/// huit fois les `i8` d'avant : la tranche passe de 256 termes à 32.
const L1_CHUNK: usize = 32;

// Une tranche de `L1_CHUNK` produits d'activations — au plus `QA²` — par des
// poids d'au plus `MAX_L1_WEIGHT`, refusés au-delà au chargement, tient dans
// un `i32` : 32 × 65 025 × 1 024 = 2 130 739 200, sous `i32::MAX`. La
// première couche dense ne déborde à aucune largeur, comme le produit de
// sortie (ADR-0048).
const _: () =
    assert!(L1_CHUNK as i64 * MAX_L1_WEIGHT as i64 * (QA as i64 * QA as i64) <= i32::MAX as i64);

impl Network {
    /// Lit un réseau au format de bullet, et le REFUSE s'il pouvait déborder.
    ///
    /// # Errors
    /// Une taille qui n'est pas celle de l'architecture — un réseau d'une
    /// autre taille de couche cachée, ou un fichier qui n'est pas un réseau —,
    /// ou des poids qui pourraient faire déborder un accumulateur ou le
    /// produit scalaire.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        Ok(Self::from_bytes_with(bytes, ARCH)?.in_bytes())
    }

    /// Le même réseau, sa première couche dense réduite à huit bits si elle a
    /// [`BYTE_OUTPUTS`] sorties : ainsi joue celui du binaire. Sans effet sur
    /// un réseau sans couches, ou d'une autre largeur, qui garde le produit en
    /// `i16`.
    #[must_use]
    pub fn in_bytes(mut self) -> Self {
        if let Some(dense) = &mut self.dense
            && dense.layers.l1 == BYTE_OUTPUTS
        {
            dense.bytes = Some(ByteLayer::new(&dense.l1_columns));
        }
        self
    }

    /// Lit un réseau d'une architecture donnée — celle du binaire pour
    /// [`Network::from_bytes`], une autre pour les tests et pour
    /// l'entraîneur.
    ///
    /// # Errors
    /// Ceux de [`Network::from_bytes`].
    pub fn from_bytes_with(bytes: &[u8], arch: Arch) -> Result<Self, String> {
        if arch.threats && !WITH_THREATS {
            return Err("un réseau à menaces, que ce binaire ne sait pas calculer".to_owned());
        }
        let expected = arch.file_bytes();
        if bytes.len() != expected {
            return Err(format!(
                "réseau de {} octets : l'architecture (768 × {}{} → {HIDDEN}) × 2 → {} en attend {expected}",
                bytes.len(),
                arch.input_buckets(),
                if arch.threats { " + menaces" } else { "" },
                arch.output_buckets,
            ));
        }
        let (bytes, tail) = bytes.split_at(arch.bytes_before_threats());
        let threat_weights = arch.threats.then(|| {
            let weights: Vec<i8> = tail[..arch.threat_bytes()]
                .iter()
                .map(|&byte| i8::from_le_bytes([byte]))
                .collect();
            threat_rows(&weights)
        });
        let accumulator_values = INPUTS * arch.input_buckets() * HIDDEN + HIDDEN;
        let (accumulator_bytes, dense_bytes) = match arch.layers {
            None => (bytes, &bytes[..0]),
            Some(_) => bytes.split_at(2 * accumulator_values),
        };
        let (pairs, _) = accumulator_bytes.as_chunks::<2>();
        let values: Vec<i16> = pairs.iter().map(|&pair| i16::from_le_bytes(pair)).collect();
        let (weights, rest) = values.split_at(INPUTS * arch.input_buckets() * HIDDEN);
        let (bias, rest) = rest.split_at(HIDDEN);
        let (output, output_bias): (&[i16], &[i16]) = match arch.layers {
            None => {
                let (output, rest) = rest.split_at(arch.output_buckets * 2 * HIDDEN);
                (output, &rest[..arch.output_buckets])
            }
            Some(_) => (&[], &[]),
        };
        let dense = match arch.layers {
            None => None,
            Some(layers) => Some(Dense::read(dense_bytes, layers, arch.output_buckets)?),
        };

        let mut king_keys = [[(0, 0); 64]; 2];
        for perspective in Color::ALL {
            for square in Square::ALL {
                king_keys[perspective as usize][square as usize] =
                    arch.king_key(perspective, square);
            }
        }
        let output_buckets = std::array::from_fn(|pieces| arch.output_bucket(pieces));
        let network = Self {
            arch,
            king_keys,
            output_buckets,
            feature_weights: rows(weights),
            feature_bias: <[i16; HIDDEN]>::try_from(bias)
                .map_err(|_| "biais de la couche cachée mal découpés".to_owned())?,
            output_weights: rows(output),
            output_bias: Box::from(output_bias),
            dense,
            threat_weights,
        };
        network.check_bounds()?;
        Ok(network)
    }

    /// Son architecture.
    #[must_use]
    pub const fn arch(&self) -> Arch {
        self.arch
    }

    /// Refuse un réseau dont un accumulateur ou le produit scalaire pourrait
    /// déborder — voir l'en-tête du module.
    fn check_bounds(&self) -> Result<(), String> {
        for (unit, &bias) in self.feature_bias.iter().enumerate() {
            let mut magnitudes: Vec<i32> = self
                .feature_weights
                .iter()
                .map(|row| i32::from(row.0[unit]).abs())
                .collect();
            magnitudes.sort_unstable_by(|a, b| b.cmp(a));
            let worst = i32::from(bias).abs() + magnitudes.iter().take(MAX_PIECES).sum::<i32>();
            if worst > i32::from(i16::MAX) {
                return Err(format!(
                    "l'unité cachée {unit} peut atteindre {worst}, au-delà d'un i16"
                ));
            }
        }
        if let Some(&weight) = self
            .output_weights
            .iter()
            .flat_map(|row| &row.0)
            .find(|&&weight| i32::from(weight).abs() > MAX_OUTPUT_WEIGHT)
        {
            return Err(format!(
                "un poids de sortie vaut {weight}, au-delà des ±{MAX_OUTPUT_WEIGHT} dont le \
                 produit par une activation tient sur seize bits"
            ));
        }
        Ok(())
    }

    /// La ligne de poids d'une entrée.
    fn row(&self, feature: usize) -> &[i16; HIDDEN] {
        &self.feature_weights[feature].0
    }

    /// Un cache des recalculs neuf, à la mesure de ce réseau.
    #[must_use]
    pub fn refresh_cache(&self) -> RefreshCache {
        let empty = CachedSide {
            accumulator: Accumulator(self.feature_bias),
            pieces: [[BitBoard::EMPTY; Piece::NUM]; Color::NUM],
        };
        RefreshCache {
            entries: vec![empty; Color::NUM * 2 * self.arch.input_buckets()].into_boxed_slice(),
        }
    }

    /// Les deux accumulateurs d'une position, recalculés de zéro, et ceux de
    /// ses menaces si le réseau en a.
    #[must_use]
    pub fn refresh(&self, board: &Board) -> Accumulators {
        let mut accumulators = Accumulators::default();
        for perspective in Color::ALL {
            let side = perspective as usize;
            accumulators[side] = self.refresh_side(board, perspective);
            if WITH_THREATS && let Some(table) = &self.threat_weights {
                accumulators[THREAT_SIDES + side] = refresh_threats(table, board, perspective);
            }
        }
        accumulators
    }

    /// L'accumulateur d'un camp, recalculé de zéro dans le bloc que choisit
    /// son roi.
    fn refresh_side(&self, board: &Board, perspective: Color) -> Accumulator {
        let key = self.king_keys[perspective as usize][board.king(perspective) as usize];
        let mut accumulator = Accumulator(self.feature_bias);
        for color in Color::ALL {
            for piece in Piece::ALL {
                for square in board.colored_pieces(color, piece) {
                    accumulator.add(self.row(bucketed(key, perspective, color, piece, square)));
                }
            }
        }
        accumulator
    }

    /// L'accumulateur d'un camp dans le bloc que choisit son roi, repris de
    /// ce que `cache` gardait pour ce bloc : seules les pièces qui diffèrent
    /// s'ajoutent ou se retirent, et le cache retient le résultat. Le même
    /// accumulateur que [`Network::refresh_side`], au bit près.
    fn refresh_side_cached(
        &self,
        cache: &mut RefreshCache,
        board: &Board,
        perspective: Color,
    ) -> Accumulator {
        let key = self.king_keys[perspective as usize][board.king(perspective) as usize];
        let (offset, flip) = key;
        let slot = (perspective as usize * self.arch.input_buckets() + offset / INPUTS) * 2
            + usize::from(flip != 0);
        let Some(cached) = cache.entries.get_mut(slot) else {
            // Un cache d'une autre architecture : `refresh_cache` le rend
            // impossible. Le recalcul rend la fonction totale.
            return self.refresh_side(board, perspective);
        };
        for color in Color::ALL {
            for piece in Piece::ALL {
                let now = board.colored_pieces(color, piece);
                let kept = cached.pieces[color as usize][piece as usize];
                for square in now - kept {
                    let row = self.row(bucketed(key, perspective, color, piece, square));
                    cached.accumulator.add(row);
                    #[cfg(test)]
                    CACHED_ROWS.with(|count| count.set(count.get() + 1));
                }
                for square in kept - now {
                    let row = self.row(bucketed(key, perspective, color, piece, square));
                    cached.accumulator.sub(row);
                    #[cfg(test)]
                    CACHED_ROWS.with(|count| count.set(count.get() + 1));
                }
                cached.pieces[color as usize][piece as usize] = now;
            }
        }
        cached.accumulator
    }

    /// Les accumulateurs d'après `mv`, joué depuis `board`, dérivés de ceux
    /// d'avant : au plus quatre lignes ajoutées ou retirées, pour chaque camp
    /// — sauf quand un roi change de bloc, où `cache` épargne le recalcul.
    pub fn apply_move(
        &self,
        before: &Accumulators,
        after: &mut Accumulators,
        board: &Board,
        mv: Move,
        cache: &mut RefreshCache,
    ) {
        let mut buffer = [BLANK; 4];
        let count = changes(board, mv, &mut buffer);
        let changes = &buffer[..count];
        if WITH_THREATS && let Some(table) = &self.threat_weights {
            update_threats(table, before, after, board, mv, changes);
        }
        if self.arch.king_buckets.is_none() {
            // Sans seaux de roi, un seul bloc et pas de retournement : le
            // chemin d'avant le n° 17, sans rien chercher du roi — mesuré,
            // le chercher coûtait 3,5 % du temps d'un nœud.
            for perspective in Color::ALL {
                self.update_side(before, after, perspective, changes, (0, 0));
            }
            return;
        }
        // Seul le roi du camp qui joue peut changer de case — la pièce
        // ajoutée qui est un roi, au roque comme ailleurs.
        let us = board.side_to_move();
        let king_to = changes
            .iter()
            .find(|change| change.added && change.piece == Piece::King)
            .map_or(board.king(us), |change| change.square);
        for perspective in Color::ALL {
            let keys = &self.king_keys[perspective as usize];
            let key = keys[board.king(perspective) as usize];
            if perspective == us && keys[king_to as usize] != key {
                // Le roi change de seau ou de côté : TOUTES les entrées de son
                // camp changent de bloc. Repris du cache sur l'enfant — un
                // coup de roi qui franchit une frontière, rare (n° 17).
                let mut child = board.clone();
                child.play_unchecked(mv);
                after[perspective as usize] = self.refresh_side_cached(cache, &child, perspective);
                #[cfg(test)]
                REFRESHES.with(|count| count.set(count.get() + 1));
                continue;
            }
            self.update_side(before, after, perspective, changes, key);
        }
    }

    /// L'accumulateur d'un camp après `changes`, dérivé de celui d'avant,
    /// dans le bloc et sous le retournement de `key` ([`Arch::king_key`]).
    ///
    /// **Un seul passage écrit l'enfant depuis le parent**, la copie fondue
    /// dans la mise à jour, pour les deux formes que prend tout coup sauf le
    /// roque : une pièce part et une arrive, ou deux partent, la prise
    /// comprise. Chacune ne lit que ses lignes. Un chemin unique à quatre
    /// lignes, des zéros aux places libres, valait mieux à 128 unités (n° 16) ;
    /// à 512, ses deux lectures inutiles coûtent plus que la branche. Le gain
    /// est mesuré avec celui de [`Row`], qui dit les deux.
    #[inline(always)]
    fn update_side(
        &self,
        before: &Accumulators,
        after: &mut Accumulators,
        perspective: Color,
        changes: &[Change],
        key: (usize, usize),
    ) {
        let row = |change: &Change| {
            self.row(bucketed(
                key,
                perspective,
                change.color,
                change.piece,
                change.square,
            ))
        };
        let source = &before[perspective as usize];
        let target = &mut after[perspective as usize];
        // `changes` rend les pièces qui partent avant celles qui arrivent.
        match changes {
            [gone, placed] => {
                let (gone, placed) = (row(gone), row(placed));
                for (i, value) in target.0.iter_mut().enumerate() {
                    *value = source.0[i].wrapping_add(placed[i]).wrapping_sub(gone[i]);
                }
                #[cfg(test)]
                MERGED.with(|count| count.set(count.get() + 1));
            }
            [gone, taken, placed] => {
                let (gone, taken, placed) = (row(gone), row(taken), row(placed));
                for (i, value) in target.0.iter_mut().enumerate() {
                    *value = source.0[i]
                        .wrapping_add(placed[i])
                        .wrapping_sub(gone[i])
                        .wrapping_sub(taken[i]);
                }
                #[cfg(test)]
                MERGED.with(|count| count.set(count.get() + 1));
            }
            // Le roque, et le cas impossible d'un coup sans pièce : ligne à
            // ligne.
            _ => {
                *target = *source;
                for change in changes {
                    if change.added {
                        target.add(row(change));
                    } else {
                        target.sub(row(change));
                    }
                }
            }
        }
    }

    /// L'évaluation du réseau, en centièmes de pion, du point de vue du camp
    /// au trait — la convention qu'impose le negamax, comme pour
    /// [`crate::eval::evaluate`].
    ///
    /// Bornée à `MATE_THRESHOLD - 1` : une évaluation n'annonce jamais un mat.
    /// Le seau de sortie se lit au nombre de pièces de `board`, le camp au
    /// trait à son trait.
    #[must_use]
    pub fn evaluate(&self, accumulators: &Accumulators, board: &Board) -> i32 {
        let side_to_move = board.side_to_move();
        let bucket = self.output_buckets[board.occupied().len() as usize];
        let (us, them) = (side_to_move as usize, !side_to_move as usize);
        let threats = WITH_THREATS && self.threat_weights.is_some();
        if let Some(dense) = &self.dense {
            let sides = |first| [us, them].map(|side| &accumulators[first + side]);
            let threats = threats.then(|| sides(THREAT_SIDES));
            return evaluate_layers(dense, sides(0), threats, bucket);
        }
        let weights = &self.output_weights[bucket].0;
        let (ours, theirs) = weights.split_at(HIDDEN);
        let sum = if threats {
            let side = |side: usize, weights| {
                let threats = &accumulators[THREAT_SIDES + side];
                dot_with_threats(&accumulators[side], threats, weights)
            };
            side(us, ours) + side(them, theirs)
        } else {
            dot(&accumulators[us].0, ours) + dot(&accumulators[them].0, theirs)
        };
        // Les étapes et les troncatures de l'inférence de bullet, en `i64` :
        // `× SCALE` sortirait d'un `i32` bien avant que le produit scalaire ne
        // le fasse.
        let output = (sum / i64::from(QA) + i64::from(self.output_bias[bucket])) * i64::from(SCALE)
            / i64::from(QA * QB);
        let bound = i64::from(MATE_THRESHOLD - 1);
        i32::try_from(output.clamp(-bound, bound)).unwrap_or(0)
    }
}

/// [`Network::evaluate`] d'un réseau à couches. Une fonction à part : fondu dans
/// l'autre, ce code la ralentissait pour le réseau sans couches, qui n'en
/// exécute rien (J-2026-12-27-Y).
#[inline(never)]
fn evaluate_layers(dense: &Dense, pieces: Sides, threats: Option<Sides>, bucket: usize) -> i32 {
    let output = match threats {
        None => dense.forward(pieces[0], pieces[1], bucket),
        Some(threats) => dense.forward_with_threats(pieces, threats, bucket),
    } * SCALE as f32;
    let bound = (MATE_THRESHOLD - 1) as f32;
    output.clamp(-bound, bound) as i32
}

/// L'accumulateur des menaces d'un camp, recalculé de zéro : sans biais, que
/// porte celui des pièces.
fn refresh_threats(table: &[ThreatRow], board: &Board, perspective: Color) -> Accumulator {
    let view = View::new(perspective, board.king(perspective));
    let mut rows = [&NOTHING; threats::MAX_ACTIVE];
    let mut count = 0;
    threats::active(&Pieces::of(board), |threat| {
        rows[count] = &table[threat.row(view)];
        count += 1;
    });
    let mut accumulator = Accumulator::default();
    apply_threats(
        &Accumulator::default(),
        &mut accumulator,
        &[],
        &rows[..count],
    );
    accumulator
}

/// Les accumulateurs des menaces d'après `mv`, dérivés de ceux d'avant. Un
/// camp se recalcule quand son roi passe d'une aile à l'autre, ce qui met
/// toutes ses menaces en miroir ; les deux, pour un roque, une prise en
/// passant, ou un coup qui change plus de menaces que la dérivation n'en
/// garde.
#[inline(always)]
fn update_threats(
    table: &[ThreatRow],
    before: &Accumulators,
    after: &mut Accumulators,
    board: &Board,
    mv: Move,
    changes: &[Change],
) {
    let (mut removed, mut added) = (Changed::new(), Changed::new());
    let derived = threats::changed(&Pieces::of(board), changes, &mut removed, &mut added);
    let us = board.side_to_move();
    let king_to = changes
        .iter()
        .find(|change| change.added && change.piece == Piece::King)
        .map_or(board.king(us), |change| change.square);
    for perspective in Color::ALL {
        let side = THREAT_SIDES + perspective as usize;
        let view = View::new(perspective, board.king(perspective));
        let turned = perspective == us && View::new(us, king_to) != view;
        let (true, false, Some(removed), Some(added)) =
            (derived, turned, removed.get(), added.get())
        else {
            let mut child = board.clone();
            child.play_unchecked(mv);
            after[side] = refresh_threats(table, &child, perspective);
            #[cfg(test)]
            THREAT_REFRESHES.with(|count| count.set(count.get() + 1));
            continue;
        };
        let mut rows = [[&NOTHING; threats::MAX_CHANGED]; 2];
        for (rows, threats) in rows.iter_mut().zip([removed, added]) {
            for (row, threat) in rows.iter_mut().zip(threats) {
                *row = &table[threat.row(view)];
            }
        }
        apply_threats(
            &before[side],
            &mut after[side],
            &rows[0][..removed.len()],
            &rows[1][..added.len()],
        );
    }
}

/// `target = source − removed + added`, chaque ligne de huit bits étendue à
/// seize. En AVX2 si le processeur l'a, aux mêmes conditions que [`dot`].
fn apply_threats(
    source: &Accumulator,
    target: &mut Accumulator,
    removed: &[&ThreatRow],
    added: &[&ThreatRow],
) {
    #[cfg(target_arch = "x86_64")]
    if avx2::apply_threats(&source.0, &mut target.0, removed, added) {
        return;
    }
    apply_threats_scalar(source, target, removed, added);
}

/// [`apply_threats`] en Rust ordinaire : la définition, que le chemin AVX2
/// doit rendre au bit près.
fn apply_threats_scalar(
    source: &Accumulator,
    target: &mut Accumulator,
    removed: &[&ThreatRow],
    added: &[&ThreatRow],
) {
    *target = *source;
    for (rows, sign) in [(removed, -1), (added, 1)] {
        for row in rows {
            let blocks = row.0.as_chunks::<THREAT_BLOCK>().0;
            for (units, block) in target
                .0
                .as_chunks_mut::<THREAT_BLOCK>()
                .0
                .iter_mut()
                .zip(blocks)
            {
                for (eight, &first) in block.as_chunks::<8>().0.iter().zip(&BLOCK_ORDER) {
                    for (value, &weight) in units[first..first + 8].iter_mut().zip(eight) {
                        *value = value.wrapping_add(sign * i16::from(weight));
                    }
                }
            }
        }
    }
}

/// Le réseau que le binaire embarque : n10r16h384mg400, le premier réseau à
/// entrées de menaces (B-0117, J-2026-12-28-W) — la recette, les données et
/// les 400 superlots de n10r16h512g400, 384 unités au lieu de 512 et les 59
/// 808 entrées de menaces : `(768 × 16 + 59 808 → 384) × 2 → 1`, seize seaux
/// de roi en miroir, huit seaux de sortie, depuis zéro. Entraîné du 29 au 30
/// déc. 2026. Sa courbe de perte et la sortie complète de l'entraînement sont
/// à côté de lui, dans `reseaux/`.
const EMBEDDED: &[u8] =
    include_bytes!("../../reseaux/n10r16h384mg400-768x16hm-384-menaces-s8-400.bin");

/// Le réseau embarqué, lu une seule fois et partagé.
///
/// Passé au même chargeur qu'un fichier : il n'est pas plus sûr parce qu'il
/// est dans le binaire. Un test le charge et rejoue sa confrontation à
/// l'entraîneur à chaque build, si bien qu'un `Err` ici signalerait un
/// binaire construit sans passer les tests.
///
/// # Errors
/// Le refus de [`Network::from_bytes`].
pub fn embedded() -> Result<Arc<Network>, String> {
    static EMBEDDED_NETWORK: OnceLock<Result<Arc<Network>, String>> = OnceLock::new();
    EMBEDDED_NETWORK
        .get_or_init(|| Network::from_bytes(EMBEDDED).map(Arc::new))
        .clone()
}

/// Des réseaux pour les tests — ceux de ce module, de la recherche et de la
/// couche UCI.
#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
pub(crate) mod testing {
    use super::*;

    /// xorshift64, seedé : les tests sont déterministes comme le moteur.
    pub(crate) struct Rng(pub(crate) u64);

    impl Rng {
        pub(crate) fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        /// Uniforme dans `[-bound, bound]`.
        pub(crate) fn spread(&mut self, bound: i16) -> i16 {
            let span = 2 * u64::try_from(bound).unwrap() + 1;
            i16::try_from(i64::try_from(self.next() % span).unwrap() - i64::from(bound)).unwrap()
        }
    }

    /// Les octets d'un fichier, quelle que soit l'architecture.
    pub(crate) fn file_of_any(values: &[i16]) -> Vec<u8> {
        let mut bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let pattern = b"bullet";
        let mut index = 0;
        while !bytes.len().is_multiple_of(64) {
            bytes.push(pattern[index % pattern.len()]);
            index += 1;
        }
        bytes
    }

    /// Les octets d'un réseau aléatoire de l'architecture du binaire, tel que
    /// bullet l'écrit : ceux de [`random_values_with`] sans couches denses, et,
    /// pour un réseau multicouche, ses couches tirées à la suite de
    /// l'accumulateur. Sans couches, les octets de [`random_values_with`] à
    /// `ARCH`, ceux qu'écrivaient les tests avant qu'un binaire puisse
    /// embarquer des couches : leurs réseaux ne changent pas (T-0085).
    pub(crate) fn random_file(seed: u64, hidden: i16, output: i16) -> Vec<u8> {
        random_file_with(ARCH, seed, hidden, output)
    }

    /// Les octets d'un réseau aléatoire d'une architecture donnée. Avec des
    /// couches denses : l'accumulateur dans `[-hidden, hidden]`, comme sans
    /// elles ; la première couche dense dans `[-512, 512]`, ±1,0 à × 512 ;
    /// ses biais et la deuxième couche dans `[-1, 1]` ; la dernière, poids
    /// et biais, dans `[-output, output]` millièmes, si bien que la sortie
    /// reste sous `(l2 + 1) × output / 1000 × SCALE` — quelques centaines de
    /// centièmes pour `output` = 20, comme sans couches.
    pub(crate) fn random_file_with(arch: Arch, seed: u64, hidden: i16, output: i16) -> Vec<u8> {
        if arch.threats {
            let without = Arch {
                threats: false,
                ..arch
            };
            let bytes = random_file_with(without, seed, hidden, output);
            return with_threat_rows(arch, bytes, seed, i8::try_from(hidden / 4).unwrap());
        }
        let Some(layers) = arch.layers else {
            return file_of_any(&random_values_with(arch, seed, hidden, output));
        };
        let Layers { l1, l2, .. } = layers;
        let buckets = arch.output_buckets;
        let mut rng = Rng(seed | 1);
        let mut bytes: Vec<u8> = (0..INPUTS * arch.input_buckets() * HIDDEN + HIDDEN)
            .flat_map(|_| rng.spread(hidden).to_le_bytes())
            .collect();
        bytes.extend((0..buckets * l1 * HIDDEN).flat_map(|_| rng.spread(512).to_le_bytes()));
        let mut floats = |count: usize, bound: i16| -> Vec<u8> {
            (0..count)
                .flat_map(|_| (f32::from(rng.spread(bound)) / 1_000.0).to_le_bytes())
                .collect()
        };
        let mut tail = floats(buckets * l1, 1_000);
        tail.extend(floats(buckets * l2 * layers.second_inputs(), 1_000));
        tail.extend(floats(buckets * l2, 1_000));
        tail.extend(floats(buckets * l2 + buckets, output));
        bytes.extend(tail);
        let pattern = b"bullet";
        let mut index = 0;
        while !bytes.len().is_multiple_of(64) {
            bytes.push(pattern[index % pattern.len()]);
            index += 1;
        }
        bytes
    }

    /// Le fichier d'un réseau à menaces, depuis celui du même réseau sans
    /// elles : leurs lignes tirées dans `[-bound, bound]`, à la place du
    /// bourrage, puis le bourrage.
    pub(crate) fn with_threat_rows(arch: Arch, mut file: Vec<u8>, seed: u64, bound: i8) -> Vec<u8> {
        let mut rng = Rng(seed ^ 0xB117 | 1);
        file.truncate(arch.bytes_before_threats());
        file.extend((0..THREATS * HIDDEN).map(|_| {
            let [weight, _] = rng.spread(i16::from(bound)).to_le_bytes();
            weight
        }));
        file.extend(
            b"bullet"
                .iter()
                .cycle()
                .take(arch.file_bytes() - file.len()),
        );
        file
    }

    /// Les valeurs d'un réseau aléatoire sans couches denses d'une
    /// architecture donnée, dans l'ordre du fichier : couche cachée dans
    /// `[-hidden, hidden]`, sortie dans `[-output, output]`, biais de sortie
    /// dans `[-5000, 5000]`.
    pub(crate) fn random_values_with(arch: Arch, seed: u64, hidden: i16, output: i16) -> Vec<i16> {
        let mut rng = Rng(seed | 1);
        let mut values = Vec::with_capacity(arch.values());
        values.extend(
            (0..INPUTS * arch.input_buckets() * HIDDEN + HIDDEN).map(|_| rng.spread(hidden)),
        );
        values.extend((0..arch.output_buckets * 2 * HIDDEN).map(|_| rng.spread(output)));
        values.extend((0..arch.output_buckets).map(|_| rng.spread(5_000)));
        values
    }

    /// L'architecture de N4 — un seul bloc d'entrées, une seule sortie :
    /// celle des réseaux écrits à la main dans les tests, QUEL QUE SOIT
    /// l'architecture du binaire. Un test qui pose une valeur à un indice
    /// calculé à la main ne vaut que pour une disposition du fichier ; la
    /// nommer le laisse valable le jour où le binaire embarque des seaux.
    pub(crate) const PLAIN: Arch = Arch {
        king_buckets: None,
        output_buckets: 1,
        threats: false,
        layers: None,
    };

    /// Une architecture à seaux, celle de l'exemple de bullet : dix seaux de
    /// roi en miroir, huit seaux de sortie.
    pub(crate) const BUCKETED: Arch = Arch {
        king_buckets: Some(KING_BUCKETS_10),
        output_buckets: 8,
        threats: false,
        layers: None,
    };

    /// [`BUCKETED`], et ses menaces.
    pub(crate) const THREATENED: Arch = Arch {
        threats: true,
        ..BUCKETED
    };

    /// Un réseau aléatoire aux poids d'un réseau entraîné — bornés comme
    /// `AdamW` les borne, ±127 en sortie, donc toujours admis par le
    /// chargeur.
    pub(crate) fn random_network(seed: u64) -> Network {
        Network::from_bytes(&random_file(seed, 300, 127)).unwrap()
    }

    /// Un réseau aléatoire aux évaluations de l'ordre de celles d'une vraie
    /// partie — quelques centaines de centièmes, là où [`random_network`] en
    /// rend des milliers —, pour que la recherche y prenne les chemins du
    /// jeu : un réseau qui évalue tout à ±8 000 fait couper la futilité
    /// inverse partout, et le coup nul n'a jamais sa chance.
    pub(crate) fn small_network(seed: u64) -> Network {
        Network::from_bytes(&random_file(seed, 40, 20)).unwrap()
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::testing::*;
    use super::*;

    /// Un réseau nul partout, sauf les valeurs posées par `edit` — pour les
    /// calculs à la main.
    fn network_with(edit: impl FnOnce(&mut Vec<i16>)) -> Network {
        let mut values = vec![0; PLAIN.values()];
        edit(&mut values);
        plain(&values).unwrap()
    }

    /// Un réseau de l'architecture [`PLAIN`], depuis ses valeurs.
    fn plain(values: &[i16]) -> Result<Network, String> {
        Network::from_bytes_with(&file_of_any(values), PLAIN)
    }

    /// Indices, dans les valeurs d'un fichier [`PLAIN`], des différentes
    /// parties.
    const BIAS_AT: usize = INPUTS * HIDDEN;
    const OUTPUT_AT: usize = BIAS_AT + HIDDEN;
    const OUTPUT_BIAS_AT: usize = OUTPUT_AT + 2 * HIDDEN;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    /// Des positions variées : celles de `bench` et de `perft`, et celles qui
    /// forcent les coups qu'on rate — roques des deux côtés, prise en passant,
    /// promotions avec et sans capture, trait aux Noirs.
    const FENS: &[&str] = &[
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1",
        "8/2P1P3/3K4/8/8/3k4/3p1p2/8 w - - 0 1",
        "r3k2r/pP4P1/8/8/8/8/1p4p1/R3K2R w KQkq - 0 1",
        "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
        "rnbqkbnr/pppp1ppp/8/8/3Pp3/8/PPP1PPPP/RNBQKBNR b KQkq d3 0 2",
        "rnbqkbnr/pp1ppppp/8/2pP4/8/8/PPP1PPPP/RNBQKBNR w KQkq c6 0 2",
        "rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 2",
    ];

    fn moves_of(board: &Board) -> Vec<Move> {
        let mut moves = Vec::new();
        board.generate_moves(|set| {
            moves.extend(set);
            false
        });
        moves
    }

    /// Les positions de [`FENS`], puis celles d'une marche seedée depuis
    /// chacune : trois cents positions, dont la plupart jamais écrites à la
    /// main.
    fn positions() -> Vec<Board> {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let mut out = Vec::new();
        for fen in FENS {
            let mut current = board(fen);
            out.push(current.clone());
            for _ in 0..26 {
                let moves = moves_of(&current);
                if moves.is_empty() {
                    break;
                }
                let index = usize::try_from(rng.next() % moves.len() as u64).unwrap();
                current.play_unchecked(moves[index]);
                out.push(current.clone());
            }
        }
        out
    }

    #[test]
    fn le_fichier_a_la_taille_que_bullet_ecrit() {
        // Calculé à la main depuis `SavedFormat`, bourré jusqu'au multiple de
        // 64 suivant — et retrouvé sur les fichiers que bullet a écrits :
        // 2 × (768 × 128 + 128 + 256 + 1) = 197 378 octets, 197 440 bourrés ;
        // 2 × (768 × 256 + 256 + 512 + 1) = 394 754 octets, 394 816 bourrés.
        // Puis pour C3, le 27 oct. 2026, avant que bullet en écrive un :
        // 2 × (768 × 384 + 384 + 768 + 1) = 592 130 octets, 592 192 bourrés ;
        // 2 × (768 × 512 + 512 + 1 024 + 1) = 789 506 octets, 789 568 bourrés.
        // Et pour B-0022, le 25 déc. 2026 :
        // 2 × (768 × 768 + 768 + 1 536 + 1) = 1 184 258, 1 184 320 bourrés.
        // Une autre largeur demande son calcul à la main, pas une formule
        // recopiée du code qu'elle vérifie.
        let expected = match HIDDEN {
            128 => 197_440,
            256 => 394_816,
            384 => 592_192,
            512 => 789_568,
            768 => 1_184_320,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        assert_eq!(PLAIN.file_bytes(), expected);
        let output = i16::try_from(127 * 128 / HIDDEN).unwrap();
        assert!(plain(&random_values_with(PLAIN, 7, 300, output)).is_ok());
    }

    /// Une architecture multicouche aux couches de l'exemple de bullet,
    /// sans seaux de roi : les entrées de [`bullet_features`].
    const DENSE: Arch = Arch {
        king_buckets: None,
        output_buckets: 8,
        threats: false,
        layers: Some(Layers {
            l1: 16,
            l2: 32,
            dual: false,
        }),
    };

    /// Les octets d'un réseau multicouche aléatoire, tel que bullet les
    /// écrirait : l'accumulateur en `i16`, la première couche dense en
    /// `i16` jusqu'à ±[`MAX_L1_WEIGHT`], le reste en `f32` dans `[-1, 1]`,
    /// puis le bourrage.
    fn random_dense_file(arch: Arch, seed: u64, hidden: i16) -> Vec<u8> {
        let layers = arch.layers.unwrap();
        let mut rng = Rng(seed | 1);
        let mut bytes: Vec<u8> = (0..INPUTS * arch.input_buckets() * HIDDEN + HIDDEN)
            .flat_map(|_| rng.spread(hidden).to_le_bytes())
            .collect();
        let bound = i16::try_from(MAX_L1_WEIGHT).unwrap();
        bytes.extend(
            (0..arch.output_buckets * layers.l1 * HIDDEN)
                .flat_map(|_| rng.spread(bound).to_le_bytes()),
        );
        let second = layers.l2 * layers.second_inputs();
        let floats = arch.output_buckets * (layers.l1 + second + 2 * layers.l2 + 1);
        bytes.extend(
            (0..floats).flat_map(|_| (f32::from(rng.spread(1_000)) / 1_000.0).to_le_bytes()),
        );
        let pattern = b"bullet";
        let mut index = 0;
        while !bytes.len().is_multiple_of(64) {
            bytes.push(pattern[index % pattern.len()]);
            index += 1;
        }
        bytes
    }

    #[test]
    fn un_reseau_multicouche_a_la_taille_que_bullet_ecrit() {
        // Calculé à la main depuis `SavedFormat`, une seule sortie, 16 puis
        // 32 unités denses : 2 × (768·H + H) octets d'accumulateur, 16·H
        // poids `i16` — deux octets chacun, `QuantTarget::I16` —, et 593
        // flottants — 16 + 16·32 + 32 + 32 + 1 —, soit 2 372 octets ; bourré
        // au multiple de 64 suivant. Pour H = 256 : 393 728 + 8 192 + 2 372
        // = 404 292, 404 352 bourrés.
        let expected = match HIDDEN {
            128 => 203_392,
            256 => 404_352,
            384 => 605_312,
            512 => 806_272,
            768 => 1_208_192,
            1024 => 1_610_112,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        let one = Arch {
            output_buckets: 1,
            ..DENSE
        };
        assert_eq!(one.file_bytes(), expected);
        let bytes = random_dense_file(one, 11, 300);
        assert_eq!(bytes.len(), expected);
        assert!(Network::from_bytes_with(&bytes, one).is_ok());
        // Un octet de moins : refusé, comme un réseau d'une autre largeur.
        assert!(Network::from_bytes_with(&bytes[..expected - 64], one).is_err());

        // Avec quatre seaux de roi et huit de sortie — où `INPUTS × seaux`
        // et `INPUTS / seaux` se séparent, ce qu'un seul bloc ne voit pas :
        // 2 × (768·4·H + H) + 2 × 8·16·H + 4 × 8 × 593, soit 6 402·H
        // + 18 976. Pour H = 256 : 1 657 888, 1 657 920 bourrés.
        let expected = match HIDDEN {
            128 => 838_464,
            256 => 1_657_920,
            384 => 2_477_376,
            512 => 3_296_832,
            768 => 4_935_744,
            1024 => 6_574_656,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        let bucketed = Arch {
            king_buckets: Some(KING_BUCKETS_4),
            ..DENSE
        };
        assert_eq!(bucketed.file_bytes(), expected);
        let bytes = random_dense_file(bucketed, 12, 300);
        assert_eq!(bytes.len(), expected);
        assert!(Network::from_bytes_with(&bytes, bucketed).is_ok());
    }

    #[test]
    fn un_poids_dense_qui_n_est_pas_un_nombre_est_refuse() {
        let mut bytes = random_dense_file(DENSE, 13, 300);
        let first_float = 2 * (INPUTS * HIDDEN + HIDDEN) + 2 * 8 * 16 * HIDDEN;
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            bytes[first_float..first_float + 4].copy_from_slice(&bad.to_le_bytes());
            let error = Network::from_bytes_with(&bytes, DENSE).err().unwrap();
            assert!(error.contains("dense"), "{error}");
        }
        // Le dernier flottant aussi : la lecture va jusqu'au bout.
        let mut bytes = random_dense_file(DENSE, 13, 300);
        let last_float = DENSE.bytes() - 4;
        bytes[last_float..last_float + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(Network::from_bytes_with(&bytes, DENSE).is_err());
        // Et des couches plus grandes que la pile ne les tient — ou vides :
        // chaque borne, de chaque côté, sur des fichiers à zéro de la bonne
        // taille, que rien d'autre ne refuserait.
        let sized = |l1, l2| {
            let arch = Arch {
                layers: Some(Layers {
                    l1,
                    l2,
                    dual: false,
                }),
                ..DENSE
            };
            Network::from_bytes_with(&vec![0; arch.file_bytes()], arch)
        };
        assert!(sized(MAX_L1, MAX_L2).is_ok(), "les plus grandes admises");
        assert!(sized(1, 1).is_ok(), "les plus petites admises");
        for (l1, l2) in [(MAX_L1 + 1, 32), (16, MAX_L2 + 1), (0, 32), (16, 0)] {
            let error = sized(l1, l2).err().unwrap();
            assert!(error.contains("couches denses"), "{l1} et {l2} : {error}");
        }
    }

    /// Le calcul de référence d'un réseau multicouche : les octets relus sans
    /// [`Network`], les entrées de [`bullet_features`], le graphe de
    /// l'exemple de bullet en `f64` — `CReLU` par `QA`, produit des deux
    /// moitiés, poids `i16` par `QL1`, `SCReLU` ou la double activation. Rend
    /// `sortie × SCALE` tronqué, AVANT la borne.
    fn dense_reference(bytes: &[u8], arch: Arch, board: &Board) -> i64 {
        let layers = arch.layers.unwrap();
        let i16_at =
            |index: usize| f64::from(i16::from_le_bytes([bytes[2 * index], bytes[2 * index + 1]]));
        let l1_at = 2 * (INPUTS * HIDDEN + HIDDEN);
        let f32_base = l1_at + 2 * arch.output_buckets * layers.l1 * HIDDEN;
        let f32_at = |index: usize| {
            let at = f32_base + 4 * index;
            f64::from(f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()))
        };
        let features = bullet_features(board);
        let (mut stm, mut ntm) = (vec![0.0; HIDDEN], vec![0.0; HIDDEN]);
        for unit in 0..HIDDEN {
            stm[unit] = i16_at(INPUTS * HIDDEN + unit);
            ntm[unit] = i16_at(INPUTS * HIDDEN + unit);
            for &(us, them) in &features {
                stm[unit] += i16_at(us * HIDDEN + unit);
                ntm[unit] += i16_at(them * HIDDEN + unit);
            }
        }
        let crelu = |x: f64| x.clamp(0.0, 255.0) / 255.0;
        let half = HIDDEN / 2;
        let mut input = Vec::with_capacity(HIDDEN);
        for side in [&stm, &ntm] {
            for j in 0..half {
                input.push(crelu(side[j]) * crelu(side[j + half]));
            }
        }
        let screlu = |x: f64| x.clamp(0.0, 1.0).powi(2);
        let bucket = arch.output_bucket(board.occupied().len() as usize);
        let (l1, l2) = (layers.l1, layers.l2);
        let b = arch.output_buckets;
        let first: Vec<f64> = (0..l1)
            .map(|o| {
                let row = (bucket * l1 + o) * HIDDEN;
                let dot: f64 = (0..HIDDEN)
                    .map(|j| input[j] * i16_at(l1_at / 2 + row + j))
                    .sum();
                dot / f64::from(QL1) + f32_at(bucket * l1 + o)
            })
            .collect();
        let first: Vec<f64> = if layers.dual {
            let squares = first.iter().map(|&x| (x * x).min(1.0));
            let values = first.iter().map(|&x| x.clamp(0.0, 1.0));
            values.chain(squares).collect()
        } else {
            first.iter().map(|&x| screlu(x)).collect()
        };
        let inputs = first.len();
        let l2w = b * l1;
        let l2b = l2w + b * l2 * inputs;
        let l3w = l2b + b * l2;
        let l3b = l3w + b * l2;
        let second: Vec<f64> = (0..l2)
            .map(|o| {
                let row = l2w + (bucket * l2 + o) * inputs;
                let dot: f64 = (0..inputs).map(|i| first[i] * f32_at(row + i)).sum();
                screlu(dot + f32_at(l2b + bucket * l2 + o))
            })
            .collect();
        let output: f64 = (0..l2)
            .map(|i| second[i] * f32_at(l3w + bucket * l2 + i))
            .sum::<f64>()
            + f32_at(l3b + bucket);
        (output * f64::from(SCALE)) as i64
    }

    #[test]
    fn la_sortie_multicouche_est_celle_du_calcul_de_reference() {
        // La première couche se calcule en entiers exacts, les suivantes en
        // `f32` : la troncature finale peut tomber d'un côté ou de l'autre
        // d'un entier, pas plus loin.
        let bound = i64::from(MATE_THRESHOLD - 1);
        for (seed, hidden) in [(17, 300), (19, 120)] {
            let bytes = random_dense_file(DENSE, seed, hidden);
            let network = Network::from_bytes_with(&bytes, DENSE).unwrap();
            let mut seen = std::collections::HashSet::new();
            for position in positions() {
                let expected = dense_reference(&bytes, DENSE, &position).clamp(-bound, bound);
                let got = i64::from(network.evaluate(&network.refresh(&position), &position));
                assert!(
                    (got - expected).abs() <= 1,
                    "réseau {seed} sur {position} : {got} au lieu de {expected}"
                );
                seen.insert(got);
            }
            // Des évaluations variées : ni toutes nulles, ni toutes bornées.
            assert!(seen.len() > 5, "réseau {seed} : {seen:?}");
        }
    }

    #[test]
    fn une_sortie_multicouche_est_bornee_hors_des_mats() {
        // Le biais final de chaque seau à ±1 000 : la sortie vaut ±400 000
        // et se borne à `MATE_THRESHOLD − 1`, des deux côtés.
        let bound = MATE_THRESHOLD - 1;
        for (bias, expected) in [(1_000.0_f32, bound), (-1_000.0, -bound)] {
            let mut bytes = random_dense_file(DENSE, 31, 300);
            let last_bias = DENSE.bytes() - 4 * DENSE.output_buckets;
            for bucket in 0..DENSE.output_buckets {
                let at = last_bias + 4 * bucket;
                bytes[at..at + 4].copy_from_slice(&bias.to_le_bytes());
            }
            let network = Network::from_bytes_with(&bytes, DENSE).unwrap();
            for position in positions().into_iter().take(20) {
                let got = network.evaluate(&network.refresh(&position), &position);
                assert_eq!(got, expected, "sur {position}");
            }
        }
    }

    #[test]
    fn l_increment_multicouche_egale_le_recalcul() {
        // L'accumulateur ne sait rien des couches denses : la dérivation par
        // coup reste celle de tous les réseaux, et l'évaluation qui la lit
        // retombe sur le recalcul.
        let network = Network::from_bytes_with(&random_dense_file(DENSE, 23, 300), DENSE).unwrap();
        let mut cache = network.refresh_cache();
        let mut checked = 0;
        for (index, position) in positions().into_iter().enumerate() {
            if index % 3 != 0 {
                continue;
            }
            let before = network.refresh(&position);
            for mv in moves_of(&position) {
                let mut after = before;
                network.apply_move(&before, &mut after, &position, mv, &mut cache);
                let mut child = position.clone();
                child.play_unchecked(mv);
                assert_eq!(
                    network.evaluate(&after, &child),
                    network.evaluate(&network.refresh(&child), &child),
                    "{mv} sur {position}"
                );
                checked += 1;
            }
        }
        assert!(checked >= 500, "coups vérifiés : {checked}");
    }

    #[test]
    fn la_largeur_d_une_colonne_est_la_plus_petite_qui_tienne() {
        // Une largeur plus grande rendrait les mêmes sommes, plus lentement :
        // seul ce test la voit.
        for (l1, width) in [
            (1, 8),
            (8, 8),
            (9, 16),
            (16, 16),
            (17, 32),
            (32, 32),
            (33, MAX_L1),
            (MAX_L1, MAX_L1),
        ] {
            assert_eq!(column_width(l1), width, "{l1} sorties");
        }
    }

    /// `arch`, la deuxième couche lisant chaque sortie de la première et son
    /// carré ([`Layers::dual`]).
    fn dual(mut arch: Arch) -> Arch {
        arch.layers.as_mut().unwrap().dual = true;
        arch
    }

    /// Un réseau multicouche tiré, de l'architecture `arch`.
    fn layered(arch: Arch, seed: u64) -> Network {
        Network::from_bytes_with(&random_dense_file(arch, seed, 120), arch).unwrap()
    }

    #[test]
    fn un_reseau_a_double_activation_a_la_taille_calculee_a_la_main() {
        // Comme `un_reseau_multicouche_a_la_taille_que_bullet_ecrit`, une seule
        // sortie, mais la deuxième couche lit 32 entrées : 1 105 flottants —
        // 16 + 32·32 + 32 + 32 + 1 —, soit 4 420 octets. Pour H = 512 :
        // 787 456 + 16 384 + 4 420 = 808 260, 808 320 bourrés.
        let expected = match HIDDEN {
            128 => 205_440,
            256 => 406_400,
            384 => 607_360,
            512 => 808_320,
            768 => 1_210_240,
            1024 => 1_612_160,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        let one = dual(Arch {
            output_buckets: 1,
            ..DENSE
        });
        assert_eq!(one.file_bytes(), expected);
        assert_eq!(random_dense_file(one, 11, 300).len(), expected);
        // Le fichier d'une forme se refuse à l'autre.
        let bytes = random_dense_file(dual(DENSE), 12, 300);
        assert!(Network::from_bytes_with(&bytes, dual(DENSE)).is_ok());
        assert!(Network::from_bytes_with(&bytes, DENSE).is_err());
    }

    #[test]
    fn la_double_activation_rend_chaque_sortie_puis_son_carre() {
        // Une sortie négative s'éteint, mais pas son carré : c'est par lui que
        // l'entraînement la ramène.
        let network = layered(dual(DENSE), 191);
        let dense = network.dense.as_ref().unwrap();
        let mut values = [0f32; MAX_L1];
        values[..6].copy_from_slice(&[-2.0, -0.5, 0.0, 0.5, 1.0, 2.0]);
        let first = dense.activate(&values);
        assert_eq!(first[..6], [0.0, 0.0, 0.0, 0.5, 1.0, 1.0]);
        assert_eq!(first[16..22], [1.0, 0.25, 0.0, 0.25, 1.0, 1.0]);
        assert!(first[32..].iter().all(|&x| x == 0.0));
        // L'autre forme : le carré de la sortie bornée, seul.
        let network = layered(DENSE, 191);
        let first = network.dense.as_ref().unwrap().activate(&values);
        assert_eq!(first[..6], [0.0, 0.0, 0.0, 0.25, 1.0, 1.0]);
        assert!(first[16..].iter().all(|&x| x == 0.0));
        // À la plus grande première couche, les carrés remplissent la seconde
        // moitié jusqu'au bout.
        let widest = dual(Arch {
            layers: Some(Layers {
                l1: MAX_L1,
                l2: 1,
                dual: false,
            }),
            ..DENSE
        });
        let first = layered(widest, 193)
            .dense
            .unwrap()
            .activate(&[-0.5; MAX_L1]);
        assert_eq!(first[..MAX_L1], [0.0; MAX_L1]);
        assert_eq!(first[MAX_L1..], [0.25; MAX_L1]);
    }

    #[test]
    fn un_reseau_a_double_activation_evalue_comme_le_calcul_de_reference() {
        // Les octets relus sans [`Network`], le graphe en `f64`, à la
        // troncature près. Et la deuxième couche par groupes rend sa somme
        // séquentielle au bit près. À huit bits, la forme se confronte à
        // celle-ci dans `un_reseau_a_huit_bits_evalue_comme_en_seize…`.
        let arch = dual(DENSE);
        let bound = i64::from(MATE_THRESHOLD - 1);
        let mut seen = std::collections::HashSet::new();
        for seed in [193, 197] {
            let bytes = random_dense_file(arch, seed, 120);
            let network = Network::from_bytes_with(&bytes, arch).unwrap();
            for position in positions().into_iter().step_by(2) {
                let expected = dense_reference(&bytes, arch, &position).clamp(-bound, bound);
                let accumulators = network.refresh(&position);
                let got = i64::from(network.evaluate(&accumulators, &position));
                assert!(
                    (got - expected).abs() <= 1,
                    "{got} et {expected}, {position}"
                );
                seen.insert(expected);
                let [white, black, ..] = accumulators;
                let dense = network.dense.as_ref().unwrap();
                let sums = dense.first_layer(&activations(&white, &black), 3);
                assert_eq!(
                    dense.hidden_layers(&sums, 3).to_bits(),
                    dense.hidden_layers_sequential(&sums, 3).to_bits()
                );
            }
        }
        assert!(seen.len() > 50, "{} évaluations distinctes", seen.len());
    }

    /// Un réseau multicouche tiré, aux couches `l1` et `l2`, et ses couches
    /// denses.
    fn dense_network(seed: u64, l1: usize, l2: usize, hidden: i16) -> (Arch, Network) {
        let arch = Arch {
            layers: Some(Layers {
                l1,
                l2,
                dual: false,
            }),
            ..DENSE
        };
        let network =
            Network::from_bytes_with(&random_dense_file(arch, seed, hidden), arch).unwrap();
        (arch, network)
    }

    #[test]
    fn le_produit_creux_rend_le_produit_dense_au_bit_pres() {
        // T-0071 : la première couche ne lit que les colonnes des activations
        // non nulles. Sommes entières et sortie flottante doivent retomber
        // sur le produit dense au bit près, sans quoi l'arbre changerait.
        // Une couche de chaque largeur de colonne, à sa borne et entre
        // deux ; chaque seau de sortie, et les deux camps au trait. Les
        // accumulateurs de vraies positions, puis des accumulateurs tirés
        // autour d'un décalage : les réseaux tirés ne rendent que des
        // activations creuses, un décalage positif en rend de pleines.
        let mut rng = Rng(0x7071_c0de);
        let mut drawn = Vec::new();
        for offset in [-150, 0, 150] {
            for _ in 0..30 {
                let mut draw = || Accumulator(std::array::from_fn(|_| offset + rng.spread(200)));
                drawn.push([draw(), draw()]);
            }
        }
        let (mut sparse, mut dense_ones, mut evaluations) = (0, 0, 0);
        for (seed, l1, l2, hidden) in [
            (41, 16, 32, 300),
            (43, 16, 32, 120),
            (47, 5, 7, 300),
            (53, 8, 4, 200),
            (59, 24, 16, 300),
            (61, 33, 8, 300),
            (67, MAX_L1, MAX_L2, 300),
        ] {
            let (arch, network) = dense_network(seed, l1, l2, hidden);
            let layers = network.dense.as_ref().unwrap();
            let refreshed = positions().into_iter().step_by(4).map(|position| {
                let [white, black, ..] = network.refresh(&position);
                [white, black]
            });
            for (sample, accumulators) in refreshed.chain(drawn.iter().copied()).enumerate() {
                let [white, black] = &accumulators;
                for (us, them) in [(white, black), (black, white)] {
                    let activations = activations(us, them);
                    let zeros = activations.iter().filter(|&&a| a == 0).count();
                    sparse += usize::from(zeros > HIDDEN / 2);
                    dense_ones += usize::from(zeros < HIDDEN / 2);
                    evaluations += 1;
                    for bucket in 0..arch.output_buckets {
                        assert_eq!(
                            layers.first_layer(&activations, bucket),
                            layers.first_layer_dense(&activations, bucket),
                            "réseau {seed}, échantillon {sample}, seau {bucket}"
                        );
                        assert_eq!(
                            layers.forward(us, them, bucket).to_bits(),
                            layers.forward_dense(us, them, bucket).to_bits(),
                            "réseau {seed}, échantillon {sample}, seau {bucket}"
                        );
                    }
                }
            }
        }
        // Des activations plutôt creuses ET plutôt pleines : un produit creux
        // qui ne lirait qu'une partie des indices échouerait sur les unes ou
        // les autres.
        assert!(
            sparse > evaluations / 10 && dense_ones > evaluations / 10,
            "creuses {sparse}, pleines {dense_ones}, sur {evaluations}"
        );
    }

    #[test]
    fn la_deuxieme_couche_en_colonnes_rend_la_somme_sequentielle_au_bit_pres() {
        // T-0087 : la deuxième couche se somme pour toutes ses sorties à la
        // fois, chacune dans l'ordre de la somme séquentielle. Le même
        // arrondi au bit près, sans quoi l'arbre d'un réseau à couches
        // changerait. Des groupes de huit sorties pleins et entamés, un
        // seul ou huit, et chaque seau ; des entrées tirées dans [0, 1], dont des zéros et
        // des uns exacts, comme `SCReLU` en rend ; puis la sortie entière,
        // depuis des sommes de première couche tirées autour de ±2.
        let mut rng = Rng(0x7087_f10a);
        let full = i64::from(QA * QA * QL1);
        let (mut checked, mut inside) = (0, 0);
        for (seed, l1, l2) in [
            (71, 16, 32),
            (73, 16, 1),
            (79, 3, 7),
            (83, 8, 8),
            (89, 5, 9),
            (97, 16, 16),
            (101, 24, 17),
            (103, 1, 33),
            (107, MAX_L1, MAX_L2),
        ] {
            let (arch, network) = dense_network(seed, l1, l2, 300);
            let layers = network.dense.as_ref().unwrap();
            for sample in 0..40 {
                let mut first = [0f32; MAX_L1];
                for x in &mut first[..l1] {
                    *x = match rng.next() % 4 {
                        0 => 0.0,
                        1 => 1.0,
                        _ => f32::from(rng.spread(1_000).unsigned_abs()) / 1_000.0,
                    };
                }
                let mut sums = [0i64; MAX_L1];
                for sum in &mut sums[..l1] {
                    *sum = i64::from(rng.spread(i16::MAX)) * full / 16_000;
                }
                for bucket in 0..arch.output_buckets {
                    let got = layers.second_layer(&first, bucket);
                    assert_eq!(
                        got.map(f32::to_bits),
                        layers
                            .second_layer_sequential(&first, bucket)
                            .map(f32::to_bits),
                        "réseau {seed}, échantillon {sample}, seau {bucket}"
                    );
                    assert_eq!(
                        layers.hidden_layers(&sums, bucket).to_bits(),
                        layers.hidden_layers_sequential(&sums, bucket).to_bits(),
                        "réseau {seed}, échantillon {sample}, seau {bucket}"
                    );
                    inside += got[..l2].iter().filter(|&&x| x > 0.0 && x < 1.0).count();
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 9 * 40 * 8);
        // Des sorties hors des deux paliers de `SCReLU` : une somme fausse
        // qui finirait toujours sous zéro ou au-dessus de un passerait.
        assert!(
            inside > checked,
            "sorties strictement entre 0 et 1 : {inside}"
        );
    }

    /// La somme sur huit voies de [`Dense::output`], écrite terme à terme
    /// d'après sa définition : le terme `i` dans la voie `i % 8`, puis les
    /// réductions de moitié en moitié, puis le biais. Les produits se
    /// prennent en `f32`, comme dans le moteur.
    fn eight_lane_sum(inputs: &[f32], weights: &[f32], bias: f32) -> f32 {
        let mut lanes = [0f32; 8];
        for (i, (&x, &w)) in inputs.iter().zip(weights).enumerate() {
            lanes[i % 8] += x * w;
        }
        let quads: [f32; 4] = std::array::from_fn(|v| lanes[v] + lanes[v + 4]);
        let pairs = [quads[0] + quads[2], quads[1] + quads[3]];
        pairs[0] + pairs[1] + bias
    }

    #[test]
    fn la_sortie_sur_huit_voies_suit_son_ordre_et_tient_sa_borne_contre_la_somme_exacte() {
        // T-0087, temps B : la troisième couche se somme sur huit voies, un
        // autre ordre, donc un autre arrondi que la somme séquentielle
        // d'avant, et un autre arbre pour un réseau à couches. Deux choses :
        // - l'ordre lui-même, au bit près, contre sa définition écrite
        //   terme à terme ([`eight_lane_sum`]) : une réécriture qui le
        //   changerait changerait l'arbre sans que rien d'autre ne bronche,
        //   l'empreinte des binaires ne voyant pas les couches denses tant
        //   qu'aucun réseau à couches ne joue ;
        // - sa justesse, contre la somme exacte prise en `f64` — où le
        //   produit de deux `f32` est exact, et où soixante-cinq termes se
        //   somment à 2⁻⁴⁶ près —, sous la borne écrite avant
        //   (J-2026-12-19-E) : 2⁻²⁰ × (|biais| + Σ |xᵢ wᵢ|). Un terme y
        //   subit au plus son produit, huit additions dans sa voie, trois
        //   réductions et le biais : douze arrondis de 2⁻²⁴, sous les seize
        //   de la borne.
        // Les poids se lisent dans les octets du fichier, non dans ceux que
        // le chargeur a rangés : un rangement faux ne se confronte pas à
        // lui-même. Des groupes de huit pleins et entamés, un seul ou huit,
        // chaque seau ; des entrées tirées dans [0, 1], dont des zéros et
        // des uns exacts, comme `SCReLU` en rend.
        let mut rng = Rng(0x7087_b0b0);
        let (mut checked, mut reordered) = (0, 0);
        for (seed, l1, l2) in [
            (109, 16, 32),
            (113, 16, 1),
            (127, 3, 7),
            (131, 8, 8),
            (137, 5, 9),
            (139, 16, 16),
            (149, 24, 17),
            (151, 1, 33),
            (157, MAX_L1, MAX_L2),
        ] {
            let arch = Arch {
                layers: Some(Layers {
                    l1,
                    l2,
                    dual: false,
                }),
                ..DENSE
            };
            let bytes = random_dense_file(arch, seed, 300);
            let network = Network::from_bytes_with(&bytes, arch).unwrap();
            let layers = network.dense.as_ref().unwrap();
            let buckets = arch.output_buckets;
            let f32_at = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
            let weights_at = arch.bytes() - 4 * (buckets * l2 + buckets);
            let bias_at = arch.bytes() - 4 * buckets;
            for sample in 0..40 {
                let mut second = [0f32; MAX_L2];
                for x in &mut second[..l2] {
                    *x = match rng.next() % 4 {
                        0 => 0.0,
                        1 => 1.0,
                        _ => f32::from(rng.spread(1_000).unsigned_abs()) / 1_000.0,
                    };
                }
                for bucket in 0..buckets {
                    let weights: Vec<f32> = (0..l2)
                        .map(|i| f32_at(weights_at + 4 * (bucket * l2 + i)))
                        .collect();
                    let bias = f32_at(bias_at + 4 * bucket);
                    let got = layers.output(&second, bucket);
                    assert_eq!(
                        got.to_bits(),
                        eight_lane_sum(&second[..l2], &weights, bias).to_bits(),
                        "réseau {seed}, échantillon {sample}, seau {bucket}"
                    );
                    let (mut exact, mut magnitude) = (f64::from(bias), f64::from(bias).abs());
                    for (&x, &w) in second[..l2].iter().zip(&weights) {
                        let term = f64::from(x) * f64::from(w);
                        exact += term;
                        magnitude += term.abs();
                    }
                    let error = (f64::from(got) - exact).abs();
                    assert!(
                        error <= magnitude / f64::from(1 << 20),
                        "réseau {seed}, échantillon {sample}, seau {bucket} : {got} pour \
                         {exact}, à {error} sur {magnitude}"
                    );
                    let sequential = second[..l2]
                        .iter()
                        .zip(&weights)
                        .fold(bias, |sum, (&x, &w)| sum + x * w);
                    reordered += usize::from(sequential.to_bits() != got.to_bits());
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 9 * 40 * 8);
        // Des sommes dont l'ordre change l'arrondi : la somme séquentielle
        // d'avant en rend d'autres bits sur une part des cas, et la
        // confrontation à la définition la refuserait. Sans arrondi, tous
        // les ordres rendraient les mêmes bits, et le test ne garderait rien.
        assert!(
            reordered > checked / 10,
            "sorties changées par l'ordre : {reordered} sur {checked}"
        );
    }

    /// Confronte, pour une largeur de colonne `W`, le produit creux en AVX2
    /// au scalaire, au bit près, et rend le nombre de cas comparés.
    #[cfg(target_arch = "x86_64")]
    fn avx2_sparse_matches_scalar<const W: usize>(rng: &mut Rng) -> usize {
        let bound = i16::try_from(MAX_L1_WEIGHT).unwrap();
        let full = QA * QA;
        let available = std::arch::is_x86_feature_detected!("avx2");
        let mut checked = 0;
        // Des nombres d'activations non nulles autour de chaque bord de
        // tranche (`L1_CHUNK` = 32), jusqu'à toutes ; des poids et des
        // activations tirés, puis tous à la borne, de chaque signe : chaque
        // tranche y touche presque `i32::MAX`.
        for count in [0, 1, 7, 31, 32, 33, 64, 65, 200, HIDDEN - 1, HIDDEN] {
            for round in 0..6 {
                let extreme = round >= 4;
                let sign = if round == 5 { -1 } else { 1 };
                let columns: Vec<i16> = (0..HIDDEN * W)
                    .map(|_| {
                        if extreme {
                            sign * bound
                        } else {
                            rng.spread(bound)
                        }
                    })
                    .collect();
                // `count` indices non nuls, dispersés : un tirage sans remise
                // par un mélange de Fisher-Yates.
                let mut order: Vec<usize> = (0..HIDDEN).collect();
                for i in (1..HIDDEN).rev() {
                    order.swap(i, usize::try_from(rng.next() % (i as u64 + 1)).unwrap());
                }
                let mut activations = [0_i32; HIDDEN];
                for &index in &order[..count] {
                    activations[index] = if extreme {
                        full
                    } else {
                        1 + i32::try_from(rng.next() % u64::try_from(full).unwrap()).unwrap()
                    };
                }
                let mut nonzero = [0_u16; HIDDEN];
                let found = nonzero_indices(&activations, &mut nonzero);
                assert_eq!(found, count);
                // Des sommes de départ non nulles : le produit s'y ajoute.
                let start: [i64; MAX_L1] =
                    std::array::from_fn(|_| i64::from(rng.spread(i16::MAX)) << 20);
                let mut scalar = start;
                sparse_product_scalar::<W>(&columns, &activations, &nonzero[..count], &mut scalar);
                let mut vector = start;
                let taken = avx2::sparse_product::<W>(
                    &columns,
                    &activations,
                    &nonzero[..count],
                    &mut vector,
                );
                assert_eq!(taken, available, "largeur {W}");
                if taken {
                    assert_eq!(
                        vector, scalar,
                        "largeur {W}, {count} non nulles, tour {round}"
                    );
                } else {
                    assert_eq!(vector, start, "sans AVX2, rien n'est touché");
                }
                checked += 1;
            }
        }
        checked
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn le_produit_creux_en_avx2_rend_le_scalaire_au_bit_pres() {
        // T-0086 : le produit creux en registres de 256 bits doit rendre les
        // sommes entières du scalaire au bit près, à chaque largeur qu'il
        // prend, sans quoi l'arbre d'un réseau à couches changerait.
        let mut rng = Rng(0x7086_a1b2);
        let checked = avx2_sparse_matches_scalar::<8>(&mut rng)
            + avx2_sparse_matches_scalar::<16>(&mut rng)
            + avx2_sparse_matches_scalar::<32>(&mut rng);
        assert_eq!(checked, 3 * 11 * 6);
    }

    /// Des groupes de poids tirés dans `±bound`, pour un seau.
    #[cfg(target_arch = "x86_64")]
    fn random_groups(rng: &mut Rng, bound: i16) -> Vec<GroupWeights> {
        (0..GROUPS)
            .map(|_| GroupWeights(std::array::from_fn(|_| rng.spread(bound) as i8)))
            .collect()
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn la_couche_a_huit_bits_en_avx2_rend_la_definition() {
        // Les mêmes sommes à l'unité, sinon deux binaires ne chercheraient
        // plus le même arbre. Des accumulateurs ordinaires, puis de toute la
        // plage `i16`, puis saturés partout avec les plus grands poids : là,
        // chaque paire de produits dépasse seize bits, et les deux côtés
        // doivent la borner de même. Sans menaces, puis avec : de grandes
        // valeurs des deux côtés font déborder leur somme, qui sature.
        let available = std::arch::is_x86_feature_detected!("avx2");
        let mut rng = Rng(0x0182);
        let (mut bounded, mut moved) = (0, 0);
        for round in 0..300 {
            let spread = [300, i16::MAX, 40][round % 3];
            let full = round % 10 == 9;
            let mut draw = || {
                Accumulator(std::array::from_fn(|_| {
                    if full { 300 } else { rng.spread(spread) }
                }))
            };
            let drawn = [draw(), draw(), draw(), draw()];
            let [us, them, ours, theirs] = &drawn;
            let groups = if full {
                vec![GroupWeights([if round % 20 == 9 { 127 } else { -127 }; 64]); GROUPS]
            } else {
                random_groups(&mut rng, 127)
            };
            let mut seen = Vec::new();
            for threats in [None, Some([ours, theirs])] {
                let activations = byte_activations([us, them], threats);
                let expected = byte_sums_scalar(&activations, &groups);
                avx2::BYTES.with(|count| count.set(0));
                let got = avx2::byte_sums([us, them], threats, &groups);
                assert_eq!(got.is_some(), available);
                assert_eq!(
                    avx2::BYTES.with(std::cell::Cell::get),
                    usize::from(available)
                );
                if let Some(got) = got {
                    assert_eq!(got, expected, "tour {round}");
                }
                // Bornée, la paire vaut moins que son produit exact.
                let exact = |out: usize| -> i32 {
                    (0..HIDDEN)
                        .map(|u| {
                            let weight = groups[u / GROUP].0[out * GROUP + u % GROUP];
                            i32::from(activations.0[u]) * i32::from(weight)
                        })
                        .sum()
                };
                bounded += usize::from((0..BYTE_OUTPUTS).any(|out| exact(out) != expected[out]));
                seen.push(expected);
            }
            moved += usize::from(seen[0] != seen[1]);
        }
        assert!(bounded >= 60, "des paires bornées sur {bounded} cas de 600");
        assert!(moved >= 200, "des menaces qui pèsent sur {moved} tours");
        // Un nombre de groupes qui n'est pas celui du réseau se refuse.
        let none = Accumulator::default();
        let short = &random_groups(&mut rng, 1)[1..];
        assert!(avx2::byte_sums([&none; 2], None, short).is_none());
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn la_fin_a_huit_bits_en_avx2_rend_la_definition_au_bit_pres() {
        let checked = avx2_tail_matches_scalar::<BYTE_OUTPUTS>(DENSE)
            + avx2_tail_matches_scalar::<{ 2 * BYTE_OUTPUTS }>(dual(DENSE));
        assert_eq!(checked, 800);
        // Les poids d'une forme ne se lisent pas comme ceux de l'autre.
        let network = layered(DENSE, 184).in_bytes();
        let dense = network.dense.as_ref().unwrap();
        let bytes = dense.bytes.as_ref().unwrap();
        assert!(dense.byte_tail::<BYTE_OUTPUTS>(bytes, 0).is_some());
        assert!(dense.byte_tail::<{ 2 * BYTE_OUTPUTS }>(bytes, 0).is_none());
    }

    /// Confronte la fin du passage avant en AVX2 à sa définition, pour un
    /// réseau dont la deuxième couche lit `INPUTS` entrées, et rend le nombre
    /// de sommes comparées.
    #[cfg(target_arch = "x86_64")]
    fn avx2_tail_matches_scalar<const INPUTS: usize>(arch: Arch) -> usize {
        // Les deux couches flottantes en AVX2, au même arrondi que la
        // définition. Des sommes de toutes tailles, pour que chaque sortie
        // tombe sous zéro, entre zéro et un, et au-dessus.
        let available = usize::from(std::arch::is_x86_feature_detected!("avx2"));
        let mut rng = Rng(0x1821);
        let network = layered(arch, 184).in_bytes();
        let dense = network.dense.as_ref().unwrap();
        let bytes = dense.bytes.as_ref().unwrap();
        let mut distinct = std::collections::BTreeSet::new();
        let rounds = 400;
        for round in 0..rounds {
            let bucket = round % arch.output_buckets;
            let size = [2_000, 200_000, 2_000_000][round % 3];
            let sums = std::array::from_fn(|_| i32::from(rng.spread(1_000)) * size / 1_000);
            let expected = dense.byte_tail_scalar(bytes, &sums, bucket);
            avx2::TAILS.with(|count| count.set(0));
            let tail = dense.byte_tail::<INPUTS>(bytes, bucket).unwrap();
            let got = avx2::byte_tail(&sums, &tail);
            assert_eq!(avx2::TAILS.with(std::cell::Cell::get), available);
            assert_eq!(got.is_some(), available == 1);
            if let Some(got) = got {
                assert_eq!(got.to_bits(), expected.to_bits(), "tour {round}");
            }
            distinct.insert(expected.to_bits());
        }
        assert!(
            distinct.len() > 300,
            "{} sorties distinctes",
            distinct.len()
        );
        // Le passage avant entier emploie les deux moitiés vectorielles, avec
        // et sans menaces.
        let accumulator = Accumulator(std::array::from_fn(|_| rng.spread(200)));
        let sides = [&accumulator; 2];
        avx2::TAILS.with(|count| count.set(0));
        avx2::BYTES.with(|count| count.set(0));
        dense.forward(&accumulator, &accumulator, 0);
        dense.forward_with_threats(sides, sides, 0);
        assert_eq!(avx2::TAILS.with(std::cell::Cell::get), 2 * available);
        assert_eq!(avx2::BYTES.with(std::cell::Cell::get), 2 * available);
        // Une autre deuxième couche passe par la définition.
        let mut narrow = arch;
        narrow.layers.as_mut().unwrap().l2 = 8;
        let other = layered(narrow, 185).in_bytes().dense.unwrap();
        let bytes = other.bytes.as_ref().unwrap();
        assert!(other.byte_tail::<INPUTS>(bytes, 0).is_none());
        assert!(other.forward(&accumulator, &accumulator, 0).is_finite());
        rounds
    }

    #[test]
    fn une_activation_sur_un_octet_est_l_arrondi_de_la_grande() {
        // 255 × 255 / 256 = 254,004 ; 128 est la première à compter ; une
        // moitié négative ou une activation au-delà de `QA` se bornent.
        const HALF: usize = HIDDEN / 2;
        let none = Accumulator::default();
        let (mut us, mut threats) = (none, none);
        for (unit, (low, high)) in [
            (255, 255),
            (300, 300),
            (127, 1),
            (128, 1),
            (-5, 200),
            (200, -5),
            (16, 24),
        ]
        .into_iter()
        .enumerate()
        {
            us.0[unit] = low;
            us.0[unit + HALF] = high;
        }
        let bytes = byte_activations([&us, &none], None);
        assert_eq!(bytes.0[..8], [254, 254, 0, 1, 0, 0, 2, 0]);
        // Le camp au trait d'abord.
        let bytes = byte_activations([&none, &us], None);
        assert_eq!(bytes.0[HALF..][..4], [254, 254, 0, 1]);
        assert_eq!(bytes.0[..4], [0; 4]);
        // Les menaces de chaque camp s'ajoutent à ses pièces avant la borne :
        // −255 en éteint une, +240 porte les deux moitiés d'une autre au-delà.
        threats.0[0] = -255;
        threats.0[6] = 240;
        threats.0[6 + HALF] = 240;
        let bytes = byte_activations([&us, &us], Some([&threats, &none]));
        assert_eq!(bytes.0[..8], [0, 254, 0, 1, 0, 0, 254, 0]);
        assert_eq!(bytes.0[HALF..][..8], [254, 254, 0, 1, 0, 0, 2, 0]);
    }

    #[test]
    fn les_poids_reduits_rendent_la_couche_a_leur_arrondi_pres() {
        // Chaque sortie prend l'échelle de son plus grand poids, qui devient
        // 127 ; ramenée par son échelle, la somme retombe sur le produit en
        // `i16`, à l'arrondi des poids et des activations près.
        let (arch, network) = dense_network(182, BYTE_OUTPUTS, 32, 120);
        assert!(network.dense.as_ref().unwrap().bytes.is_none());
        let dense = network.in_bytes().dense.unwrap();
        let bytes = dense.bytes.as_ref().unwrap();
        let mut rng = Rng(0x1820);
        for bucket in 0..arch.output_buckets {
            let groups = &bytes.groups[bucket * GROUPS..(bucket + 1) * GROUPS];
            for out in 0..BYTE_OUTPUTS {
                let row = &dense.l1_weights[(bucket * BYTE_OUTPUTS + out) * HIDDEN..][..HIDDEN];
                let largest = row.iter().map(|w| w.abs()).max().unwrap();
                for (unit, &weight) in row.iter().enumerate() {
                    let reduced = groups[unit / GROUP].0[out * GROUP + unit % GROUP];
                    let expected = f64::from(weight) * 127.0 / f64::from(largest);
                    assert!((f64::from(reduced) - expected).abs() <= 0.5 + 1e-4);
                }
            }
            for _ in 0..20 {
                let mut draw = || Accumulator(std::array::from_fn(|_| rng.spread(150)));
                let (us, them) = (draw(), draw());
                let wide = activations(&us, &them);
                let exact = dense.first_layer(&wide, bucket);
                let sums = bytes.sums([&us, &them], None, bucket);
                // Au pire : un demi-poids par activation, et une demi-unité
                // d'activation par poids d'au plus 2.
                let total: i32 = wide.iter().sum();
                let worst = f64::from(total) / f64::from(QA * QA) / 127.0
                    + 2.0 * HIDDEN as f64 * 128.0 / f64::from(QA * QA);
                for out in 0..BYTE_OUTPUTS {
                    let got = f64::from(sums[out] as f32 * bytes.scales[bucket][out]);
                    let want = exact[out] as f64 / f64::from(L1_SCALE);
                    assert!(
                        (got - want).abs() <= worst,
                        "{got} contre {want}, borne {worst}"
                    );
                }
            }
        }
        // Une largeur que l'octet ne sait pas faire garde le produit en `i16`,
        // et un réseau sans couches n'en a pas à réduire.
        let (_, narrow) = dense_network(183, 8, 32, 120);
        assert!(narrow.in_bytes().dense.unwrap().bytes.is_none());
        let plain = plain(&random_values_with(PLAIN, 7, 300, 20)).unwrap();
        assert!(plain.in_bytes().dense.is_none());
    }

    #[test]
    fn une_sortie_dont_tous_les_poids_sont_nuls_se_reduit_a_zero() {
        // n10r16h512l en a quarante-sept sur cent vingt-huit : leur échelle
        // reste finie, et la sortie ne vaut que son biais.
        let mut bytes = random_dense_file(DENSE, 186, 120);
        let l1_at = 2 * (INPUTS * HIDDEN + HIDDEN);
        bytes[l1_at..l1_at + 2 * HIDDEN].fill(0);
        let network = Network::from_bytes_with(&bytes, DENSE).unwrap().in_bytes();
        let layer = network.dense.unwrap().bytes.unwrap();
        assert!(layer.scales[0].iter().all(|scale| scale.is_finite()));
        let top = Accumulator([QA_I16; HIDDEN]);
        let sums = layer.sums([&top; 2], None, 0);
        assert_eq!(sums[0], 0);
        assert!(sums[1..].iter().any(|&sum| sum != 0));
    }

    #[test]
    fn un_reseau_a_huit_bits_evalue_comme_en_seize_avec_et_sans_menaces() {
        // Le même réseau, ses deux premières couches : ce qui les sépare est
        // l'arrondi des poids et des activations, quelques centièmes quand
        // l'évaluation en vaut des centaines. Et la dérivation coup par coup,
        // qui ne sait rien des couches, donne à celle à huit bits la même
        // évaluation que le recalcul.
        for arch in [DENSE, layered_threats(), dual(layered_threats())] {
            let bytes = random_file_with(arch, 187, 60, 900);
            let wide = Network::from_bytes_with(&bytes, arch).unwrap();
            let narrow = Network::from_bytes_with(&bytes, arch).unwrap().in_bytes();
            let mut cache = narrow.refresh_cache();
            let (mut gaps, mut sizes) = (Vec::new(), Vec::new());
            for position in positions().into_iter().step_by(5) {
                let before = narrow.refresh(&position);
                let value = narrow.evaluate(&before, &position);
                gaps.push((value - wide.evaluate(&wide.refresh(&position), &position)).abs());
                sizes.push(value.abs());
                for mv in moves_of(&position).into_iter().take(6) {
                    let mut after = before;
                    narrow.apply_move(&before, &mut after, &position, mv, &mut cache);
                    let mut child = position.clone();
                    child.play_unchecked(mv);
                    assert_eq!(
                        narrow.evaluate(&after, &child),
                        narrow.evaluate(&narrow.refresh(&child), &child),
                        "{mv} sur {position}"
                    );
                }
            }
            gaps.sort_unstable();
            sizes.sort_unstable();
            let (gap, size) = (gaps[gaps.len() / 2], sizes[sizes.len() / 2]);
            assert!(
                size > 20 * gap.max(1),
                "écart médian {gap} pour {size}, menaces {}",
                arch.threats
            );
            assert!(gaps[gaps.len() - 1] > 0, "les deux couches diffèrent");
        }
    }

    /// [`DENSE`], et ses menaces.
    fn layered_threats() -> Arch {
        Arch {
            threats: true,
            ..DENSE
        }
    }

    #[test]
    fn un_reseau_a_couches_et_a_menaces_lit_la_somme_des_deux_accumulateurs() {
        // À huit bits comme en `i16`, la première couche ne voit que la somme
        // de l'accumulateur des pièces et de celui des menaces.
        let arch = layered_threats();
        let bytes = random_file_with(arch, 188, 60, 900);
        let wide = Network::from_bytes_with(&bytes, arch).unwrap();
        let narrow = Network::from_bytes_with(&bytes, arch).unwrap().in_bytes();
        let mut moved = 0;
        for network in [&wide, &narrow] {
            let dense = network.dense.as_ref().unwrap();
            for position in positions().into_iter().step_by(7) {
                let [white, black, white_threats, black_threats] = network.refresh(&position);
                let (pieces, threats) = ([&white, &black], [&white_threats, &black_threats]);
                let sums = [0, 1].map(|side| pieces[side].with_threats(threats[side]));
                for bucket in 0..arch.output_buckets {
                    let got = dense.forward_with_threats(pieces, threats, bucket);
                    let expected = dense.forward(&sums[0], &sums[1], bucket);
                    assert_eq!(got.to_bits(), expected.to_bits(), "seau {bucket}");
                    let without = dense.forward(&white, &black, bucket);
                    moved += usize::from(got.to_bits() != without.to_bits());
                }
            }
        }
        assert!(moved > 300, "les menaces pèsent sur {moved} sorties");
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn le_produit_creux_passe_par_avx2_quand_il_est_la() {
        // Les deux chemins rendent les mêmes entiers : seul le compte des
        // passages dit lequel a servi. Les largeurs de 8, 16 et 32 poids
        // passent par AVX2 quand il est là ; celle de `MAX_L1` reste au
        // scalaire, sans rien toucher.
        let available = std::arch::is_x86_feature_detected!("avx2");
        let activations: [i32; HIDDEN] = std::array::from_fn(|i| i32::from(i % 3 == 0) * 7);
        let mut nonzero = [0_u16; HIDDEN];
        let count = nonzero_indices(&activations, &mut nonzero);
        let columns = vec![-5_i16; HIDDEN * MAX_L1];
        avx2::SPARSE.with(|passes| passes.set(0));
        let mut sums = [0_i64; MAX_L1];
        sparse_product::<16>(&columns, &activations, &nonzero[..count], &mut sums);
        let expected = -35 * i64::try_from(count).unwrap();
        assert!(sums[..16].iter().all(|&s| s == expected), "{sums:?}");
        assert!(sums[16..].iter().all(|&s| s == 0), "{sums:?}");
        assert_eq!(
            avx2::SPARSE.with(std::cell::Cell::get),
            usize::from(available)
        );
        let mut wide = [0_i64; MAX_L1];
        assert!(!avx2::sparse_product::<MAX_L1>(
            &columns,
            &activations,
            &nonzero[..count],
            &mut wide
        ));
        assert_eq!(wide, [0; MAX_L1]);
        sparse_product::<MAX_L1>(&columns, &activations, &nonzero[..count], &mut wide);
        assert!(wide.iter().all(|&s| s == expected), "{wide:?}");
        assert_eq!(
            avx2::SPARSE.with(std::cell::Cell::get),
            usize::from(available)
        );
        // Un réseau à couches de seize sorties y passe à chaque évaluation.
        let (arch, network) = dense_network(73, 16, 32, 300);
        let layers = network.dense.as_ref().unwrap();
        let [white, black, ..] = network.refresh(&positions()[0]);
        avx2::SPARSE.with(|passes| passes.set(0));
        for bucket in 0..arch.output_buckets {
            layers.forward(&white, &black, bucket);
        }
        assert_eq!(
            avx2::SPARSE.with(std::cell::Cell::get),
            usize::from(available) * arch.output_buckets
        );
    }

    #[test]
    fn le_produit_creux_lit_chaque_colonne_et_tient_les_extremes() {
        const HALF: usize = HIDDEN / 2;
        let full = QA * QA;
        let (arch, network) = dense_network(71, 16, 32, 300);
        let layers = network.dense.as_ref().unwrap();
        // Une seule activation non nulle, à chaque indice et dans chaque
        // seau, la plus haute ou la plus basse : chaque somme vaut alors
        // l'activation fois le poids de sa colonne, lu à la main dans le
        // format de bullet.
        for index in 0..HIDDEN {
            let value = if index % 2 == 0 { QA_I16 } else { 1 };
            let mut sides = [Accumulator([0; HIDDEN]); 2];
            let unit = index % HALF;
            sides[index / HALF].0[unit] = value;
            sides[index / HALF].0[unit + HALF] = value;
            let activations = activations(&sides[0], &sides[1]);
            assert_eq!(activations.iter().filter(|&&a| a != 0).count(), 1);
            let activation = i32::from(value) * i32::from(value);
            for bucket in 0..arch.output_buckets {
                let sums = layers.first_layer(&activations, bucket);
                for (out, &sum) in sums[..16].iter().enumerate() {
                    let weight = layers.l1_weights[(bucket * 16 + out) * HIDDEN + index];
                    let expected = i64::from(activation * i32::from(weight));
                    assert_eq!(sum, expected, "{index}, seau {bucket}");
                }
                assert!(sums[16..].iter().all(|&s| s == 0), "le bourrage reste nul");
            }
        }
        // Aucune activation : des sommes nulles, et la sortie des seuls
        // biais, celle du produit dense.
        let zero = Accumulator([0; HIDDEN]);
        assert_eq!(
            layers.first_layer(&activations(&zero, &zero), 3),
            [0; MAX_L1]
        );
        assert_eq!(
            layers.forward(&zero, &zero, 3).to_bits(),
            layers.forward_dense(&zero, &zero, 3).to_bits()
        );
        // Toutes les activations au plus haut, tous les poids à la borne
        // admise, −1 024 puis +1 024 : chaque somme vaut ±512 × 65 025
        // × 1 024, hors d'un `i32`, et chaque tranche de `L1_CHUNK` termes
        // y touche presque. Les tranches la tiennent ; en debug, un
        // débordement du scalaire paniquerait, et celui du chemin AVX2, qui
        // enveloppe sans paniquer, rendrait d'autres sommes que les
        // attendues.
        let top = Accumulator([QA_I16; HIDDEN]);
        let bound = i16::try_from(MAX_L1_WEIGHT).unwrap();
        for weight in [-bound, bound] {
            let mut bytes = random_dense_file(arch, 73, 300);
            let l1_at = 2 * (INPUTS * HIDDEN + HIDDEN);
            for pair in bytes[l1_at..l1_at + 2 * arch.output_buckets * 16 * HIDDEN].chunks_mut(2) {
                pair.copy_from_slice(&weight.to_le_bytes());
            }
            let network = Network::from_bytes_with(&bytes, arch).unwrap();
            let layers = network.dense.as_ref().unwrap();
            let activations = activations(&top, &top);
            let expected = HIDDEN as i64 * i64::from(full) * i64::from(weight);
            assert!(expected.abs() > i64::from(i32::MAX));
            for bucket in 0..arch.output_buckets {
                let sums = layers.first_layer(&activations, bucket);
                assert!(
                    sums[..16].iter().all(|&s| s == expected),
                    "seau {bucket} : {sums:?}"
                );
                assert_eq!(sums, layers.first_layer_dense(&activations, bucket));
            }
        }
    }

    #[test]
    fn un_poids_de_premiere_couche_au_dela_de_la_borne_est_refuse() {
        // ADR-0048 : un poids de la première couche dense au-delà de
        // `2 × QL1` pourrait faire déborder une tranche de `L1_CHUNK`
        // termes ; refusé au chargement, au premier poids comme au dernier,
        // quand la borne elle-même passe.
        let l1_at = 2 * (INPUTS * HIDDEN + HIDDEN);
        let last = l1_at + 2 * (DENSE.output_buckets * 16 * HIDDEN - 1);
        let bound = i16::try_from(MAX_L1_WEIGHT).unwrap();
        // La borne en chiffres, et non par sa seule constante : plus basse, elle
        // refuserait un réseau bien entraîné. Le seul qui l'approche a 512
        // unités, et un binaire d'une autre largeur ne le lit pas.
        assert_eq!(bound, 1_024);
        for at in [l1_at, last] {
            for (weight, admitted) in [
                (bound, true),
                (-bound, true),
                (bound + 1, false),
                (-bound - 1, false),
                (i16::MIN, false),
                (i16::MAX, false),
            ] {
                let mut bytes = random_dense_file(DENSE, 79, 300);
                bytes[at..at + 2].copy_from_slice(&weight.to_le_bytes());
                match Network::from_bytes_with(&bytes, DENSE) {
                    Ok(_) => assert!(admitted, "{weight} à l'octet {at} admis"),
                    Err(error) => {
                        assert!(!admitted, "{weight} à l'octet {at} refusé : {error}");
                        assert!(error.contains("première couche dense"), "{error}");
                    }
                }
            }
        }
    }

    #[test]
    fn un_reseau_aleatoire_a_couches_se_charge_et_evalue_quelques_centaines() {
        // La branche à couches de `random_file_with`, que les tests
        // n'empruntent qu'avec un binaire à couches (T-0085) : le fichier a la
        // taille de l'architecture, le chargeur l'admet, et la sortie reste
        // sous `(l2 + 1) × output / 1000 × SCALE`, sans être nulle partout.
        const C5: Arch = Arch {
            king_buckets: Some(KING_BUCKETS_16),
            output_buckets: 8,
            threats: false,
            layers: Some(Layers {
                l1: 16,
                l2: 32,
                dual: false,
            }),
        };
        let bytes = random_file_with(C5, 3, 40, 20);
        assert_eq!(bytes.len(), C5.file_bytes());
        let network = Network::from_bytes_with(&bytes, C5).unwrap();
        let bound = (32 + 1) * 20 * SCALE / 1_000;
        let mut nonzero = 0;
        for fen in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "4k3/8/8/2K5/8/8/8/R7 w - - 0 1",
        ] {
            let board: Board = fen.parse().unwrap();
            let eval = network.evaluate(&network.refresh(&board), &board);
            assert!(eval.abs() <= bound, "{fen} : {eval} au-delà de {bound}");
            nonzero += usize::from(eval != 0);
        }
        assert!(
            nonzero > 0,
            "un réseau aléatoire à couches qui rend zéro partout"
        );
    }

    #[test]
    fn un_fichier_d_une_autre_taille_est_refuse() {
        let bytes = random_file(7, 300, 127);
        assert!(Network::from_bytes(&bytes[..FILE_BYTES - 64]).is_err());
        assert!(Network::from_bytes(&bytes[..FILE_BYTES - 2]).is_err());
        let mut longer = bytes.clone();
        longer.extend_from_slice(&[0; 64]);
        assert!(Network::from_bytes(&longer).is_err());
        assert!(Network::from_bytes(&[]).is_err());
    }

    #[test]
    fn un_accumulateur_qui_pourrait_deborder_est_refuse() {
        // L'unité 5 : un biais de 767 et 32 poids de 1 000 atteignent tout
        // juste `i16::MAX` — admis. Un de plus au biais ne l'est plus.
        let limit = |bias: i16| {
            let mut values = vec![0; PLAIN.values()];
            values[BIAS_AT + 5] = bias;
            for input in 0..32 {
                values[input * 7 * HIDDEN + 5] = if input % 2 == 0 { 1_000 } else { -1_000 };
            }
            plain(&values)
        };
        assert!(limit(767).is_ok(), "32 767 tient dans un i16");
        assert!(limit(-767).is_ok(), "le signe du biais ne compte pas");
        assert!(limit(768).is_err(), "32 768 n'y tient pas");
        assert!(limit(-768).is_err());

        // Seuls les 32 plus grands comptent : un 33ᵉ poids ne rend pas
        // refusable un réseau qui ne peut jamais l'additionner aux 32 autres.
        let mut values = vec![0; PLAIN.values()];
        for input in 0..33 {
            values[input * HIDDEN] = 1_000;
        }
        values[BIAS_AT] = 767;
        assert!(plain(&values).is_ok());
    }

    #[test]
    fn un_poids_de_sortie_dont_le_produit_sortirait_de_seize_bits_est_refuse() {
        // 255 × 128 = 32 640 tient dans un i16, 255 × 129 = 32 895 non — dans
        // les deux signes, et quelle que soit la place du poids.
        let avec = |index: usize, weight: i16| {
            let mut values = vec![0; PLAIN.values()];
            values[OUTPUT_AT + index] = weight;
            plain(&values)
        };
        for index in [0, HIDDEN, 2 * HIDDEN - 1] {
            assert!(avec(index, 128).is_ok(), "128 est admis, place {index}");
            assert!(avec(index, -128).is_ok(), "−128 est admis, place {index}");
            assert!(avec(index, 129).is_err(), "129 ne l'est pas, place {index}");
            assert!(
                avec(index, -129).is_err(),
                "−129 ne l'est pas, place {index}"
            );
        }
    }

    #[test]
    fn le_produit_scalaire_suit_sa_definition() {
        // La forme vectorisable `(c · w) · c` contre la définition `c² · w`,
        // en i64 : des accumulateurs sur toute la plage d'un i16 — négatifs,
        // dans [0, QA], au-delà —, des poids sur toute la plage admise, et les
        // deux extrêmes où chaque terme vaut ±QA² × 128.
        let definition = |accumulator: &Accumulator, weights: &[i16]| -> i64 {
            accumulator
                .0
                .iter()
                .zip(weights)
                .map(|(&value, &weight)| {
                    let clipped = i64::from(value).clamp(0, i64::from(QA));
                    clipped * clipped * i64::from(weight)
                })
                .sum()
        };
        let mut rng = Rng(0x5eed_0016);
        let bound = i16::try_from(MAX_OUTPUT_WEIGHT).unwrap();
        let mut cases: Vec<(Accumulator, Vec<i16>)> = (0..2_000)
            .map(|_| {
                let mut accumulator = Accumulator::default();
                for value in &mut accumulator.0 {
                    *value = rng.spread(i16::MAX);
                }
                let weights = (0..HIDDEN).map(|_| rng.spread(bound)).collect();
                (accumulator, weights)
            })
            .collect();
        for sign in [1, -1] {
            cases.push((Accumulator([i16::MAX; HIDDEN]), vec![sign * bound; HIDDEN]));
        }
        for (accumulator, weights) in &cases {
            assert_eq!(
                dot(&accumulator.0, weights),
                definition(accumulator, weights)
            );
        }
    }

    #[test]
    fn le_produit_scalaire_ne_deborde_a_aucune_largeur() {
        // Plus de deux tranches au pire : 1 000 termes de ±QA² × 128 font
        // ±8,3 milliards, bien au-delà d'un i32. Sommé d'un bloc en i32, le
        // produit paniquerait ici en debug et serait faux en release ; par
        // tranches, il est exact — la largeur n'est plus bornée par lui
        // (n° 17, étape 1).
        let bound = i16::try_from(MAX_OUTPUT_WEIGHT).unwrap();
        let values = vec![i16::MAX; 1_000];
        for sign in [1, -1] {
            let weights = vec![sign * bound; 1_000];
            let expected = i64::from(sign) * 1_000 * i64::from(QA * QA) * i64::from(bound);
            assert_eq!(dot(&values, &weights), expected);
        }
        // Une tranche partielle compte comme les autres : 300 termes, une
        // tranche pleine et une de 44.
        let weights: Vec<i16> = (0..300)
            .map(|i| if i < 256 { bound } else { -bound })
            .collect();
        let expected = (256 - 44) * i64::from(QA * QA) * i64::from(bound);
        assert_eq!(dot(&values[..300], &weights), expected);
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn le_produit_avx2_est_le_produit_scalaire() {
        // Au bit près, sur toutes les longueurs qui mêlent registres pleins,
        // reste scalaire et tranches : vide, moins d'un registre, un registre
        // et un terme, une tranche pleine, une tranche et un reste de 44, et
        // quatre tranches dont la dernière partielle ; les entrées dans toute
        // la plage d'un `i16` — négatives, nulles, au-delà de `QA` —, les
        // poids aux bornes admises. Sans AVX2, rien à confronter.
        if !std::arch::is_x86_feature_detected!("avx2") {
            eprintln!("pas d'AVX2 sur ce processeur : confrontation sautée");
            return;
        }
        let bound = i16::try_from(MAX_OUTPUT_WEIGHT).unwrap();
        let mut rng = Rng(0x5eed_a5a2);
        let mut checked = 0;
        for len in [0, 1, 15, 16, 17, 255, 256, 257, 300, 1_000] {
            for round in 0..20 {
                let values: Vec<i16> = (0..len)
                    .map(|_| match round % 3 {
                        0 => rng.spread(i16::MAX),
                        1 => rng.spread(2 * QA_I16),
                        _ => i16::MAX,
                    })
                    .collect();
                let weights: Vec<i16> = (0..len)
                    .map(|_| {
                        if round % 3 == 2 {
                            bound
                        } else {
                            rng.spread(bound)
                        }
                    })
                    .collect();
                assert_eq!(
                    avx2::dot(&values, &weights),
                    Some(dot_scalar(&values, &weights)),
                    "longueur {len}, tour {round}"
                );
                checked += 1;
            }
        }
        // Deux tranches de longueurs différentes : la plus courte décide,
        // comme pour le calcul scalaire.
        let values = vec![QA_I16; 40];
        let weights = vec![bound; 33];
        assert_eq!(
            avx2::dot(&values, &weights),
            Some(dot_scalar(&values, &weights))
        );
        assert_eq!(checked, 200);
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn le_produit_scalaire_passe_par_avx2_quand_il_est_la() {
        // Le chemin AVX2 et le scalaire rendent les mêmes entiers : seul le
        // compte des passages dit lequel a servi.
        avx2::DOTS.with(|count| count.set(0));
        avx2::TAIL.with(|count| count.set(0));
        let values = vec![100_i16; HIDDEN];
        let weights = vec![-3_i16; HIDDEN];
        assert_eq!(dot(&values, &weights), dot_scalar(&values, &weights));
        let available = std::arch::is_x86_feature_detected!("avx2");
        assert_eq!(
            avx2::DOTS.with(std::cell::Cell::get),
            usize::from(available)
        );
        // Chaque registre plein passe par AVX2 : une couche entière ne laisse
        // rien au reste, 300 termes en laissent 12 — 256, puis 2 × 16 + 12.
        assert_eq!(avx2::TAIL.with(std::cell::Cell::get), 0);
        if available {
            let long = vec![1_i16; 300];
            assert_eq!(avx2::dot(&long, &long), Some(300));
            assert_eq!(avx2::TAIL.with(std::cell::Cell::get), 12);
        }
    }

    #[test]
    fn le_pire_reseau_admis_ne_deborde_pas_et_reste_hors_des_mats() {
        // Tout sature : chaque unité à 1 000 avant activation, donc à `QA²`
        // après, et les poids de sortie au plus que la borne admet. En debug,
        // un débordement paniquerait ici — c'est ce que la borne garantit.
        for sign in [1, -1] {
            let network = network_with(|values| {
                for unit in 0..HIDDEN {
                    values[BIAS_AT + unit] = 1_000;
                }
                for index in 0..2 * HIDDEN {
                    values[OUTPUT_AT + index] = sign * i16::try_from(MAX_OUTPUT_WEIGHT).unwrap();
                }
                values[OUTPUT_BIAS_AT] = sign * i16::MAX;
            });
            let expected = i32::from(sign) * (MATE_THRESHOLD - 1);
            let white = board(FENS[0]);
            let black = board(&FENS[0].replacen(" w ", " b ", 1));
            for position in [white, black] {
                let accumulators = network.refresh(&position);
                assert_eq!(network.evaluate(&accumulators, &position), expected);
            }
        }
    }

    #[test]
    fn un_calcul_a_la_main_retombe_sur_les_troncatures_de_bullet() {
        // Seul le biais de sortie : QA × QB vaut « 1,0 », soit 400 centièmes.
        let biais = network_with(|values| values[OUTPUT_BIAS_AT] = 16_320);
        let start = board(FENS[0]);
        assert_eq!(biais.evaluate(&biais.refresh(&start), &start), 400);

        // Une unité, alimentée par le roi du camp qui la regarde : l'entrée
        // 324 est « mon roi en e1 » pour chaque camp de la position initiale.
        // 255² × w / 255 = 255 × w, puis × 400 / 16 320 : w = 64 donne 400
        // tout rond ; w = 1 donne 6,25, et w = −1 donne −6,25 — tronqués
        // vers ZÉRO par bullet, en 6 et −6. Une division euclidienne rendrait
        // −7.
        for (weight, expected) in [(64, 400), (1, 6), (-1, -6)] {
            let network = network_with(|values| {
                values[324 * HIDDEN] = 255;
                values[OUTPUT_AT] = weight;
            });
            let accumulators = network.refresh(&start);
            assert_eq!(network.evaluate(&accumulators, &start), expected);
            let black: Board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1"
                .parse()
                .unwrap();
            assert_eq!(
                network.evaluate(&network.refresh(&black), &black),
                expected,
                "les Noirs voient leur roi en e1, eux aussi"
            );
        }

        // Au-delà de QA, l'activation plafonne : 300 compte comme 255.
        let sature = network_with(|values| {
            values[324 * HIDDEN] = 300;
            values[OUTPUT_AT] = 64;
        });
        assert_eq!(sature.evaluate(&sature.refresh(&start), &start), 400);
        // Et sous zéro, elle s'annule.
        let negatif = network_with(|values| {
            values[324 * HIDDEN] = -300;
            values[OUTPUT_AT] = 64;
        });
        assert_eq!(negatif.evaluate(&negatif.refresh(&start), &start), 0);
    }

    #[test]
    fn les_indices_suivent_la_convention_de_bullet() {
        // À la main, depuis `Chess768` et `ChessBoard::from_raw`.
        assert_eq!(
            feature(Color::White, Color::White, Piece::King, Square::E1),
            324
        );
        assert_eq!(
            feature(Color::Black, Color::White, Piece::King, Square::E1),
            764
        );
        assert_eq!(
            feature(Color::Black, Color::Black, Piece::King, Square::E8),
            324
        );
        assert_eq!(
            feature(Color::White, Color::Black, Piece::King, Square::E8),
            764
        );
        assert_eq!(
            feature(Color::White, Color::White, Piece::Pawn, Square::A2),
            8
        );
        assert_eq!(
            feature(Color::Black, Color::White, Piece::Pawn, Square::A2),
            432
        );
        assert_eq!(
            feature(Color::White, Color::Black, Piece::Queen, Square::D8),
            699
        );
        assert_eq!(
            feature(Color::Black, Color::Black, Piece::Queen, Square::D8),
            259
        );
    }

    /// Ce que bullet calcule, recopié pas à pas de son source : l'échiquier
    /// retourné quand les Noirs ont le trait (`from_raw`), puis les deux
    /// indices de `Chess768::map_features`. Rend les paires (trait, autre).
    fn bullet_features(board: &Board) -> Vec<(usize, usize)> {
        let black = board.side_to_move() == Color::Black;
        let mut out = Vec::new();
        for color in Color::ALL {
            for piece in Piece::ALL {
                for square in board.colored_pieces(color, piece) {
                    // `swap_bytes` sur un bitboard retourne les rangées ; et
                    // les couleurs s'échangent : le bit 8 marque l'adversaire
                    // du camp au trait.
                    let sq = if black {
                        square as usize ^ 56
                    } else {
                        square as usize
                    };
                    let c = usize::from(color != board.side_to_move());
                    let pc = 64 * piece as usize;
                    let stm = [0, 384][c] + pc + sq;
                    let ntm = [384, 0][c] + pc + (sq ^ 56);
                    out.push((stm, ntm));
                }
            }
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn les_indices_sont_ceux_du_pipeline_de_bullet() {
        for position in positions() {
            let us = position.side_to_move();
            let mut ours = Vec::new();
            for color in Color::ALL {
                for piece in Piece::ALL {
                    for square in position.colored_pieces(color, piece) {
                        ours.push((
                            feature(us, color, piece, square),
                            feature(!us, color, piece, square),
                        ));
                    }
                }
            }
            ours.sort_unstable();
            assert_eq!(ours, bullet_features(&position), "sur {position}");
        }
    }

    /// Ce que le coup fait vraiment à l'échiquier, lu case par case.
    fn true_changes(before: &Board, after: &Board) -> Vec<(bool, usize, usize, usize)> {
        let mut out = Vec::new();
        for square in Square::ALL {
            let b = before.piece_on(square).zip(before.color_on(square));
            let a = after.piece_on(square).zip(after.color_on(square));
            if a == b {
                continue;
            }
            if let Some((piece, color)) = b {
                out.push((false, piece as usize, color as usize, square as usize));
            }
            if let Some((piece, color)) = a {
                out.push((true, piece as usize, color as usize, square as usize));
            }
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn les_changements_d_un_coup_sont_ceux_de_l_echiquier() {
        let (mut castles, mut en_passant, mut promotions, mut checked) = (0, 0, 0, 0);
        for position in positions() {
            for mv in moves_of(&position) {
                let mut buffer = [BLANK; 4];
                let count = changes(&position, mv, &mut buffer);
                let mut derived: Vec<_> = buffer[..count]
                    .iter()
                    .map(|c| {
                        (
                            c.added,
                            c.piece as usize,
                            c.color as usize,
                            c.square as usize,
                        )
                    })
                    .collect();
                derived.sort_unstable();
                let mut after = position.clone();
                after.play_unchecked(mv);
                assert_eq!(
                    derived,
                    true_changes(&position, &after),
                    "{mv} sur {position}"
                );

                let moving = position.piece_on(mv.from).unwrap();
                castles += usize::from(
                    moving == Piece::King && position.colors(position.side_to_move()).has(mv.to),
                );
                en_passant += usize::from(
                    moving == Piece::Pawn
                        && mv.from.file() != mv.to.file()
                        && position.piece_on(mv.to).is_none(),
                );
                promotions += usize::from(mv.promotion.is_some());
                checked += 1;
            }
        }
        // Sans ces comptes, le test pourrait cesser de couvrir ce qu'il
        // annonce sans que rien ne bouge.
        assert!(castles >= 4, "roques couverts : {castles}");
        assert!(
            en_passant >= 4,
            "prises en passant couvertes : {en_passant}"
        );
        assert!(promotions >= 20, "promotions couvertes : {promotions}");
        assert!(checked >= 5_000, "coups vérifiés : {checked}");
    }

    #[test]
    fn l_increment_egale_le_recalcul() {
        let network = random_network(11);
        let mut cache = network.refresh_cache();
        let mut checked = 0;
        for (index, position) in positions().into_iter().enumerate() {
            // Une position sur trois : le recalcul complet est cher en debug,
            // et les coups spéciaux sont déjà comptés par le test précédent.
            if index % 3 != 0 {
                continue;
            }
            let before = network.refresh(&position);
            for mv in moves_of(&position) {
                let mut after = before;
                network.apply_move(&before, &mut after, &position, mv, &mut cache);
                let mut child = position.clone();
                child.play_unchecked(mv);
                assert_eq!(after, network.refresh(&child), "{mv} sur {position}");
                checked += 1;
            }
        }
        assert!(checked >= 1_000, "coups vérifiés : {checked}");
    }

    #[test]
    fn tout_coup_sauf_le_roque_se_met_a_jour_en_un_seul_passage() {
        // Le chemin général rend le même accumulateur, que le test précédent
        // vérifie : seul le compte dit qu'un coup ordinaire ne le prend pas.
        let network = random_network(11);
        let mut cache = network.refresh_cache();
        let (mut quiets, mut captures, mut castles) = (0, 0, 0);
        for position in positions() {
            let before = network.refresh(&position);
            for mv in moves_of(&position) {
                let mut buffer = [BLANK; 4];
                let seen = match changes(&position, mv, &mut buffer) {
                    2 => &mut quiets,
                    3 => &mut captures,
                    _ => &mut castles,
                };
                if *seen >= 50 {
                    continue;
                }
                *seen += 1;
                let castling = position.colors(position.side_to_move()).has(mv.to);
                MERGED.with(|count| count.set(0));
                let mut after = before;
                network.apply_move(&before, &mut after, &position, mv, &mut cache);
                assert_eq!(
                    MERGED.with(std::cell::Cell::get),
                    if castling { 0 } else { 2 },
                    "{mv} sur {position}"
                );
            }
        }
        // Sans eux, un des trois chemins ne serait pas passé.
        assert_eq!((quiets, captures), (50, 50));
        assert!(castles >= 4, "roques couverts : {castles}");
    }

    #[test]
    fn chaque_ligne_de_poids_commence_une_ligne_de_cache() {
        let network = random_network(11);
        for row in &network.feature_weights {
            assert!(row.0.as_ptr().addr().is_multiple_of(64));
        }
        for row in &network.output_weights {
            assert!(row.0.as_ptr().addr().is_multiple_of(64));
        }
        assert_eq!(size_of::<Row<HIDDEN>>(), size_of::<[i16; HIDDEN]>());
    }

    #[test]
    fn le_seau_du_roi_suit_la_disposition_de_bullet() {
        // Les cases lues à la main dans `KING_BUCKETS_10`, dans le repère de
        // chaque camp ; la colonne retournée dès que le roi est sur e à h.
        let cases = [
            (Color::White, Square::A1, 0, 0),
            (Color::White, Square::D1, 3, 0),
            // e1 : le miroir de d1, retourné.
            (Color::White, Square::E1, 3, 7),
            // g1, après le petit roque : le miroir de b1.
            (Color::White, Square::G1, 1, 7),
            // c1, après le grand : pas de miroir.
            (Color::White, Square::C1, 2, 0),
            (Color::White, Square::B2, 4, 0),
            (Color::White, Square::F2, 5, 7),
            (Color::White, Square::H8, 9, 7),
            // Les Noirs se voient blancs : e8 est leur e1, b7 leur b2, a1
            // leur a8.
            (Color::Black, Square::E8, 3, 7),
            (Color::Black, Square::B7, 4, 0),
            (Color::Black, Square::A1, 9, 0),
            (Color::Black, Square::F4, 8, 7),
        ];
        for (perspective, king, bucket, flip) in cases {
            assert_eq!(
                BUCKETED.king_key(perspective, king),
                (bucket * INPUTS, flip),
                "{perspective:?}, roi en {king}"
            );
        }
        // L'entrée retournée : mon roi en e1, vu de lui-même, est 324 sans
        // seaux ; dans le seau 3, colonne retournée — e devient d —, 323.
        assert_eq!(
            BUCKETED.feature(
                Color::White,
                Square::E1,
                Color::White,
                Piece::King,
                Square::E1
            ),
            3 * INPUTS + 323
        );
        // Sans seaux de roi, ni bloc ni retournement.
        let plain = Arch {
            king_buckets: None,
            output_buckets: 1,
            threats: false,
            layers: None,
        };
        for king in Square::ALL {
            assert_eq!(plain.king_key(Color::White, king), (0, 0));
            assert_eq!(plain.king_key(Color::Black, king), (0, 0));
        }
        assert_eq!(BUCKETED.input_buckets(), 10);
        assert_eq!(plain.input_buckets(), 1);
    }

    /// Seize seaux de roi en miroir, huit seaux de sortie : l'architecture de
    /// la séance C4 (B-0020), à la largeur du binaire.
    const SIXTEEN: Arch = Arch {
        king_buckets: Some(KING_BUCKETS_16),
        output_buckets: 8,
        threats: false,
        layers: None,
    };

    #[test]
    fn la_disposition_a_seize_seaux_raffine_celle_a_dix() {
        // Les cases lues à la main dans `KING_BUCKETS_16`, dans le repère de
        // chaque camp ; la colonne retournée dès que le roi est sur e à h.
        let cases = [
            (Color::White, Square::A1, 0, 0),
            (Color::White, Square::D1, 3, 0),
            (Color::White, Square::E1, 3, 7),
            // g1, après le petit roque : le miroir de b1.
            (Color::White, Square::G1, 1, 7),
            // La rangée 2 case par case, que dix seaux prenaient par paires :
            // a2 et b2 s'y séparent, et g2, le miroir de b2, quitte h2.
            (Color::White, Square::A2, 4, 0),
            (Color::White, Square::B2, 5, 0),
            (Color::White, Square::C2, 6, 0),
            (Color::White, Square::D2, 7, 0),
            (Color::White, Square::G2, 5, 7),
            (Color::White, Square::H2, 4, 7),
            // Puis des paires de colonnes : la rangée 3, la 4, les 5 et 6, les
            // 7 et 8.
            (Color::White, Square::A3, 8, 0),
            (Color::White, Square::C3, 9, 0),
            (Color::White, Square::F3, 9, 7),
            (Color::White, Square::D4, 11, 0),
            (Color::White, Square::A5, 12, 0),
            (Color::White, Square::D6, 13, 0),
            (Color::White, Square::H8, 14, 7),
            (Color::White, Square::D7, 15, 0),
            // Les Noirs se voient blancs : e8 est leur e1, g7 leur g2, a1
            // leur a8, f4 leur f5.
            (Color::Black, Square::E8, 3, 7),
            (Color::Black, Square::G7, 5, 7),
            (Color::Black, Square::A1, 14, 0),
            (Color::Black, Square::F4, 13, 7),
        ];
        for (perspective, king, bucket, flip) in cases {
            assert_eq!(
                SIXTEEN.king_key(perspective, king),
                (bucket * INPUTS, flip),
                "{perspective:?}, roi en {king}"
            );
        }
        assert_eq!(SIXTEEN.input_buckets(), 16);

        // Chaque seau sert, et chacun tient dans un seul des dix : le réseau
        // à seize seaux voit tout ce que voyait celui à dix, et plus finement.
        let mut ten_of = [None; 16];
        for (sixteen, ten) in KING_BUCKETS_16.iter().zip(KING_BUCKETS_10) {
            let slot = &mut ten_of[usize::from(*sixteen)];
            assert!(
                slot.is_none_or(|seen| seen == ten),
                "le seau {sixteen} chevauche les seaux {slot:?} et {ten} de la disposition à dix"
            );
            *slot = Some(ten);
        }
        assert!(ten_of.iter().all(Option::is_some), "{ten_of:?}");
    }

    #[test]
    fn un_reseau_a_seize_seaux_a_la_taille_calculee_a_la_main() {
        // 2 × (768 × seaux × H + H + 8 × (2H + 1)), bourré au multiple de 64,
        // retrouvé sur trois fichiers que bullet a écrits — N10r10h512,
        // 7 881 792 octets ; N10r10, 3 940 928 ; N10h512, 3 163 200 —, puis
        // calculé à la main pour seize seaux le 4 déc. 2026, avant que
        // bullet en écrive un : 2 × (768 × 16 × 512 + 512 + 8 × 1 025) =
        // 12 600 336 octets, 12 600 384 bourrés ; à 256 unités, 6 300 176,
        // 6 300 224 bourrés. `tools/seance-c4.sh` attend le premier. À 768
        // unités, pour B-0022, le 25 déc. 2026 : 2 × (768 × 16 × 768 + 768 +
        // 8 × 1 537) = 18 900 496, 18 900 544 bourrés, ce qu'attend
        // `tools/seance-b22.sh`. À 384 unités : 2 × (768 × 16 × 384 + 384 +
        // 8 × 769) = 9 450 256, 9 450 304 bourrés.
        let expected = match HIDDEN {
            256 => 6_300_224,
            384 => 9_450_304,
            512 => 12_600_384,
            768 => 18_900_544,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        assert_eq!(SIXTEEN.file_bytes(), expected);
        let values = random_values_with(SIXTEEN, 37, 150, 127);
        assert_eq!(file_of_any(&values).len(), expected);
        assert!(Network::from_bytes_with(&file_of_any(&values), SIXTEEN).is_ok());
        // Un bloc de soixante-quatre octets de moins, ou le réseau à dix
        // seaux : refusés.
        assert!(Network::from_bytes_with(&file_of_any(&values)[..expected - 64], SIXTEEN).is_err());
        let ten = random_values_with(BUCKETED, 37, 150, 127);
        assert!(Network::from_bytes_with(&file_of_any(&ten), SIXTEEN).is_err());
    }

    #[test]
    fn un_reseau_a_seize_seaux_de_sortie_se_lit_seau_par_seau() {
        // L'architecture du troisième réseau de `tools/seance-b22.sh`
        // (B-0066), à la largeur du binaire. Sa taille, calculée à la main
        // avant que bullet en écrive un : 2 × (768 × 16 × 512 + 512 +
        // 16 × 1 025) = 12 616 736 octets, 12 616 768 bourrés ; à 768 unités,
        // 2 × (768 × 16 × 768 + 768 + 16 × 1 537) = 18 925 088, 18 925 120 ;
        // à 384, 2 × (768 × 16 × 384 + 384 + 16 × 769) = 9 462 560, 9 462 592.
        const OUTPUTS: Arch = Arch {
            output_buckets: 16,
            ..SIXTEEN
        };
        let expected = match HIDDEN {
            384 => 9_462_592,
            512 => 12_616_768,
            768 => 18_925_120,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        assert_eq!(OUTPUTS.file_bytes(), expected);

        // Seuls les biais de sortie diffèrent, 1 632 × (seau + 1), soit
        // 40 centièmes par seau : l'évaluation dit le seau qu'elle a lu.
        let biases_at = INPUTS * 16 * HIDDEN + HIDDEN + 16 * 2 * HIDDEN;
        let mut values = vec![0; OUTPUTS.values()];
        for (bucket, value) in values[biases_at..].iter_mut().enumerate() {
            *value = 1_632 * (i16::try_from(bucket).unwrap() + 1);
        }
        let network = Network::from_bytes_with(&file_of_any(&values), OUTPUTS).unwrap();
        for (fen, bucket) in [
            // Deux, trois, quatre, six, vingt et trente-deux pièces : un seau
            // toutes les deux pièces, `(pièces − 2) / 2`.
            ("8/8/4k3/8/8/4K3/8/8 w - - 0 1", 0),
            ("8/8/4k3/8/4P3/4K3/8/8 w - - 0 1", 0),
            ("8/4p3/4k3/8/4P3/4K3/8/8 b - - 0 1", 1),
            ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", 2),
            ("r1bqk2r/pp3ppp/2n5/8/8/8/PP3PPP/R2QK2R w KQkq - 0 1", 9),
            (FENS[0], 15),
        ] {
            let position = board(fen);
            assert_eq!(
                network.evaluate(&network.refresh(&position), &position),
                40 * (bucket + 1),
                "{fen}"
            );
        }
        // Le réseau à huit sorties, plus petit : refusé.
        let eight = random_values_with(SIXTEEN, 41, 150, 127);
        assert!(Network::from_bytes_with(&file_of_any(&eight), OUTPUTS).is_err());
    }

    #[test]
    fn le_seau_de_sortie_suit_le_nombre_de_pieces() {
        // `MaterialCount` : (pièces − 2) / ⌈32 / seaux⌉.
        let arch = |output_buckets| Arch {
            king_buckets: None,
            output_buckets,
            threats: false,
            layers: None,
        };
        for pieces in 2..=32 {
            assert_eq!(arch(8).output_bucket(pieces), (pieces - 2) / 4);
            assert_eq!(arch(1).output_bucket(pieces), 0);
            // ⌈32 / 3⌉ = 11 : de 2 à 12 pièces le seau 0, de 13 à 23 le 1.
            assert_eq!(arch(3).output_bucket(pieces), (pieces - 2) / 11);
        }
        assert_eq!(arch(8).output_bucket(32), 7);
        assert_eq!(arch(3).output_bucket(13), 1);

        // Et l'évaluation lit le seau de la position : seuls les biais de
        // sortie diffèrent, 1 632 × (seau + 1), soit 40 centièmes par seau.
        let biases_at = INPUTS * BUCKETED.input_buckets() * HIDDEN + HIDDEN + 8 * 2 * HIDDEN;
        let mut values = vec![0; BUCKETED.values()];
        for (bucket, value) in values[biases_at..].iter_mut().enumerate() {
            *value = 1_632 * (i16::try_from(bucket).unwrap() + 1);
        }
        let network = Network::from_bytes_with(&file_of_any(&values), BUCKETED).unwrap();
        for (fen, bucket) in [
            ("8/8/4k3/8/8/4K3/8/8 w - - 0 1", 0),
            ("8/8/4k3/8/8/4K3/8/8 b - - 0 1", 0),
            ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", 1),
            ("r1bqk2r/pp3ppp/2n5/8/8/8/PP3PPP/R2QK2R w KQkq - 0 1", 4),
            (FENS[0], 7),
        ] {
            let position = board(fen);
            assert_eq!(
                network.evaluate(&network.refresh(&position), &position),
                40 * (bucket + 1),
                "{fen}"
            );
        }
    }

    #[test]
    fn l_increment_egale_le_recalcul_avec_des_seaux() {
        // Les seaux de roi de l'exemple de bullet : un coup de roi qui change
        // de seau ou de côté recalcule son camp, les autres se mettent à
        // jour. Chacun des deux chemins doit être pris, et compté des deux
        // côtés : un compteur faux passerait une borne basse seule. Le cache
        // des recalculs sert d'une position à l'autre : chaque bloc y repart
        // de ce qu'une position sans rapport y a laissé.
        let values = random_values_with(BUCKETED, 23, 150, 127);
        let network = Network::from_bytes_with(&file_of_any(&values), BUCKETED).unwrap();
        let mut cache = network.refresh_cache();
        let (mut checked, mut crossings, mut quiet_kings, mut castles) = (0, 0, 0, 0);
        REFRESHES.with(|count| count.set(0));
        for (index, position) in positions().into_iter().enumerate() {
            if index % 3 != 0 {
                continue;
            }
            let us = position.side_to_move();
            let before = network.refresh(&position);
            for mv in moves_of(&position) {
                let mut after = before;
                network.apply_move(&before, &mut after, &position, mv, &mut cache);
                let mut child = position.clone();
                child.play_unchecked(mv);
                assert_eq!(after, network.refresh(&child), "{mv} sur {position}");
                checked += 1;
                if position.piece_on(mv.from) == Some(Piece::King) {
                    castles += usize::from(position.colors(us).has(mv.to));
                    if BUCKETED.king_key(us, position.king(us))
                        == BUCKETED.king_key(us, child.king(us))
                    {
                        quiet_kings += 1;
                    } else {
                        crossings += 1;
                    }
                }
            }
        }
        assert!(
            crossings >= 20 && quiet_kings >= 20 && castles >= 2,
            "franchissements {crossings}, coups de roi sans franchir {quiet_kings}, roques {castles}"
        );
        assert!(
            crossings + quiet_kings <= checked && checked <= 218 * positions().len(),
            "coups vérifiés {checked}"
        );
        // Un recalcul par franchissement, et pas un de plus : les autres coups
        // se mettent à jour, ce qu'aucune comparaison de résultat ne verrait.
        assert_eq!(REFRESHES.with(std::cell::Cell::get), crossings);
    }

    #[test]
    fn l_increment_egale_le_recalcul_sur_des_parties_entieres_a_seize_seaux() {
        // Des parties entières depuis la position initiale, l'accumulateur
        // DÉRIVÉ de coup en coup sans jamais être recalculé, comme la pile de
        // la recherche le dérive, et confronté au recalcul après chaque coup :
        // une faute qui s'accumule ne se voit que sur une chaîne. Les coups
        // que la dérivation rate le plus — roques, prises en passant,
        // promotions (`AGENTS.md`, la pile d'accumulateurs) — et le double pas
        // qui offre une prise en passant sont joués trois fois sur quatre dès
        // qu'ils sont légaux, le reste tiré au hasard seedé ; le cache des
        // recalculs sert d'une partie à l'autre.
        let values = random_values_with(SIXTEEN, 41, 150, 127);
        let network = Network::from_bytes_with(&file_of_any(&values), SIXTEEN).unwrap();
        let mut cache = network.refresh_cache();
        let mut rng = Rng(0x5EA0_0C40_0016_0001);
        let (mut plies, mut crossings, mut castles, mut passants, mut promotions) = (0, 0, 0, 0, 0);
        let mut buckets_seen = [[false; 16]; 2];
        REFRESHES.with(|count| count.set(0));
        for _ in 0..60 {
            let mut position = Board::default();
            let mut accumulators = network.refresh(&position);
            for _ in 0..300 {
                let moves = moves_of(&position);
                if moves.is_empty() || position.halfmove_clock() >= 100 {
                    break;
                }
                let us = position.side_to_move();
                let castle = |mv: &Move| {
                    position.piece_on(mv.from) == Some(Piece::King)
                        && position.colors(us).has(mv.to)
                };
                let passant = |mv: &Move| {
                    position.piece_on(mv.from) == Some(Piece::Pawn)
                        && mv.from.file() != mv.to.file()
                        && position.piece_on(mv.to).is_none()
                };
                // Le double pas qui arrive à côté d'un pion adverse compte aussi :
                // sans lui, le hasard n'ouvre presque jamais de prise en passant.
                let offers = |mv: &Move| {
                    let (from, to) = (mv.from as usize, mv.to as usize);
                    position.piece_on(mv.from) == Some(Piece::Pawn)
                        && (from / 8).abs_diff(to / 8) == 2
                        && position
                            .colored_pieces(!us, Piece::Pawn)
                            .into_iter()
                            .any(|pawn| {
                                let pawn = pawn as usize;
                                pawn / 8 == to / 8 && (pawn % 8).abs_diff(to % 8) == 1
                            })
                };
                let special: Vec<Move> = moves
                    .iter()
                    .copied()
                    .filter(|mv| castle(mv) || passant(mv) || mv.promotion.is_some() || offers(mv))
                    .collect();
                let pool = if special.is_empty() || rng.next().is_multiple_of(4) {
                    &moves
                } else {
                    &special
                };
                let mv = pool[usize::try_from(rng.next() % pool.len() as u64).unwrap()];
                castles += usize::from(castle(&mv));
                passants += usize::from(passant(&mv));
                promotions += usize::from(mv.promotion.is_some());

                let mut after = accumulators;
                network.apply_move(&accumulators, &mut after, &position, mv, &mut cache);
                let mut child = position.clone();
                child.play_unchecked(mv);
                assert_eq!(after, network.refresh(&child), "{mv} sur {position}");
                if SIXTEEN.king_key(us, position.king(us)) != SIXTEEN.king_key(us, child.king(us)) {
                    crossings += 1;
                }
                for (side, color) in Color::ALL.into_iter().enumerate() {
                    let (offset, _) = SIXTEEN.king_key(color, child.king(color));
                    buckets_seen[side][offset / INPUTS] = true;
                }
                accumulators = after;
                position = child;
                plies += 1;
            }
        }
        // Les comptes du 4 déc. 2026 : 16 060 demi-coups, 3 347 franchissements,
        // 30 roques, 73 prises en passant, 142 promotions ; bornés au tiers
        // environ, pour que chaque chemin reste pris.
        assert!(
            plies >= 5_000
                && crossings >= 1_000
                && castles >= 10
                && passants >= 25
                && promotions >= 50,
            "demi-coups {plies}, franchissements {crossings}, roques {castles}, \
             en passant {passants}, promotions {promotions}"
        );
        // Chaque seau visité par chacun des deux rois.
        assert_eq!(buckets_seen, [[true; 16]; 2]);
        // Un recalcul par franchissement, et pas un de plus.
        assert_eq!(REFRESHES.with(std::cell::Cell::get), crossings);
    }

    #[test]
    fn un_reseau_a_menaces_a_la_taille_calculee_a_la_main() {
        // 59 808 lignes de H octets au bout du fichier d'avant, le bourrage
        // refait. Pour H = 256, seize seaux de roi, huit de sortie :
        // 2 × (768·16·H + H + 8·(2H + 1)) = 6 300 176 octets, puis 15 310 848,
        // soit 21 611 024, bourrés à 21 611 072.
        let arch = Arch {
            threats: true,
            ..SIXTEEN
        };
        let expected = match HIDDEN {
            256 => 21_611_072,
            384 => 32_416_576,
            512 => 43_222_080,
            768 => 64_833_088,
            other => panic!("taille à calculer à la main pour {other} unités"),
        };
        assert_eq!(arch.file_bytes(), expected);
        let bytes = with_threat_rows(arch, random_file_with(SIXTEEN, 3, 40, 20), 3, 10);
        assert_eq!(bytes.len(), expected);
        assert!(Network::from_bytes_with(&bytes, arch).is_ok());
        // Le même fichier n'est pas celui du réseau sans menaces, ni l'inverse.
        assert!(Network::from_bytes_with(&bytes, SIXTEEN).is_err());
        let without = &bytes[..SIXTEEN.file_bytes()];
        assert!(Network::from_bytes_with(without, arch).is_err());
    }

    /// Les deux architectures à menaces que les tests éprouvent : la sortie
    /// directe, et les couches denses de l'exemple de bullet.
    fn threatened() -> [Arch; 2] {
        let layers = Some(Layers {
            l1: 16,
            l2: 32,
            dual: false,
        });
        [
            THREATENED,
            Arch {
                layers,
                ..THREATENED
            },
        ]
    }

    #[test]
    fn les_accumulateurs_d_un_reseau_a_menaces_sont_ceux_de_la_definition() {
        // Relus dans le fichier, dans l'ordre où l'entraîneur l'écrit : la
        // somme des lignes de pièces, puis, par menace, la ligne de SON entrée
        // d'entraînement. Ni l'ordre des octets en mémoire, ni les lignes
        // recopiées au chargement n'y paraissent.
        let bytes = random_file_with(THREATENED, 11, 300, 127);
        let tail = &bytes[THREATENED.bytes_before_threats()..];
        let network = Network::from_bytes_with(&bytes, THREATENED).unwrap();
        let mut found = 0;
        for position in positions() {
            let accumulators = network.refresh(&position);
            for perspective in Color::ALL {
                let mut expected = [0i32; HIDDEN];
                let view = View::new(perspective, position.king(perspective));
                threats::active(&Pieces::of(&position), |threat| {
                    let row = &tail[threat.feature(view) * HIDDEN..][..HIDDEN];
                    for (value, &weight) in expected.iter_mut().zip(row) {
                        *value += i32::from(i8::from_le_bytes([weight]));
                    }
                    found += 1;
                });
                let got = accumulators[THREAT_SIDES + perspective as usize].0;
                assert_eq!(got.map(i32::from), expected, "{position}");
            }
        }
        assert!(found > 2_000, "{found} menaces");
    }

    #[test]
    fn l_evaluation_d_un_reseau_a_menaces_lit_la_somme_des_deux_accumulateurs() {
        // Le même réseau sans ses menaces, à qui l'on donne la somme faite à
        // la main, rend la même évaluation : tout ce qui suit l'accumulateur
        // est celui des autres réseaux, que leurs tests éprouvent.
        for arch in threatened() {
            let bytes = random_file_with(arch, 13, 80, 20);
            let network = Network::from_bytes_with(&bytes, arch).unwrap();
            let without = Arch {
                threats: false,
                ..arch
            };
            let mut plain = bytes[..arch.bytes_before_threats()].to_vec();
            plain.resize(without.file_bytes(), 0);
            let plain = Network::from_bytes_with(&plain, without).unwrap();
            let (mut moved, mut inside) = (0, 0);
            for position in positions() {
                let accumulators = network.refresh(&position);
                let mut summed = Accumulators::default();
                for side in 0..THREAT_SIDES {
                    let pairs = accumulators[side]
                        .0
                        .iter()
                        .zip(&accumulators[THREAT_SIDES + side].0);
                    for (sum, (&pieces, &threats)) in summed[side].0.iter_mut().zip(pairs) {
                        *sum = pieces + threats;
                    }
                }
                let got = network.evaluate(&accumulators, &position);
                assert_eq!(got, plain.evaluate(&summed, &position), "{position}");
                moved += usize::from(got != plain.evaluate(&accumulators, &position));
                inside += usize::from(got.abs() < MATE_THRESHOLD - 1);
            }
            assert!(
                moved > 50 && inside > 50,
                "{moved} évaluations déplacées, {inside} non bornées"
            );
        }
    }

    #[test]
    fn la_somme_saturee_des_accumulateurs_s_active_comme_la_somme_exacte() {
        let extremes = [i16::MIN, -30_720, -1, 0, 1, 100, 255, 256, 30_480, i16::MAX];
        for pieces in extremes {
            for threats in extremes {
                let sum =
                    Accumulator([pieces; HIDDEN]).with_threats(&Accumulator([threats; HIDDEN]));
                let exact = (i32::from(pieces) + i32::from(threats)).clamp(0, QA);
                assert!(
                    sum.0
                        .iter()
                        .all(|&value| i32::from(value.clamp(0, QA_I16)) == exact),
                    "{pieces} + {threats}"
                );
            }
        }
    }

    #[test]
    fn le_produit_avec_les_menaces_est_celui_de_la_somme() {
        // La définition : la somme saturée, puis le produit scalaire. Aux
        // extrêmes d'un accumulateur et d'un poids admis compris.
        let mut rng = Rng(0xD07);
        #[cfg(target_arch = "x86_64")]
        avx2::DOTS.with(|count| count.set(0));
        for round in 0..200 {
            let mut draw = |bound: i16| -> [i16; HIDDEN] {
                std::array::from_fn(|_| match round {
                    0 => bound,
                    1 => -bound,
                    _ => rng.spread(bound),
                })
            };
            let bound = if round % 2 == 0 { i16::MAX } else { 300 };
            let (pieces, threats) = (Accumulator(draw(bound)), Accumulator(draw(bound)));
            let weights = draw(i16::try_from(MAX_OUTPUT_WEIGHT).unwrap());
            assert_eq!(
                dot_with_threats(&pieces, &threats, &weights),
                dot_scalar(&pieces.with_threats(&threats).0, &weights)
            );
        }
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            assert_eq!(avx2::DOTS.with(std::cell::Cell::get), 200);
        }
    }

    #[test]
    fn l_increment_d_un_reseau_a_menaces_egale_le_recalcul() {
        // Des parties entières au hasard, l'accumulateur dérivé de coup en
        // coup sans être recalculé, comme la pile de la recherche.
        let network =
            Network::from_bytes_with(&random_file_with(THREATENED, 17, 150, 127), THREATENED)
                .unwrap();
        let mut cache = network.refresh_cache();
        let mut rng = Rng(0x7117);
        let (mut plies, mut crossings, mut whole) = (0, 0, 0);
        THREAT_REFRESHES.with(|count| count.set(0));
        for _ in 0..60 {
            let mut position = Board::default();
            let mut accumulators = network.refresh(&position);
            for _ in 0..200 {
                let moves = moves_of(&position);
                if moves.is_empty() {
                    break;
                }
                let us = position.side_to_move();
                let mv = moves[usize::try_from(rng.next() % moves.len() as u64).unwrap()];
                let mut after = accumulators;
                network.apply_move(&accumulators, &mut after, &position, mv, &mut cache);
                let mut child = position.clone();
                child.play_unchecked(mv);
                assert_eq!(after, network.refresh(&child), "{mv} sur {position}");
                let mut buffer = [BLANK; 4];
                let count = changes(&position, mv, &mut buffer);
                let passant = count == 3 && buffer[1].square != buffer[2].square;
                if count == 4 || passant {
                    whole += 1;
                } else if View::new(us, position.king(us)) != View::new(us, child.king(us)) {
                    crossings += 1;
                }
                accumulators = after;
                position = child;
                plies += 1;
            }
        }
        assert!(
            plies > 5_000 && crossings > 100 && whole > 5,
            "{plies} demi-coups, {crossings} rois d'une aile à l'autre, {whole} roques ou prises en passant"
        );
        // Un camp par roi qui passe d'une aile à l'autre, les deux pour un
        // roque ou une prise en passant, et rien d'autre : recalculer partout
        // rendrait les mêmes accumulateurs.
        assert_eq!(
            THREAT_REFRESHES.with(std::cell::Cell::get),
            crossings + 2 * whole
        );
    }

    #[test]
    fn les_lignes_de_menaces_en_avx2_sont_celles_du_calcul_scalaire() {
        // Les poids aux deux bornes d'un `i8` compris, où deux lignes sommées
        // par paires atteignent −256 ; des comptes pairs et impairs, dont zéro.
        let mut rng = Rng(0xA5A5);
        let table: Vec<ThreatRow> = (0..64)
            .map(|index| {
                ThreatRow(std::array::from_fn(|_| match index {
                    0 | 1 => i8::MIN,
                    2 | 3 => i8::MAX,
                    _ => i8::try_from(rng.spread(127)).unwrap(),
                }))
            })
            .collect();
        #[cfg(target_arch = "x86_64")]
        avx2::THREATS.with(|passes| passes.set(0));
        for removed in 0..6 {
            for added in 0..6 {
                let mut draw = |count: usize| -> Vec<usize> {
                    (0..count)
                        .map(|_| usize::try_from(rng.next() % 64).unwrap())
                        .collect()
                };
                let (removed, added) = match (removed, added) {
                    (2, 2) => (vec![0, 1], vec![2, 3]),
                    (3, 3) => (vec![2, 3, 2], vec![0, 1, 0]),
                    _ => (draw(removed), draw(added)),
                };
                let rows = |indices: &[usize]| -> Vec<&ThreatRow> {
                    indices.iter().map(|&index| &table[index]).collect()
                };
                let (minus, plus) = (rows(&removed), rows(&added));
                let source = Accumulator(std::array::from_fn(|_| rng.spread(i16::MAX)));
                let (mut got, mut expected) = (Accumulator::default(), Accumulator::default());
                apply_threats(&source, &mut got, &minus, &plus);
                apply_threats_scalar(&source, &mut expected, &minus, &plus);
                assert_eq!(got, expected, "−{removed:?} +{added:?}");
            }
        }
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            assert_eq!(avx2::THREATS.with(std::cell::Cell::get), 36);
        }
    }

    #[test]
    fn sans_seaux_un_coup_ne_recalcule_jamais() {
        // L'architecture de N4 : un seul bloc, pas de retournement — aucun
        // coup de roi ne franchit rien.
        let plain = Arch {
            king_buckets: None,
            output_buckets: 1,
            threats: false,
            layers: None,
        };
        let network = Network::from_bytes_with(
            &file_of_any(&random_values_with(plain, 29, 150, 127)),
            plain,
        )
        .unwrap();
        REFRESHES.with(|count| count.set(0));
        let mut cache = network.refresh_cache();
        let mut checked = 0;
        for position in positions().into_iter().step_by(5) {
            let before = network.refresh(&position);
            for mv in moves_of(&position) {
                let mut after = before;
                network.apply_move(&before, &mut after, &position, mv, &mut cache);
                checked += 1;
            }
        }
        assert!(checked >= 500, "coups {checked}");
        assert_eq!(REFRESHES.with(std::cell::Cell::get), 0);
    }

    #[test]
    fn le_cache_ne_recompte_que_les_pieces_qui_ont_change() {
        // Le roi blanc passe de d1 à e1 : il change de côté, donc de bloc, et
        // son camp se recalcule — trois fois, chaque fois repris du cache.
        // Le résultat seul ne distingue pas un cache servi d'un cache ignoré,
        // ni un cache qui retient de travers : le compte des lignes, si.
        let values = random_values_with(BUCKETED, 31, 150, 127);
        let network = Network::from_bytes_with(&file_of_any(&values), BUCKETED).unwrap();
        let mut cache = network.refresh_cache();
        let rows_for = |cache: &mut RefreshCache, fen: &str, uci: &str| {
            let position = board(fen);
            let mv = cozy_chess::util::parse_uci_move(&position, uci).unwrap();
            let before = network.refresh(&position);
            let mut after = before;
            CACHED_ROWS.with(|count| count.set(0));
            network.apply_move(&before, &mut after, &position, mv, cache);
            let mut child = position.clone();
            child.play_unchecked(mv);
            assert_eq!(after, network.refresh(&child), "{fen}");
            CACHED_ROWS.with(std::cell::Cell::get)
        };
        let start = "4k3/pppppppp/8/8/8/8/PPPPPPPP/3K4 w - - 0 1";
        // Neuf, le bloc vaut l'échiquier vide : une ligne par pièce.
        assert_eq!(rows_for(&mut cache, start, "d1e1"), 18);
        // La même position : rien à ajouter ni à retirer.
        assert_eq!(rows_for(&mut cache, start, "d1e1"), 0);
        // Un pion noir de plus avancé, un pion blanc de moins : une ligne
        // retirée et une ajoutée pour le premier, une retirée pour le second.
        assert_eq!(
            rows_for(
                &mut cache,
                "4k3/1ppppppp/p7/8/8/8/1PPPPPPP/3K4 w - - 0 1",
                "d1e1"
            ),
            3
        );

        // La case de chaque bloc, telle que la documente `RefreshCache` :
        // `(camp × seaux + seau) × 2 + retourné`. Une autre disposition qui
        // donne à chaque bloc sa propre case rend les mêmes accumulateurs et
        // les mêmes comptes — permuter les retournés, par exemple — : seule
        // cette lecture la fixe. e1, et e8 vu des Noirs, sont au seau 3 de
        // `KING_BUCKETS_10`, retournés.
        let filled = |cache: &RefreshCache| -> Vec<usize> {
            let empty = [[BitBoard::EMPTY; Piece::NUM]; Color::NUM];
            cache
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.pieces != empty)
                .map(|(slot, _)| slot)
                .collect()
        };
        assert_eq!(filled(&cache), [3 * 2 + 1]);
        let black = "3k4/pppppppp/8/8/8/8/PPPPPPPP/4K3 b - - 0 1";
        assert_eq!(rows_for(&mut cache, black, "d8e8"), 18);
        assert_eq!(filled(&cache), [3 * 2 + 1, (10 + 3) * 2 + 1]);
    }

    /// Le calcul de référence : les octets du fichier relus sans passer par
    /// [`Network`], les entrées de [`bullet_features`], tout en `i64`, et les
    /// étapes de l'inférence de bullet. Rend la sortie AVANT la borne.
    fn reference(bytes: &[u8], board: &Board) -> i64 {
        let value =
            |index: usize| i64::from(i16::from_le_bytes([bytes[2 * index], bytes[2 * index + 1]]));
        let features = bullet_features(board);
        let activate = |x: i64| x.clamp(0, 255) * x.clamp(0, 255);
        let mut sum = 0i64;
        for unit in 0..HIDDEN {
            let mut stm = value(BIAS_AT + unit);
            let mut ntm = value(BIAS_AT + unit);
            for &(us, them) in &features {
                stm += value(us * HIDDEN + unit);
                ntm += value(them * HIDDEN + unit);
            }
            sum += activate(stm) * value(OUTPUT_AT + unit);
            sum += activate(ntm) * value(OUTPUT_AT + HIDDEN + unit);
        }
        (sum / 255 + value(OUTPUT_BIAS_AT)) * 400 / (255 * 64)
    }

    #[test]
    fn la_sortie_est_celle_du_calcul_de_reference() {
        // Deux réseaux : l'un aux poids d'un réseau entraîné, l'autre plus
        // petits, pour que la sortie ne soit pas toujours bornée.
        for (seed, hidden, output) in [(3, 300, 127), (5, 40, 20)] {
            let bytes = file_of_any(&random_values_with(PLAIN, seed, hidden, output));
            let network = Network::from_bytes_with(&bytes, PLAIN).unwrap();
            let bound = i64::from(MATE_THRESHOLD - 1);
            let mut inside = 0;
            for position in positions() {
                let expected = reference(&bytes, &position);
                inside += usize::from(expected.abs() < bound);
                let got = network.evaluate(&network.refresh(&position), &position);
                assert_eq!(
                    i64::from(got),
                    expected.clamp(-bound, bound),
                    "sur {position}"
                );
            }
            assert!(inside > 0, "le réseau {seed} ne rend que des bornes");
        }
    }

    /// La même position, couleurs échangées et échiquier retourné.
    fn mirror(board: &Board) -> Board {
        let text = board.to_string();
        let fields: Vec<&str> = text.split(' ').collect();
        let placement: Vec<String> = fields[0]
            .split('/')
            .rev()
            .map(|rank| {
                rank.chars()
                    .map(|c| {
                        if c.is_ascii_uppercase() {
                            c.to_ascii_lowercase()
                        } else {
                            c.to_ascii_uppercase()
                        }
                    })
                    .collect()
            })
            .collect();
        let side = if fields[1] == "w" { "b" } else { "w" };
        let castling: String = if fields[2] == "-" {
            "-".to_owned()
        } else {
            ['K', 'Q', 'k', 'q']
                .into_iter()
                .filter(|&right| {
                    let swapped = if right.is_ascii_uppercase() {
                        right.to_ascii_lowercase()
                    } else {
                        right.to_ascii_uppercase()
                    };
                    fields[2].contains(swapped)
                })
                .collect()
        };
        let en_passant = if fields[3] == "-" {
            "-".to_owned()
        } else {
            let (file, rank) = fields[3].split_at(1);
            format!("{file}{}", if rank == "3" { "6" } else { "3" })
        };
        format!(
            "{} {side} {castling} {en_passant} {} {}",
            placement.join("/"),
            fields[4],
            fields[5]
        )
        .parse()
        .unwrap()
    }

    #[test]
    fn une_position_et_son_miroir_s_evaluent_pareil() {
        // Vrai de TOUT réseau aux entrées relatives : chaque camp s'y voit
        // blanc. Une case retournée d'un seul côté, une couleur mal
        // rapportée, et l'égalité tombe — quels que soient les poids.
        let network = random_network(13);
        for position in positions() {
            let mirrored = mirror(&position);
            assert_eq!(
                network.evaluate(&network.refresh(&position), &position),
                network.evaluate(&network.refresh(&mirrored), &mirrored),
                "{position} contre {mirrored}"
            );
        }
    }

    #[test]
    fn le_reseau_embarque_evalue_comme_son_entraineur() {
        // La confrontation de l'entraînement du réseau embarqué, rejouée à
        // chaque build : les dix-huit positions, ce qu'en disait le moteur et ce
        // qu'en disait bullet (`trainer.eval(fen) × 400`) au bout de
        // l'entraînement — relevés dans `reseaux/n10r16h384mg400-768x16hm-384-menaces-s8-400.sortie.txt`.
        // Le seul test qui confronte l'inférence à l'entraîneur sur un VRAI
        // réseau ; ceux d'au-dessus tiennent des réseaux aléatoires.
        //
        // La valeur du moteur est tenue à l'unité : l'inférence est
        // entière, et rien de ce qui la réécrirait — un produit vectorisé, un
        // autre ordre d'accumulation — n'a le droit de la déplacer. L'écart à
        // l'entraîneur l'est par le critère écrit avant le premier
        // entraînement : médian 15 au plus, maximal 50.
        const CONFRONTATION: [(&str, i32, i32); 18] = [
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                50,
                58,
            ),
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
                -324,
                -312,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 352, 351),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
                -122,
                -146,
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
                149,
                163,
            ),
            (
                "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
                55,
                56,
            ),
            (
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                -26,
                -17,
            ),
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b KQkq - 0 1",
                523,
                529,
            ),
            (
                "r2q1rk1/pp2bppp/2n1bn2/3p4/3P4/2NBBN2/PP3PPP/R2Q1RK1 b - - 0 1",
                -12,
                -2,
            ),
            ("6k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1", -2925, -2922),
            ("8/8/8/4k3/8/8/4KP2/8 w - - 0 1", 431, 431),
            ("8/5pk1/6p1/8/8/1Q6/5PPP/6K1 b - - 0 1", -4332, -4350),
            ("2kr3r/ppp2ppp/2n5/8/8/2N5/PPP2PPP/2KR3R w - - 0 12", 54, 58),
            (
                "r1bq1rk1/pppp1ppp/2n2n2/2b1p3/2B1P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - - 0 7",
                98,
                103,
            ),
            ("8/8/4k3/3p4/3P4/4K3/8/8 w - - 0 1", 17, 4),
            ("4k3/8/8/2K5/8/8/8/R7 w - - 0 1", 1405, 1397),
            ("8/8/3k4/8/3K4/8/8/8 w - - 0 1", -34, -41),
            ("1k6/8/8/8/8/8/8/K7 b - - 0 1", -11, -21),
        ];
        let network = embedded().unwrap();
        let mut gaps = Vec::new();
        for (fen, engine, trainer) in CONFRONTATION {
            let board: Board = fen.parse().unwrap();
            let eval = network.evaluate(&network.refresh(&board), &board);
            assert_eq!(eval, engine, "{fen}");
            gaps.push((eval - trainer).abs());
        }
        gaps.sort_unstable();
        let (median, max) = (gaps[gaps.len() / 2], gaps[gaps.len() - 1]);
        assert!(median <= 15 && max <= 50, "médian {median}, maximal {max}");
        // Le même réseau à chaque appel : chargé une fois, partagé.
        assert!(Arc::ptr_eq(&network, &embedded().unwrap()));
    }

    #[test]
    fn n10r16h512l_requantifie_evalue_comme_son_entraineur() {
        // Le premier réseau à couches denses entraîné jusqu'au bout,
        // n10r16h512l (séance C5), refusé à `i8` × 64 par la confrontation
        // (J-2026-12-17-J : médian 8, maximal 79), puis requantifié à `i16`
        // × 512 depuis ses poids flottants par
        // `tools/requantifier-couche-dense.py`, sans réentraîner (ADR-0048).
        // Les dix-huit positions de la confrontation, ce qu'en dit le moteur
        // et ce qu'en disait bullet (`trainer.eval(fen) × 400`) au bout de
        // l'entraînement — la colonne de droite de la table relevée dans
        // `reseaux/n10r16h512l-768x16hm-512-s8-l16x32-800.sortie.txt`, que
        // la requantification ne change pas, l'entraîneur évaluant en
        // flottants.
        //
        // Le moteur est tenu à l'unité, comme pour le réseau embarqué ;
        // l'écart à l'entraîneur l'est par le critère de tous les réseaux :
        // médian 15 au plus, maximal 50. Sur le code d'avant, qui lisait la
        // première couche en `i8`, ce fichier n'a pas la taille de
        // l'architecture et il est refusé.
        //
        // Ce réseau a 512 unités, et un binaire ne lit que sa largeur : à une
        // autre, le test ne juge rien, faute d'un réseau à couches entraîné
        // qui l'ait. Il revient de lui-même avec un réseau embarqué de 512.
        if HIDDEN != 512 {
            return;
        }
        const LAYERED: Arch = Arch {
            king_buckets: Some(KING_BUCKETS_16),
            output_buckets: 8,
            threats: false,
            layers: Some(Layers {
                l1: 16,
                l2: 32,
                dual: false,
            }),
        };
        const CONFRONTATION: [(&str, i32, i32); 18] = [
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                56,
                55,
            ),
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
                -443,
                -447,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 112, 111),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
                -225,
                -236,
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
                115,
                109,
            ),
            (
                "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
                39,
                38,
            ),
            (
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                -44,
                -44,
            ),
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b KQkq - 0 1",
                566,
                568,
            ),
            (
                "r2q1rk1/pp2bppp/2n1bn2/3p4/3P4/2NBBN2/PP3PPP/R2Q1RK1 b - - 0 1",
                6,
                9,
            ),
            ("6k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1", -2229, -2237),
            ("8/8/8/4k3/8/8/4KP2/8 w - - 0 1", 478, 490),
            ("8/5pk1/6p1/8/8/1Q6/5PPP/6K1 b - - 0 1", -2424, -2431),
            ("2kr3r/ppp2ppp/2n5/8/8/2N5/PPP2PPP/2KR3R w - - 0 12", 60, 56),
            (
                "r1bq1rk1/pppp1ppp/2n2n2/2b1p3/2B1P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - - 0 7",
                86,
                85,
            ),
            ("8/8/4k3/3p4/3P4/4K3/8/8 w - - 0 1", 10, 11),
            ("4k3/8/8/2K5/8/8/8/R7 w - - 0 1", 1451, 1470),
            ("8/8/3k4/8/3K4/8/8/8 w - - 0 1", 5, 5),
            ("1k6/8/8/8/8/8/8/K7 b - - 0 1", 8, 9),
        ];
        let bytes = include_bytes!("../../reseaux/n10r16h512l-768x16hm-512-s8-l16x32-800.bin");
        let network = Network::from_bytes_with(bytes, LAYERED).unwrap();
        let mut gaps = Vec::new();
        for (fen, engine, trainer) in CONFRONTATION {
            let board: Board = fen.parse().unwrap();
            let eval = network.evaluate(&network.refresh(&board), &board);
            assert_eq!(eval, engine, "{fen}");
            gaps.push((eval - trainer).abs());
        }
        gaps.sort_unstable();
        let (median, max) = (gaps[gaps.len() / 2], gaps[gaps.len() - 1]);
        assert!(median <= 15 && max <= 50, "médian {median}, maximal {max}");
    }
}
