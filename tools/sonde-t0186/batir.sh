#!/usr/bin/env bash
# batir.sh <sortie> <liste> : un binaire AVX2 par ligne « nom SR_X=1 … », quatre ouvriers, chacun son dossier de compilation.
o=$1; L=$2; R=$(git rev-parse --show-toplevel); mkdir -p "$o"; export RUSTFLAGS="-C target-cpu=x86-64-v3"; cd "$R" || exit 9
ouvrier(){ awk -v k="$1" 'NF && (NR-1)%4==k' "$L" | while read -r n v; do
  if env ${v:-X=1} CARGO_TARGET_DIR="$o/cible$1" CARGO_BUILD_JOBS=1 cargo build --release -q --bin shallowred 2> "$o/$n.err"; then cp "$o/cible$1/release/shallowred" "$o/$n"; else echo "ÉCHEC $n"; fi; done; }
for k in 0 1 2 3; do ouvrier $k & done; wait; ls "$o" | grep -v 'cible\|err' | wc -l
