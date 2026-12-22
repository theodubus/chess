<!-- socle: couche=backlog zone=publique -->
# L-0059 — Lot B-0074 : la dispersion des jobs mis en commun, puis la table dans la quiescence reprise avec l'évaluation dans l'entrée

> statut : fait · origine : J-2026-12-22-I · après : T-0100, T-0099 · lu : backlog@a18c1368 · utilisation-début : 47 % @ 2026-12-22T12:00:00Z, 52 % @ 2026-12-27T20:00:00Z · ref : J-2026-12-22-AP · utilisation-fin : 17 % @ 2026-12-22T22:20:00Z, 45 % @ 2026-12-28T14:00:00Z

T-0100, puis T-0099 : la première dit ce que vaut un ± mis en commun, la
seconde dimensionne son match sur elle. Du jalon JA-0009, pendant que
L-0058 attend ses manches (D-0093). T-0100 touche
`tools/mettre-en-commun.sh`, son test et le skill `rendre-un-verdict` si
l'écart est démontré ; T-0099 `engine/src/tt.rs`,
`engine/src/search.rs`, `engine/src/uci.rs`, l'attic et la mémoire. Le
rejeu de T-0099 demande un conteneur au repos.

## Revues

### Passe 1 — 2026-12-22

Commits : 4422fb5..b451067
- Bloquant : le χ² et le p de chaque groupe dans aucun fichier, les refus du script pas comptés — corrigé
- Bloquant : des groupes de septembre écartés sans le dire, la période fausse — corrigé
- Ouvre : rien
