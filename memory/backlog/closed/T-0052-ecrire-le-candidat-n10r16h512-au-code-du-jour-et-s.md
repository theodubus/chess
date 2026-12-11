<!-- socle: couche=backlog zone=publique -->
# T-0052 — Écrire le candidat N10r16h512 au code du jour et sonder son facteur des marges

> statut : fait · origine : J-2026-12-11-C · après : D-0065, D-0066 · besoin : B-0020 · lu : backlog@3e0276a5 · ref : ce commit

Le candidat de B-0020 (skill `embarquer-un-reseau`) : N10r16h512, relevé
en J-2026-12-11-C, au code du jour, `ARCH` à seize seaux et le réseau de
`reseaux/` embarqué, la confrontation à l'entraîneur recopiée dans
`le_reseau_embarque_evalue_comme_son_entraineur` depuis sa `.sortie.txt`,
sur un commit révoqué aussitôt (skill `lancer-un-match`). Puis sa sonde des
marges (skill `sonder-les-marges`, `tools/attic/b8-sonde-marges.patch`) :
le facteur de 2,85 appartient à N10r10h512 (F-0008), et la sonde dit s'il
se mesure au facteur en place ou porte le sien.

## Fait quand

- [x] le candidat est sur un commit révoqué, son banc et sa confrontation à l'entraîneur passant la CI
- [x] le facteur des marges de N10r16h512 est sondé, et le facteur du candidat décidé au journal avant le match
