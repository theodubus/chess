<!-- socle: couche=backlog zone=publique -->
# B-0100 — Le test de l'extension négative tient sa marge d'un réglage à l'autre

> statut : ouvert · origine : J-2026-12-03-F · lu : backlog@f95e890b · réserve : se traite avec la campagne SPSA qu'ouvre l'embarquement du réseau suivant (skill `embarquer-un-reseau`, règle de reprise de B-0017), ou avant si un réglage fait tomber le test ; sorti de JA-0003, qui portait la première campagne (D-0058) · trié : L-0020

**Le constat** (la revue de L-0019, mesuré par le relecteur sur le banc
à la profondeur 9) : `l_extension_negative_raccourcit_l_arbre`
(`engine/src/search.rs`) asserte que l'extension négative raccourcit
l'arbre au total sur les six positions du banc. Sa marge tombe de 3,4 %
sur les défauts d'avant (250 305 nœuds avec, 259 083 sans, 0,966) à
**0,5 %** sous le `θ` de la première campagne SPSA (255 976 contre
257 247, 0,995) ; à la profondeur 11, sous le `θ`, 0,868. C'est le
mécanisme qui a renversé son voisin, le test des extensions
singulières, passé à la profondeur 11 par D-0057 ; et la règle de
reprise de B-0017 fait adopter un `θ` neuf à chaque réseau.

**Ce qui reste à trancher** : la profondeur, ou un autre échantillon,
où la marge tient sur les deux jeux de défauts et vraisemblablement le
suivant, mesurée par une sonde avant tout changement (le piège
d'`AGENTS.md` : « redimensionner l'échantillon si sa marge s'érode »).
Changer le test demande une demande validée (politique d'autonomie,
point 2) : à poser avec la prochaine campagne, ou avant si un réglage le
fait tomber.

## Satisfait quand

- [ ] le test de l'extension négative garde une marge mesurée sur les défauts du moment et ceux d'avant, sur un échantillon choisi par une sonde, ou la raison de le laisser tel quel est écrite
