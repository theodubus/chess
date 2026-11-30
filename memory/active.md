<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0009 (B-0014, JA-0002)** : T-0018 et T-0019 relevés
(J-2026-11-30-P) ; reste T-0017, la série à 3190 (run 46491850378),
relevée après la mise à jour du socle de Théo ; la dernière contre
Stockfish bridé (D-0043). **B-0088** : T-0020 faite (L-0010,
J-2026-11-30-U) — Willow, akimbo, Texel et Stockfish 19 dans
`.github/workflows/classes.yml`, le mode `etalonnage`, seize parties par
job, chacun éprouvé à 10+0,1 sans anomalie ; leurs mesures attendent
demain (T-0021, D-0042). L'agent fusionne ses pull requests par
`gh api` (D-0041).

## Prochaines étapes

1. Relever T-0017 après la mise à jour du socle : F-0011, B-0014 et
   L-0009 clos. B-0015 se clôt avec ces séries.
2. T-0021, demain, sans empiéter sur le balayage : l'étalonnage Mr Bob
   contre Demolito, les séries contre Willow, akimbo et Texel, et
   Stockfish 19 avec moins de parties ; surveiller la durée des premiers
   jobs à seize parties sur EPYC 7763 (J-2026-11-30-U).
3. **D'ici la version du socle qui corrige `socle archive`**, à chaque
   clôture de lot : défaire le rangement de C-0008@f5cf7dd7 (l'entrée du journal
   retirée, `memory/directives.md` remis à son dernier commit) au lieu de
   le commiter ; elle reste levée dans les consignes (J-2026-11-30-W).
