<!-- socle: couche=backlog zone=publique -->
# B-0095 — Chaque adversaire construit par classes.yml va aussi vite que son binaire officiel pour Linux

> statut : fait · origine : J-2026-12-02-L · lu : backlog@6500f181 · ref : J-2026-12-04-C

`.github/workflows/classes.yml` construit chaque adversaire classé par la
CCRL depuis le source, au tag que la CCRL a noté. Rien ne vérifie qu'il
va aussi vite que le binaire que la CCRL a fait jouer : une construction
privée des instructions vectorielles de son auteur (une cible de
compilation par défaut, un réseau non embarqué, des options de
construction oubliées) le ralentirait sans rien faire planter. Dix pour
cent de vitesse valent de l'ordre de dix Elo ; une construction privée
de ses instructions vectorielles, plusieurs dizaines (Théo,
J-2026-12-02-L) : l'adversaire jouerait plus faible que sa note, et
notre estimation serait gonflée d'autant.

Le contrôle : quand l'auteur publie un binaire officiel pour Linux, le
nôtre et le sien, sur le même runner, au même banc (nœuds par seconde
sur les mêmes positions), et le nôtre ne doit pas être plus lent, à la
dispersion du banc près. Coût : quelques minutes de runner par
adversaire.

## Satisfait quand

- [x] pour chaque adversaire de `classes.yml` dont l'auteur publie un binaire pour Linux, notre construction et ce binaire sont comparés sur le même runner, au même banc, et l'écart est écrit
- [x] un adversaire plus lent que son binaire officiel au-delà de la dispersion est construit autrement, ou joue le binaire officiel, avant la série suivante
