<!-- socle: couche=demandes zone=publique -->
# D-0083 — Lever les consignes C-0013@f6ac3013 et C-0015@da31dc9b, que le socle couvre désormais par ses notes 2026-12-14-h, -i et -j

> date : 2026-12-16

## Décision demandée

Lever les deux consignes que chess tenait en attendant le socle, sur le
nom des sessions (C-0013@f6ac3013) et sur « Pour toi » et le compte rendu à la
session créatrice (C-0015@da31dc9b), le socle mis à jour le 16 déc. faisant
désormais lui-même ce qu'elles demandaient.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles, ses hooks et la passation d'une session
cloud à la suivante.

**Le chantier.** Le 12 déc., tu as demandé deux choses que le socle ne
faisait pas encore : renommer les sessions pour en voir l'ordre, le
statut et le sujet, sans archiver en attendant le socle (le format,
statut, heure de départ, dépôt, lot et sujet, choisi le même jour) ; et
que « Pour toi » ne porte que ce que tu dois faire ou décider, la
session créée par une passation ne rendant plus compte à sa créatrice.
Chess les tient depuis en consignes, et en avait fait des constats pour
le socle.

**La question.** La mise à jour du socle de ce matin les couvre, et tu
m'as demandé de te proposer leur levée dans ce cas : les garder ferait
tenir deux fois la même règle, à la main côté chess et par le socle.

Ce que font les notes, vérifié dans le moteur posé. 2026-12-14-h : le
nom se calcule (`socle session-title`), au format que tu avais choisi,
à l'heure de Paris que les garde-fous déclarent désormais ; la garde
d'une passation donne le nom ⏳ de la session à créer, et le skill de
reprise fait renommer la session dès son premier tour (2026-12-15-c) et
à la fin de chaque tour qui agit. 2026-12-14-i : la garde donne à la
session créée la consigne de ne pas rendre compte à sa créatrice.
2026-12-14-j : le skill de passation dit que la façon d'arrêter la
session programmée va sous « Ensuite », jamais sous « Pour toi ».
S'y ajoutent l'archivage des sessions finies d'une chaîne par la session
réveillée (2026-12-14-k) et le passage à ✅ des sessions finies du
projet à chaque reprise (2026-12-15-d) : C-0013@f6ac3013 disait « aucun
archivage en attendant le socle », et le socle archive désormais.

Ce qui n'est pas couvert : le contrôle de fin de tour ne confronte
toujours pas « Pour toi » à ce qui revient à l'humain (il ne juge que la
présence de la ligne). La règle reste écrite dans la section du socle
d'`AGENTS.md` (« ce qui revient à l'humain, décisions en attente et
actions à faire ») ; la consigne ne faisait que la redire.

## Éléments cités

- C-0013@f6ac3013 — la consigne du 12 déc. : renommer les sessions (ordre, statut, sujet), aucun archivage en attendant le socle.
- C-0015@da31dc9b — la consigne du 12 déc. : « Pour toi » ne porte que ce que tu dois faire ou décider ; une session ne rend pas compte à sa créatrice.
- D-0068@1e1c2866 — ton choix du 12 déc. du format du nom et de ses quatre statuts, que le socle reprend tel quel.
- `AGENTS.md`, la règle « Le nom d'une session » de la section Style, propre à chess, qui cite C-0013@f6ac3013.

## Où regarder

- [Les consignes de chess](https://github.com/theodubus/chess/blob/1821a0b82b2b68c90308f75a1435b6a83a259e99/memory/directives.md) :
  le texte exact de C-0013@f6ac3013 et de C-0015@da31dc9b, tes mots du 12 déc.
- [Les notes de version du socle posées dans chess](https://github.com/theodubus/chess/blob/1821a0b82b2b68c90308f75a1435b6a83a259e99/.socle/engine/socle/CHANGES.md) :
  2026-12-14-h, -i, -j et -k, 2026-12-15-c et -d, en tête du fichier ;
  vérifier qu'elles disent bien ce que tu attendais des consignes.
- [Les étapes de reprise du socle](https://github.com/theodubus/chess/blob/1821a0b82b2b68c90308f75a1435b6a83a259e99/.socle/engine/socle/templates/handoff-steps.md) :
  sous « chaine », l'archivage des sessions finies de la chaîne, que
  C-0013@f6ac3013 retenait.

## Options

- **Lever les deux** : C-0013@f6ac3013 et C-0015@da31dc9b passent levées ; la règle « Le
  nom d'une session » d'`AGENTS.md` se réduit à un renvoi au socle, sans
  la phrase sur l'archivage. Effort faible, un commit ; risque, une
  différence entre le socle et ce que tu voulais, qui se verrait aux
  prochains noms de sessions ; réversible par une consigne nouvelle.
- **Les garder** : rien ne change ; chess redit à la main ce que le
  socle fait déjà, et « aucun archivage » contredit l'étape d'archivage
  que le socle donne à chaque reprise programmée.

## Conséquences

Si tu valides : les deux consignes sont levées, la règle d'`AGENTS.md`
réduite, et la session suivante archive les sessions finies de sa
chaîne, comme le socle le dit. Si tu refuses : les deux consignes
restent ; l'archivage du socle se saute, C-0013@f6ac3013 l'interdisant. Sans
réponse : comme un refus, tant que la demande attend.

## Recommandation

Lever les deux. Vérifié : le moteur posé ce matin calcule le nom au
format de ton choix du 12 déc. (essai à 10 h 55, pour cette session :
« ▶️ 16/12 10h40 · chess · », puis le lot en cours et le sujet), la
garde donne la consigne de ne pas rendre compte, et le skill de
passation range l'arrêt sous « Ensuite ». Supposé : que l'archivage par
le socle te convient, ce que ta demande d'archiver les sessions
terminées, le 12 déc., laisse penser.

## Réponses possibles

- `valider` — les deux consignes sont levées, la règle d'`AGENTS.md` réduite à un renvoi au socle.
- `refuser` — les deux consignes restent en vigueur, l'archivage du socle sauté.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
