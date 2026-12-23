<!-- socle: couche=backlog zone=publique -->
# B-0155 — La règle des petits gains en deux temps se lit dans les skills et se calcule par l'outil, sans seuil recopié à la main

> statut : ouvert · origine : J-2026-12-23-BF · lu : backlog@198989c6

ADR-0054 mesure un petit gain en deux temps, validée par Théo le 23 déc. (D-0106). Les skills
`lancer-un-match` et `rendre-un-verdict` portent encore l'ancien critère, et les deux seuils se
calculeraient à la main à chaque verdict, l'endroit exact où l'on se trompe après avoir vu un score.

## Satisfait quand

- [ ] un match écrit par le skill `lancer-un-match` porte la règle en deux temps, sans l'ancienne clause par job
- [ ] le verdict d'un regard, adopté, à prolonger ou abandonné, sort de l'outil, jamais d'un calcul à la main
