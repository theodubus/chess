<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0011 (T-0021, B-0088, JA-0002)**, la nuit du 30 nov. au 1er déc., en
sessions automatiques autorisées pour cette nuit seulement (D-0046) : la
première vague contre les nouveaux adversaires (J-2026-11-30-Y,
J-2026-12-01-A), quinze jobs finis sur seize à 6 h 40, heure de Paris ;
le dernier, Stockfish 19, au plus tard à 7 h 55. **Willow écrit ses
promotions en majuscule**, que fastchess comptait perdues : ses cinq
jobs de la vague se rapportent à part, et sa série est relancée derrière
un filtre (L-0012 clos, J-2026-12-01-E), quatre jobs depuis 6 h 42, le
cinquième quand le dernier job de la vague finit. B-0089 se clôt avec
cette série. L'agent fusionne ses pull requests par `gh api` (D-0041).

## Prochaines étapes

1. Lancer le cinquième job Willow (branche de travail ou `main` portant
   le filtre) dès que 46550217499 finit ; relever la vague, Willow à
   part (skill `situer-le-moteur`, J-2026-11-30-Y).
2. Relever la série Willow relancée, vers 10 h 30 à 12 h : F-0011,
   B-0088, B-0089, T-0021.
3. L'étalonnage, Mr Bob contre Demolito, treize jobs, quand le balayage
   de mutation du mardi laisse la place sous les seize jobs (D-0042,
   D-0004) ; son attendu est écrit (J-2026-11-30-Y).
4. Le balayage de mutation : relever son verdict quand il a fini ; un
   cliquet rouge se traite selon ADR-0035.
5. À chaque clôture de lot, ne pas commiter le rangement de C-0008@f5cf7dd7
   (J-2026-11-30-W).
