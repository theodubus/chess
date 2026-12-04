<!-- socle: couche=demandes zone=publique -->
# D-0060 — Changer la troisième assertion de le_seuil_de_mat_est_une_borne_stricte : un score de table de finales, entre MATE_THRESHOLD et les mats, s'annonce en centièmes et non en mat

> date : 2026-12-04

## Décision demandée

Autoriser, dans le test `le_seuil_de_mat_est_une_borne_stricte` de
`engine/src/search.rs`, que `Score::from_internal(MATE_THRESHOLD + 1)`
rende `Score::Cp(MATE_THRESHOLD + 1)` au lieu de `Score::Mate(_)` —
`MATE_THRESHOLD` valant 29 000 : qu'un score interne de 29 001 s'annonce
en centièmes de pion, et non plus en mat.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, que Théo veut le
plus fort possible ; il parle le protocole UCI aux interfaces et aux
arbitres de match, et se mesure contre des moteurs classés par la CCRL.

**Le chantier.** Le 1er décembre 2026, Théo a décidé de tester le
« sondage » des tables de finales Syzygy — la lecture, pendant la
recherche, de fichiers qui donnent le résultat exact de toute position à
cinq pièces ou moins — « quand c'est pertinent » ; elle l'est depuis que
`classes.yml`, notre banc de matchs contre les moteurs classés, donne ces
tables aux adversaires qui savent les lire, comme le fait la CCRL. La
spécification est écrite ce 4 décembre, dans une décision de l'agent
(ADR-0047) : la bibliothèque `shakmaty-syzygy`, puis cinq tâches — les
tables des tests et le pont vers la bibliothèque, le sondage dans la
recherche, la chaîne des tables dans `match.yml` (nos matchs contre
nous-mêmes), la mesure du mécanisme, et un match du même moteur avec et
sans tables. Rien n'est encore codé.

**La question.** Un résultat lu dans les tables doit entrer dans la
recherche comme un score. La spécification le place entre les évaluations
et les mats, une zone que le moteur annonce aujourd'hui « mat », et un
test l'affirme. Changer l'annonce change une valeur attendue de ce test,
ce que la politique d'autonomie du dépôt (`.socle/policy.toml`, point 2)
réserve à Théo ; en ajouter une est libre.

**Le détail.** En interne, une évaluation est bornée à 28 999 centièmes
de pion ; un mat à `p` demi-coups vaut 30 000 − `p`, et comme la recherche
ne descend pas au-delà de 128 demi-coups, un mat qu'elle trouve vaut au
moins 29 872. Entre 29 001 et 29 871, il n'y a aujourd'hui que des mats
plus lointains, recollés par la table de transposition (la mémoire des
positions déjà cherchées), jamais comptés. La spécification y met le
gain de table : 29 871 − `p`, où `p` est le nombre de demi-coups entre la
position cherchée et celle où la table a été lue. Tout le code qui traite déjà un score au-delà de
29 000 comme un résultat forcé s'y applique alors sans changement — sa
mise en mémoire, sa méfiance après un coup passé pour l'essai (le « coup
nul »), l'arrêt de l'approfondissement. Mais `Score::from_internal`, qui
traduit le score en ce que le moteur écrit (`score cp N` ou
`score mate N`), écrit « mat » pour tout ce qui dépasse 29 000 : une table
lue à 3 demi-coups, 29 868, s'afficherait « mat en 66 » (30 000 − 29 868 =
132 demi-coups), un mat qui n'existe pas. Le code changera pour n'écrire
« mat » qu'au-delà de 29 871, et des centièmes en deçà : ce gain-là
s'affichera `score cp 29868`, soit +298,68 pions ; une perte de table, de
même en négatif (−298,68). L'arbitre de nos matchs déclare une partie
perdue quand les deux moteurs s'accordent sur 600 centièmes ou plus : un
gain de table y compte comme un mat aujourd'hui.

Le test protège, dit son commentaire, qu'à 29 000 exactement le score
reste en centièmes, sans quoi une position ordinaire s'annoncerait mat en
500 coups. Ses deux premières assertions, à 29 000 et −29 000, ne changent
pas ; seule la troisième, qui affirme un mat à 29 001, change. La tâche
ajoutera deux assertions : 29 871 s'annonce en centièmes, 29 872 en mat.
Si le match final refuse les tables, le commit mesuré, révoqué dès sa
fusion par la règle du projet, reste révoqué, et l'assertion d'origine
avec lui.

Une autre voie, abaisser la borne des évaluations pour faire de la place
sous 29 000, est écartée : elle change plusieurs valeurs attendues des
tests du réseau de neurones qui évalue, et demanderait sa propre demande.

## Éléments cités

- ADR-0047@60cc8394 — la décision de l'agent qui spécifie le sondage des tables, dont la plage de leurs scores (point 4).
- B-0058@43b34979 — le besoin « sonder les tables de finale Syzygy », que Théo a décidé de tester, avec sa spécification et ses tâches.
- D-0050@97e52cef — la décision de Théo du 1er décembre 2026 qui remonte ce besoin.
- J-2026-12-04-I@144ffa25 — l'entrée du journal qui dit ce qui a été lu du moteur et des bibliothèques pour la spécification.

## Où regarder

- [Le test, `engine/src/search.rs`](https://github.com/theodubus/chess/blob/deb7322a26294f85e6299391ad1b3fe897fb4d0f/engine/src/search.rs#L6066-L6083) : ses trois assertions et leur commentaire ; seule la troisième change.
- [La traduction, `Score::from_internal`](https://github.com/theodubus/chess/blob/deb7322a26294f85e6299391ad1b3fe897fb4d0f/engine/src/search.rs#L371-L386) : le seuil qu'elle emploie.
- [ADR-0047](https://github.com/theodubus/chess/blob/deb7322a26294f85e6299391ad1b3fe897fb4d0f/memory/decisions/ADR-0047-le-sondage-syzygy-shakmaty-syzygy-sans-mmap-wdl-da.md), point 4 : la plage retenue, et pourquoi les autres sont écartées.

## Options

- **Valider** : une assertion change, deux s'ajoutent. Effort : aucun hors
  de la tâche. Risque : un mat recollé au-delà de 128 demi-coups
  s'affichera en centièmes (vers +298 pions) au lieu d'un mat lointain ;
  ces mats n'ont jamais été comptés, et l'avantage reste décisif à
  l'écran comme pour l'arbitre. Réversible : défaire le commit.
- **Refuser, et loger les scores de table sous 29 000**, parmi les
  évaluations : aucun test ne change, mais ils échappent aux gardes des
  résultats forcés — un gain de table trouvé après un coup nul remonterait
  tel quel, la faute que le projet interdit pour les mats — et il faudra
  des gardes de plus. Effort : récrire le point 4 et plus de code ; risque
  plus haut ; réversible.

## Conséquences

- **Si Théo valide** : l'agent consigne sa réponse ; la tâche du sondage
  dans la recherche fait ce seul changement à ce test, dans une prochaine
  session.
- **S'il refuse** : l'agent récrit le point 4 d'ADR-0047 selon l'option
  « refuser », et la tâche part sans toucher au test.
- **Sans réponse** : la première tâche (les tables des tests et le pont
  vers la bibliothèque) avance ; celle de la recherche attend.

## Recommandation

Valider. **Vérifié**, au source le 4 décembre : les gardes qui
s'appliqueraient au gain de table (le coup nul qui rend la borne,
l'aspiration, les élagages, l'arrêt de l'approfondissement, la mise en
mémoire relative au demi-coup) testent toutes « au-delà de 29 000 » ; les
autres tests de `Score::from_internal` (0, −45, les mats en 1 et 2, et
29 000) ne changent pas. **Supposé** : qu'aucun autre test ne tombe une
fois le code écrit — un autre reviendrait en demande — et que les tables
rapportent quelque chose, ce que le match mesurera.

## Réponses possibles

- `valider` — la troisième assertion de `le_seuil_de_mat_est_une_borne_stricte` change comme écrit ; la tâche de la recherche part.
- `refuser` — l'assertion reste ; l'agent loge les scores de table sous 29 000 et récrit ADR-0047.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
