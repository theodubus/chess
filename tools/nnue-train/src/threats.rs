//! L'entraîneur d'un réseau à menaces (B-0117, T-0192).
//!
//! `ValueTrainer`, celui de tous nos réseaux, ne prend qu'un jeu d'entrées
//! creuses par camp, donc une seule borne pour tous ses poids. Les menaces
//! ont les leurs, à huit bits quand ceux des pièces en ont seize : le modèle
//! se définit alors à la main, comme `examples/advanced/main.rs` de bullet
//! `10e7e82`. Tout le reste est repris de `ValueTrainer` au même commit : la
//! cible, la boucle, les points de sauvegarde et leur format.
//!
//! **Les entrées sont celles du moteur**, [`shallowred::threats`] : il n'y a
//! pas de seconde définition à confronter.
//!
//! **Le contrôle sans carte** : bullet sait calculer son graphe sur le
//! processeur (`TensorIR::evaluate`), lentement. Les tests d'ici s'en servent
//! pour confronter le graphe au moteur, et pour vérifier qu'il apprend. Ce
//! que seule la carte dira : sa vitesse, et que ses noyaux calculent la même
//! chose.

use std::cell::RefCell;

use bullet_gpu::runtime::Device;
use bullet_lib::game::formats::bulletformat::ChessBoard;
use bullet_lib::game::inputs::SparseInputType;
use bullet_lib::game::outputs::{MaterialCount, OutputBuckets};
use bullet_lib::nn::optimiser::{AdamWOptimiser, AdamWParams};
use bullet_lib::nn::{ExecutionContext, InitSettings, ModelNode};
use bullet_lib::trainer::schedule::TrainingSchedule;
use bullet_lib::trainer::schedule::lr::LrScheduler;
use bullet_lib::trainer::schedule::wdl::{ConstantWDL, WdlScheduler};
use bullet_lib::trainer::settings::LocalSettings;
use bullet_lib::value::save::{save_to_checkpoint, write_losses};
use bullet_trainer::model::{
    DenseInput, ModelDefinition, ModelEvaluator, ModelInputs, ModelInputsMapper, ModelWeights,
    SavedFormat, SparseInput,
};
use bullet_trainer::optimiser::Optimiser;
use bullet_trainer::reader::{DataReader, ReadMapLoader};
use bullet_trainer::run::{self, Step, logger};
use cozy_chess::{BitBoard, Color, Square};
use shallowred::nnue::{ARCH, HIDDEN, INPUTS, Layers, QA};
use shallowred::threats::{self, Pieces, THREATS, View};

use crate::{Loss, Trainer, activate_first, saved_format};

/// Le plus de menaces lues d'une position : la place que chaque position d'un
/// lot occupe sur la carte, celle de l'exemple. Le moteur en admet davantage
/// ([`threats::MAX_ACTIVE`]), qu'aucune partie n'approche ; au-delà, les
/// menaces en trop se perdent plutôt que d'arrêter l'entraînement.
const MAX_THREATS: usize = 128;

/// Le plus grand poids d'une menace : 127 une fois quantifié par `QA`, ce que
/// tient un `i8`.
const MAX_THREAT_WEIGHT: f32 = i8::MAX as f32 / QA as f32;

/// La graine des poids de départ : celle de `ValueTrainerBuilder`.
const SEED: u64 = 198_273_612;

/// Les entrées du modèle : les pièces puis les menaces, le camp au trait
/// d'abord, le seau de sortie et la cible.
type Nodes = (
    (
        (((SparseInput, SparseInput), SparseInput), SparseInput),
        SparseInput,
    ),
    DenseInput<f32>,
);

fn model_inputs<I: SparseInputType>(pieces: &I) -> ModelInputs<Nodes> {
    let (inputs, active) = (pieces.num_inputs(), pieces.max_active());
    ModelInputs::default()
        .add_sparse("stm", (inputs, 1), active)
        .add_sparse("nstm", (inputs, 1), active)
        .add_sparse("stm_threats", (THREATS, 1), MAX_THREATS)
        .add_sparse("nstm_threats", (THREATS, 1), MAX_THREATS)
        .add_sparse("buckets", (ARCH.output_buckets, 1), 1)
        .add_dense("targets", (1, 1))
}

/// Les menaces d'une position de `bulletformat`, vues du camp au trait et de
/// l'autre. Le format retourne l'échiquier quand les Noirs ont le trait : le
/// camp au trait y joue toujours les Blancs, et la case du roi adverse y est
/// déjà retournée.
fn map_threats(position: &ChessBoard, mut found: impl FnMut(usize, usize)) {
    let mut by_piece = [BitBoard::EMPTY; 6];
    let mut black = BitBoard::EMPTY;
    for (piece, square) in *position {
        let square = Square::index(usize::from(square)).bitboard();
        by_piece[usize::from(piece & 7)] |= square;
        if piece & 8 != 0 {
            black |= square;
        }
    }
    let ours = View::new(Color::White, Square::index(usize::from(position.our_ksq())));
    let theirs = View::new(
        Color::Black,
        Square::index(usize::from(position.opp_ksq() ^ 56)),
    );
    threats::active(&Pieces::new(by_piece, black), |threat| {
        found(threat.feature(ours), threat.feature(theirs));
    });
}

/// Écrit les entrées d'un camp et de l'autre, et le −1 qui les ferme quand
/// elles ne remplissent pas leur place.
struct Slots<'a> {
    ours: &'a mut [i32],
    theirs: &'a mut [i32],
    count: usize,
}

impl Slots<'_> {
    fn push(&mut self, ours: usize, theirs: usize) {
        if self.count < self.ours.len() {
            self.ours[self.count] = ours as i32;
            self.theirs[self.count] = theirs as i32;
            self.count += 1;
        }
    }

    fn close(self) {
        if self.count < self.ours.len() {
            self.ours[self.count] = -1;
            self.theirs[self.count] = -1;
        }
    }
}

/// La préparation d'un lot, faite par le processeur : les entrées, et la
/// cible de `ValueTrainer` — le poids `wdl` au résultat de la partie, le reste
/// à `sigmoïde(score / scale)`.
fn make_mapper<I: SparseInputType<RequiredDataType = ChessBoard>>(
    pieces: &I,
    scale: f32,
    wdl: impl WdlScheduler,
) -> ModelInputsMapper<ChessBoard> {
    let pieces = pieces.clone();
    let rscale = 1.0 / scale;
    ModelInputsMapper::build(
        &model_inputs(&pieces),
        move |position: &ChessBoard, step: Step, slots| {
            let (((((ours, theirs), our_threats), their_threats), bucket), target) = slots;
            let mut slots = Slots {
                ours,
                theirs,
                count: 0,
            };
            pieces.map_features(position, |ours, theirs| slots.push(ours, theirs));
            slots.close();
            let mut slots = Slots {
                ours: our_threats,
                theirs: their_threats,
                count: 0,
            };
            map_threats(position, |ours, theirs| slots.push(ours, theirs));
            slots.close();
            bucket[0] = i32::from(MaterialCount::<{ ARCH.output_buckets }>.bucket(position));
            let score = 1.0 / (1.0 + (-rscale * f32::from(position.score)).exp());
            let result = f32::from(position.result) / 2.0;
            let blend = wdl.blend(step.batch(), step.superbatch(), step.final_superbatch());
            target[0] = blend * result + (1.0 - blend) * score;
        },
    )
}

/// Le modèle : l'accumulateur des pièces et celui des menaces sommés avant
/// l'activation, puis la sortie ou les couches denses de nos autres réseaux.
fn definition<I: SparseInputType>(
    pieces: &I,
    layers: Option<Layers>,
    loss: Loss,
) -> ModelDefinition {
    let buckets = pieces.num_inputs() / INPUTS;
    ModelDefinition::build(&model_inputs(pieces), |builder, nodes| {
        let (((((stm, nstm), stm_threats), nstm_threats), output_buckets), targets) = nodes;
        let mut l0 = builder.new_affine("l0", INPUTS * buckets, HIDDEN);
        if layers.is_some() {
            l0.init_with_effective_input_size(32);
        }
        if buckets > 1 {
            let l0f = builder.new_weights("l0f", (HIDDEN, INPUTS), InitSettings::Zeroed);
            l0.weights = l0.weights + l0f.repeat(buckets);
        }
        // Ni biais — celui des pièces suffit —, ni départ plus large : celui
        // d'une couche dense de cette taille, comme l'exemple.
        let l0t = builder.new_weights(
            "l0t",
            (HIDDEN, THREATS),
            InitSettings::Normal {
                mean: 0.0,
                stdev: (2.0 / THREATS as f32).sqrt(),
            },
        );
        let output = match layers {
            None => {
                let l1 = builder.new_affine("l1", 2 * HIDDEN, ARCH.output_buckets);
                let side = |pieces, threats| (l0.forward(pieces) + l0t.matmul(threats)).screlu();
                let hidden = side(stm, stm_threats).concat(side(nstm, nstm_threats));
                l1.forward(hidden).select(output_buckets)
            }
            Some(layers) => {
                let (inputs, outputs) = (layers.second_inputs(), ARCH.output_buckets);
                let l1 = builder.new_affine("l1", HIDDEN, outputs * layers.l1);
                let l2 = builder.new_affine("l2", inputs, outputs * layers.l2);
                let l3 = builder.new_affine("l3", layers.l2, outputs);
                let half = |pieces, threats, start: usize, end: usize| {
                    let sum = l0.slice(start, end).forward(pieces)
                        + l0t.slice_rows(start, end).matmul(threats);
                    sum.crelu()
                };
                let side = |pieces, threats| {
                    half(pieces, threats, 0, HIDDEN / 2) * half(pieces, threats, HIDDEN / 2, HIDDEN)
                };
                let hidden = side(stm, stm_threats).concat(side(nstm, nstm_threats));
                let first = l1.forward(hidden).select(output_buckets);
                let first = activate_first(first, layers.dual);
                let second = l2.forward(first).select(output_buckets).screlu();
                l3.forward(second).select(output_buckets)
            }
        };
        let loss: ModelNode = loss(output, targets);
        (
            Some(loss.reduce_sum_batch()),
            vec![("output".to_owned(), output)],
        )
    })
}

/// Ce que l'entraîneur écrit : le fichier du même réseau sans menaces, puis
/// une ligne de `HIDDEN` octets par menace ([`shallowred::nnue::Arch::bytes`]).
fn threat_format(layers: Option<Layers>) -> Result<Vec<SavedFormat>, String> {
    let qa = i16::try_from(QA).map_err(|_| "QA hors d'un i16")?;
    let mut format = saved_format(layers)?;
    format.push(SavedFormat::id("l0t").round().quantise::<i8>(qa));
    Ok(format)
}

/// L'entraîneur d'un réseau à menaces, à la place de `ValueTrainer`.
pub(crate) struct ThreatTrainer<I> {
    optimiser: Optimiser<ExecutionContext, AdamWOptimiser>,
    pieces: I,
    format: Vec<SavedFormat>,
    evaluator: Option<ModelEvaluator<ExecutionContext>>,
}

impl<I: SparseInputType<RequiredDataType = ChessBoard>> ThreatTrainer<I> {
    pub(crate) fn new(pieces: I, layers: Option<Layers>, loss: Loss) -> Result<Self, String> {
        let definition = definition(&pieces, layers, loss);
        let weights = ModelWeights::new(&definition, SEED);
        let device = Device::<ExecutionContext>::new(0).map_err(|e| format!("la carte : {e:?}"))?;
        let mut optimiser = Optimiser::new(definition, weights, device, AdamWParams::default())
            .map_err(|e| format!("l'optimiseur : {e:?}"))?;
        optimiser.set_params_for_weight(
            "l0t",
            AdamWParams {
                min_weight: -MAX_THREAT_WEIGHT,
                max_weight: MAX_THREAT_WEIGHT,
                ..Default::default()
            },
        );
        Ok(Self {
            optimiser,
            pieces,
            format: threat_format(layers)?,
            evaluator: None,
        })
    }
}

impl<I: SparseInputType<RequiredDataType = ChessBoard>> Trainer for ThreatTrainer<I> {
    fn limit(&mut self, id: &str, params: AdamWParams) {
        self.optimiser.set_params_for_weight(id, params);
    }

    fn resume(&mut self, path: &str) -> Result<(), String> {
        self.optimiser
            .load_from_checkpoint(&format!("{path}/optimiser_state"))
            .map_err(|e| format!("{path} : {e:?}"))
    }

    /// La boucle de `ValueTrainer::run`, à ses sorties et à ses fichiers près :
    /// les séances les relisent.
    fn train(
        &mut self,
        schedule: &TrainingSchedule<impl LrScheduler, impl WdlScheduler>,
        settings: &LocalSettings,
        reader: &impl DataReader<ChessBoard>,
    ) -> Result<(), String> {
        logger::clear_colours();
        println!("{}", logger::ansi("Training Preamble", "34;1"));
        schedule.display();
        settings.display();
        let threads = u8::try_from(settings.threads).map_err(|_| "--fils : 255 au plus")?;
        let mapper = make_mapper(
            &self.pieces,
            schedule.eval_scale,
            schedule.wdl_scheduler.clone(),
        );
        let loader = ReadMapLoader::new(reader.clone(), mapper, threads);
        std::fs::create_dir_all(settings.output_directory)
            .map_err(|e| format!("{} : {e}", settings.output_directory))?;

        let losses = RefCell::new(Vec::new());
        let (mut sum, mut count) = (0.0, 0.0);
        let format = &self.format;
        run::train(
            &mut self.optimiser,
            run::TrainingSchedule {
                steps: schedule.steps,
                log_rate: 128,
                lr_schedule: schedule.lr_scheduler.clone().boxed(),
            },
            loader,
            |_, step, error| {
                sum += error;
                count += 1.0;
                if step.batch().is_multiple_of(32) {
                    let mean = sum / f32::min(count, step.batches_per_superbatch() as f32);
                    losses
                        .borrow_mut()
                        .push((step.superbatch(), step.batch(), mean));
                    (sum, count) = (0.0, 0.0);
                }
            },
            |optimiser, step| {
                let superbatch = step.superbatch();
                if schedule.should_save(superbatch) {
                    let name = format!("{}-{superbatch}", schedule.net_id());
                    let path = format!("{}/{name}", settings.output_directory);
                    save_to_checkpoint(optimiser, format, &path);
                    write_losses(&format!("{path}/log.txt"), &losses.borrow());
                    println!("Saved [{}]", logger::ansi(name, 31));
                }
            },
        )
        .map_err(|e| format!("l'entraînement : {e:?}"))
    }

    fn evaluate(&mut self, fen: &str) -> Result<f32, String> {
        let position: ChessBoard = format!("{fen} | 0 | 0.0").parse()?;
        let mapper = make_mapper(&self.pieces, 1.0, ConstantWDL { value: 1.0 });
        let error = |e| format!("l'évaluation : {e:?}");
        let batch = mapper
            .map(&[position], Step::default(), 1)
            .to_device(&self.optimiser.device())
            .map_err(error)?;
        let evaluator = match &mut self.evaluator {
            Some(evaluator) => evaluator,
            empty => {
                let mut evaluator =
                    ModelEvaluator::new(self.optimiser.definition(), self.optimiser.device())
                        .map_err(error)?;
                evaluator
                    .load_device_weights(self.optimiser.weights())
                    .map_err(error)?;
                empty.insert(evaluator)
            }
        };
        let outputs = evaluator.evaluate(&batch).map_err(error)?;
        let output = outputs.get("output").ok_or("aucune sortie")?;
        let value = output.to_host().map_err(error)?;
        value
            .f32()
            .first()
            .copied()
            .ok_or_else(|| "sortie vide".into())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bullet_compiler::tensor::TValue;
    use bullet_lib::game::inputs::ChessBucketsMirrored;
    use bullet_trainer::model::ModelFunctionDefinition;
    use cozy_chess::Board;
    use shallowred::nnue::{Arch, KING_BUCKETS_4, Network, QB, QL1, SCALE};

    use super::*;
    use crate::{FENS, LossPower};

    /// xorshift64 : des poids tirés au sort, toujours les mêmes.
    struct Rng(u64);

    impl Rng {
        /// Uniforme dans `[-bound, bound]`, sur la grille `1 / quantum`.
        fn on_grid(&mut self, bound: i32, quantum: i32) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            let span = 2 * bound as u64 + 1;
            ((self.0 % span) as i32 - bound) as f32 / quantum as f32
        }
    }

    /// Quatre seaux de roi, pour que les tests restent légers ; les seaux de
    /// sortie sont ceux du moteur, que les types fixent.
    fn arch(layers: Option<Layers>) -> Arch {
        Arch {
            king_buckets: Some(KING_BUCKETS_4),
            threats: true,
            layers,
            ..ARCH
        }
    }

    fn pieces() -> ChessBucketsMirrored {
        ChessBucketsMirrored::new(KING_BUCKETS_4.map(usize::from))
    }

    const LAYERS: [Option<Layers>; 3] = [None, Some(layers(false)), Some(layers(true))];

    /// Les couches de nos réseaux, à l'une ou l'autre activation.
    const fn layers(dual: bool) -> Layers {
        Layers {
            l1: 16,
            l2: 32,
            dual,
        }
    }

    /// Des poids tirés sur la grille de leur quantification : le fichier ne
    /// perd rien, et ce qui sépare le moteur du graphe se réduit à ses
    /// troncatures.
    fn weights(definition: &ModelDefinition, seed: u64, layers: Option<Layers>) -> ModelWeights {
        let mut rng = Rng(seed);
        let mut weights = ModelWeights::zeroed(definition);
        let output = if layers.is_some() { QL1 } else { QB };
        let sizes: Vec<_> = weights
            .iter()
            .map(|(id, value)| (id.clone(), value.values.size()))
            .collect();
        for (id, size) in sizes {
            let (bound, quantum) = match id.as_str() {
                "l0w" | "l0f" | "l0b" | "l0t" => (60, QA),
                "l1w" => (output / 4, output),
                "l1b" if layers.is_none() => (QA * QB / 4, QA * QB),
                _ => (300, 1_000),
            };
            let values = (0..size).map(|_| rng.on_grid(bound, quantum)).collect();
            assert!(weights.set(&id, TValue::F32(values)), "{id}");
        }
        weights
    }

    /// Calcule un graphe de bullet sur le processeur : rend toutes ses
    /// sorties, par leur nœud.
    fn compute(
        definition: &ModelDefinition,
        function: &ModelFunctionDefinition,
        weights: &ModelWeights,
        inputs: &BTreeMap<String, TValue>,
    ) -> BTreeMap<usize, TValue> {
        let ir = definition.ir();
        let weights = ir
            .weights()
            .iter()
            .map(|(id, (name, _))| (id, weights.get(name).values.clone()));
        let inputs = ir
            .inputs()
            .iter()
            .map(|(id, name)| (id, inputs[name].clone()));
        // Une entrée que ce graphe ne lit pas — la cible, à l'aller — n'y est
        // plus après son optimisation.
        let seeds: BTreeMap<_, _> = weights
            .chain(inputs)
            .map(|(id, value)| (function.map()[id], value))
            .filter(|(id, _)| function.ir().get_node(*id).is_ok())
            .collect();
        let values = function.ir().evaluate(seeds);
        let values = values.expect("le graphe se calcule").expect("des sorties");
        let wanted = definition
            .outputs()
            .iter()
            .map(|(id, _)| *id)
            .chain(definition.loss());
        wanted
            .enumerate()
            .filter_map(|(rank, id)| Some((rank, values.get(&function.map()[&id])?.clone())))
            .collect()
    }

    /// Un lot préparé comme pour la carte, chaque liste d'entrées remplie de
    /// −1 après sa fin : les noyaux de la carte s'arrêtent au premier
    /// (`SpMM`, `crates/gpu/src/pointwise/write.rs`), le calcul sur processeur
    /// le saute et lirait la suite.
    fn batch(positions: &[ChessBoard]) -> BTreeMap<String, TValue> {
        let mut inputs = make_mapper(&pieces(), SCALE as f32, ConstantWDL { value: 0.5 })
            .map(positions, Step::default(), 1)
            .inputs
            .clone();
        for value in inputs.values_mut() {
            let TValue::I32(indices) = value else {
                continue;
            };
            let slots = indices.len() / positions.len();
            for list in indices.chunks_exact_mut(slots) {
                if let Some(end) = list.iter().position(|&index| index < 0) {
                    list[end..].fill(-1);
                }
            }
        }
        inputs
    }

    fn position(fen: &str, score: i16, result: &str) -> ChessBoard {
        format!("{fen} | {score} | {result}").parse().unwrap()
    }

    /// De bout en bout, sans carte : les poids de l'entraîneur, écrits par son
    /// format, relus par le chargeur du moteur, rendent au moteur
    /// l'évaluation que le GRAPHE de l'entraîneur rend. Une entrée mal
    /// indexée, une ligne mal rangée, une borne d'écart entre les deux
    /// donneraient des centaines de centièmes.
    #[test]
    fn le_moteur_evalue_un_reseau_a_menaces_comme_l_entraineur() {
        for layers in LAYERS {
            let definition = definition(&pieces(), layers, LossPower::Two.function());
            let forward = definition.lower_forward(1).unwrap();
            let trained = weights(&definition, 0xB117, layers);
            let bytes = trained
                .to_quantised_buffer(&threat_format(layers).unwrap(), true)
                .unwrap();
            let network = Network::from_bytes_with(&bytes, arch(layers)).unwrap();
            let mut without = trained.clone();
            assert!(without.set("l0t", TValue::F32(vec![0.0; HIDDEN * THREATS])));
            let evaluate = |weights: &ModelWeights, fen: &str| {
                let inputs = batch(&[position(fen, 0, "0.0")]);
                let outputs = compute(&definition, &forward, weights, &inputs);
                SCALE as f32 * outputs[&0].f32()[0]
            };
            let mut moved = 0;
            for fen in FENS {
                let board: Board = fen.parse().unwrap();
                let engine = network.evaluate(&network.refresh(&board), &board);
                let trainer = evaluate(&trained, fen);
                assert!(
                    (engine as f32 - trainer).abs() <= 2.0,
                    "{fen} : le moteur dit {engine}, l'entraîneur {trainer}, couches {layers:?}"
                );
                moved += usize::from((trainer - evaluate(&without, fen)).abs() > 20.0);
            }
            // Le témoin : les menaces pèsent dans ce que les deux lisent. Une
            // finale de rois et de pions n'en a aucune.
            assert!(
                moved >= 5,
                "{moved} évaluations déplacées, couches {layers:?}"
            );
        }
    }

    /// La même confrontation, la première couche dense réduite à huit bits,
    /// comme elle joue : avec menaces, puis dans le fichier du même réseau sans
    /// elles. Ce qui sépare le moteur du graphe est alors l'arrondi des
    /// activations et des poids ; une échelle, un groupe ou une sortie mal
    /// rangés donneraient des centaines de centièmes.
    ///
    /// Chaque position se juge sur la médiane de cinq tirages : sur un seul,
    /// l'arrondi d'un réseau au hasard dépasse la borne plus souvent qu'il ne
    /// la tient, à toute largeur, et le test passait par sa graine
    /// (J-2026-12-31-F). Une faute de rangement, elle, est de tous les tirages.
    #[test]
    fn le_moteur_a_huit_bits_evalue_les_couches_comme_l_entraineur() {
        std::thread::scope(|scope| {
            for layers in &LAYERS[1..] {
                scope.spawn(|| confront_in_bytes(*layers));
            }
        });
    }

    /// Une forme de couches, à huit bits, contre son graphe.
    fn confront_in_bytes(layers: Option<Layers>) {
        const DRAWS: usize = 5;
        let definition = definition(&pieces(), layers, LossPower::Two.function());
        let forward = definition.lower_forward(1).unwrap();
        let pieces_only = Arch {
            threats: false,
            ..arch(layers)
        };
        // Par cas, par position : l'écart au graphe à chaque tirage, celui
        // d'un graphe au seau abîmé, et la taille de l'évaluation.
        let mut seen = vec![vec![[const { Vec::new() }; 3]; FENS.len()]; 2];
        for draw in 0..DRAWS {
            let trained = weights(&definition, 0x8B17 + draw as u64, layers);
            let mut without = trained.clone();
            assert!(without.set("l0t", TValue::F32(vec![0.0; HIDDEN * THREATS])));
            let cases = [
                (&trained, threat_format(layers), arch(layers)),
                (&without, saved_format(layers), pieces_only),
            ];
            for ((weights, format, arch), seen) in cases.into_iter().zip(&mut seen) {
                let bytes = weights.to_quantised_buffer(&format.unwrap(), true).unwrap();
                let network = Network::from_bytes_with(&bytes, arch).unwrap().in_bytes();
                // Le témoin : les sorties d'un seul seau décalées d'un rang.
                let mut shifted = weights.clone();
                let mut values = weights.get("l1w").values.f32().to_vec();
                let l1 = layers.unwrap().l1;
                for column in values.chunks_exact_mut(l1 * ARCH.output_buckets) {
                    let last = column.len() - l1;
                    column[last..].rotate_left(1);
                }
                assert!(shifted.set("l1w", TValue::F32(values)));
                for (fen, seen) in FENS.iter().zip(seen) {
                    let board: Board = fen.parse().unwrap();
                    let engine = network.evaluate(&network.refresh(&board), &board) as f32;
                    let inputs = batch(&[position(fen, 0, "0.0")]);
                    let trainer = |weights: &ModelWeights| {
                        SCALE as f32 * compute(&definition, &forward, weights, &inputs)[&0].f32()[0]
                    };
                    let right = trainer(weights);
                    seen[0].push((engine - right).abs());
                    seen[1].push((engine - trainer(&shifted)).abs());
                    seen[2].push(right.abs());
                }
            }
        }
        let median = |values: &mut Vec<f32>| {
            values.sort_unstable_by(f32::total_cmp);
            values[values.len() / 2]
        };
        for seen in &mut seen {
            let mut columns = [const { Vec::new() }; 3];
            for position in seen {
                for (column, values) in columns.iter_mut().zip(position) {
                    column.push(median(values));
                }
            }
            let middle = columns.each_mut().map(median);
            let worst = columns.each_ref().map(|column| column[column.len() - 1]);
            println!("écart, témoin, taille : médianes {middle:?}, pires {worst:?}, {layers:?}");
            // Le tiers du critère qui juge un vrai réseau ; mal rangé, l'écart
            // serait de l'ordre de l'évaluation elle-même.
            assert!(middle[0] <= 5.0 && worst[0] <= 16.0 && middle[2] > 30.0);
            assert!(worst[1] > 16.0, "un seau mal rangé ne se verrait pas");
        }
    }

    /// Pourquoi la double activation : une sortie de la première couche dense
    /// négative sur tout un lot ne reçoit aucun gradient par `SCReLU`, et en
    /// garde un par son carré. La première sortie de chaque seau est tenue sous
    /// zéro par son biais ; les autres servent de témoin.
    #[test]
    fn une_sortie_negative_partout_n_apprend_que_par_son_carre() {
        for dual in [false, true] {
            let definition = definition(&pieces(), Some(layers(dual)), LossPower::Two.function());
            let lot: Vec<ChessBoard> = FENS[..8]
                .iter()
                .map(|fen| position(fen, 300, "1.0"))
                .collect();
            let (backward, gradients) = definition
                .lower_backward(&Default::default(), lot.len())
                .unwrap();
            let mut trained = weights(&definition, 0xDEAD, Some(layers(dual)));
            let mut bias = trained.get("l1b").values.f32().to_vec();
            for (unit, bias) in bias.iter_mut().enumerate() {
                *bias = if unit % 16 == 0 { -0.9 } else { 0.4 };
            }
            assert!(trained.set("l1b", TValue::F32(bias)));
            let quiet = trained.get("l1w").values.f32().iter().map(|w| w / 100.0);
            let quiet = quiet.collect();
            assert!(trained.set("l1w", TValue::F32(quiet)));
            let (inputs, ir) = (batch(&lot), definition.ir());
            let mut seeds = BTreeMap::new();
            for (node, (name, _)) in ir.weights() {
                seeds.insert(backward.map()[node], trained.get(name).values.clone());
            }
            for (node, name) in ir.inputs() {
                seeds.insert(backward.map()[node], inputs[name].clone());
            }
            let values = backward.ir().evaluate(seeds).unwrap().unwrap();
            let id = ir.weights().iter().find(|(_, (name, _))| name == "l1b");
            let gradient = values[&gradients[id.unwrap().0]].f32();
            let total = |first: bool| -> f32 {
                let units = gradient.iter().enumerate();
                let kept = units.filter(|(unit, _)| (unit % 16 == 0) == first);
                kept.map(|(_, g)| g.abs()).sum()
            };
            assert!(total(false) > 0.0, "les autres apprennent, dual {dual}");
            assert_eq!(total(true) > 0.0, dual, "la sortie négative, dual {dual}");
        }
    }

    /// La passe arrière se compile et apprend : quelques pas de descente sur
    /// les SEULS poids des menaces, calculés sur le processeur, font baisser
    /// la perte d'un petit lot.
    #[test]
    fn le_gradient_des_menaces_fait_baisser_la_perte() {
        for layers in LAYERS {
            let definition = definition(&pieces(), layers, LossPower::Two.function());
            let lot: Vec<ChessBoard> = FENS[..8]
                .iter()
                .zip([900, -900].into_iter().cycle())
                .map(|(fen, score)| position(fen, score, if score > 0 { "1.0" } else { "0.0" }))
                .collect();
            let (backward, gradients) = definition
                .lower_backward(&Default::default(), lot.len())
                .unwrap();
            let id = *definition
                .ir()
                .weights()
                .iter()
                .find(|(_, (name, _))| name == "l0t")
                .unwrap()
                .0;
            let inputs = batch(&lot);
            let mut trained = weights(&definition, 0x1EA2, layers);
            let mut losses = Vec::new();
            for _ in 0..4 {
                let ir = definition.ir();
                let mut seeds = BTreeMap::new();
                for (node, (name, _)) in ir.weights() {
                    seeds.insert(backward.map()[node], trained.get(name).values.clone());
                }
                for (node, name) in ir.inputs() {
                    seeds.insert(backward.map()[node], inputs[name].clone());
                }
                let values = backward.ir().evaluate(seeds).unwrap().unwrap();
                let loss = &values[&backward.map()[&definition.loss().unwrap()]];
                losses.push(loss.f32()[0]);
                let gradient = values[&gradients[&id]].f32();
                let norm = gradient.iter().map(|g| g * g).sum::<f32>().sqrt();
                assert!(norm.is_finite() && norm > 0.0, "gradient {norm}");
                let moved = trained.get("l0t").values.f32().iter().zip(gradient);
                let moved = moved.map(|(weight, g)| weight - 0.3 * g / norm).collect();
                assert!(trained.set("l0t", TValue::F32(moved)));
            }
            assert!(
                losses.windows(2).all(|pair| pair[1] < pair[0]),
                "{losses:?}, couches {layers:?}"
            );
        }
    }

    /// Les entrées préparées pour un lot : celles des pièces par bullet, celles
    /// des menaces par le moteur, chaque liste fermée par −1, et la cible de
    /// `ValueTrainer`.
    #[test]
    fn un_lot_porte_les_entrees_du_moteur_et_la_cible_de_bullet() {
        let fens = [FENS[1], FENS[7]];
        let positions = fens.map(|fen| position(fen, 200, "1.0"));
        let inputs = batch(&positions);
        let TValue::I32(ours) = &inputs["stm_threats"] else {
            panic!("des indices");
        };
        let TValue::I32(theirs) = &inputs["nstm_threats"] else {
            panic!("des indices");
        };
        let slot = |values: &[i32], rank: usize| -> Vec<i32> {
            let values = &values[rank * MAX_THREATS..][..MAX_THREATS];
            let end = values.iter().position(|&value| value == -1).unwrap();
            let mut values = values[..end].to_vec();
            values.sort_unstable();
            values
        };
        for (rank, fen) in fens.iter().enumerate() {
            let board: Board = fen.parse().unwrap();
            let expected = |side: Color| {
                let view = View::new(side, board.king(side));
                let mut rows = Vec::new();
                threats::active(&Pieces::of(&board), |threat| {
                    rows.push(threat.feature(view) as i32);
                });
                rows.sort_unstable();
                rows
            };
            let us = board.side_to_move();
            assert_eq!(slot(ours, rank), expected(us), "{fen}");
            assert_eq!(slot(theirs, rank), expected(!us), "{fen}");
            assert!(expected(us).len() > 20, "{fen}");
        }
        // La même position, l'un puis l'autre au trait : les deux listes
        // s'échangent.
        assert_eq!(slot(ours, 0), slot(theirs, 1));
        // À moitié le résultat, à moitié le score, que le format compte du
        // point de vue des Blancs.
        let score = |score: f32| 1.0 / (1.0 + (-score / SCALE as f32).exp());
        let targets = inputs["targets"].f32();
        assert!((targets[0] - (0.5 + 0.5 * score(200.0))).abs() < 1e-6);
        assert!((targets[1] - 0.5 * score(-200.0)).abs() < 1e-6);
    }

    /// Une position qui déborderait sa place perd des menaces et n'arrête pas
    /// l'entraînement.
    #[test]
    fn une_liste_pleine_s_arrete_a_sa_place() {
        let (mut ours, mut theirs) = ([7; 3], [7; 3]);
        let mut slots = Slots {
            ours: &mut ours,
            theirs: &mut theirs,
            count: 0,
        };
        for value in 0..5 {
            slots.push(value, 10 + value);
        }
        slots.close();
        assert_eq!((ours, theirs), ([0, 1, 2], [10, 11, 12]));
    }
}
