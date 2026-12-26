<!-- socle: couche=backlog zone=publique -->
# T-0172 — Relire à la profondeur 16, réductions tenues, les cinq historiques fermés à la 12 sur leur seul arbre, et mettre en file ceux qu'un test soutient ailleurs

> statut : fait · origine : J-2026-12-22-AK · besoin : B-0110 · après : T-0171 · lu : backlog@1cac43dd · ref : J-2026-12-26-C

L'écran commun (J-2026-12-22-AK) a fermé cinq historiques parce que leur arbre ne rétrécissait pas à la profondeur 12 : le papillon par camp
(`camp`), l'historique de pions (`pions`), la continuation à trois, quatre et six plis (`loin`), le bonus au coup adverse d'un nœud qui échoue par le
bas (`ante`), le pli de bonus au-delà de bêta (`bplus`). Deux faits l'ont dépassé : l'arbre ne prédit presque pas l'Elo (J-2026-12-25-AU), ce qui a déjà
rouvert les trois formes de B-0109 ; et la base a changé. Tous viennent de moteurs plus forts, Stockfish 19 ou Berserk.

**Le piège déjà payé** (T-0110, −8,01 Elo) : une règle qui écrit dans les historiques déplace les réductions, la LMR lisant leur note. Chacune se juge
à réduction moyenne TENUE, `LMR_NOTE_OFFSET` recalé au rejeu, puis part avec ce décalage.

Leur code : `tools/attic/t0105-sonde-ecran-commun.patch`, une vieille base. La règle de fermeture : J-2026-12-25-AU.

## Fait quand

- [x] les cinq rejouées à la 12 et à la 16 à réductions tenues, l'attendu écrit avant, au journal (J-2026-12-25-BR, J-2026-12-25-BT)
- [x] celles qui partent, en réglages d'un seul commit révoqué, dans la file, leur attendu et leur critère écrits avant (J-2026-12-25-BT, J-2026-12-26-C)
