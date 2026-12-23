<!-- socle: couche=demandes zone=publique -->
# D-0105 — Retiens-tu les trois suggestions de la troisième revue de cap : rouvrir la gestion du temps, la série de force absolue après ~+40 Elo de gains accumulés, les deux changements de la table de transposition ?

> date : 2026-12-23 · forme : séance

## Question posée

**La revue de cap** : j'ai relancé chaque preuve du relecteur, et aucune suggestion ne tombe. Le backlog converge de peu, 30 entrées ouvertes contre 33 closes.

1. **Rouvrir la gestion du temps du moteur.**
   - **Pourquoi** : elle n'a pas changé depuis le 25 septembre, trois jours avant le premier réseau, et ses réglages viennent de l'ancienne évaluation. Elle a déjà rendu +19, +45 et +8 Elo. Trois besoins qui la concernent n'ont jamais eu de tâche, alors que tu vises toutes les cadences.
   - **Si tu la retiens** : un lot mesure d'abord si ses réglages sont périmés, puis teste deux techniques d'autres moteurs. Gain attendu : quelques Elo, confiance faible.
2. **Ne plus mesurer la force absolue après chaque réseau.**
   - **Pourquoi** : la dernière série a pris 79 heures de runner, autant qu'environ 31 jobs de match, pour +9 Elo, sous les 27 qu'elle peut distinguer.
   - **Si tu la retiens** : elle ne se rejoue qu'après environ +40 Elo de gains accumulés, ou quand tu le demandes. Le contrôle à `60+0,6` de chaque réseau reste. Stockfish 19, trop fort pour bien situer le moteur, est rapporté à part. Cela change la routine que tu avais validée le 30 novembre.
3. **Écrire deux petits changements de la table de transposition.**
   - **Pourquoi** : tu les as autorisés le 19 décembre et ils n'ont jamais eu de tâche. Chez d'autres moteurs, à `8+0,08`, ils ont rendu +8,9 ± 7,5 et +4,6 ± 3,9 Elo.
   - **Si tu la retiens** : environ 5 et 15 lignes, et un match chacun. Le premier risque de grossir l'arbre de recherche, ce que je regarde avant son match.

Je te conseille les trois, la 3 d'abord, parce qu'elle est la moins chère.

Que retiens-tu des trois suggestions : 1, rouvrir la gestion du temps ; 2, ne rejouer la série de force absolue qu'après environ +40 Elo de gains accumulés ; 3, écrire les deux changements de la table de transposition ?
