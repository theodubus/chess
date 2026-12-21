<!-- socle: couche=passation zone=publique -->
# Passation

> écrite : 2026-12-21T23:33:57Z · branche : claude/dreamy-archimedes-2kgddy-2 · chaîne : 0
> départ : 2026-12-21T23:44:00Z · utilisation : 42 % @ 2026-12-22T01:30:00Z, 16 % @ 2026-12-28T14:00:00Z · coût : 59 % (L-0051), 14 % (L-0054)

Ce qui attend : D'abord la mise à jour du socle, prête selon Théo (skill socle-update) : elle doit corriger le faux refus de tests.regression qui bloque #423 (J-2026-12-21-AN, constat 30 transmis). Puis #423 à CI verte, fusionnée par la méthode merge (D-0097 devient sans objet si la mise à jour lève le refus ; sinon elle attend Théo), prune-branches, et le balayage de mutation contre l'attendu de J-2026-12-21-AM, ou lancé s'il a balayé un main d'avant la fusion. Le verdict de T-0095 vers 3 h 20, heure de Paris (runs 50900382691 à 50900395568, critère de J-2026-12-21-AH) : s'il passe, e9f8f4b se rebâtit sur 23e334b et se remesure ; la clôture de L-0055. Toute mesure de coût tient compte des quotas doublés jusqu'au 4 janvier (C-0025). Ensuite le lot de T-0090 (B-0132), avec B-0080 et B-0081.
