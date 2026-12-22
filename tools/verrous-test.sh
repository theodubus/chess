#!/usr/bin/env bash
#
# Éprouve `tools/verrous.sh` sur un dépôt fabriqué, sans réseau : un moteur sans
# dépendance et les deux espaces de travail qui le prennent par chemin. La
# branche qui compte est son REFUS, qu'aucun usage normal n'exécute.

set -uo pipefail
export LC_ALL=C.UTF-8 CARGO_NET_OFFLINE=true

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
echecs=0

crate() { # <dossier> <nom> <lignes de dépendances>
  mkdir -p "$TMP/$1/src"
  : > "$TMP/$1/src/lib.rs"
  printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n\n[dependencies]\n%s\n' \
    "$2" "$3" > "$TMP/$1/Cargo.toml"
}

verrouiller() { cargo generate-lockfile --manifest-path "$TMP/$1/Cargo.toml" 2> /dev/null; }

attendre() { # <ce que le cas vérifie> <code attendu> <texte attendu dans la sortie>
  local sortie code
  sortie="$("$ROOT/tools/verrous.sh" "$TMP" 2>&1)"
  code=$?
  if [ "$code" -eq "$2" ] && grep -qF -- "$3" <<< "$sortie"; then
    echo "ok      $1"
  else
    echo "ÉCHEC   $1 : code $code, $2 attendu, « $3 » attendu dans :"
    sed 's/^/        | /' <<< "$sortie"
    echecs=$((echecs + 1))
  fi
}

crate neuve neuve ""
crate engine moteur ""
crate tools/nnue-train entraineur 'moteur = { path = "../../engine" }'
crate ui/wasm web 'moteur = { path = "../../engine" }'
verrouiller tools/nnue-train
verrouiller ui/wasm
attendre "deux verrous à jour passent" 0 "ok      ui/wasm/Cargo.lock suit le moteur"

# La faute gardée : une dépendance ajoutée au moteur, aucun verrou mis à jour.
crate engine moteur 'neuve = { path = "../neuve" }'
attendre "les deux en retard : l'entraîneur est nommé" 1 "ÉCHEC   tools/nnue-train : cargo refuse son Cargo.lock"
attendre "les deux en retard : la version web est nommée" 1 "ÉCHEC   ui/wasm : cargo refuse son Cargo.lock"

# Un seul en retard suffit, de chaque côté : le contrôle ne s'arrête pas au
# premier, et le code d'un échec n'est pas effacé par le succès qui suit.
verrouiller ui/wasm
attendre "seul l'entraîneur en retard" 1 "ok      ui/wasm/Cargo.lock suit le moteur"
verrouiller tools/nnue-train
attendre "les deux remis à jour" 0 "ok      tools/nnue-train/Cargo.lock suit le moteur"
crate autre autre ""
crate engine moteur $'neuve = { path = "../neuve" }\nautre = { path = "../autre" }'
verrouiller tools/nnue-train
attendre "seule la version web en retard" 1 "ok      tools/nnue-train/Cargo.lock suit le moteur"

# Une dépendance RETIRÉE laisse au verrou une entrée de trop, que `cargo build
# --locked` accepte (essayé le 22 déc. 2026) : rien n'en casse, rien n'échoue.
verrouiller ui/wasm
crate engine moteur ""
attendre "une entrée de trop n'est pas un retard" 0 "ok      ui/wasm/Cargo.lock suit le moteur"

# Un contrôle qui ne trouve plus ce qu'il garde ne passe pas pour un succès.
rm -r "$TMP/ui"
attendre "un espace de travail disparu échoue" 1 "rien n'a été vérifié"

[ "$echecs" -eq 0 ] || { echo "$echecs cas en échec"; exit 1; }
echo "tous les cas passent"
