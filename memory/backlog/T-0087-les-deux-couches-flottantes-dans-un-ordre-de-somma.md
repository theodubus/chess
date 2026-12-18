<!-- socle: couche=backlog zone=publique -->
# T-0087 — Les deux couches flottantes dans un ordre de sommation qui se vectorise : confrontées à une référence f64, la même empreinte sur les quatre systèmes, mesurées au rejeu

> statut : ouvert · origine : J-2026-12-18-Y · besoin : B-0140 · après : T-0086 · lu : backlog@d114ec39

Le second levier de B-0140 : les couches 16 et 32 en `f32` se somment
dans un ordre fixe qui ne se vectorise pas (ADR-0048, l'invariant
« jamais de `mul_add` ni de somme réordonnée »). Un ordre neuf, fixe
lui aussi — des sommes partielles par voie, par exemple —, se vectorise et reste le même sur les
quatre systèmes ; il change l'arrondi, donc l'arbre d'un réseau à
couches — aucun ne joue sur `main`, et le banc fait main n'en voit
rien. **À choisir avant qu'un réseau à couches ne joue**, et mesuré au
rejeu sur le candidat de n10r16h512l, l'arbre changé : le temps par
nœud, pas le nombre de nœuds. Il pèse ~11 % du temps d'un nœud
(J-2026-12-18-J), le moindre des deux leviers.

## Fait quand

- [ ] l'ordre neuf écrit, sa sortie confrontée en test à une référence en `f64` sous une borne écrite avant
- [ ] `tools/binaires.sh` rend la même empreinte sur les quatre systèmes en CI
- [ ] le rejeu, le temps par nœud au journal, l'attendu et la puissance écrits avant ; entré seulement s'il en rend
