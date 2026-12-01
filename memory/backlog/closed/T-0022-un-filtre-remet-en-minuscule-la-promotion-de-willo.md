<!-- socle: couche=backlog zone=publique -->
# T-0022 — Un filtre remet en minuscule la promotion de Willow, et chaque adversaire est éprouvé sur une promotion

> statut : fait · origine : J-2026-12-01-C · besoin : B-0089 · lu : backlog@98b26b0b · ref : J-2026-12-01-E

Un commit de `.github/workflows/classes.yml` : à la construction, Willow
derrière un filtre (`sed -u`) qui écrit la pièce de promotion en
minuscule, le moteur gardant son pid par `exec` ; après le contrôle
`uciok`, un contrôle de promotion pour chaque adversaire, sur une
position vérifiée par notre moteur. `tools/README.md` le dit. Puis un
essai de la chaîne par adversaire, à cadence courte, sans aucune mesure.

## Fait quand

- [x] le filtre, éprouvé sur un faux moteur qui écrit `b7b8Q`, rend `b7b8q` dans `bestmove` comme dans `pv`, et le contrôle refuse le témoin sans filtre
- [x] l'essai de chaque adversaire passe le contrôle de promotion sur les runners, Willow avec son filtre (J-2026-12-01-E)
