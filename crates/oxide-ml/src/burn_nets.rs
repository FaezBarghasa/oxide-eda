//! Burn-stack local neural inference — net-criticality classification.
//!
//! Pillar 2 of the `iced-ai-tools` skill: **local AI execution**. A small
//! MLP (8 features → 12 ReLU hidden units → 5 classes) runs entirely
//! in-process on the `ndarray` CPU backend — no Python, no cloud, no GPU
//! requirement, and no wgpu duplication (AGENTS.md §1 single-wgpu gate).
//! Every Oxide window classifies net criticality offline, and the
//! NetClasses panel renders the proposals.
//!
//! # Determinism contract
//!
//! - Every weight is filled from an index-seeded LCG ([`lcg_fill`]) —
//!   no RNG state anywhere, so two runs on any machine produce
//!   identical weights.
//! - Training is full-batch Adam over the embedded [`corpus`] with a
//!   fixed epoch count — no sampling, no shuffling, no time dependence.
//! - [`propose_net_classes`] memoises the trained net in a `OnceLock`,
//!   so the GUI and every test share one deterministic model per
//!   process.
//!
//! # Why a classifier and not a generative model
//!
//! Net criticality (ground vs power vs differential vs high-speed vs
//! general) drives F5 net colours, XSignals grouping hints, and the
//! NetClasses rule profile — exactly the judgement a new engineer gets
//! wrong on their first board. A 5-class MLP over 8 board-derived
//! features is the smallest model that earns its keep, and it is small
//! enough to train in milliseconds at boot, which is why no checkpoint
//! file ships.

use std::sync::OnceLock;

use burn::module::{Module, Param};
use burn::nn::loss::CrossEntropyLossConfig;
use burn::nn::{Linear, Relu};
use burn::optim::{AdamConfig, GradientsParams};
use burn::tensor::{Device, Int, Tensor, TensorData};
use oxide_types::pcb::PcbBoard;
use serde::{Deserialize, Serialize};

/// Input feature count — see [`extract_features`].
pub const FEATURE_COUNT: usize = 8;
/// Output class count — see [`NetClass`].
pub const CLASS_COUNT: usize = 5;
/// Hidden-layer width. Deliberately small: the corpus is ~60 samples
/// and inference must stay sub-millisecond per net.
pub const HIDDEN_WIDTH: usize = 12;
/// Fixed training epochs — part of the determinism contract, not a knob.
const TRAIN_EPOCHS: usize = 400;
/// Fixed Adam learning rate — part of the determinism contract.
const TRAIN_LEARNING_RATE: f64 = 0.05;

/// The five net-criticality classes the Burn classifier predicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NetClass {
    /// `GND` / `Earth` / chassis return nets.
    Ground,
    /// Rails (`+3V3`, `+12V`, `VCC`, …).
    Power,
    /// Matched `_P`/`_N` pairs (DDR, LVDS, USB, Ethernet…).
    Differential,
    /// Clocks and fast single-ended buses (DDR strobes, reference clocks…).
    HighSpeed,
    /// Everything else — the default bucket, including analog chains.
    General,
}

impl NetClass {
    /// All classes in output-index order.
    pub const ALL: [NetClass; CLASS_COUNT] = [
        NetClass::Ground,
        NetClass::Power,
        NetClass::Differential,
        NetClass::HighSpeed,
        NetClass::General,
    ];

    /// Human-readable label for panels and reports.
    pub fn label(self) -> &'static str {
        match self {
            NetClass::Ground => "Ground",
            NetClass::Power => "Power rail",
            NetClass::Differential => "Differential pair",
            NetClass::HighSpeed => "High-speed",
            NetClass::General => "General",
        }
    }

    /// Stable output-layer index.
    pub fn index(self) -> usize {
        match self {
            NetClass::Ground => 0,
            NetClass::Power => 1,
            NetClass::Differential => 2,
            NetClass::HighSpeed => 3,
            NetClass::General => 4,
        }
    }

    /// Inverse of [`NetClass::index`].
    pub fn from_index(index: usize) -> NetClass {
        NetClass::ALL
            .get(index)
            .copied()
            .unwrap_or(NetClass::General)
    }
}

/// One Burn proposal for one net, as rendered by the NetClasses panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetProposal {
    /// Net name exactly as written on the board.
    pub net: String,
    /// Predicted criticality class.
    pub class: NetClass,
    /// Confidence in `(0, 1)` — a sigmoid of the top-1 vs top-2 logit
    /// margin, so a near-tie reads ~0.5 and a clear call reads toward 1.
    pub confidence: f32,
}

/// The 8-dim feature vector extracted from one net of one board.
///
/// Every component is normalised to `0..=1` so the seeded init and the
/// Adam step see a well-conditioned input space.
#[derive(Debug, Clone, PartialEq)]
pub struct NetFeatures {
    /// Name looks like a rail (`+3V3`, `VCC`, …).
    pub power_like: f32,
    /// Name looks like a return (`GND`, `Earth`, chassis…).
    pub ground_like: f32,
    /// Name looks like a matched pair (`_P`/`_N`/`_DIFF`).
    pub diff_like: f32,
    /// Name looks like an analog/RF chain (`VCO`, `RF`, `ANT`, …).
    pub analog_like: f32,
    /// Pads referencing the net / 32, clamped.
    pub fanout_norm: f32,
    /// Longest segment length / 100 mm, clamped.
    pub length_norm: f32,
    /// Segment count / 16, clamped.
    pub segment_count_norm: f32,
    /// Copper layer count / 8, clamped.
    pub layer_count_norm: f32,
}

impl NetFeatures {
    /// Flattened row for the Burn tensor.
    pub fn to_vec(&self) -> Vec<f32> {
        vec![
            self.power_like,
            self.ground_like,
            self.diff_like,
            self.analog_like,
            self.fanout_norm,
            self.length_norm,
            self.segment_count_norm,
            self.layer_count_norm,
        ]
    }
}

/// Extract the 8-dim feature vector for the net `net_number`/`net_name`.
///
/// Pure function over board geometry + naming — no document state, no
/// IO, so it is unit-testable without a running app.
pub fn extract_features(board: &PcbBoard, net_number: u32, net_name: &str) -> NetFeatures {
    let upper = net_name.to_uppercase();

    let power_like = upper.starts_with('+') || NAME_TOKENS_POWER.iter().any(|t| upper.contains(t));
    let ground_like = upper == "GND" || NAME_TOKENS_GROUND.iter().any(|t| upper.contains(t));
    let diff_like = upper.ends_with("_P") || upper.ends_with("_N") || upper.contains("_DIFF");
    let analog_like = NAME_TOKENS_ANALOG.iter().any(|t| upper.contains(t));

    // Fanout: pads across every footprint that reference this net.
    let fanout = board.footprints.iter().fold(0usize, |acc, fp| {
        acc + fp
            .pads
            .iter()
            .filter(|pad| {
                pad.net
                    .as_ref()
                    .is_some_and(|pad_net| pad_net.number == net_number)
            })
            .count()
    });

    // Routing geometry: segments carrying this net.
    let (segment_count, max_length) =
        board
            .segments
            .iter()
            .fold((0usize, 0.0f64), |(count, longest), seg| {
                if seg.net != net_number {
                    return (count, longest);
                }
                let dx = seg.end.x - seg.start.x;
                let dy = seg.end.y - seg.start.y;
                (count + 1, longest.max((dx * dx + dy * dy).sqrt()))
            });

    NetFeatures {
        power_like: f32::from(power_like),
        ground_like: f32::from(ground_like),
        diff_like: f32::from(diff_like),
        analog_like: f32::from(analog_like),
        fanout_norm: (fanout as f32 / 32.0).clamp(0.0, 1.0),
        length_norm: (max_length as f32 / 100.0).clamp(0.0, 1.0),
        segment_count_norm: (segment_count as f32 / 16.0).clamp(0.0, 1.0),
        layer_count_norm: (board.layers.len() as f32 / 8.0).clamp(0.0, 1.0),
    }
}

const NAME_TOKENS_POWER: &[&str] = &["3V3", "5V", "12V", "VCC", "VBB", "VAA", "VEE", "VREF"];
const NAME_TOKENS_GROUND: &[&str] = &["GND", "EARTH", "CHASSIS", "SHIELD", "PGND"];
const NAME_TOKENS_ANALOG: &[&str] = &["VCO", "VCF", "VCA", "OSC", "RF", "ANT", "ANA", "LO", "MIX"];

/// Deterministic pseudo-random weight fill (Knuth LCG).
///
/// Every weight in [`NetCriticalityNet::train`] comes from this formula
/// — index-seeded, machine-independent, no RNG state — which is half of
/// the module's determinism contract. `scale` applies a fan-in-scaled
/// magnitude (Xavier-style) so the first forward pass is well
/// conditioned.
fn lcg_fill(count: usize, seed: u64, scale: f32) -> Vec<f32> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            // Top 32 bits of the LCG state — the low bits are the
            // correlated ones. Dividing by `u32::MAX` maps them onto
            // [0, 1); shifting 33 instead would halve the range and
            // silently make every weight negative (ReLU death).
            let unit = (state >> 32) as f32 / u32::MAX as f32;
            (unit * 2.0 - 1.0) * scale
        })
        .collect()
}

/// A two-layer MLP: `Linear(8→12) → ReLU → Linear(12→5)`.
///
/// Burn 0.22 made the backend a runtime device, so the module carries no
/// backend type parameter; this crate pins it to the NdArray CPU device
/// because determinism (and headless CI) is the point. `forward` is an
/// inherent method — Burn's `Module` derive owns the trait surface
/// (`collect_devices`/`fork`/`to_device`/`train`).
#[derive(Debug, Module)]
pub struct NetCriticalityNet {
    hidden: Linear,
    relu: Relu,
    output: Linear,
}

impl NetCriticalityNet {
    /// The Flex CPU device every Oxide-side Burn call uses.
    ///
    /// Burn 0.22 deprecates `burn-ndarray` in favour of the pure-Rust
    /// `burn-flex` backend; the CLI/CI story is identical — one device,
    /// no GPU, no wgpu duplication.
    ///
    /// `.autodiff()` is the runtime tracking switch: every tensor built
    /// on this device is a tracked leaf, which is what lets
    /// `loss.backward()` record gradients for the weights. Burn's own
    /// optimizer tests do exactly this (`Device::default().autodiff()`);
    /// without it the gradients are all zero and Adam never moves.
    fn device() -> Device {
        Device::flex().autodiff()
    }

    /// Build **and train** the network from the embedded corpus.
    ///
    /// Deterministic end to end: every weight comes from the index-hash
    /// LCG [`lcg_fill`] (no RNG state anywhere), training is full-batch
    /// Adam over [`corpus`] with a fixed epoch count, and no sampling or
    /// shuffling is involved. Two calls in the same or different
    /// processes produce identical weights — asserted by
    /// `burn_nets_test::determinism`.
    pub fn train() -> Self {
        let device = Self::device();
        let mut net = Self::untrained(&device);

        let mut optim = AdamConfig::new().init();
        let loss = CrossEntropyLossConfig::new().init(&device);

        let samples = corpus();
        let flat_inputs: Vec<f32> = samples
            .iter()
            .flat_map(|(features, _)| features.to_vec())
            .collect();
        let inputs = Tensor::from_data(
            TensorData::new(flat_inputs, [samples.len(), FEATURE_COUNT]),
            &device,
        )
        .require_grad();
        let targets = Tensor::<_, Int>::from_data(
            TensorData::new(
                samples
                    .iter()
                    .map(|(_, class)| class.index() as i64)
                    .collect::<Vec<_>>(),
                [samples.len()],
            ),
            &device,
        );

        for _ in 0..TRAIN_EPOCHS {
            let logits = net.forward(inputs.clone());
            let loss_value = loss.forward(logits, targets.clone());
            let grads = GradientsParams::from_grads(loss_value.backward(), &net);
            net = optim.step(TRAIN_LEARNING_RATE, net, grads);
        }

        net
    }

    /// The LCG-initialised, **untrained** network.
    ///
    /// Exposed so probes (and any consumer bringing its own training
    /// loop) can start from the same deterministic init [`train`] uses.
    pub fn untrained(device: &Device) -> Self {
        // Deterministic init: LCG-filled weights, zero biases. This is
        // why the module never calls `LinearConfig::init` — its random
        // draw would need a seeded backend RNG, and an LCG formula is
        // deterministic across machines by construction.
        let linear = |d_in: usize, d_out: usize, seed: u64| Linear {
            weight: Param::from_tensor(
                Tensor::from_data(
                    TensorData::new(
                        lcg_fill(d_in * d_out, seed, 1.0 / (d_in as f32).sqrt()),
                        [d_in, d_out],
                    ),
                    &device.clone(),
                )
                .require_grad(),
            ),
            bias: Some(Param::from_tensor(Tensor::zeros([d_out], &device.clone()))),
        };

        NetCriticalityNet {
            hidden: linear(FEATURE_COUNT, HIDDEN_WIDTH, 0xADED_BEEF),
            relu: Relu::new(),
            output: linear(HIDDEN_WIDTH, CLASS_COUNT, 0xC0FF_EE12),
        }
    }

    /// Forward one feature row → logits ([`CLASS_COUNT`] floats).
    pub fn logits(&self, features: &NetFeatures) -> Vec<f32> {
        let device = Self::device();
        let input = Tensor::from_data(
            TensorData::new(features.to_vec(), [1, FEATURE_COUNT]),
            &device,
        );
        let logits = self.forward(input);
        logits.into_data().try_to_vec::<f32>().unwrap_or_default()
    }

    /// Forward one feature row → `(class, confidence)`.
    pub fn classify(&self, features: &NetFeatures) -> (NetClass, f32) {
        classify_logits(&self.logits(features))
    }

    /// Stable fingerprint of every weight value — the determinism test
    /// compares these across two independent training runs.
    pub fn weights_hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut feed = |values: Vec<f32>| {
            for value in values {
                hash ^= value.to_bits() as u64;
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        };
        feed(
            self.hidden
                .weight
                .val()
                .into_data()
                .try_to_vec::<f32>()
                .unwrap_or_default(),
        );
        if let Some(bias) = &self.hidden.bias {
            feed(
                bias.val()
                    .into_data()
                    .try_to_vec::<f32>()
                    .unwrap_or_default(),
            );
        }
        feed(
            self.output
                .weight
                .val()
                .into_data()
                .try_to_vec::<f32>()
                .unwrap_or_default(),
        );
        if let Some(bias) = &self.output.bias {
            feed(
                bias.val()
                    .into_data()
                    .try_to_vec::<f32>()
                    .unwrap_or_default(),
            );
        }
        hash
    }
}

impl NetCriticalityNet {
    /// Inherent forward — Burn convention, not a trait method.
    pub fn forward(&self, input: Tensor<2>) -> Tensor<2> {
        let hidden = self.hidden.forward(input);
        let activated = self.relu.forward(hidden);
        self.output.forward(activated)
    }
}

/// Argmax over logits → `(class, sigmoid-margin confidence)`.
///
/// Confidence is `1 / (1 + exp(-(top1 - top2)))`: a clear call reads
/// toward 1, a near-tie reads ~0.5, and a degenerate logit vector never
/// divides by zero.
fn classify_logits(logits: &[f32]) -> (NetClass, f32) {
    let mut ranked: Vec<(usize, f32)> = logits.iter().enumerate().map(|(i, v)| (i, *v)).collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top = ranked.first().map(|(i, _)| *i).unwrap_or(0);
    let margin = ranked
        .first()
        .zip(ranked.get(1))
        .map(|((_, first), (_, second))| first - second)
        .unwrap_or(0.0);
    let confidence = 1.0 / (1.0 + (-margin).exp());
    (NetClass::from_index(top), confidence)
}

/// Propose a criticality class for **every net** on `board`, sorted by
/// confidence (most certain first), then by net name.
///
/// This is the GUI-facing entry point: `panel_ctx` sync calls it with
/// the active PCB snapshot and the NetClasses panel renders the rows.
pub fn propose_net_classes(board: &PcbBoard) -> Vec<NetProposal> {
    static TRAINED: OnceLock<NetCriticalityNet> = OnceLock::new();
    let net = TRAINED.get_or_init(NetCriticalityNet::train);

    let mut proposals: Vec<NetProposal> = board
        .nets
        .iter()
        .map(|net_def| {
            let features = extract_features(board, net_def.number, &net_def.name);
            let (class, confidence) = net.classify(&features);
            NetProposal {
                net: net_def.name.clone(),
                class,
                confidence,
            }
        })
        .collect();

    proposals.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.net.cmp(&b.net))
    });
    proposals
}

/// Classify a single feature row against the memoised trained net.
pub fn classify_features(features: &NetFeatures) -> (NetClass, f32) {
    static TRAINED: OnceLock<NetCriticalityNet> = OnceLock::new();
    TRAINED
        .get_or_init(NetCriticalityNet::train)
        .classify(features)
}

// ── Embedded training corpus ─────────────────────────────────────────────
//
// Hand-built samples covering the naming + geometry patterns real boards
// carry: rails, returns, matched pairs, clocks, analog RF chains, and
// plain signals at varied fanout/length. ~60 samples is enough for a
// 8→12→5 MLP to separate five classes cleanly; the accuracy test asserts
// it does.

/// Build a feature row from name + board-shape shorthand.
fn features(
    name: &str,
    fanout: usize,
    length_mm: f64,
    segments: usize,
    layers: usize,
) -> NetFeatures {
    let upper = name.to_uppercase();
    NetFeatures {
        power_like: f32::from(
            upper.starts_with('+') || NAME_TOKENS_POWER.iter().any(|t| upper.contains(t)),
        ),
        ground_like: f32::from(
            upper == "GND" || NAME_TOKENS_GROUND.iter().any(|t| upper.contains(t)),
        ),
        diff_like: f32::from(
            upper.ends_with("_P") || upper.ends_with("_N") || upper.contains("_DIFF"),
        ),
        analog_like: f32::from(NAME_TOKENS_ANALOG.iter().any(|t| upper.contains(t))),
        fanout_norm: (fanout as f32 / 32.0).clamp(0.0, 1.0),
        length_norm: (length_mm as f32 / 100.0).clamp(0.0, 1.0),
        segment_count_norm: (segments as f32 / 16.0).clamp(0.0, 1.0),
        layer_count_norm: (layers as f32 / 8.0).clamp(0.0, 1.0),
    }
}

/// `(features, class)` training samples — exposed so the accuracy
/// ratchet test can score the trained net against exactly what it saw.
pub fn corpus() -> Vec<(NetFeatures, NetClass)> {
    let mut samples: Vec<(NetFeatures, NetClass)> = Vec::new();

    // Power rails.
    for name in [
        "+3V3",
        "+12V",
        "+5V",
        "+0V85_CORE",
        "VCC",
        "VCC_ANA",
        "+1V8",
        "+VREF",
        "VBB",
        "+3V3_SYS",
        "+5V_TOLERANT",
        "+12V_AUX",
    ] {
        samples.push((features(name, 18, 40.0, 6, 4), NetClass::Power));
    }

    // Ground / returns.
    for name in [
        "GND",
        "PGND",
        "Earth",
        "CHASSIS",
        "GND_SHIELD",
        "AGND",
        "DGND",
        "SHIELD",
        "EARTH",
        "GND_PLANE",
    ] {
        samples.push((features(name, 24, 30.0, 8, 4), NetClass::Ground));
    }

    // Differential pairs.
    for name in [
        "DDR5_CLK_P",
        "DDR5_CLK_N",
        "USB_DP",
        "USB_DM",
        "ETH_P",
        "ETH_N",
        "LVDS_D0_P",
        "LVDS_D0_N",
        "PCIE_TX_P",
        "PCIE_TX_N",
        "RX_P",
        "RX_N",
    ] {
        samples.push((features(name, 4, 55.0, 10, 6), NetClass::Differential));
    }

    // High-speed single-ended.
    for name in [
        "DDR5_DQ0",
        "DDR5_DQ7",
        "DDR5_DQS",
        "CLK_100M",
        "REF_CLK",
        "SPI_CLK",
        "DDR5_RESET_N",
        "FLASH_CLK",
        "DDR5_CA0",
        "MII_GTX_CLK",
    ] {
        samples.push((features(name, 8, 65.0, 12, 6), NetClass::HighSpeed));
    }

    // General signals (including analog chains — they bucket as General).
    for name in [
        "UART_TX",
        "UART_RX",
        "I2C_SDA",
        "I2C_SCL",
        "SPI_MOSI",
        "SPI_MISO",
        "BUTTON_0",
        "LED_STATUS",
        "RESET_N",
        "VCO_OUT",
        "VCF_IN",
        "RF_ANT",
        "OSC_IN",
        "MIX_LO",
    ] {
        samples.push((features(name, 3, 20.0, 4, 2), NetClass::General));
    }

    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{
        Footprint, LayerDef, NetDef, Pad, PadNet, PadShape, PadType, Point, Segment,
    };
    use uuid::Uuid;

    fn copper_layer(id: u8, name: &str) -> LayerDef {
        LayerDef {
            id,
            name: name.to_string(),
            layer_type: "signal".to_string(),
        }
    }

    #[test]
    fn feature_extraction_is_name_and_geometry_driven() {
        const LAYERS: [&str; 2] = ["F.Cu", "B.Cu"];
        let mut board = PcbBoard {
            layers: vec![copper_layer(0, LAYERS[0]), copper_layer(31, LAYERS[1])],
            ..PcbBoard::default()
        };
        board.nets.push(NetDef {
            number: 1,
            name: "DDR5_CLK_P".to_string(),
        });
        board.segments.push(Segment {
            uuid: Uuid::nil(),
            start: Point::new(0.0, 0.0),
            end: Point::new(50.0, 0.0),
            width: 0.2,
            layer: "F.Cu".to_string(),
            net: 1,
        });

        let f = extract_features(&board, 1, "DDR5_CLK_P");
        assert_eq!(f.diff_like, 1.0, "_P suffix must flag differential");
        assert_eq!(f.length_norm, 0.5, "50 mm must normalise to 0.5");
        assert!((f.segment_count_norm - 1.0 / 16.0).abs() < 1e-6);
        assert!(
            (f.layer_count_norm - 0.25).abs() < 1e-6,
            "2 layers / 8 = 0.25"
        );

        assert_eq!(extract_features(&board, 2, "GND").ground_like, 1.0);
        assert_eq!(extract_features(&board, 3, "+3V3").power_like, 1.0);
        assert_eq!(extract_features(&board, 4, "RF_ANT").analog_like, 1.0);
    }

    #[test]
    fn fanout_counts_pads_across_footprints() {
        let pad = |net: u32| Pad {
            uuid: Uuid::nil(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["F.Cu".to_string()],
            net: Some(PadNet {
                number: net,
                name: format!("NET{net}"),
            }),
            roundrect_ratio: 0.0,
            testpoint: oxide_types::pcb::TestpointKind::None,
        };
        let mut board = PcbBoard::default();
        board.footprints.push(Footprint {
            uuid: Uuid::nil(),
            reference: "U1".to_string(),
            value: "MCU".to_string(),
            footprint_id: "P".to_string(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            locked: false,
            properties: Vec::new(),
            pads: vec![pad(7), pad(7), pad(9)],
            graphics: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
        let f = extract_features(&board, 7, "NET7");
        assert_eq!(f.fanout_norm, 2.0 / 32.0, "two pads on net 7");
    }

    #[test]
    fn corpus_covers_every_class() {
        let samples = corpus();
        for class in NetClass::ALL {
            assert!(
                samples.iter().any(|(_, c)| *c == class),
                "corpus must contain {class:?} samples"
            );
        }
        assert!(samples.len() >= 50, "corpus must be substantive");
    }

    #[test]
    fn confidence_is_a_sigmoid_margin() {
        // Clear win → confidence near 1.
        let (class, conf) = classify_logits(&[5.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(class, NetClass::Ground);
        assert!(conf > 0.99, "clear margin must read near 1: {conf}");

        // Near tie → confidence near 0.5.
        let (_, conf) = classify_logits(&[1.0, 0.99, 0.0, 0.0, 0.0]);
        assert!((conf - 0.5).abs() < 0.02, "near-tie must read ~0.5: {conf}");
    }
}
