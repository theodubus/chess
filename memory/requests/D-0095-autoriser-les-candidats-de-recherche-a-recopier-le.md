<!-- socle: couche=demandes zone=publique -->
# D-0095 — Autoriser les candidats de recherche à recopier le nombre de nœuds de larbre_de_recherche_ne_bouge_pas_en_silence

> date : 2026-12-21

## Décision demandée

Autoriser chaque candidat qui change l'arbre de recherche à changer une seule valeur attendue, le nombre de nœuds `NOEUDS` du test `larbre_de_recherche_ne_bouge_pas_en_silence`, dans son commit, le temps de son match ; sa révocation le remet, et un gagnant le garde.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI ; l'agent cherche le meilleur Elo possible et mesure chaque changement avant de le faire entrer, par un match entre deux commits.

**Le chantier.** L'écran de B-0108, fait aujourd'hui, mesure la table de transposition dans la quiescence : la quiescence (la recherche des captures au bout de l'arbre) y lit et y écrit la mémoire où la recherche range ce qu'elle a calculé. Sur 5 104 positions de soixante parties, l'arbre de recherche rétrécit de 14 % à profondeur égale. Le candidat est écrit et ses tests passent ; il reste à le commiter, le révoquer aussitôt, et lancer son match.

**La question.** Le candidat change l'arbre, donc le nombre de nœuds du banc (six positions fixes cherchées à profondeur fixe, dont le compte sert d'empreinte de l'arbre). Un test fige ce nombre, et en changer la valeur demande ton accord : le 19 décembre, tu l'as donné pour les seuls deux candidats de B-0124. Sans accord, ce candidat ne peut pas être commité, et chaque candidat suivant qui change l'arbre reviendra te le demander.

Le détail : le candidat fait passer le banc de 41 380 à 33 018 nœuds à la profondeur 6, et de 87 283 à 72 896 à la 7. Toute la suite rapide ne fait tomber que les deux tests de référence du banc ; le second lit le nombre de la profondeur 7 dans `AGENTS.md` et `README.md`, et se corrige par la documentation, sans accord. Le test garde son rôle : un changement d'arbre qui n'est pas voulu le fait encore tomber, puisque chaque candidat recopie le nombre qu'il mesure, et que ce nombre est confronté à l'arbre de son écran, position par position.

## Éléments cités

- B-0108@584024bc — le besoin : mesurer la table de transposition dans la quiescence.
- T-0093@fea7306b — la tâche de son écran, close aujourd'hui, dont sort le candidat.
- B-0124@f6528aff — le besoin qui mesure deux changements de la table, dont les candidats ont reçu ton accord du 19 décembre.
- D-0088@aa34d49f — ta validation du 19 décembre, pour les deux candidats de B-0124 seulement, de la même valeur.

## Où regarder

- [engine/tests/bench_reference.rs](https://github.com/theodubus/chess/blob/c7c1d57a84d3c60c2f990e5792af7ce3b26f8fc5/engine/tests/bench_reference.rs) : vérifier que `larbre_de_recherche_ne_bouge_pas_en_silence` ne fait que comparer `NOEUDS` au banc, et dit de le recopier sur un changement délibéré.

## Options

- **`valider`, pour tous les candidats** : chaque candidat qui change l'arbre recopie son nombre de nœuds dans son commit ; sa révocation remet le nombre en vigueur ; un gagnant garde le sien. Effort nul pour toi ; risque faible, le nombre de chaque candidat étant confronté à l'arbre mesuré par son écran ; réversible par une demande neuve.
- **`b0108`, pour ce seul candidat** : la même chose, pour le candidat de B-0108 seulement ; chaque candidat suivant redemande.

## Conséquences

Si tu valides, le candidat de B-0108 est commité, révoqué et mis en match dans le tour qui suit ta réponse, puis chaque candidat suivant sans t'attendre. Avec `b0108`, ce candidat seul. Si tu refuses, B-0108 reste sans match, son candidat à l'attic. Sans réponse, de même ; l'agent travaille sur autre chose.

## Recommandation

`valider`. Vérifié : sous ce candidat, la suite rapide ne fait tomber que les deux tests de référence du banc ; le candidat rend, au rejeu à la profondeur 10, l'arbre de sa variante d'écran au nœud près sur les 5 104 positions. Supposé : la suite complète en release (le critère d'acceptation, les tests ignorés) ne fait tomber aucune autre valeur attendue ; l'agent le vérifie avant de commiter, et une autre valeur demanderait une demande neuve.

## Réponses possibles

- `valider` — tout candidat qui change l'arbre peut changer `NOEUDS` dans `larbre_de_recherche_ne_bouge_pas_en_silence`, à son propre compte, le temps de son match ; un gagnant le garde.
- `b0108` — le seul candidat de B-0108 le peut.
- `refuser` — le candidat de B-0108 reste à l'attic, sans match.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
