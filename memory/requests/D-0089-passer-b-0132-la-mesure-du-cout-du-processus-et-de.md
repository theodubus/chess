<!-- socle: couche=demandes zone=publique -->
# D-0089 — Passer B-0132, la mesure du coût du processus et de ses prises, au rang 1 de front avec JA-0004 et JA-0009 ; son script au prochain lot, L-0053 premier lot mesuré

> date : 2026-12-21 · forme : séance

## Question posée

La question de Théo, dans cette session, le 21 déc. 2026 vers 13 h 55, heure de Paris : « Il y a quelques temps il me semble qu'on s'était dit de faire des mesures d'usage du socle pour voir ce qui etait utile ou non et ce qui etait lourd ou non, ça en est ou ça ? On devait faire des mesures en parallèle des lots non ? ». La réponse de l'agent, telle que Théo l'a lue :

**Où ça en est : rien n'a été mesuré.** Le 15 déc., tu as dit « Écris les constats maintenant et mesure au backlog » (J-2026-12-15-Z). Ça a donné le jalon JA-0010, dont B-0132 : sur dix lots, mesurer pour chaque mécanisme du socle ce qu'il coûte et ce qu'il attrape (une vraie erreur arrêtée, une fausse alerte ou une simple mise en forme). Le même soir, tu as validé l'ordre que je proposais (D-0081) : JA-0004 et JA-0009 au rang 1, JA-0010 au rang 2. Or les lots se forment dans les jalons de rang 1. B-0132 n'a donc jamais été découpé en tâches, et aucun outil n'existe. Depuis, neuf lots ont été clos (L-0044 à L-0052), et leurs clôtures n'ont noté que les points consommés par fenêtre. Celui de L-0052 est même illisible, parce qu'il chevauche deux fenêtres.

**L'erreur vient de moi.** Ma proposition d'ordre disait elle-même que « les mesures de JA-0010 demandent du temps pour s'accumuler ». C'était une raison de les lancer tôt, en parallèle des lots, pas de les ranger derrière. Le rang 2 a produit l'inverse.

**Ce qui est perdu pour ces neuf lots** : le détail des appels et des refus de hooks. Il était dans la transcription et le fichier de traces des hooks de chaque conteneur, et ces conteneurs ont été supprimés. Il est peut-être récupérable : la plateforme semble garder la transcription des sessions archivées. Je n'ai pas vérifié qu'elle est complète.

**Ma proposition** : faire passer B-0132 au rang 1, à côté de JA-0004 et JA-0009. Je l'avancerais en deux temps :
- une petite tâche écrit un script qui, à la clôture d'un lot, rend les points de chaque fenêtre, les appels du modèle (conversation et sous-agents), la part prise par le socle et la liste des refus à classer ;
- L-0053, le lot en cours, devient le premier mesuré. Ensuite, la mesure ne coûte presque rien par lot.

Veux-tu que B-0132 passe au rang 1, avec le script fait dans le prochain lot et L-0053 comme premier lot mesuré ?
