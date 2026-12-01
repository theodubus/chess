<!-- socle: couche=demandes zone=publique -->
# D-0048 — Optimiser d'abord la version 1 CPU, le 4 CPU restant l'objectif d'un jour ?

> date : 2026-12-01 · forme : séance

## Question posée

Même avec le 4 CPU comme objectif, faut-il optimiser d'abord la version 1 CPU ? Recommandation de l'agent : oui — presque tout ce qui rend la version 1 CPU plus forte (réseau, recherche, gestion du temps) passe tel quel à quatre fils, et se mesure gratuitement sur les runners, au nœud près à un fil ; ce qui ne se voit qu'à plusieurs fils (rendement de Lazy SMP, table partagée sous concurrence, choix du coup entre fils) se mesure une fois, à part, sur une machine d'au moins huit cœurs (B-0057), avant d'investir dans le 4 CPU. « Pour toi : me dire si tu valides « la version 1 CPU d'abord ». »
