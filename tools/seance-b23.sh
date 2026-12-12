#!/usr/bin/env bash
# La séance de B-0023 sur la carte de Théo, sans surveillance (T-0049) : DEUX
# réseaux à l'architecture qui joue, N10r16h512 — 512 unités, seize seaux de
# roi, huit de sortie —, à la recette de C1 et du n° 22 (400 superlots, poids
# du résultat 0,5, pas 0,001), sur les données de B-0023, étiquetées par
# N10r10h512 à `8eaf6b5` (`tools/b23-jobs.tsv`). Ils ne diffèrent que par le
# budget de l'étiqueteur, le levier mesuré (J-2026-12-08-E) :
#   e125t — les 79 jobs appris à 1 250 nœuds : le budget à temps de runner
#           égal, la décision ;
#   e25n  — les 79 jobs appris à 2 500 nœuds : la référence.
# Le job tenu à l'écart de chaque budget n'y entre jamais. Chacun est commité
# et poussé seul sur `reseau/b23` dès qu'il passe TOUS ses contrôles, même si
# l'autre échoue.
#
#   bash tools/seance-b23.sh essai          # contrôles, données, essai court
#   bash tools/seance-b23.sh tout           # les deux réseaux, ~17 h de carte
#   bash tools/seance-b23.sh tout veille    # puis met la machine en veille
#
# L'essai court (un superlot) relit chaque octet des 158 jobs, bâtit
# l'entraîneur, vérifie la taille du fichier qu'il écrit et ANNONCE LA DURÉE
# des vrais : celle de son superlot, fois 400, par réseau.
#
# L'ENTRAÎNEUR LIT L'ARCHITECTURE DANS LE MOTEUR (`ARCH` de
# `shallowred::nnue`) : celle de `main`, N10r16h512, sans une ligne changée.
# Il se bâtit pourtant dans un `git worktree` au `main` du début de la
# séance, vérifié identique à `main` et à seize seaux, jamais dans le dépôt,
# qui passe sur `reseau/b23` pour chaque push pendant que l'autre réseau
# attend. Le script lui-même tourne sur une copie hors du dépôt, que git ne
# touche pas : bash le lit au fil de l'eau, et le `git pull` du début ou le
# passage sur `reseau/b23` pourraient le changer sous lui.
#
# Tout vit sous `~/shallowred/` (Théo, 22 oct.). Relancé après une
# interruption, il reprend où il s'est arrêté : le téléchargement au job qui
# manque, l'entraînement au réseau qui n'est pas fini — un réseau refusé par
# l'entraîneur ou par un contrôle, ou laissé à moitié par une coupure, est
# mis de côté avec sa sortie, jamais effacé, et la relance le refait —, et il
# saute ce qui est déjà poussé.
set -uo pipefail

RACINE=${RACINE:-$HOME/shallowred}
DEPOT=${DEPOT:-$(cd "$(dirname "$0")/.." && pwd)}
DONNEES=${DONNEES:-$RACINE/donnees/b23}
TRAVAIL=${TRAVAIL:-$RACINE/seances/b23}
MODE=${1:-tout}
VEILLE=${2:-}

usage() {
  echo "usage : $0 [essai|tout] [veille]" >&2
  exit 2
}
case "$MODE" in essai | tout) ;; *) usage ;; esac
case "$VEILLE" in "" | veille) ;; *) usage ;; esac
mkdir -p "$TRAVAIL"

# Sur une copie hors du dépôt, une seule fois.
if [ "${SEANCE_B23_COPIE:-}" != 1 ]; then
  cp "$0" "$TRAVAIL/seance-b23.sh" || exit 1
  DEPOT=$DEPOT SEANCE_B23_COPIE=1 exec bash "$TRAVAIL/seance-b23.sh" "$@"
fi

NN=$DEPOT/tools/nnue-train
REGISTRE=$DEPOT/tools/b23-jobs.tsv
# Les deux réseaux, dans l'ordre de la séance : le plus probable à embarquer
# d'abord — e125t, deux fois plus de positions —, celui qu'on pourrait couper
# en dernier.
NOMS=(e125t e25n)
budget_de() { case $1 in e125t) echo 1250 ;; e25n) echo 2500 ;; esac; }
# Les parties:positions de chaque budget, sommées sur le registre au relevé de
# la vague 10 (J-2026-12-11-D) : un autre compte dirait d'autres données.
attendu_de() { case $1 in e125t) echo 67587902:7182476895 ;; e25n) echo 30620548:3562901622 ;; esac; }
JOBS_PAR_RESEAU=79

# L'architecture de `main`, que l'entraîneur lit : la ligne d'`ARCH` dans
# `engine/src/nnue.rs`, la seule à quatre espaces qui nomme des seaux. La
# taille du fichier CALCULÉE À LA MAIN, celle de N10r16h512 (C4) :
# 2 × (768 × 16 × 512 + 512 + 8 × 1 025) = 12 600 336 octets, 12 600 384
# bourrés au multiple de 64.
ARCH_LIGNE='    king_buckets: Some(KING_BUCKETS_16),'
IDENTIFIANT=768x16hm-512-s8
TAILLE=12600384
SUPERLOTS=400
BRANCHE=reseau/b23
# 2 × 40 points de sauvegarde de ~118 Mo — l'état de l'optimiseur, `raw.bin`,
# `quantised.bin` —, soit ~9,4 Go : 12 Go réservés, en Kio.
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

dire "séance B-0023, mode $MODE — dépôt $DEPOT"
verifier "le dépôt, sans fichier suivi modifié" git_d diff --quiet HEAD --
if git_d fetch -q origin && git_d switch -q main && git_d pull -q --ff-only; then
  dire "ok      main à jour (fetch, switch, pull --ff-only)"
  # La copie qui tourne est celle d'avant le pull : si main en apporte une
  # autre, c'est elle qu'il faut lancer.
  if ! cmp -s "$DEPOT/tools/seance-b23.sh" "$0"; then
    dire "ARRÊT : main apporte une autre version de ce script — relancer la même commande, rien n'a été lancé."
    exit 1
  fi
else
  dire "ÉCHEC   main à jour (fetch, switch, pull --ff-only)"
  ECHEC=1
fi
BASE=$(git_d rev-parse main)
verifier "le registre des données : tools/b23-jobs.tsv" test -s "$REGISTRE"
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
if [ "$MODE" = tout ]; then
  RESTE=0
  for nom in "${NOMS[@]}"; do
    if pousse "$nom"; then dire "déjà poussé  $nom"; else RESTE=$((RESTE + 1)); fi
  done
  if [ "$RESTE" = 0 ]; then
    dire "FIN : ok — les deux réseaux sur $BRANCHE, rien à refaire"
    exit 0
  fi
fi

# ---- 1. Les données : chaque job appris de chaque budget, dans l'ordre de
# lancement ; les comptes sommés sur le registre, les colonnes trouvées par
# leur nom, et confrontés à ceux du relevé.
jobs_de() { # budget → « run parties positions octets »
  awk -F'\t' -v b="$1" '
    /^#/ { next }
    $1 == "run" { for (i = 1; i <= NF; i++) c[$i] = i; next }
    $c["role"] == "appris" && $c["noeuds"] == b { print $1, $c["parties"], $c["positions"], $c["octets_zip"] }
  ' "$REGISTRE" | sort -n
}
TOUS=()
PARTIES_TOUT=0 POSITIONS_TOUT=0 A_TELECHARGER=0
LISTE=$TRAVAIL/jobs.txt
: >"$LISTE"
for nom in "${NOMS[@]}"; do
  n=0 parties_n=0 positions_n=0
  : >"$TRAVAIL/dossiers-$nom.txt"
  while read -r run parties positions octets; do
    printf '%s\n' "$run" >>"$LISTE"
    printf '%s\n' "$DONNEES/$run" >>"$TRAVAIL/dossiers-$nom.txt"
    TOUS+=("$DONNEES/$run")
    parties_n=$((parties_n + parties)) positions_n=$((positions_n + positions))
    [ -d "$DONNEES/$run" ] || A_TELECHARGER=$((A_TELECHARGER + octets))
    n=$((n + 1))
  done < <(jobs_de "$(budget_de "$nom")")
  if [ "$n" != "$JOBS_PAR_RESEAU" ] || [ "$parties_n:$positions_n" != "$(attendu_de "$nom")" ]; then
    dire "ARRÊT : $nom, $n jobs et $parties_n:$positions_n parties:positions au registre — $JOBS_PAR_RESEAU et $(attendu_de "$nom") attendus : d'autres données"
    exit 1
  fi
  PARTIES_TOUT=$((PARTIES_TOUT + parties_n)) POSITIONS_TOUT=$((POSITIONS_TOUT + positions_n))
  dire "ok      $nom : $n jobs appris à $(budget_de "$nom") nœuds, $parties_n:$positions_n parties:positions"
done
# Décompressés, ~1,15 fois l'artefact ; et la place des points de sauvegarde.
mkdir -p "$DONNEES"
verifier "la place pour ce qui manque, $((A_TELECHARGER / 1000000000)) Go d'artefacts, et 12 Go de points de sauvegarde" \
  place_libre "$DONNEES" $((A_TELECHARGER / 1024 * 115 / 100 + PLACE_POINTS))
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : pas assez de place, rien n'a été téléchargé."
  exit 1
fi
while read -r run; do
  [ -d "$DONNEES/$run" ] && continue
  rm -rf "${DONNEES:?}/.tmp-$run"
  if gh run download "$run" -R theodubus/chess -n "nnue-$run" -D "$DONNEES/.tmp-$run" >/dev/null 2>&1; then
    mv "$DONNEES/.tmp-$run" "$DONNEES/$run"
  else
    dire "ARRÊT : le téléchargement de $run a échoué — relancer reprend où il s'est arrêté."
    exit 1
  fi
done <"$LISTE"
NVF=$(for d in "${TOUS[@]}"; do find "$d" -maxdepth 1 -name '*.vf'; done | wc -l)
if [ "$NVF" -ne $((4 * ${#TOUS[@]})) ]; then
  dire "ARRÊT : $NVF fichiers .vf pour ${#TOUS[@]} jobs, quatre chacun attendus"
  exit 1
fi
dire "ok      $NVF fichiers .vf, ${#TOUS[@]} jobs"

if [ "$MODE" != essai ] && command -v systemd-inhibit >/dev/null; then
  systemd-inhibit --what=sleep:idle --who=seance-b23 --why="entraînement NNUE" \
    sleep infinity >/dev/null 2>&1 &
  INHIBE=$!
  sleep 2
  if kill -0 "$INHIBE" 2>/dev/null; then dire "ok      mise en veille bloquée jusqu'à la fin"; else
    INHIBE=
    dire "ATTENTION : la mise en veille n'a pas pu être bloquée — régler l'alimentation à « jamais »"
  fi
fi

# ---- 2. L'arbre : un worktree à BASE, identique à `main` et à seize seaux.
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
  [ -z "$(git -C "$wt" status --porcelain --untracked-files=no)" ] || {
    echo "le worktree ne rend pas main à l'identique" >&2
    return 1
  }
  [ "$(grep -cxF -- "$ARCH_LIGNE" "$wt/engine/src/nnue.rs")" = 1 ] || {
    echo "l'architecture de main n'est pas à seize seaux : ce script n'est plus le bon" >&2
    return 1
  }
  echo "$wt"
}

entrainer() { # dossier de l'arbre, nom de la sortie, puis les arguments de l'entraîneur
  local wt=$1 nom=$2
  shift 2
  (cd "$NN" && CARGO_TARGET_DIR="$NN/target" cargo run --manifest-path "$wt/tools/nnue-train/Cargo.toml" \
    --release --features cuda -- "$@") 2>&1 | tee "$NN/$nom.sortie.txt"
}

fini() { grep -qF "RÉSEAU PRÊT : $1/shallowred-$2/quantised.bin" "$NN/$1.sortie.txt" 2>/dev/null &&
  [ -s "$NN/$1/shallowred-$2/quantised.bin" ]; }

# Un réseau refusé — par l'entraîneur ou par un contrôle — ou laissé à moitié
# par une coupure se met de côté avec sa sortie, JAMAIS ne s'efface : ~8 h 30
# de carte, que la relance refait, et qui reste publiable à la main s'il
# était sain.
mettre_de_cote() { # nom, raison
  local nom=$1 cote
  cote=$nom.$2-$(date +%Y%m%d-%H%M%S)
  [ -e "$NN/$nom" ] || [ -e "$NN/$nom.sortie.txt" ] || return 0
  { [ ! -e "$NN/$nom" ] || mv "$NN/$nom" "$NN/$cote"; } &&
    { [ ! -e "$NN/$nom.sortie.txt" ] || mv "$NN/$nom.sortie.txt" "$NN/$cote.sortie.txt"; } &&
    dire "  $nom mis de côté dans $NN/$cote — la relance le refait"
}

# La ligne de recette que l'entraîneur imprime : celle de E10w50 et du n° 22,
# 400 superlots (`reseaux/e10w50-768x4hm-256-s8-400.sortie.txt`) ; le pas
# final en est une fraction fixe (0,3⁵), quel que soit le nombre de superlots.
RECETTE='  400 superlots, pas 0.001 → 2.4300007e-6, wdl 0.5 → 0.5, perte ^2, lot 16384, ply ≥ 16'
controler() { # nom, identifiant complet, puis « recette » pour exiger la ligne
  local nom=$1 id=$2 sortie=$NN/$1.sortie.txt ok=0 f
  f=$NN/$nom/shallowred-$id/quantised.bin
  grep -qF "RÉSEAU PRÊT : $nom/shallowred-$id/quantised.bin" "$sortie" || {
    dire "  ÉCHEC $nom : pas de « RÉSEAU PRÊT : $nom/shallowred-$id/quantised.bin »"
    ok=1
  }
  # La taille calculée à la main : un entraîneur bâti sur un autre arbre
  # écrirait un réseau d'une autre taille.
  [ "$(stat -c %s "$f" 2>/dev/null)" = "$TAILLE" ] || {
    dire "  ÉCHEC $nom : quantised.bin de $(stat -c %s "$f" 2>/dev/null || echo 0) octets, $TAILLE attendus"
    ok=1
  }
  grep -q "écart médian" "$sortie" || {
    dire "  ÉCHEC $nom : pas de confrontation"
    ok=1
  }
  if [ "${3:-}" = recette ] && ! grep -Fqx -- "$RECETTE" "$sortie"; then
    dire "  ÉCHEC $nom : la recette imprimée n'est pas « $RECETTE »"
    ok=1
  fi
  [ "$ok" = 0 ] && dire "  ok $nom —$(grep -o ' écart médian.*' "$sortie" | head -1)"
  return "$ok"
}

# La durée du dernier superlot fini, en secondes entières, lue dans la sortie
# (bullet la colore : les codes ANSI ôtés d'abord).
duree_superlot() {
  sed 's/\x1b\[[0-9;]*m//g' "$1" 2>/dev/null | grep -a -o 'superbatch [0-9]* | time [0-9.]*s' | tail -1 |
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

# ---- 3. L'essai court, sur les 158 jobs : l'entraîneur se bâtit, relit
# chaque octet des données, écrit un fichier à sa taille, et son superlot
# annonce la durée des vrais. Sauté quand chaque réseau qui reste est fini et
# attend seulement d'être contrôlé et poussé.
A_ENTRAINER=0
for nom in "${NOMS[@]}"; do
  [ "$MODE" = tout ] && { pousse "$nom" || fini "$nom" "$ID"; } && continue
  A_ENTRAINER=$((A_ENTRAINER + 1))
done
ESSAI=0
wt=
if [ "$A_ENTRAINER" = 0 ]; then
  dire "déjà fait  chaque réseau qui reste — l'essai court sauté"
elif dire "— l'essai court, sur les ${#TOUS[@]} jobs" && ! wt=$(arbre); then
  dire "  ÉCHEC essai-b23 : l'arbre n'a pas pu être préparé"
  ESSAI=1
else
  rm -rf "${NN:?}/essai-b23"
  entrainer "$wt" essai-b23 --attendu "$PARTIES_TOUT:$POSITIONS_TOUT" --superlots 1 --sortie essai-b23 "${TOUS[@]}" ||
    dire "  ÉCHEC essai-b23 : l'entraîneur a rendu une erreur"
  controler essai-b23 "$IDENTIFIANT-1" || ESSAI=1
  # Le premier superlot est le plus lent : celui de N10r10h512 a pris 79,2 s,
  # quand ses 800 en ont pris 68,9 en moyenne — d'où 0,87.
  s=$(duree_superlot "$NN/essai-b23.sortie.txt")
  if [ -n "$s" ]; then
    t=$((s * SUPERLOTS * 87 / 100))
    dire "  un superlot en $s s : chaque réseau en ~$((t / 3600)) h $((t % 3600 / 60)) min, $A_ENTRAINER à entraîner (~8 h 30 chacun attendues, d'après C4)"
  else
    dire "  ATTENTION : la durée du superlot n'a pas pu être lue"
  fi
fi
if [ "$MODE" = essai ]; then
  if [ "$ESSAI" = 0 ]; then dire "ESSAI RÉUSSI — lancer : bash $DEPOT/tools/seance-b23.sh tout (veille)"; else dire "ESSAI ÉCHOUÉ — m'envoyer $RESUME"; fi
  exit "$ESSAI"
fi
if [ "$ESSAI" != 0 ]; then
  dire "ARRÊT : l'essai court a échoué, aucun réseau n'a été lancé — m'envoyer $RESUME"
  exit 1
fi
if [ "$VEILLE" = veille ]; then
  ARMEE=1
  dire "ok      la veille armée : la machine se mettra en veille à la fin de la séance"
fi

# ---- 4. Les réseaux, chacun poussé dès qu'il a passé ses contrôles.
B=0
for nom in "${NOMS[@]}"; do
  if pousse "$nom"; then
    dire "déjà poussé  $nom"
    continue
  fi
  ok=0
  if ! fini "$nom" "$ID"; then
    if ! mettre_de_cote "$nom" interrompu; then
      dire "ÉCHEC : $NN/$nom n'a pas pu être mis de côté — $nom n'a pas été lancé"
      B=1
      continue
    fi
    if [ -z "$wt" ] && ! wt=$(arbre); then
      dire "ÉCHEC : l'arbre n'a pas pu être préparé — $nom n'a pas été lancé"
      B=1
      continue
    fi
    debut=$(date +%s)
    dire "lance   $nom — $(budget_de "$nom") nœuds, arbre $wt"
    mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
    entrainer "$wt" "$nom" --superlots "$SUPERLOTS" --wdl 0.5 --pas 0.001 --attendu "$(attendu_de "$nom")" \
      --sortie "$nom" "${dossiers[@]}"
    code=$?
    dire "fin     $nom — code $code, $((($(date +%s) - debut) / 60)) min"
    if [ "$code" != 0 ]; then
      dire "  ÉCHEC $nom : l'entraîneur a rendu le code $code — la fin de sa sortie dit pourquoi"
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  if [ "$ok" = 0 ]; then
    if controler "$nom" "$ID" recette; then
      publier "$nom" "Réseau NNUE de la séance B-0023 : $nom, $(budget_de "$nom") nœuds — main $BASE — tools/seance-b23.sh, tous les contrôles passés" || ok=1
    else
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  [ "$ok" = 0 ] || B=1
done

if [ "$B" = 0 ]; then
  dire "FIN : ok — les deux réseaux sur $BRANCHE, leurs sorties dans $NN"
else
  dire "FIN : ÉCHEC — le détail plus haut, et dans $RESUME ; relancer reprend où il s'est arrêté"
fi
[ "$B" = 0 ]
