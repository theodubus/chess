<!-- socle: couche=demandes zone=publique -->
# D-0044 — Approuver la mise à jour du socle du 30 nov. 2026 au soir : ses 10 fichiers protégés

> date : 2026-11-30

## Décision demandée

Approuver les 10 fichiers protégés que pose la mise à jour du socle lancée
le 30 nov. 2026 au soir sur ton prompt, tels que listés ci-dessous avec
leur empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour plusieurs fois depuis, la dernière le 30 nov. dans
l'après-midi, pour la fusion par `gh api`.

**Le chantier.** Le 30 nov. au soir, après la livraison des nouveaux
adversaires du banc de force (la pull request 341, fusionnée), tu as
donné un prompt de mise à jour du socle depuis son dépôt public ;
l'installeur a recopié le moteur du socle et son verrou, sans rien
migrer d'autre. La relève de la série contre Stockfish bridé à 3190
attend cette mise à jour.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou) ne changent qu'avec ton approbation : celle-ci les
couvre tous, et la pull request les montre avant ta réponse.

Trois notes de version sont nouvelles, toutes « À faire : rien » :
2026-11-30-b (sans manifeste reconnu, l'installeur ne compte plus les
fichiers du moteur copié pour deviner le langage ; chess a son
`Cargo.toml`, rien n'y change), 2026-11-30-c (le lecteur de tests lit en
entier un test JavaScript aux paramètres déstructurés ; l'interface de
chess, déclarée tierce, n'est jugée par aucun contrôle, et aucun de ses
tests n'était toléré ni réécrit pour cela) et 2026-11-30-d (un adaptateur
adapté se remplace sur une demande validée qui cite son empreinte ; celui
de chess reste tel quel).

Les 10 fichiers : 9 du moteur, sous le dossier du moteur du socle,
l'installeur, le lecteur de tests, le cliquet des contrôles, l'auto-test,
les messages anglais, l'aide et les notes de version en deux langues ; et
le verrou du moteur. La politique, l'adaptateur, les garde-fous (section
de l'adoption comprise), la CI du socle, les skills posés dans le projet
et la section du socle d'`AGENTS.md` ne changent pas.

## Éléments cités

- .socle/engine.lock sha256:1501d3c9defe10a6
- .socle/engine/socle/CHANGES.en.md sha256:5199a3e20e6e51ea
- .socle/engine/socle/CHANGES.md sha256:571230ac55355589
- .socle/engine/socle/HELP.en.md sha256:aa4f4fc51819e61d
- .socle/engine/socle/HELP.md sha256:9a2b25b483aaadc2
- .socle/engine/socle/checks_ratchet.py sha256:b28537b03f38025c
- .socle/engine/socle/installer.py sha256:2e2e023491dc0a65
- .socle/engine/socle/messages_en.py sha256:b24c37717d3bc30a
- .socle/engine/socle/selftest.py sha256:235647e4bcd386f2
- .socle/engine/socle/tests_reader.py sha256:76bf4cd9dff54d15

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  les notes 2026-11-30-b, 2026-11-30-c et 2026-11-30-d, les seules
  nouvelles depuis la mise à jour de l'après-midi.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier, surtout celui de l'installeur
  (`installer.py`) et du lecteur de tests (`tests_reader.py`).

## Options

- **Valider** : les 10 fichiers sont approuvés, la CI du socle les admet,
  et tu fusionnes la pull request quand tu veux. Effort nul ; risque,
  celui d'une version du socle que tu as publiée ; réversible par une
  autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur de l'après-midi du 30 nov. Réversible, la branche restant à
  relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et tu
la fusionnes. Si tu refuses : la pull request se ferme sans fusion.
Sans réponse : la pull request reste ouverte, et sa CI rouge sur ces
fichiers.

## Recommandation

Valider. Vérifié : les empreintes sont celles que `socle check` calcule
sur les fichiers posés par l'installeur, depuis la dernière version
publiée du dépôt public du socle, clonée le 30 nov. au soir ; la
politique, l'adaptateur et les garde-fous sont inchangés, `git diff` vide
sur chacun après l'installeur. Supposé : que cette version du socle est
celle que tu voulais publier.

## Réponses possibles

- `valider` — les 10 fichiers sont approuvés ; tu fusionnes la pull request.
- `refuser` — la mise à jour ne se fusionne pas ; la pull request se ferme.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
