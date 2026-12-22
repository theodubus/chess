#!/usr/bin/env bash
# La séance de B-0148 sur la carte de Théo, sans surveillance (T-0103, L-0062) :
# un réseau, et un second si la carte reste libre une nuit de plus, chacun à
# UN levier —
#   n10r16h512f — n10r16h512e, le réseau qui joue (F-0007), refait sur la
#           tranche de B-0024 seule : les 191 jobs appris de
#           `tools/b24-jobs.tsv`, étiquetés par N10r16h512 à 1 250 nœuds. Le
#           volume est le même à 3 % près : le levier est l'étiqueteur.
#   n10r16h512g — le même, les 79 jobs de B-0023 à 1 250 nœuds
#           (`tools/b23-jobs.tsv`) en plus : × 1,43 de volume, le levier
#           contre n10r16h512f. Seulement au mode `deux`.
# Et rien d'autre : l'architecture de `main` sans une ligne changée, la
# recette en étapes de n10r16h512e (`tools/seance-b139.sh`), 800 superlots, le
# lot de 16 384 positions. Le plan, les attendus et la suite :
# J-2026-12-22-AA. Chaque réseau est commité et poussé seul sur
# `reseau/b148` dès qu'il passe TOUS ses contrôles.
#
#   bash tools/seance-b148.sh essai          # contrôles, données, l'essai court
#   bash tools/seance-b148.sh tout           # n10r16h512f, ~17 h 30 de carte
#   bash tools/seance-b148.sh tout veille    # puis met la machine en veille
#   bash tools/seance-b148.sh deux [veille]  # n10r16h512f s'il n'est pas déjà
#                                            # poussé, puis n10r16h512g : ~17 h 30 chacun
#
# LES DONNÉES de la tranche se téléchargent au premier lancement : 62 Go
# d'artefacts, 71 une fois décompressés. Celles de B-0023, 26 Go, ne se
# retéléchargent pas si elles sont encore à leur place. La mise en veille est
# bloquée dès le téléchargement, à l'essai aussi.
#
# L'ESSAI COURT passe les quatre étapes, d'un superlot chacune : il relit
# chaque octet des données, bâtit l'entraîneur, vérifie la taille du fichier
# qu'il écrit et la recette qu'il imprime, ligne entière, et ANNONCE LA DURÉE
# du vrai — son premier superlot, fois 800, fois 0,87.
#
# L'ENTRAÎNEUR LIT L'ARCHITECTURE DANS LE MOTEUR (`ARCH` de
# `shallowred::nnue`) : il se bâtit dans un `git worktree` au `main` du début
# de la séance, vérifié identique à `main`, `ARCH` à seize seaux de roi, huit
# sorties et sans couches denses, et dans le dossier de compilation de
# l'arbre de `main`, `target`, celui des séances précédentes : jamais le
# dépôt édité pendant qu'il tourne. Les deux réseaux ont le même arbre, donc
# le même binaire. Le script lui-même tourne sur une copie hors du dépôt,
# que git ne touche pas : bash le lit au fil de l'eau, et le `git pull` du
# début ou le passage sur `reseau/b148` pourraient le changer sous lui.
#
# Tout vit sous `~/shallowred/` (Théo, 22 oct.). Relancé après une
# interruption, il reprend où il s'est arrêté : le téléchargement au job qui
# manque, l'entraînement au réseau qui n'est pas fini — un réseau refusé par
# l'entraîneur ou par un contrôle, ou laissé à moitié par une coupure, est mis
# de côté avec sa sortie, jamais effacé, et la relance le refait —, et il
# saute ce qui est déjà poussé.
set -uo pipefail

RACINE=${RACINE:-$HOME/shallowred}
DEPOT=${DEPOT:-$(cd "$(dirname "$0")/.." && pwd)}
DONNEES=${DONNEES:-$RACINE/donnees}
TRAVAIL=${TRAVAIL:-$RACINE/seances/b148}
MODE=${1:-tout}
VEILLE=${2:-}

usage() {
  echo "usage : $0 [essai|tout|deux] [veille]" >&2
  exit 2
}
case "$MODE" in essai | tout | deux) ;; *) usage ;; esac
case "$VEILLE" in "" | veille) ;; *) usage ;; esac
mkdir -p "$TRAVAIL"

# Sur une copie hors du dépôt, une seule fois.
if [ "${SEANCE_B148_COPIE:-}" != 1 ]; then
  cp "$0" "$TRAVAIL/seance-b148.sh" || exit 1
  DEPOT=$DEPOT SEANCE_B148_COPIE=1 exec bash "$TRAVAIL/seance-b148.sh" "$@"
fi

NN=$DEPOT/tools/nnue-train

# Les réseaux du mode, dans l'ordre de la séance.
case "$MODE" in deux) NOMS=(n10r16h512f n10r16h512g) ;; *) NOMS=(n10r16h512f) ;; esac
# L'architecture de `main`, celle du réseau qui joue : le bloc `ARCH`
# d'`engine/src/nnue.rs`, ligne à ligne, et sa largeur. Une autre, et ce
# script n'est plus le bon.
ARCH_ATTENDUE='pub const ARCH: Arch = Arch {
    king_buckets: Some(KING_BUCKETS_16),
    output_buckets: 8,
    layers: None,
};'
LARGEUR_ATTENDUE='pub const HIDDEN: usize = 512;'
# Ce que l'entraîneur écrit : l'identifiant de bullet (`net_id`), et la
# taille du fichier CALCULÉE À LA MAIN par `Arch::bytes` :
# 2 × (768 × 16 × 512 + 512 + 8 × 1 025) = 12 600 336 octets, 12 600 384
# bourrés au multiple de 64 — celle de n10r16h512e, que bullet a écrit.
IDENTIFIANT=768x16hm-512-s8
TAILLE=12600384
SUPERLOTS=800
# L'essai court : un superlot par étape.
SUPERLOTS_ESSAI=4
# Les étapes, celles de n10r16h512e,
# `SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN` : la chauffe qui monte puis
# redescend au poids 0,2, puis le pas de 1e-3 à 1e-6 et le poids de 0,2 à 0,5,
# puis le résultat seul au pas de 1e-5 à 1e-7.
ETAPES=(36:1e-4:5e-3:0.2:0.2 36:5e-3:1e-4:0.2:0.2 582:1e-3:1e-6:0.2:0.5 146:1e-5:1e-7:1:1)
levier_de() {
  case $1 in
  n10r16h512f) echo "l'étiqueteur : la tranche de B-0024 seule, à la recette et à l'architecture de n10r16h512e" ;;
  n10r16h512g) echo "le volume contre n10r16h512f : la tranche de B-0024 et B-0023 à 1 250 nœuds" ;;
  esac
}
arguments_de() { # vrai|essai → les arguments de la recette
  local e
  case $1 in
  vrai) for e in "${ETAPES[@]}"; do printf -- '--etape %s ' "$e"; done ;;
  essai) for e in "${ETAPES[@]}"; do printf -- '--etape 1:%s ' "${e#*:}"; done ;;
  esac
}

# Les lignes de recette que l'entraîneur imprime, exigées ENTIÈRES : un
# réglage mal passé ne fait rien planter, il entraîne un autre réseau.
# Celles du vrai sont dans la sortie réelle de n10r16h512e, au caractère près ;
# celles de l'essai, relevées sur le programme le 18 déc. 2026 (T-0083).
recette_de() { # vrai|essai → les lignes attendues, une par ligne
  case $1 in
  vrai)
    printf '%s\n' '  800 superlots en 4 étapes, perte ^2, lot 16384, ply ≥ 16' \
      '  étape 1 : 36 superlots, pas 1e-4 → 5e-3, wdl 0.2 → 0.2' \
      '  étape 2 : 36 superlots, pas 5e-3 → 1e-4, wdl 0.2 → 0.2' \
      '  étape 3 : 582 superlots, pas 1e-3 → 1e-6, wdl 0.2 → 0.5' \
      '  étape 4 : 146 superlots, pas 1e-5 → 1e-7, wdl 1 → 1'
    ;;
  essai)
    printf '%s\n' '  4 superlots en 4 étapes, perte ^2, lot 16384, ply ≥ 16' \
      '  étape 1 : 1 superlots, pas 1e-4 → 5e-3, wdl 0.2 → 0.2' \
      '  étape 2 : 1 superlots, pas 5e-3 → 1e-4, wdl 0.2 → 0.2' \
      '  étape 3 : 1 superlots, pas 1e-3 → 1e-6, wdl 0.2 → 0.5' \
      '  étape 4 : 1 superlots, pas 1e-5 → 1e-7, wdl 1 → 1'
    ;;
  esac
}
# Les étapes et les lignes exigées, deux écritures de la même recette,
# confrontées avant de rien lancer : une faute de frappe dans l'une ne se
# verrait sinon qu'au bout des 17 h, l'essai court ne passant qu'un superlot
# par étape.
recette_coherente() {
  local e n=0 i=0 total=0 lignes
  lignes=$(printf '  %s superlots en %s étapes, perte ^2, lot 16384, ply ≥ 16\n' "$SUPERLOTS" "${#ETAPES[@]}"
    for e in "${ETAPES[@]}"; do
      i=$((i + 1))
      IFS=: read -r n a b c d <<<"$e"
      printf '  étape %s : %s superlots, pas %s → %s, wdl %s → %s\n' "$i" "$n" "$a" "$b" "$c" "$d"
    done)
  for e in "${ETAPES[@]}"; do total=$((total + ${e%%:*})); done
  [ "$total" = "$SUPERLOTS" ] && [ "$lignes" = "$(recette_de vrai)" ]
}

# Les données de chaque réseau, « génération<tab>vagues<tab>budget » par
# ligne, les jobs appris seuls ; leur nombre et leurs parties:positions,
# comptés sur les registres le 22 déc. 2026. Un autre compte dirait d'autres
# données que celles du plan.
ensembles_de() {
  printf 'b24\t*\t*\n'
  [ "$1" != n10r16h512g ] || printf 'b23\t*\t1250\n'
}
attendu_de() { case $1 in n10r16h512f) echo 159607764:16817294266 ;; n10r16h512g) echo 227195666:23999771161 ;; esac; }
jobs_attendus_de() { case $1 in n10r16h512f) echo 191 ;; n10r16h512g) echo 270 ;; esac; }
# La durée du vrai, écrite avant : n10r16h512e a pris 78,8 s par superlot en
# moyenne, 89,2 au premier — d'où le 0,87 qui passe du premier à la moyenne.
DUREE_ATTENDUE="~17 h 10 à 17 h 55, celle de n10r16h512e à 2 % près"
BRANCHE=reseau/b148
# 80 points de sauvegarde de ~118 Mo par réseau — l'état de l'optimiseur,
# `raw.bin`, `quantised.bin` —, soit ~9,4 Go : 12 Go réservés pour chacun, en
# Kio.
PLACE_POINTS=12582912

# Personne pour taper un mot de passe : un push qui en demanderait un échoue
# au lieu d'attendre, et le réseau reste sur le disque.
export GIT_TERMINAL_PROMPT=0
export GIT_SSH_COMMAND=${GIT_SSH_COMMAND:-ssh -o BatchMode=yes}

RESUME=$TRAVAIL/resume.txt
printf '\n=== %s ===\n' "$(date)" >>"$RESUME"
dire() { printf '%s  %s\n' "$(date '+%d/%m %H:%M')" "$*" | tee -a "$RESUME"; }
git_d() { git -C "$DEPOT" "$@"; }

INHIBE=
ARMEE=
fin() {
  # Le blocage levé AVANT la veille : tant qu'il tient, elle serait refusée.
  if [ -n "$INHIBE" ]; then
    kill "$INHIBE" 2>/dev/null
    wait "$INHIBE" 2>/dev/null
  fi
  # Jamais laisser le dépôt sur la branche des réseaux.
  [ "$(git_d branch --show-current 2>/dev/null)" = main ] || git_d switch -q main 2>/dev/null
  if [ -n "$ARMEE" ]; then
    dire "mise en veille"
    systemctl suspend || dire "ÉCHEC de la mise en veille — systemctl suspend a refusé"
  fi
}
trap fin EXIT

# ---- 0. Les contrôles d'avant : un seul écart arrête tout.
ECHEC=0
verifier() {
  local message=$1
  shift
  if "$@" >/dev/null 2>&1; then dire "ok      $message"; else
    dire "ÉCHEC   $message"
    ECHEC=1
  fi
}
cuda_present() { ls "$CUDA_PATH"/lib64/lib{cudart,nvrtc,cublas}.so; }
place_libre() { [ "$(df -Pk "$1" | awk 'NR == 2 {print $4}')" -ge "$2" ]; }
distante() { [ -n "$(git_d ls-remote --heads origin "$1")" ]; }
locale() { git_d show-ref --verify --quiet "refs/heads/$1"; }
# « 13.2 » → 1302, pour comparer deux versions de CUDA.
version_cuda() { awk -F. 'NF >= 2 && $1 ~ /^[0-9]+$/ && $2 ~ /^[0-9]+$/ {print $1 * 100 + $2}'; }
# L'architecture d'un arbre : le bloc `ARCH` et la largeur, ceux de `main`.
architecture_attendue() { # dossier de l'arbre
  [ "$(sed -n '/^pub const ARCH: Arch = Arch {$/,/^};$/p' "$1/engine/src/nnue.rs")" = "$ARCH_ATTENDUE" ] &&
    [ "$(grep -cxF -- "$LARGEUR_ATTENDUE" "$1/engine/src/nnue.rs")" = 1 ]
}

dire "séance B-0148, mode $MODE — dépôt $DEPOT"
verifier "le dépôt, sans fichier suivi modifié" git_d diff --quiet HEAD --
if git_d fetch -q origin && git_d switch -q main && git_d pull -q --ff-only; then
  dire "ok      main à jour (fetch, switch, pull --ff-only)"
  # La copie qui tourne est celle d'avant le pull : si main en apporte une
  # autre, c'est elle qu'il faut lancer.
  if ! cmp -s "$DEPOT/tools/seance-b148.sh" "$0"; then
    dire "ARRÊT : main apporte une autre version de ce script — relancer la même commande, rien n'a été lancé."
    exit 1
  fi
else
  dire "ÉCHEC   main à jour (fetch, switch, pull --ff-only)"
  ECHEC=1
fi
BASE=$(git_d rev-parse main)
verifier "l'architecture de main, celle du réseau qui joue : seize seaux, huit sorties, sans couches, largeur 512" \
  architecture_attendue "$DEPOT"
verifier "la recette du script, ses étapes et ses lignes exigées d'accord : $SUPERLOTS superlots en ${#ETAPES[@]} étapes" \
  recette_coherente
verifier "gh, connecté à GitHub" gh auth status
# Le toolkit : CUDA_PATH s'il a ses bibliothèques, sinon le 13.2 de F-0020 ;
# et jamais plus récent que ce que le pilote accepte — un CUDA_PATH sur le
# 13.4, posé à côté, céderait la place au 13.2 s'il est là.
CUDA_REPLI=${CUDA_REPLI:-/usr/local/cuda-13.2}
if [ -z "${CUDA_PATH:-}" ] || ! cuda_present >/dev/null 2>&1; then
  export CUDA_PATH=$CUDA_REPLI
fi
version_toolkit() {
  grep -A2 '"cuda"' "$1/version.json" 2>/dev/null | grep -o '"version" *: *"[0-9.]*"' | head -1 |
    grep -o '[0-9][0-9.]*' | version_cuda
}
PILOTE=$(nvidia-smi 2>/dev/null | grep -o 'CUDA Version: *[0-9.]*' | head -1 | grep -o '[0-9.]*$' | version_cuda)
TOOLKIT=$(version_toolkit "$CUDA_PATH")
if [ -n "$PILOTE" ] && [ -n "$TOOLKIT" ] && [ "$TOOLKIT" -gt "$PILOTE" ] && [ "$CUDA_PATH" != "$CUDA_REPLI" ] &&
  CUDA_PATH=$CUDA_REPLI cuda_present >/dev/null 2>&1; then
  dire "ATTENTION : $CUDA_PATH est plus récent que le pilote — $CUDA_REPLI pris à la place"
  export CUDA_PATH=$CUDA_REPLI
  TOOLKIT=$(version_toolkit "$CUDA_PATH")
fi
# Le toolkit de CUDA_PATH en tête : sinon le moteur peut charger la libnvrtc
# d'un autre toolkit installé à côté (F-0020).
case ":${LD_LIBRARY_PATH:-}:" in
*":$CUDA_PATH/lib64:"*) ;;
*) export LD_LIBRARY_PATH=$CUDA_PATH/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH} ;;
esac
verifier "CUDA : cudart, nvrtc, cublas sous $CUDA_PATH" cuda_present
if [ -n "$PILOTE" ] && [ -n "$TOOLKIT" ]; then
  verifier "le toolkit de CUDA ($TOOLKIT) pas plus récent que le pilote ($PILOTE)" test "$TOOLKIT" -le "$PILOTE"
else
  dire "ATTENTION : versions de CUDA non lues (pilote « $PILOTE », toolkit « $TOOLKIT ») — l'essai court le dira"
fi
verifier "cargo, installé par rustup (la toolchain épinglée)" command -v rustup
verifier "cargo" command -v cargo
if [ "$VEILLE" = veille ]; then
  if busctl call org.freedesktop.login1 /org/freedesktop/login1 \
    org.freedesktop.login1.Manager CanSuspend 2>/dev/null | grep -qx 's "yes"'; then
    dire "ok      la veille possible sans mot de passe"
  else
    dire "ATTENTION : la veille demanderait un mot de passe ou est impossible — la séance ira au bout, la machine restera allumée"
  fi
fi
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : un contrôle d'avant a échoué, rien n'a été lancé."
  exit 1
fi

# Les réseaux déjà poussés : rien à refaire, ni données ni essai.
ID=$IDENTIFIANT-$SUPERLOTS
pousse() { git_d cat-file -e "origin/$BRANCHE:reseaux/$1-$ID.bin" 2>/dev/null; }
git_d fetch -q origin
if [ "$MODE" != essai ]; then
  A_FAIRE=()
  for nom in "${NOMS[@]}"; do
    if pousse "$nom"; then dire "déjà poussé  $nom — rien à refaire"; else A_FAIRE+=("$nom"); fi
  done
  if [ "${#A_FAIRE[@]}" = 0 ]; then
    dire "FIN : ok — tout est sur $BRANCHE, rien à refaire"
    exit 0
  fi
  NOMS=("${A_FAIRE[@]}")
fi

# ---- 1. Les données : chaque job appris de chaque réseau, dans l'ordre de
# lancement, sous `$DONNEES/<génération>/<run>` — les chemins des séances
# précédentes ; les comptes sommés sur les registres, les colonnes trouvées
# par leur nom — elles ne sont pas au même rang d'une génération à l'autre —,
# et confrontés à ceux du plan.
jobs_de() { # génération, vagues, budget → « run parties positions octets »
  awk -F'\t' -v v="$2" -v b="$3" '
    /^#/ { next }
    $1 == "run" { for (i = 1; i <= NF; i++) c[$i] = i; next }
    {
      if ($c["role"] != "appris") next
      if (v != "*") { split(v, r, "-"); if ($c["vague"] < r[1] || $c["vague"] > r[2]) next }
      if (b != "*" && $c["noeuds"] != b) next
      print $1, $c["parties"], $c["positions"], $c["octets_zip"]
    }' "$DEPOT/tools/$1-jobs.tsv" | sort -n
}
A_TELECHARGER=0
LISTE=$TRAVAIL/jobs.txt
: >"$LISTE"
for nom in "${NOMS[@]}"; do
  n=0 parties_n=0 positions_n=0
  : >"$TRAVAIL/dossiers-$nom.txt"
  while IFS=$'\t' read -r gen vagues budget || [ -n "$gen" ]; do
    if [ ! -s "$DEPOT/tools/$gen-jobs.tsv" ]; then
      dire "ARRÊT : $nom nomme $gen, sans registre tools/$gen-jobs.tsv"
      exit 1
    fi
    while read -r run parties positions octets; do
      printf '%s\n' "$DONNEES/$gen/$run" >>"$TRAVAIL/dossiers-$nom.txt"
      # Un job que les deux réseaux partageraient ne se télécharge qu'une fois.
      if ! grep -qxF "$gen $run" "$LISTE"; then
        printf '%s %s\n' "$gen" "$run" >>"$LISTE"
        [ -d "$DONNEES/$gen/$run" ] || A_TELECHARGER=$((A_TELECHARGER + octets))
      fi
      parties_n=$((parties_n + parties)) positions_n=$((positions_n + positions))
      n=$((n + 1))
    done < <(jobs_de "$gen" "$vagues" "$budget")
  done < <(ensembles_de "$nom")
  if [ "$n" != "$(jobs_attendus_de "$nom")" ] || [ "$parties_n:$positions_n" != "$(attendu_de "$nom")" ]; then
    dire "ARRÊT : $nom, $n jobs et $parties_n:$positions_n parties:positions aux registres — $(jobs_attendus_de "$nom") et $(attendu_de "$nom") attendus : d'autres données que celles du plan"
    exit 1
  fi
  dire "ok      $nom : $n jobs appris, $parties_n:$positions_n parties:positions, celles du plan"
done
# Décompressés, ~1,15 fois l'artefact ; et la place des points de sauvegarde.
mkdir -p "$DONNEES"
verifier "la place pour ce qui manque, $((A_TELECHARGER / 1000000000)) Go d'artefacts, et $((12 * ${#NOMS[@]})) Go de points de sauvegarde" \
  place_libre "$DONNEES" $((A_TELECHARGER / 1024 * 115 / 100 + PLACE_POINTS * ${#NOMS[@]}))
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : pas assez de place, rien n'a été téléchargé. Ce qui en occupe le plus :"
  du -sh "$DONNEES"/*/ "$NN"/*/ 2>/dev/null | sort -rh | head -8 | while IFS= read -r ligne; do dire "  $ligne"; done
  exit 1
fi

# La veille bloquée avant le téléchargement, à l'essai aussi : 62 Go durent
# plus longtemps que le délai de mise en veille d'un portable.
if command -v systemd-inhibit >/dev/null; then
  systemd-inhibit --what=sleep:idle --who=seance-b148 --why="entraînement NNUE" \
    sleep infinity >/dev/null 2>&1 &
  INHIBE=$!
  sleep 2
  if kill -0 "$INHIBE" 2>/dev/null; then dire "ok      mise en veille bloquée jusqu'à la fin"; else
    INHIBE=
    dire "ATTENTION : la mise en veille n'a pas pu être bloquée — régler l'alimentation à « jamais »"
  fi
fi

FAITS=0 A_FAIRE_JOBS=0
while read -r gen run; do [ -d "$DONNEES/$gen/$run" ] || A_FAIRE_JOBS=$((A_FAIRE_JOBS + 1)); done <"$LISTE"
[ "$A_FAIRE_JOBS" = 0 ] || dire "télécharge $A_FAIRE_JOBS jobs, $((A_TELECHARGER / 1000000000)) Go"
while read -r gen run; do
  [ -d "$DONNEES/$gen/$run" ] && continue
  mkdir -p "$DONNEES/$gen"
  rm -rf "${DONNEES:?}/$gen/.tmp-$run"
  if gh run download "$run" -R theodubus/chess -n "nnue-$run" -D "$DONNEES/$gen/.tmp-$run" >/dev/null 2>&1; then
    mv "$DONNEES/$gen/.tmp-$run" "$DONNEES/$gen/$run"
  else
    dire "ARRÊT : le téléchargement de $gen/$run a échoué — relancer reprend où il s'est arrêté."
    exit 1
  fi
  FAITS=$((FAITS + 1))
  [ $((FAITS % 20)) != 0 ] || dire "  $FAITS jobs sur $A_FAIRE_JOBS"
done <"$LISTE"
for nom in "${NOMS[@]}"; do
  mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
  nvf=$(for d in "${dossiers[@]}"; do find "$d" -maxdepth 1 -name '*.vf'; done | wc -l)
  if [ "$nvf" -ne $((4 * ${#dossiers[@]})) ]; then
    dire "ARRÊT : $nom, $nvf fichiers .vf pour ${#dossiers[@]} jobs, quatre chacun attendus"
    exit 1
  fi
  dire "ok      $nom : $nvf fichiers .vf"
done

# ---- 2. L'arbre : un worktree à BASE, identique à `main` — sans une ligne
# changée, vérifié, son `ARCH` celui du réseau qui joue.
arbre() { # imprime le dossier dont l'entraîneur sera bâti
  local wt=$TRAVAIL/arbre
  # Un worktree d'une séance précédente, à un autre `main`, se refait.
  if [ -d "$wt" ] && [ "$(git -C "$wt" rev-parse HEAD 2>/dev/null)" != "$BASE" ]; then
    git_d worktree remove --force "$wt" >/dev/null 2>&1 || rm -rf "$wt"
  fi
  # Rien sur la sortie standard que le chemin : l'appelant la capture.
  git_d worktree prune >/dev/null 2>&1
  if [ ! -d "$wt" ]; then
    git_d worktree add -q --detach "$wt" "$BASE" >/dev/null || return 1
  fi
  git -C "$wt" checkout -q -- . >/dev/null || return 1
  [ -z "$(git -C "$wt" status --porcelain --untracked-files=no)" ] && [ -z "$(git -C "$wt" diff --numstat "$BASE")" ] || {
    echo "le worktree ne rend pas main à l'identique" >&2
    return 1
  }
  architecture_attendue "$wt" || {
    echo "l'architecture de main n'est plus celle du réseau qui joue : ce script n'est plus le bon" >&2
    return 1
  }
  echo "$wt"
}

entrainer() { # dossier de l'arbre, nom de la sortie, puis les arguments de l'entraîneur
  local wt=$1 sortie=$2
  shift 2
  (cd "$NN" && CARGO_TARGET_DIR="$NN/target" cargo run --locked --manifest-path "$wt/tools/nnue-train/Cargo.toml" \
    --release --features cuda -- "$@") 2>&1 | tee "$NN/$sortie.sortie.txt"
}

fini() { # nom
  grep -qF "RÉSEAU PRÊT : $1/shallowred-$ID/quantised.bin" "$NN/$1.sortie.txt" 2>/dev/null &&
    [ -s "$NN/$1/shallowred-$ID/quantised.bin" ]
}

# Un réseau refusé — par l'entraîneur ou par un contrôle — ou laissé à moitié
# par une coupure se met de côté avec sa sortie, JAMAIS ne s'efface : ~17 h
# de carte, que la relance refait, et qui restent publiables à la main
# si le réseau était sain.
mettre_de_cote() { # nom, raison
  local nom=$1 cote
  cote=$nom.$2-$(date +%Y%m%d-%H%M%S)
  [ -e "$NN/$nom" ] || [ -e "$NN/$nom.sortie.txt" ] || return 0
  { [ ! -e "$NN/$nom" ] || mv "$NN/$nom" "$NN/$cote"; } &&
    { [ ! -e "$NN/$nom.sortie.txt" ] || mv "$NN/$nom.sortie.txt" "$NN/$cote.sortie.txt"; } &&
    dire "  $nom mis de côté dans $NN/$cote — la relance le refait"
}

controler() { # nom de la sortie, vrai|essai
  local sortie_nom=$1 quoi=$2 sortie=$NN/$1.sortie.txt ok=0 f id ligne
  id=$IDENTIFIANT-$(if [ "$quoi" = essai ]; then echo "$SUPERLOTS_ESSAI"; else echo "$SUPERLOTS"; fi)
  f=$NN/$sortie_nom/shallowred-$id/quantised.bin
  grep -qF "RÉSEAU PRÊT : $sortie_nom/shallowred-$id/quantised.bin" "$sortie" || {
    dire "  ÉCHEC $sortie_nom : pas de « RÉSEAU PRÊT : $sortie_nom/shallowred-$id/quantised.bin »"
    ok=1
  }
  # La taille calculée à la main : un entraîneur bâti sur un autre arbre
  # écrirait un réseau d'une autre forme, d'une autre taille.
  [ "$(stat -c %s "$f" 2>/dev/null)" = "$TAILLE" ] || {
    dire "  ÉCHEC $sortie_nom : quantised.bin de $(stat -c %s "$f" 2>/dev/null || echo 0) octets, $TAILLE attendus"
    ok=1
  }
  grep -q "écart médian" "$sortie" || {
    dire "  ÉCHEC $sortie_nom : pas de confrontation"
    ok=1
  }
  while IFS= read -r ligne; do
    grep -Fqx -- "$ligne" "$sortie" || {
      dire "  ÉCHEC $sortie_nom : la recette imprimée n'a pas la ligne « $ligne »"
      ok=1
    }
  done < <(recette_de "$quoi")
  [ "$ok" = 0 ] && dire "  ok $sortie_nom —$(grep -o ' écart médian.*' "$sortie" | head -1)"
  return "$ok"
}

# La durée du PREMIER superlot, en secondes entières, lue dans la sortie
# (bullet la colore : les codes ANSI ôtés d'abord).
duree_premier_superlot() {
  sed 's/\x1b\[[0-9;]*m//g' "$1" 2>/dev/null | grep -a -o 'superbatch [0-9]* | time [0-9.]*s' | head -1 |
    grep -o 'time [0-9]*' | grep -o '[0-9]*$'
}

pousser() {
  local essai
  for essai in 1 2 3 4; do
    git_d push -q -u origin "$1" && return 0
    sleep $((essai * 30))
  done
  dire "  ÉCHEC du push de $1 — la branche est commitée en local : git -C $DEPOT push -u origin $1"
  return 1
}

publier() { # nom, message ; copie le réseau, sa courbe et sa sortie sur la branche
  local nom=$1 message=$2 code d=$NN/$1/shallowred-$ID cible=reseaux/$1-$ID
  git_d fetch -q origin
  if locale "$BRANCHE"; then
    git_d switch -q "$BRANCHE" && { ! distante "$BRANCHE" || git_d merge -q --ff-only "origin/$BRANCHE"; }
  elif distante "$BRANCHE"; then
    git_d switch -q -c "$BRANCHE" "origin/$BRANCHE"
  else
    git_d switch -q -c "$BRANCHE" main
  fi || {
    dire "  ÉCHEC : impossible de passer sur $BRANCHE"
    git_d switch -q main
    return 1
  }
  if ! { mkdir -p "$DEPOT/reseaux" && cp "$d/quantised.bin" "$DEPOT/$cible.bin" &&
    cp "$d/log.txt" "$DEPOT/$cible.log.txt" &&
    cp "$NN/$nom.sortie.txt" "$DEPOT/$cible.sortie.txt" &&
    git_d add -- "$cible.bin" "$cible.log.txt" "$cible.sortie.txt"; } ||
    ! { git_d diff --cached --quiet || git_d commit -q -m "$message"; }; then
    dire "  ÉCHEC de la copie ou du commit sur $BRANCHE"
    git_d reset -q --hard
    git_d switch -q main
    return 1
  fi
  pousser "$BRANCHE"
  code=$?
  git_d switch -q main
  return "$code"
}

# ---- 3. Les essais courts, un par réseau qui reste : l'arbre se bâtit,
# l'entraîneur relit chaque octet des données, passe les quatre étapes d'un
# superlot chacune, écrit un fichier à sa taille, imprime sa recette, et son
# premier superlot annonce la durée du vrai. Sauté pour un réseau fini, qui
# attend seulement d'être contrôlé et poussé. Un essai raté arrête la séance
# avant tout entraînement, quand Théo est encore devant.
wt=
ESSAI=0
for nom in "${NOMS[@]}"; do
  if [ "$MODE" != essai ] && fini "$nom"; then
    dire "déjà fait  $nom — son essai court sauté"
    continue
  fi
  dire "— l'essai court de $nom"
  if [ -z "$wt" ] && ! wt=$(arbre); then
    dire "  ÉCHEC essai-$nom : son arbre n'a pas pu être préparé"
    ESSAI=1
    break
  fi
  mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
  rm -rf "${NN:?}/essai-$nom"
  # shellcheck disable=SC2046 # les arguments de la recette, découpés exprès
  entrainer "$wt" "essai-$nom" --attendu "$(attendu_de "$nom")" $(arguments_de essai) --sortie "essai-$nom" "${dossiers[@]}" ||
    dire "  ÉCHEC essai-$nom : l'entraîneur a rendu une erreur"
  controler "essai-$nom" essai || ESSAI=1
  s=$(duree_premier_superlot "$NN/essai-$nom.sortie.txt")
  if [ -n "$s" ]; then
    t=$((s * SUPERLOTS * 87 / 100))
    dire "  un premier superlot en $s s : $nom en ~$((t / 3600)) h $((t % 3600 / 60)) min ($DUREE_ATTENDUE), plus la relecture des données"
  else
    dire "  ATTENTION : la durée du superlot n'a pas pu être lue"
  fi
done
if [ "$MODE" = essai ]; then
  if [ "$ESSAI" = 0 ]; then dire "ESSAI RÉUSSI — lancer : bash $DEPOT/tools/seance-b148.sh tout (veille)"; else dire "ESSAI ÉCHOUÉ — m'envoyer $RESUME"; fi
  exit "$ESSAI"
fi
if [ "$ESSAI" != 0 ]; then
  dire "ARRÊT : un essai court a échoué, aucun réseau n'a été lancé — m'envoyer $RESUME"
  exit 1
fi
if [ "$VEILLE" = veille ]; then
  ARMEE=1
  dire "ok      la veille armée : la machine se mettra en veille à la fin de la séance"
fi

# ---- 4. Les réseaux, chacun poussé dès qu'il a passé ses contrôles, même si
# l'autre échoue.
B=0
for nom in "${NOMS[@]}"; do
  ok=0
  if ! fini "$nom"; then
    if ! mettre_de_cote "$nom" interrompu; then
      dire "ÉCHEC : $NN/$nom n'a pas pu être mis de côté — $nom n'a pas été lancé"
      B=1
      continue
    fi
    debut=$(date +%s)
    dire "lance   $nom — $(levier_de "$nom"), arbre $wt"
    mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
    # shellcheck disable=SC2046 # les arguments de la recette, découpés exprès
    entrainer "$wt" "$nom" --attendu "$(attendu_de "$nom")" $(arguments_de vrai) --sortie "$nom" "${dossiers[@]}"
    code=$?
    dire "fin     $nom — code $code, $((($(date +%s) - debut) / 60)) min"
    if [ "$code" != 0 ]; then
      dire "  ÉCHEC $nom : l'entraîneur a rendu le code $code — la fin de sa sortie dit pourquoi"
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  if [ "$ok" = 0 ]; then
    if controler "$nom" vrai; then
      publier "$nom" "Réseau NNUE de la séance B-0148 : $nom — main $BASE, puis $(levier_de "$nom") — tools/seance-b148.sh, tous les contrôles passés" || ok=1
    else
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  [ "$ok" = 0 ] || B=1
done

if [ "$B" = 0 ]; then
  dire "FIN : ok — ${NOMS[*]} sur $BRANCHE, leurs sorties dans $NN"
else
  dire "FIN : ÉCHEC — le détail plus haut, et dans $RESUME ; relancer reprend où il s'est arrêté"
fi
[ "$B" = 0 ]
