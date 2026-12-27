<!-- socle: couche=backlog zone=publique -->
# T-0191 — Écrire dans le moteur les entrées de menaces : le format du fichier, les indices, la dérivation par rayons et la somme, sans rien changer au réseau qui joue

> statut : fait · origine : J-2026-12-27-S · besoin : B-0117 · lu : backlog@85345a68 · ref : J-2026-12-27-X

Du prototype `tools/attic/t0183-menaces-par-rayons.patch` (J-2026-12-26-AN), poids nuls et code jetable, au code qui lit un vrai réseau : 59 808 lignes de poids à huit bits, un second accumulateur, la dérivation par les
seuls rayons du coup. Une architecture de plus dans `Arch`, avec ou sans couches denses, éteinte dans `ARCH` : le binaire qui joue n'en porte rien. Le SIMD reste dans le module d'ADR-0039.

## Fait quand

- [x] un test confronte la liste des menaces à une énumération naïve, et ses indices à une bijection
- [x] un test confronte la dérivation au recalcul sur des parties entières, roques, prises en passant et promotions compris, et l'AVX2 au calcul scalaire
- [x] aucun réseau ne peut faire déborder la somme, et la raison est dans le code
- [x] le banc à 53 301 nœuds, et le binaire sans menaces au même temps qu'avant
- [x] le temps par nœud d'un réseau à menaces à 256 et 384 unités, contre × 1,21 et × 1,38 du prototype : × 1,26 et × 1,39 (J-2026-12-27-U)
