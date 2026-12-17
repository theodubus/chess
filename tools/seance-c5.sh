#!/usr/bin/env bash
# La séance C5 sur la carte de Théo, sans surveillance (B-0021, B-0123, T-0069) :
# DEUX réseaux, chacun à UN levier de sa référence, dans l'ordre de la séance —
# le candidat à l'embarquement d'abord, la recette qu'on pourrait couper ensuite :
#   n10r16h512l — N10r16h512, le réseau qui joue, avec les couches denses 16
#           et 32 de `nnue::Layers` (l'exemple `4_multi_layer.rs` de bullet au
#           commit épinglé, que le moteur relit), et rien d'autre : les données
#           de C4 (`tools/c3-donnees.tsv`, ses comptes retombant sur ceux de
#           C4), sa recette (800 superlots, pas 0,001, poids du résultat 0,5).
#           La base est le réseau embarqué lui-même : aucune à refaire.
#   e125te — e125t refait à la recette en étapes de l'exemple avancé de bullet
#           (T-0067, B-0123), ses proportions (100, 800 et 200 superlots)
#           ramenées à 400 : 18 + 18 de chauffe, 291, 73 ; les mêmes 79 jobs
#           appris à 1 250 nœuds (`tools/b23-jobs.tsv`, le job tenu à l'écart
#           exclu), la même architecture, le même lot de 16 384 positions. La
#           base est e125t lui-même.
# Chacun est commité et poussé seul sur `reseau/c5` dès qu'il passe TOUS ses
# contrôles, même si l'autre échoue.
#
#   bash tools/seance-c5.sh essai          # contrôles, données, deux essais courts
#   bash tools/seance-c5.sh tout           # les deux réseaux, ~26 à 30 h de carte
#   bash tools/seance-c5.sh tout veille    # puis met la machine en veille
#
# UN ESSAI COURT PAR RÉSEAU, dans son arbre et sur ses données : il relit
# chaque octet, bâtit l'entraîneur, vérifie la taille du fichier qu'il écrit
# et la recette qu'il imprime, et ANNONCE LA DURÉE du vrai — son premier
# superlot, fois les superlots du vrai. Celui de e125te passe ses quatre
# étapes, d'un superlot chacune.
#
# L'ENTRAÎNEUR LIT L'ARCHITECTURE DANS LE MOTEUR (`ARCH` de
# `shallowred::nnue`) : chaque réseau a son `git worktree` au `main` du début
# de la séance — celui de n10r16h512l à une seule ligne changée et vérifiée,
# `layers: None` devenant `layers: Some(Layers { l1: 16, l2: 32 })` ; celui de
# e125te vérifié identique à `main` —, et son propre dossier de compilation :
# jamais le dépôt édité pendant qu'il tourne, ni le binaire d'un arbre lancé
# pour l'autre. Le script lui-même tourne sur une copie hors du dépôt, que git
# ne touche pas : bash le lit au fil de l'eau, et le `git pull` du début ou le
# passage sur `reseau/c5` pourraient le changer sous lui.
#
# Tout vit sous `~/shallowred/` (Théo, 22 oct.) ; les données sont celles de
# C4 et de B-0023, aux mêmes chemins, et ne se retéléchargent pas si elles y
# sont. Relancé après une interruption, il reprend où il s'est arrêté : le
# téléchargement au job qui manque, l'entraînement au réseau qui n'est pas fini
# — un réseau refusé par l'entraîneur ou par un contrôle, ou laissé à moitié
# par une coupure, est mis de côté avec sa sortie, jamais effacé, et la relance
# le refait —, et il saute ce qui est déjà poussé.
set -uo pipefail

RACINE=${RACINE:-$HOME/shallowred}
DEPOT=${DEPOT:-$(cd "$(dirname "$0")/.." && pwd)}
DONNEES=${DONNEES:-$RACINE/donnees}
TRAVAIL=${TRAVAIL:-$RACINE/seances/c5}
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
if [ "${SEANCE_C5_COPIE:-}" != 1 ]; then
  cp "$0" "$TRAVAIL/seance-c5.sh" || exit 1
  DEPOT=$DEPOT SEANCE_C5_COPIE=1 exec bash "$TRAVAIL/seance-c5.sh" "$@"
fi

NN=$DEPOT/tools/nnue-train
DECISION=$DEPOT/tools/c3-donnees.tsv
REGISTRE=b23

# Les deux réseaux, dans l'ordre de la séance.
NOMS=(n10r16h512l e125te)

# L'architecture de `main`, que les deux arbres partent : seize seaux de roi,
# pas de couches denses — les deux lignes à quatre espaces d'`ARCH` dans
# `engine/src/nnue.rs`. Une autre, et ce script n'est plus le bon.
ARCH_SEAUX='    king_buckets: Some(KING_BUCKETS_16),'
ARCH_SANS_COUCHES='    layers: None,'
COUCHES='s/^    layers: None,$/    layers: Some(Layers { l1: 16, l2: 32 }),/'

# Ce que l'entraîneur écrit : l'identifiant de bullet (`net_id`), sans les
# superlots, et la taille du fichier CALCULÉE À LA MAIN par `Arch::bytes` :
#   e125te : 2 × (768 × 16 × 512 + 512 + 8 × 1 025) = 12 600 336 octets,
#     12 600 384 bourrés au multiple de 64 — celle de N10r16h512 et de e125t ;
#   n10r16h512l : 2 × (768 × 16 × 512 + 512) = 12 583 936 octets
#     d'accumulateur en `i16`, 2 × 8 × 16 × 512 = 131 072 de première couche
#     en `i16` (ADR-0048 : `i16` à × 512, et non plus `i8` à × 64), et
#     4 × (8 × 16 + 8 × 32 × 16 + 8 × 32 + 8 × 32 + 8) = 18 976 de biais et
#     de couches suivantes en `f32` — deux octets par `i16`, quatre par
#     `f32`, `QuantTarget` de bullet au commit épinglé — : 12 733 984,
#     12 734 016 bourrés. L'essai court la vérifie sur le fichier que bullet
#     écrit. Au premier format, 12 668 480 : le réseau refusé du 17 déc.,
#     requantifié depuis par `tools/requantifier-couche-dense.py`.
identifiant_de() { case $1 in n10r16h512l) echo 768x16hm-512-s8-l16x32 ;; e125te) echo 768x16hm-512-s8 ;; esac; }
taille_de() { case $1 in n10r16h512l) echo 12734016 ;; e125te) echo 12600384 ;; esac; }
superlots_de() { case $1 in n10r16h512l) echo 800 ;; e125te) echo 400 ;; esac; }
# Les superlots de l'essai court : un, et un par étape pour e125te.
superlots_essai_de() { case $1 in n10r16h512l) echo 1 ;; e125te) echo 4 ;; esac; }
transformation_de() { case $1 in n10r16h512l) echo "$COUCHES" ;; e125te) echo "" ;; esac; }
# Un dossier de compilation par arbre : un seul servirait le binaire du
# dernier arbre bâti à l'autre. Celui de l'arbre de `main`, celui de C4 et de
# B-0023 : sa compilation est déjà faite.
cible_de() { case $1 in n10r16h512l) echo "$NN/target-couches" ;; e125te) echo "$NN/target" ;; esac; }
levier_de() {
  case $1 in
  n10r16h512l) echo "les couches denses 16 et 32 ($COUCHES)" ;;
  e125te) echo "la recette en étapes, 18 + 18 de chauffe, 291, 73, sur les données de e125t" ;;
  esac
}

# Les étapes de e125te, celles de l'exemple avancé ramenées à 400 superlots,
# `SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN` : la chauffe qui monte puis
# redescend au poids 0,2, puis le pas de 1e-3 à 1e-6 et le poids de 0,2 à 0,5,
# puis le résultat seul au pas de 1e-5 à 1e-7.
ETAPES=(18:1e-4:5e-3:0.2:0.2 18:5e-3:1e-4:0.2:0.2 291:1e-3:1e-6:0.2:0.5 73:1e-5:1e-7:1:1)
arguments_de() { # nom, vrai|essai → les arguments de la recette
  local e
  case $1:$2 in
  n10r16h512l:vrai) echo --superlots 800 --wdl 0.5 --pas 0.001 ;;
  n10r16h512l:essai) echo --superlots 1 --wdl 0.5 --pas 0.001 ;;
  e125te:vrai) for e in "${ETAPES[@]}"; do printf -- '--etape %s ' "$e"; done ;;
  e125te:essai) for e in "${ETAPES[@]}"; do printf -- '--etape 1:%s ' "${e#*:}"; done ;;
  esac
}

# Les lignes de recette que l'entraîneur imprime, exigées ENTIÈRES : un
# réglage mal passé ne fait rien planter, il entraîne un autre réseau.
# Relevées sur le programme lui-même, compilé en release comme sur la carte
# (le 15 déc. 2026, J-2026-12-15-AD) : en debug, `0.3f32.powi(5)` rend
# 2.4300002e-6, et non le 2.4300007e-6 de toutes nos séances.
recette_de() { # nom, vrai|essai → les lignes attendues, une par ligne
  case $1:$2 in
  n10r16h512l:vrai) echo '  800 superlots, pas 0.001 → 2.4300007e-6, wdl 0.5 → 0.5, perte ^2, lot 16384, ply ≥ 16' ;;
  n10r16h512l:essai) echo '  1 superlots, pas 0.001 → 2.4300007e-6, wdl 0.5 → 0.5, perte ^2, lot 16384, ply ≥ 16' ;;
  e125te:vrai)
    printf '%s\n' '  400 superlots en 4 étapes, perte ^2, lot 16384, ply ≥ 16' \
      '  étape 1 : 18 superlots, pas 1e-4 → 5e-3, wdl 0.2 → 0.2' \
      '  étape 2 : 18 superlots, pas 5e-3 → 1e-4, wdl 0.2 → 0.2' \
      '  étape 3 : 291 superlots, pas 1e-3 → 1e-6, wdl 0.2 → 0.5' \
      '  étape 4 : 73 superlots, pas 1e-5 → 1e-7, wdl 1 → 1'
    ;;
  e125te:essai)
    printf '%s\n' '  4 superlots en 4 étapes, perte ^2, lot 16384, ply ≥ 16' \
      '  étape 1 : 1 superlots, pas 1e-4 → 5e-3, wdl 0.2 → 0.2' \
      '  étape 2 : 1 superlots, pas 5e-3 → 1e-4, wdl 0.2 → 0.2' \
      '  étape 3 : 1 superlots, pas 1e-3 → 1e-6, wdl 0.2 → 0.5' \
      '  étape 4 : 1 superlots, pas 1e-5 → 1e-7, wdl 1 → 1'
    ;;
  esac
}

# Les parties:positions de chaque réseau : un autre compte dirait d'autres
# données, donc deux leviers au lieu d'un.
#   n10r16h512l — celles de N10r16h512 (C4), la commande en tête de
#     `reseaux/n10r16h512-768x16hm-512-s8-800.sortie.txt` ;
#   e125te — celles de e125t, 79 jobs, en tête de
#     `reseaux/e125t-768x16hm-512-s8-400.sortie.txt`.
attendu_de() { case $1 in n10r16h512l) echo 141284632:16809185651 ;; e125te) echo 67587902:7182476895 ;; esac; }
# Et leurs jobs : les 86 du n° 21 et les 333 du n° 22 ; les 79 de e125t.
jobs_attendus_de() { case $1 in n10r16h512l) echo 419 ;; e125te) echo 79 ;; esac; }
# La durée du vrai, écrite avant : C4 a pris 76,5 s par superlot, e125t
# 75,5 s ; le premier superlot, plus lent, en prenait 87,4 et 86,6 — d'où le
# 0,87 qui passe du premier à la moyenne.
duree_attendue_de() {
  case $1 in
  n10r16h512l) echo "~17 h pour N10r16h512 en C4, plus ce que coûtent les couches" ;;
  e125te) echo "~8 h 25, celles de e125t" ;;
  esac
}
BRANCHE=reseau/c5
# 80 + 40 points de sauvegarde de ~118 Mo — l'état de l'optimiseur,
# `raw.bin`, `quantised.bin` —, soit ~14,2 Go, et une compilation de plus
# pour l'arbre à couches : 20 Go réservés, en Kio.
PLACE_POINTS=20971520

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

dire "séance C5, mode $MODE — dépôt $DEPOT"
verifier "le dépôt, sans fichier suivi modifié" git_d diff --quiet HEAD --
if git_d fetch -q origin && git_d switch -q main && git_d pull -q --ff-only; then
  dire "ok      main à jour (fetch, switch, pull --ff-only)"
  # La copie qui tourne est celle d'avant le pull : si main en apporte une
  # autre, c'est elle qu'il faut lancer.
  if ! cmp -s "$DEPOT/tools/seance-c5.sh" "$0"; then
    dire "ARRÊT : main apporte une autre version de ce script — relancer la même commande, rien n'a été lancé."
    exit 1
  fi
else
  dire "ÉCHEC   main à jour (fetch, switch, pull --ff-only)"
  ECHEC=1
fi
BASE=$(git_d rev-parse main)
verifier "la décision des données de C4 : tools/c3-donnees.tsv" test -s "$DECISION"
verifier "le registre des données de e125t : tools/$REGISTRE-jobs.tsv" test -s "$DEPOT/tools/$REGISTRE-jobs.tsv"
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
id_de() { echo "$(identifiant_de "$1")-$(superlots_de "$1")"; }
pousse() { git_d cat-file -e "origin/$BRANCHE:reseaux/$1-$(id_de "$1").bin" 2>/dev/null; }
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

# ---- 1. Les données : chaque job appris de chaque réseau, dans l'ordre de
# lancement, sous `$DONNEES/<génération>/<run>` — les chemins de C4 et de
# B-0023 ; les comptes sommés sur les registres, les colonnes trouvées par
# leur nom — elles ne sont pas au même rang d'une génération à l'autre —, et
# confrontés à ceux de la base.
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
# Les ensembles de chaque réseau, au format de la décision : génération,
# vagues, budget.
ensembles_de() {
  case $1 in
  n10r16h512l) grep -v '^#' "$DECISION" | grep -v '^[[:space:]]*$' ;;
  e125te) printf '%s\t*\t1250\n' "$REGISTRE" ;;
  esac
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
    dire "ARRÊT : $nom, $n jobs et $parties_n:$positions_n parties:positions aux registres — $(jobs_attendus_de "$nom") et $(attendu_de "$nom") attendus : d'autres données que sa base"
    exit 1
  fi
  dire "ok      $nom : $n jobs appris, $parties_n:$positions_n parties:positions, celles de sa base"
done
# Décompressés, ~1,15 fois l'artefact ; et la place des points de sauvegarde.
mkdir -p "$DONNEES"
verifier "la place pour ce qui manque, $((A_TELECHARGER / 1000000000)) Go d'artefacts, et 20 Go de points de sauvegarde" \
  place_libre "$DONNEES" $((A_TELECHARGER / 1024 * 115 / 100 + PLACE_POINTS))
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : pas assez de place, rien n'a été téléchargé."
  exit 1
fi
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

if [ "$MODE" != essai ] && command -v systemd-inhibit >/dev/null; then
  systemd-inhibit --what=sleep:idle --who=seance-c5 --why="entraînement NNUE" \
    sleep infinity >/dev/null 2>&1 &
  INHIBE=$!
  sleep 2
  if kill -0 "$INHIBE" 2>/dev/null; then dire "ok      mise en veille bloquée jusqu'à la fin"; else
    INHIBE=
    dire "ATTENTION : la mise en veille n'a pas pu être bloquée — régler l'alimentation à « jamais »"
  fi
fi

# ---- 2. Les arbres : un worktree à BASE par réseau, `main` à seize seaux et
# sans couches, puis la transformation du réseau — et rien d'autre, vérifié.
arbre() { # nom → imprime le dossier dont son entraîneur sera bâti
  local nom=$1 wt=$TRAVAIL/arbre-$1 t
  t=$(transformation_de "$nom")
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
    echo "le worktree de $nom ne rend pas main à l'identique" >&2
    return 1
  }
  [ "$(grep -cxF -- "$ARCH_SEAUX" "$wt/engine/src/nnue.rs")" = 1 ] &&
    [ "$(grep -cxF -- "$ARCH_SANS_COUCHES" "$wt/engine/src/nnue.rs")" = 1 ] || {
    echo "l'architecture de main n'est plus à seize seaux sans couches : ce script n'est plus le bon" >&2
    return 1
  }
  if [ -n "$t" ]; then
    sed -i "$t" "$wt/engine/src/nnue.rs" || return 1
    [ "$(git -C "$wt" diff --numstat)" = "$(printf '1\t1\tengine/src/nnue.rs')" ] || {
      echo "le worktree de $nom ne diffère pas de main d'exactement une ligne" >&2
      return 1
    }
  fi
  echo "$wt"
}

entrainer() { # nom du réseau, dossier de l'arbre, nom de la sortie, puis les arguments de l'entraîneur
  local nom=$1 wt=$2 sortie=$3
  shift 3
  (cd "$NN" && CARGO_TARGET_DIR="$(cible_de "$nom")" cargo run --manifest-path "$wt/tools/nnue-train/Cargo.toml" \
    --release --features cuda -- "$@") 2>&1 | tee "$NN/$sortie.sortie.txt"
}

fini() { # nom
  local id
  id=$(id_de "$1")
  grep -qF "RÉSEAU PRÊT : $1/shallowred-$id/quantised.bin" "$NN/$1.sortie.txt" 2>/dev/null &&
    [ -s "$NN/$1/shallowred-$id/quantised.bin" ]
}

# Un réseau refusé — par l'entraîneur ou par un contrôle — ou laissé à moitié
# par une coupure se met de côté avec sa sortie, JAMAIS ne s'efface : des
# heures de carte, que la relance refait, et qui restent publiables à la main
# si le réseau était sain.
mettre_de_cote() { # nom, raison
  local nom=$1 cote
  cote=$nom.$2-$(date +%Y%m%d-%H%M%S)
  [ -e "$NN/$nom" ] || [ -e "$NN/$nom.sortie.txt" ] || return 0
  { [ ! -e "$NN/$nom" ] || mv "$NN/$nom" "$NN/$cote"; } &&
    { [ ! -e "$NN/$nom.sortie.txt" ] || mv "$NN/$nom.sortie.txt" "$NN/$cote.sortie.txt"; } &&
    dire "  $nom mis de côté dans $NN/$cote — la relance le refait"
}

controler() { # nom de la sortie, réseau, vrai|essai
  local sortie_nom=$1 nom=$2 quoi=$3 sortie=$NN/$1.sortie.txt ok=0 f id taille ligne n
  n=$(if [ "$quoi" = essai ]; then superlots_essai_de "$nom"; else superlots_de "$nom"; fi)
  id=$(identifiant_de "$nom")-$n
  taille=$(taille_de "$nom")
  f=$NN/$sortie_nom/shallowred-$id/quantised.bin
  grep -qF "RÉSEAU PRÊT : $sortie_nom/shallowred-$id/quantised.bin" "$sortie" || {
    dire "  ÉCHEC $sortie_nom : pas de « RÉSEAU PRÊT : $sortie_nom/shallowred-$id/quantised.bin »"
    ok=1
  }
  # La taille calculée à la main : un entraîneur bâti sur un autre arbre
  # écrirait un réseau d'une autre forme, d'une autre taille.
  [ "$(stat -c %s "$f" 2>/dev/null)" = "$taille" ] || {
    dire "  ÉCHEC $sortie_nom : quantised.bin de $(stat -c %s "$f" 2>/dev/null || echo 0) octets, $taille attendus"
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
  done < <(recette_de "$nom" "$quoi")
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
  local nom=$1 message=$2 code id
  id=$(id_de "$nom")
  local d=$NN/$nom/shallowred-$id cible=reseaux/$nom-$id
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

# ---- 3. Les essais courts, un par réseau qui reste : son arbre se bâtit,
# l'entraîneur relit chaque octet de ses données, écrit un fichier à sa
# taille, imprime sa recette, et son premier superlot annonce la durée du
# vrai. Sauté pour un réseau poussé, ou fini qui attend seulement d'être
# contrôlé et poussé.
declare -A ARBRE
ESSAI=0
TOTAL=0
for nom in "${NOMS[@]}"; do
  if [ "$MODE" = tout ] && { pousse "$nom" || fini "$nom"; }; then
    dire "déjà fait  $nom — son essai court sauté"
    continue
  fi
  dire "— l'essai court de $nom"
  if ! wt=$(arbre "$nom"); then
    dire "  ÉCHEC essai-$nom : son arbre n'a pas pu être préparé"
    ESSAI=1
    continue
  fi
  ARBRE[$nom]=$wt
  mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
  rm -rf "${NN:?}/essai-$nom"
  # shellcheck disable=SC2046 # les arguments de la recette, découpés exprès
  entrainer "$nom" "$wt" "essai-$nom" --attendu "$(attendu_de "$nom")" $(arguments_de "$nom" essai) \
    --sortie "essai-$nom" "${dossiers[@]}" ||
    dire "  ÉCHEC essai-$nom : l'entraîneur a rendu une erreur"
  controler "essai-$nom" "$nom" essai || ESSAI=1
  s=$(duree_premier_superlot "$NN/essai-$nom.sortie.txt")
  if [ -n "$s" ]; then
    t=$((s * $(superlots_de "$nom") * 87 / 100))
    TOTAL=$((TOTAL + t))
    dire "  un premier superlot en $s s : $nom en ~$((t / 3600)) h $((t % 3600 / 60)) min ($(duree_attendue_de "$nom"))"
  else
    dire "  ATTENTION : la durée du superlot de $nom n'a pas pu être lue"
  fi
done
[ "$TOTAL" -gt 0 ] && dire "  la séance : ~$((TOTAL / 3600)) h $((TOTAL % 3600 / 60)) min d'entraînement, plus la relecture des données de chaque réseau"
if [ "$MODE" = essai ]; then
  if [ "$ESSAI" = 0 ]; then dire "ESSAI RÉUSSI — lancer : bash $DEPOT/tools/seance-c5.sh tout (veille)"; else dire "ESSAI ÉCHOUÉ — m'envoyer $RESUME"; fi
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

# ---- 4. Les réseaux, chacun poussé dès qu'il a passé ses contrôles.
B=0
for nom in "${NOMS[@]}"; do
  if pousse "$nom"; then
    dire "déjà poussé  $nom"
    continue
  fi
  ok=0
  if ! fini "$nom"; then
    if ! mettre_de_cote "$nom" interrompu; then
      dire "ÉCHEC : $NN/$nom n'a pas pu être mis de côté — $nom n'a pas été lancé"
      B=1
      continue
    fi
    wt=${ARBRE[$nom]:-}
    if [ -z "$wt" ] && ! wt=$(arbre "$nom"); then
      dire "ÉCHEC : l'arbre de $nom n'a pas pu être préparé — $nom n'a pas été lancé"
      B=1
      continue
    fi
    debut=$(date +%s)
    dire "lance   $nom — $(levier_de "$nom"), arbre $wt"
    mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
    # shellcheck disable=SC2046 # les arguments de la recette, découpés exprès
    entrainer "$nom" "$wt" "$nom" --attendu "$(attendu_de "$nom")" $(arguments_de "$nom" vrai) \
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
    if controler "$nom" "$nom" vrai; then
      publier "$nom" "Réseau NNUE de la séance C5 : $nom — main $BASE, puis $(levier_de "$nom") — tools/seance-c5.sh, tous les contrôles passés" || ok=1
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
