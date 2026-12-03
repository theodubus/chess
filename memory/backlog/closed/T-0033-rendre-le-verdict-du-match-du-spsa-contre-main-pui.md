<!-- socle: couche=backlog zone=publique -->
# T-0033 — Rendre le verdict du match du θ SPSA contre main, puis écrire la règle de reprise d'une campagne à chaque réseau

> statut : fait · origine : J-2026-12-02-AA · besoin : B-0017 · après : T-0032 · lu : backlog@0d80dbe8 · utilisation-début : 2 %, 70 % · ref : J-2026-12-03-F

Les douze jobs lancés par T-0032 (J-2026-12-02-AA), finis vers 1 h 50
le 3 déc. au plus tard, se relèvent par le skill `rendre-un-verdict`, au
critère écrit avant. Le `θ` n'a ni commit révoqué ni rustine
(ADR-0043) : le skill, qui les suppose à ses sections « Fusionner » et
« Inscrire », dit d'abord ce qui en tient lieu pour un `θ` (revue de
L-0017). **Gain démontré** : l'adoption écrit le `θ` dans les défauts de
`engine/src/search.rs`, et la demande sur les tests qui figent les
défauts se pose (politique d'autonomie, point 2 ; J-2026-12-02-Z) ;
`les_extensions_singulieres_allongent_l_arbre`, que le `θ` renverse,
reçoit l'une des deux réponses honnêtes d'`AGENTS.md`. **Sinon** : le
verdict s'inscrit comme une borne de F-0010. Puis la règle de reprise de
B-0017, d'après le coût relevé (J-2026-12-02-Z).

## Fait quand

- [x] le verdict est au journal, par le skill `rendre-un-verdict`, au critère de J-2026-12-02-AA, et le skill dit ce qui tient lieu de révocation et de rustine pour un `θ`
- [x] gain démontré : la demande sur les tests est posée, et le `θ` entre dans les défauts une fois qu'elle est tranchée ; sinon, F-0010 porte la borne
- [x] la règle de reprise d'une campagne à chaque réseau embarqué est écrite dans B-0017, d'après le coût relevé
