<!-- socle: couche=backlog zone=publique -->
# B-0073 — Mesurer un livre d'ouvertures plus déséquilibré

> statut : ouvert · origine : J-2026-11-18-EG · priorité : basse · lu : backlog@8b6ae098 · réserve : retenue, priorité basse : la bande de 250 à 400 n'a rien rendu de net (× 1,11 [0,85 ; 1,44]), la bande de 400 à 600 jamais jouée ; un levier du débit de mesure ; déclencheur : la clôture de B-0112, la dernière des grosses marges de JA-0009 (D-0080) : avant les matchs de sa queue, de 0 à +5 Elo, où un livre plus rendant paierait le plus · trié : L-0056 · ref : J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : la bande de 250 à 400 n'a rien rendu de net (× 1,11 [0,85 ; 1,44]), la bande de 400 à 600 jamais jouée ; un levier du débit de mesure ; déclencheur : la clôture de B-0112, la dernière des grosses marges de JA-0009 (D-0080) : avant les matchs de sa queue, de 0 à +5 Elo, où un livre plus rendant paierait le plus.

Le livre déséquilibré du n° 23 (`tools/book-desequilibre.epd`, positions
cotées de 250 à 400) ne mesure pas mieux que le nôtre : × 1,11 [0,85 ;
1,44] de précision par paire sur trois effets connus, des parties ~13 %
plus longues (J-2026-11-18-EG). Le camp favorisé y convertissait trop
rarement pour que les paires décisives dominent, et l'adjudication de
nulle en ramassait une part. La bande de 400 à 600, jamais jouée,
déplacerait ce compromis. Marge estimée faible, confiance faible : un
levier du débit de mesure parmi d'autres, derrière eux.

**Et le nôtre n'est pas si équilibré** (J-2026-12-23-AG) : 15,4 % de ses ouvertures valent
600 centièmes ou plus à la profondeur 10, 21,3 % 400 ou plus, son filtre ne lisant que
l'évaluation statique. Un livre filtré par une recherche est l'autre bras à comparer.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : son rendement mesuré par heure de runner sur les mêmes effets connus, contre notre livre, son critère écrit avant
