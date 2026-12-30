//! `tools/candidat-reseau.py` fait d'un réseau de `reseaux/` le réseau
//! embarqué d'un candidat. Ce test l'éprouve sur une copie du dépôt (B-0072,
//! T-0037).
//!
//! **Pourquoi ce test existe.** Jusqu'au 4 déc. 2026, le script ignorait sans
//! le dire toute option qu'il ne connaissait pas et toute valeur de `seaux`
//! autre que 10, et `largeur=N` ne remplaçait que la ligne `HIDDEN = 256` :
//! sur une copie du dépôt, `seaux=16` rendait 0 en laissant quatre seaux de
//! roi (J-2026-11-18-CX). Depuis l'embarquement de N10r10h512, `largeur`
//! refusait toute valeur et `seaux=10` ne changeait plus rien, et seuls les
//! tests `nnue` en release, s'ils étaient lancés, rattrapaient un candidat
//! mal écrit.
//!
//! **Ce qu'il affirme.** Une option inconnue, ou une valeur que le script ne
//! sait pas écrire, le fait échouer sans toucher à `nnue.rs`, au bit près ; et
//! `largeur`, `seaux`, `seaux_sortie`, `couches` et `menaces` partent de l'architecture
//! en place, lue ici dans les constantes que le moteur compile (`HIDDEN`, `ARCH`, `MAX_L1`,
//! `MAX_L2`), pas dans le texte que lit le script : quelle que soit
//! l'architecture embarquée, chaque option change exactement sa ligne, depuis
//! la valeur en place. `couches` vient de T-0075, pour le candidat de
//! n10r16h512l, le premier réseau multicouche ; `seaux_sortie`, de T-0165,
//! pour celui de n10r16h512s16g400, le premier à seize seaux de sortie ;
//! `menaces`, de T-0201, pour celui de n10r16h384mg400, le premier à menaces.
//!
//! **Pourquoi `#[ignore]`.** Il lance `python3`, et aucun mutant
//! d'`engine/src/` ne peut changer ce que fait le script : `cargo mutants`
//! mute des corps de fonctions, et le script ne lit que des constantes, des
//! commentaires et la table d'un test. Le même raisonnement que
//! `rustines_attic.rs` : il tourne en CI par l'étape des critères
//! d'acceptation, et localement par `tools/verify.sh`.

#![expect(clippy::unwrap_used, reason = "un test doit échouer bruyamment")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use shallowred::nnue::{
    ARCH, HIDDEN, KING_BUCKETS_4, KING_BUCKETS_10, KING_BUCKETS_16, Layers, MAX_L1, MAX_L2,
};

/// La doc que reçoit le réseau : elle commence par la phrase qui retrouve
/// son bloc au passage suivant.
const DOC: &str = "Le réseau que le binaire embarque : un candidat d'essai.";

/// Les dispositions de seaux de roi que définit le moteur, par le nombre qui
/// les nomme. Une disposition qu'il définit sans qu'elle soit ici ferait
/// tomber ce test le jour où `ARCH` la porterait : les seize seaux (B-0020)
/// y sont depuis leur définition, avant leur embarquement.
const DISPOSITIONS: &[(&str, [u8; 32])] = &[
    ("4", KING_BUCKETS_4),
    ("10", KING_BUCKETS_10),
    ("16", KING_BUCKETS_16),
];

/// La racine du dépôt.
fn racine() -> PathBuf {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/..")).to_path_buf()
}

/// Les seaux de roi en place, par leur nom : `None` sans seaux.
fn seaux_en_place() -> Option<&'static str> {
    let layout = ARCH.king_buckets?;
    let nom = DISPOSITIONS
        .iter()
        .find(|(_, d)| *d == layout)
        .map(|(n, _)| *n);
    assert!(
        nom.is_some(),
        "ARCH porte une disposition que ce test ne nomme pas"
    );
    nom
}

/// Une autre disposition que celle en place.
fn autres_seaux() -> &'static str {
    let en_place = seaux_en_place();
    DISPOSITIONS
        .iter()
        .map(|(n, _)| *n)
        .find(|n| Some(*n) != en_place)
        .unwrap()
}

/// La ligne `king_buckets` du bloc `ARCH` pour ces seaux.
fn ligne_seaux(nom: Option<&str>) -> String {
    match nom {
        Some(n) => format!("    king_buckets: Some(KING_BUCKETS_{n}),"),
        None => "    king_buckets: None,".to_string(),
    }
}

/// Les couches de n10r16h512l, le premier réseau multicouche candidat.
const COUCHES_C5: Layers = Layers {
    l1: 16,
    l2: 32,
    dual: false,
};

/// L'option `couches=` pour ces couches : `L1xL2`, `L1xL2+carres`, ou `aucune`.
fn option_couches(couches: Option<Layers>) -> String {
    match couches {
        Some(Layers { l1, l2, dual }) => {
            format!("couches={l1}x{l2}{}", if dual { "+carres" } else { "" })
        }
        None => "couches=aucune".to_string(),
    }
}

/// La ligne `layers` du bloc `ARCH` pour ces couches.
fn ligne_couches(couches: Option<Layers>) -> String {
    match couches {
        Some(Layers { l1, l2, dual }) => {
            format!("    layers: Some(Layers {{ l1: {l1}, l2: {l2}, dual: {dual} }}),")
        }
        None => "    layers: None,".to_string(),
    }
}

/// Le début de la ligne d'`EMBEDDED`, entière, et telle que `rustfmt` la coupe
/// quand le nom du réseau lui fait passer cent colonnes.
const ENTIERE: &str = "const EMBEDDED: &[u8] = include_bytes!";
const COUPEE: &str = "const EMBEDDED: &[u8] =\n    include_bytes!";

/// Une copie du dépôt réduite à ce que le script lit : `engine/src/nnue.rs`,
/// et la sortie de l'entraînement du réseau embarqué. Le `.bin`, dont le
/// script ne vérifie que la présence, y est vide.
struct Copie {
    dossier: PathBuf,
    base: String,
    /// `confrontation=test` pour un réseau qu'un test de `nnue.rs` charge
    /// déjà, hors d'`EMBEDDED` — un réseau requantifié, dont la sortie garde
    /// la confrontation refusée à l'ancien format (ADR-0048) : sans elle, le
    /// script le refuserait avant de juger l'option qu'on éprouve. Rien
    /// sinon (T-0085, la revue de L-0048).
    confrontation: Vec<String>,
}

impl Copie {
    /// Une copie pour le réseau embarqué.
    fn new(nom: &str) -> Self {
        let source = fs::read_to_string(racine().join("engine/src/nnue.rs")).unwrap();
        let debut = "include_bytes!(\"../../reseaux/";
        let i = source.find(debut).unwrap() + debut.len();
        let base = source[i..].split(".bin\")").next().unwrap().to_string();
        Self::pour(nom, &base)
    }

    /// Une copie pour le réseau `reseaux/<base>`.
    fn pour(nom: &str, base: &str) -> Self {
        let dossier =
            std::env::temp_dir().join(format!("candidat-reseau-{}-{nom}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        fs::create_dir_all(dossier.join("engine/src")).unwrap();
        fs::create_dir_all(dossier.join("reseaux")).unwrap();
        fs::copy(
            racine().join("engine/src/nnue.rs"),
            dossier.join("engine/src/nnue.rs"),
        )
        .unwrap();
        let sortie = format!("reseaux/{base}.sortie.txt");
        fs::copy(racine().join(&sortie), dossier.join(&sortie)).unwrap();
        fs::write(dossier.join(format!("reseaux/{base}.bin")), b"").unwrap();
        let source = fs::read_to_string(racine().join("engine/src/nnue.rs"))
            .unwrap()
            .replace(COUPEE, ENTIERE);
        let charge = format!("include_bytes!(\"../../reseaux/{base}.bin\")");
        let dans_un_test = source
            .lines()
            .filter(|l| l.contains(&charge) && !l.starts_with("const EMBEDDED"))
            .count();
        Self {
            dossier,
            base: base.to_string(),
            confrontation: if dans_un_test > 0 {
                vec!["confrontation=test".to_string()]
            } else {
                Vec::new()
            },
        }
    }

    fn lancer(&self, doc: &str, options: &[String]) -> Output {
        // Une source de confrontation donnée par le test prime.
        let source = if options.iter().any(|o| o.starts_with("confrontation=")) {
            &[][..]
        } else {
            &self.confrontation[..]
        };
        std::process::Command::new("python3")
            .arg(racine().join("tools/candidat-reseau.py"))
            .arg(&self.dossier)
            .arg(&self.base)
            .arg(doc)
            .args(source)
            .args(options)
            .output()
            .unwrap()
    }

    fn nnue(&self) -> String {
        fs::read_to_string(self.dossier.join("engine/src/nnue.rs")).unwrap()
    }

    /// Lance le script, qui doit échouer sans avoir rien écrit.
    fn refuse(&self, doc: &str, options: &[String]) {
        let avant = self.nnue();
        let sortie = self.lancer(doc, options);
        assert!(!sortie.status.success(), "{options:?} : le script a réussi");
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        assert!(
            erreur.contains("rien n'est écrit"),
            "{options:?} : refus sans son message : {erreur}"
        );
        assert!(
            self.nnue() == avant,
            "{options:?} : nnue.rs a changé malgré le refus"
        );
    }

    /// Lance le script, qui doit réussir, et rend `nnue.rs` réécrit.
    fn accepte(&self, options: &[String]) -> String {
        let sortie = self.lancer(DOC, options);
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        assert!(
            sortie.status.success(),
            "{options:?} : le script a échoué : {erreur}"
        );
        self.nnue()
    }
}

impl Drop for Copie {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dossier);
    }
}

fn options(liste: &[&str]) -> Vec<String> {
    liste.iter().map(|o| (*o).to_string()).collect()
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn une_option_inconnue_echoue_avant_toute_ecriture() {
    let copie = Copie::new("option");
    let largeur = format!("largeur={HIDDEN}");
    let double = format!("largeur={}", 2 * HIDDEN);
    for liste in [
        options(&["sorties=16"]),
        // La faute de frappe ordinaire : `seau` pour `seaux`.
        options(&["seau=4"]),
        options(&["largeur"]),
        vec![largeur.clone(), double],
        vec![largeur, "seaux=4".to_string(), "couches=16".to_string()],
    ] {
        copie.refuse(DOC, &liste);
    }
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn une_valeur_non_prise_en_charge_echoue_avant_toute_ecriture() {
    let copie = Copie::new("valeur");
    // Aucune disposition de 32 cases n'a 33 seaux.
    for liste in [
        options(&["seaux=33"]),
        options(&["seaux=dix"]),
        options(&["seaux="]),
        options(&["largeur=0"]),
        options(&["largeur=-512"]),
        options(&["largeur=0512"]),
        options(&["largeur=512.5"]),
        options(&["largeur="]),
    ] {
        copie.refuse(DOC, &liste);
    }
    // Une doc sans la phrase qui retrouve son bloc rendrait le passage
    // suivant impossible.
    copie.refuse("Un réseau d'essai.", &[]);
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn une_sortie_ou_un_reseau_qui_manquent_echouent_avant_toute_ecriture() {
    let copie = Copie::new("sortie");
    let bin = copie.dossier.join(format!("reseaux/{}.bin", copie.base));
    fs::remove_file(&bin).unwrap();
    copie.refuse(DOC, &[]);
    fs::write(&bin, b"").unwrap();

    // Une ligne de confrontation en moins : dix-sept au lieu de dix-huit.
    let chemin = copie
        .dossier
        .join(format!("reseaux/{}.sortie.txt", copie.base));
    let sortie = fs::read_to_string(&chemin).unwrap();
    let section = sortie
        .rfind("== 3. Le moteur contre l'entraîneur ==")
        .unwrap();
    let ligne = sortie[section..].find(" écart ").unwrap() + section;
    let debut = sortie[..ligne].rfind('\n').unwrap() + 1;
    let fin = sortie[ligne..].find('\n').unwrap() + ligne + 1;
    fs::write(&chemin, format!("{}{}", &sortie[..debut], &sortie[fin..])).unwrap();
    copie.refuse(DOC, &[]);
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn largeur_et_seaux_partent_de_l_architecture_en_place() {
    let en_place = seaux_en_place();
    let autres = autres_seaux();

    // Sans option, l'architecture ne bouge pas.
    let base = Copie::new("sans-option").accepte(&[]);
    let ligne_largeur = format!("pub const HIDDEN: usize = {HIDDEN};");
    assert!(
        base.lines().any(|l| l == ligne_largeur),
        "{ligne_largeur} absente"
    );
    assert!(
        base.lines().any(|l| l == ligne_seaux(en_place)),
        "seaux en place absents"
    );

    // Les valeurs en place : rien de plus que sans option.
    if let Some(nom) = en_place {
        let memes =
            Copie::new("memes").accepte(&[format!("largeur={HIDDEN}"), format!("seaux={nom}")]);
        assert!(memes == base, "les valeurs en place ont changé nnue.rs");
    }

    // D'autres valeurs : exactement deux lignes, chacune depuis la valeur en
    // place.
    let largeur = 2 * HIDDEN;
    let autre =
        Copie::new("autre").accepte(&[format!("largeur={largeur}"), format!("seaux={autres}")]);
    assert_eq!(base.lines().count(), autre.lines().count());
    let ecarts: Vec<(&str, &str)> = base
        .lines()
        .zip(autre.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(
        ecarts,
        [
            (
                ligne_largeur.as_str(),
                format!("pub const HIDDEN: usize = {largeur};").as_str()
            ),
            (
                ligne_seaux(en_place).as_str(),
                ligne_seaux(Some(autres)).as_str()
            ),
        ]
    );
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn les_seaux_de_sortie_partent_de_l_architecture_en_place() {
    let ligne = |n: usize| format!("    output_buckets: {n},");
    let en_place = ARCH.output_buckets;

    // Sans option, puis à la valeur en place : rien ne bouge.
    let base = Copie::new("sorties-sans-option").accepte(&[]);
    assert!(
        base.lines().any(|l| l == ligne(en_place)),
        "seaux de sortie en place absents"
    );
    let memes = Copie::new("sorties-memes").accepte(&[format!("seaux_sortie={en_place}")]);
    assert!(
        memes == base,
        "les seaux de sortie en place ont changé nnue.rs"
    );

    // Une autre valeur, puis les deux bornes : exactement une ligne, celle
    // du bloc `ARCH`, et non celle d'une architecture de test.
    let autre = if en_place == 16 { 8 } else { 16 };
    for n in [autre, 1, 32] {
        let ecrit = Copie::new("sorties-autres").accepte(&[format!("seaux_sortie={n}")]);
        assert_eq!(base.lines().count(), ecrit.lines().count());
        let ecarts: Vec<(usize, &str, &str)> = base
            .lines()
            .zip(ecrit.lines())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (a, b))| (i, a, b))
            .collect();
        let arch = base
            .lines()
            .position(|l| l == "pub const ARCH: Arch = Arch {")
            .unwrap();
        assert_eq!(
            ecarts,
            [(arch + 2, ligne(en_place).as_str(), ligne(n).as_str())]
        );
    }

    let copie = Copie::new("sorties-refus");
    for valeur in ["", "0", "33", "016", "-8", "8.0", "huit"] {
        copie.refuse(DOC, &[format!("seaux_sortie={valeur}")]);
    }
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn les_menaces_partent_de_l_architecture_en_place() {
    let ligne = |menaces: bool| format!("    threats: {menaces},");
    let option = |menaces: bool| format!("menaces={}", if menaces { "oui" } else { "non" });
    let en_place = ARCH.threats;

    // Sans option, puis à la valeur en place : rien ne bouge.
    let base = Copie::new("menaces-sans-option").accepte(&[]);
    let arch = base
        .lines()
        .position(|l| l == "pub const ARCH: Arch = Arch {")
        .unwrap();
    assert_eq!(base.lines().nth(arch + 3), Some(ligne(en_place).as_str()));
    let memes = Copie::new("menaces-memes").accepte(&[option(en_place)]);
    assert!(memes == base, "les menaces en place ont changé nnue.rs");

    // L'autre valeur : exactement une ligne, celle du bloc `ARCH`, et non
    // celle d'une architecture de test.
    let autre = Copie::new("menaces-autres").accepte(&[option(!en_place)]);
    assert_eq!(base.lines().count(), autre.lines().count());
    let ecarts: Vec<(usize, &str, &str)> = base
        .lines()
        .zip(autre.lines())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| (i, a, b))
        .collect();
    assert_eq!(
        ecarts,
        [(
            arch + 3,
            ligne(en_place).as_str(),
            ligne(!en_place).as_str()
        )]
    );

    let copie = Copie::new("menaces-refus");
    for valeur in ["", "true", "Oui", "1", "aucune"] {
        copie.refuse(DOC, &[format!("menaces={valeur}")]);
    }
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn les_couches_partent_de_l_architecture_en_place() {
    let en_place = ARCH.layers;

    // Sans option, les couches ne bougent pas.
    let base = Copie::new("couches-sans-option").accepte(&[]);
    assert!(
        base.lines().any(|l| l == ligne_couches(en_place)),
        "couches en place absentes"
    );

    // La valeur en place — `aucune` tant qu'aucun réseau à couches ne
    // joue : rien de plus que sans option.
    let memes = Copie::new("couches-memes").accepte(&[option_couches(en_place)]);
    assert!(memes == base, "les couches en place ont changé nnue.rs");

    // Les couches de n10r16h512l sur un réseau sans couches, ou aucune si
    // ce sont elles qui jouent : exactement une ligne, depuis la valeur en
    // place.
    let autres = if en_place == Some(COUCHES_C5) {
        None
    } else {
        Some(COUCHES_C5)
    };
    let autre = Copie::new("couches-autres").accepte(&[option_couches(autres)]);
    assert_eq!(base.lines().count(), autre.lines().count());
    let ecarts: Vec<(&str, &str)> = base
        .lines()
        .zip(autre.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(
        ecarts,
        [(
            ligne_couches(en_place).as_str(),
            ligne_couches(autres).as_str()
        )]
    );

    // Les plus grandes couches que le moteur évalue sont admises.
    let bornes = Some(Layers {
        l1: MAX_L1,
        l2: MAX_L2,
        dual: false,
    });
    let grandes = Copie::new("couches-bornes").accepte(&[option_couches(bornes)]);
    assert!(
        grandes.lines().any(|l| l == ligne_couches(bornes)),
        "les couches {MAX_L1}x{MAX_L2} absentes"
    );
}

#[test]
#[ignore = "lance python3 et rustfmt : critère d'acceptation, hors du balayage par mutation"]
fn l_architecture_a_couches_se_relit_apres_la_mise_en_forme() {
    // `cargo fmt` suit toujours le script, et le passage suivant repart de ce
    // qu'il a laissé : coupée en plusieurs lignes, celle des couches ne se
    // relirait plus, et tout commit qui embarque un réseau à couches serait
    // rouge.
    let doubles = Some(Layers {
        dual: true,
        ..COUCHES_C5
    });
    let copie = Copie::new("couches-mise-en-forme");
    copie.accepte(&[option_couches(doubles)]);
    let forme = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(copie.dossier.join("engine/src/nnue.rs"))
        .output()
        .unwrap();
    assert!(
        forme.status.success(),
        "{}",
        String::from_utf8_lossy(&forme.stderr)
    );
    assert!(copie.nnue().lines().any(|l| l == ligne_couches(doubles)));
    let apres = copie.accepte(&[option_couches(None)]);
    assert!(apres.lines().any(|l| l == ligne_couches(None)));
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn la_double_activation_se_pose_avec_les_couches() {
    let doubles = Some(Layers {
        dual: true,
        ..COUCHES_C5
    });
    let apres = Copie::new("couches-carres").accepte(&[option_couches(doubles)]);
    assert_eq!(ligne_couches(doubles).matches("dual: true").count(), 1);
    assert_eq!(
        apres
            .lines()
            .filter(|&l| l == ligne_couches(doubles))
            .count(),
        1
    );
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn des_couches_mal_ecrites_ou_trop_grandes_echouent_avant_toute_ecriture() {
    let copie = Copie::new("couches-refus");
    for liste in [
        options(&["couches="]),
        options(&["couches=16"]),
        options(&["couches=16x"]),
        options(&["couches=x32"]),
        options(&["couches=0x32"]),
        options(&["couches=16x0"]),
        options(&["couches=016x32"]),
        options(&["couches=16X32"]),
        options(&["couches=16x32+"]),
        options(&["couches=16x32+carre"]),
        options(&["couches=16x32x8"]),
        options(&["couches=-16x32"]),
        options(&["couches=Aucune"]),
        // Au-delà de ce que le moteur évalue, d'une sortie.
        vec![format!("couches={}x{}", MAX_L1 + 1, MAX_L2)],
        vec![format!("couches={}x{}", MAX_L1, MAX_L2 + 1)],
        // L'option donnée deux fois, même à la même valeur.
        options(&["couches=16x32", "couches=16x32"]),
    ] {
        copie.refuse(DOC, &liste);
    }
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn une_ligne_d_embedded_coupee_par_rustfmt_se_relit() {
    // Un nom de réseau long coupe la ligne en deux, le cas de
    // n10r16h384mg400 : le script doit la retrouver pour le candidat suivant,
    // et ne pas la prendre pour un test qui chargerait le réseau embarqué.
    let options = [format!("largeur={}", 2 * HIDDEN)];
    let ecrire = |nom: &str, de: &str, vers: &str| {
        let copie = Copie::new(nom);
        let nnue = copie.nnue().replace(de, vers);
        assert_eq!(nnue.matches(vers).count(), 1, "{vers} absente");
        fs::write(copie.dossier.join("engine/src/nnue.rs"), nnue).unwrap();
        // Le réseau embarqué n'a pas de test à lui : refusé, sur une ligne
        // comme sur deux. Sauf celui qu'un test charge aussi.
        if copie.confrontation.is_empty() {
            copie.refuse(DOC, &["confrontation=test".to_string()]);
        }
        copie.accepte(&options)
    };
    let entiere = ecrire("ligne-entiere", COUPEE, ENTIERE);
    let coupee = ecrire("ligne-coupee", ENTIERE, COUPEE);
    assert!(entiere == coupee, "la coupure change ce qu'écrit le script");
}

/// n10r16h512l, requantifié sans réentraîner (ADR-0048) : sa sortie garde la
/// confrontation refusée à l'ancien format, et un test de `nnue.rs` rejoue
/// celle du format du jour.
const REQUANTIFIE: &str = "n10r16h512l-768x16hm-512-s8-l16x32-800";

/// Un réseau qu'aucun test ne charge, hors d'`EMBEDDED` : N10r16h512, le
/// réseau qui jouait avant n10r16h512l, embarqué ou non.
const SANS_TEST: &str = "n10r16h512-768x16hm-512-s8-800";

/// Les entrées de la `n`-ième table `CONFRONTATION` de `nnue.rs`, sans
/// blancs ni virgule finale : la même table, écrite sur une ligne par le
/// script ou sur plusieurs par `rustfmt`, rend le même texte.
fn table(nnue: &str, n: usize) -> String {
    let debut = "const CONFRONTATION: [(&str, i32, i32); 18] = [";
    let a = nnue.match_indices(debut).nth(n).unwrap().0 + debut.len();
    let b = nnue[a..].find("];").unwrap() + a;
    nnue[a..b]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",)", ")")
}

#[test]
#[ignore = "lance python3 : critère d'acceptation, hors du balayage par mutation"]
fn la_confrontation_d_un_reseau_requantifie_vient_de_son_test() {
    // Sa sortie seule ne tient pas le critère : refusé.
    let copie = Copie::pour("requantifie", REQUANTIFIE);
    copie.refuse(DOC, &options(&["couches=16x32", "confrontation=sortie"]));
    // Une source inconnue, et un réseau qu'aucun test ne charge : refusés.
    copie.refuse(DOC, &options(&["confrontation=entraineur"]));
    Copie::pour("sans-test", SANS_TEST).refuse(DOC, &options(&["confrontation=test"]));

    // La table de son test : il devient l'embarqué, couches posées, et le
    // test du réseau embarqué porte la table du test du réseau requantifié.
    let avant = copie.nnue();
    let apres = copie.accepte(&options(&["couches=16x32", "confrontation=test"]));
    assert!(
        apres.contains(&format!(
            "const EMBEDDED: &[u8] = include_bytes!(\"../../reseaux/{REQUANTIFIE}.bin\");"
        )),
        "le réseau requantifié n'est pas l'embarqué"
    );
    assert!(
        apres.lines().any(|l| l == ligne_couches(Some(COUCHES_C5))),
        "les couches de n10r16h512l absentes"
    );
    // Le réseau requantifié déjà embarqué, les deux tables sont la même.
    if !avant.contains(&format!(
        "include_bytes!(\"../../reseaux/{REQUANTIFIE}.bin\");"
    )) {
        assert_ne!(table(&avant, 0), table(&avant, 1));
    }
    assert_eq!(table(&apres, 0), table(&avant, 1));
    assert_eq!(table(&apres, 1), table(&avant, 1));

    // Une valeur de l'entraîneur changée dans la sortie : la table du test
    // ne retombe plus sur elle, refusé.
    let copie = Copie::pour("requantifie-faux", REQUANTIFIE);
    let chemin = copie
        .dossier
        .join(format!("reseaux/{REQUANTIFIE}.sortie.txt"));
    let sortie = fs::read_to_string(&chemin).unwrap();
    let section = sortie
        .rfind("== 3. Le moteur contre l'entraîneur ==")
        .unwrap();
    let ligne = sortie[section..].find(" écart ").unwrap() + section;
    let debut = sortie[..ligne].rfind('\n').unwrap() + 1;
    let fin = sortie[ligne..].find('\n').unwrap() + ligne;
    let mots: Vec<&str> = sortie[debut..fin].split_whitespace().collect();
    let entraineur: i32 = mots[1].parse().unwrap();
    let fausse = format!(
        "  {} {} écart {} {}",
        mots[0],
        entraineur + 1,
        mots[3],
        mots[4..].join(" ")
    );
    fs::write(
        &chemin,
        format!("{}{fausse}{}", &sortie[..debut], &sortie[fin..]),
    )
    .unwrap();
    copie.refuse(DOC, &options(&["couches=16x32", "confrontation=test"]));
}
