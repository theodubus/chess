<!-- socle: couche=demandes zone=publique -->
# D-0040 — Approuver la mise à jour du socle du 30 nov. 2026 : ses 11 fichiers protégés

> date : 2026-11-30

## Décision demandée

Approuver les 11 fichiers protégés que pose la mise à jour du socle lancée
le 30 nov. 2026 sur ton prompt, tels que listés ci-dessous avec leur
empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour plusieurs fois depuis, la dernière le 29 nov.

**Le chantier.** Le 30 nov., l'agent n'a pas pu fusionner sa propre pull
request : sa session n'avait plus l'outil du serveur GitHub, le seul que
le hook laissait fusionner, et `gh api` en `PUT` était refusé comme toute
action externe. Tu as fusionné toi-même en attendant un correctif, puis
publié une version du socle qui le porte, et donné le 30 nov. un prompt
de mise à jour ; l'installeur a recopié le moteur du socle et ses skills
depuis son dépôt public, sans rien migrer d'autre.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou) ne changent qu'avec ton approbation : celle-ci les
couvre tous, et la pull request les montre avant ta réponse.

Une seule note de version est nouvelle, 2026-11-30-a : sous une politique
qui permet à l'agent de fusionner, comme celle de chess, le hook laisse
passer `gh api -X PUT repos/<propriétaire>/<dépôt>/pulls/<n>/merge -f
sha=<tête>`, le dépôt de l'origine écrit en toutes lettres, un seul champ
`sha` égal au commit de tête, ce commit poussé par le clone. Elle ne
demande rien au projet.

Les 11 fichiers : 9 du moteur, sous le dossier du moteur du socle, dont
le hook de l'agent, l'auto-test, l'aide, les notes de version et le
gabarit du skill `socle-batch` en deux langues ; le skill `socle-batch`
posé dans le projet ; le verrou du moteur. La politique, l'adaptateur,
les garde-fous, la CI du socle et la section du socle d'`AGENTS.md` ne
changent pas.

## Éléments cités

- .claude/skills/socle-batch/SKILL.md sha256:e355c751c1050564
- .socle/engine.lock sha256:c26574b31a1259a7
- .socle/engine/socle/CHANGES.en.md sha256:22efc25209e9a580
- .socle/engine/socle/CHANGES.md sha256:668beaa309fa4555
- .socle/engine/socle/HELP.en.md sha256:e859b56b6acbc755
- .socle/engine/socle/HELP.md sha256:a808d44e93706e36
- .socle/engine/socle/hooks.py sha256:94b9aad0eca18705
- .socle/engine/socle/messages_en.py sha256:0aa78449ffca4fe3
- .socle/engine/socle/selftest.py sha256:c507b1ffa6c3a89e
- .socle/engine/socle/templates/skills/socle-batch/SKILL.en.md sha256:cd62277d43878b04
- .socle/engine/socle/templates/skills/socle-batch/SKILL.md sha256:e355c751c1050564

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  la note 2026-11-30-a, la seule nouvelle depuis le 29 nov.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier, surtout celui du hook
  (`hooks.py`) et du skill `socle-batch`, qui disent la fusion par
  `gh api`.

## Options

- **Valider** : les 11 fichiers sont approuvés, la CI du socle les admet,
  et tu fusionnes la pull request quand tu veux. Effort nul ; risque,
  celui d'une version du socle que tu as publiée ; réversible par une
  autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur du 29 nov., l'agent ne pouvant toujours pas fusionner sans
  l'outil du serveur GitHub. Réversible, la branche restant à relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et tu
la fusionnes. Si tu refuses : la pull request se ferme sans fusion.
Sans réponse : la pull request reste ouverte, et sa CI rouge sur ces
fichiers.

## Recommandation

Valider. Vérifié : les empreintes sont celles que `socle check` calcule
sur les fichiers posés par l'installeur, depuis la dernière version
publiée du dépôt public du socle, clonée le 30 nov. ; la politique,
l'adaptateur et les garde-fous sont inchangés, `git diff` vide sur
chacun après l'installeur. Supposé : que cette version du socle est
celle que tu voulais publier.

## Réponses possibles

- `valider` — les 11 fichiers sont approuvés ; tu fusionnes la pull request.
- `refuser` — la mise à jour ne se fusionne pas ; la pull request se ferme.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
