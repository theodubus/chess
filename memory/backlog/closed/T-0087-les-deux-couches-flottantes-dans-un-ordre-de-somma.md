<!-- socle: couche=backlog zone=publique -->
# T-0087 — Les deux couches flottantes dans un ordre de sommation qui se vectorise : confrontées à une référence f64, la même empreinte sur les quatre systèmes, mesurées au rejeu

> statut : fait · origine : J-2026-12-18-Y · besoin : B-0140 · après : T-0086 · lu : backlog@d114ec39 · ref : J-2026-12-19-I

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

- [x] l'ordre neuf écrit, sa sortie confrontée en test à une référence en `f64` sous une borne écrite avant — `3f473d4`, le pire écart à 0,10 de la borne (J-2026-12-19-G)
- [x] `tools/binaires.sh` rend la même empreinte sur les quatre systèmes en CI — bornée : verte sur `3f473d4`, mais cette empreinte ne passe pas par les couches denses ; la preuve qui les contient est locale, `x86-64` contre `x86-64-v3` au réseau à couches sur le corpus du rejeu (J-2026-12-19-I) ; le reste à B-0141
- [x] le rejeu, le temps par nœud au journal, l'attendu et la puissance écrits avant ; entré seulement s'il en rend — × 1,011 de nœuds par seconde, IC × 1,003 à × 1,017 (J-2026-12-19-I) ; entré, ADR-0049, qui corrige aussi l'attribution de l'invariant à ADR-0048
