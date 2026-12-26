#!/usr/bin/env bash
#
# Éprouve `tools/mettre-en-commun.sh` sur des cas fabriqués et sur un cas de
# VÉRITÉ TERRAIN.
#
#   tools/mettre-en-commun-test.sh
#
# Pourquoi ce test existe
#
# Un script de mise en commun ne sert qu'aux rares fois où plusieurs matchs
# tournent en parallèle, et sa branche la plus précieuse — le refus de mettre
# en commun des matchs qui se contredisent — ne se déclenche qu'en cas de
# problème. Sans test, elle ne serait jamais vérifiée. C'est l'argument de
# `.github/mutation-verdict-test.sh` et de `tools/ref-test.sh`.
#
# **Le cas qui compte le plus est le premier** : la formule pentanomiale doit
# retomber sur ce que fastchess a réellement imprimé. Un outil de statistique
# qui rend des chiffres plausibles mais faux est exactement ce que ce dépôt a
# appris à craindre.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUTIL="$ROOT/tools/mettre-en-commun.sh"
ATELIER="$(mktemp -d "${TMPDIR:-/tmp}/commun-test-XXXXXX")"
trap 'rm -rf "$ATELIER"' EXIT

echecs=0
ok()    { printf 'ok     %s\n' "$1"; }
rate()  { printf 'ÉCHEC  %s\n' "$1"; echo "$2" | sed 's/^/       /'; echecs=$((echecs + 1)); }

cas_contient() {
  local nom="$1" attendu="$2"; shift 2
  local sortie; sortie="$("$@" 2>&1)" || true
  if grep -qF -- "$attendu" <<<"$sortie"; then ok "$nom"; else rate "$nom" "$sortie"; fi
}
cas_code() {
  local nom="$1" attendu="$2"; shift 2
  local sortie code=0; sortie="$("$@" 2>&1)" || code=$?
  if [[ "$code" == "$attendu" ]]; then ok "$nom"; else rate "$nom" "code $code, attendu $attendu"$'\n'"$sortie"; fi
}

# ── 1. Vérité terrain ────────────────────────────────────────────────────────
# Le SPRT expiré de C21, run 35784289654 : fastchess a imprimé
#   Elo: 14.59 +/- 8.31   sur Ptnml(0-2): [97, 284, 766, 332, 141]
C21="97,284,766,332,141"
AUTRE="90,250,780,320,130"
cas_contient "vérité terrain : Elo de fastchess"  "+14.59" "$OUTIL" "$C21" "$AUTRE"
cas_contient "vérité terrain : IC de fastchess"   "8.31"   "$OUTIL" "$C21" "$AUTRE"

# ── 2. La mise en commun divise l'écart-type par racine de deux ──────────────
# 8,31 / sqrt(2) = 5,876. C'est la propriété qui justifie de paralléliser.
# ── 2. EXACTITUDE : deux moitiés doivent reconstituer le tout ───────────────
# Le test le plus fort disponible. Ces deux vecteurs somment EXACTEMENT au
# Ptnml de C21 sans être égaux, donc leur mise en commun doit rendre le chiffre
# que fastchess a imprimé sur le match entier — Elo et intervalle.
#
# Il remplace un ancien cas qui passait deux fois le MÊME vecteur : le
# garde-fou des matchs identiques le refuse désormais, à raison, et un test qui
# demande à l'outil de faire ce qu'il doit interdire ne mesure rien de bon.
MOITIE_A="48,142,383,166,70"
MOITIE_B="49,142,383,166,71"
commun=$("$OUTIL" "$MOITIE_A" "$MOITIE_B" 2>&1 | grep "EN COMMUN")
if grep -qF "+14.59" <<<"$commun" && grep -qE '8\.3[01]' <<<"$commun"; then
  ok "deux moitiés reconstituent le tout, Elo et intervalle"
else
  rate "deux moitiés reconstituent le tout, Elo et intervalle" "$commun"
fi

# Et la propriété qui justifie de paralléliser : doubler l'effectif divise
# l'intervalle par racine de deux. 8,31 / sqrt(2) = 5,876.
double=$("$OUTIL" "$C21" "97,284,766,332,142" 2>&1 | grep "EN COMMUN")
if grep -qE '5\.8[6-8]' <<<"$double"; then
  ok "doubler l'effectif rétrécit l'IC d'un facteur racine de 2"
else
  rate "doubler l'effectif rétrécit l'IC d'un facteur racine de 2" "$double"
fi

# ── 3. L'ordre des matchs ne change rien ────────────────────────────────────
A="100,200,700,300,150"; B="90,250,780,320,130"
un=$("$OUTIL" "$A" "$B" 2>&1 | grep "EN COMMUN")
deux=$("$OUTIL" "$B" "$A" 2>&1 | grep "EN COMMUN")
if [[ "$un" == "$deux" ]]; then ok "la mise en commun est indépendante de l'ordre"
else rate "la mise en commun est indépendante de l'ordre" "$un"$'\n'"$deux"; fi

# ── 4. Le refus quand les matchs se contredisent ────────────────────────────
cas_code     "matchs contradictoires : code 2" 2 "$OUTIL" "$C21" "300,400,600,200,120"
cas_contient "matchs contradictoires : le dit" "ne mesurent pas le meme effet" \
  "$OUTIL" "$C21" "300,400,600,200,120"
cas_code     "matchs homogènes : code 0" 0 "$OUTIL" "$A" "$B"

# ── 4 bis. À QUATRE matchs, le seuil porte sur la probabilité ───────────────
# Six paires : sous un seul effet, le plus grand z dépasse 2 près d'une fois
# sur cinq. Vérité terrain, quatre jobs réels du 5 oct. 2026 à `8+0,08` : C33
# (le plus grand z 3,02) est rare sous un seul effet ; C38 (2,49), C36 (2,02)
# et C34 (2,15) ne le sont pas, et l'ancien seuil fixe les refusait tous
# trois. Les probabilités attendues viennent d'un calcul indépendant du
# script — l'intégrale de l'étendue studentisée et un tirage de 400 000
# quadruplets seedé : 0,0135 et 0,013 pour C33, 0,0615 et 0,062 pour C38.
C33="39,244,801,334,82 51,283,759,333,74 49,277,822,290,62 45,272,817,297,69"
C38="53,288,798,301,60 50,247,785,348,70 47,264,812,305,72 59,276,774,315,76"
C36="48,274,789,306,83 57,300,784,296,63 56,274,790,319,61 62,287,790,281,80"
# shellcheck disable=SC2086 # les quatre vecteurs sont quatre arguments
{
  cas_code     "quatre matchs, C33 (z = 3,02) : refusé"           2 "$OUTIL" $C33
  cas_contient "quatre matchs, C33 : la probabilité de l'étendue" "p = 0.013" "$OUTIL" $C33
  cas_code     "quatre matchs, C38 (z = 2,49) : homogènes"        0 "$OUTIL" $C38
  cas_contient "quatre matchs, C38 : la probabilité de l'étendue" "p = 0.062" "$OUTIL" $C38
  cas_code     "quatre matchs, C36 (z = 2,02) : homogènes"        0 "$OUTIL" $C36
}
# À deux matchs, la probabilité est celle du test bilatéral ordinaire, et le
# seuil celui de z > 2 : la décision d'avant, au bit près.
cas_contient "deux matchs : le seuil est celui de z > 2" "seuil 0.0455" "$OUTIL" "$A" "$B"

# ── 5. Lire un journal, et y prendre la DERNIÈRE ligne ──────────────────────
# La règle du dépôt : les arbitres impriment un score courant après CHAQUE
# partie. Prendre la première ligne rendrait le score de la partie 20.
cat > "$ATELIER/journal.log" <<'LOG'
Results of candidat vs reference (8+0.08, NULL, 16MB, book.epd):
Elo: 99.00 +/- 50.00, nElo: 1.00 +/- 1.00
Ptnml(0-2): [1, 1, 1, 1, 96]
Finished game 40 (candidat vs reference): 1-0 {White wins}
Results of candidat vs reference (8+0.08, NULL, 16MB, book.epd):
Elo: 14.59 +/- 8.31, nElo: 21.04 +/- 11.96
Ptnml(0-2): [97, 284, 766, 332, 141]
LOG
# Le second argument DIFFÈRE du contenu du journal : le garde-fou des matchs
# identiques refuserait sinon, et il aurait raison.
cas_contient "un journal rend sa DERNIÈRE ligne Ptnml, pas la première" "1620 paires" \
  "$OUTIL" "$ATELIER/journal.log" "$AUTRE"

# ── 6. Les refus ────────────────────────────────────────────────────────────
# Le garde-fou du doublon, imposé par un code de sortie plutôt que rappelé.
# Deux grands matchs égaux : le hasard ne l'explique pas.
cas_code     "deux matchs identiques : code 3" 3 "$OUTIL" "$C21" "$C21"
cas_contient "deux matchs identiques : le dit" "sont IDENTIQUES" "$OUTIL" "$C21" "$C21"

# Le même journal deux fois, même minuscule : un doublon certain.
cat > "$ATELIER/petit.log" <<'LOG'
Ptnml(0-2): [0, 2, 5, 2, 1]
LOG
cp "$ATELIER/petit.log" "$ATELIER/copie.log"
cas_code     "le même journal deux fois : code 3" 3 "$OUTIL" "$ATELIER/petit.log" "$ATELIER/copie.log"
cas_contient "le même journal deux fois : le dit" "MÊME journal" "$OUTIL" "$ATELIER/petit.log" "$ATELIER/copie.log"

# Dix jobs de dix paires, deux au même vecteur (le 1er et le 4e) : à cette
# taille, le hasard l'explique une fois sur quelques dizaines par paire de
# matchs (B-0068), et le script d'avant les refusait.
PETITS="0,2,5,2,1 1,1,6,2,0 0,3,4,2,1 0,2,5,2,1 0,1,6,3,0 1,2,4,2,1 0,2,6,1,1 0,3,5,2,0 1,1,5,3,0 0,2,5,3,0"
# shellcheck disable=SC2086 # les dix vecteurs sont dix arguments
{
  cas_code     "dix petits jobs, deux au même vecteur : mis en commun" 0 "$OUTIL" $PETITS
  cas_contient "dix petits jobs : la coïncidence se dit" "le hasard l'explique" "$OUTIL" $PETITS
  # La chaîne des cinq binomiales, contre une énumération brute des 1 001
  # vecteurs de dix paires (J-2026-11-30-G) : 0,013505.
  cas_contient "dix petits jobs : la coïncidence vaut l'énumération" "p = 0.01351" "$OUTIL" $PETITS
}
# Le nombre de paires de matchs compte : p = 0,007286 seul passerait sous
# 1 %, mais sur quarante-cinq paires de matchs le hasard l'explique.
PETITS2="2,2,2,2,2 1,1,6,2,0 0,3,4,2,1 2,2,2,2,2 0,1,6,3,0 1,2,4,2,1 0,2,6,1,1 0,3,5,2,0 1,1,5,3,0 0,2,5,3,0"
# shellcheck disable=SC2086 # les dix vecteurs sont dix arguments
cas_code "dix petits jobs : p se multiplie par les paires de matchs" 0 "$OUTIL" $PETITS2
# Le seuil de 1 %, encadré par deux jobs seuls de dix paires : p = 0,005126
# est refusé, p = 0,01614 mis en commun.
cas_code "deux jobs, p = 0,0051 : refusé"     3 "$OUTIL" "1,2,4,2,1" "1,2,4,2,1"
cas_code "deux jobs, p = 0,0161 : mis en commun" 0 "$OUTIL" "0,2,5,2,1" "0,2,5,2,1"

# La probabilité de coïncidence, contre un calcul à la main. Comptes communs
# (2, 0, 0, 0, 1), matchs d'une paire : deux matchs coïncident avec la
# probabilité (2/3)² + (1/3)² = 5/9.
cas_contient "la coïncidence vaut 5/9 sur un cas calculé à la main" "p = 0.5556" \
  "$OUTIL" "1,0,0,0,0" "0,0,0,0,1" "1,0,0,0,0"

# L'intervalle à lire porte l'écart propre à chaque job (F-0022, ADR-0051) :
# √(se² + 1,87² × Σnᵢ² / N²), contre un calcul indépendant du script. Les
# quatre jobs de T-0097, ± 2,94 par les parties seules ; puis deux jobs
# d'effectifs très inégaux, où l'écart ne se divise presque pas.
T0097="16,231,896,243,14 8,259,914,208,11 14,203,912,252,19 18,206,909,242,25"
# shellcheck disable=SC2086 # les quatre vecteurs sont quatre arguments
{
  cas_contient "l'intervalle à lire : quatre jobs égaux" "+2.23 ±  3.47   bornes -1.23 a +5.70" "$OUTIL" $T0097
  cas_contient "l'intervalle des parties seules reste imprimé" "+2.23 ±  2.94" "$OUTIL" $T0097
}
cas_contient "l'intervalle à lire : deux jobs inégaux" "+14.77 ±  8.60   bornes +6.17 a +23.37" \
  "$OUTIL" "$C21" "9,25,78,32,13"

cas_code "un seul match est refusé"        1 "$OUTIL" "$C21"
cas_code "un vecteur malformé est refusé"  1 "$OUTIL" "1,2,3" "$C21"
cas_code "un journal sans Ptnml est refusé" 1 "$OUTIL" "/etc/hostname" "$C21"

# ── 7. Les deux temps d'un petit gain (ADR-0054) ────────────────────────────
# Chaque seuil est encadré à une paire près, à 0,02 Elo, par un calcul
# indépendant du script : le rapport du point à son demi-intervalle vaut
# 1,1062 puis 1,1138 de part et d'autre de 1,112, 0,3753 puis 0,3831 de part
# et d'autre de 0,383, et 1,1113 puis 1,1168 au second regard.
P_BAS="8,116,446,124,6 6,122,445,119,8 6,122,445,121,6 6,120,444,124,6 7,115,443,126,9 6,115,452,121,6 9,114,450,121,6 10,116,443,122,9 7,122,446,117,8 10,116,449,118,7 8,115,446,125,6 6,117,443,124,10"
P_MILIEU_BAS="${P_BAS/10,116,449,118,7/10,116,448,119,7}"
P_HAUT="8,116,438,132,6 6,122,437,127,8 6,122,437,129,6 6,120,436,132,6 7,115,435,134,9 6,115,444,129,6 9,114,442,129,6 10,116,437,128,9 7,122,436,127,8 10,116,441,126,7 8,115,438,133,6 6,117,435,132,10"
P_MILIEU_HAUT="${P_HAUT/7,122,436,127,8/7,122,437,126,8}"
S_BAS="8,116,442,128,6 6,122,441,123,8 6,122,441,125,6 6,120,440,128,6 7,115,439,130,9 6,115,448,125,6 9,114,446,125,6 10,116,439,126,9 7,122,440,123,8 10,116,446,121,7 8,115,442,129,6 6,117,439,128,10 9,119,435,128,9 8,118,443,124,7 7,115,443,125,10 9,119,436,128,8 6,115,441,129,9 7,119,442,123,9 9,114,445,122,10 8,119,438,126,9 9,115,446,122,8 9,115,447,121,8 9,118,438,127,8 6,121,440,126,7"
S_HAUT="${S_BAS/8,115,442,129,6/8,115,441,130,6}"
# shellcheck disable=SC2086 # douze ou vingt-quatre vecteurs, autant d'arguments
{
  cas_contient "premier regard, juste sous 0,383 H : abandonnée"     ": ABANDONNEE"  "$OUTIL" --regard 1 $P_BAS
  cas_contient "premier regard, juste au-dessus de 0,383 H : prolongé" ": A PROLONGER" "$OUTIL" --regard 1 $P_MILIEU_BAS
  cas_contient "premier regard, juste sous 1,112 H : prolongé"       ": A PROLONGER" "$OUTIL" --regard 1 $P_MILIEU_HAUT
  cas_contient "premier regard, juste au-dessus de 1,112 H : adoptée" ": ADOPTEE"     "$OUTIL" --regard 1 $P_HAUT
  cas_contient "second regard, juste sous 1,112 H : pas adoptée"     ": PAS ADOPTEE" "$OUTIL" --regard 2 $S_BAS
  cas_contient "second regard, juste au-dessus de 1,112 H : adoptée" ": ADOPTEE"     "$OUTIL" --regard 2 $S_HAUT
  cas_code     "un regard lu sort en code 0" 0 "$OUTIL" --regard 1 $P_HAUT
  cas_contient "les seuils se lisent en Elo" "seuils +1.01 et +2.94" "$OUTIL" --regard 1 $P_BAS

  # Les refus : ni un regard avant la fin, ni un regard de plus.
  cas_code     "premier regard à onze jobs : refusé"         1 "$OUTIL" --regard 1 ${P_BAS% *}
  cas_code     "premier regard à vingt-quatre jobs : refusé" 1 "$OUTIL" --regard 1 $S_BAS
  cas_code     "second regard à douze jobs : refusé"         1 "$OUTIL" --regard 2 $P_MILIEU_BAS
  cas_code     "un troisième regard est refusé"              1 "$OUTIL" --regard 3 $S_BAS $P_BAS
  cas_contient "un troisième regard : le dit" "jamais un troisième" "$OUTIL" --regard 3 $S_BAS $P_BAS
  # L'abandon à six jobs (ADR-0056) : zéro et dessous abandonnent, il n'adopte
  # jamais, et il ne se lit qu'à six.
  A_NUL="5,110,470,110,5 6,112,464,112,6 4,111,470,111,4 7,109,468,109,7 5,113,464,113,5 6,108,472,108,6"
  A_HAUT="5,95,470,125,5 6,94,464,130,6 4,96,470,126,4 7,95,468,123,7 5,97,464,129,5 6,96,472,120,6"
  cas_contient "six jobs à zéro : abandonnée"               "point +0.00 (ADR-0056) : ABANDONNEE" "$OUTIL" --abandon $A_NUL
  cas_contient "six jobs très hauts : poursuivi, pas adopté" ": A POURSUIVRE" "$OUTIL" --abandon $A_HAUT
  cas_code     "l'abandon à cinq jobs : refusé"             1 "$OUTIL" --abandon ${A_NUL% *}
  cas_code     "l'abandon à douze jobs : refusé"            1 "$OUTIL" --abandon $P_BAS
  # Un match que son premier regard a tranché ne se prolonge pas : le second
  # regard relit les douze premiers jobs, dans l'ordre de leur lancement.
  cas_code     "second regard d'un match déjà abandonné : refusé" 1 "$OUTIL" --regard 2 $P_BAS $P_HAUT
  cas_code     "second regard d'un match déjà adopté : refusé"    1 "$OUTIL" --regard 2 $P_HAUT $P_BAS
  cas_contient "second regard d'un match déjà tranché : le dit" "premier regard l'avait tranché" \
    "$OUTIL" --regard 2 $P_HAUT $P_BAS

  # Un groupe non homogène garde son code 2, et son adoption se dit sous réserve.
  P_ROMPU="${P_HAUT/8,116,438,132,6/40,190,330,110,30}"
  P_ROMPU="${P_ROMPU/6,122,437,127,8/6,60,300,240,94}"
  cas_code     "regard d'un groupe non homogène : code 2" 2 "$OUTIL" --regard 1 $P_ROMPU
  cas_contient "regard d'un groupe non homogène : l'adoption sous réserve" "ne tient que si aucun job" \
    "$OUTIL" --regard 1 $P_ROMPU
}
# Sans l'option, rien ne change : aucun regard n'est rendu.
# shellcheck disable=SC2086
if "$OUTIL" $P_HAUT 2>&1 | grep -q "REGARD"; then rate "sans --regard, aucune décision" "une ligne REGARD est sortie"
else ok "sans --regard, aucune décision"; fi

if (( echecs > 0 )); then echo; echo "$echecs cas en échec."; exit 1; fi
echo; echo "tools/mettre-en-commun-test.sh : tous les cas passent."
