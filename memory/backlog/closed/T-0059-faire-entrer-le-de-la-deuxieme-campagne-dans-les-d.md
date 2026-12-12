<!-- socle: couche=backlog zone=publique -->
# T-0059 — Faire entrer le θ de la deuxième campagne dans les défauts selon la réponse à D-0070

> statut : fait · origine : J-2026-12-12-N · besoin : B-0104 · après : D-0070 · lu : backlog@58e95ddb · ref : J-2026-12-12-X

Le `θ` gagnant de la deuxième campagne SPSA (+2,11 ± 1,73 à `8+0,08`,
J-2026-12-12-N), selon la réponse de Théo à D-0070. Validée : la
rustine éprouvée, `tools/attic/theta2-deuxieme-campagne.patch`,
appliquée sur `main` en un commit (skill `rendre-un-verdict`, « Un `θ`
de SPSA ») — les treize défauts, les tests que D-0070 nomme, la
référence du banc, l'état de départ des campagnes —, sa ligne de
l'attic passée à « non », son code étant entré ; si `engine/` a changé
depuis `b721732`, la somme n'a jamais été mesurée, et elle se mesure
avant. Refusée : le verdict dans F-0010 comme une borne, B-0100 reposé
seul.

## Fait quand

- [x] validée : le `θ` est dans les défauts, `tools/verify.sh` passe en entier, la pull request est fusionnée à CI verte ; ou refusée : F-0010 porte le verdict comme une borne
- [x] F-0010 dit la valeur, la mesure qui la borne et le prochain test
- [x] validée : le balayage de mutation est lancé, ce qu'il doit rendre écrit avant ; B-0100 est clos
