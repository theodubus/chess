//! Évaluation statique d'une position.
//!
//! # Ce que vaut cette évaluation
//!
//! Matériel, tables piece-square, et paire de fous, le tout interpolé entre
//! milieu de partie et finale selon le matériel restant.
//!
//! <div class="warning">
//!
//! **Ces valeurs ne sont pas réglées.** Ce sont des valeurs conventionnelles,
//! choisies pour être saines et non pour être optimales. Toute modification
//! doit être validée par SPRT contre la version précédente — une impression
//! n'est pas une mesure.
//!
//! </div>
//!
//! # Pourquoi une évaluation interpolée
//!
//! Un roi doit rester à l'abri en milieu de partie et se centraliser en finale ;
//! un pion vaut nettement plus quand il approche de la promotion. Une table
//! unique ne peut pas exprimer les deux. On calcule donc deux scores et on les
//! mélange selon la phase de jeu.

use cozy_chess::{
    BitBoard, Board, Color, Piece, Square, get_bishop_moves, get_king_moves, get_knight_moves,
    get_rook_moves,
};

/// Score attribué à un mat. Suffisamment grand pour dominer tout matériel,
/// suffisamment petit pour qu'aucune addition ne déborde un `i32`.
pub const MATE: i32 = 30_000;

/// Au-delà de ce seuil, un score encode un mat et non une évaluation.
///
/// Un mat annoncé est toujours `±(MATE - ply)` avec `ply` borné par la
/// profondeur maximale, donc un score dépassant ce seuil ne peut pas venir
/// d'un décompte de matériel.
pub const MATE_THRESHOLD: i32 = MATE - 1_000;

/// Score d'une position nulle.
pub const DRAW: i32 = 0;

/// Borne d'initialisation. `i32::MIN + 1` et non `i32::MIN`, pour que la
/// négation employée par le negamax ne déborde pas.
pub const INFINITY: i32 = i32::MAX - 1;

/// Valeur du matériel en milieu de partie, indexée par [`Piece`].
const MG_VALUE: [i32; Piece::NUM] = [100, 320, 335, 500, 980, 0];
/// Valeur du matériel en finale : les pions montent, les cavaliers baissent.
const EG_VALUE: [i32; Piece::NUM] = [130, 310, 340, 540, 1000, 0];
/// Poids de chaque pièce dans le calcul de la phase de jeu.
const PHASE_WEIGHT: [i32; Piece::NUM] = [0, 1, 1, 2, 4, 0];
/// Somme des poids en position initiale : 4 cavaliers, 4 fous, 4 tours, 2 dames.
const PHASE_TOTAL: i32 = 24;

/// Bonus de la paire de fous, en milieu de partie puis en finale.
const BISHOP_PAIR: (i32, i32) = (30, 45);
/// Valeur d'une case accessible, par type de pièce, en milieu puis en finale.
///
/// Une pièce enfermée ne vaut pas une pièce active, et les tables piece-square
/// ne peuvent pas le dire : elles jugent la case, jamais ce que la pièce voit
/// depuis cette case. Deux cavaliers sur la même case dans deux positions
/// différentes reçoivent le même score alors que l'un peut être immobilisé.
///
/// La tour est mieux payée en finale, où les colonnes s'ouvrent et où sa
/// portée décide ; la dame l'est peu partout, sa mobilité brute étant déjà
/// énorme et peu informative. **Valeurs conventionnelles, non réglées** — à
/// améliorer par la mesure, comme le reste de ce fichier.
/// Prime d'un pion passé, indexée par sa rangée vue de son propre camp.
///
/// Un pion passé n'a plus aucun pion adverse devant lui, ni sur sa colonne ni
/// sur les adjacentes : rien ne peut l'arrêter sans le secours d'une pièce.
/// La prime croît fortement avec l'avancement, parce que le coût de l'arrêter
/// croît de même — et **elle est bien plus forte en finale**, où il reste peu
/// de pièces pour s'en charger et où la promotion décide.
///
/// L'indice 0 est la rangée de départ, où un pion ne peut pas être passé au
/// sens utile ; l'indice 6 est l'avant-dernière rangée, à un coup de la dame.
///
/// **Valeurs conventionnelles, et elles le restent.** L'ajustement Texel du
/// 14 sept. 2026 a produit d'autres valeurs, qui prédisaient le résultat des
/// parties 7,8 % mieux sur des données tenues à l'écart — et qui jouaient
/// 25 Elo plus mal, mesuré par SPRT. Ne pas les rouvrir sans un corpus
/// nettement plus grand ni contrainte de structure. Voir `tools/README.md`.
const PASSED_MG: [i32; 8] = [0, 5, 10, 20, 35, 60, 100, 0];
const PASSED_EG: [i32; 8] = [0, 10, 20, 40, 70, 120, 180, 0];
/// Pénalité d'un pion doublé, comptée une fois par pion excédentaire.
///
/// Deux pions sur la même colonne se gênent : celui de derrière ne peut ni
/// avancer ni défendre, et la colonne perd un défenseur latéral. Plus lourd
/// en finale, où un pion immobilisé ne vaut presque rien.
const DOUBLED_PAWN: (i32, i32) = (-10, -20);
/// Pénalité d'un pion isolé : aucun pion ami sur les colonnes adjacentes.
///
/// Il ne pourra jamais être défendu par un pion, donc sa défense mobilise une
/// pièce, et la case devant lui devient un avant-poste pour l'adversaire.
const ISOLATED_PAWN: (i32, i32) = (-12, -15);
/// Prime d'une tour sur une colonne sans aucun pion, puis sans pion ami.
///
/// Une tour vaut par sa portée, et une colonne ouverte est ce qui la lui
/// donne. La colonne semi-ouverte — plus de pion à nous, mais un pion adverse
/// — vaut moins : la tour y voit loin mais bute sur une cible défendable.
const ROOK_OPEN_FILE: (i32, i32) = (20, 10);
const ROOK_SEMI_OPEN_FILE: (i32, i32) = (10, 5);
/// Poids d'attaque d'une pièce visant la zone du roi adverse.
///
/// Une pièce compte une fois si l'une de ses attaques tombe dans la zone,
/// quel que soit le nombre de cases visées : ce qui décide d'une attaque de
/// roi est le nombre d'assaillants, pas la surface couverte. La dame pèse
/// autant qu'une tour et un cavalier réunis parce qu'elle attaque seule sur
/// les deux axes et qu'aucune parade unique ne la neutralise.
///
/// Valeurs conventionnelles, non réglées.
const KING_ATTACK_WEIGHT: [i32; Piece::NUM] = [
    0, // pion : son attaque du roi est structurelle, pas une pièce d'assaut
    2, // cavalier
    2, // fou
    3, // tour
    5, // dame
    0, // roi : il n'attaque pas l'autre roi, la règle l'interdit
];
/// Diviseur de la mise à l'échelle non linéaire du danger.
///
/// Le danger vaut `poids² / KING_DANGER_SCALE`. **La non-linéarité est le
/// cœur du terme, pas un détail de réglage** : un attaquant isolé ne menace
/// rien et doit valoir presque zéro, tandis que quatre pièces convergentes
/// décident souvent la partie. Une somme linéaire donnerait au premier
/// attaquant le quart de ce que valent les quatre, ce qui est faux.
const KING_DANGER_SCALE: i32 = 4;
const MOBILITY: [(i32, i32); Piece::NUM] = [
    (0, 0), // pion : sa mobilité est structurelle, les tables la portent déjà
    (4, 4), // cavalier
    (3, 3), // fou
    (2, 4), // tour
    (1, 2), // dame
    (0, 0), // roi : actif en finale, vulnérable en milieu — terme à part
];
// Les tables ci-dessous sont écrites du point de vue des Blancs, dans l'ordre
// visuel d'un échiquier : la première ligne est la 8e rangée, la dernière est
// la 1re. C'est délibéré — une table écrite dans l'ordre des indices de case
// est illisible et donc invérifiable.

#[rustfmt::skip]
const PAWN_MG: [i32; 64] = [
     0,   0,   0,   0,   0,   0,   0,   0,
    50,  50,  50,  50,  50,  50,  50,  50,
    10,  10,  20,  30,  30,  20,  10,  10,
     5,   5,  10,  25,  25,  10,   5,   5,
     0,   0,   0,  20,  20,   0,   0,   0,
     5,  -5, -10,   0,   0, -10,  -5,   5,
     5,  10,  10, -20, -20,  10,  10,   5,
     0,   0,   0,   0,   0,   0,   0,   0,
];

#[rustfmt::skip]
const PAWN_EG: [i32; 64] = [
     0,   0,   0,   0,   0,   0,   0,   0,
    90,  90,  90,  90,  90,  90,  90,  90,
    55,  55,  55,  55,  55,  55,  55,  55,
    30,  30,  30,  30,  30,  30,  30,  30,
    20,  20,  20,  20,  20,  20,  20,  20,
    10,  10,  10,  10,  10,  10,  10,  10,
     5,   5,   5,   5,   5,   5,   5,   5,
     0,   0,   0,   0,   0,   0,   0,   0,
];

#[rustfmt::skip]
const KNIGHT: [i32; 64] = [
   -50, -40, -30, -30, -30, -30, -40, -50,
   -40, -20,   0,   0,   0,   0, -20, -40,
   -30,   0,  10,  15,  15,  10,   0, -30,
   -30,   5,  15,  20,  20,  15,   5, -30,
   -30,   0,  15,  20,  20,  15,   0, -30,
   -30,   5,  10,  15,  15,  10,   5, -30,
   -40, -20,   0,   5,   5,   0, -20, -40,
   -50, -40, -30, -30, -30, -30, -40, -50,
];

#[rustfmt::skip]
const BISHOP: [i32; 64] = [
   -20, -10, -10, -10, -10, -10, -10, -20,
   -10,   0,   0,   0,   0,   0,   0, -10,
   -10,   0,   5,  10,  10,   5,   0, -10,
   -10,   5,   5,  10,  10,   5,   5, -10,
   -10,   0,  10,  10,  10,  10,   0, -10,
   -10,  10,  10,  10,  10,  10,  10, -10,
   -10,   5,   0,   0,   0,   0,   5, -10,
   -20, -10, -10, -10, -10, -10, -10, -20,
];

#[rustfmt::skip]
const ROOK: [i32; 64] = [
     0,   0,   0,   0,   0,   0,   0,   0,
     5,  10,  10,  10,  10,  10,  10,   5,
    -5,   0,   0,   0,   0,   0,   0,  -5,
    -5,   0,   0,   0,   0,   0,   0,  -5,
    -5,   0,   0,   0,   0,   0,   0,  -5,
    -5,   0,   0,   0,   0,   0,   0,  -5,
    -5,   0,   0,   0,   0,   0,   0,  -5,
     0,   0,   0,   5,   5,   5,   0,   0,
];

#[rustfmt::skip]
const QUEEN: [i32; 64] = [
   -20, -10, -10,  -5,  -5, -10, -10, -20,
   -10,   0,   0,   0,   0,   0,   0, -10,
   -10,   0,   5,   5,   5,   5,   0, -10,
    -5,   0,   5,   5,   5,   5,   0,  -5,
     0,   0,   5,   5,   5,   5,   0,  -5,
   -10,   5,   5,   5,   5,   5,   0, -10,
   -10,   0,   5,   0,   0,   0,   0, -10,
   -20, -10, -10,  -5,  -5, -10, -10, -20,
];

/// Roi en milieu de partie : rester derrière ses pions, roquer.
#[rustfmt::skip]
const KING_MG: [i32; 64] = [
   -30, -40, -40, -50, -50, -40, -40, -30,
   -30, -40, -40, -50, -50, -40, -40, -30,
   -30, -40, -40, -50, -50, -40, -40, -30,
   -30, -40, -40, -50, -50, -40, -40, -30,
   -20, -30, -30, -40, -40, -30, -30, -20,
   -10, -20, -20, -20, -20, -20, -20, -10,
    20,  20,   0,   0,   0,   0,  20,  20,
    20,  30,  10,   0,   0,  10,  30,  20,
];

/// Roi en finale : se centraliser, c'est une pièce active.
#[rustfmt::skip]
const KING_EG: [i32; 64] = [
   -50, -40, -30, -20, -20, -30, -40, -50,
   -30, -20, -10,   0,   0, -10, -20, -30,
   -30, -10,  20,  30,  30,  20, -10, -30,
   -30, -10,  30,  40,  40,  30, -10, -30,
   -30, -10,  30,  40,  40,  30, -10, -30,
   -30, -10,  20,  30,  30,  20, -10, -30,
   -30, -30,   0,   0,   0,   0, -30, -30,
   -50, -30, -30, -30, -30, -30, -30, -50,
];

/// Tous les nombres que l'évaluation consulte, réunis en un seul endroit.
///
/// **Pourquoi une structure et non des constantes.** Il y en a environ 830, et
/// les régler un par un au SPRT est hors d'atteinte : c'est le travail d'un
/// ajustement Texel, qui doit pouvoir les modifier à l'exécution. Les
/// constantes ci-dessus restent la source des valeurs par défaut — elles
/// portent les commentaires qui expliquent chaque choix, et le tuner part de
/// là.
///
/// **Une seule implémentation de l'évaluation.** Garder des constantes pour le
/// moteur et un chemin paramétré pour le tuner ferait deux évaluations qui
/// divergeraient au premier oubli, et le tuner réglerait alors une fonction
/// que le moteur n'utilise pas.
///
/// `PHASE_WEIGHT` n'y figure pas volontairement : il ne pondère pas une
/// appréciation mais définit ce qu'on appelle « milieu de partie » et
/// « finale ». Le régler déplacerait le sens des deux jeux de valeurs sous
/// les pieds du tuner pendant qu'il les ajuste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Params {
    /// Valeur matérielle par pièce, en milieu de partie.
    pub mg_value: [i32; Piece::NUM],
    /// Valeur matérielle par pièce, en finale.
    pub eg_value: [i32; Piece::NUM],
    /// Prime de la paire de fous, milieu puis finale.
    pub bishop_pair: (i32, i32),
    /// Prime d'un pion passé par rangée relative, en milieu de partie.
    pub passed_mg: [i32; 8],
    /// Prime d'un pion passé par rangée relative, en finale.
    pub passed_eg: [i32; 8],
    /// Pénalité par pion doublé excédentaire.
    pub doubled: (i32, i32),
    /// Pénalité d'un pion isolé.
    pub isolated: (i32, i32),
    /// Prime d'une tour sur colonne ouverte.
    pub rook_open: (i32, i32),
    /// Prime d'une tour sur colonne semi-ouverte.
    pub rook_semi_open: (i32, i32),
    /// Poids d'attaque par pièce visant la zone du roi adverse.
    pub king_attack_weight: [i32; Piece::NUM],
    /// Diviseur de la mise à l'échelle quadratique du danger.
    pub king_danger_scale: i32,
    /// Valeur d'une case accessible, par pièce, milieu puis finale.
    pub mobility: [(i32, i32); Piece::NUM],
    /// Tables piece-square de milieu de partie.
    pub pst_mg: [[i32; 64]; Piece::NUM],
    /// Tables piece-square de finale.
    pub pst_eg: [[i32; 64]; Piece::NUM],
}

impl Params {
    /// Les valeurs conventionnelles du moteur, celles que documentent les
    /// constantes ci-dessus. Aucune n'est réglée.
    pub const DEFAULT: Self = Self {
        mg_value: MG_VALUE,
        eg_value: EG_VALUE,
        bishop_pair: BISHOP_PAIR,
        passed_mg: PASSED_MG,
        passed_eg: PASSED_EG,
        doubled: DOUBLED_PAWN,
        isolated: ISOLATED_PAWN,
        rook_open: ROOK_OPEN_FILE,
        rook_semi_open: ROOK_SEMI_OPEN_FILE,
        king_attack_weight: KING_ATTACK_WEIGHT,
        king_danger_scale: KING_DANGER_SCALE,
        mobility: MOBILITY,
        pst_mg: [PAWN_MG, KNIGHT, BISHOP, ROOK, QUEEN, KING_MG],
        // Cavalier, fou, tour et dame partagent aujourd'hui une seule table
        // entre milieu et finale. Les séparer ici ne change rien tant que les
        // deux valent la même chose, et donne au tuner la liberté de les
        // distinguer — ce que les tables actuelles lui interdisent.
        pst_eg: [PAWN_EG, KNIGHT, BISHOP, ROOK, QUEEN, KING_EG],
    };
}

impl Default for Params {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Params {
    /// Visite chaque valeur réglable, dans un ordre fixé une fois pour toutes.
    ///
    /// **Une seule traversée, pas deux.** Aplatir et reconstruire par deux
    /// fonctions parallèles marcherait jusqu'au jour où l'on ajoute un champ à
    /// l'une et pas à l'autre — et le tuner écrirait alors ses résultats dans
    /// les mauvaises cases, sans que rien ne le signale. Tout passe ici.
    fn visit(&mut self, f: &mut impl FnMut(&mut i32)) {
        for v in &mut self.mg_value {
            f(v);
        }
        for v in &mut self.eg_value {
            f(v);
        }
        f(&mut self.bishop_pair.0);
        f(&mut self.bishop_pair.1);
        for v in &mut self.passed_mg {
            f(v);
        }
        for v in &mut self.passed_eg {
            f(v);
        }
        for pair in [
            &mut self.doubled,
            &mut self.isolated,
            &mut self.rook_open,
            &mut self.rook_semi_open,
        ] {
            f(&mut pair.0);
            f(&mut pair.1);
        }
        for v in &mut self.king_attack_weight {
            f(v);
        }
        f(&mut self.king_danger_scale);
        for pair in &mut self.mobility {
            f(&mut pair.0);
            f(&mut pair.1);
        }
        for table in &mut self.pst_mg {
            for v in table {
                f(v);
            }
        }
        for table in &mut self.pst_eg {
            for v in table {
                f(v);
            }
        }
    }

    /// Nombre de valeurs réglables.
    #[must_use]
    pub fn len() -> usize {
        let mut n = 0;
        Self::DEFAULT.clone().visit(&mut |_| n += 1);
        n
    }

    /// Aplatit les valeurs dans l'ordre de `visit`.
    #[must_use]
    pub fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::with_capacity(Self::len());
        self.clone().visit(&mut |v| out.push(*v));
        out
    }

    /// Reconstruit depuis un vecteur produit par `to_vec`.
    ///
    /// Les valeurs surnuméraires sont ignorées et les manquantes laissées
    /// telles quelles : un tuner qui se tromperait de longueur produirait un
    /// jeu partiel plutôt qu'une panique, et le test de va-et-vient garantit
    /// que le cas normal est exact.
    pub fn set_from(&mut self, values: &[i32]) {
        let mut index = 0;
        self.visit(&mut |v| {
            if let Some(new) = values.get(index) {
                *v = *new;
            }
            index += 1;
        });
    }
}

/// Indice d'une case dans une table écrite en ordre visuel.
///
/// Pour les Blancs, la 1re rangée est la dernière ligne de la table ; pour les
/// Noirs, la table est retournée, ce qui rend les valeurs symétriques sans les
/// dupliquer.
fn pst_index(square: Square, color: Color) -> usize {
    let file = square.file() as usize;
    let rank = square.rank() as usize;
    let row = match color {
        Color::White => 7 - rank,
        Color::Black => rank,
    };
    row * 8 + file
}

/// La position est-elle nulle par **matériel insuffisant** ?
///
/// C'est une **règle du jeu, pas un réglage** — même famille qu'[`ahead_of`].
/// Tout le reste de ce fichier est fait de valeurs qu'un SPRT peut déplacer ;
/// ces lignes-ci décrivent un fait des règles, et un SPRT n'a rien à en dire.
/// Aucune des constantes employées ici n'entre dans [`Params`], et c'est
/// délibéré : le jour où le tuner explorera l'espace, il ne doit pas pouvoir
/// rendre un mat possible.
///
/// # Le périmètre, et pourquoi il s'arrête exactement là
///
/// Les **positions mortes** au sens des règles : aucune suite de coups légaux,
/// fût-elle de connivence, n'y produit un mat.
///
/// - roi contre roi ;
/// - roi et fou, ou roi et cavalier, contre roi seul ;
/// - **aucun cavalier, et tous les fous de l'échiquier sur des cases de même
///   couleur** — quels que soient leur nombre et leur camp.
///
/// **Ce qui n'y est pas, et délibérément** : les finales qui *tendent* vers la
/// nulle sans l'être par les règles — deux cavaliers contre roi seul (le mat
/// ne peut pas être *forcé*, mais il reste constructible), tour contre fou,
/// fou de mauvaise couleur avec pion de tour. Les juger relève de la
/// pondération d'une finale, donc du SPRT, donc pas d'ici.
///
/// **La frontière est « nulle par les règles » contre « nulle en pratique ».**
/// Sans elle, cette fonction devient une évaluation de finale sans fin, et le
/// seul juge redevient le match.
#[must_use]
pub fn is_insufficient_material(board: &Board) -> bool {
    // Un pion promeut, une tour et une dame matent seules. Ce test passe en
    // premier parce qu'il tranche l'écrasante majorité des positions, et
    // `evaluate` est le chemin le plus chaud du moteur.
    //
    // Trois tests court-circuités plutôt qu'un OU de bitboards : la première
    // écriture en faisait un seul `|`, et le balayage par mutation y laissait
    // deux survivants — `|` et `^` sont indistinguables sur des bitboards
    // disjoints par construction, donc **aucun test n'aurait pu les tuer**.
    // Cette forme-ci s'arrête au premier pion trouvé, ce qui est aussi moins
    // de travail dans le cas courant.
    if !board.pieces(Piece::Pawn).is_empty()
        || !board.pieces(Piece::Rook).is_empty()
        || !board.pieces(Piece::Queen).is_empty()
    {
        return false;
    }

    let knights = board.pieces(Piece::Knight);
    let bishops = board.pieces(Piece::Bishop);

    // Aucune mineure, ou une seule : roi contre roi, ou une mineure contre un
    // roi seul. Le camp qui la possède n'a pas d'importance.
    if knights.len() + bishops.len() <= 1 {
        return true;
    }

    // Au-delà, le mat n'est impossible qu'à une condition : **aucun cavalier,
    // et tous les fous sur des cases de même couleur**. Un fou ne contrôle
    // jamais que sa propre couleur de cases, donc un roi posté sur l'autre ne
    // peut pas même être mis en échec — et ce qu'on ne peut pas mettre en
    // échec, on ne peut pas le mater.
    //
    // Ni le nombre de fous ni leur camp n'entrent là-dedans, et c'est ce que
    // j'avais manqué : **deux fous clairs d'un même camp ne matent pas plus
    // qu'un seul.** La première version exigeait un fou par camp et bornait le
    // total à quatre pièces ; la confrontation à `python-chess` sur 12 145
    // positions a rendu 29 écarts, tous de cette forme.
    knights.is_empty()
        && ((bishops & BitBoard::DARK_SQUARES).is_empty()
            || (bishops & BitBoard::LIGHT_SQUARES).is_empty())
}

/// Évalue la position **du point de vue du camp au trait**, en centièmes de pion.
///
/// Un score positif signifie que le camp au trait est mieux. C'est la
/// convention qu'impose le negamax : inverser le signe à chaque niveau suffit
/// alors à alterner les points de vue.
#[must_use]
pub fn evaluate(board: &Board, params: &Params) -> i32 {
    // Une position morte vaut zéro, quel que soit le matériel qui l'occupe.
    // Le contrôle vit ici plutôt que dans la seule recherche pour qu'aucun
    // appelant ne puisse l'oublier : la quiescence évalue par `stand_pat`, la
    // futilité inverse et l'élagage delta comparent à ce même score, et
    // `datagen` étiquette son corpus avec.
    if is_insufficient_material(board) {
        return DRAW;
    }

    let mut midgame = 0;
    let mut endgame = 0;
    let mut phase = 0;

    for color in Color::ALL {
        let sign = if color == board.side_to_move() { 1 } else { -1 };

        for piece in Piece::ALL {
            let pieces = board.colored_pieces(color, piece);
            phase += PHASE_WEIGHT[piece as usize] * pieces.len() as i32;

            for square in pieces {
                let index = pst_index(square, color);
                midgame +=
                    sign * (params.mg_value[piece as usize] + params.pst_mg[piece as usize][index]);
                endgame +=
                    sign * (params.eg_value[piece as usize] + params.pst_eg[piece as usize][index]);
            }
        }

        // Deux fous couvrent les deux couleurs de cases : l'avantage est réel
        // et conventionnellement reconnu, surtout en position ouverte.
        if board.colored_pieces(color, Piece::Bishop).len() >= 2 {
            midgame += sign * params.bishop_pair.0;
            endgame += sign * params.bishop_pair.1;
        }

        let activity = activity(board, color, params);
        midgame += sign * activity.mobility_mg;
        endgame += sign * activity.mobility_eg;

        // Le danger pèse sur le roi ADVERSE, donc contre le camp adverse : on
        // l'ajoute au crédit de `color`. En finale il ne s'applique pas — le
        // roi doit alors sortir, et l'y dissuader serait une faute.
        midgame += sign * king_danger(activity.king_attack, params);

        let (pawns_mg, pawns_eg) = pawn_structure(board, color, params);
        midgame += sign * pawns_mg;
        endgame += sign * pawns_eg;

        let (rooks_mg, rooks_eg) = rook_files(board, color, params);
        midgame += sign * rooks_mg;
        endgame += sign * rooks_eg;
    }

    // Les promotions peuvent faire dépasser le total initial ; on borne.
    let phase = phase.clamp(0, PHASE_TOTAL);
    (midgame * phase + endgame * (PHASE_TOTAL - phase)) / PHASE_TOTAL
}

/// Ce qu'un camp fait de ses pièces : mobilité, et pression sur le roi adverse.
///
/// **Les deux dérivent du même ensemble d'attaques.** Les calculer dans deux
/// fonctions séparées doublerait le nombre de générations d'attaques par
/// évaluation — or l'évaluation est appelée à chaque feuille. Ce couplage est
/// une décision de performance assumée, pas un mélange de responsabilités.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Activity {
    /// Mobilité pondérée, en milieu de partie.
    mobility_mg: i32,
    /// Mobilité pondérée, en finale.
    mobility_eg: i32,
    /// Poids cumulé des pièces de ce camp attaquant la zone du roi adverse.
    king_attack: i32,
}

/// Somme des cases accessibles à un camp, pondérée par type de pièce.
///
/// « Accessible » veut dire : atteint par le motif d'attaque de la pièce et non
/// occupé par une de nos propres pièces. Les cases défendues par l'adversaire
/// comptent donc, y compris celles où la pièce se ferait prendre. **C'est un
/// choix, pas un oubli** : ne compter que les cases sûres — en retirant celles
/// qu'un pion adverse attaque — est un raffinement classique et une seconde
/// question, à mesurer séparément pour que ce SPRT-ci ne mesure qu'une chose.
///
/// Le roi et les pions sont exclus : leurs poids sont nuls dans `MOBILITY`, et
/// la boucle les saute pour ne pas payer une génération d'attaques inutile.
fn activity(board: &Board, color: Color, params: &Params) -> Activity {
    let occupied = board.occupied();
    let ours = board.colors(color);

    // Zone du roi adverse : sa case et les huit voisines. C'est là qu'une
    // attaque se joue — au-delà, la pression n'est pas encore une menace.
    let their_king = board.king(!color);
    let zone = get_king_moves(their_king) | their_king.bitboard();

    let mut out = Activity {
        mobility_mg: 0,
        mobility_eg: 0,
        king_attack: 0,
    };

    for piece in [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen] {
        let (weight_mg, weight_eg) = params.mobility[piece as usize];
        for square in board.colored_pieces(color, piece) {
            let attacks = match piece {
                Piece::Knight => get_knight_moves(square),
                Piece::Bishop => get_bishop_moves(square, occupied),
                Piece::Rook => get_rook_moves(square, occupied),
                // La dame voit ce que verraient une tour et un fou réunis.
                _ => get_bishop_moves(square, occupied) | get_rook_moves(square, occupied),
            };

            let count = i32::try_from((attacks & !ours).len()).unwrap_or(0);
            out.mobility_mg += weight_mg * count;
            out.mobility_eg += weight_eg * count;

            if !(attacks & zone).is_empty() {
                out.king_attack += params.king_attack_weight[piece as usize];
            }
        }
    }

    out
}

/// Cases strictement devant `rank`, du point de vue de `color`.
///
/// Décalage gardé : à la dernière rangée le décalage vaudrait 64, ce que Rust
/// refuse. `checked_shl` rend alors `None` et l'ensemble est vide, ce qui est
/// exactement la réponse juste.
fn ahead_of(rank: u32, color: Color) -> BitBoard {
    if color == Color::White {
        BitBoard(u64::MAX.checked_shl(8 * (rank + 1)).unwrap_or(0))
    } else {
        BitBoard((1u64 << (8 * rank)) - 1)
    }
}

/// Ce que la structure de pions d'un camp lui rapporte ou lui coûte.
///
/// Trois notions qu'aucune table piece-square ne peut exprimer, parce
/// qu'elles dépendent toutes des **autres** pions, amis comme adverses, et
/// non de la seule case occupée.
fn pawn_structure(board: &Board, color: Color, params: &Params) -> (i32, i32) {
    let ours = board.colored_pieces(color, Piece::Pawn);
    let theirs = board.colored_pieces(!color, Piece::Pawn);
    let mut midgame = 0;
    let mut endgame = 0;

    for square in ours {
        let file = square.file();
        let rank = square.rank() as u32;

        // Passé : aucun pion adverse devant, ni sur sa colonne ni à côté.
        let corridor = (file.bitboard() | file.adjacent()) & ahead_of(rank, color);
        if (theirs & corridor).is_empty() {
            // Rangée vue du camp du pion : la septième vaut pour les deux.
            let relative = if color == Color::White {
                rank
            } else {
                7 - rank
            } as usize;
            midgame += params.passed_mg[relative];
            endgame += params.passed_eg[relative];
        }

        // Isolé : aucun pion ami sur les colonnes adjacentes, à aucune rangée.
        if (ours & file.adjacent()).is_empty() {
            midgame += params.isolated.0;
            endgame += params.isolated.1;
        }
    }

    // Doublés : comptés par colonne et non par pion, sans quoi une paire
    // serait pénalisée deux fois au lieu d'une.
    for file in cozy_chess::File::ALL {
        let count = i32::try_from((ours & file.bitboard()).len()).unwrap_or(0);
        if count > 1 {
            midgame += params.doubled.0 * (count - 1);
            endgame += params.doubled.1 * (count - 1);
        }
    }

    (midgame, endgame)
}

/// Prime des tours postées sur une colonne ouverte ou semi-ouverte.
fn rook_files(board: &Board, color: Color, params: &Params) -> (i32, i32) {
    let ours = board.colored_pieces(color, Piece::Pawn);
    let theirs = board.colored_pieces(!color, Piece::Pawn);
    let mut midgame = 0;
    let mut endgame = 0;

    for square in board.colored_pieces(color, Piece::Rook) {
        let file = square.file().bitboard();
        if !(ours & file).is_empty() {
            continue; // un pion à nous bouche la colonne
        }
        let (mg, eg) = if (theirs & file).is_empty() {
            params.rook_open
        } else {
            params.rook_semi_open
        };
        midgame += mg;
        endgame += eg;
    }

    (midgame, endgame)
}

/// Pénalité de milieu de partie pour le camp dont le roi est assailli.
///
/// Carrée et non linéaire : voir `KING_DANGER_SCALE`.
///
/// **Le diviseur est borné à 1.** Il est réglable, donc il peut valoir zéro —
/// et c'est arrivé : l'ajustement Texel du 14 sept. 2026 l'a poussé à zéro et
/// le moteur a paniqué sur une division entière par zéro. Un moteur ne doit
/// paniquer pour aucun jeu de paramètres : les valeurs sont des données, pas
/// du code, et une donnée fausse se borne au lieu d'arrêter la partie.
fn king_danger(attack_weight: i32, params: &Params) -> i32 {
    attack_weight * attack_weight / params.king_danger_scale.max(1)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]
mod tests {
    use super::*;

    fn board(fen: &str) -> Board {
        fen.parse().unwrap()
    }

    /// Les tests d'évaluation portent sur la fonction, pas sur le réglage :
    /// ils emploient toujours les valeurs par défaut.
    fn eval(board: &Board) -> i32 {
        evaluate(board, &Params::DEFAULT)
    }

    /// Les tests de mobilité n'ont que faire du terme de sécurité du roi, qui
    /// partage la même passe pour n'en payer qu'une.
    fn mobilite(board: &Board, color: Color) -> (i32, i32) {
        let a = activity(board, color, &Params::DEFAULT);
        (a.mobility_mg, a.mobility_eg)
    }

    /// Positions mortes au sens des règles. **Toutes validées par
    /// `python-chess 1.10.0`** — `is_valid()`, aller-retour FEN exact, et
    /// `is_insufficient_material()` d'accord avec nous sur les onze cas — et
    /// non dérivées de tête. J'avais d'abord écrit deux de ces FEN en
    /// raisonnant sur la couleur des cases, et j'avais inversé les deux.
    /// Positions mortes au sens des règles. **Toutes construites et validées
    /// par `python-chess 1.10.0`** — `is_valid()`, aller-retour FEN exact, et
    /// son `is_insufficient_material()` d'accord avec le nôtre — jamais
    /// écrites de tête. Les deux premières fois que j'ai raisonné sur la
    /// couleur d'une case, je l'ai inversée.
    const MORTES: [(&str, &str); 9] = [
        ("roi contre roi", "8/8/4k3/8/8/4K3/8/8 w - - 0 1"),
        ("roi et fou contre roi", "8/8/4k3/8/8/4KB2/8/8 w - - 0 1"),
        (
            "roi et cavalier contre roi",
            "8/8/4k3/8/8/4KN2/8/8 w - - 0 1",
        ),
        ("roi contre roi et fou", "8/8/3bk3/8/8/4K3/8/8 w - - 0 1"),
        // d3 et c6 sont toutes deux CLAIRES — vérifié, pas déduit.
        (
            "un fou par camp, même couleur",
            "8/8/2b1k3/8/8/3BK3/8/8 w - - 0 1",
        ),
        // b1 et f1 sont claires : deux fous d'un même camp qui ne matent pas
        // plus qu'un seul. C'est le cas que la vérité terrain a trouvé et que
        // ma première version manquait.
        (
            "deux fous clairs du même camp",
            "8/8/4k3/8/8/4K3/8/1B3B2 w - - 0 1",
        ),
        // Cinq pièces, donc au-delà de la borne que j'avais d'abord écrite.
        (
            "trois fous clairs, cinq pièces",
            "8/7b/4k3/8/8/4K3/8/1B3B2 w - - 0 1",
        ),
        // Les cas ci-dessus sont TOUS sur cases claires : la branche « tous
        // sombres » n'était jamais exécutée, et deux mutants y survivaient.
        // Le balayage l'a vu, pas la relecture.
        (
            "un fou par camp, tous deux sombres",
            "8/b7/4k3/8/8/4K3/8/2B5 w - - 0 1",
        ),
        (
            "deux fous sombres du même camp",
            "8/8/4k3/8/8/4K3/8/B1B5 w - - 0 1",
        ),
    ];

    /// Positions vivantes qui *ressemblent* à des positions mortes. Chacune
    /// pince une clause précise ; sans elles, élargir le prédicat ne ferait
    /// tomber aucun test.
    const VIVANTES: [(&str, &str); 8] = [
        // d3 est claire, d6 est sombre : un mat de connivence reste possible.
        (
            "un fou par camp, couleurs opposées",
            "8/8/3bk3/8/8/3BK3/8/8 w - - 0 1",
        ),
        // b1 claire, c1 sombre : les deux couleurs sont couvertes.
        (
            "deux fous du même camp, opposés",
            "8/8/4k3/8/8/4K3/8/1BB5 w - - 0 1",
        ),
        ("deux cavaliers", "8/8/4k3/8/8/3NKN2/8/8 w - - 0 1"),
        ("fou contre cavalier", "8/8/3nk3/8/8/3BK3/8/8 w - - 0 1"),
        // La clause des cavaliers : un seul suffit à tout rouvrir.
        ("un fou et un cavalier", "8/8/4k3/8/8/4K3/8/1B4N1 w - - 0 1"),
        ("un pion, qui promeut", "8/8/4k3/8/8/4KP2/8/8 w - - 0 1"),
        ("une tour mate seule", "8/8/4k3/8/8/4KR2/8/8 w - - 0 1"),
        ("une dame mate seule", "8/8/4k3/8/8/4KQ2/8/8 w - - 0 1"),
    ];

    #[test]
    fn les_positions_mortes_sont_reconnues() {
        for (nom, fen) in MORTES {
            assert!(
                is_insufficient_material(&board(fen)),
                "{nom} devrait être une position morte : {fen}"
            );
        }
    }

    #[test]
    fn les_positions_vivantes_ne_le_sont_pas() {
        for (nom, fen) in VIVANTES {
            assert!(
                !is_insufficient_material(&board(fen)),
                "{nom} n'est PAS une position morte : {fen}"
            );
        }
    }

    /// Le prédicat est une règle, pas une heuristique : il rend zéro **quel
    /// que soit le matériel apparent**. Sans cette assertion, le test
    /// précédent passerait encore si `evaluate` ignorait le prédicat.
    #[test]
    fn une_position_morte_vaut_zero() {
        for (nom, fen) in MORTES {
            assert_eq!(eval(&board(fen)), DRAW, "{nom} devrait valoir zéro : {fen}");
        }
    }

    /// Et le contraire : une position vivante garde son évaluation. Deux fous
    /// contre un roi seul valent largement une pièce ; rendre zéro serait la
    /// faute inverse, et elle coûterait des gains.
    #[test]
    fn une_position_vivante_garde_son_evaluation() {
        let deux_fous = eval(&board("8/8/4k3/8/8/4KBB1/8/8 w - - 0 1"));
        assert!(
            deux_fous > 600,
            "deux fous contre roi seul doivent rester gagnants, score rendu : {deux_fous}"
        );
        let tour = eval(&board("8/8/4k3/8/8/4KR2/8/8 w - - 0 1"));
        assert!(
            tour > 400,
            "une tour doit rester gagnante, score rendu : {tour}"
        );
    }

    /// Le prédicat n'a **aucune borne sur le nombre de pièces**, et c'est
    /// délibéré : trois fous de même couleur sur cinq pièces forment une
    /// position morte. Ma première version bornait à quatre et se trompait sur
    /// 29 positions de la confrontation à la vérité terrain. Ce test est ce
    /// qui empêche de réintroduire la borne « parce qu'elle est plus rapide ».
    #[test]
    fn aucune_borne_sur_le_nombre_de_pieces() {
        let cinq = board("8/7b/4k3/8/8/4K3/8/1B3B2 w - - 0 1");
        assert_eq!(cinq.occupied().len(), 5);
        assert!(is_insufficient_material(&cinq));
    }

    /// La clause des cavaliers, isolée. Même matériel que la position morte
    /// ci-dessus à un fou près, remplacé par un cavalier : le mat redevient
    /// constructible, donc la position n'est plus morte.
    #[test]
    fn un_seul_cavalier_rouvre_le_mat() {
        let deux_fous_clairs = board("8/8/4k3/8/8/4K3/8/1B3B2 w - - 0 1");
        assert!(is_insufficient_material(&deux_fous_clairs));
        let fou_et_cavalier = board("8/8/4k3/8/8/4K3/8/1B4N1 w - - 0 1");
        assert!(!is_insufficient_material(&fou_et_cavalier));
    }

    /// Le prédicat ne consulte aucun paramètre, et c'est ce qui le distingue
    /// du reste du fichier. Un jeu de valeurs entièrement nul ne doit rien y
    /// changer : une règle du jeu ne se règle pas.
    #[test]
    fn le_predicat_ne_depend_pas_des_parametres() {
        let mut nuls = Params::DEFAULT;
        nuls.set_from(&vec![0; Params::len()]);
        for (nom, fen) in MORTES {
            assert_eq!(
                evaluate(&board(fen), &nuls),
                DRAW,
                "{nom} vaut zéro même à paramètres nuls : {fen}"
            );
        }
    }

    /// Toutes les positions de ces tests sont validées par exécution avant
    /// d'être inscrites — une position dérivée de tête s'est révélée illégale
    /// trois fois sur ce projet. Voir le piège correspondant dans AGENTS.md.
    #[test]
    fn une_piece_qui_voit_plus_de_cases_vaut_plus() {
        // Même matériel, même camp, seule la case change. Sans terme de
        // mobilité les deux positions seraient jugées identiques, puisque les
        // tables piece-square notent la case et jamais ce que la pièce y voit.
        let centre = mobilite(&board("7k/8/8/8/3N4/8/8/K7 w - - 0 1"), Color::White);
        let coin = mobilite(&board("7k/8/8/8/8/8/8/KN6 w - - 0 1"), Color::White);
        assert!(
            centre.0 > coin.0 && centre.1 > coin.1,
            "cavalier au centre {centre:?} contre cavalier au coin {coin:?}"
        );

        let ouverte = mobilite(&board("7k/8/8/8/8/8/8/K3R3 w - - 0 1"), Color::White);
        let enfermee = mobilite(&board("7k/8/8/8/8/8/PPP5/KR6 w - - 0 1"), Color::White);
        assert!(
            ouverte.0 > enfermee.0,
            "tour libre {ouverte:?} contre tour enfermée {enfermee:?}"
        );

        let fou = mobilite(&board("7k/8/8/8/8/3B4/8/K7 w - - 0 1"), Color::White);
        assert!(
            fou.0 > 0,
            "un fou en pleine diagonale doit compter : {fou:?}"
        );
    }

    #[test]
    fn les_pions_et_le_roi_ne_comptent_pas_dans_la_mobilite() {
        // Leurs poids sont nuls et la boucle les saute : une position qui n'a
        // que des rois ne peut produire aucune mobilité. Si ce test tombe,
        // c'est qu'un terme s'est glissé là où il ne devrait pas.
        assert_eq!(
            mobilite(&board("8/8/8/8/8/8/8/K6k w - - 0 1"), Color::White),
            (0, 0)
        );
        assert_eq!(
            mobilite(
                &board("7k/pppppppp/8/8/8/8/PPPPPPPP/K7 w - - 0 1"),
                Color::White
            ),
            (0, 0)
        );
    }

    #[test]
    fn la_mobilite_se_compte_pour_les_deux_camps() {
        // Position initiale : parfaitement symétrique, donc les deux camps
        // doivent obtenir exactement la même mobilité — et elle doit être non
        // nulle, sans quoi le terme ne ferait rien du tout.
        let b = Board::default();
        let blancs = mobilite(&b, Color::White);
        let noirs = mobilite(&b, Color::Black);
        assert_eq!(blancs, noirs);
        assert!(blancs.0 > 0, "les cavaliers initiaux voient des cases");
    }

    #[test]
    fn le_danger_croit_plus_vite_que_le_nombre_dassaillants() {
        // C'est le cœur du terme : un attaquant isolé ne menace rien, quatre
        // pièces convergentes décident souvent la partie. Une somme linéaire
        // donnerait au premier le quart de ce que valent les quatre, ce qui
        // est faux. On vérifie donc la convexité, pas une valeur.
        let un = king_danger(2, &Params::DEFAULT);
        let deux = king_danger(4, &Params::DEFAULT);
        let quatre = king_danger(8, &Params::DEFAULT);
        assert!(
            deux - un < quatre - deux,
            "{un} {deux} {quatre} : pas convexe"
        );
        assert_eq!(
            king_danger(0, &Params::DEFAULT),
            0,
            "aucun assaillant, aucun danger"
        );
    }

    #[test]
    fn une_piece_qui_vise_le_roi_adverse_compte_comme_assaillante() {
        // Les poids attendus ne sont pas devinés : ils sont calculés par une
        // implémentation indépendante (python-chess) sur les mêmes positions,
        // puis inscrits ici. Une première version de ce test comparait deux
        // positions choisies de tête, et elle était fausse — la dame reléguée
        // en a1 visait toujours la zone par la longue diagonale.
        let poids = |fen: &str| activity(&board(fen), Color::White, &Params::DEFAULT).king_attack;

        // Dame en g5 : elle attaque g7, qui est dans la zone du roi noir.
        assert_eq!(poids("6k1/5ppp/8/6Q1/8/8/8/6K1 w - - 0 1"), 5);

        // Même dame en a1, mais un pion en d4 coupe la longue diagonale :
        // plus rien ne vise la zone.
        assert_eq!(poids("6k1/5ppp/8/8/3P4/8/8/Q5K1 w - - 0 1"), 0);

        // Cavalier en e5 et dame en g5 : deux assaillants, 2 + 5.
        assert_eq!(poids("6k1/5ppp/8/4N1Q1/8/8/8/6K1 w - - 0 1"), 7);
    }

    #[test]
    fn la_position_initiale_ne_met_aucun_roi_en_danger() {
        // Aucune pièce ne peut atteindre la zone adverse au premier coup :
        // si ce test tombait, la zone ou les attaques seraient mal calculées.
        let b = Board::default();
        assert_eq!(activity(&b, Color::White, &Params::DEFAULT).king_attack, 0);
        assert_eq!(activity(&b, Color::Black, &Params::DEFAULT).king_attack, 0);
    }

    /// Les valeurs attendues de ces tests sont calculées par une
    /// implémentation indépendante (python-chess) sur les mêmes positions,
    /// puis inscrites ici. Deux implémentations qui s'accordent écartent
    /// l'hypothèse d'une erreur de raisonnement partagée — et sur ce projet,
    /// quatre positions dérivées de tête se sont révélées fausses.
    #[test]
    fn la_structure_de_pions_est_comptee_correctement() {
        let p = |fen: &str| pawn_structure(&board(fen), Color::White, &Params::DEFAULT);

        // Position initiale : aucun pion passé, doublé ni isolé. Si l'un des
        // trois se déclenchait ici, la définition serait fausse.
        assert_eq!(
            p("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
            (0, 0)
        );

        // Un pion seul est À LA FOIS passé et isolé, par définition des deux :
        // 35 - 12 en milieu, 70 - 15 en finale. Ce n'est pas un artefact.
        assert_eq!(p("7k/8/8/3P4/8/8/8/7K w - - 0 1"), (23, 55));

        // Deux pions doublés en d2 et d3, tous deux isolés, tous deux passés.
        assert_eq!(p("7k/8/8/8/8/3P4/3P4/7K w - - 0 1"), (-19, -20));

        // Un pion adverse en d6 barre la colonne : le pion d2 n'est plus
        // passé, il ne reste que la pénalité d'isolement.
        assert_eq!(p("7k/8/3p4/8/8/8/3P4/7K w - - 0 1"), (-12, -15));

        // Deux pions voisins : aucun n'est isolé, les deux sont passés.
        assert_eq!(p("7k/8/8/8/8/8/2PP4/7K w - - 0 1"), (10, 20));
    }

    #[test]
    fn une_tour_est_payee_selon_sa_colonne() {
        let r = |fen: &str| rook_files(&board(fen), Color::White, &Params::DEFAULT);

        // Colonne d vide des deux côtés : ouverte.
        assert_eq!(r("7k/8/8/8/8/8/8/3R3K w - - 0 1"), (20, 10));
        // Un pion adverse en d7 : semi-ouverte, la tour voit loin mais bute.
        assert_eq!(r("7k/3p4/8/8/8/8/8/3R3K w - - 0 1"), (10, 5));
        // Notre propre pion en d2 bouche la colonne : rien.
        assert_eq!(r("7k/8/8/8/8/8/3P4/3R3K w - - 0 1"), (0, 0));
        // Position initiale : les huit pions bouchent tout.
        assert_eq!(
            r("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
            (0, 0)
        );
    }

    #[test]
    fn un_pion_passe_vaut_plus_en_avancant_en_finale() {
        // **Reformulé le 14 sept. 2026, et c'est une correction, pas un
        // assouplissement.** La version précédente testait `PASSED_MG`
        // isolément. Or la table piece-square du pion varie déjà avec la
        // rangée : ce qu'un pion passé rapporte réellement est la SOMME des
        // deux. Tester un composant, c'est tester autre chose que la
        // propriété.
        //
        // En finale la propriété est certaine — un pion passé vaut d'autant
        // plus qu'il approche de la promotion — et la somme doit croître
        // strictement. En milieu de partie elle ne l'est pas : un passé avancé
        // et non soutenu est loin de ses pièces et facile à bloquer, et
        // l'ajustement Texel du 14 sept. l'a d'ailleurs jugé négatif sur les
        // rangées médianes. On ne l'impose donc pas.
        let pawn_pst_mean = |table: &[i32; 64], relative: usize| {
            let row = 7 - relative;
            table[row * 8..row * 8 + 8].iter().sum::<i32>() / 8
        };
        let total_eg: Vec<i32> = (1..7)
            .map(|r| pawn_pst_mean(&PAWN_EG, r) + Params::DEFAULT.passed_eg[r])
            .collect();
        for window in total_eg.windows(2) {
            assert!(
                window[0] < window[1],
                "la valeur d'un pion passé doit croître en finale : {total_eg:?}"
            );
        }
    }

    #[test]
    fn les_parametres_font_un_aller_retour_exact() {
        // Si l'aplatissement et la reconstruction divergeaient, le tuner
        // écrirait ses résultats dans les mauvaises cases sans que rien ne le
        // signale. C'est le test qui rend cette faute impossible.
        let flat = Params::DEFAULT.to_vec();
        assert_eq!(flat.len(), Params::len());
        let mut rebuilt = Params::DEFAULT;
        rebuilt.set_from(&flat);
        assert_eq!(rebuilt, Params::DEFAULT);

        // Et toute valeur modifiée doit se retrouver à sa place.
        let mut changed = flat.clone();
        for (i, v) in changed.iter_mut().enumerate() {
            *v = i32::try_from(i).unwrap_or(0) - 400;
        }
        let mut params = Params::DEFAULT;
        params.set_from(&changed);
        assert_eq!(params.to_vec(), changed);
        assert_ne!(params, Params::DEFAULT);
    }

    #[test]
    fn le_nombre_de_parametres_est_celui_quon_croit() {
        // Un garde-fou contre l'ajout d'un champ oublié dans `visit` : si le
        // compte change sans qu'on l'ait voulu, ce test le dit.
        assert_eq!(
            Params::len(),
            825,
            "825 = 12 matériel + 2 fous + 16 passés + 8 pions/tours + 6 attaque + 1 échelle + 12 mobilité + 768 tables"
        );
    }

    #[test]
    fn les_valeurs_de_l_evaluation_ont_leur_empreinte() {
        // Un signe perdu dans une table ne casse aucune règle, et le banc ne le
        // voit que si son arbre passe par la case : à chaque changement de la
        // recherche, d'autres lui échappaient. L'empreinte les lit toutes.
        // Changer une valeur exprès la change : recopier alors la nouvelle ici,
        // comme la référence du banc.
        let empreinte = Params::DEFAULT
            .to_vec()
            .iter()
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, &value| {
                (hash ^ u64::from(value.cast_unsigned())).wrapping_mul(0x0100_0000_01b3)
            });
        assert_eq!(empreinte, 0xa944_ac2d_bc0f_38ba, "{empreinte:#018x}");
    }

    #[test]
    fn aucun_jeu_de_parametres_ne_fait_paniquer_levaluation() {
        // Les valeurs sont réglables, donc un tuner peut leur donner n'importe
        // quoi — y compris zéro à un diviseur. C'est exactement ce qui s'est
        // produit le 14 sept. 2026, et le moteur a paniqué. Un moteur ne doit
        // paniquer pour aucun jeu de paramètres.
        let board = Board::default();
        for value in [0, 1, -1, i32::MIN, i32::MAX] {
            let mut params = Params::DEFAULT;
            params.king_danger_scale = value;
            let score = evaluate(&board, &params);
            assert!(
                score.abs() < MATE_THRESHOLD,
                "échelle {value} : score {score} invraisemblable"
            );
        }

        // Et un jeu entièrement à zéro doit rendre une évaluation nulle, pas
        // une panique : c'est le cas dégénéré qu'un tuner peut atteindre.
        let mut zeroed = Params::DEFAULT;
        zeroed.set_from(&vec![0; Params::len()]);
        assert_eq!(evaluate(&board, &zeroed), 0);
    }

    #[test]
    fn la_position_initiale_est_equilibree() {
        assert_eq!(eval(&Board::default()), 0);
    }

    #[test]
    fn levaluation_est_symetrique_par_couleur() {
        // Même position, trait inversé : le score doit être opposé.
        let blancs: Board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            .parse()
            .unwrap();
        let noirs: Board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1"
            .parse()
            .unwrap();
        assert_eq!(eval(&blancs), -eval(&noirs));
    }

    #[test]
    fn une_dame_de_plus_vaut_environ_une_dame() {
        // Blancs sans dame contre Noirs complets, trait aux Noirs.
        let board: Board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNB1KBNR b KQkq - 0 1"
            .parse()
            .unwrap();
        // **Mesuré en PIONS, pas en centièmes absolus.** L'ajustement Texel
        // fixe librement l'échelle de l'évaluation : seules les valeurs
        // relatives ont un sens, et une borne absolue ne testerait que
        // l'échelle. Une dame vaut classiquement de huit à treize pions.
        let score = eval(&board);
        let pawn = Params::DEFAULT.mg_value[Piece::Pawn as usize];
        let in_pawns = f64::from(score) / f64::from(pawn);
        assert!(
            (8.0..=13.0).contains(&in_pawns),
            "une dame devrait valoir de huit à treize pions, obtenu {in_pawns:.1} ({score} pour un pion à {pawn})"
        );
    }

    #[test]
    fn le_roi_se_centralise_en_finale() {
        // Rois seuls avec un pion : phase nulle, donc table de finale.
        let centre: Board = "8/8/8/3K4/8/8/4P3/7k w - - 0 1".parse().unwrap();
        let coin: Board = "8/8/8/8/8/8/4P3/K6k w - - 0 1".parse().unwrap();
        assert!(
            eval(&centre) > eval(&coin),
            "le roi centralisé doit être mieux noté en finale"
        );
    }

    #[test]
    fn la_paire_de_fous_est_un_avantage() {
        let paire: Board = "4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1".parse().unwrap();
        let fou_et_cavalier: Board = "4k3/8/8/8/8/8/8/2B1KN2 w - - 0 1".parse().unwrap();
        assert!(eval(&paire) > eval(&fou_et_cavalier));
    }

    #[test]
    fn lindice_de_table_est_bien_mirore() {
        // e1 vue par les Blancs et e8 vue par les Noirs doivent donner le même
        // indice : c'est ce qui rend les tables symétriques.
        assert_eq!(
            pst_index(Square::E1, Color::White),
            pst_index(Square::E8, Color::Black)
        );
        assert_eq!(
            pst_index(Square::A2, Color::White),
            pst_index(Square::A7, Color::Black)
        );
        // La 1re rangée des Blancs est la dernière ligne de la table.
        assert_eq!(pst_index(Square::A1, Color::White), 56);
        assert_eq!(pst_index(Square::A8, Color::White), 0);
    }

    // -----------------------------------------------------------------
    // Géométrie de bitboards — trouvée par `tools/mutants.sh`.
    //
    // Ces trois fonctions ne portent pas des VALEURS mais des RÈGLES : quelles
    // cases sont devant un pion, quelles cases un fou voit, quel pion est
    // passé. Le SPRT ne peut pas en juger — il mesurerait un moteur qui joue
    // mal sans jamais dire pourquoi. Le reste d'`eval.rs` est du réglage, et
    // le figer par des tests coûterait de l'Elo ; ceci ne l'est pas.
    // -----------------------------------------------------------------

    #[test]
    fn les_cases_en_avant_dune_rangee_sont_exactes() {
        // `ahead_of` est le seul support de la détection de pion passé. Cinq
        // mutants y survivaient : le pas de huit cases par rangée, le décalage
        // d'une rangée, et le sens du décalage. Aucun n'aurait fait tomber un
        // test ; tous auraient rendu la prime de pion passé silencieusement
        // fausse.
        //
        // Valeurs relevées par exécution, jamais dérivées de tête.

        // Blanc : tout ce qui est STRICTEMENT au-dessus de la rangée.
        assert_eq!(ahead_of(0, Color::White).0, 0xffff_ffff_ffff_ff00);
        assert_eq!(ahead_of(6, Color::White).0, 0xff00_0000_0000_0000);
        assert_eq!(
            ahead_of(7, Color::White).0,
            0,
            "à la dernière rangée il n'y a plus rien devant — et le décalage \
             vaudrait 64, que Rust refuse"
        );

        // Noir : « devant » descend.
        assert_eq!(ahead_of(7, Color::Black).0, 0x00ff_ffff_ffff_ffff);
        assert_eq!(ahead_of(1, Color::Black).0, 0x0000_0000_0000_00ff);
        assert_eq!(ahead_of(0, Color::Black).0, 0);

        // La propriété qui donne son sens au reste : les deux sens sont
        // complémentaires, à la rangée elle-même près.
        for rank in 0..8 {
            let devant_blanc = ahead_of(rank, Color::White).0;
            let devant_noir = ahead_of(rank, Color::Black).0;
            let rangee = 0xffu64 << (8 * rank);
            assert_eq!(
                devant_blanc | devant_noir | rangee,
                u64::MAX,
                "rangée {rank} : les deux sens et la rangée couvrent l'échiquier"
            );
            assert_eq!(
                devant_blanc & devant_noir,
                0,
                "rangée {rank} : sans recouvrement"
            );
        }
    }

    #[test]
    fn un_fou_ne_voit_que_ses_diagonales() {
        // Supprimer le bras `Piece::Bishop` du filtre de mobilité faisait
        // tomber le fou dans le cas par défaut — celui de la DAME. Un fou
        // aurait alors compté ses cases comme une dame, en mobilité comme en
        // attaque du roi, sans qu'aucun test bronche.
        //
        // Les poids sont neutralisés sauf celui du fou : le test porte sur le
        // NOMBRE de cases vues, pas sur ce qu'elles valent.
        let b = board("4k3/8/8/8/3B4/8/8/4K3 w - - 0 1");
        let mut params = Params::DEFAULT;
        params.mobility = [(0, 0); Piece::NUM];
        params.mobility[Piece::Bishop as usize] = (1, 1);

        let a = activity(&b, Color::White, &params);
        assert_eq!(
            a.mobility_mg, 13,
            "un fou en d4 sur un échiquier vide voit ses deux diagonales, \
             sept cases plus six — pas les quatorze d'une tour en plus"
        );
    }

    #[test]
    fn un_pion_adverse_derriere_ne_bloque_pas_le_passage() {
        // Le corridor d'un pion passé est l'INTERSECTION de sa colonne avec
        // les adjacentes ET des cases devant lui. Remplacer ce `et` par un
        // `ou` élargit le corridor à tout l'échiquier ou presque : plus aucun
        // pion ne serait jamais passé, et la prime disparaîtrait en silence.
        //
        // La position le pince : le pion noir en d4 est sur une colonne
        // adjacente au pion blanc e5, mais DERRIÈRE lui.
        let b = board("4k3/8/8/4P3/3p4/8/8/4K3 w - - 0 1");
        assert_eq!(
            pawn_structure(&b, Color::White, &Params::DEFAULT),
            (23, 55),
            "e5 est passé malgré le pion noir en d4, qui est derrière"
        );
    }

    #[test]
    fn la_rangee_dun_pion_passe_se_compte_du_cote_du_pion() {
        // La prime croît avec l'avancement, donc elle s'indexe par la rangée
        // VUE DU CAMP DU PION. Pour les noirs c'est `7 - rank` ; remplacer la
        // soustraction par une division rendait une prime quelconque, et pour
        // un pion en rangée 0 une division par zéro.
        //
        // Deux pions noirs à deux rangées différentes, donc deux primes
        // différentes — c'est l'écart qui prouve que l'index suit la rangée.
        let avance = board("4k3/8/8/4p3/8/8/8/4K3 b - - 0 1");
        assert_eq!(
            pawn_structure(&avance, Color::Black, &Params::DEFAULT),
            (8, 25),
            "un pion noir en e5 est à trois rangées de la promotion"
        );

        let plus_avance = board("4k3/8/8/4P3/3p4/8/8/4K3 w - - 0 1");
        let (mg_avance, _) = pawn_structure(&avance, Color::Black, &Params::DEFAULT);
        let (mg_plus, _) = pawn_structure(&plus_avance, Color::Black, &Params::DEFAULT);
        assert!(
            mg_plus > mg_avance,
            "d4 est plus près de la promotion que e5 pour les noirs : \
             {mg_plus} doit dépasser {mg_avance}"
        );
    }

    #[test]
    fn toutes_les_tables_sont_completes() {
        for table in Params::DEFAULT
            .pst_mg
            .iter()
            .chain(Params::DEFAULT.pst_eg.iter())
        {
            assert_eq!(table.len(), 64);
        }
    }
}
