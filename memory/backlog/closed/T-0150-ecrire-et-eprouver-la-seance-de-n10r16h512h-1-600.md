<!-- socle: couche=backlog zone=publique -->
# T-0150 — Écrire et éprouver la séance de n10r16h512h, 1 600 superlots, qui se coupe et se reprend, puis donner la commande à Théo

> statut : abandonné · origine : J-2026-12-24-AX · besoin : B-0028 · après : D-0113 · ref : D-0113 · lu : backlog@3980583e

La séance que D-0113 propose à Théo : `n10r16h512h`, la recette, les données et l'architecture de n10r16h512g, 1 600 superlots
pour seul levier. Rien ne s'écrit avant sa réponse ; s'il préfère les deux réseaux de 17 h 23, la tâche se récrit.

1. **La recette** : les quatre étapes de g, chacune doublée (72, 72, 1 164, 292), pas et poids du résultat inchangés. Les proportions
   gardées, le levier reste la durée seule.
2. **La coupure et la reprise** : `--depuis` recharge un point de sauvegarde et repart au superlot 1. Il manque l'option qui repart au
   superlot suivant ; chaque étape avançant en ligne droite, le pas et le poids y sont les mêmes que d'un trait. Le chargeur, lui, relit
   les données du début : la reprise n'est pas le même entraînement au bit près, et le journal le dira.
3. **Le script**, sur le modèle de `tools/seance-b148.sh`, qui a déjà toutes les données de g : les points de sauvegarde bornés à une
   vingtaine de Go, la durée annoncée, ~34 h 50.
4. **Le plan au journal avant**, par le skill `preparer-une-seance` : durée, confrontation, perte, match et critère.

## Fait quand

- [ ] un test de `tools/nnue-train` tient le pas et le poids du résultat d'une reprise égaux, superlot par superlot, à ceux d'un seul trait
- [ ] le script passe le bac à sable (`tools/seance-bac-a-sable.py`), la coupure en cours de réseau puis la relance comprises
- [ ] les attendus sont au journal, et Théo a la commande
