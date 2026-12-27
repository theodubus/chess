<!-- socle: couche=backlog zone=publique -->
# L-0094 — Lot JA-0013 : les moteurs de tête jamais lus, leurs techniques et leurs tests, puis les premiers candidats écrits

> statut : fait · origine : J-2026-12-26-BA · après : T-0181, T-0187 · lu : backlog@d0f92fed · utilisation-début : 13 % @ 2026-12-26T21:50:00Z, 52 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-27-M · utilisation-fin : inconnue

Pendant que la campagne SPSA et les matchs tiennent les runners, le conteneur lit et écrit. T-0181 et T-0186 touchent `engine/src/search.rs` et `engine/src/see.rs`, T-0187 le même préchargement.
- **T-0181** : six moteurs lus au source, J-2026-12-26-BA.
- **T-0186** : le huitième lot de candidats, écranté puis mis en file.
- **T-0187** : deux leviers de vitesse à arbre identique, qui n'attendent aucun match.

T-0188, la pendule, attend le verdict de T-0125 et n'est pas de ce lot.

**T-0186 est passée à L-0097** (J-2026-12-27-M) : son code est écrit, elle n'attend plus que des verdicts.

## Revues

### Passe 1 — 2026-12-26

Commits : b2a52a6b..1211fe4e + arbre de travail 34050308e5fe
- Bloquant : `SEE_PINS` s'écrivait `pub(crate)`, que la garde de `match.yml` refuse ; le match de `clou` ne serait pas parti. Corrigé, les vingt-sept noms passés à cette garde.
- Ouvre : rien
