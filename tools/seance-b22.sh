#!/usr/bin/env bash
# La séance de D-0116 sur la carte de Théo, sans surveillance (T-0160, B-0022) :
# trois réseaux COURTS, à 400 superlots au lieu de 800, sur les données et à la
# recette de n10r16h512g, le réseau qui joue (F-0007). Ils ne sont pas faits
# pour entrer : ils disent quelle forme mérite l'entraînement long (B-0028).
# Chacun à UN levier, dans l'ordre de la séance :
#   n10r16h512g400 — la base : n10r16h512g à moitié de superlots, rien d'autre.
#           Contre n10r16h512g, elle dit ce que valent les passes.
#   n10r16h768g400 — le large : 768 unités cachées au lieu de 512, contre la
#           base (B-0022).
#   n10r16h512s16g400 — les sorties : seize seaux de sortie au lieu de huit,
#           contre la base (B-0066).
# Le plan, les attendus et ce que chacun décide : J-2026-12-25-M. Chaque réseau
# est commité et poussé seul sur `reseau/b22` dès qu'il passe TOUS ses
# contrôles.
#
#   bash tools/seance-b22.sh essai           # contrôles, puis l'essai court de
#                                            # chaque réseau qui manque, ~10 min chacun
#   bash tools/seance-b22.sh nuit            # LE RÉSEAU SUIVANT, un seul : la même
#                                            # commande chaque nuit, trois fois
#   bash tools/seance-b22.sh nuit veille     # puis met la machine en veille
#   bash tools/seance-b22.sh tout [veille]   # tous ceux qui manquent, ~31 h
#   bash tools/seance-b22.sh base|large|sorties [veille]   # celui-là
#
# LES DONNÉES sont celles de n10r16h512g, déjà sur la machine depuis
# `tools/seance-b148.sh` ; un job qui n'y serait plus se retélécharge. La mise
# en veille est bloquée tant que le script tourne, à l'essai aussi.
#
# L'ESSAI COURT passe les quatre étapes, d'un superlot chacune : il relit
# chaque octet des données, bâtit l'entraîneur, vérifie la taille du fichier
# qu'il écrit et la recette qu'il imprime, ligne entière, et ANNONCE LA DURÉE
# du vrai — son premier superlot, fois 400, fois 0,87. Il se rejoue avant
# chaque réseau.
#
# L'ENTRAÎNEUR LIT L'ARCHITECTURE DANS LE MOTEUR (`ARCH` et `HIDDEN` de
# `shallowred::nnue`) : chaque réseau a son `git worktree`, `main` à une seule
# ligne changée au plus, vérifiée, et son propre dossier de compilation —
# jamais le dépôt édité pendant qu'il tourne, ni le binaire d'un arbre lancé
# pour l'autre. LES TROIS PARTENT DU MÊME COMMIT, celui de `main` au premier
# lancement, gardé dans `base.txt` du dossier de la séance : `main` avance
# entre deux nuits, et un entraîneur changé serait un second levier. Effacer
# ce fichier fait repartir du `main` du jour. Le script lui-même tourne sur
# une copie hors du dépôt, que git ne touche pas : bash le lit au fil de
# l'eau, et le `git pull` du début ou le passage sur `reseau/b22` pourraient
# le changer sous lui.
#
# Tout vit sous `~/shallowred/` (Théo, 22 oct.). Relancé après une
# interruption, il reprend où il s'est arrêté : au réseau qui n'est pas fini —
# un réseau refusé par l'entraîneur ou par un contrôle, ou laissé à moitié par
# une coupure, est mis de côté avec sa sortie, jamais effacé, et la relance le
# refait —, et il saute ce qui est déjà poussé.
set -uo pipefail

RACINE=${RACINE:-$HOME/shallowred}
DEPOT=${DEPOT:-$(cd "$(dirname "$0")/.." && pwd)}
DONNEES=${DONNEES:-$RACINE/donnees}
TRAVAIL=${TRAVAIL:-$RACINE/seances/b22}
MODE=${1:-}
VEILLE=${2:-}

usage() {
  echo "usage : $0 essai|nuit|tout|base|large|sorties [veille]" >&2
  exit 2
}
case "$MODE" in essai | nuit | tout | base | large | sorties) ;; *) usage ;; esac
case "$VEILLE" in "" | veille) ;; *) usage ;; esac
mkdir -p "$TRAVAIL"

# Sur une copie hors du dépôt, une seule fois.
if [ "${SEANCE_B22_COPIE:-}" != 1 ]; then
  cp "$0" "$TRAVAIL/seance-b22.sh" || exit 1
  DEPOT=$DEPOT SEANCE_B22_COPIE=1 exec bash "$TRAVAIL/seance-b22.sh" "$@"
fi

NN=$DEPOT/tools/nnue-train

# Les trois réseaux, dans l'ordre de la séance ; un nom court en désigne un.
TOUS=(n10r16h512g400 n10r16h768g400 n10r16h512s16g400)
case "$MODE" in
base) NOMS=(n10r16h512g400) ;;
large) NOMS=(n10r16h768g400) ;;
sorties) NOMS=(n10r16h512s16g400) ;;
*) NOMS=("${TOUS[@]}") ;;
esac
# L'architecture de `main`, celle du réseau qui joue : le bloc `ARCH`
# d'`engine/src/nnue.rs`, ligne à ligne, et sa largeur. Une autre, et ce
# script n'est plus le bon. Puis, par réseau, sa transformation — une ligne ou
# aucune —, et ce que l'arbre doit porter ensuite, relu en entier.
ARCH_ATTENDUE='pub const ARCH: Arch = Arch {
    king_buckets: Some(KING_BUCKETS_16),
    output_buckets: 8,
    layers: None,
};'
LARGEUR_ATTENDUE='pub const HIDDEN: usize = 512;'
transformation_de() {
  case $1 in
  n10r16h512g400) ;;
  n10r16h768g400) echo 's/^pub const HIDDEN: usize = 512;$/pub const HIDDEN: usize = 768;/' ;;
  n10r16h512s16g400) echo '/^pub const ARCH: Arch = Arch {$/,/^};$/s/^    output_buckets: 8,$/    output_buckets: 16,/' ;;
  esac
}
arch_de() { if [ "$1" = n10r16h512s16g400 ]; then echo "${ARCH_ATTENDUE/output_buckets: 8,/output_buckets: 16,}"; else echo "$ARCH_ATTENDUE"; fi; }
largeur_de() { if [ "$1" = n10r16h768g400 ]; then echo "${LARGEUR_ATTENDUE/512/768}"; else echo "$LARGEUR_ATTENDUE"; fi; }
# Ce que l'entraîneur écrit : l'identifiant de bullet (`net_id`), et la
# taille du fichier CALCULÉE À LA MAIN, 2 × (768 × 16 × H + H + S × (2H + 1))
# bourré au multiple de 64 — la formule rend bien les 12 600 384 octets de
# n10r16h512g, que bullet a écrits :
#   768 unités : 2 × (9 437 184 + 768 + 8 × 1 537) = 18 900 496, 18 900 544 ;
#   seize sorties : 2 × (6 291 456 + 512 + 16 × 1 025) = 12 616 736, 12 616 768.
identifiant_de() {
  case $1 in
  n10r16h512g400) echo 768x16hm-512-s8 ;;
  n10r16h768g400) echo 768x16hm-768-s8 ;;
  n10r16h512s16g400) echo 768x16hm-512-s16 ;;
  esac
}
taille_de() { case $1 in n10r16h512g400) echo 12600384 ;; n10r16h768g400) echo 18900544 ;; n10r16h512s16g400) echo 12616768 ;; esac; }
# Un dossier de compilation par arbre : un seul servirait le binaire du
# dernier arbre bâti à l'autre. Celui de la base est celui des séances
# d'avant : sa compilation est déjà faite.
cible_de() { case $1 in n10r16h512g400) echo "$NN/target" ;; n10r16h768g400) echo "$NN/target-large" ;; n10r16h512s16g400) echo "$NN/target-sorties" ;; esac; }
SUPERLOTS=400
# L'essai court : un superlot par étape.
SUPERLOTS_ESSAI=4
# Les étapes, celles de n10r16h512g à moitié — 36, 36, 582 et 146 —,
# `SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN` : la chauffe qui monte puis
# redescend au poids 0,2, puis le pas de 1e-3 à 1e-6 et le poids de 0,2 à 0,5,
# puis le résultat seul au pas de 1e-5 à 1e-7. Ce sont celles de e125te, au
# caractère près (`tools/seance-c5.sh`).
ETAPES=(18:1e-4:5e-3:0.2:0.2 18:5e-3:1e-4:0.2:0.2 291:1e-3:1e-6:0.2:0.5 73:1e-5:1e-7:1:1)
levier_de() {
  case $1 in
  n10r16h512g400) echo "la base : n10r16h512g à 400 superlots au lieu de 800" ;;
  n10r16h768g400) echo "la largeur contre la base : 768 unités au lieu de 512" ;;
  n10r16h512s16g400) echo "les sorties contre la base : seize seaux au lieu de huit" ;;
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
# Celles du vrai sont dans la sortie réelle de e125te, au caractère près ;
# celles de l'essai, relevées sur le programme le 18 déc. 2026 (T-0083).
recette_de() { # vrai|essai → les lignes attendues, une par ligne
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
  lignes=$(printf '  %s superlots en %s étapes, perte ^2, lot 16384, ply ≥ 16\n' "$SUPERLOTS" "${#ETAPES[@]}"
    for e in "${ETAPES[@]}"; do
      i=$((i + 1))
      IFS=: read -r n a b c d <<<"$e"
      printf '  étape %s : %s superlots, pas %s → %s, wdl %s → %s\n' "$i" "$n" "$a" "$b" "$c" "$d"
    done)
  for e in "${ETAPES[@]}"; do total=$((total + ${e%%:*})); done
  [ "$total" = "$SUPERLOTS" ] && [ "$lignes" = "$(recette_de vrai)" ]
}

# Les données, les mêmes pour les trois, celles de n10r16h512g :
# « génération<tab>vagues<tab>budget » par ligne, les jobs appris seuls ; leur
# nombre et leurs parties:positions, ceux de la sortie de n10r16h512g. Un autre
# compte dirait d'autres données, donc un second levier.
ensembles_de() { printf 'b24\t*\t*\nb23\t*\t1250\n'; }
attendu_de() { echo 227195666:23999771161; }
jobs_attendus_de() { echo 270; }
# La durée du vrai, écrite avant (J-2026-12-25-M) : n10r16h512g a pris 78,2 s
# par superlot en moyenne, 88,8 au premier — d'où le 0,87 qui passe du premier
# à la moyenne ; le large, prolongé des largeurs de C3.
duree_attendue_de() {
  case $1 in
  n10r16h768g400) echo "~13 h 45 attendues, de 12 h 30 à 15 h 30" ;;
  *) echo "~8 h 42 attendues, la moitié de n10r16h512g, à 3 % près" ;;
  esac
}
BRANCHE=reseau/b22
# 40 points de sauvegarde par réseau — l'état de l'optimiseur, `raw.bin`,
# `quantised.bin` —, de ~118 Mo chacun à 512 unités, ~177 à 768, soit 4,7 et
# 7,1 Go, et une compilation de plus pour les deux derniers : 6, 10 et 8 Go
# réservés.
place_de() { case $1 in n10r16h512g400) echo 6 ;; n10r16h768g400) echo 10 ;; n10r16h512s16g400) echo 8 ;; esac; }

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
# L'architecture d'un fichier `nnue.rs` : le bloc `ARCH` et la largeur, ceux
# du réseau nommé — ceux de `main` pour la base.
architecture_attendue() { # fichier, nom du réseau
  [ "$(sed -n '/^pub const ARCH: Arch = Arch {$/,/^};$/p' "$1")" = "$(arch_de "$2")" ] &&
    [ "$(grep '^pub const HIDDEN: usize = ' "$1")" = "$(largeur_de "$2")" ]
}

dire "séance B-0022, mode $MODE — dépôt $DEPOT"
verifier "le dépôt, sans fichier suivi modifié" git_d diff --quiet HEAD --
if git_d fetch -q origin && git_d switch -q main && git_d pull -q --ff-only; then
  dire "ok      main à jour (fetch, switch, pull --ff-only)"
  # La copie qui tourne est celle d'avant le pull : si main en apporte une
  # autre, c'est elle qu'il faut lancer.
  if ! cmp -s "$DEPOT/tools/seance-b22.sh" "$0"; then
    dire "ARRÊT : main apporte une autre version de ce script — relancer la même commande, rien n'a été lancé."
    exit 1
  fi
else
  dire "ÉCHEC   main à jour (fetch, switch, pull --ff-only)"
  ECHEC=1
fi
# Le commit dont les trois entraîneurs se bâtissent : le `main` du premier
# lancement, gardé — sans quoi deux nuits compareraient deux entraîneurs.
EPINGLE=$TRAVAIL/base.txt
if [ -s "$EPINGLE" ]; then
  BASE=$(cat "$EPINGLE")
  verifier "le commit de la séance, ${BASE:0:8}, celui du premier lancement, dans main" \
    git_d merge-base --is-ancestor "$BASE" main
else
  BASE=$(git_d rev-parse main)
  dire "ok      le commit de la séance : ${BASE:0:8}, le main d'aujourd'hui"
fi
NNUE_BASE=$TRAVAIL/nnue-base.rs
git_d show "$BASE:engine/src/nnue.rs" >"$NNUE_BASE" 2>/dev/null
verifier "son architecture, celle du réseau qui joue : seize seaux, huit sorties, sans couches, largeur 512" \
  architecture_attendue "$NNUE_BASE" n10r16h512g400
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

# Le commit se garde dès que les contrôles d'avant passent.
[ -s "$EPINGLE" ] || printf '%s\n' "$BASE" >"$EPINGLE"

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
# Une nuit, un entraînement : le premier réseau qui manque. Un réseau fini
# mais pas encore poussé passe devant lui, il ne prend qu'une minute.
if [ "$MODE" = nuit ]; then
  A_FAIRE=()
  for nom in "${NOMS[@]}"; do
    A_FAIRE+=("$nom")
    fini "$nom" || break
  done
  NOMS=("${A_FAIRE[@]}")
  dire "cette nuit : ${NOMS[*]}"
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
PLACE=0
for nom in "${NOMS[@]}"; do PLACE=$((PLACE + $(place_de "$nom"))); done
verifier "la place pour ce qui manque, $((A_TELECHARGER / 1000000000)) Go d'artefacts, et $PLACE Go de points de sauvegarde" \
  place_libre "$DONNEES" $((A_TELECHARGER / 1024 * 115 / 100 + PLACE * 1048576))
if [ "$ECHEC" != 0 ]; then
  dire "ARRÊT : pas assez de place, rien n'a été téléchargé. Ce qui en occupe le plus :"
  du -sh "$DONNEES"/*/ "$NN"/*/ 2>/dev/null | sort -rh | head -8 | while IFS= read -r ligne; do dire "  $ligne"; done
  exit 1
fi

# La veille bloquée avant le téléchargement, à l'essai aussi : une donnée à
# reprendre peut durer plus que le délai de mise en veille d'un portable.
if command -v systemd-inhibit >/dev/null; then
  systemd-inhibit --what=sleep:idle --who=seance-b22 --why="entraînement NNUE" \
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

# ---- 2. Les arbres : un worktree à BASE par réseau, sa transformation — et
# rien d'autre, compté ligne à ligne, puis son architecture relue en entier.
arbre() { # nom → imprime le dossier dont son entraîneur sera bâti
  local nom=$1 wt=$TRAVAIL/arbre-$1 t lignes
  t=$(transformation_de "$nom")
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
  lignes=
  if [ -n "$t" ]; then
    sed -i "$t" "$wt/engine/src/nnue.rs" || return 1
    lignes=$(printf '1\t1\tengine/src/nnue.rs')
  fi
  [ "$(git -C "$wt" diff --numstat)" = "$lignes" ] || {
    echo "le worktree de $nom ne diffère pas du commit de la séance de sa seule ligne" >&2
    return 1
  }
  architecture_attendue "$wt/engine/src/nnue.rs" "$nom" || {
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
  local sortie_nom=$1 nom=$2 quoi=$3 sortie=$NN/$1.sortie.txt ok=0 f id taille ligne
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
TOTAL=0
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
  entrainer "$nom" "$wt" "essai-$nom" --attendu "$(attendu_de "$nom")" $(arguments_de essai) --sortie "essai-$nom" "${dossiers[@]}" ||
    dire "  ÉCHEC essai-$nom : l'entraîneur a rendu une erreur"
  controler "essai-$nom" "$nom" essai || ESSAI=1
  s=$(duree_premier_superlot "$NN/essai-$nom.sortie.txt")
  if [ -n "$s" ]; then
    t=$((s * SUPERLOTS * 87 / 100))
    TOTAL=$((TOTAL + t))
    dire "  un premier superlot en $s s : $nom en ~$((t / 3600)) h $((t % 3600 / 60)) min ($(duree_attendue_de "$nom")), plus la relecture des données"
  else
    dire "  ATTENTION : la durée du superlot n'a pas pu être lue"
  fi
done
if [ "$MODE" = essai ]; then
  [ "$TOTAL" = 0 ] || dire "  la séance : ~$((TOTAL / 3600)) h $((TOTAL % 3600 / 60)) min d'entraînement en tout, une nuit par réseau"
  if [ "$ESSAI" = 0 ]; then dire "ESSAI RÉUSSI — lancer chaque nuit : bash $DEPOT/tools/seance-b22.sh nuit veille"; else dire "ESSAI ÉCHOUÉ — m'envoyer $RESUME"; fi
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
    entrainer "$nom" "$wt" "$nom" --attendu "$(attendu_de "$nom")" $(arguments_de vrai) --sortie "$nom" "${dossiers[@]}"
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
      publier "$nom" "Réseau NNUE de la séance B-0022 : $nom — main $BASE, puis $(levier_de "$nom") — tools/seance-b22.sh, tous les contrôles passés" || ok=1
    else
      mettre_de_cote "$nom" refuse
      ok=1
    fi
  fi
  [ "$ok" = 0 ] || B=1
done

RESTE=()
for nom in "${TOUS[@]}"; do pousse "$nom" || RESTE+=("$nom"); done
if [ "$B" = 0 ]; then
  dire "FIN : ok — ${NOMS[*]} sur $BRANCHE, leurs sorties dans $NN"
  if [ "${#RESTE[@]}" = 0 ]; then dire "LA SÉANCE EST FINIE : les trois réseaux sont poussés"; else
    dire "reste ${RESTE[*]} — la nuit prochaine : bash $DEPOT/tools/seance-b22.sh nuit veille"
  fi
else
  dire "FIN : ÉCHEC — le détail plus haut, et dans $RESUME ; relancer reprend où il s'est arrêté"
fi
[ "$B" = 0 ]
