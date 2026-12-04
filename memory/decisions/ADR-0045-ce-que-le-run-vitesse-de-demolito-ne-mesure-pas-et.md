<!-- socle: couche=decisions zone=publique -->
# ADR-0045 — Ce que le run vitesse de Demolito ne mesure pas, et où se mesure la tranche de Haswell d'un binaire universel (corrige ADR-0044)

> statut : acceptée · date : 2026-12-03 · ref : ADR-0044@6c919a92, J-2026-12-03-W@d79ec2c9, L-0021@04526b02, T-0031@eba712a5 · lu : decisions@c4866889

## Contexte

La revue de L-0021 (J-2026-12-03-W) a trouvé deux conséquences
d'ADR-0044 fausses, une fois la décision poussée, donc figée.

## Décision

Ces deux conséquences d'ADR-0044 sont remplacées ; sa décision tient.

1. **Ce que pèse le passage de Demolito de `native` à `haswell` n'est
   pas mesuré** : il ne publie aucun binaire pour Linux, et un run
   `vitesse` ne l'oppose qu'à lui-même. L'étalonnage Mr Bob contre
   Demolito (T-0031), joué avec Demolito `native`, se lit tel quel en le
   disant ; seule une comparaison des deux constructions sur un même
   runner le dirait.
2. **La tranche de Haswell d'un binaire universel se mesure sur un
   runner sans AVX-512 ni AVX-VNNI** (l'EPYC 7763, où Stockfish 19 la
   choisit de lui-même), **ou ailleurs sous un masque de CPUID**
   (`arch_prctl(ARCH_SET_CPUID)`, que permettent les Xeon 6975P-C et non
   les EPYC 9V74) ; la commande `compiler` de Stockfish dit la tranche
   jouée. La ligne `cpuid_fault` des runs `vitesse` ne masque rien.

## Conséquences

Rien ne change dans le workflow ; `tools/README.md` et le commentaire de
`classes.yml` disent déjà le point 2. Se défaire : une décision nouvelle.
