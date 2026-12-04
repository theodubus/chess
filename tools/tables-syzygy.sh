#!/usr/bin/env bash
# Les tables de finales Syzygy à 3, 4 et 5 pièces, pour les workflows qui
# les donnent à un moteur : `classes.yml`, à chaque moteur qui les sonde
# (B-0092), et `match.yml`, au seul candidat (T-0041). La chaîne vit ici,
# une fois : deux copies d'une liste d'empreintes ou d'un miroir finiraient
# par différer, et le cache de l'une ne servirait plus l'autre.
#
#   tools/tables-syzygy.sh cle
#       la clé du cache de GitHub, qui nomme le commit de l'auteur ;
#   tools/tables-syzygy.sh preparer <dossier>
#       l'outil de l'auteur et ses listes, le téléchargement des fichiers
#       qui manquent au dossier, puis la vérification de CHAQUE fichier ;
#   tools/tables-syzygy.sh declare <binaire>
#       0 si le moteur déclare l'option `SyzygyPath`, 3 sinon ;
#   tools/tables-syzygy.sh sonder <binaire> <dossier>
#       imprime ses `tbhits` sur la position d'essai : 0 s'il en rend,
#       1 s'il n'en rend aucun, 3 s'il ne déclare pas l'option.
#
# Un moteur ignore en silence une option qu'il ne connaît pas : tables
# données, un moteur qui ne les déclare pas, ou les déclare sans les
# sonder, jouerait sans, et le match mesurerait autre chose que ce qu'on
# croit. D'où `declare` et `sonder`, que les workflows appellent avant de
# jouer.
set -euo pipefail

# Le commit de `syzygy1/tb` dont viennent `tbcheck` et la liste des
# empreintes des tables ; il nomme aussi leur cache.
TB_SHA=0bb8aeee525f364bb750f96df312a1a7c9b54398

# Où l'outil de l'auteur se clone et se compile, et où `tbcheck` écrit son
# journal ; ailleurs qu'en `/tmp/tb` pour un essai hors d'un runner. Rendu
# absolu : `preparer` lance `tbcheck` depuis le dossier des tables.
OUTIL="${TABLES_OUTIL:-/tmp/tb}"
case "$OUTIL" in /*) ;; *) OUTIL="$PWD/$OUTIL" ;; esac
DEPOT_TB=https://github.com/syzygy1/tb

# Six pièces : la recherche y sonde dès qu'une prise en laisse cinq, comme
# Dxd5+. Exécutée par un moteur avant d'entrer ici (J-2026-12-01-M).
FEN_ESSAI="8/8/4k3/3r4/8/3QK2P/8/7n w - - 0 1"

usage() {
  sed -n '7,17p' "$0" >&2
  exit 2
}

cle() {
  echo "syzygy-345-$TB_SHA"
}

# L'outil de l'auteur et sa liste d'empreintes, au commit épinglé.
# `tbcheck` se compile hors de son Makefile, qui exige zstd pour les seuls
# générateurs : ses six fichiers, sans `USE_ZSTD`.
#
# RIEN N'Y EST JAMAIS EFFACÉ. Un dossier qui existe doit être un clone de
# l'auteur, à sa racine, ou le script refuse : `TABLES_OUTIL` se pose à la
# main, et un dossier étranger, ou un sous-dossier d'un autre dépôt, que
# `git -C` aurait confondu avec son dépôt parent, serait sinon remplacé par
# le clone (revue de L-0026). Un clone à un autre commit y revient.
outil() {
  if [ -e "$OUTIL" ]; then
    if [ "$(git -C "$OUTIL" rev-parse --show-toplevel 2>/dev/null)" != "$(cd "$OUTIL" && pwd -P)" ] \
       || [ "$(git -C "$OUTIL" remote get-url origin 2>/dev/null)" != "$DEPOT_TB" ]; then
      echo "::error::$OUTIL existe et n'est pas un clone de $DEPOT_TB à sa racine : rien n'y est touché ; choisir un autre TABLES_OUTIL" >&2
      exit 1
    fi
  else
    git clone -q "$DEPOT_TB" "$OUTIL"
  fi
  if [ "$(git -C "$OUTIL" rev-parse HEAD)" != "$TB_SHA" ]; then
    git -C "$OUTIL" cat-file -e "$TB_SHA^{commit}" 2>/dev/null || git -C "$OUTIL" fetch -q origin
    git -C "$OUTIL" checkout -q "$TB_SHA"
    rm -f "$OUTIL/tbcheck"
  fi
  if [ ! -x "$OUTIL/tbcheck" ]; then
    ( cd "$OUTIL/src" && gcc -O2 -march=native -D_GNU_SOURCE -std=c11 -pthread \
        -DREGULAR -DTBPIECES=7 -DUSE_POPCNT -DBMI2 \
        -o "$OUTIL/tbcheck" tbcheck.c threads.c checksum.c city-c.c lz4.c util.c )
  fi
  wc -l "$OUTIL/checksums/wdl345.txt" "$OUTIL/checksums/dtz345.txt"
}

# Vérifiées à chaque appel, cache ou non : la vérification ne dort pas dans
# une branche qui ne servirait qu'au premier téléchargement.
preparer() {
  local dossier="$1" listes attendus justes conformes miroir genre
  outil
  listes="$OUTIL/checksums/wdl345.txt $OUTIL/checksums/dtz345.txt"
  # shellcheck disable=SC2086
  attendus=$(cat $listes | wc -l)
  mkdir -p "$dossier"
  # Le miroir de lichess range les WDL et les DTZ dans deux dossiers, lu au
  # générateur de `download.txt` de syzygy-tables.info
  # (`syzygy_tables_info/server.py`, commit 8149c1a) ; une adresse de
  # mémoire a rendu 404 sur les 290 fichiers (J-2026-12-01-N). Seuls les
  # fichiers absents se téléchargent : un cache restauré n'en laisse aucun.
  miroir=https://tablebase.lichess.ovh/tables/standard
  for genre in wdl dtz; do
    cut -d: -f1 "$OUTIL/checksums/${genre}345.txt" \
      | while read -r f; do [ -e "$dossier/$f" ] || echo "$f"; done \
      | xargs -r -P 8 -I{} curl -fsS --retry 5 --retry-delay 10 -o "$dossier/{}" "$miroir/3-4-5-$genre/{}"
  done
  du -sh "$dossier"
  # La somme recalculée sur le contenu, contre celle que le fichier porte
  # en queue… `tbcheck` rend zéro même sur un échec : on compte ses `OK!`.
  # shellcheck disable=SC2046
  justes=$( cd "$dossier" && "$OUTIL/tbcheck" -t "$(nproc)" $(cut -d: -f1 $listes) 2>&1 \
              | tee "$OUTIL/tbcheck.log" | grep -c ': OK!$' || true)
  # … et celle que le fichier porte, contre la liste de l'auteur.
  conformes=$( cd "$dossier" && for l in $listes; do "$OUTIL/tbcheck" --compare "$l" 2>&1 || true; done \
                 | tee -a "$OUTIL/tbcheck.log" | grep -c ': OK!$' || true)
  if [ "$justes" != "$attendus" ] || [ "$conformes" != "$attendus" ]; then
    grep -v ': OK!$' "$OUTIL/tbcheck.log" | head -20 || true
    echo "::error::tables de finales : $justes sommes justes et $conformes conformes à la liste de l'auteur, sur $attendus fichiers" >&2
    exit 1
  fi
  echo "tables de finales : $attendus fichiers, chaque somme juste et conforme à la liste de l'auteur (syzygy1/tb ${TB_SHA:0:7})"
}

# Le `sleep` n'est pas décoratif : sans lui, l'entrée se ferme dès que
# `printf` a fini, et un moteur qui lit la fin du flux s'arrête avant
# d'avoir répondu.
declare_option() {
  local uci
  uci=$( { printf 'uci\n'; sleep 3; printf 'quit\n'; } | timeout 20 "$1" || true)
  grep -qi '^option name SyzygyPath ' <<<"$uci" || return 3
}

sonder() {
  local bin="$1" dossier="$2" sonde tbhits
  declare_option "$bin" || return 3
  sonde=$( { printf 'uci\nsetoption name SyzygyPath value %s\nisready\nposition fen %s\ngo depth 12\n' "$dossier" "$FEN_ESSAI"; \
             sleep 5; printf 'quit\n'; } | timeout 30 "$bin" || true)
  grep -E '^info .* pv ' <<<"$sonde" | tail -1 >&2 || true
  tbhits=$(grep -oE ' tbhits [0-9]+' <<<"$sonde" | awk '$2 > m { m = $2 } END { print m + 0 }' || true)
  echo "${tbhits:-0}"
  [ "${tbhits:-0}" -gt 0 ] || return 1
}

[ $# -ge 1 ] || usage
commande="$1"
shift
case "$commande" in
  cle)      [ $# -eq 0 ] || usage; cle ;;
  preparer) [ $# -eq 1 ] || usage; preparer "$1" ;;
  declare)  [ $# -eq 1 ] || usage; declare_option "$1" ;;
  sonder)   [ $# -eq 2 ] || usage; sonder "$1" "$2" ;;
  *)        usage ;;
esac
