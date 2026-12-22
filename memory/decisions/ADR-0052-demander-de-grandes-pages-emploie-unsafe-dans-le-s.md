<!-- socle: couche=decisions zone=publique -->
# ADR-0052 — Demander de grandes pages emploie unsafe, dans le seul module memory.rs, et les historiques d'un fil tiennent en un bloc

> statut : acceptée · date : 2026-12-22 · ref : ADR-0039@7e068c39, ADR-0050@4957b113, C-0017@ce90b6f7, B-0147@3cd3d027, T-0102@e7e45141, J-2026-12-22-X@b3c28f1b, J-2026-12-22-AB@b00ae767, J-2026-12-22-AF@41d693b7, ADR-0036@4ed19145, F-0015@53b952b5 · lu : decisions@6453db17

## Contexte

La recherche lit au hasard dans de grandes tables. En pages de 4 Ko,
presque chaque lecture paie une traduction d'adresse que le processeur n'a
plus en cache ; en pages de 2 Mo, non. Sous Linux, le noyau ne donne
souvent ces pages qu'à qui les demande par `madvise`, avant le premier
accès, et l'appel est `unsafe`. ADR-0039 et ADR-0050 n'admettent
l'`unsafe` que dans le SIMD de l'inférence et dans une instruction de
préchargement ; une autre fonction demande sa décision et sa mesure.

Mesuré au rejeu, au même arbre, la règle écrite avant : la table seule,
× 0,967 du temps (J-2026-12-22-X) ; la table, les historiques et le réseau
ensemble, × 0,981 de plus (J-2026-12-22-AB) ; ni le réseau seul, ni les
historiques sans lui, ne passent la règle. Le candidat entier contre `main` :
**× 0,940 du temps**, les trois lancements sous 1, le témoin à × 1,000
(J-2026-12-22-AF).

## Décision

Un module, `engine/src/memory.rs`, porte tout l'`unsafe` de la mémoire, en
deux fonctions sous `#[allow(unsafe_code)]`, un bloc chacune :
- **`advise`** appelle `madvise(MADV_HUGEPAGE)` sur les plages de 2 Mo
  entières d'une réserve empruntée seule et encore vierge. L'appel ne lit,
  n'écrit ni ne libère rien. Il n'existe que sous Linux ; un refus du noyau
  se tait. La table de transposition et la couche d'entrée du réseau y
  passent par `vec_with_capacity`, un `Vec` ordinaire ;
- **`Histories::new`** met à zéro, sur place, le bloc des six historiques
  d'un fil. Une valeur de 4 Mo construite puis déplacée passerait par la
  pile, et celle d'un fil de test fait 2 Mo.

**Les historiques deviennent un seul bloc de 4 Mo**, aligné sur 2 Mo sous
Linux : deux grandes pages. En six vecteurs, aucun n'en couvrait une.

Les conditions d'ADR-0039 et d'ADR-0050 valent : derrière la cible de
compilation, au même arbre, entré parce qu'il rend du temps. `libc` devient
une dépendance directe ; elle était déjà dans l'arbre, par
`shakmaty-syzygy`.

**Écartés** :
- le réglage de la glibc (`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`), sans
  `unsafe`, au temps voisin : il se lit au lancement du processus. Le
  moteur devrait se relancer lui-même, et rien ne changerait sous une autre
  bibliothèque C ;
- aligner la table sur 2 Mo : rien de mesuré, 2 Mo sur 64 en jeu ;
- les grandes pages de Windows : elles demandent un privilège que
  l'utilisateur n'a pas d'ordinaire.

## Conséquences

- `AGENTS.md`, « Style », nomme ce troisième endroit, et `Cargo.toml` aussi.
- **Ce qui le garde** : `les_grandes_tables_demandent_de_grandes_pages` lit
  dans `/proc/self/smaps` que la demande est faite, début et fin, un témoin
  à côté ; le banc et l'empreinte des quatre systèmes gardent l'arbre.
- **Le gain dépend du noyau.** Là où il donne ces pages d'office, il n'y a
  rien à gagner ; là où il les refuse, rien n'est perdu. Sous Windows et sur
  Mac, ni appel ni alignement sur 2 Mo : le même arbre, et le bloc des
  historiques seul y change la mémoire.
- **Un fil auxiliaire touche ses 4 Mo dès sa création**, au lieu de le
  faire au fil de la recherche.
- Le défaire : vider `advise`. L'arbre ne change pas.
