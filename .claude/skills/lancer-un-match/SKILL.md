---
name: lancer-un-match
description: Préparer et lancer un match de mesure entre deux commits du moteur sur les runners (match.yml) — le candidat sur un commit révoqué, l'attendu, le critère et la puissance écrits avant, la cadence, le nombre de jobs, la graine. À utiliser avant chaque match qui mesure un changement contre sa référence ; le relevé, ensuite, suit le skill rendre-un-verdict. Pas pour un changement qui ne modifie pas l'arbre, qui se mesure par tools/timing.sh.
---

# Lancer un match

Un match coûte des heures de runner ; ce qui le rend lisible s'écrit
avant qu'il parte, jamais après avoir vu un chiffre. Les règles qui le
fondent sont dans `AGENTS.md` (« Ce qui compte comme preuve », « Pièges de
mesure ») ; l'outil, ses entrées et ses refus, dans `tools/README.md`
(« Mesurer à cadence longue », « Paralléliser les matchs », « La
concurrence d'un match »). Ce skill en est la procédure.

## 1. Le candidat

- **L'arbre change-t-il ?** Le banc fait main ne voit pas le réseau : un
  changement qui ne touche que le réseau, l'inférence ou une marge à son
  échelle garde ses nœuds et change l'arbre joué. `tools/binaires.sh
  --comparer <a> <b>` confronte le banc ET les six positions au réseau,
  nœuds et coup. Identiques au bit près : pas de match, une mesure de
  temps (ADR-0036), et `tools/timing.sh` ne vaut que pour la faite main
  (`AGENTS.md`, « c'est plus rapide »). Sinon, un match.
- **Un réseau candidat** passe d'abord par le skill `sonder-les-marges` ;
  son embarquement suit le skill `embarquer-un-reseau`.
- **Un commit révoqué aussitôt**, fusionné en `merge` pour que son SHA
  reste atteignable ; sa rustine à l'attic, sa ligne au registre de
  `tools/attic/README.md` ; `tools/verify.sh` vert sur le candidat,
  avant sa révocation, son code de sortie lu dans un fichier. **Le
  candidat et sa révocation partent d'un seul push** : poussé seul, un
  candidat qui ajoute des tests ne se révoque plus sans demande validée,
  la garde de `tests.attendus` étant voulue (J-2026-12-08-J). Un candidat issu d'un écran suit d'abord le skill
  `passer-a-l-ecran`.
- La référence : le commit dont le candidat ne diffère que par le
  changement mesuré, jamais une branche qui bouge.
- **Le `θ` d'une campagne SPSA** n'a pas de commit candidat (ADR-0043) :
  candidat et référence sont le même SHA, et l'entrée `reglages_candidat`
  pose ses variables `SR_*` à la seule compilation du candidat.

## 2. Écrire avant de lancer

Au journal, une entrée datée, avant le premier job :

- **l'attendu**, une plage et sa confiance, et d'où elle vient (un écran,
  un verdict voisin, l'étalon du temps F-0015) ;
- **le critère**, tel qu'il se lira : **une technique dont on attend moins
  de ~4 Elo se mesure en deux temps** (ADR-0054), `regards = 2` et
  `abandon = true` dans la file : six jobs d'abord, où un point à zéro ou
  dessous arrête (ADR-0056) — puis douze jobs, puis douze
  de plus si l'outil le dit, et jamais davantage ; l'entrée écrit « en deux
  temps, ADR-0054 », ses seuils restant à l'outil
  (`tools/mettre-en-commun.sh --regard`) ; un gain attendu plus grand
  fusionne si la borne basse « A LIRE » est au-dessus de zéro ; un
  correctif de règle, sauf si la borne haute est sous zéro, sur chaque
  match comme sur l'ensemble (`AGENTS.md`) ; deux candidats contre la même
  base se départagent par leur match direct (`rendre-un-verdict`) ;
- **la puissance** : à longueur fixe, l'intervalle décroît en 1/√n, et
  ± E demande environ 11 200 × (3,5 / E)² parties (F-0016) ; un SPRT se
  dimensionne par la relation de budget (F-0014). D'où le nombre de jobs,
  par ce qu'un job tient (F-0016) ; l'intervalle attendu ; ce que le match
  ne pourra pas voir, dit d'avance. En deux temps, la puissance est celle
  de la table d'ADR-0054.

## 3. La cadence et les jobs

- **`8+0,08` par défaut**, la plus longue qui rende un verdict à coût
  tenable ; plus longue si l'effet dépend de la profondeur, jamais
  `1+0,01` pour décider (ADR-0029). La profondeur atteinte à chaque
  cadence : F-0016.
- **Un job tranche ~20 Elo et plus** ; en dessous, des matchs à longueur
  fixe sur plusieurs jobs, mis en commun par `tools/mettre-en-commun.sh`,
  jamais plusieurs SPRT. **La puissance se calcule sur l'intervalle « A
  LIRE »** (ADR-0051) : √(se² + 1,87²/k) à k jobs ; à parties égales, deux
  fois plus de jobs deux fois plus courts le resserrent. Plus de runners pour les petits effets
  (ADR-0034), dans la limite du livre (F-0018) ; seize jobs au plus sur le
  compte à la fois (D-0004), le balayage de mutation du mardi en prenant
  dix de minuit à ~4 h 30, heure UTC.
- **Les parties par job** : ce que le plafond tient à la cadence (F-0016),
  avec une marge ; un job coupé par le plafond reste lisible, un SPRT
  expiré non.

## 4. Les entrées de `match.yml`

- `candidat` et `reference` par leur SHA ; `cadence` ; **`parties`, à
  renseigner pour un match à longueur fixe** : son défaut, 0, lance un
  SPRT, avec `elo0` et `elo1`.
- **`graine`** : `auto` pour des jobs à mettre en commun, une graine par
  job ; le défaut `20260913` pour un match apparié à un autre, mêmes
  ouvertures des deux côtés (une technique à deux cadences, un témoin).
- Le reste seulement quand la mesure le demande : `cadence_candidat`
  (handicap de temps), `sonde` (plis en partie), `ponder`, `fils_*`,
  `cpu_*` (le binaire AVX2 par défaut, ADR-0031), `livre`,
  `reglages_candidat` (le `θ` d'une campagne SPSA, ADR-0043). `match.yml`
  déduit la concurrence et refuse ce qui fausserait le verdict.

## 5. Lancer, par la file

- **Un match se lance par la file** : son `[[match]]` dans
  `tools/file-des-matchs.toml`, à son rang, une fois son attendu, son
  critère et sa puissance au journal. Fusionné dans `main`, il part seul,
  second regard d'ADR-0054 compris (`tools/README.md`, « La file des
  matchs ») :

```sh
python3 tools/file-des-matchs.py verifier
python3 tools/file-des-matchs.py tour --a-blanc
```

- **À la main** seulement ce que la file ne porte pas : une sonde, un
  handicap de temps, des fils, un autre livre. Ces jobs comptent dans ses
  seize places.
- L'entrée du journal dit le rang dans la file et la fin attendue, par
  F-0016 ; un contrôle s'y programme, puis le relevé par le skill
  `rendre-un-verdict` : rien ne se lit avant que tous les jobs aient fini.
