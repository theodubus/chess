import sys
d=sys.argv[1]  # l'arbre de travail qui porte la rustine des formes
p=d+'/engine/src/search.rs'; s=open(p).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a)
    s=s.replace(a,b)
r("""/// Un entier écrit en décimal, lu À LA COMPILATION""","""// SONDE jetable (T-0178) — ne jamais fusionner. Les compteurs de l'écran, au
// format du rejoueur de `t0134-sonde-reductions.patch` : 0 coupures bêta ; 1
// dont au premier coup cherché ; 2 décisions de LMR ; 3 la somme de leurs
// réductions, en plis ; 4 nœuds de `search_node` ; 5 extensions de la forme.
pub static SONDES: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
fn sonde(i: usize, n: u64) {
    SONDES[i].fetch_add(n, Ordering::Relaxed);
}

/// Un entier écrit en décimal, lu À LA COMPILATION""")
r("""        self.nodes += 1;
        if self.should_abort() {
            return 0;
        }

        let key = board.hash();
        let ply_i32 = i32::try_from(ply).unwrap_or(0);
        let hit = self.tt.probe(key, ply_i32);

        // Coupure par la table, jamais à la racine""","""        self.nodes += 1;
        sonde(4, 1);
        if self.should_abort() {
            return 0;
        }

        let key = board.hash();
        let ply_i32 = i32::try_from(ply).unwrap_or(0);
        let hit = self.tt.probe(key, ply_i32);

        // Coupure par la table, jamais à la racine""")
r("""        let depth = depth + node_extension;
""","""        let depth = depth + node_extension;
        sonde(5, u64::from(node_extension > 0));
""")
r("""            if extension == 0 && may_extend {""","""            sonde(5, u64::from(extension > 1));
            if extension == 0 && may_extend {""")
r("""                    i32::from(retakes || EXT_PAWN_SEVENTH > 0 && pushes_to_seventh(board, mv));
""","""                    i32::from(retakes || EXT_PAWN_SEVENTH > 0 && pushes_to_seventh(board, mv));
                sonde(5, u64::from(extension > 0));
""")
r("""            let doubled = u32::from(extension > 1);
""","""            if quiet
                && !in_check
                && child.checkers().is_empty()
                && depth >= LMR_MIN_DEPTH
                && index >= LMR_FIRST_REDUCED
            {
                sonde(2, 1);
                sonde(3, reduction as u64);
            }
            let premier = first;
            let doubled = u32::from(extension > 1);
""")
r("""                    if alpha >= beta {
                        // Un coup tranquille qui""","""                    if alpha >= beta {
                        sonde(0, 1);
                        sonde(1, u64::from(premier));
                        // Un coup tranquille qui""")
open(p,'w').write(s)
p=d+'/engine/src/uci.rs'; s=open(p).read()
r("""            let ponder = best.and_then(|mv| search.ponder_move(position.board(), mv));
""","""            let ponder = best.and_then(|mv| search.ponder_move(position.board(), mv));
            {
                let v: Vec<String> = crate::search::SONDES
                    .iter()
                    .map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed).to_string())
                    .collect();
                send(&format!("info string sonde-ecran2 {}", v.join(" ")));
            }
""")
open(p,'w').write(s)
