<!-- socle: couche=backlog zone=publique -->
# T-0122 — Reporter la sonde d'allocation de C24 sur la base du jour, la rejouer, et recaler les échéances douces si leurs probabilités ont bougé

> statut : fait · origine : J-2026-12-23-Y · besoin : B-0152 · lu : backlog@eeb1c8a0 · ref : ce commit

`tools/attic/c24-sonde-allocation.patch` ne s'applique plus depuis C41
(6 oct.) : l'extension singulière porte sur l'appel récursif du coup cherché,
et deux contextes tombent. La reporter sur `main`, puis la rejouer au protocole
du 24 sept. : soixante parties à `8+0,08`, une recherche prolongée jusqu'à six
budgets avant chaque coup, sur une copie de la table. Elle rend le temps jeté
par les itérations interrompues, 18,7 % alors, et les probabilités par classe.
**L'attendu et la règle du recalage s'écrivent avant.** Sa première case sert
aussi B-0122.

## Fait quand

- [x] la sonde reportée à l'attic, `main` au nœud près sans elle, sa ligne du registre à jour
- [x] le temps jeté et les probabilités par classe au journal, contre l'attendu (J-2026-12-23-AJ)
- [x] `SOFT_PERMILLE` recalé et mesuré à `8+0,08`, ou la raison de ne pas y toucher : recalé, il ne gagne rien hors de l'échantillon (J-2026-12-23-AJ)
