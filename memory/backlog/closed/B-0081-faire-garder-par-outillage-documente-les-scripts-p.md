<!-- socle: couche=backlog zone=publique -->
# B-0081 — Faire garder par outillage_documente les scripts Python de tools/

> statut : fait · origine : J-2026-11-24-J · priorité : basse · lu : backlog@a129a103 · réserve : un garde-fou de documentation de priorité basse, sans script Python oublié vu en usage ; déclencheur : le lot de T-0090 (B-0132), le prochain qui écrit sous `tools/` · trié : L-0056 · ref : J-2026-12-22-BD

`engine/tests/outillage_documente.rs` exige que chaque dispositif soit
nommé, avec son extension, dans une doc. Il énumère les fichiers par
répertoire et par extension, mais pour `tools/` il ne cherche que les
`.sh` : les scripts Python y échappent. Le contrôle `docs.outillage` du
socle ne les voit pas non plus, `tools/` n'étant pas dans `[tooling]
paths` des garde-fous.

La relecture de B-0079 l'a montré : sur le commit du retrait, remettre
le script retiré sans aucune doc laisse tous les contrôles au vert. Le
seul script Python de `tools/` qui reste, `tools/candidat-reseau.py`,
est documenté (`tools/README.md` et le skill `embarquer-un-reseau`) mais
rien ne le garde : sa doc pourrait disparaître sans qu'un contrôle le
voie.

Ajouter `.py` aux extensions de `tools` dans `dispositifs()`, et
`candidat-reseau.py` aux attendus de
`le_controle_voit_les_dispositifs_quil_doit_voir`. Les deux durcissent le
garde-fou, sans changer de valeur attendue. Vérifier d'abord quels `.py`
le parcours ramasserait : les scripts d'une rustine de l'attic, extraits
dans l'arbre, ne doivent pas y entrer.

## Satisfait quand

- [x] `dispositifs()` voit les `.py` de `tools/`, et un test qui retire la doc de `tools/candidat-reseau.py` échoue, puis repasse avec elle

## Modèle de menace

Écrit le 22 déc. 2026, après le code et non avant. **Ce que le contrôle
arrête** : un script Python posé à la racine de `tools/` sans une ligne de
documentation, ou dont la documentation disparaît. **Ce qu'il laisse passer** :
un script d'un sous-dossier, une documentation qui le nomme sans le décrire, et
un script que seuls une entrée ouverte du backlog ou le chantier actif nomment :
seules les entrées closes ont cessé de compter comme documentation.
