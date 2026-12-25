<!-- socle: couche=backlog zone=publique -->
# B-0132 — Mesurer, lot par lot, le coût du processus et ce que chacun de ses mécanismes attrape

> statut : fait · origine : J-2026-12-15-Z · lu : backlog@e8df8465 · ref : J-2026-12-25-AX

L-0041 a coûté 26 points de la fenêtre de cinq heures, dont ~10 pour
le relecteur, et environ la moitié des appels de la conversation ont
servi le processus — passation, garde, revue, clôture, budgets, liens —
plutôt que la mesure, qui n'a presque rien coûté ; le hook de fin de
tour a bloqué cinq fois, dont une fausse alerte (J-2026-12-15-X,
J-2026-12-15-Z). Un lot n'est pas un échantillon. **Mesurer le coût seul
pousserait à retirer de la rigueur** : chaque mécanisme se juge par ce
qu'il coûte et par ce qu'il attrape — une vraie prise (une faute
arrêtée), une fausse alerte, une mise en forme. Les sources existent :
la transcription de la session (appels, jetons, outils), la trace des
hooks du socle (`.git/socle/hooks.log`), les points de chaque fenêtre
que la clôture note déjà.

## Satisfait quand

- [x] pour un lot clos, un outil rend ses points de chaque fenêtre, ses appels du modèle, dans la conversation et chez ses sous-agents, et la part de ces appels prise par le socle : ses commandes, ses skills, les refus de ses hooks
- [x] chaque refus d'un hook ou d'une garde, sur ces lots, est classé — vraie prise, fausse alerte ou mise en forme — avec sa raison
- [x] dix lots mesurés, et leurs chiffres transmis au socle (`socle new defect`) : le coût du processus et, par mécanisme, son coût contre ses prises
