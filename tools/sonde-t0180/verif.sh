#!/usr/bin/env bash
# verif.sh <copie> <dossier des journaux> : les étapes de tools/verify.sh en trois groupes simultanés.
cd "$1" || exit 9; L=$2; mkdir -p "$L"; rm -f "$L"/*.rc
pas(){ n=$1; shift; "$@" > "$L/$n.log" 2>&1; echo $? > "$L/$n.rc"; }
pas rapide tools/verify.sh --rapide &
( pas release cargo test --workspace --release; pas acceptation cargo test --workspace --release -- --ignored; pas bench cargo run --release --bin shallowred -- bench 7 ) &
( pas verrous-test tools/verrous-test.sh; pas verrous tools/verrous.sh; pas lot python3 tools/mesure-lot-test.py; pas file python3 tools/file-des-matchs-test.py; pas hooks tools/verify-hooks.sh ) &
wait; grep -H . "$L"/*.rc; [ "$(ls "$L"/*.rc | wc -l)" = 9 ] && ! grep -qv '^0$' <(cat "$L"/*.rc)
