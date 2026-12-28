#!/usr/bin/env bash
# batir.sh <sortie> : un binaire AVX2 par forme du septième lot, dans <sortie>/<forme>. Un dossier de compilation par copie : partagé entre deux copies, cargo rend le binaire de l'autre.
o=$1; mkdir -p "$o"; export RUSTFLAGS="-C target-cpu=x86-64-v3"
while read -r n v; do env ${v:-X=1} CARGO_TARGET_DIR="$o/cible" cargo build --release -q --bin shallowred && cp "$o/cible/release/shallowred" "$o/$n"; done <<'F'
eteint
ev1 SR_QS_EVASIONS=1
ev2 SR_QS_EVASIONS=2
ev3 SR_QS_EVASIONS=3
hp3 SR_HISTORY_PRUNE=3000
hp5 SR_HISTORY_PRUNE=5000
nte SR_NULL_MOVE_TABLE_EVAL=1
deep60 SR_LMR_DEEPER=60
deep120 SR_LMR_DEEPER=120
learn SR_LMR_LEARNS=1
fph40 SR_FP_HISTORY=40
F
