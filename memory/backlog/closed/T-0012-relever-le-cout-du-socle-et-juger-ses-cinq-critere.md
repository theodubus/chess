<!-- socle: couche=backlog zone=publique -->
# T-0012 — Relever le coût du socle et juger ses cinq critères sur la première séance qui mène un lot ordinaire, avant sa passation

> statut : fait · origine : J-2026-11-29-A · besoin : B-0086 · lu : backlog@abcd81a0 · ref : J-2026-11-29-E

**Elle accompagne un lot ordinaire, elle n'en est pas un** : la séance
mène d'abord son lot, puis fait le relevé avant sa passation. Le texte
de Théo, mot pour mot, de son prompt du 29 nov. 2026 :

> **Le relevé d'après, sur ta première séance de travail ordinaire**
>
> Ton relevé du 28 novembre a mesuré une séance qui menait un lot ordinaire de deux tâches : 120 appels d'outil, dont 44 que le socle a fait faire (37 %), et 3 refus. Ses constats ont donné les corrections que porte cette version. Je veux maintenant savoir si le socle est dans un état satisfaisant : sur une séance ordinaire, ce qu'il fait payer reste à la mesure de ce qu'il apporte. Le relevé se fait sur ta première séance de travail qui mène un lot ordinaire une fois cette mise à jour fusionnée, dans la séance même, avant sa passation : la transcription de la séance et le journal local des hooks, .git/socle/hooks.log, se perdent avec son conteneur. Nomme ce journal sans accents graves dans tes messages : git ne le suit pas, et le contrôle des liens refuserait son chemin.
>
> Pour que cette séance le sache, le besoin et la tâche de l'étape 6 recopient cette section jusqu'à sa fin.
>
> **Les mesures**
>
> Avant la passation, lance python3 .socle/socle consumption --session <id>, où <id> est le début du nom du fichier .jsonl de la séance, le plus récent du dossier des transcriptions que Claude Code tient pour ce projet, sous ~/.claude/projects/. Si la transcription de la séance du 28 novembre existe encore, lance aussi la commande sur elle, pour que la valeur d'avant se lise sur la même base ; sinon, dis-le.
>
> La commande compte les requêtes au modèle, pas les appels d'outil, et ne voit ni les réveils ni les skills. Qui compte quoi, sur la transcription de la séance, de son début ou de son dernier compactage à sa passation, comme le 28 novembre :
> - le total des appels d'outil : toi, à la main ;
> - les appels qui lancent une commande du socle : socle consumption, une ligne « commande socle <sous-commande> » par sous-commande dans sa table « Ce que le socle injecte » ; toi, à la main, leur partage entre les contrôles et le rangement d'une part, et ceux qui accompagnent un commit ou un push d'autre part (une commande qui lance aussi git commit ou git push) ;
> - les skills du socle chargés : toi, à la main ;
> - les réveils et les tâches programmées (send_later, create_trigger, update_trigger, delete_trigger, list_triggers, create_session) : toi, à la main ;
> - les corrections après un refus : toi, à la main, chacune rattachée au refus qu'elle suit ;
> - les refus : socle consumption, ses lignes « refus PreToolUse » et « refus Stop », et le journal local des hooks, chaque ligne dont le deuxième champ est Refus, classée par son quatrième champ.
>
> Un appel mixte compte entier, dans la nature du socle qu'il porte. Si la commande et tes comptes ne couvrent pas la même période, un compactage par exemple, dis-le.
>
> **Les appels du socle, un par un**
>
> Liste chaque appel que le socle a fait faire, dans l'ordre de la séance : les commandes du socle, les skills chargés, les réveils et les tâches programmées, les corrections après un refus. Pour chacun : sa commande ou son outil, ce qu'il a servi (ce que la séance en a tiré, ou rien), et si la séance aurait pu s'en passer, avec pourquoi. Le seuil du 28 novembre me convient s'il ne grossit pas, mais je veux voir ceux dont on pourrait se passer.
>
> **Les cinq critères**
>
> Pour chacun : la mesure qui le juge, sa valeur d'avant, sa valeur sur la séance, et ton verdict, tenu ou non.
>
> 1. Le budget : aucune session ne part sans de quoi finir son lot, aucune n'est coupée au milieu d'un lot, et le coût d'un lot se lit au journal. Sa mesure : l'utilisation des deux fenêtres au départ et à la clôture de chaque lot (socle start et socle close, avec --usage), l'heure de départ que socle handoff check a imprimée si la séance a été programmée, et la table « Fenêtres de cinq heures closes par un refus » de socle consumption. Avant : une session programmée « la minute qui suit », sans estimation écrite, partie à 68 % de la fenêtre de cinq heures et finie à 89 %, au seuil du rangement ; aucun coût de lot mesuré.
> 2. Le pilotage : la suite et « Pour toi » m'arrivent tels que le socle les calcule, lisibles sur un téléphone, sans que je les réclame. Sa mesure : dans chaque récap de la séance, la sortie de python3 .socle/socle roadmap --format markdown collée entière, et les lignes « Pour toi » et « Ensuite » ; ce que j'ai dû redemander. Avant : la feuille de route résumée à la main, ses étapes réduites à leurs comptes et à leurs identifiants.
> 3. Les refus : aucun refus à tort ne revient d'une séance à l'autre, et un refus fondé dit sa voie, qui coûte un appel au plus. Sa mesure : chaque refus, avec son contrôle, la commande ou le message refusé, fondé (une vraie faute, bien attrapée) ou à tort (rien de faux), et les appels qu'il a coûtés jusqu'à la voie qui passe ; le nombre de déclenchements de la séance (les lignes du journal local des hooks) et la part des refus. Avant : 2 refus pour 148 déclenchements au journal, puis un troisième au contrôle de fin de tour ; 1 à tort (PreToolUse, un heredoc python3 dont le texte citait l'exécutable du socle, contourné en deux appels) ; 4 appels de correction en tout.
> 4. Les garde-fous : aucun trou connu par où un commit d'agent passe sans ses contrôles. Sa mesure : pour chaque commit d'agent de la séance, les hooks que montre le journal local (pre-commit, ou prepare-commit-msg pour un git revert, cherry-pick ou merge, puis commit-msg), et ses trailers Socle-Hooks. Avant : un git revert passé sans le filtre de l'agent ni commit-msg.
> 5. Le coût fixe : la part des appels que le socle fait faire ne grossit pas. Sa mesure : les quatre natures du 28 novembre, leur compte et leur part du total des appels d'outil, sur la base que dit la liste de qui compte quoi, et à part les corrections après un refus. Avant : 37 %, 44 appels sur 120 (contrôles et rangement 21, autour d'un commit ou d'un push 12, skills chargés 3, réveils et tâches programmées 8) ; à part, 4 corrections après un refus.
>
> **Les constats**
>
> Un constat ne vient que rattaché au critère qu'il contredit, avec ce qui l'a montré et ce que tu me demandes. Ce qui t'a gêné sans contredire aucun critère, donne-le à part, sous « Hors critères », une ligne chacun : il ira à la réserve du socle, sans retarder la pause.
>
> Rends-moi le relevé dans le récap de cette séance, dans cet ordre : la séance mesurée (ses lots, ses tâches, ses échanges avec moi), les cinq critères, les appels du socle un par un, les constats ; puis clos la tâche et son besoin avec sa passation.

## Fait quand

- [x] les mesures sont prises comme le texte le dit, la séance du 28 nov. comprise ou son absence dite
- [x] les appels du socle sont listés un par un, et les cinq critères jugés
- [x] les constats, rattachés chacun à son critère, se rendent en prompt (C-0007@fdb8fcc5), le reste « Hors critères »
- [x] le relevé est rendu dans le récap, dans l'ordre demandé, et gardé au journal ; T-0012 et B-0086 clos avec la passation
