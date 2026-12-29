<!-- socle: couche=backlog zone=publique -->
# T-0189 — Composer capp, T-0135 et T-0124 s'il gagne, sur la base que laisse le θ de la campagne, et mesurer le groupe avant qu'il n'entre

> statut : fait · origine : J-2026-12-27-C · après : T-0179 · besoin : B-0160 · lu : backlog@0708ea9d · ref : J-2026-12-29-B

Le deuxième groupe des gagnants (skill `passer-a-l-ecran`, point 5). Ses membres sûrs : `capp`, +3,10 ± 2,56 (J-2026-12-26-AB), et T-0135, +3,23 ± 2,54 (J-2026-12-27-C). T-0124 a perdu (J-2026-12-27-Z). S'y joint tout gagnant de la file rendu d'ici là.

**La base est là** : le `θ` de T-0179, entré le 28 déc. (J-2026-12-28-A), qui déplace la réduction que les deux membres touchent.

**À vérifier en le composant** : le décalage de 750 de T-0135 a été calé à réduction moyenne tenue sur une base plus ancienne (J-2026-12-24-AC), il se recale sur celle du jour ; `capp` ne passe plus telle quelle
sur `main` ; T-0135 change la profondeur de cinq tests, que D-0108 valide s'il gagne. **S'il entre** : l'invariant d'`AGENTS.md` sur les captures jamais réduites se récrit par une ADR.

**Composé le 28 déc.** (J-2026-12-28-M, corrigé par J-2026-12-28-N) : le commit `304c396446261d0325a9a53bff86ae7ecf369381`, révoqué aussitôt, `tools/attic/t0189-deuxieme-groupe.patch`, le décalage de 750 gardé. `e638137f`, sans lui, resserrait la LMR de 0,05 pli : il ne se mesure pas.

## Fait quand

- [x] l'arbre du groupe contre le produit de ses membres, puis privé de chacun, au journal
- [x] son attendu et son critère écrits avant son match, et son verdict à `8+0,08` : +0,52 ± 2,54, abandonné (J-2026-12-29-B)
- [x] adopté : le groupe dans `main` ; sinon ce qui entre seul, par la règle : rien, T-0202 porte la suite
