<!-- socle: couche=backlog zone=publique -->
# L-0015 — Préparer et lancer la première campagne SPSA, et remesurer le cache des recalculs pendant qu'elle tourne

> statut : fait · origine : J-2026-12-02-H · après : L-0014, T-0027, T-0028, T-0029 · lu : backlog@1ea9543b · utilisation-début : 53 %, 47 % · ref : J-2026-12-02-R · utilisation-fin : 24 %, 55 %

Le premier lot de JA-0003, validé par Théo (D-0052) : la campagne SPSA
préparée, ses paramètres, plages, cadence et budget écrits avant
(T-0027), puis lancée sur les runners (T-0028) ; pendant qu'elle tourne,
le cache des recalculs remesuré au rejeu (T-0029). T-0027 et T-0028
touchent l'état de `.github/workflows/spsa.yml` et le commentaire de
`reglage!` ; T-0029 touche `engine/src/nnue.rs` par sa rustine. La
relève de la campagne et le match de son réglage viendront dans un lot
suivant, la campagne jouée.

## Revues

### Passe 1 — 2026-12-02

Commits : 0fbd673..fa42760

- Ouvre : rien

### Passe 2 — 2026-12-02

Commits : 4ed9063a..77f33dc2

- Ouvre : rien
