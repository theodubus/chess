<!-- socle: couche=demandes zone=publique -->
# D-0092 — Approuver les deux entrées de la revue de cap que Théo a déclarées dans l'adaptateur

> date : 2026-12-21

## Décision demandée

Approuver le fichier protégé `.socle/adapter.toml` tel que tu l'as
commité le 21 déc. 2026 à 15 h 48 (`07a71f7`), avec son empreinte
ci-dessous, pour que la CI du socle l'admette et que l'agent le fusionne.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, mis à jour ce 21 déc.
avec la revue de cap.

**Le chantier.** La revue de cap fait juger par un relecteur sans
contexte si l'effort va vers le but du projet. Tu as demandé le 21 déc.
vers 15 h 12 que l'agent te propose une ou deux entrées propres à chess
pour son dossier, tirées des mesures déjà faites, et que la revue
attende que tu les aies déclarées. Tu les as déclarées telles que
proposées, sur une branche que GitHub a ouverte pour toi.

**La question.** L'adaptateur est un fichier protégé : la CI du socle
refuse tout changement qui n'est pas couvert par une demande validée
citant son empreinte nouvelle, quel que soit l'auteur du commit. Cette
demande est celle-là.

Le changement ajoute dix lignes en fin de fichier, deux tables
`[[direction_review.inputs]]` : la force absolue, le réseau qui joue et
l'étalon des plis en Elo, lus dans la mémoire canonique ; et les vingt
derniers verdicts mesurés, lus dans les titres du journal. Rien d'autre
ne change : les étapes de vérification restent les mêmes. Lancé sur ta
branche, `socle direction` imprime les deux entrées dans la section
« Les entrées propres au projet », sans entrée mal formée ni commande en
échec.

## Éléments cités

- `.socle/adapter.toml` sha256:f4e0188371f377b3
- `07a71f7` — ton commit, qui ajoute les deux entrées à l'adaptateur.
- B-0143@8c84febb — la première revue de cap, qui attend ces entrées puis ta validation.

## Où regarder

- [Ton commit](https://github.com/theodubus/chess/commit/07a71f7) : les
  dix lignes ajoutées, le seul changement de l'adaptateur.
- [B-0143](https://github.com/theodubus/chess/blob/e9b58739ebe1771ad10f51d471918f928529d5f0/memory/backlog/B-0143-tenir-la-premiere-revue-de-cap-de-chess-due-depuis.md) :
  ce que la revue attend encore.

## Options

- **Valider** : l'adaptateur est approuvé à cette empreinte, l'agent
  fusionne sa pull request, qui porte ton commit, à CI verte. Effort
  nul ; risque faible, deux commandes qui ne font que lire ; réversible
  en retirant les deux tables.
- **Refuser** : ton commit ne passe pas sur `main`, et la revue de cap
  n'a que le dossier générique du socle. Réversible.

## Conséquences

Si tu valides : les entrées sont sur `main` à la fusion, et B-0143 n'attend
plus que ta validation de la revue elle-même. Si tu refuses : rien ne
change sur `main`. Sans réponse : la pull request reste rouge sur
`protege.fichiers`, et la revue de cap attend.

## Recommandation

Valider. Vérifié : les deux commandes se lisent sans erreur par le
lecteur TOML de Python et tournent à la racine en 3 191 et 3 509
octets, sous la borne de 4 000 ; `socle direction` les imprime sur ta
branche ; ton commit ne touche que l'adaptateur. Supposé : que la
seconde, une heuristique sur les titres du journal, reste lisible à
mesure que le journal grandit.

## Réponses possibles

- `valider` — l'adaptateur est approuvé à cette empreinte ; l'agent fusionne sa pull request à CI verte.
- `refuser` — ton commit ne passe pas sur `main`.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
