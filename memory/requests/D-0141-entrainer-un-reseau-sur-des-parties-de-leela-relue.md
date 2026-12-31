<!-- socle: couche=demandes zone=publique -->
# D-0141 — Entraîner un réseau sur des parties de Leela relues dont les fichiers ne déclarent aucune licence

> date : 2026-12-31

## Décision demandée

Dire si ta prochaine séance de carte peut se servir de parties de Leela publiées sur Hugging Face sans licence écrite.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Le moteur juge une position avec un réseau de neurones que ta carte graphique entraîne, jusqu'ici sur les parties qu'il joue contre lui-même. La prochaine séance doit essayer d'y mêler des parties de Leela, l'autre grand moteur libre à réseau, avant l'entraînement long : tu as fixé cet ordre fin décembre. Le 29 septembre, tu avais accepté les données de Leela, « ok pour license », sur des fichiers dont la licence était écrite : l'ODbL, qui permet de s'en servir en citant la source.

**La question.** Les fichiers visés aujourd'hui sont d'autres fichiers. Ce sont les mêmes sortes de parties, dont les notes ont été refaites par un réseau de Leela plus fort, et l'un des mainteneurs de Stockfish les a mises en ligne. La commande que tu as lancée ce matin dit que ces deux jeux ne déclarent aucune licence et n'ont pas de fiche de présentation.

**Ce que ça veut dire.** Rien n'est interdit noir sur blanc, rien n'est permis non plus. Les parties d'origine sont sous ODbL, qui demande que ce qu'on en tire et qu'on publie garde la même licence : ces fichiers devraient donc l'avoir aussi, mais leur auteur ne l'a pas écrit. Le wiki de l'entraîneur de Stockfish les recommande à qui veut entraîner un réseau.

**Pourquoi ces fichiers-là.** Ceux qu'on a déjà, de 2021, ont fait perdre des points quand on a fini un réseau dessus (−11,42 et −2,45 Elo). Les notes refaites par ce réseau plus fort sont celles qui ont fait gagner un moteur comparable, Alexandria.

**Ce que tu publierais.** Le réseau entraîné, dans ton dépôt public, avec la mention de Leela Chess Zero et de ceux qui ont préparé les fichiers. Jamais les fichiers eux-mêmes.

## Éléments cités

- ADR-0030@65596e0a — ta décision du 29 septembre d'admettre les données de Leela Chess Zero, avec la mention d'attribution
- T-0208@f0427294 — la tâche ouverte qui prépare la séance du mélange avec les parties de Leela
- J-2026-12-31-O@b47105f7 — la réponse de la commande que tu as lancée ce matin, et ce que j'ai cherché ensuite sans le trouver

## Où regarder

- [Le premier jeu](https://huggingface.co/datasets/vondele/linrock_relabel_1) et [le second](https://huggingface.co/datasets/vondele/linrock_relabel_2) : vérifier, si tu veux, qu'aucune licence n'apparaît sur la page ; ma session ne peut pas les ouvrir.

## Options

- **`valider`** : la séance se fait sur un de ces fichiers, et le réseau qui en sort porte la mention. Effort : un téléchargement de 7 à 18 Go. Risque faible, pas nul : l'auteur pourrait déclarer plus tard une licence plus stricte. Réversible : retirer le réseau du dépôt et revenir au précédent ; les heures de carte seraient perdues.
- **`refuser`** : la séance se fait sur le fichier de 2021 que tu as déjà, sous ODbL. Effort nul, aucun risque de licence, mais des notes plus anciennes et un gain moins probable. Réversible par une demande neuve.

## Conséquences

Si tu valides, je choisis le fichier et j'écris le script de la séance dès que le match en cours a dit la largeur du réseau. Si tu refuses, le même script part sur le fichier de 2021. Sans réponse, la séance attend et ta carte reste libre ; les matchs continuent.

## Recommandation

`valider`. **Vérifié** : les deux jeux ne déclarent rien ; le wiki de l'entraîneur de Stockfish les recommande ; les parties d'origine sont publiées sous ODbL. **Supposé** : que cette licence couvre aussi les fichiers refaits ; c'est ma lecture, de mémoire, pas un avis juridique. Si tu veux en avoir le cœur net, une question posée à l'auteur sur la page du jeu, onglet « Community », suffit.

## Réponses possibles

- `valider` — la séance peut se servir de ces fichiers, et le réseau porte la mention d'attribution
- `refuser` — ces fichiers ne servent pas, et la séance se fait sur celui de 2021
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
