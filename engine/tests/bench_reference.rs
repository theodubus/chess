//! Les chiffres de référence du bench, inscrits dans la documentation, doivent
//! être vrais — dans **tous** les fichiers qui les portent.
//!
//! **Pourquoi ce test existe.** La section *Commandes* de `CLAUDE.md` a annoncé
//! 702 612 nœuds pendant deux journées de travail alors que la valeur réelle
//! était 541 528 : la mobilité et trois termes d'évaluation avaient changé
//! l'arbre de recherche sans que personne ne mette le chiffre à jour. Rien ne
//! l'a signalé — aucun test, aucune étape de CI.
//!
//! **Pourquoi il balaie tout le dépôt.** La première version ne contrôlait que
//! `CLAUDE.md`. Elle a été écrite alors que `README.md` portait déjà
//! `8 432 521` — le chiffre d'avant le coup nul, faux d'un facteur 15,6 — et
//! ne l'a pas vu. Un garde-fou qui ne couvre qu'une copie d'un chiffre dupliqué
//! ne garde rien : il donne seulement l'impression de garder.
//!
//! La deuxième version balayait une **liste écrite à la main**. C'était encore
//! mon jugement qui décidait de la couverture — la faute exacte qu'elle devait
//! empêcher. **Le contrôle parcourt maintenant tout le dépôt** : un fichier
//! Markdown créé demain est couvert sans que personne ait à y penser. Seules en
//! sont écartées les couches gelées de la mémoire — le journal (D-0013), les
//! demandes et les décisions (D-0014) : un chiffre qu'elles portent est une
//! trace datée, que rien ne peut mettre à jour.
//!
//! Un chiffre de référence faux est **pire qu'absent** : il sert de point de
//! comparaison à la session suivante, qui croit mesurer une régression là où
//! elle ne fait que découvrir une dérive de la documentation.
//!
//! **Le prix est assumé, pas subi.** Tout changement de l'arbre de recherche
//! rend ce test rouge tant que la documentation n'est pas mise à jour. C'est
//! l'effet recherché : le message d'échec nomme le fichier et donne le chiffre
//! à recopier.
//!
//! `#[ignore]` comme perft — le test appartient aux critères d'acceptation en
//! release (`cargo test --workspace --release -- --ignored`), parce qu'une
//! recherche à profondeur 7 en debug coûterait des dizaines de secondes sur le
//! chemin rapide.

#![expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use shallowred::bench;

/// Les couches gelées de la mémoire, relatives à la racine du dépôt : écartées
/// du parcours.
///
/// Le journal est en ajout seul : une entrée publiée ne se réécrit plus. Une
/// demande est gelée dès sa réponse, qui porte l'empreinte de son texte, et le
/// corps d'une décision l'est aussi ; chaque couche est écartée entière, une
/// demande encore en attente comprise. Un chiffre du bench qu'elles portent est
/// une trace datée, juste le jour où elle a été écrite, et le contrôle ne
/// pourrait l'exiger à jour qu'en réécrivant l'histoire, ce que le socle
/// refuse. Le 16 nov. 2026, le journal du carnet importé y a fait tomber le
/// contrôle : une entrée racontait la conception de ce test en citant la forme
/// de son marqueur. Théo a choisi d'écarter le journal (D-0013), puis les
/// demandes et les décisions (D-0014), après que le contrôle eut refusé une
/// demande pour la même raison ; le reste de la mémoire reste parcouru.
const GELEES: [&str; 3] = ["memory/journal", "memory/requests", "memory/decisions"];

/// Tous les fichiers Markdown du dépôt, chemin relatif et chemin absolu.
///
/// Parcours explicite plutôt que liste : c'est ce qui retire la couverture du
/// contrôle de mon jugement. `target/` et les répertoires cachés sont écartés —
/// ils ne portent pas de documentation, seulement des artefacts de compilation
/// et l'historique git —, et les couches gelées de la mémoire, qui portent de
/// l'histoire (voir [`GELEES`]).
fn documents(root: &Path) -> Vec<(String, PathBuf)> {
    let mut trouves = Vec::new();
    let mut a_visiter = vec![root.to_path_buf()];

    while let Some(dossier) = a_visiter.pop() {
        let Ok(entrees) = std::fs::read_dir(&dossier) else {
            continue;
        };
        for entree in entrees.flatten() {
            let chemin = entree.path();
            let nom = entree.file_name();
            let nom = nom.to_string_lossy();
            if nom.starts_with('.') || nom == "target" {
                continue;
            }
            if chemin.is_dir() {
                if chemin
                    .strip_prefix(root)
                    .is_ok_and(|r| GELEES.iter().any(|g| r == Path::new(g)))
                {
                    continue;
                }
                a_visiter.push(chemin);
            } else if chemin.extension().is_some_and(|e| e == "md") {
                let relatif = chemin
                    .strip_prefix(root)
                    .unwrap_or(chemin.as_path())
                    .display()
                    .to_string();
                trouves.push((relatif, chemin));
            }
        }
    }
    trouves.sort();
    trouves
}

/// Le fragment qui identifie une ligne de référence.
///
/// Délibérément long et spécifique. Un marqueur court comme « référence : »
/// entrerait en collision avec de la prose ordinaire — `README.md` contient
/// déjà « Première mesure de référence : … », qui n'a rien à voir — et le
/// contrôle échouerait sur une phrase innocente. Un garde-fou qui crie pour
/// de mauvaises raisons finit par être désarmé.
///
/// L'initiale est omise pour accepter « référence » comme « Référence ».
const MARKER: &str = "éférence à la profondeur";

/// Une référence trouvée dans la documentation.
#[derive(Debug, PartialEq, Eq)]
struct Reference {
    file: String,
    depth: u32,
    nodes: u64,
}

/// Lit toutes les lignes de référence d'un document.
///
/// Forme attendue : `référence à la profondeur <n> : <nombre> nœuds`. Les
/// espaces à l'intérieur du nombre sont des séparateurs de milliers ; les
/// astérisques et accents graves de l'emphase Markdown sont tolérés autour.
///
/// Renvoie `Err` sur une ligne qui porte le marqueur sans être analysable :
/// **un contrôle qui ne comprend plus ce qu'il contrôle doit mourir
/// bruyamment**, jamais se taire en rendant une liste vide.
fn references(file: &str, doc: &str) -> Result<Vec<Reference>, String> {
    let mut found = Vec::new();
    for line in doc.lines().filter(|l| l.contains(MARKER)) {
        let illisible = || format!("{file} : référence illisible dans « {} »", line.trim());

        let (_, after) = line.split_once(MARKER).ok_or_else(illisible)?;
        let after = after.trim_start();

        let depth: u32 = after
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .map_err(|_| illisible())?;

        let (_, tail) = after.split_once(':').ok_or_else(illisible)?;
        let nodes: u64 = tail
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit() || matches!(c, ' ' | '*' | '`'))
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .map_err(|_| illisible())?;

        found.push(Reference {
            file: file.to_owned(),
            depth,
            nodes,
        });
    }
    Ok(found)
}

/// Regroupe les chiffres par trois, comme la documentation les écrit, pour que
/// le message d'échec se recopie tel quel.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

#[test]
#[ignore = "profondeur 7 : critère d'acceptation, à exécuter en release"]
fn les_references_du_bench_dans_la_doc_sont_a_jour() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let docs = documents(root);

    // Un parcours cassé ne doit pas se traduire par « aucune référence, donc
    // rien à vérifier » : ces deux fichiers existent, leur absence signale que
    // c'est le contrôle qui est en panne, pas la documentation qui est propre.
    // Les instructions vivent dans `AGENTS.md`, que `CLAUDE.md` importe en
    // une ligne (D-0029) : c'est lui qui porte la référence du banc.
    for attendu in ["AGENTS.md", "README.md"] {
        assert!(
            docs.iter().any(|(nom, _)| nom == attendu),
            "le parcours n'a pas trouvé {attendu} : c'est le contrôle qui est cassé.\n\
             Fichiers vus : {:?}",
            docs.iter().map(|(nom, _)| nom).collect::<Vec<_>>()
        );
    }

    let mut all = Vec::new();
    for (nom, path) in &docs {
        let doc = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("{nom} illisible à {} : {e}", path.display()));
        all.extend(references(nom, &doc).unwrap_or_else(|e| panic!("{e}")));
    }

    assert!(
        !all.is_empty(),
        "aucune référence trouvée dans les {} fichiers Markdown du dépôt.\n\
         Format attendu : « référence à la profondeur <n> : <nombre> nœuds ».\n\
         Si la formulation a changé, c'est le contrôle qu'il faut adapter — \
         pas le supprimer.",
        docs.len()
    );

    // Un seul bench par profondeur distincte : le contrôle coûte alors le même
    // prix, que le chiffre soit dupliqué dans deux fichiers ou dans dix.
    let mut by_depth: BTreeMap<u32, Vec<&Reference>> = BTreeMap::new();
    for reference in &all {
        by_depth.entry(reference.depth).or_default().push(reference);
    }

    for (depth, expected) in by_depth {
        let measured = bench::run(depth).unwrap();
        for reference in expected {
            assert_eq!(
                measured,
                reference.nodes,
                "\n\nLe chiffre de référence de {} a vieilli.\n\
                 Profondeur {depth} : le binaire visite {} nœuds, {} en annonce {}.\n\
                 Si le changement d'arbre de recherche est voulu, c'est la \
                 documentation qu'il faut corriger — y remplacer le chiffre par {}.\n",
                reference.file,
                grouped(measured),
                reference.file,
                grouped(reference.nodes),
                grouped(measured)
            );
        }
    }
}

#[test]
fn une_reference_en_prose_se_lit() {
    let doc = "Référence à la profondeur 7 : 541 528 nœuds.\n";
    assert_eq!(
        references("CLAUDE.md", doc).unwrap(),
        vec![Reference {
            file: "CLAUDE.md".to_owned(),
            depth: 7,
            nodes: 541_528
        }]
    );
}

#[test]
fn lemphase_markdown_autour_du_nombre_est_toleree() {
    let doc = "La référence à la profondeur 7 : **541 528** nœuds.\n";
    assert_eq!(references("README.md", doc).unwrap()[0].nodes, 541_528);
}

#[test]
fn deux_fichiers_donnent_deux_references() {
    let a = references("CLAUDE.md", "référence à la profondeur 7 : 1 nœuds").unwrap();
    let b = references("README.md", "Référence à la profondeur 4 : 2 nœuds").unwrap();
    assert_eq!(a.len() + b.len(), 2);
    assert_eq!(a[0].nodes, 1);
    assert_eq!(b[0].depth, 4);
}

#[test]
fn une_ligne_marquee_mais_illisible_fait_echouer() {
    // Le cas qui compte : le contrôle doit mourir bruyamment, jamais devenir
    // une liste vide qui passe toujours.
    assert!(references("C", "référence à la profondeur 7 : nœuds").is_err());
    assert!(references("C", "référence à la profondeur : 541 528").is_err());
    assert!(references("C", "référence à la profondeur 7 sans deux-points").is_err());
}

#[test]
fn la_prose_ordinaire_ne_declenche_rien() {
    // La collision que le marqueur court aurait provoquée : cette phrase
    // existe dans README.md et n'a rien à voir avec le bench.
    let doc = "Première mesure de référence : la table vaut +164,3 Elo ± 31,3.\n";
    assert_eq!(references("README.md", doc).unwrap(), []);
}

#[test]
fn un_document_sans_marqueur_ne_rend_rien_sans_erreur() {
    // Tous les fichiers Markdown du dépôt n'ont pas à porter une référence ;
    // c'est l'absence *totale* de référence que le test principal refuse.
    assert_eq!(
        references("README.md", "un texte quelconque\n").unwrap(),
        []
    );
}

#[test]
fn le_parcours_trouve_la_documentation_du_depot() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let docs = documents(root);
    let noms: Vec<&str> = docs.iter().map(|(nom, _)| nom.as_str()).collect();

    assert!(noms.contains(&"CLAUDE.md"), "vus : {noms:?}");
    assert!(noms.contains(&"AGENTS.md"), "vus : {noms:?}");
    assert!(noms.contains(&"README.md"), "vus : {noms:?}");
    // Un fichier en sous-répertoire, pour prouver que le parcours descend.
    assert!(
        noms.iter().any(|n| n.contains('/')),
        "le parcours ne descend pas dans les sous-répertoires : {noms:?}"
    );
}

#[test]
fn le_parcours_ecarte_les_artefacts_de_compilation() {
    // `target/` contient la documentation des dépendances : la balayer ferait
    // échouer le contrôle sur des fichiers qui ne nous appartiennent pas.
    // `.git/` de même. Ce test vaut surtout après une compilation, où
    // `target/` existe — d'où l'absence d'assertion sur sa présence.
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    for (nom, chemin) in documents(root) {
        assert!(
            !nom.starts_with("target/") && !nom.starts_with('.'),
            "{nom} n'aurait pas dû être balayé ({})",
            chemin.display()
        );
    }
}

#[test]
fn les_milliers_se_regroupent_comme_dans_le_document() {
    assert_eq!(grouped(0), "0");
    assert_eq!(grouped(528), "528");
    assert_eq!(grouped(1_528), "1 528");
    assert_eq!(grouped(541_528), "541 528");
    assert_eq!(grouped(1_541_528), "1 541 528");
}

/// L'arbre de recherche ne bouge pas en silence — et ce test-ci **n'est pas
/// `#[ignore]`**, contrairement à celui du haut.
///
/// **Pourquoi il existe, et ce qu'il répare.** Le contrôle de la profondeur 7
/// est un critère d'acceptation, donc `#[ignore]`, donc `cargo test` ne
/// l'exécute pas — et `cargo mutants` non plus. **Le garde-fou déterministe le
/// plus fort du projet était invisible au cliquet de mutation.** Tout mutant
/// qui change l'arbre de recherche sans faire tomber une assertion unitaire
/// survivait, alors que le banc l'aurait vu.
///
/// Mesuré le 22 sept. 2026 : `search.rs` est passé de 89 à 110 survivants et
/// `eval.rs` de 212 à 219 **sur du code de production identique au bit près**
/// — seuls deux tests avaient été affaiblis la veille. Vingt-huit mutants de
/// couverture perdus d'un coup, parce que la couverture reposait sur une
/// assertion de score incidente plutôt que sur un invariant nommé.
///
/// **Profondeur 6 et non 7** : le nombre de nœuds y est tout aussi
/// déterministe, et l'arbre est assez petit pour que le test reste négligeable
/// en debug, où toute la suite tourne à chaque `verify.sh --rapide`.
///
/// **Profondeur 6 et non plus 5, depuis le 24 sept. 2026** : la génération par
/// étapes (A18) a rendu l'arbre à la profondeur 5 aveugle à trois mutants qu'il
/// voyait — la prime d'historique `depth * depth` changée en `depth + depth` ou
/// `depth / depth`, et le `ply + 1` de l'appel au coup nul changé en `ply`.
/// Mesuré mutant par mutant : 31 829 nœuds à la profondeur 5 avec ou sans eux,
/// 70 995, 70 996 et 70 758 contre 70 719 à la profondeur 6. Le balayage qui
/// a suivi la fusion d'A18 les a rendus survivants. Coût mesuré en debug :
/// 0,86 s contre 0,51 s. L'approfondissement itératif fait de la profondeur 6
/// un sur-ensemble de la 5 : l'itération 5 y est cherchée en entier.
///
/// **Le `ply + 1` de l'appel au coup nul, la 6 ne le voit plus depuis C32
/// (5 oct. 2026)**, ni la 7 : le coup nul n'y a plus d'enfant de profondeur ≥ 1. Sous le groupe du
/// n° 9, la 9 ne le voit pas davantage. Approfondir encore le banc aurait été
/// une course perdue d'avance : c'est `negamax` qui confronte désormais son
/// `ply` à la longueur du chemin, en test, sans dépendre d'aucun arbre
/// (issue #142).
///
/// **Conséquence assumée, la même que pour la profondeur 7** : tout changement
/// délibéré de l'arbre rend ce test rouge tant que le chiffre n'est pas
/// recopié. C'est l'effet recherché.
#[test]
fn larbre_de_recherche_ne_bouge_pas_en_silence() {
    const PROFONDEUR: u32 = 6;
    const NOEUDS: u64 = 41_521;

    let noeuds = shallowred::bench::run(PROFONDEUR).unwrap();
    assert_eq!(
        noeuds, NOEUDS,
        "l'arbre de recherche a changé : {noeuds} nœuds à la profondeur \
         {PROFONDEUR} au lieu de {NOEUDS}.\n\n\
         Si le changement est délibéré, recopier {noeuds} ici ET corriger la \
         référence de la profondeur 7 dans AGENTS.md et README.md, que le test \
         `les_references_du_bench_dans_la_doc_sont_a_jour` vérifie. Sinon, \
         c'est une régression."
    );
}

/// L'arbre de la profondeur 7 hors `#[ignore]`, contre la référence
/// qu'annonce `AGENTS.md`, lue par l'analyseur du critère d'acceptation :
/// aucune copie de plus du chiffre.
///
/// **Pourquoi il existe.** Le balayage du 3 déc. 2026 a laissé vivre, dans
/// `search_node`, `pv_node` changé de `>` en `>=` : l'arbre de la
/// profondeur 6 n'en bouge pas, celui de la 7 passe de 85 436 à 85 398
/// nœuds. Le critère d'acceptation le voyait, mais il est `#[ignore]`, et
/// `cargo mutants` ne lance pas les tests ignorés : l'angle mort que le test
/// de la profondeur 6 a fermé le 22 sept. 2026, rouvert un pli plus loin.
///
/// **Son coût**, mesuré le 3 déc. 2026 en debug : de l'ordre de deux
/// secondes, à peine plus que la profondeur 6.
#[test]
fn larbre_de_la_profondeur_7_est_celui_qu_annonce_la_doc() {
    const PROFONDEUR: u32 = 7;
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let doc = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    let annonce = references("AGENTS.md", &doc)
        .unwrap()
        .into_iter()
        .find(|r| r.depth == PROFONDEUR)
        .unwrap_or_else(|| {
            panic!(
                "AGENTS.md n'annonce plus de référence à la profondeur {PROFONDEUR} : \
                 c'est ce test qu'il faut adapter, pas le supprimer"
            )
        });

    let noeuds = bench::run(PROFONDEUR).unwrap();
    assert_eq!(
        noeuds,
        annonce.nodes,
        "l'arbre de recherche a changé : {} nœuds à la profondeur {PROFONDEUR}, \
         AGENTS.md en annonce {}.\n\n\
         Si le changement est délibéré, y recopier {} — et dans README.md —, \
         puis le chiffre de la profondeur 6 dans \
         `larbre_de_recherche_ne_bouge_pas_en_silence`. Sinon, c'est une \
         régression.",
        grouped(noeuds),
        grouped(annonce.nodes),
        grouped(noeuds)
    );
}

#[test]
fn le_parcours_ecarte_les_couches_gelees_et_rien_d_autre() {
    // Sur le dépôt réel : le journal et les demandes existent et portent des
    // fichiers Markdown, sans quoi ce test ne prouverait rien ; aucun fichier
    // d'une couche gelée n'est parcouru ; le reste de la mémoire l'est.
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    fn tous_les_md(dossier: &Path, racine: &Path, trouves: &mut Vec<String>) {
        let Ok(entrees) = std::fs::read_dir(dossier) else {
            return;
        };
        for entree in entrees.flatten() {
            let chemin = entree.path();
            if chemin.is_dir() {
                tous_les_md(&chemin, racine, trouves);
            } else if chemin.extension().is_some_and(|e| e == "md") {
                let relatif = chemin.strip_prefix(racine).unwrap().display().to_string();
                trouves.push(relatif);
            }
        }
    }
    let mut memoire = Vec::new();
    tous_les_md(&root.join("memory"), root, &mut memoire);
    // Les trois couches, écrites ici en toutes lettres et non lues dans
    // `GELEES` : un cas qui tirerait ses attendus de la constante qu'il garde
    // resterait vrai si on la raccourcissait.
    let gelee = |n: &str| {
        ["memory/journal/", "memory/requests/", "memory/decisions/"]
            .iter()
            .any(|g| n.starts_with(g))
    };
    for g in ["memory/journal", "memory/requests"] {
        assert!(
            memoire.iter().any(|n| n.starts_with(&format!("{g}/"))),
            "{g} sans fichier Markdown : le test ne prouve rien"
        );
    }

    let docs = documents(root);
    let noms: Vec<&str> = docs.iter().map(|(nom, _)| nom.as_str()).collect();
    assert!(
        !noms.iter().any(|n| gelee(n)),
        "une couche gelée a été parcourue : {noms:?}"
    );

    // « Rien d'autre » : chaque fichier Markdown de la mémoire hors des couches
    // gelées, trouvé par un parcours indépendant de celui du test, est
    // parcouru. Une exclusion trop large, tous les dossiers de la mémoire par
    // exemple, ferait tomber ce cas ; celle de tout dossier nommé `journal`,
    // le cas de l'arbre fabriqué, plus bas.
    let attendus: Vec<&String> = memoire.iter().filter(|n| !gelee(n)).collect();
    assert!(
        attendus.iter().any(|n| n.matches('/').count() > 1),
        "aucun fichier en sous-dossier de la mémoire hors des couches gelées : le cas ne prouve rien"
    );
    for attendu in attendus {
        assert!(
            noms.contains(&attendu.as_str()),
            "{attendu} n'est plus parcouru : l'exclusion déborde des couches gelées"
        );
    }
}

#[test]
fn une_ligne_illisible_n_est_refusee_que_hors_des_couches_gelees() {
    // Sur un arbre fabriqué : la même ligne marquée et illisible, dans un
    // fichier ordinaire, dans trois autres dossiers nommés comme les couches
    // gelées, et dans chaque couche gelée de la mémoire. Les quatre premières
    // sont lues, et refusées ; les autres ne sont jamais lues : une couche
    // s'écarte par son chemin, jamais par son seul nom.
    let root = std::env::temp_dir().join(format!("bench-reference-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let ligne = "référence à la profondeur <n> : <nombre> nœuds\n";
    std::fs::write(root.join("README.md"), ligne).unwrap();
    for d in ["autre/journal", "autre/requests", "autre/decisions"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
        std::fs::write(root.join(d).join("notes.md"), ligne).unwrap();
    }
    // Les trois couches en toutes lettres, comme dans le cas précédent.
    for g in ["memory/journal", "memory/requests", "memory/decisions"] {
        std::fs::create_dir_all(root.join(g)).unwrap();
        std::fs::write(root.join(g).join("trace.md"), ligne).unwrap();
    }

    let docs = documents(&root);
    let noms: Vec<&str> = docs.iter().map(|(nom, _)| nom.as_str()).collect();
    let lus: Vec<bool> = docs
        .iter()
        .map(|(nom, chemin)| references(nom, &std::fs::read_to_string(chemin).unwrap()).is_err())
        .collect();
    std::fs::remove_dir_all(&root).unwrap();

    assert_eq!(
        noms,
        [
            "README.md",
            "autre/decisions/notes.md",
            "autre/journal/notes.md",
            "autre/requests/notes.md"
        ],
        "parcourus : {noms:?}"
    );
    assert_eq!(
        lus,
        [true, true, true, true],
        "la ligne illisible hors des couches gelées doit être refusée"
    );
}
