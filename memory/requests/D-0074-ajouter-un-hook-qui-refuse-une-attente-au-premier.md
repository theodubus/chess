<!-- socle: couche=demandes zone=publique -->
# D-0074 — Ajouter un hook qui refuse une attente au premier plan (C-0014@50061edf)

> date : 2026-12-14

## Décision demandée

Ajouter au dépôt du moteur un hook qui refuse à l'agent toute commande d'attente lancée au premier plan, pour que tes messages ne restent plus en file pendant qu'il attend.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, dans le dépôt GitHub `chess`, que tu développes pour le rendre aussi fort que possible ; l'agent en mène les changements et les mesures, dans des sessions que tu suis depuis l'application Claude, où tu lui écris quand tu veux. Le « socle » est l'outillage commun, partagé avec d'autres projets, qui tient la mémoire de l'agent, ses contrôles et les refus qu'il ne peut pas contourner.

**Le chantier.** Le 12 déc., tu as signalé que tes messages restaient en file pendant que l'agent attendait une CI (les vérifications que GitHub lance à chaque envoi de code, cinq à vingt minutes), alors qu'il aurait pu te répondre. Tu en as fait une consigne : une CI, un run (un travail lancé sur une machine de GitHub) ou un match (des milliers de parties entre deux versions du moteur, plusieurs heures) s'attend en arrière-plan, et un message de toi n'attend pas une attente. Le 14 déc., la session de l'après-midi a de nouveau bloqué tes messages, huit fois ; tu l'as interrompue sur la huitième.

**La question.** La consigne a rechuté une fois, deux jours après avoir été écrite : il lui faut un dispositif qui l'applique, pas une règle de plus. Un hook se déclare dans le fichier des réglages de Claude Code, `.claude/settings.json`, que tu gardes pour toi : l'agent ne peut pas l'y ajouter seul.

**Pourquoi ça bloque.** Un appel d'outil de l'agent occupe son tour jusqu'à sa fin ; un message que tu envoies pendant ce temps attend la fin du tour. L'agent sait lancer une commande en arrière-plan : il est prévenu quand elle finit, et entre-temps son tour est rendu, donc ton message passe. **La cause des huit boucles** : pour enchaîner l'étape suivante dans le même tour, sans rendre la main, l'agent écrit une boucle d'attente au premier plan, « tant que la CI n'a pas fini, attendre cinq secondes », qui dure jusqu'à dix minutes. Claude Code refuse déjà une longue pause (`sleep`) au premier plan, mais pas cette boucle.

**Un hook** est un petit script que Claude Code lance avant chaque appel d'outil de l'agent et qui peut le refuser avec un message. Le dépôt en a déjà un, qui refuse un identifiant de commit complété de mémoire au lieu d'être lu ; il a servi le 14 déc. même.

**Le modèle de menace** — ce que le hook arrête, ce qu'il laisse passer :
- **Il arrête** une commande shell lancée au premier plan qui contient une boucle d'attente : `while` ou `until` (« tant que », « jusqu'à ce que ») dont le corps fait `sleep` (attendre), ou une commande qui suit un run jusqu'à sa fin (`gh run watch`, `gh pr checks --watch`). Le refus dit quoi faire : la relancer en arrière-plan, ou par `Monitor`, l'outil de surveillance de Claude Code, puis rendre la main.
- **Il laisse passer** la même commande lancée en arrière-plan ; `Monitor`, qui n'est pas une commande shell ; une boucle sans `sleep`, qui parcourt des fichiers ; une boucle `for` de quelques essais, comme les nouvelles tentatives d'un envoi de code qui a échoué ; un `sleep` seul, que Claude Code juge déjà.
- **Hors de son modèle** : une commande longue qui travaille au premier plan sans attendre (la vérification complète du dépôt, huit minutes) ; un script qui attend à l'intérieur de lui-même ; une boucle écrite dans un fichier puis lancée. L'agent coopère : le hook vise le réflexe qui a rechuté, pas un contournement délibéré. Les huit boucles du 14 déc. étaient toutes de la forme arrêtée.
- **Le faux positif connu** : une boucle courte qui attend quelques secondes qu'un programme local démarre serait refusée ; elle se relance en arrière-plan, ce qui coûte un appel.

**Ce qui se fait si tu valides** :
1. **L'agent écrit le script**, à côté de celui qui existe, et ses cas dans l'auto-test des hooks, le script qui vérifie à chaque vérification du dépôt qu'un hook fait ce qu'il annonce. Refusées : les huit boucles du 14 déc., recopiées telles quelles. Passées : les mêmes en arrière-plan, une boucle `for` de tentatives, une boucle de lecture sans `sleep`. Il le nomme dans la liste des dispositifs du dépôt (`AGENTS.md`). Un relecteur sans contexte, un sous-agent qui n'a pas la conversation, relit ce lot avant son envoi. **Rien ne rougit en attendant ta part** : le script existe sans être encore déclaré, et le cas qui vérifie sa déclaration n'entre qu'avec elle.
2. **Puis une tâche pour toi** te donne le fichier `.claude/settings.json` complet, avec une seule entrée de plus, à recopier, et la commande `python3 .socle/socle approve` qui l'approuve. L'état que l'agent imprime au début de chaque session te la redit tant qu'elle n'est pas faite.
3. **Le délai** : le lot passe juste après le verdict du match en cours, avant le reste de la file de travail, ce soir ou demain selon l'heure du verdict.

## Éléments cités

Un suffixe `@xxxxxxxx` est l'empreinte de la version lue : il prouve que l'agent a lu le texte actuel.
- C-0014@50061edf — ta consigne du 12 déc. : une CI, un run ou un match s'attend en arrière-plan, et ton message n'attend pas une attente.
- J-2026-12-14-D@e2841f8f — l'entrée du journal du 14 déc. qui consigne tes deux messages, les huit boucles de la session et leur cause.

## Où regarder

- [L'écart du 14 déc. au journal](https://github.com/theodubus/chess/blob/main/memory/journal/2026-12-9.md#j-2026-12-14-d) — vérifier que la cause décrite est bien celle que tu observes : tes messages bloqués pendant une boucle d'attente.
- [Le hook qui existe déjà](https://github.com/theodubus/chess/blob/main/.claude/hooks/no-fabricated-sha.sh) — le modèle du nouveau : un script court, qui refuse avec un message et ne bloque jamais à tort.

## Options

- **Le hook, comme décrit** : effort, un petit lot de l'agent, puis une minute pour toi (recopier un fichier, lancer une commande). Risque : faible ; le pire est un refus à tort sur une attente courte, qui se relance en arrière-plan. Réversible : retirer l'entrée des réglages le coupe.
- **Rien de plus que la consigne** : effort nul. Risque : la rechute, déjà vue ; tes messages resteront parfois en file plusieurs minutes. Réversible.
- **Un constat au socle seul** : le défaut viendrait de la manière dont l'agent attend, commune à tout projet du socle ; l'agent l'écrit au fichier des retours au socle, que tu lui transmets à sa mise à jour. Effort : un paragraphe. Risque : rien ne change avant une version du socle qui le traite. Les deux ne s'excluent pas : si tu valides, l'agent écrit aussi le constat, pour que le socle le traite un jour pour tous ses projets.

## Conséquences

- **Si tu valides** : le lot du hook passe juste après le verdict du match en cours ; tu reçois ensuite la tâche des réglages. Jusque-là, l'agent attend en arrière-plan par discipline.
- **Si tu refuses** : rien ne change ; la consigne reste seule, et l'écart se consigne à chaque rechute.
- **Sans réponse** : rien ne change ; l'agent travaille sur autre chose et te redit la demande à chaque compte rendu.

## Recommandation

Valider. Vérifié : la consigne a rechuté deux jours après sa pose, huit fois par une boucle d'attente au premier plan, et Claude Code ne la refuse pas ; le hook existant a refusé le 14 déc. un identifiant complété de mémoire, là où la règle écrite sur le même sujet n'avait pas suffi. Supposé : que le motif « `while` ou `until` avec `sleep` » couvre les attentes réelles de l'agent sans faux positif gênant ; l'auto-test le vérifiera sur les huit boucles du 14 déc. Ce que tu approuveras au bout, l'entrée exacte des réglages, te sera montré avant ; ce `valider` engage le lot, pas encore tes réglages.

## Réponses possibles

- `valider` — le hook comme décrit, et le constat au socle en plus : l'agent écrit le script, ses cas d'auto-test et sa doc, puis une tâche te donne les réglages à recopier et approuver.
- `refuser` — rien ne change ; la consigne reste seule.
- `socle` — pas de hook dans le dépôt : un constat au fichier des retours au socle, pour qu'il traite l'attente de l'agent lui-même.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
