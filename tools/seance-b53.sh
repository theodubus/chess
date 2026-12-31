#!/usr/bin/env bash
# La séance de B-0053 sur la carte de Théo, sans surveillance : UN réseau, le
# jumeau de celui qui joue, qui apprend AUSSI de parties de Leela :
#   n10r16h384mg400bt — l'architecture, la recette et les données de
#           n10r16h384mg400, et un quart des positions vues tirées de deux mois
#           de parties de Leela relues par son réseau BT4.
# Le levier est la source d'un quart des positions, et rien d'autre. Le plan,
# les attendus et ce qu'il décide : J-2026-12-31-T. Il est commité et poussé sur
# `reseau/b53` dès qu'il passe TOUS ses contrôles.
#
#   bash tools/seance-b53.sh essai          # contrôles, puis l'essai court
#   bash tools/seance-b53.sh nuit           # l'essai court, puis le réseau
#   bash tools/seance-b53.sh nuit veille    # puis met la machine en veille
#
# Sur le modèle de `tools/seance-b117b.sh`, dont il garde les contrôles un à un.
#
# LES DONNÉES : les nôtres sont déjà sur la machine, un job qui n'y serait plus
# se retélécharge ; les deux fichiers de Leela, 24 Go, se téléchargent de Hugging
# Face au premier lancement, reprennent où ils se sont arrêtés, et ne prennent
# leur nom qu'une fois leur taille et leur empreinte vérifiées. La mise en
# veille est bloquée tant que le script tourne, à l'essai aussi. `Ctrl+Z` le fige
# et `fg` le reprend sans rien perdre ; un arrêt franc fait repartir le réseau de
# zéro.
#
# L'ESSAI COURT passe les quatre étapes, d'un superlot chacune : il relit
# chaque octet des données, bâtit l'entraîneur, vérifie la taille du fichier
# qu'il écrit et la recette qu'il imprime, ligne entière, la part de Leela
# comprise, et ANNONCE LA DURÉE du vrai — son premier superlot, fois 400, fois
# 0,87. IL SE TROMPE D'UN TIERS PAR DÉFAUT (J-2026-12-31-N) : AU-DELÀ DE VINGT
# HEURES ANNONCÉES, donc de trente vraies, il s'arrête sans rien lancer. Il
# s'arrête aussi si les scores de Leela ne sont pas à l'échelle où l'entraîneur
# les lit : un mélange à la mauvaise échelle serait un second levier.
#
# L'ENTRAÎNEUR LIT L'ARCHITECTURE DANS LE MOTEUR (`ARCH` et `HIDDEN` de
# `shallowred::nnue`) : le réseau a son `git worktree`, AU COMMIT ÉPINGLÉ
# CI-DESSOUS et sans une ligne changée, et son propre dossier de compilation —
# jamais le dépôt édité pendant qu'il tourne. Le commit est écrit dans ce
# script, pas pris au `main` du jour, qui peut embarquer une autre architecture
# avant que la séance parte. Le script lui-même tourne sur une copie hors du
# dépôt, que git ne touche pas : bash le lit au fil de l'eau, et le `git pull`
# du début ou le passage sur `reseau/b53` pourraient le changer sous lui.
#
# Tout vit sous `~/shallowred/` (Théo, 22 oct.). Relancé après une
# interruption, il refait le réseau qui n'est pas fini — un réseau refusé par
# l'entraîneur ou par un contrôle, ou laissé à moitié par une coupure, est mis
# de côté avec sa sortie, jamais effacé —, et ne refait rien une fois poussé.
set -uo pipefail

RACINE=${RACINE:-$HOME/shallowred}
DEPOT=${DEPOT:-$(cd "$(dirname "$0")/.." && pwd)}
DONNEES=${DONNEES:-$RACINE/donnees}
TRAVAIL=${TRAVAIL:-$RACINE/seances/b53}
MODE=${1:-}
VEILLE=${2:-}

usage() {
  echo "usage : $0 essai|nuit [veille]" >&2
  exit 2
}
case "$MODE" in essai | nuit) ;; *) usage ;; esac
case "$VEILLE" in "" | veille) ;; *) usage ;; esac
mkdir -p "$TRAVAIL"

# Sur une copie hors du dépôt, une seule fois.
if [ "${SEANCE_B53_COPIE:-}" != 1 ]; then
  cp "$0" "$TRAVAIL/seance-b53.sh" || exit 1
  DEPOT=$DEPOT SEANCE_B53_COPIE=1 exec bash "$TRAVAIL/seance-b53.sh" "$@"
fi

NN=$DEPOT/tools/nnue-train

NOMS=(n10r16h384mg400bt)
# Le commit dont l'entraîneur se bâtit : le `main` du 31 déc. 2026, qui joue
# n10r16h384mg400 — son architecture est donc déjà celle du réseau.
BASE=5b224ce0b7c133fd785109be0a4c38d472d1377a
# Le bloc `ARCH` d'`engine/src/nnue.rs`, ligne à ligne, et sa largeur, relus en
# entier avant de bâtir.
ARCH_ATTENDUE='pub const ARCH: Arch = Arch {
    king_buckets: Some(KING_BUCKETS_16),
    output_buckets: 8,
    threats: true,
    layers: None,
};'
LARGEUR_ATTENDUE='pub const HIDDEN: usize = 384;'
# Ce que l'entraîneur écrit : l'identifiant de bullet (`net_id`), et la taille
# du fichier CALCULÉE À LA MAIN — l'accumulateur des pièces et la sortie en
# `i16`, puis les 59 808 lignes de menaces, un octet par poids —, bourrée au
# multiple de 64 :
#   2 × (768 × 16 × 384 + 384)                               =  9 437 952
#   + 2 × 8 × (2 × 384 + 1)                                  =     12 304
#   + 59 808 × 384                                           = 22 966 272
#   = 32 416 528, et 32 416 576 au multiple de 64 : la taille de
# n10r16h384mg400, que bullet a écrit.
identifiant_de() { echo 768x16hm-384-menaces-s8; }
taille_de() { echo 32416576; }
cible_de() { echo "$NN/target-melange"; }
SUPERLOTS=400
# L'essai court : un superlot par étape.
SUPERLOTS_ESSAI=4
# Les étapes, celles de n10r16h384mg400, sa base,
# `SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN` : la chauffe qui monte puis
# redescend au poids 0,2, puis le pas de 1e-3 à 1e-6 et le poids de 0,2 à 0,5,
# puis le résultat seul au pas de 1e-5 à 1e-7 (`tools/seance-b22.sh`).
ETAPES=(18:1e-4:5e-3:0.2:0.2 18:5e-3:1e-4:0.2:0.2 291:1e-3:1e-6:0.2:0.5 73:1e-5:1e-7:1:1)
levier_de() { echo "un quart des positions tirées de Leela, contre n10r16h384mg400, sur nos seules données"; }
# La part des positions vues tirées de Leela : à un quart, ses positions passent
# autant de fois que les nôtres, deux environ (J-2026-12-31-T).
PART=0.25
arguments_de() { # vrai|essai → les arguments de la recette
  local e
  printf -- '--melange %s ' "$PART"
  case $1 in
  vrai) for e in "${ETAPES[@]}"; do printf -- '--etape %s ' "$e"; done ;;
  essai) for e in "${ETAPES[@]}"; do printf -- '--etape 1:%s ' "${e#*:}"; done ;;
  esac
}

# Les lignes de recette que l'entraîneur imprime, exigées ENTIÈRES : un
# réglage mal passé ne fait rien planter, il entraîne un autre réseau.
# Celles du vrai sont dans la sortie réelle de e125te, au caractère près ;
# celles de l'essai, relevées sur le programme le 18 déc. 2026 (T-0083).
# Celle du mélange est relevée sur le programme (`Format::Mixed`), 1,2110
# ramenant les scores de Leela à notre échelle, 400 / 330,3.
recette_de() { # vrai|essai → les lignes attendues, une par ligne
  printf '%s\n' '  mélange : 25.0 % des positions tirées de Leela, ses scores × 1.2110'
  case $1 in
  vrai)
    printf '%s\n' '  400 superlots en 4 étapes, perte ^2, lot 16384, ply ≥ 16' \
      '  étape 1 : 18 superlots, pas 1e-4 → 5e-3, wdl 0.2 → 0.2' \
      '  étape 2 : 18 superlots, pas 5e-3 → 1e-4, wdl 0.2 → 0.2' \
      '  étape 3 : 291 superlots, pas 1e-3 → 1e-6, wdl 0.2 → 0.5' \
      '  étape 4 : 73 superlots, pas 1e-5 → 1e-7, wdl 1 → 1'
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
# verrait sinon qu'au bout de la nuit, l'essai court ne passant qu'un superlot
# par étape.
recette_coherente() {
  local e n=0 i=0 total=0 lignes
  lignes=$(LC_ALL=C awk -v p="$PART" \
    'BEGIN {printf "  mélange : %.1f %% des positions tirées de Leela, ses scores × %.4f\n", 100 * p, 400 / 330.3}'
    printf '  %s superlots en %s étapes, perte ^2, lot 16384, ply ≥ 16\n' "$SUPERLOTS" "${#ETAPES[@]}"
    for e in "${ETAPES[@]}"; do
      i=$((i + 1))
      IFS=: read -r n a b c d <<<"$e"
      printf '  étape %s : %s superlots, pas %s → %s, wdl %s → %s\n' "$i" "$n" "$a" "$b" "$c" "$d"
    done)
  for e in "${ETAPES[@]}"; do total=$((total + ${e%%:*})); done
  [ "$total" = "$SUPERLOTS" ] && [ "$lignes" = "$(recette_de vrai)" ]
}

# Les données, celles de n10r16h384mg400 :
# « génération<tab>vagues<tab>budget » par ligne, les jobs appris seuls ; leur
# nombre et leurs parties:positions, ceux de sa sortie. Un autre
# compte dirait d'autres données, donc un second levier.
ensembles_de() { printf 'b24\t*\t*\nb23\t*\t1250\n'; }
attendu_de() { echo 227195666:23999771161; }
jobs_attendus_de() { echo 270; }
# Les fichiers de Leela : « jeu nom octets sha256 » (`tools/references/
# leela-bt4-2026-12-31.txt`, que Théo a relevé), les deux mois les plus récents
# de la même chaîne — tables à sept pièces complètes, filtre v6, doublons ôtés.
LEELA=(
  "linrock_relabel_1 test80-2022-11-nov-16tb7p.v6-dd.min.relabel-BT4-tf13tune.binpack 13280433826 d8e34dfa6f6c066d91f25d390a61f30280dbe089a62235943cb1be37f474fbff"
  "linrock_relabel_2 test80-2023-02-feb-16tb7p.v6-dd.min.relabel-BT4-tf13tune.binpack 10359292788 46f00adec322a7cbd4b7257401a31e7b98525143337e06bb2f397b3777b2dce1"
)
LEELA_URL=https://huggingface.co/datasets/vondele
# L'échelle de leurs scores, ajustée par l'entraîneur sur un échantillon : à un
# tiers près de celle qu'il suppose, 330,3. Le premier fichier de Leela, celui
# de 2021, rendait 282,1 ; l'entraîneur, lui, ne refuse qu'au-delà d'un facteur
# deux.
ECHELLE_MIN=230 ECHELLE_MAX=430
# La durée du vrai, écrite avant (J-2026-12-31-T) : n10r16h384mg400 a pris
# 140 s le superlot, une pause de la machine mise à part.
duree_attendue_de() { echo "~16 h attendues, de 14 h à 21 h"; }
# Au-delà, rien ne se lance : la forme se rediscute avant d'y passer la carte.
DUREE_MAX_H=20
BRANCHE=reseau/b53
# 40 points de sauvegarde — l'état de l'optimiseur, `raw.bin`,
# `quantised.bin` —, de ~480 Mo chacun, soit ~19 Go, et une compilation :
# 22 Go réservés.
place_de() { echo 22; }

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
# L'architecture d'un fichier `nnue.rs` : le bloc `ARCH` et la largeur, relus
# en entier contre ceux qu'on attend.
architecture_attendue() { # fichier, bloc `ARCH`, ligne de la largeur
  [ "$(sed -n '/^pub const ARCH: Arch = Arch {$/,/^};$/p' "$1")" = "$2" ] &&
    [ "$(grep '^pub const HIDDEN: usize = ' "$1")" = "$3" ]
}

dire "séance B-0053, le mélange avec Leela, mode $MODE — dépôt $DEPOT"
verifier "le dépôt, sans fichier suivi modifié" git_d diff --quiet HEAD --
if git_d fetch -q origin && git_d switch -q main && git_d pull -q --ff-only; then
  dire "ok      main à jour (fetch, switch, pull --ff-only)"
  # La copie qui tourne est celle d'avant le pull : si main en apporte une
  # autre, c'est elle qu'il faut lancer.
  if ! cmp -s "$DEPOT/tools/seance-b53.sh" "$0"; then
    dire "ARRÊT : main apporte une autre version de ce script — relancer la même commande, rien n'a été lancé."
    exit 1
  fi
else
  dire "ÉCHEC   main à jour (fetch, switch, pull --ff-only)"
  ECHEC=1
fi
verifier "le commit de la séance, ${BASE:0:8}, dans main" git_d merge-base --is-ancestor "$BASE" main
NNUE_BASE=$TRAVAIL/nnue-base.rs
git_d show "$BASE:engine/src/nnue.rs" >"$NNUE_BASE" 2>/dev/null
verifier "le code de départ, celui du réseau qui joue : seize seaux, huit sorties, 384 unités, les menaces" \
  architecture_attendue "$NNUE_BASE" "$ARCH_ATTENDUE" "$LARGEUR_ATTENDUE"
verifier "la recette du script, ses étapes et ses lignes exigées d'accord : $SUPERLOTS superlots en ${#ETAPES[@]} étapes" \
  recette_coherente
verifier "gh, connecté à GitHub" gh auth status
verifier "curl" command -v curl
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
id_de() { echo "$(identifiant_de "$1")-$SUPERLOTS"; }
pousse() { git_d cat-file -e "origin/$BRANCHE:reseaux/$1-$(id_de "$1").bin" 2>/dev/null; }
fini() { # nom : l'entraînement est allé au bout, sa sortie et son fichier là
  local id
  id=$(id_de "$1")
  grep -qF "RÉSEAU PRÊT : $1/shallowred-$id/quantised.bin" "$NN/$1.sortie.txt" 2>/dev/null &&
    [ -s "$NN/$1/shallowred-$id/quantised.bin" ]
}
git_d fetch -q origin
A_FAIRE=()
for nom in "${NOMS[@]}"; do
  if pousse "$nom"; then dire "déjà poussé  $nom — rien à refaire"; else A_FAIRE+=("$nom"); fi
done
if [ "${#A_FAIRE[@]}" = 0 ]; then
  dire "FIN : ok — tout est sur $BRANCHE, rien à refaire"
  exit 0
fi
NOMS=("${A_FAIRE[@]}")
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
      # Les réseaux partagent leurs jobs : chacun ne se télécharge qu'une fois.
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
A_PRENDRE_LEELA=0
for ligne in "${LEELA[@]}"; do
  read -r _ fichier octets _ <<<"$ligne"
  [ -e "$DONNEES/leela-bt4/$fichier" ] ||
    A_PRENDRE_LEELA=$((A_PRENDRE_LEELA + octets - $(stat -c %s "$DONNEES/leela-bt4/$fichier.partiel" 2>/dev/null || echo 0)))
done
PLACE=0
for nom in "${NOMS[@]}"; do PLACE=$((PLACE + $(place_de "$nom"))); done
verifier "la place pour ce qui manque, $((A_TELECHARGER / 1000000000)) Go d'artefacts, $((A_PRENDRE_LEELA / 1000000000)) Go de Leela, et $PLACE Go de points de sauvegarde" \
  place_libre "$DONNEES" $((A_TELECHARGER / 1024 * 115 / 100 + A_PRENDRE_LEELA / 1024 + PLACE * 1048576))
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : pas assez de place, rien n'a été téléchargé. Ce qui en occupe le plus :"
  du -sh "$DONNEES"/*/ "$NN"/*/ 2>/dev/null | sort -rh | head -8 | while IFS= read -r ligne; do dire "  $ligne"; done
  exit 1
fi

# La veille bloquée avant le téléchargement, à l'essai aussi : une donnée à
# reprendre peut durer plus que le délai de mise en veille d'un portable.
if command -v systemd-inhibit >/dev/null; then
  systemd-inhibit --what=sleep:idle --who=seance-b53 --why="entraînement NNUE" \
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

# Les parties de Leela : téléchargées à côté, reprises où elles en étaient,
# renommées une fois leur taille et leur empreinte vérifiées. Un fichier qui
# porte son nom est donc entier ; l'entraîneur le relit bloc par bloc ensuite.
mkdir -p "$DONNEES/leela-bt4"
FICHIERS_LEELA=()
for ligne in "${LEELA[@]}"; do
  read -r jeu fichier octets empreinte <<<"$ligne"
  f=$DONNEES/leela-bt4/$fichier
  FICHIERS_LEELA+=("$f")
  if [ ! -e "$f" ]; then
    if [ "$(stat -c %s "$f.partiel" 2>/dev/null || echo 0)" != "$octets" ]; then
      dire "télécharge $fichier, $((octets / 1000000000)) Go"
      curl -fL --no-progress-meter --retry 5 --retry-delay 10 -C - -o "$f.partiel" "$LEELA_URL/$jeu/resolve/main/$fichier" || {
        dire "ARRÊT : le téléchargement de $fichier a échoué — relancer reprend où il s'est arrêté."
        exit 1
      }
    fi
    dire "vérifie l'empreinte de $fichier"
    if [ "$(stat -c %s "$f.partiel")" != "$octets" ] || [ "$(sha256sum "$f.partiel" | cut -d' ' -f1)" != "$empreinte" ]; then
      rm -f "$f.partiel"
      dire "ARRÊT : $fichier n'a pas la taille ou l'empreinte attendue, retiré — relancer le retélécharge ; s'il revient pareil, me le dire."
      exit 1
    fi
    mv "$f.partiel" "$f" || exit 1
  fi
  if [ "$(stat -c %s "$f")" != "$octets" ]; then
    dire "ARRÊT : $f fait $(stat -c %s "$f") octets, $octets attendus — l'effacer et relancer."
    exit 1
  fi
  dire "ok      Leela : $fichier"
done

# ---- 2. Les arbres : un worktree à BASE par réseau, sans une ligne changée,
# puis son architecture relue en entier.
arbre() { # nom → imprime le dossier dont son entraîneur sera bâti
  local nom=$1 wt=$TRAVAIL/arbre-$1
  # Un worktree d'un autre commit se refait.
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
    echo "le worktree de $nom ne rend pas le commit de la séance à l'identique" >&2
    return 1
  }
  architecture_attendue "$wt/engine/src/nnue.rs" "$ARCH_ATTENDUE" "$LARGEUR_ATTENDUE" || {
    echo "l'architecture de l'arbre de $nom n'est pas la sienne" >&2
    return 1
  }
  echo "$wt"
}

entrainer() { # nom du réseau, dossier de l'arbre, nom de la sortie, puis les arguments de l'entraîneur
  local nom=$1 wt=$2 sortie=$3
  shift 3
  (cd "$NN" && CARGO_TARGET_DIR="$(cible_de "$nom")" cargo run --locked --manifest-path "$wt/tools/nnue-train/Cargo.toml" \
    --release --features cuda -- "$@") 2>&1 | tee "$NN/$sortie.sortie.txt"
}

# Un réseau refusé — par l'entraîneur ou par un contrôle — ou laissé à moitié
# par une coupure se met de côté avec sa sortie, JAMAIS ne s'efface : une nuit
# de carte, que la relance refait, et qui reste publiable à la main si le
# réseau était sain.
mettre_de_cote() { # nom, raison
  local nom=$1 cote
  cote=$nom.$2-$(date +%Y%m%d-%H%M%S)
  [ -e "$NN/$nom" ] || [ -e "$NN/$nom.sortie.txt" ] || return 0
  { [ ! -e "$NN/$nom" ] || mv "$NN/$nom" "$NN/$cote"; } &&
    { [ ! -e "$NN/$nom.sortie.txt" ] || mv "$NN/$nom.sortie.txt" "$NN/$cote.sortie.txt"; } &&
    dire "  $nom mis de côté dans $NN/$cote — la relance le refait"
}

controler() { # nom de la sortie, réseau, vrai|essai
  local sortie_nom=$1 nom=$2 quoi=$3 sortie=$NN/$1.sortie.txt ok=0 f id taille ligne echelle
  id=$(identifiant_de "$nom")-$(if [ "$quoi" = essai ]; then echo "$SUPERLOTS_ESSAI"; else echo "$SUPERLOTS"; fi)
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
  done < <(recette_de "$quoi")
  # Les scores de Leela à l'échelle où l'entraîneur les ramène à la nôtre.
  echelle=$(grep -o 'échelle ajustée [0-9]*' "$sortie" | head -1 | grep -o '[0-9]*$')
  if [ -z "$echelle" ] || [ "$echelle" -lt "$ECHELLE_MIN" ] || [ "$echelle" -gt "$ECHELLE_MAX" ]; then
    dire "  ÉCHEC $sortie_nom : l'échelle des scores de Leela, « $echelle », hors de $ECHELLE_MIN à $ECHELLE_MAX"
    ok=1
  else
    dire "  l'échelle des scores de Leela, ajustée : $echelle, pour 330 supposés"
  fi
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

# ---- 3. Les essais courts, un par réseau qui reste : l'arbre se bâtit,
# l'entraîneur relit chaque octet des données, passe les quatre étapes d'un
# superlot chacune, écrit un fichier à sa taille, imprime sa recette, et son
# premier superlot annonce la durée du vrai. Sauté pour un réseau fini, qui
# attend seulement d'être contrôlé et poussé. Un essai raté arrête la séance
# avant tout entraînement, quand Théo est encore devant ; au mode `essai`, les
# suivants se font quand même, pour tout apprendre d'un coup.
declare -A ARBRE
ESSAI=0
for nom in "${NOMS[@]}"; do
  if fini "$nom"; then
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
  entrainer "$nom" "$wt" "essai-$nom" --attendu "$(attendu_de "$nom")" $(arguments_de essai) --sortie "essai-$nom" "${dossiers[@]}" "${FICHIERS_LEELA[@]}" ||
    dire "  ÉCHEC essai-$nom : l'entraîneur a rendu une erreur"
  controler "essai-$nom" "$nom" essai || ESSAI=1
  s=$(duree_premier_superlot "$NN/essai-$nom.sortie.txt")
  if [ -n "$s" ]; then
    t=$((s * SUPERLOTS * 87 / 100))
    dire "  un premier superlot en $s s : $nom en ~$((t / 3600)) h $((t % 3600 / 60)) min ($(duree_attendue_de "$nom")), plus la relecture des données"
    if [ "$t" -gt $((DUREE_MAX_H * 3600)) ]; then
      dire "  ÉCHEC essai-$nom : plus de $DUREE_MAX_H h annoncées — la forme se rediscute avant d'y passer la carte"
      ESSAI=1
    fi
  else
    dire "  ATTENTION : la durée du superlot n'a pas pu être lue"
  fi
done
if [ "$MODE" = essai ]; then
  if [ "$ESSAI" = 0 ]; then dire "ESSAI RÉUSSI — lancer le vrai : bash $DEPOT/tools/seance-b53.sh nuit veille"; else dire "ESSAI ÉCHOUÉ — m'envoyer $RESUME"; fi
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
    wt=${ARBRE[$nom]}
    debut=$(date +%s)
    dire "lance   $nom — $(levier_de "$nom"), arbre $wt"
    mapfile -t dossiers <"$TRAVAIL/dossiers-$nom.txt"
    # shellcheck disable=SC2046 # les arguments de la recette, découpés exprès
    entrainer "$nom" "$wt" "$nom" --attendu "$(attendu_de "$nom")" $(arguments_de vrai) --sortie "$nom" "${dossiers[@]}" "${FICHIERS_LEELA[@]}"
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
      publier "$nom" "Réseau NNUE de la séance B-0053 : $nom — main $BASE, $(levier_de "$nom") — tools/seance-b53.sh, tous les contrôles passés" || ok=1
    else
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  [ "$ok" = 0 ] || B=1
done

if [ "$B" = 0 ]; then
  dire "FIN : ok — ${NOMS[*]} sur $BRANCHE, sa sortie dans $NN"
  dire "LA SÉANCE EST FINIE : le réseau est poussé"
else
  dire "FIN : ÉCHEC — le détail plus haut, et dans $RESUME ; relancer reprend où il s'est arrêté"
fi
[ "$B" = 0 ]
