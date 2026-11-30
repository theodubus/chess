<!-- socle: couche=backlog zone=publique -->
# B-0068 — mettre-en-commun.sh refuse deux petits jobs au même vecteur

> statut : ouvert · origine : J-2026-11-18-BB · après : B-0044 · lu : backlog@e3439ba3

`tools/mettre-en-commun.sh` refuse deux matchs aux vecteurs pentanomiaux
égaux (code 3) : à plusieurs milliers de parties, deux matchs
indépendants ne rendent jamais cinq comptes égaux, et un vecteur répété
dit une graine répétée. Les jobs de `classes.yml` ne tiennent qu'une
dizaine de paires : deux jobs indépendants y tombent sur le même vecteur
environ une fois sur cinquante à cent, donc un refus dans plus d'un tiers
des mises en commun à dix jobs (relecture de B-0048). Le refus pousserait
alors à relancer des jobs de cinq heures pour rien.

Le garde-fou doit tenir où il a un sens, et céder où le hasard
l'explique : par exemple ne refuser que si la probabilité d'une telle
coïncidence, sous la multinomiale de l'ensemble, est négligeable, ou
vérifier les graines quand le journal les porte. Un correctif livre son
test dans `tools/mettre-en-commun-test.sh`, qui échoue sur le script
d'aujourd'hui.

## Modèle de menace

*Ce que le refus protège* : un intervalle mis en commun qui compterait deux
fois le même match, donc trop étroit de √2 au pire (deux matchs, l'un
doublé). *D'où vient le doublon* : d'une erreur de copie, de l'agent ou de
Théo — le même journal, ou le même vecteur, passé deux fois —, pas d'un
adversaire. **Une graine répétée ne le produit pas à la pendule** :
remesuré le 1er oct. 2026, une même ouverture rejouée ne rejoue pas sa
partie (J-2026-11-17-T) ; la prémisse du refus, « un vecteur répété *est*
une graine répétée », était fausse depuis, et le commentaire du script
comme `tools/README.md` le disaient encore.

*L'assouplissement* : deux vecteurs égaux passent quand le hasard
l'explique, sous la loi commune, à 1 % sur l'ensemble des paires de
matchs. *Ce qu'il laisse passer* : un vrai doublon de petits jobs, dont
l'effet est petit — un job de dix paires en trop sur dix, quelques pour
cent d'intervalle —, et seulement à la taille où l'égalité ne prouve rien.
*Ce qui le compense* : le même journal passé deux fois est refusé
toujours, par son contenu, et c'est le doublon le plus probable quand les
arguments sont des journaux. *Ce qui reste refusé* : deux grands matchs
égaux, où la coïncidence tombe à 2,6e-7 (C21).

## Satisfait quand

- [ ] deux jobs de dix paires au même vecteur, graines distinctes, se mettent en commun
- [ ] deux grands matchs identiques restent refusés, et le test le garde
