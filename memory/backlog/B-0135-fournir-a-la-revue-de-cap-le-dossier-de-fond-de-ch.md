<!-- socle: couche=backlog zone=publique -->
# B-0135 — Fournir à la revue de cap le dossier de fond de chess : la trajectoire d'Elo, son rythme et le rendement de chaque chantier

> statut : ouvert · origine : J-2026-12-15-AA · lu : backlog@a72e0a76

La revue de cap, que le socle porte depuis (le skill
`socle-direction-review`), reçoit de chaque projet sa part du dossier. L'objectif de chess est le
meilleur Elo possible, sans plancher (C-0018) : sans cible, le cap se
juge au **rythme** — l'Elo gagné par semaine et par lot, et s'il
ralentit — et au **rendement marginal** — l'Elo espéré par unité de
coût des chantiers ouverts, contre celui des chantiers qu'on mène. Les
pièces existent, éparses : les verdicts au journal, la force absolue
(F-0011), les réseaux embarqués (F-0007), le calibrage (B-0133), le
registre gain-coût (B-0134). Il manque ce qui les réunit.

## Satisfait quand

- [ ] une commande de chess imprime le dossier de fond : la trajectoire d'Elo datée, par cadence (chaque gain mesuré entré dans `main`, à la cadence de son verdict, et la force absolue relevée), C-0019 visant toutes les cadences, l'Elo par semaine et par lot, le calibrage des attendus, les chantiers ouverts rangés par Elo espéré par unité de coût, ceux dont le coût a doublé
- [ ] la revue de cap du socle la lit par l'adaptateur de chess, ou, tant que le socle ne la porte pas, une revue de chess la lit tous les dix lots
