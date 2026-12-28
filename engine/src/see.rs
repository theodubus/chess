//! Échange statique — l'issue matérielle d'une suite de captures sur une case.
//!
//! # À quoi ça sert, et pourquoi c'est ici
//!
//! L'ordonnancement du moteur classe les captures par MVV-LVA : la victime la
//! plus grosse d'abord, à agresseur égal le plus petit. C'est bon marché et
//! c'est aveugle à la défense — une prise de dame défendue par un pion passe
//! devant tout le reste alors qu'elle perd huit pions.
//!
//! **Mesuré le 16 sept. 2026** sur 800 positions tirées de parties réelles à la
//! profondeur 10 : parmi les 33,7 millions de captures qui survivent à
//! l'élagage delta, **37,6 % peuvent perdre du matériel** — case d'arrivée
//! défendue et agresseur plus cher que la victime. L'élagage delta écarte les
//! captures *trop petites* ; celles-là sont *trop chères*, et rien dans le
//! moteur ne les distingue aujourd'hui.
//!
//! # Ce que ce module ne fait pas
//!
//! Il ne décide rien. Brancher SEE sur l'ordonnancement puis sur l'élagage en
//! quiescence sont **deux décisions distinctes**, donc deux SPRT — « un SPRT
//! par changement » est absolu sur la recherche.
//!
//! # Pourquoi une confrontation à un oracle, et pas une relecture
//!
//! Un échange statique est « facile à écrire subtilement faux » : la prise en
//! passant dont la victime n'est pas sur la case d'arrivée, le pion qui promeut
//! en reprenant, la tour qu'on découvre derrière l'agresseur qui vient de
//! partir, le roi qui ne peut pas prendre sur une case encore défendue. Ces
//! quatre cas sont exactement ceux qu'une relecture laisse passer.
//!
//! `tools/src/bin/see_check.rs` confronte donc ce module à un **oracle par
//! force brute** : une recherche exhaustive des captures sur la seule case
//! visée, jouée par le vrai générateur de coups. Lente, et exacte par
//! construction — elle hérite des clouages, des découvertes et de la légalité
//! sans qu'on ait à les réécrire. C'est le geste de perft, de la dérivation
//! NNUE et du matériel insuffisant.
//!
//! **Il a servi au premier passage** : 27 écarts sur 771 captures, tous dus à
//! la coupure recopiée du manuel — voir [`see`].
//!
//! # La limite, mesurée et assumée
//!
//! **Cet échange statique ignore la légalité, et c'est par construction.** Il
//! raisonne en géométrie pure : une pièce clouée attaque quand même, et un
//! échec découvert en cours d'échange ne l'arrête pas.
//!
//! Mesuré sur 4 623 captures de parties réelles : **20 écarts, soit 0,43 %**,
//! et **les vingt s'expliquent par la légalité** — 18 clouages absolus, 2
//! échecs à la découverte où la reprise ouvre une ligne vers son propre roi.
//! Aucun écart d'une autre cause.
//!
//! Corriger coûterait un calcul de clouage par étage d'échange, pour 0,43 % des
//! captures — et introduirait exactement le genre de subtilité que ce module
//! existe pour éviter. **La limite est donc caractérisée, pas cachée**, et un
//! test la verrouille.
//!
//! Cet arbitrage n'est pas celui de tous : cinq des six moteurs lus le 26 déc.
//! 2026 écartent les pièces clouées, et deux ont publié leur gain
//! (J-2026-12-26-BA). La forme se mesure ici (T-0186).
use cozy_chess::{
    BitBoard, Board, Color, Move, Piece, Rank, Square, get_bishop_moves, get_king_moves,
    get_knight_moves, get_pawn_attacks, get_rook_moves,
};

use crate::position::piece_at;
use crate::search::captured_piece;

/// Valeurs de pièce propres à l'échange statique, en centièmes de pion.
///
/// **Délibérément séparées d'`eval::Params`.** SEE est un mécanisme de
/// *décision* — il ordonne, et il élaguera — pas un terme d'évaluation. Le jour
/// où le tuner explorera l'espace des paramètres, il ne doit pas pouvoir
/// annuler ces valeurs : l'ordonnancement s'effondrerait sans qu'aucun test
/// d'évaluation ne bronche, et seul un SPRT le verrait. Même raison que pour la
/// détection de matériel insuffisant.
///
/// Le roi vaut assez pour qu'aucun échange ne le rende rentable, sans risquer
/// de déborder en s'additionnant.
const VALUE: [i32; Piece::NUM] = [100, 320, 335, 500, 980, 10_000];

/// Profondeur maximale d'une suite d'échanges.
///
/// Une case ne peut être attaquée que par un nombre borné d'hommes ; trente-deux
/// couvre tout échiquier légal avec une marge. La garde existe parce que
/// déborder en silence rendrait un score faux, pas parce que le cas se produit.
const MAX_SWAPS: usize = 32;

/// La valeur d'échange d'une pièce, en centièmes de pion.
///
/// Exposée pour que l'oracle de `tools/src/bin/see_check.rs` compte dans la
/// même unité — un oracle qui ne parle pas la même monnaie ne prouve rien.
#[must_use]
pub fn piece_value(piece: Piece) -> i32 {
    VALUE[piece as usize]
}

/// Ce que `mv` rapporte immédiatement : la victime, plus la promotion s'il y
/// en a une.
///
/// Rend `None` si le coup ne capture pas.
#[must_use]
pub fn capture_value(board: &Board, mv: Move) -> Option<i32> {
    let victim = captured_piece(board, mv)?;
    Some(
        VALUE[victim as usize]
            + mv.promotion.map_or(0, |promoted| {
                VALUE[promoted as usize] - VALUE[Piece::Pawn as usize]
            }),
    )
}

/// Le moins cher des hommes de `side` qui attaquent `square`, s'il y en a un.
///
/// Rend sa case et son type. L'ordre de parcours est celui de `Piece`, qui va
/// du pion au roi — donc croissant en valeur, ce dont dépend la correction de
/// l'échange : reprendre avec plus cher que nécessaire fausserait le compte.
///
/// **C'est la seule géométrie d'attaque du module**, et elle prend l'occupation
/// en paramètre plutôt que de la lire du plateau, parce qu'un échange la fait
/// évoluer. C'est ce qui donne les rayons X gratuitement : la tour cachée
/// derrière le fou qui vient de prendre apparaît d'elle-même dès que le fou
/// quitte `occupied`.
///
/// **Géométrie pure** : une pièce clouée attaque quand même, conformément à
/// l'invariant du projet. Confrontée à `python-chess` sur la question « cette
/// case est-elle attaquée par ce camp ? » — **zéro écart sur 10 354 positions ×
/// camps**, soit 662 656 interrogations.
///
/// Une fonction `attacked_by` séparée a existé ici et a été **supprimée** : elle
/// disait exactement `least_valuable_attacker(…).is_some()`, personne ne
/// l'appelait, et le balayage par mutation l'a montrée d'un coup — trente-cinq
/// survivants sur une seule fonction, ce qui est la signature du code mort.
#[must_use]
pub fn least_valuable_attacker(
    board: &Board,
    square: Square,
    side: Color,
    occupied: BitBoard,
) -> Option<(Square, Piece)> {
    let them = board.colors(side) & occupied;
    for piece in Piece::ALL {
        let candidates = match piece {
            Piece::Pawn => get_pawn_attacks(square, !side),
            Piece::Knight => get_knight_moves(square),
            Piece::Bishop => get_bishop_moves(square, occupied),
            Piece::Rook => get_rook_moves(square, occupied),
            Piece::Queen => get_bishop_moves(square, occupied) | get_rook_moves(square, occupied),
            Piece::King => get_king_moves(square),
        };
        let set = candidates & board.pieces(piece) & them;
        if let Some(from) = set.into_iter().next() {
            return Some((from, piece));
        }
    }
    None
}

/// La valeur qu'un homme de type `piece` prend sur `square`, promotion comprise.
///
/// Un pion qui reprend sur la dernière rangée promeut, et vaut alors une dame.
/// L'oublier sous-estime toute reprise de pion sur la huitième — un cas rare et
/// exactement celui qu'une relecture ne voit pas.
fn value_on(piece: Piece, square: Square, side: Color) -> i32 {
    if piece == Piece::Pawn && square.rank() == Rank::Eighth.relative_to(side) {
        VALUE[Piece::Queen as usize]
    } else {
        VALUE[piece as usize]
    }
}

/// Le gain matériel de `mv`, en centièmes de pion, les deux camps jouant au
/// mieux la suite d'échanges sur la case d'arrivée.
///
/// Rend `0` pour un coup qui ne capture pas. Un résultat négatif veut dire que
/// la capture perd du matériel — c'est exactement ce que MVV-LVA ne sait pas
/// dire.
///
/// Les deux camps peuvent **s'arrêter à tout moment** : personne n'est forcé de
/// reprendre. C'est ce que fait la remontée en fin de fonction, et c'est ce qui
/// rend le résultat différent d'une simple somme alternée.
///
/// # La coupure du manuel est absente, et c'est délibéré
///
/// L'implémentation de référence porte `if max(-gain[d-1], gain[d]) < 0 break`,
/// avec le commentaire « *pruning does not influence the result* ». **C'est vrai
/// du SIGNE, pas de la VALEUR** — et l'oracle l'a montré au premier passage :
/// 27 écarts sur 771 captures, tous du même genre. Sur
/// `r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w`, la dame prend en
/// f6 ; la coupure s'arrêtait après la reprise du fou et manquait que la dame
/// noire reprend le fou — **−560 au lieu de −660**.
///
/// Un moteur qui n'utilise SEE que par un test `see(mv) >= seuil` peut la
/// garder. Ici on veut une valeur exacte, parce que c'est elle qui ordonne. Les
/// suites d'échanges font quelques coups : ce que la coupure épargne est
/// marginal, ce qu'elle fausse ne l'est pas.
#[must_use]
pub fn see(board: &Board, mv: Move) -> i32 {
    // `capture_value` plutôt qu'un calcul recopié : la même arithmétique de
    // promotion existait ici en double, et deux copies divergent au premier
    // changement. Le balayage par mutation l'a montré autrement — la fonction
    // n'était appelée que par l'oracle, donc rien dans le moteur ne la testait.
    let Some(gain_initial) = capture_value(board, mv) else {
        return 0;
    };
    let Some(attacker) = piece_at(board, mv.from) else {
        return 0;
    };
    let target = mv.to;
    let us = board.side_to_move();

    // Occupation après notre coup. DEUX cases se libèrent : celle de
    // l'agresseur, et celle de la victime — qui n'est pas `target` en prise en
    // passant, où le pion pris se trouve sur la colonne d'arrivée et la rangée
    // de départ. C'est le premier des quatre cas qu'on écrit de travers.
    let victim_square = if piece_at(board, target).is_some() {
        target
    } else {
        Square::new(target.file(), mv.from.rank())
    };
    let occupied =
        (board.occupied() ^ mv.from.bitboard() ^ victim_square.bitboard()) | target.bitboard();

    // Ce qui se tient sur la case et que l'adversaire peut prendre.
    let on_target = mv
        .promotion
        .map_or_else(|| value_on(attacker, target, us), |p| VALUE[p as usize]);
    exchange(board, target, occupied, gain_initial, on_target)
}

/// L'échange statique d'un coup qui ne prend rien (T-0171) : ce qu'il perd si
/// l'adversaire prend la pièce posée, zéro s'il n'y gagne rien. Le roi, qu'on
/// ne prend pas, n'y risque rien.
#[must_use]
pub fn see_quiet(board: &Board, mv: Move) -> i32 {
    let Some(mover) = board.piece_on(mv.from) else {
        return 0;
    };
    if mover == Piece::King {
        return 0;
    }
    let target = mv.to;
    let occupied = (board.occupied() ^ mv.from.bitboard()) | target.bitboard();
    let on_target = value_on(mover, target, board.side_to_move());
    exchange(board, target, occupied, 0, on_target)
}

/// La suite des prises sur `target`, notre coup joué : `occupied` en est
/// l'occupation, `gain_initial` ce qu'il rapporte, promotion comprise — le pion
/// quitte l'échiquier et la pièce promue le rejoint —, `on_target` ce que
/// l'adversaire peut y prendre.
fn exchange(
    board: &Board,
    target: Square,
    mut occupied: BitBoard,
    gain_initial: i32,
    mut on_target: i32,
) -> i32 {
    let mut gain = [0i32; MAX_SWAPS];
    gain[0] = gain_initial;
    let mut depth = 0;
    let mut side = !board.side_to_move();

    while let Some((from, piece)) = least_valuable_attacker(board, target, side, occupied) {
        depth += 1;
        if depth >= MAX_SWAPS {
            break;
        }
        // La reprise rapporte la pièce qui se tenait sur la case — et, quand
        // un pion reprend sur la dernière rangée, sa promotion : il quitte
        // l'échiquier, une dame le remplace (C43). `value_on` le comptait déjà
        // pour la suite, comme pièce à reprendre ; pas comme gain du coup.
        let arrived = value_on(piece, target, side);
        gain[depth] = on_target + (arrived - VALUE[piece as usize]) - gain[depth - 1];
        occupied ^= from.bitboard();
        on_target = arrived;
        side = !side;
    }

    // Remontée : à chaque étage, le camp au trait choisit entre reprendre et
    // s'arrêter. Il prend donc le meilleur des deux, ce que la négation rend.
    while depth > 0 {
        gain[depth - 1] = -((-gain[depth - 1]).max(gain[depth]));
        depth -= 1;
    }
    gain[0]
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::*;

    /// **Toute position de ce module est construite et vérifiée par exécution**
    /// — légalité de la FEN, légalité du coup, et la propriété que le test
    /// prétend éprouver (« défendue », « non défendue », « seul le roi peut
    /// reprendre ») — puis sa valeur attendue est LUE SUR L'ORACLE, jamais
    /// calculée de tête.
    ///
    /// Ce n'est pas du zèle. La première version de ce module portait huit
    /// tests dont **quatre étaient faux**, tous parce que j'avais lu
    /// l'échiquier mentalement : une capture annoncée « non défendue » que la
    /// dame d8 défendait par une colonne que je croyais occupée, un « échange
    /// égal » qui perdait 220, une prise en passant dont la valeur attendue
    /// était celle d'un coup tranquille, et un cavalier censé défendre une case
    /// qu'il n'atteint pas. La règle du projet — ne jamais inscrire une
    /// position dérivée par raisonnement sans l'avoir exécutée — en était à sa
    /// cinquième utilisation ; c'est la sixième.
    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    fn coup(b: &Board, uci: &str) -> Move {
        cozy_chess::util::parse_uci_move(b, uci).unwrap()
    }

    #[test]
    fn un_pion_qui_reprend_en_promouvant_compte_sa_promotion() {
        // La tour d1 prend la tour b1 ; le pion a2 la reprend EN PROMOUVANT,
        // et personne ne reprend la dame née en b1. Valeur lue sur l'oracle
        // (`see_check`, 6 oct. 2026) : −880 — la tour gagnée, la tour perdue,
        // la promotion offerte. Avant C43, `see` rendait 0 : la reprise ne
        // comptait que la tour, pas la dame qui naît sur la case.
        let b = board("8/7P/1kp5/8/8/4PK2/p5P1/1r1R4 w - - 2 56");
        assert_eq!(see(&b, coup(&b, "d1b1")), -880);
    }

    #[test]
    fn un_tranquille_perd_ce_que_l_adversaire_gagne_a_le_prendre() {
        // Une pièce posée sur la case, le trait passé : ce qu'elle y perd est ce
        // que la meilleure prise adverse y gagne, jamais moins que zéro.
        let mut perdants = 0;
        for fen in [
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 0 1",
            "r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w KQ - 0 1",
            "4k3/8/5n2/3p4/2N3R1/8/8/3QK3 w - - 0 1",
        ] {
            let b = board(fen);
            b.generate_moves(|set| {
                for mv in set {
                    if capture_value(&b, mv).is_some() || set.piece == Piece::King {
                        continue;
                    }
                    let mut enfant = b.clone();
                    enfant.play_unchecked(mv);
                    // En échec, l'adversaire n'est pas libre de prendre : l'échange,
                    // lui, l'ignore.
                    if !enfant.checkers().is_empty() || !enfant.pinned().is_empty() {
                        continue;
                    }
                    let mut mieux = 0;
                    enfant.generate_moves(|prises| {
                        for prise in prises {
                            if prise.to == mv.to {
                                mieux = mieux.max(see(&enfant, prise));
                            }
                        }
                        false
                    });
                    // Le roi ne prend jamais une pièce défendue : `see` n'est lu
                    // que sur des prises légales.
                    assert_eq!(see_quiet(&b, mv), -mieux, "{mv} dans {b}");
                    perdants += usize::from(mieux > 0);
                }
                false
            });
        }
        assert!(perdants > 10, "{perdants}");
    }

    #[test]
    fn un_coup_tranquille_ne_rapporte_rien() {
        let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(see(&b, coup(&b, "e2e4")), 0);
    }

    #[test]
    fn une_capture_non_defendue_rapporte_la_victime() {
        // Vérifié : aucun défenseur noir de d5 après la prise.
        let b = board("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1");
        assert_eq!(see(&b, coup(&b, "e4d5")), VALUE[Piece::Pawn as usize]);
    }

    #[test]
    fn un_echange_egal_ne_coute_rien() {
        // Vérifié : le seul repreneur noir de d5 est le pion c6.
        let b = board("4k3/8/2p5/3p4/4P3/8/8/4K3 w - - 0 1");
        assert_eq!(see(&b, coup(&b, "e4d5")), 0);
    }

    #[test]
    fn prendre_une_piece_defendue_par_un_pion_perd() {
        // Ce que MVV-LVA ne sait pas dire : la victime est petite ET défendue.
        let b = board("rnbqkbnr/pp2pppp/2p5/3p4/8/2N5/PPPPPPPP/R1BQKBNR w KQkq - 0 3");
        let gain = see(&b, coup(&b, "c3d5"));
        assert_eq!(
            gain,
            VALUE[Piece::Pawn as usize] - VALUE[Piece::Knight as usize]
        );
        assert!(gain < 0);
    }

    #[test]
    fn une_tour_qui_prend_un_pion_defendu_perd_la_difference() {
        // Vérifié : le pion f6 reprend, et plus rien ensuite.
        let b = board("4k3/8/5p2/4p3/4R3/8/8/4K3 w - - 0 1");
        assert_eq!(
            see(&b, coup(&b, "e4e5")),
            VALUE[Piece::Pawn as usize] - VALUE[Piece::Rook as usize]
        );
    }

    #[test]
    fn la_prise_en_passant_est_comptee() {
        // La case d'arrivée est VIDE : le pion pris est sur la colonne
        // d'arrivée et la rangée de départ. Vérifié non défendue, sans quoi le
        // test rendrait zéro — la même valeur qu'un coup tranquille, et il
        // passerait sans rien mesurer.
        let b = board("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1");
        assert_eq!(see(&b, coup(&b, "e5d6")), VALUE[Piece::Pawn as usize]);
    }

    #[test]
    fn une_promotion_par_capture_compte_la_piece_promue() {
        let b = board("r3k3/1P6/8/8/8/8/8/4K3 w q - 0 1");
        assert_eq!(
            see(&b, coup(&b, "b7a8q")),
            VALUE[Piece::Rook as usize] + VALUE[Piece::Queen as usize]
                - VALUE[Piece::Pawn as usize]
        );
    }

    #[test]
    fn le_rayon_x_derriere_lagresseur_compte() {
        // Deux tours empilées sur la colonne e : la seconde défend la première
        // dès que celle-ci quitte sa case. Sans rayon X l'échange paraîtrait
        // perdant.
        let b = board("4k3/8/8/4p3/8/8/4R3/4RK2 w - - 0 1");
        assert_eq!(see(&b, coup(&b, "e2e5")), VALUE[Piece::Pawn as usize]);
    }

    #[test]
    fn le_roi_compte_comme_repreneur_quand_il_le_peut() {
        // Vérifié par exécution : après Rxd5 exd5, l'unique reprise LÉGALE est
        // celle du roi. Le test est distinguant — retirer le roi de
        // `least_valuable_attacker` rendrait −400 au lieu de −300.
        let b = board("4k3/8/4p3/R2p4/4K3/8/8/8 w - - 0 1");
        assert_eq!(
            see(&b, coup(&b, "a5d5")),
            VALUE[Piece::Pawn as usize] - VALUE[Piece::Rook as usize] + VALUE[Piece::Pawn as usize]
        );
    }

    #[test]
    fn une_piece_reprise_sur_la_huitieme_ne_vaut_pas_une_dame() {
        // Seul un PION promeut en reprenant. Vérifié par exécution : après
        // Rxa8, l'unique reprise est celle du roi b8. Distinguant — compter la
        // tour blanche d'a8 comme une dame rendrait −480 au lieu de 0.
        let b = board("rk6/8/8/8/8/8/8/R3K3 w - - 0 1");
        assert_eq!(see(&b, coup(&b, "a1a8")), 0);
    }

    #[test]
    fn lagresseur_quitte_bien_sa_case() {
        // Vérifié : l'unique reprise est Nf7xe5, et plus rien ensuite.
        // Distinguant — laisser la tour sur e2 lui ferait reprendre son propre
        // échange, ce qu'aucune des autres positions ne révèle.
        let b = board("4k3/5n2/8/4p3/8/8/4R3/4K3 w - - 0 1");
        assert_eq!(
            see(&b, coup(&b, "e2e5")),
            VALUE[Piece::Pawn as usize] - VALUE[Piece::Rook as usize]
        );
    }

    #[test]
    fn la_coupure_du_manuel_se_tromperait_ici() {
        // Régression sur le bug que l'oracle a trouvé au premier passage. La
        // coupure `max(-gain[d-1], gain[d]) < 0` s'arrête après la reprise du
        // fou et manque que la dame noire reprend le fou : −560 au lieu de
        // −660. Valeur lue sur l'oracle.
        let b = board("r2q1rk1/p1p2ppp/bp3n2/2bp2B1/4P3/N1QP1N1P/PP3PP1/R3K2R w KQ - 2 13");
        assert_eq!(see(&b, coup(&b, "c3f6")), -660);
    }

    #[test]
    fn la_valeur_des_pieces_est_croissante_et_le_roi_hors_de_portee() {
        // `piece_value` n'est pas un simple accès de tableau : l'ordre qu'il
        // rend est ce dont dépend la correction de l'échange, puisque
        // `least_valuable_attacker` parcourt `Piece::ALL` en supposant les
        // valeurs croissantes.
        let valeurs: Vec<i32> = Piece::ALL.iter().map(|&p| piece_value(p)).collect();
        assert!(
            valeurs.windows(2).all(|w| w[0] < w[1]),
            "les valeurs doivent croître du pion au roi : {valeurs:?}"
        );
        assert!(
            piece_value(Piece::King) > 8 * piece_value(Piece::Queen),
            "aucun échange ne doit rendre la prise du roi rentable"
        );
    }

    #[test]
    fn capture_value_compte_la_promotion_et_rien_dautre() {
        let b = board("r3k3/1P6/8/8/8/8/8/4K3 w q - 0 1");
        assert_eq!(capture_value(&b, coup(&b, "b7a8n")), Some(500 + 320 - 100));
        assert_eq!(capture_value(&b, coup(&b, "b7a8q")), Some(500 + 980 - 100));
        // Un coup tranquille ne capture pas, promotion ou non.
        let calme = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(capture_value(&calme, coup(&calme, "e2e4")), None);
    }

    #[test]
    fn la_prise_en_passant_libere_la_case_du_pion_pris() {
        // Vérifié par exécution : après exd6, le cavalier f7 reprend, ET la
        // tour d1 voit d6 — ce qu'elle ne peut que si le pion pris a bien
        // quitté d5. Distinguant : laisser le pion sur d5 rendrait 0 au lieu
        // de 100, la tour étant alors bloquée.
        let b = board("4k3/5n2/8/3pP3/8/8/8/3RK3 w - d6 0 1");
        assert_eq!(see(&b, coup(&b, "e5d6")), VALUE[Piece::Pawn as usize]);
    }

    #[test]
    fn la_geometrie_ignore_le_clouage_et_cest_assume() {
        // Le fou g2 est cloué par la dame g5 contre le roi g1 : il ne peut pas
        // légalement reprendre, et SEE le compte quand même. **C'est la limite
        // connue et mesurée** — 0,43 % des captures, 20 écarts sur 4623, tous
        // dus à la légalité. Ce test existe pour que la limite soit un fait
        // vérifié et non une note de bas de page qui vieillit.
        let b = board("r3kb1r/1p3npp/p1n5/P1pb1pq1/4p3/3PP3/1P1N1PBP/RNBQ1RK1 w kq - 0 13");
        assert_eq!(
            see(&b, coup(&b, "d3e4")),
            VALUE[Piece::Pawn as usize],
            "la valeur exacte est 0 : le fou g2 est cloué. SEE l'ignore par construction."
        );
    }
}
