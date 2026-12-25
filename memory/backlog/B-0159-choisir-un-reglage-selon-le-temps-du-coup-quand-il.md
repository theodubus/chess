<!-- socle: couche=backlog zone=publique -->
# B-0159 — Choisir un réglage selon le temps du coup, quand il gagne à une cadence et coûte à une autre

> statut : ouvert · origine : J-2026-12-25-X · après : B-0158 · lu : backlog@2aabb1f1

Théo, le 25 déc. (C-0030@aa3aeb2e) : bien jouer à toutes les cadences (C-0019@4263f5d2), en changeant la pendule et les réglages selon ce qu'ils y
rendent, sans devenir moins bon à celle où le moteur est optimisé aujourd'hui. Nos verdicts se rendent à `8+0,08`, la force absolue se
mesure à `40/15` : les deux se gardent.

**Ce qui existe** : la pendule suit le temps restant et l'incrément, avec une règle à part pour un contrôle annoncé. La recherche, elle, n'a
qu'un jeu de réglages, choisi presque partout à `8+0,08` (F-0010@886c7069). Un signe peut s'inverser : l'élagage par compte de
coups valait −21,57 ± 16,71 Elo à `1+0,01` et +15,30 ± 15,08 à `8+0,08`, en septembre.

**La forme, à écrire seulement si une mesure la demande** :
- *ce qu'elle lit* : le budget de temps du coup, jamais le nom de la cadence. Une partie longue à court de temps se joue comme un blitz ;
- *quand* : une fois, à la racine, avant la recherche, qui reste déterministe. Sans pendule (profondeur fixe, banc, analyse), les réglages de
  la cadence longue ;
- *ce qu'elle choisit* : les seuls réglages dont le signe s'inverse, démontré aux deux bouts. Un réglage qui gagne partout, ou dont rien ne
  démontre qu'il perd quelque part, n'en a pas besoin.

**Ce que font les moteurs de tête**, à la question de Théo : leur pendule suit la cadence (Stockfish 19, `src/timeman.cpp`, B-0131) ; leurs
réglages de recherche, non, à la connaissance de l'agent, sans l'avoir relu dans leur code. Ils gardent ce qui réussit à leurs deux
cadences, 10+0,1 puis 60+0,6 chez Stockfish. **Le second test passe donc avant la commutation** : nos changements entrent sur leur seul
verdict à `8+0,08`.

**Le tri d'un changement**, lu à `8+0,08` puis à `60+0,6` ; Théo, le 25 déc. : un réglage qui perd d'un côté et gagne de l'autre ne s'annule
pas, il se garde là où il gagne (J-2026-12-25-X).

| ce que disent les deux mesures | ce qui se fait |
|---|---|
| il gagne aux deux, ou gagne à l'une sans perte démontrée à l'autre | actif partout |
| il gagne à l'une, borne basse au-dessus de zéro, et perd à l'autre, borne haute sous zéro | actif aux seuls coups du côté où il gagne |
| il perd quelque part et ne gagne nulle part | il sort |

**Une limite** : `60+0,6` donne ~2 s par coup, `40/15` vingt-deux ; c'est la plus longue
cadence où un petit effet se mesure (F-0016@aa6c88c1), pas la cible elle-même.

**Le prix** : un signe se démontre aux deux cadences, huit jobs de 4 h 20 par changement à `60+0,6` pour ± 5,5 Elo. Un effet de 2 ou 3 Elo ne
s'y verra pas ; seuls les changements du plus gros effet, ou que l'écran désigne, passent par là.

## Satisfait quand

- [ ] les deux verdicts de T-0161 lus avec ce tri, et ce qu'ils décident au journal
- [ ] si un signe s'inverse : la forme écrite, mesurée aux deux cadences, sans perte démontrée à `60+0,6` ; sinon, le journal dit qu'aucun réglage mesuré ne la demande
- [ ] le tri écrit au skill `rendre-un-verdict`, avec ce qui déclenche le match à cadence longue
