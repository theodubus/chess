#!/usr/bin/env bash
#
# Le verrou de Cargo de chaque espace de travail à part suit-il le moteur ?
#
#   tools/verrous.sh            # tools/nnue-train et ui/wasm
#   tools/verrous.sh <racine>   # les mêmes, dans une copie du dépôt
#
# `tools/nnue-train` et `ui/wasm` dépendent du moteur par chemin, mais ont leur
# propre `Cargo.lock`. Une dépendance ajoutée à `engine/Cargo.toml` sans mettre
# à jour l'un des deux casse tout `cargo … --locked` qui le lit : la séance
# d'entraînement sur la carte de Théo, `nnue-train.yml` et `pages.yml`, ce
# dernier après la fusion seulement (B-0151, vu le 22 déc. 2026).
#
# `cargo metadata --locked` résout les dépendances et refuse un verrou qui
# devrait changer, sans rien compiler. Il lit `ui/`, il n'y écrit rien.

set -uo pipefail
export LC_ALL=C.UTF-8

RACINE="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
ESPACES=(tools/nnue-train ui/wasm)
JOURNAL="$(mktemp)"
trap 'rm -f "$JOURNAL"' EXIT

retard=0
for espace in "${ESPACES[@]}"; do
  if [ ! -f "$RACINE/$espace/Cargo.toml" ]; then
    echo "ÉCHEC   $espace : Cargo.toml introuvable, rien n'a été vérifié"
    retard=1
  elif cargo metadata --locked --format-version 1 \
         --manifest-path "$RACINE/$espace/Cargo.toml" > /dev/null 2> "$JOURNAL"; then
    echo "ok      $espace/Cargo.lock suit le moteur"
  else
    # Un verrou en retard et un réseau coupé échouent tous deux ici : le message
    # de cargo dit lequel, donc il s'imprime en entier.
    echo "ÉCHEC   $espace : cargo refuse son Cargo.lock"
    sed 's/^/        | /' "$JOURNAL"
    echo "        S'il est en retard : cargo metadata --format-version 1 --manifest-path $espace/Cargo.toml > /dev/null, puis commiter $espace/Cargo.lock."
    retard=1
  fi
done
exit "$retard"
