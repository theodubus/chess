<!-- socle: couche=backlog zone=publique -->
# B-0017 — Jouer la première campagne SPSA sur le réseau embarqué

> statut : ouvert · origine : D-0004 · après : B-0013 · lu : backlog@c7f77d74

SPSA règle ensemble les marges de la recherche par paires de moteurs
perturbés. Son outillage est prêt depuis le 14 oct. 2026
(`.github/workflows/spsa.yml`, `tools/spsa/n19.txt`) et n'a joué qu'un
essai de chaîne. Il attendait un réseau « stabilisé » ; il se joue dès le
réseau de la séance embarqué, sur les runners pendant que la carte
entraîne : hypothèse de l'agent validée par Théo le 12 nov. 2026 (D-0004), notée « supposée ». Les réglages de la phase 4 laissés à leur plateau
(le bonus aux nœuds de coupure, le poids de la correction, la mémoire de
l'historique) y entrent ; le bonus aux nœuds de coupure, deux plis
entiers, s'y exprime en fraction de pli ou reste aux matchs, sans quoi sa
perturbation d'une unité vaudrait la moitié de sa valeur (plus bas, « Les
règles de la campagne »).

Jamais mesurés : son coût en parties, et ce qu'un réglage garde d'un
réseau au suivant. Cette campagne les mesure. Ce que fait l'outillage, et
pourquoi des réglages à la compilation : `tools/README.md`, « Régler par
SPSA » ; les règles de la campagne, ci-dessous, y étaient jusqu'au
24 nov. 2026 (J-2026-11-24-C). Le commentaire de `reglage!` (`engine/src/search.rs`) nomme encore
le pilote d'après son ancien nom en Python, devenu `tools/src/bin/spsa.rs` : à corriger
avec la campagne.

## Les règles de la campagne

- **Des grandeurs à plage large** : SPSA perturbe chaque paramètre de
  ± c, et un entier de petite plage — un seuil de profondeur de 3 à 8,
  un bonus de deux plis — ne se perturbe que d'une unité, 20 à 50 % d'un
  coup, où le bruit et l'arrondi dominent. `LMP_BASE`, de 2 à 14, en est
  la limite dans la première passe ; une grandeur plus étroite s'y
  exprime en fraction, comme la LMR en centièmes de pli, ou reste aux
  matchs. `NETWORK_MARGIN_PERCENT` reste figé : il multiplie l'aspiration
  et l'élagage delta, qui se règlent eux-mêmes.
- **La cadence du réglage est celle de la mesure**, `8+0,08` : un réglage
  appartient à sa cadence comme un verdict.
- **Le budget s'écrit avant** : jamais mesuré ici ; les moteurs amateurs
  publient de l'ordre de 20 000 à 80 000 parties pour une dizaine de
  paramètres, à cadence courte (de mémoire) ; ce qu'un job tient à `8+0,08`
  est dans F-0016.
- **Le verdict reste un match** : le `θ` final est un candidat comme un
  autre, mesuré par `match.yml` contre `main`, son critère écrit avant
  (skills `lancer-un-match` et `rendre-un-verdict`) ; ses réglages passent
  par l'entrée `reglages_candidat`, sur le commit de `main` lui-même, et
  non par un commit révoqué (ADR-0043, depuis le 2 déc. 2026). SPSA
  prédit bien sur son propre bruit, et rien d'autre.

## La règle de reprise à chaque réseau embarqué

Écrite le 3 déc. 2026 d'après la première campagne (J-2026-12-02-Z) et
son verdict (J-2026-12-03-B) : **+10,15 ± 1,75 Elo à `8+0,08` pour ~121
heures de runner** — 60,6 pour la campagne (32 000 parties, 7 h 38 de
bout en bout, 6 h 20 sans le runner perdu), ~60 pour le match (douze
jobs de 2 800 parties, ~5 h de bout en bout). Ce qu'un réglage garde
d'un réseau au suivant reste inconnu : c'est la deuxième campagne qui le
mesure.

- **Quand** : à chaque réseau embarqué, une fois sa fusion faite et son
  facteur des marges sondé (F-0008), avant tout autre réglage de
  recherche mesuré sur lui. Le skill `embarquer-un-reseau` l'ouvre au
  backlog, un besoin par réseau.
- **Sa forme** : celle de la première, pour que les deux se comparent —
  les treize paramètres de `tools/spsa/n19.txt`, partis des défauts du
  moment, leurs plages et leurs perturbations de fin inchangées, sauf
  une plage dont le départ tient à moins d'une perturbation d'une borne,
  qui se réexamine avant de lancer (`SINGULAR_MARGIN`, à 5 pour un
  plancher de 3 et un `c_fin` de 2) ; les mêmes hyperparamètres ;
  16 000 paires à `8+0,08`, une chaîne de huit manches de dix jobs. La
  règle de fin, l'attendu et le budget s'écrivent avant, comme en
  J-2026-12-02-I.
- **Son verdict** : le `θ` par `reglages_candidat` (ADR-0043), douze
  jobs de 2 800 parties à `8+0,08`, contre `main` ; le critère de
  J-2026-12-02-AA. Gagnant, il entre dans les défauts par une demande
  sur les tests qui les figent, comme le premier ; sinon, les défauts
  restent et F-0010 porte la borne.
- **Ce qu'elle mesure en plus** : le déplacement de chaque paramètre
  depuis son départ, en `c_fin`, comparé à celui de la première ; il dit
  ce qu'un réglage garde d'un réseau au suivant.
- **Quand s'arrêter de la reprendre par défaut** : si une campagne ne
  déplace aucun paramètre au-delà de son `c_fin` et que son match ne
  démontre rien, la suivante se décide avant de se lancer, son coût
  contre ce que d'autres chantiers achètent du même temps de runner,
  au lieu de suivre le réseau d'office.
- **Le plafond de seize jobs du compte** (D-0004) : la campagne prend
  dix jobs pendant ~7 h, son match douze pendant ~5 h ; une génération
  de données ou une série de force qui court en même temps se place
  autour.

## Satisfait quand

- [x] la liste des paramètres et leurs plages sont écrites avant de lancer
- [x] la campagne est jouée, son coût en parties et en heures de runner relevé
- [x] le réglage final est mesuré en match contre `main`, comme un candidat, et son verdict écrit
- [x] la règle de reprise à chaque réseau embarqué est écrite d'après ce coût
