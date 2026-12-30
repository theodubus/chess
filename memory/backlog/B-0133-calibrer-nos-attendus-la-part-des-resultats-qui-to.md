<!-- socle: couche=backlog zone=publique -->
# B-0133 — Calibrer nos attendus : la part des résultats qui tombent dans l'intervalle écrit avant, et le biais

> statut : ouvert · origine : J-2026-12-15-Z · lu : backlog@e8df8465

Chaque mesure écrit son attendu avant de tourner, avec un intervalle et
une confiance (`AGENTS.md`, « Avant d'affirmer »), mais personne ne
compte combien tombent dedans. Celui de T-0068 disait +35 à +110 %
(J-2026-12-15-V) ; la mesure a rendu +169 % (J-2026-12-15-W). Si nos
attendus sont biaisés — trop optimistes sur l'Elo, trop bas sur les
coûts —, l'ordre du backlog, qui pèse une marge estimée contre un coût
(ADR-0032, F-0014), l'est aussi : c'est du fond, pas de la forme.

**Un premier compte, en Elo seulement** (J-2026-12-30-E) : 49 attendus sur 72 contiennent leur résultat, 68 % pour 80 % annoncés, trop étroits d'un cinquième ; aucun biais démontré. Restent les temps, les nœuds et les durées.

## Satisfait quand

- [ ] un attendu écrit avant une mesure porte son intervalle et sa confiance sous une forme qu'un outil relit, et son résultat s'y inscrit au relevé
- [ ] les attendus passés du journal donnent un premier compte : la part des résultats dans l'intervalle, contre la confiance annoncée, et le sens du biais, par sorte de mesure (Elo, temps, nœuds, durée)
- [ ] le compte se recalcule à chaque revue de cap, à défaut tous les dix lots
