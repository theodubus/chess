<!-- socle: couche=decisions zone=publique -->
# ADR-0046 — Stockfish 19 joue son binaire officiel sur sa tranche de Haswell, sous un masque de CPUID, et un job où il ne la prend pas refuse de jouer

> statut : acceptée · date : 2026-12-04 · ref : ADR-0044@6c919a92, ADR-0045@f3513bcc, J-2026-12-04-B@b7c362fc, T-0035@46306afe, B-0095@b5dbcab9 · lu : decisions@c4866889

## Contexte

Sur un runner, sur sa tranche de Haswell (`x86-64-bmi2`, sous le masque
de `tools/masque-haswell.c`), le binaire officiel de Stockfish 19 va
1,3 % plus vite que notre construction, au-delà de la dispersion du
témoin (J-2026-12-04-B) : ADR-0044, point 4, veut qu'il joue ce binaire.

Mais ce binaire est universel : il choisit sa tranche au démarrage, par
CPUID. Sans masque, il prend `x86-64-avx512icl` sur les runners à
AVX-512, 25 % plus rapide, et jouerait au-dessus de sa note. Les modèles
de runner vus : le Xeon 6975P-C masque CPUID ; l'EPYC 7763, sans AVX-512
ni AVX-VNNI, prend `bmi2` de lui-même (au source de `sf_19`, relu en
J-2026-12-04-B) ; les EPYC 9V74 et 9V45 et le Xeon Platinum 8573C ont
l'AVX-512 et ne masquent pas. Le masque lui-même peut manquer sans bruit
— une bibliothèque nommée sans chemin n'est pas chargée, et le binaire
tourne sans elle (J-2026-12-04-B).

## Décision

1. **Stockfish 19 joue `stockfish-linux-x86-64-universal`** de la
   publication `sf_19`, épinglé par son empreinte, derrière un lanceur
   qui le charge sous `tools/masque-haswell.c` quand le runner masque
   CPUID, et tel quel sinon. Comme adversaire, en étalonnage et dans
   l'entrée `vitesse`.
2. **Avant de jouer, le job demande sa tranche au moteur tel que
   l'arbitre le lancera** — la commande `compiler`, par le lanceur — et
   **échoue sur toute autre réponse que `x86-64-bmi2`**, avant les tables
   et la partie. Un job tombé sur un runner à AVX-512 qui ne masque pas
   se relance.

## Modèle de menace

**Ce que le refus arrête** : Stockfish 19 qui jouerait une autre tranche
que celle du Haswell — l'AVX-512 d'un runner qui ne masque pas, un
masque que le noyau refuse (le lanceur sort alors en 97, la tranche ne
se lit pas), une bibliothèque qui ne se charge pas, un hyperviseur qui
accepterait le masque sans piéger `cpuid`, ou une tranche inférieure ;
un binaire republié sous le même nom (l'empreinte).

**Ce qu'il laisse passer** : les fonctions de la glibc, choisies avant
que le masque se pose (AVX-512 sur le runner, AVX2 sur un Haswell),
d'effet négligeable sur les nœuds par seconde ; les bits que le masque
laisse visibles (AVX10, GFNI, VAES, AMX), que le répartiteur de `sf_19`
ne lit pas ; un masque qui se perdrait après le démarrage, jamais vu, la
tranche étant choisie une fois ; l'écart de vitesse entre le runner et
la machine de la CCRL, que règle l'étalonnage de la cadence.

## Conséquences

- Un job de Stockfish 19 refuse en quelques minutes sur un runner sur
  trois environ (cinq sur quinze aux relevés de J-2026-12-03-S@1b2449e3 à
  J-2026-12-04-B) ; le relancer suffit.
- Une série de Stockfish 19 jouée avant, notre construction, ne se
  compare pas à une d'après sans le dire.
- Se défaire : reprendre la recette `profile-build ARCH=x86-64-bmi2` et
  retirer le contrôle de la tranche ; rien d'autre n'en dépend.
