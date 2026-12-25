<!-- socle: couche=backlog zone=publique -->
# B-0103 — Faire jouer le moteur sur Lichess sous un compte BOT au nom neutre, depuis la machine de Théo

> statut : ouvert · origine : J-2026-12-10-J · priorité : basse · lu : backlog@9bc86121 · réserve : priorité basse, demandée par Théo le 10 déc. : un test en conditions réelles, sans effet sur la force mesurée ; en pause depuis le 15 déc. à sa demande, non terminé, les PGN plus tard (J-2026-12-15-D) ; déclencheur : la reprise que Théo demandera · trié : L-0084

Théo, 10 déc. : tester le moteur sur Lichess, sans son vrai nom pour
l'instant, pour ne pas se faire remarquer. Ce n'est pas une mesure de
force (« Ce qui compte comme preuve » : adversaires variés, classement
sans lien avec la CCRL, F-0011 reste la référence), mais un test en
conditions réelles : un autre pilote UCI, la latence du réseau, des
cadences variées, des positions de parties humaines.

**Ce qui est lu** (wiki et README de lichess-bot, 10 déc.) : un compte
neuf, qui n'a joué aucune partie ; un jeton de portée `bot:play` ; le
passage en compte BOT, irréversible ; lichess-bot, Python 3.11 ou plus,
qui lance le binaire en UCI sur la machine, allumée pendant les parties.
**Ce qui ne l'est pas** : les conditions de Lichess (nom et profil d'un
compte BOT, compte personnel plus compte BOT), lichess.org n'étant pas
joignable depuis le conteneur ; elles se lisent avant d'ouvrir le
compte.

**Ce que le moteur n'a pas** (sa couche UCI, 10 déc.) : de marge de
latence (ses options : Hash, Ponder, Threads, EvalFile), d'où un risque
de perte au temps en bullet, sauf si lichess-bot en porte une ; ni
`UCI_Chess960` : n'accepter que les échecs standard. Une option de marge
à zéro par défaut ne change pas l'arbre.

**La discrétion** : le dépôt est public. Rien ne tourne sur un runner
de GitHub, dont le workflow et les journaux seraient publics, et le nom
du compte ne s'écrit nulle part dans le dépôt ; la configuration vit sur
la machine de Théo. Le compte et le jeton sont à lui (`pour : humain`
pour ces gestes) ; l'agent prépare la configuration.

**Le 15 déc.** (J-2026-12-15-A) : le moteur joue sous un compte BOT au
nom neutre, depuis la machine de Théo ; la marge de latence est portée
par lichess-bot (`move_overhead`), et la pendule en blitz avec
incrément est partie à B-0131. Les conditions de Lichess, lues par
Théo, sont résumées au journal après l'ouverture du compte, depuis la
spécification de l'API, lichess.org refusant les lectures automatiques
(J-2026-12-15-D). Puis **en pause** à la demande de Théo : les PGN et
les journaux de lichess-bot plus tard.

## Satisfait quand

- [x] les conditions de Lichess sur les comptes BOT sont lues et résumées au journal avant l'ouverture du compte
- [x] le moteur a joué des parties sur Lichess sous un compte BOT dont le nom n'apparaît pas dans le dépôt, depuis la machine de Théo
- [ ] ce qu'elles ont montré (pertes au temps, fautes de protocole, plantages) est au journal, et chaque défaut trouvé a son besoin
