<!-- socle: couche=decisions zone=publique -->
# ADR-0057 — Les entrées de menaces n'ont qu'une définition, celle du moteur, leur accumulateur reste à part, et le binaire qui joue sans elles n'en porte rien

> statut : acceptée · date : 2026-12-27 · ref : ADR-0039@7e068c39, ADR-0036@4ed19145, B-0117@02012dbc, T-0184@ce79d7b1, T-0191@e9e11204, T-0192@a648951d, J-2026-12-27-S@d3d72e8f, J-2026-12-26-AN@625ee2d2 · lu : decisions@fb6d2146

## Contexte

Un réseau à menaces (B-0117) lit 59 808 entrées de plus : quelle pièce en attaque quelle autre, d'où, et où. Le moteur doit les tenir à jour à chaque coup, l'entraîneur les énumérer pour des milliards de positions, et les deux doivent lire
exactement les mêmes. Aucun réseau n'en a encore : ce code entre avant de servir, pour que l'entraînement puisse se proposer (T-0184).

## Décision

1. **Une définition**, `engine/src/threats.rs`, que l'entraîneur emploie par la fonctionnalité `threats` du moteur. Pour les pièces, le moteur recopie bullet et un test les confronte ; ici il n'y a rien à recopier. Le compte est celui de Stockfish et de
   l'exemple avancé de bullet.
2. **Deux accumulateurs par camp**, sommés à l'évaluation par une addition qui sature. Celui des menaces ne déborde jamais, quels que soient ses poids — 240 menaces au plus, 128 au plus chacune, ce qu'une assertion vérifie à la compilation — : rien à refuser au
   chargement. L'activation borne ensuite à [0, 255], où la somme saturée et la somme exacte se confondent.
3. **Le binaire qui joue n'en porte rien** : `WITH_THREATS` est une constante, vraie si `ARCH.threats` l'est, dans les tests, ou si la fonctionnalité est demandée. **`tools/` ne la demande jamais** : cargo unit les fonctionnalités d'un espace de travail, et le
   moteur livré la porterait. Un tel binaire refuse un réseau à menaces, au lieu de l'évaluer sans elles.
4. **Le SIMD de plus reste dans le module d'ADR-0039**, à ses conditions, chaque fonction confrontée à sa version scalaire.

**Écartés** : un seul accumulateur pour les deux, ce que fait Stockfish depuis (~+2,5 % chez lui) — un roi qui change de seau demanderait alors de recalculer aussi les menaces, et la somme de deux poids pourrait déborder ; une table de poids par couple de pièces,
× 0,977 du temps pour six fois plus de mémoire, à reprendre si un tel réseau s'embarque.

## Conséquences

- **Ce qui le garde** : les menaces confrontées à leur définition case par case, leurs numéros à une bijection, la dérivation au recalcul ; et, dans `tools/nnue-train`, l'évaluation du moteur à celle du graphe de l'entraîneur, calculé sur le processeur.
- Embarquer un tel réseau : `threats: true` dans `ARCH`, et `tools/candidat-reseau.py`, qui ne connaît pas encore cette option.
- Le défaire : retirer le module, le champ d'`Arch` et la fonctionnalité. Aucun réseau embarqué n'en dépend.
