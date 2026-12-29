<!-- socle: couche=backlog zone=publique -->
# T-0204 — Fermer l'issue 506 sur GitHub, pour que la file des matchs reparte

> statut : fait · origine : J-2026-12-29-F · besoin : B-0160 · pour : humain · lu : backlog@ad5a41a6 · ref : J-2026-12-29-L

**Ce que c'est** : la file des matchs s'est arrêtée seule le 29 déc. à 6 h 8, heure de Paris, et a ouvert l'issue 506. Un job qu'elle venait de lancer est resté coincé chez GitHub plus de vingt minutes ; elle s'arrête alors, pour ne pas le relancer en double. La cause est vue et passée : le job a démarré depuis.

**Le geste** : ouvrir l'[issue 506](https://github.com/theodubus/chess/issues/506) et choisir « Close issue », en bas de la page. Rien à écrire. Le socle réserve ce geste à Théo : l'agent ne peut pas fermer une issue.

**Ce que ça change** : tant qu'elle est ouverte, les jobs en cours finissent, vers 9 h 15, puis les runners restent vides, 53 matchs derrière. Fermée, la file repart au quart d'heure suivant.

## Fait quand

- [x] l'issue 506 fermée, et un job neuf de la file en cours : fermée à 10 h 40, six jobs à 10 h 46, heure de Paris
