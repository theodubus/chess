<!-- socle: couche=demandes zone=publique -->
# D-0132 — Faire passer de 75 à 85 % de la semaine le seuil au-delà duquel une session programmée attend

> date : 2026-12-28

## Décision demandée

Approuver le changement que tu as écrit toi-même dans la politique du projet : une session programmée attend la remise à zéro du quota de la semaine au-delà de 85 % d'utilisation, au lieu de 75.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust. L'agent le mène de session en session : à la fin de l'une, il programme souvent la suivante, qui part seule et consomme ton quota Claude.

**Le chantier.** Avant de programmer une session, l'agent additionne ce qui est déjà utilisé de ta semaine et le coût estimé du travail suivant. Au-delà d'un seuil, le départ recule jusqu'à la remise à zéro de la semaine. Ce seuil vaut 75 %, la valeur d'origine de l'outil. Le 26 décembre, tu avais choisi d'attendre le 4 janvier pour le juger, parce que les quotas sont doublés jusque-là.

**La question.** Ce matin, 79 % de la semaine étaient utilisés, et le travail suivant en demandait 3 de plus : la session a été repoussée à 15 h 05. Tu as alors demandé 85 %, et tu as écrit les deux lignes sur une branche à toi. La politique est un fichier que toi seul peux changer. L'agent ne peut donc fusionner ta branche qu'avec ton accord sur son contenu exact, que désigne l'empreinte plus bas.

Le changement tient en deux lignes, ajoutées à la fin du fichier, et rien d'autre n'y bouge :

```toml
[handoff]
week_ceiling = 85
```

**Ce que ce seuil n'est pas** : un ordre de partir. Sous 85 %, l'agent ne programme une session tout de suite que si elle a un travail utile à faire. Tu l'as posé en consigne le 27 décembre, et redit aujourd'hui.

## Éléments cités

- `.socle/policy.toml` sha256:e5819255c786cac9
- D-0131@53a480b0 — ta décision de ce matin, mot pour mot : « Je veux modifier la politique pour passer à 85% »
- C-0031@8b5a0aab — ta consigne du 27 décembre : une session ne part que si elle est utile, jamais pour consommer le quota
- B-0166@73dcdeca — le rappel qui te repose la question de ce seuil après le 4 janvier, une fois finis les quotas doublés
- J-2026-12-26-AU@30deff31 — les mesures du 26 décembre : un lot de travail prend 1 à 3 points de la semaine, une longue session 4 à 6

## Où regarder

- [Ton commit](https://github.com/theodubus/chess/commit/4931b100c102ef97f6ae2b1b1211a6ea4177f78e) : vérifier que seules ces deux lignes s'ajoutent.

## Options

- **`valider`** : l'agent fusionne ta branche. Effort nul pour toi. Risque faible : il te reste au moins 15 % de la semaine pour tes propres usages au lieu de 25, un peu moins si un travail coûte plus que prévu. Réversible en changeant le nombre.
- **`refuser`** : le seuil reste à 75 %, et ta branche se supprime. Effort nul, réversible de même.

## Conséquences

Si tu valides, le nouveau seuil vaut pour chaque session programmée après la fusion ; celle de 15 h 05 garde son heure. Si tu refuses, rien ne change. Sans réponse, le seuil reste à 75 %, et ta branche attend.

## Recommandation

`valider`. **Vérifié** : ta branche ne change que ces deux lignes, et l'outil accepte un nombre de plus de 0 à 100. **Supposé** : que 85 % te conviendra encore après le 4 janvier. Le même travail prendra alors environ deux fois plus de points, et la question te sera reposée avec les chiffres du moment.

## Réponses possibles

- `valider` — ta branche est fusionnée, et le seuil passe à 85 %
- `refuser` — le seuil reste à 75 %, et ta branche part
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
