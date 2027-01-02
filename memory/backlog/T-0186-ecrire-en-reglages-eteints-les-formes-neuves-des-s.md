<!-- socle: couche=backlog zone=publique -->
# T-0186 — Écrire en réglages éteints les formes neuves des six moteurs, les relire à la profondeur 16, puis mettre en match ce que la règle garde

> statut : ouvert · origine : J-2026-12-26-BA · besoin : B-0164 · après : T-0181 · lu : backlog@d0f92fed

Le huitième lot de candidats, tiré du relevé de T-0181 : les formes que J-2026-12-26-BA dit jamais essayées, chacune en `reglage!` éteint, dans un seul commit de mesure sur la base du stock ; protocole,
attendus et règle : J-2026-12-26-BB. Celles qui touchent les historiques se jugent à réduction moyenne tenue, le piège payé par T-0110, et font une seconde série.

L'échange statique qui respecte les clouages rend aussi une justesse : `see_check` le confronte à son oracle.

**Ce que la lecture a appris pour le code**, à `53288a30`, moteur de `main` :
- `clou` : `board.pinned()` ne vaut que pour le camp au trait. Par camp, les paires pièce clouée et cloueur, tirées des coulissants qui voient le roi à travers une seule pièce ; la pièce s'écarte tant que
  son cloueur est dans `occupied` et que la case visée est hors de leur ligne. `least_valuable_attacker` garde sa signature, `attack_dump` l'emploie. La preuve : `see_check`, dont les 20 écarts doivent
  tomber aux 2 échecs à la découverte.
- `qsechec` : `see` rend 0 pour un tranquille ; il faut `see_quiet`, écrit dans `tools/attic/t0112-echange-tranquilles.patch`.
- `rfpprise` : `faces_easy_capture`, dans `tools/attic/t0129-coup-nul-sans-prise-facile.patch`.
- `pvtt` et `singbas` : la recherche ne connaît pas son itération au-delà de `search_root` ; un champ de plus, et `singbas` ne s'étend pas au-delà du double de l'itération.
- `lmphist` : la note décroît et le compte croît, donc quitter la boucle reste juste ; les killers n'ont pas de note dans l'ordre, ils gardent le seuil nu.
- `qstranq` : la quiescence ne teste pas la nulle (F-0013) ; ses avertissements chez l'arbitre monteront, comme ceux de C51.
- `standpat` : n'écrire que si la table ne sait rien, comme Stockfish et Integral ; une entrée de quiescence n'en récrit jamais une de la recherche (B-0108).
- `rfptt` et `iirp` : jamais dans une recherche singulière.

**Les outils** : `corpus-t0134.pgn` et le rejoueur dans `tools/attic/t0134-sonde-reductions.patch`, `batir.sh`, `tab.py` et `verif.sh` dans `tools/attic/t0180-septieme-lot.patch`, les compteurs de réduction de la
seconde série dans `tools/attic/t0172-sonde-compteurs.patch`. Un moteur à relire se clone par `add_repo`, en lecture, aux commits de J-2026-12-26-BA.

## Fait quand

- [x] l'arbre de chaque forme de la première série à la profondeur 16, au journal, contre son attendu écrit avant (J-2026-12-26-BE)
- [x] la seconde série, les historiques, de même, à réduction moyenne tenue ; ou la raison écrite de ne pas la jouer (J-2026-12-26-BF)
- [x] celles que la règle garde commitées puis révoquées, leur attendu en Elo écrit, et leur `[[match]]` dans la file (`14b56b66`, J-2026-12-26-BF)
- [ ] leurs verdicts au journal ; rendus le 1er janv. : la continuation amortie, adoptée à +3,74 ± 2,52, qui entre par T-0220 (J-2027-01-01-B) ; le malus décroissant, l'échange égal, le papillon aux sept huitièmes et la recherche singulière hors nœud de coupure, abandonnés (J-2027-01-01-C) ; le 2 janv. : l'élagage par compte au-dessus de bêta et le coup de table gardé en variante principale, abandonnés (J-2027-01-02-D)
