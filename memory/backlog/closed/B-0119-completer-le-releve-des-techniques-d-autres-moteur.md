<!-- socle: couche=backlog zone=publique -->
# B-0119 — Compléter le relevé des techniques : d'autres moteurs de tête et la littérature

> statut : fait · origine : J-2026-12-14-L · lu : backlog@bf4e096f · ref : J-2026-12-14-P

Le relevé de T-0063 (J-2026-12-14-J) n'a lu qu'un moteur de tête,
Stockfish 19, et bullet pour l'entraînement ; B-0098 demandait aussi
« les moteurs de tête », au pluriel, et « la littérature », et a été clos
trop tôt (J-2026-12-14-L). Ce besoin complète le relevé, à la même
méthode : chaque technique lue dans son source à une version nommée,
confrontée au code, à l'attic et au journal, puis sa marge, son coût,
son rang.

**Ce qui reste à lire** : d'autres moteurs open source parmi les plus
forts de la liste CCRL, choisis à la tâche et nommés avec leur commit
(un en Rust au moins, proche de notre code) ; la recherche de Leela
Chess Zero, d'une autre famille ; la littérature — les articles qui
décrivent une technique, et les registres de tests publics (fishtest,
les instances OpenBench) où dorment les idées essayées ailleurs, gagnantes
ou non, sans jamais avoir été mesurées ici.

## Satisfait quand

- [x] le relevé complété : les moteurs et la littérature lus, chacun nommé à sa version, chaque technique neuve avec sa marge et son coût
- [x] les techniques neuves qui valent le coup au backlog à leur rang, les autres écartées avec leur raison
