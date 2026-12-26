#!/usr/bin/env bash
#
# Met en commun plusieurs matchs à LONGUEUR FIXE, exactement.
#
#   tools/mettre-en-commun.sh "97,284,766,332,141" "100,290,750,340,150"
#   tools/mettre-en-commun.sh journal-a.log journal-b.log
#   tools/mettre-en-commun.sh --abandon <six jobs>
#   tools/mettre-en-commun.sh --regard 1 <douze jobs>
#   tools/mettre-en-commun.sh --regard 2 <vingt-quatre jobs, les douze premiers d'abord>
#
# Chaque argument est soit un vecteur `Ptnml(0-2)`, soit un journal d'arbitre
# dont on extrait la DERNIÈRE ligne `Ptnml` — jamais la première : les arbitres
# impriment un score courant après chaque partie.
#
# Pourquoi ce script existe
#
# **On ne parallélise PAS un SPRT.** Un test séquentiel tire ses taux d'erreur
# d'une règle d'arrêt unique appliquée à un flux unique. Lancer N SPRT et
# s'arrêter dès que l'un franchit sa borne multiplie le risque de première
# espèce par ~N ; recoller leurs parties après coup ne rend pas un test
# séquentiel, mais un échantillon de taille choisie après avoir vu les données,
# ce qui est pire. La règle du dépôt — *jamais reprendre un SPRT expiré* — est
# le cas particulier d'un principe plus large.
#
# **On parallélise des matchs à LONGUEUR FIXE, et ceux-là se mettent en commun
# sans rien casser** : chacun rend une estimation non biaisée d'effectif connu
# d'avance, et la somme de leurs comptes est l'estimation de l'ensemble. C'est
# ce que fait ce script.
#
# **Il somme les comptes PENTANOMIAUX, il ne moyenne pas des Elo.** L'Elo est
# une fonction non linéaire du score : en moyenner deux est une approximation,
# alors que sommer les paires est exact. La formule est confrontée à fastchess
# sur un cas réel dans `tools/mettre-en-commun-test.sh` — elle retombe à
# 0,003 Elo près.
#
# **Et il refuse de conclure en silence quand les matchs se contredisent.**
# La vitesse des runners GitHub va du simple au double (F-0017), soit de
# l'ordre d'un pli de profondeur atteinte (F-0015) — et ce dépôt a mesuré
# qu'un pli peut INVERSER un verdict. Mettre en commun deux matchs joués à des points de fonctionnement
# différents moyenne deux régimes ; le script le dit au lieu de le cacher.
# **L'intervalle à lire est la ligne « A LIRE », pas « EN COMMUN »** : sur les
# 537 jobs de septembre à décembre 2026, un même match rend d'un job à
# l'autre des écarts plus grands que ses parties ne l'expliquent. Chaque job
# ajoute un écart propre, d'écart-type 1,87 Elo (F-0022, ADR-0051), que
# l'intervalle pentanomial ignore et que seul le nombre de JOBS réduit.
#
# Le seuil porte sur la PROBABILITÉ du plus grand écart, pas sur un `z` fixe :
# à quatre matchs il y a six paires, et un `z` fixe y crierait au loup.
#
# **`--regard` rend la décision d'un petit gain mesuré en deux temps**
# (ADR-0054), sur le rapport du point au demi-intervalle « A LIRE ». Ses
# seuils ne valent qu'à leur nombre de jobs, écrit d'avance : douze, puis
# vingt-quatre. L'outil refuse tout autre compte, un troisième regard, et le
# second regard d'un match que le premier avait tranché — regarder une fois de
# plus est exactement ce qui gonfle les faux gains.
#
# **`--abandon` arrête tôt un match qui part mal** (ADR-0056) : à six jobs, un
# point à zéro ou dessous l'abandonne ; au-dessus, il continue vers ses douze
# jobs. Il n'adopte jamais : adopter à six regarderait une fois de plus.
set -uo pipefail

REGARD=0
if [ "${1:-}" = "--abandon" ]; then
  REGARD=-1
  shift
  if [ $# -ne 6 ]; then
    echo "l'abandon se lit à 6 jobs, tous finis ; $# donné(s) (ADR-0056)." >&2
    exit 1
  fi
elif [ "${1:-}" = "--regard" ]; then
  REGARD="${2:-}"
  case "$REGARD" in
    1) JOBS=12 ;;
    2) JOBS=24 ;;
    *)
      echo "« --regard $REGARD » : un petit gain se lit en deux regards, 1 puis 2, jamais un troisième (ADR-0054)." >&2
      exit 1 ;;
  esac
  shift 2
  if [ $# -ne "$JOBS" ]; then
    echo "le regard $REGARD se lit à $JOBS jobs, tous finis ; $# donné(s) (ADR-0054)." >&2
    exit 1
  fi
  # Les douze premiers jobs doivent avoir laissé la question ouverte : un match
  # adopté ou abandonné au premier regard ne se prolonge pas.
  # La sortie se lit d'une variable : `grep -q` fermerait le tube, et pipefail
  # prendrait un second regard permis pour un refus.
  premier=""
  if [ "$REGARD" = 2 ]; then premier=$("$0" --regard 1 "${@:1:12}" 2>&1); fi
  if [ "$REGARD" = 2 ] && [[ "$premier" != *": A PROLONGER"* ]]; then
    echo "$premier" | grep '^REGARD' >&2
    echo "les douze premiers jobs ne demandaient pas de second regard : le premier regard l'avait tranché," >&2
    echo "ou les jobs ne sont pas donnés dans l'ordre de leur lancement (ADR-0054)." >&2
    exit 1
  fi
fi

if [ $# -lt 2 ]; then
  echo "usage: tools/mettre-en-commun.sh <ptnml|journal> <ptnml|journal> [...]" >&2
  echo "       au moins deux matchs — mettre un seul match en commun n'a pas de sens." >&2
  exit 1
fi

# Extrait un vecteur de cinq entiers d'un argument : vecteur direct, ou
# dernière ligne `Ptnml` d'un journal.
vecteur() {
  local arg="$1" ligne
  if [ -f "$arg" ]; then
    ligne=$(grep -oE 'Ptnml\(0-2\): \[[^]]*\]' "$arg" | tail -1)
    if [ -z "$ligne" ]; then
      echo "aucune ligne Ptnml dans $arg" >&2
      return 1
    fi
    echo "$ligne" | grep -oE '[0-9]+(, *[0-9]+){4}' | tr -d ' '
  else
    echo "$arg" | tr -d ' '
  fi
}

VECTEURS=()
for arg in "$@"; do
  v=$(vecteur "$arg") || exit 1
  if ! echo "$v" | grep -qE '^[0-9]+(,[0-9]+){4}$'; then
    echo "« $arg » ne donne pas cinq entiers séparés par des virgules : « $v »" >&2
    exit 1
  fi
  VECTEURS+=("$v")
done
ARGS=("$@")

# Un même match compté deux fois n'est pas deux matchs.
#
# Le doublon à craindre est une erreur de copie : le même journal, ou le même
# vecteur, passé deux fois. L'effectif double sur le papier sans que
# l'information bouge. Une graine répétée ne recopiait pas un match à la
# cadence où on l'a remesuré, le 1er oct. 2026 sur les journaux de B8 : une
# même ouverture rejouée, mêmes binaires, même machine, n'y rejouait pas sa
# partie (J-2026-11-17-T, « Un livre d'ouvertures… »). Rien ne dit que la
# pendule brouille autant à une autre cadence : des graines distinctes
# restent la règle.
#
# C'est le seul endroit où ce doublon peut être refusé par un code de sortie
# plutôt que rappelé : ici on tient les données. Deux refus, code 3 :
#
# - le même JOURNAL passé deux fois, comparé au contenu : un doublon certain,
#   quelle que soit sa taille ;
# - deux VECTEURS égaux, quand le hasard ne l'explique pas. Deux matchs
#   indépendants de plusieurs milliers de parties ne rendent jamais cinq
#   comptes égaux ; deux jobs de dix paires, si (B-0068). La probabilité que
#   deux matchs indépendants de n paires coïncident, sous la loi commune
#   estimée sur tous les matchs, se calcule (`coincidence`) ; le refus tombe
#   quand, multipliée par le nombre de paires de matchs, elle passe sous
#   SEUIL_COINCIDENCE : le hasard ferait alors refuser moins d'une mise en
#   commun sur cent.
SEUIL_COINCIDENCE=0.01

# Probabilité que deux matchs indépendants de n paires, tirés de la loi
# pentanomiale dont les comptes sont `tot`, rendent le même vecteur : la
# somme, sur les vecteurs x, de P(x)². Exacte, par la chaîne des binomiales
# qui engendre une multinomiale — X1 ~ B(n, p1), puis X2 ~ B(n - X1,
# p2 / (p2 + … + p5)), etc. —, où h[m] est la probabilité que les catégories
# qui restent coïncident sur m paires. Les termes au-delà de douze
# écarts-types plus trente sont omis : leur masse est sous 1e-20 (borne de
# Bernstein), loin de tout seuil. Elle ne tourne que sur deux vecteurs égaux.
coincidence() {
  awk -v n="$1" -v tot="$2" 'BEGIN {
    split(tot, c, ",")
    lf[0] = 0; for (m = 1; m <= n; m++) lf[m] = lf[m-1] + log(m)
    for (m = 0; m <= n; m++) h[m] = 1      # la dernière catégorie est forcée
    R = c[5]
    for (j = 4; j >= 1; j--) {
      R += c[j]
      q = (R > 0) ? c[j] / R : 0
      if (q == 0) continue                 # X_j vaut zéro : h ne change pas
      bas = (j == 1) ? n : 0               # la première catégorie part de n
      for (m = n; m >= bas; m--) {         # décroissant : h[m - t] est encore l ancien
        if (q == 1) { h[m] = h[0]; continue }
        sd = sqrt(m * q * (1 - q)); mu = m * q
        t0 = int(mu - 12 * sd - 30); if (t0 < 0) t0 = 0
        t1 = int(mu + 12 * sd + 31); if (t1 > m) t1 = m
        s = 0
        for (t = t0; t <= t1; t++) {
          e = 2 * (lf[m] - lf[t] - lf[m-t] + t * log(q) + (m - t) * log(1 - q))
          if (e > -700) s += exp(e) * h[m-t]
        }
        h[m] = s
      }
    }
    printf "%.4g\n", h[n]
  }'
}

# Le même journal deux fois : refusé, quelle que soit sa taille.
for ((i = 0; i < ${#ARGS[@]}; i++)); do
  for ((j = i + 1; j < ${#ARGS[@]}; j++)); do
    if [ -f "${ARGS[i]}" ] && [ -f "${ARGS[j]}" ] && cmp -s "${ARGS[i]}" "${ARGS[j]}"; then
      echo "les matchs $((i+1)) et $((j+1)) sont le MÊME journal : ${ARGS[i]} et ${ARGS[j]}" >&2
      echo "Les additionner doublerait l'effectif sans ajouter d'information." >&2
      exit 3
    fi
  done
done

# Deux vecteurs égaux : refusés si le hasard ne l'explique pas.
TOTAUX=$(printf '%s\n' "${VECTEURS[@]}" | awk -F, '
  { for (i = 1; i <= 5; i++) t[i] += $i }
  END { printf "%d,%d,%d,%d,%d\n", t[1], t[2], t[3], t[4], t[5] }')
PAIRES_DE_MATCHS=$(( ${#VECTEURS[@]} * (${#VECTEURS[@]} - 1) / 2 ))
for ((i = 0; i < ${#VECTEURS[@]}; i++)); do
  for ((j = i + 1; j < ${#VECTEURS[@]}; j++)); do
    [[ "${VECTEURS[i]}" == "${VECTEURS[j]}" ]] || continue
    n=$(echo "${VECTEURS[i]}" | awk -F, '{ print $1 + $2 + $3 + $4 + $5 }')
    p=$(coincidence "$n" "$TOTAUX")
    if awk -v p="$p" -v k="$PAIRES_DE_MATCHS" -v s="$SEUIL_COINCIDENCE" 'BEGIN { exit !(p * k < s) }'; then
      echo "les matchs $((i+1)) et $((j+1)) sont IDENTIQUES : ${VECTEURS[i]}" >&2
      echo >&2
      echo "Deux matchs indépendants de $n paires rendent le même vecteur avec une" >&2
      echo "probabilité p = $p ; sur $PAIRES_DE_MATCHS paire(s) de matchs, le hasard en ferait" >&2
      echo "refuser moins d'une mise en commun sur $(awk -v s="$SEUIL_COINCIDENCE" 'BEGIN { printf "%d", 1 / s }')." >&2
      echo "Le même match a-t-il été passé deux fois ?" >&2
      echo >&2
      echo "Les additionner doublerait l'effectif sans ajouter d'information." >&2
      exit 3
    fi
    echo "les matchs $((i+1)) et $((j+1)) rendent le même vecteur, ${VECTEURS[i]} ;" \
      "sur $n paires, p = $p par paire de matchs : le hasard l'explique, mis en commun." >&2
  done
done

printf '%s\n' "${VECTEURS[@]}" | awk -F, -v regard="$REGARD" '
function elo(mu)   { return (mu <= 0 || mu >= 1) ? 0 : -400 * log(1/mu - 1) / log(10) }
function pente(mu) { return 400 / (log(10) * mu * (1 - mu)) }

function phi(x) { return exp(-x * x / 2) / 2.506628274631 }
# Fonction de répartition de la loi normale — awk n a pas de erf :
# Abramowitz et Stegun 26.2.17, erreur absolue sous 7,5e-8.
function Phi(x,    t, y) {
  if (x < 0) return 1 - Phi(-x)
  t = 1 / (1 + 0.2316419 * x)
  y = t * (0.319381530 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))))
  return 1 - phi(x) * y
}
# Probabilité que le plus grand des k(k-1)/2 écarts par paires dépasse z
# quand les k matchs mesurent UN SEUL effet : la loi de l étendue
# studentisée à k groupes et ddl infini, prise en q = z × racine de 2,
#   P(Q <= q) = k × intégrale de phi(x) [Phi(x) - Phi(x - q)]^(k-1) dx,
# par Simpson sur [-8, 8]. À k = 2, elle rend 2 (1 - Phi(z)) : le test
# bilatéral ordinaire. Elle suppose des erreurs standard égales ; celles
# de matchs de même effectif diffèrent de quelques pour cent, et c est
# toute l approximation.
function p_etendue(k, z,    q, a, b, n, h, s, i, x, w) {
  q = z * sqrt(2); a = -8; b = 8; n = 3200; h = (b - a) / n; s = 0
  for (i = 0; i <= n; i++) {
    x = a + i * h
    w = (i == 0 || i == n) ? 1 : ((i % 2) ? 4 : 2)
    s += w * phi(x) * (Phi(x) - Phi(x - q)) ^ (k - 1)
  }
  return 1 - k * s * h / 3
}

function rendre(n0, n1, n2, n3, n4, nom,    N, mu, var, se, e, ic, i, c, s) {
  N = n0 + n1 + n2 + n3 + n4
  if (N == 0) { printf "%-12s aucun résultat\n", nom; return }
  mu = (0*n0 + 0.25*n1 + 0.5*n2 + 0.75*n3 + 1*n4) / N
  var = (n0*(0-mu)^2 + n1*(0.25-mu)^2 + n2*(0.5-mu)^2 + n3*(0.75-mu)^2 + n4*(1-mu)^2) / N
  se = sqrt(var / N)
  e = elo(mu); ic = 1.959963985 * se * pente(mu)
  printf "%-12s %6d paires  %6d parties   Elo %+7.2f ± %5.2f   score %5.2f %%\n", nom, N, 2*N, e, ic, 100*mu
  # Conservés pour la mise en commun et le controle d homogeneite.
  ELO[nom] = e; SE[nom] = ic / 1.959963985; PAIRES[nom] = N
}

{
  m++
  for (i = 1; i <= 5; i++) { n[m, i] = $i; t[i] += $i }
  rendre($1, $2, $3, $4, $5, "match " m)
}

END {
  if (m < 2) { print "il faut au moins deux matchs"; exit 1 }
  print ""
  rendre(t[1], t[2], t[3], t[4], t[5], "EN COMMUN")
  # L écart propre à chaque job s ajoute à la variance de ses parties : la
  # moyenne pondérée par l effectif en garde TAU^2 x somme(N_i^2) / N^2,
  # soit TAU^2 / k à k jobs égaux (F-0022).
  TAU = 1.87
  for (a = 1; a <= m; a++) carres += PAIRES["match " a]^2
  large = 1.959963985 * sqrt(SE["EN COMMUN"]^2 + TAU^2 * carres / PAIRES["EN COMMUN"]^2)
  printf "%-12s ecart propre a chaque job compris (F-0022)   Elo %+7.2f ± %5.2f   bornes %+.2f a %+.2f\n", "A LIRE", ELO["EN COMMUN"], large, ELO["EN COMMUN"] - large, ELO["EN COMMUN"] + large

  # La décision en deux temps (ADR-0054) : 1,112 = 2,18 / 1,96, le seuil de
  # Pocock à deux regards ; 0,383 = 0,75 / 1,96, l abandon du premier.
  if (regard > 0) {
    HAUT = 1.112; BAS = 0.383; point = ELO["EN COMMUN"]
    if (point >= HAUT * large) decision = "ADOPTEE"
    else if (regard == 2) decision = "PAS ADOPTEE, et le match ne se prolonge plus"
    else if (point <= BAS * large) decision = "ABANDONNEE"
    else decision = "A PROLONGER de douze jobs, une seule fois, graines neuves"
    if (regard == 1) seuils = sprintf("seuils %+.2f et %+.2f", BAS * large, HAUT * large)
    else seuils = sprintf("seuil %+.2f", HAUT * large)
    printf "%-12s %s, point %+.2f (ADR-0054) : %s\n", "REGARD " regard, seuils, point, decision
  }
  if (regard < 0) {
    # Un score de cinquante pour cent rend zéro à l arrondi flottant près.
    point = ELO["EN COMMUN"]; if (point < 1e-9 && point > -1e-9) point = 0
    printf "%-12s seuil 0, point %+.2f (ADR-0056) : %s\n", "ABANDON", point, point <= 0 ? "ABANDONNEE" : "A POURSUIVRE jusqu a douze jobs"
  }

  # Controle d homogeneite, par paires. Un écart trop grand veut dire que les
  # matchs mesurent des choses differentes : les moyenner cacherait l ecart
  # au lieu de le rendre.
  print ""
  pire = 0
  for (a = 1; a <= m; a++) for (b = a+1; b <= m; b++) {
    na = "match " a; nb = "match " b
    d = ELO[na] - ELO[nb]
    s = sqrt(SE[na]^2 + SE[nb]^2)
    z = (s > 0) ? d / s : 0
    if (z < 0) az = -z; else az = z
    if (az > pire) pire = az
    printf "homogeneite  %s contre %s : ecart %+6.2f Elo, z = %5.2f\n", na, nb, d, z
  }
  print ""
  # Le plus grand z ne se lit pas seul. Entre deux matchs, z > 2 n arrive
  # qu une fois sur vingt-deux sous un seul effet ; entre QUATRE, il y a six
  # paires, et le plus grand de six z dépasse 2 près d une fois sur cinq —
  # le seuil fixe criait au loup sur C34, C36 et C38 le 5 oct. 2026, et un
  # avertissement qui crie au loup cesse d être lu. Le seuil porte donc sur
  # la PROBABILITÉ du plus grand écart, au niveau qu avait z > 2 entre deux
  # matchs : 4,55 %. À deux matchs, la décision est celle d avant.
  p = p_etendue(m, pire)
  seuil = p_etendue(2, 2)
  printf "plus grand ecart : z = %.2f sur %d paire(s) ; sous un seul effet, p = %.3f (seuil %.4f)\n", pire, m * (m - 1) / 2, p, seuil
  if (p < seuil) {
    print "ATTENTION — les matchs ne mesurent pas le meme effet."
    print "Mettre en commun MOYENNE deux regimes au lieu den mesurer un seul."
    print "Lire letalonnage de chaque run : la vitesse des runners va du simple"
    print "au double (F-0017), soit de lordre dun pli (F-0015), et un pli peut"
    print "INVERSER un verdict sur ce moteur. Rapporter les matchs separement,"
    print "ou expliquer lecart."
    if (decision == "ADOPTEE") print "Ladoption ne tient que si aucun job na sa borne haute sous zero."
    exit 2
  }
  print "homogenes : la mise en commun mesure bien un seul effet."
}
'
