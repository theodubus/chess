<!-- socle: couche=backlog zone=publique -->
# T-0034 — classes.yml mesure la vitesse de notre construction d'un adversaire contre les binaires Linux que son auteur publie à son tag

> statut : fait · origine : J-2026-12-03-J · besoin : B-0095 · lu : backlog@3122acc7 · ref : ce commit

Un commit : `.github/workflows/classes.yml` gagne une entrée `vitesse`,
coupée par défaut. Le job construit l'adversaire comme pour une série,
lit depuis le runner la publication de GitHub du tag que la CCRL a noté,
télécharge chaque binaire pour Linux x86-64 qu'elle porte, et le mesure
contre notre construction sur le même runner : les mêmes positions,
chacune cherchée le même temps par les deux, en paires alternées, aux
nœuds par seconde que chaque moteur annonce. Le résumé rend, par binaire
officiel, son nom, son empreinte, s'il tourne sur le runner, et le
rapport de vitesse de notre construction au sien avec sa dispersion ;
un témoin, notre construction contre elle-même, donne la dispersion du
banc. Sans binaire Linux publié, le résumé le dit et le job réussit.
Aucune partie ne se joue (J-2026-12-03-J).

## Fait quand

- [x] un run `vitesse` d'un adversaire qui publie un binaire Linux rend, pour chacun, son nom, son empreinte et le rapport de vitesse avec sa dispersion, constaté sur le run
- [x] un run `vitesse` d'un adversaire sans binaire Linux publié le dit et réussit, constaté sur le run
- [x] le témoin, notre construction contre elle-même, rend un rapport dont la dispersion contient 1, constaté sur un run
- [x] `tools/README.md`, « Situer le moteur », dit l'entrée et ce qu'elle rend
