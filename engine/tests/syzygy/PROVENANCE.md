# Les tables de finales des tests

Les dix tables Syzygy à trois pièces — KPvK, KNvK, KBvK, KRvK, KQvK, en
WDL (`.rtbw`) et en DTZ (`.rtbz`), 25 824 octets en tout —, que sondent
les tests de `engine/src/syzygy.rs` (ADR-0047, point 7).

- **D'où** : le miroir de lichess que lit `.github/workflows/classes.yml`,
  `https://tablebase.lichess.ovh/tables/standard/`, dossiers `3-4-5-wdl/`
  et `3-4-5-dtz/` ; téléchargées le 4 déc. 2026 vers 8 h, heure de Paris.
- **Vérifiées** : les seize derniers octets de chaque fichier, la somme
  que l'auteur des tables y écrit, sont ceux des listes de `syzygy1/tb`
  au commit `0bb8aee` (`checksums/wdl345.txt` et `checksums/dtz345.txt`),
  recopiées telles quelles dans `sommes.txt`. Ce sont celles que
  `classes.yml` confronte, par `tbcheck`, aux tables qu'il donne aux
  moteurs. Le test `les_tables_des_tests_sont_celles_de_l_auteur` refait
  la confrontation à chaque exécution, dans les deux sens : une table sans
  ligne ou une ligne sans table échoue autant qu'une somme fausse.
- **Pas d'autres** : les copies de python-chess diffèrent pour six
  fichiers sur dix (J-2026-12-04-I), et des tables générées ici ne
  seraient pas celles que la CI vérifie.

Le sondeur ne retient que les fichiers nommés comme des tables : ce
fichier-ci et `sommes.txt` n'en sont pas.
