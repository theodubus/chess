<!-- socle: couche=backlog zone=publique -->
# B-0172 — La fin de tour laisse redemander à l'humain un défaut du socle déjà reçu : elle refuse une branche à supprimer que l'origine n'a plus, mais pas un défaut dont l'issue est arrivée

> statut : fait · origine : J-2026-12-28-E · pour : socle · lu : backlog@4a26ce7d · ref : ce commit

**Ce que le projet faisait** : l'humain avait envoyé l'issue d'un défaut du socle. L'agent a fini deux tours, dans deux sessions de suite, par un `Pour toi :` qui lui demandait encore de l'envoyer. Il recopiait une ligne écrite à la main au chantier actif, avant l'envoi.

**Ce que le socle savait** : l'état et `socle defects` le disaient, chacun en un appel :

```text
défauts du socle déjà reçus : B-NNNN (<l'issue>) — ne plus les donner à l'humain, ni lui demander s'il les a envoyés
```

**Attendu** : le contrôle de fin de tour refuse ce message, comme il refuse déjà une branche à supprimer que l'origine n'a plus (« il n'a rien à supprimer. Retire-les de « Pour toi » »). C'est la même faute, un geste déjà fait et redemandé, et la branche a été arrêtée quand le défaut est passé.

**Ce qui s'est passé** : le hook n'a rien dit, aux deux tours. L'humain a dû le relever lui-même, deux fois.

**Une cause en amont** : à une reprise, l'état s'imprime au démarrage sur la tête d'avant la passation. Une fois la session placée sur la branche de la passation, aucune étape de la garde ne demande de le relancer ; ce qu'il dit de neuf, un défaut reçu compris, n'est donc lu de personne.

**Pistes** : juger les identifiants de `Pour toi :` contre les défauts reçus, par la fonction qui sert déjà à l'état ; et ajouter « relancer `socle state` » aux étapes de la reprise, après le placement.

Vu avec le socle 0.6.0.

## Satisfait quand

- [x] l'humain a envoyé l'issue
