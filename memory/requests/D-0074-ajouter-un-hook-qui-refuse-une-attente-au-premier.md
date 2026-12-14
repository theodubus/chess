<!-- socle: couche=demandes zone=publique -->
# D-0074 — Ajouter un hook qui refuse une attente au premier plan (C-0014@50061edf)

> date : 2026-12-14

## Décision demandée

Ajouter à chess un hook qui refuse à l'agent toute commande d'attente lancée au premier plan, pour que tes messages ne restent plus en file pendant qu'il attend une CI, un run ou un match.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust que tu développes pour le rendre aussi fort que possible ; l'agent en mène les changements et les mesures, dans des sessions que tu suis depuis l'application Claude, où tu lui écris quand tu veux.

**Le chantier.** Le 12 déc., tu as signalé que tes messages restaient en file pendant que l'agent attendait une CI, alors qu'il aurait pu te répondre. Tu en as fait une consigne : une CI, un run ou un match s'attend en arrière-plan, et un message de toi n'attend pas une attente. Le 14 déc., la session de 15 h 05 l'a enfreinte sept fois, et tu l'as interrompue sur la septième.

**La question.** Une règle écrite a déjà rechuté une fois ; il lui faut un dispositif qui l'applique. Un hook se déclare dans les réglages de Claude Code, que tu gardes pour toi : l'agent ne peut pas l'ajouter seul.

**Ce qui bloque, concrètement.** Un appel d'outil de l'agent occupe son tour jusqu'à sa fin ; un message que tu envoies pendant ce temps attend la fin du tour. L'agent sait lancer une commande en arrière-plan : il est prévenu à sa fin, et entre-temps son tour est rendu, donc ton message passe. Mais pour enchaîner l'étape suivante sans rendre la main, il écrit une boucle d'attente au premier plan, du genre « tant que la CI n'a pas fini, attendre cinq secondes », qui dure jusqu'à dix minutes. Claude Code refuse déjà une longue pause au premier plan, pas cette boucle.

**Un hook** est un petit script que Claude Code lance avant chaque appel d'outil et qui peut le refuser avec un message ; chess en a déjà un, qui refuse un identifiant de commit inventé, et il a servi le jour même.

**Le modèle de menace** — ce que le hook arrête, ce qu'il laisse passer :
- **Il arrête** une commande shell lancée au premier plan qui contient une boucle d'attente : `while` ou `until` dont le corps fait `sleep`, ou une commande qui suit un run jusqu'à sa fin (`gh run watch`, `gh pr checks --watch`). Le refus dit quoi faire : la relancer en arrière-plan, ou par l'outil de surveillance de Claude Code, puis rendre la main.
- **Il laisse passer** la même commande lancée en arrière-plan ; l'outil de surveillance, qui n'est pas une commande shell ; une boucle sans `sleep` (parcourir des fichiers) ; une boucle `for` de quelques essais, comme les reprises d'un push ; un `sleep` seul, que Claude Code juge déjà.
- **Hors de son modèle** : un script qui attend à l'intérieur (les outils de mesure du dépôt), ou une boucle écrite dans un fichier puis lancée. L'agent coopère ; le hook vise le réflexe, pas un contournement délibéré.
- **Le faux positif connu** : une boucle courte qui attend quelques secondes un serveur local serait refusée ; elle se relance en arrière-plan, ce qui coûte un appel.

**Ce qui se fait si tu valides**, dans un lot relu par un relecteur sans contexte :
1. l'agent écrit le script du hook, à côté de celui qui existe, et ses cas dans l'auto-test des hooks (`tools/verify-hooks.sh`) : refusées, les boucles de cette session, recopiées telles quelles ; passées, les mêmes en arrière-plan, une boucle `for` de reprises, une boucle de lecture sans `sleep` ; le dispositif nommé dans `AGENTS.md`, « Les dispositifs de chess » ;
2. une tâche pour toi te donne le fichier des réglages complet, une seule entrée ajoutée, à recopier, et la commande qui l'approuve ; l'auto-test des hooks échoue tant que l'entrée manque, ce qui empêche l'oubli de passer inaperçu.

## Éléments cités

- C-0014@50061edf — ta consigne du 12 déc. : une CI, un run ou un match s'attend en arrière-plan, et ton message n'attend pas une attente.
- J-2026-12-14-D@0f417cc8 — l'entrée du journal du 14 déc. qui consigne tes deux messages, les sept boucles de la session et leur cause.
- T-0061@0e78ff86 — la tâche qui te donne les branches de réseaux à supprimer, avec le lien de la page des branches que tu as demandé.

## Où regarder

- [L'écart du 14 déc. au journal](https://github.com/theodubus/chess/blob/main/memory/journal/2026-12-9.md#j-2026-12-14-d) — vérifier que la cause décrite est bien celle que tu observes : tes messages bloqués pendant une boucle d'attente.
- [Le hook qui existe déjà](https://github.com/theodubus/chess/blob/main/.claude/hooks/no-fabricated-sha.sh) — le modèle du nouveau : un script court, qui refuse avec un message et ne bloque jamais à tort.

## Options

- **Le hook, comme décrit** : effort, un petit lot de l'agent (un script, une dizaine de cas d'auto-test, une ligne de doc), puis une minute pour toi (recopier un fichier, l'approuver). Risque : faible ; le pire est un refus à tort sur une attente courte, qui se relance en arrière-plan. Réversible : retirer l'entrée des réglages le coupe.
- **Rien de plus que la consigne** : effort nul. Risque : la rechute, déjà vue deux fois ; tes messages resteront parfois en file plusieurs minutes. Réversible.
- **Un constat au socle** plutôt qu'un hook de chess : le défaut viendrait de la manière dont l'agent attend, commune à tout projet du socle. Effort : un paragraphe au fichier des constats, et l'attente d'une version du socle. Risque : rien ne change d'ici là.

## Conséquences

- **Si tu valides** : le lot s'ouvre au backlog et passe à son rang ; tu reçois ensuite la tâche du fichier des réglages. Jusque-là, l'agent attend en arrière-plan par discipline.
- **Si tu refuses** : rien ne change ; la consigne reste seule, et l'écart se consigne à chaque rechute.
- **Sans réponse** : rien ne change ; l'agent travaille sur autre chose et le redit à chaque récap.

## Recommandation

Valider. Vérifié : la consigne a rechuté (le 12 et le 14 déc.), chaque fois par une boucle d'attente au premier plan, et Claude Code ne la refuse pas. Le hook existant a refusé, le 14 déc., un identifiant inventé : un dispositif de ce genre agit là où la règle seule a échoué. Supposé : que le motif `while` ou `until` avec `sleep` couvre les attentes réelles de l'agent sans faux positif gênant ; l'auto-test le vérifiera sur les boucles de cette session.

## Réponses possibles

- `valider` — le hook comme décrit : l'agent écrit le script, ses cas d'auto-test et sa doc, puis une tâche te donne les réglages à recopier et approuver.
- `refuser` — rien ne change ; la consigne reste seule.
- `socle` — pas de hook dans chess : un constat au fichier des retours du socle, pour qu'il traite l'attente de l'agent lui-même.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
