#!/usr/bin/env bash
# batir.sh <arbre sondé> <dossier de sortie> : un binaire par forme de T-0178,
# quatre compilations de front, chacune son dossier. L'arbre porte la rustine
# des formes, puis `compteurs.py` par-dessus. Le rejeu : `rejeu.py` et `lire.py`
# de `t0172-sonde-compteurs.patch`, sur le corpus de `t0134-sonde-reductions.patch`.
set -u
ARBRE=$1; S=$2; mkdir -p $S/bins $S/t
cat > $S/formes <<'F'
temoin
matnul SR_EXT_MATE_THREAT=1
uniq SR_EXT_ONLY_REPLY=1
repv SR_EXT_RECAPTURE=1
rep SR_EXT_RECAPTURE=2
pion7 SR_EXT_PAWN_SEVENTH=1
bm SR_EXT_NULL_REFUTATION=1
double SR_SINGULAR_DOUBLE_MARGIN=12
triple SR_SINGULAR_DOUBLE_MARGIN=12 SR_SINGULAR_TRIPLE_MARGIN=100
materiel SR_EVAL_MATERIAL_BASE=230
optim SR_OPTIMISM=10
optim114 SR_OPTIMISM=114
F
un() { local nom=$1; shift; cd $ARBRE && env "$@" RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build -q --release --bin shallowred --target-dir $S/t/$nom > $S/$nom.blog 2>&1 && cp $S/t/$nom/release/shallowred $S/bins/$nom; echo "$nom code=$?"; }
export -f un; export S ARBRE
xargs -P4 -L1 bash -c 'un "$@"' _ < $S/formes
sha256sum $S/bins/* | awk '{print $1}' | sort | uniq -d | wc -l
