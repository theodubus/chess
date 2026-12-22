<!-- socle: couche=backlog zone=publique -->
# L-0066 — Lot des outils : la mesure d'un lot clos, les verrous de Cargo vus en CI, les scripts Python et la mutation de tools/

> statut : fait · origine : J-2026-12-22-BC · après : T-0090, T-0109, T-0115, T-0116 · lu : backlog@41e52cac · utilisation-début : 18 % @ 2026-12-23T00:40:00Z, 2 % @ 2026-12-27T20:00:00Z · ref : J-2026-12-22-BI · utilisation-fin : 56 % @ 2026-12-23T00:40:00Z, 7 % @ 2026-12-27T20:00:00Z

L'outillage, sans un seul runner, pendant que les matchs de L-0058 et de
L-0065 tournent. T-0090 (JA-0011, rang 1) est le premier critère de
B-0132 ; T-0109 garde les verrous de Cargo que la CI d'une pull request ne
voit pas ; T-0115 et T-0116 viennent de deux besoins de la réserve dont le
déclencheur était ce lot. Elles touchent `tools/`, `tools/verify.sh`,
`.github/workflows/ci.yml`, `engine/tests/outillage_documente.rs` et
`tools/README.md`, jamais `engine/src/`.

## Revues

### Passe 1 — 2026-12-22

Commits : 5237ebef..206dd5b2
- Bloquant : le contrôle des dispositifs lisait les entrées closes du backlog comme de la documentation
- Bloquant : la part du socle ne comptait pas les appels que ses hooks refusent
- Ouvre : rien
