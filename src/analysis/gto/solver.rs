//! CFR solver for the GTO analysis engine.
//!
//! [`Solver`] drives counterfactual regret minimisation (CFR) over a river
//! [`GameTree`]. Each call to [`Solver::iterate`] runs one full traversal for
//! every valid `(oop_hand, ip_hand)` pair, updating [`RegretAccumulator`] and
//! the cumulative strategy sums.
//!
//! The Nash approximation is the **average strategy** — cumulative strategy
//! sums normalised by total visit weight — not the current strategy. Extract it
//! with [`Solver::equilibrium`] after sufficient iterations.
//!
//! # CFR in One Paragraph
//!
//! At each decision point the acting player accumulates *regret*: how much
//! better they would have done by always playing action `a` instead of their
//! mixed strategy. Regret is weighted by the *opponent's* reach probability
//! (counterfactual weighting — this is what makes it work under hidden
//! information). The current strategy is derived from accumulated regrets via
//! *regret-matching*. The average strategy over all iterations converges to a
//! Nash equilibrium in two-player zero-sum games.
//!
//! The specific algorithm is selected via [`SolverConfig::cfr_variant`]:
//!
//! - **`Vanilla`** — uniform strategy weighting, no floor, no discount.
//! - **`CfrPlus`** — linear strategy weighting (weight = iteration `t`) plus
//!   the regret floor. This is CFR+ (Tammelin 2014).
//! - **`Discounted { alpha, beta, gamma }`** — DCFR (Brown & Sandholm 2019):
//!   positive regret is multiplied by `t^α / (t^α + 1)`, negative regret by
//!   `t^β / (t^β + 1)`, and the strategy sum by `(t / (t + 1))^γ`. Default:
//!   `α = 1.5`, `β = 0`, `γ = 2`.
//!
//! Only `CfrPlus` clamps regret to `max(0, value)` inside
//! [`RegretAccumulator`].
//!
//! # Examples
//!
//! ```
//! use pkcore::analysis::gto::combos::Combos;
//! use pkcore::analysis::gto::solver::Solver;
//! use pkcore::analysis::gto::solver_config::SolverConfig;
//! use pkcore::play::board::Board;
//! use std::str::FromStr;
//!
//! let config = SolverConfig::new(
//!     Combos::from_str("AA,KK").unwrap_or_default(),
//!     Combos::from_str("QQ,JJ").unwrap_or_default(),
//!     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
//!     1_000,
//!     200,
//! );
//! let mut solver = Solver::new(config);
//! solver.iterate();
//! let result = solver.solve();
//! assert!(result.iterations > 0);
//! ```

use crate::Pile;
use crate::analysis::gto::combos::Combos;
use crate::analysis::gto::game_tree::{GameTree, Node, NodeId, Player, TerminalNode, TerminalOutcome};
use crate::analysis::gto::regret::RegretAccumulator;
use crate::analysis::gto::solver_config::{CfrVariant, SolverConfig};
use crate::analysis::gto::strategy_profile::{ActionFrequencies, StrategyProfile};
use crate::analysis::gto::twos::Twos;
use crate::arrays::HandRanker;
use crate::arrays::seven::Seven;
use crate::arrays::two::Two;
use crate::card::Card;
use crate::play::board::Board;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;
#[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
use std::path::Path;

/// Pre-computed showdown results keyed by hand pair and optional runout card.
///
/// Key: `(oop_hand, ip_hand, runout_river)` where:
/// - `runout_river = None`       — river-only tree; board is fully fixed.
/// - `runout_river = Some(card)` — turn tree; this entry covers one specific
///   river runout card dealt at the chance node.
///
/// Using `Option<Card>` as the third key component means the river-tree fast
/// path (`None`) and the turn-tree path (`Some(card)`) share a single map and
/// a single `terminal_payoff` lookup — zero code divergence at the call site.
///
/// Maps to [`Ordering`] using `oop_rank.cmp(&ip_rank)` where `HandRankValue`
/// is lower-is-better:
/// - `Less`    → OOP has a stronger hand (OOP wins)
/// - `Greater` → IP has a stronger hand (IP wins)
/// - `Equal`   → tie (split pot)
///
/// [`Ordering`] is stored rather than `f64` (win/loss/tie factor) so the map
/// stays compact and doesn't embed a pot size. The pot differs across tree
/// branches, so multiplying by `half_pot` is deferred to [`terminal_payoff`]
/// where the actual pot value is known.
///
/// Computing seven-card hand strength is the costliest part of the traversal.
/// Pre-computing once at [`Solver::new`] means each showdown terminal during
/// iteration is a single `HashMap` lookup instead of two seven-card evaluations.
/// In practice this gave a 90× wall-clock speedup in tests (77 s → 0.86 s for
/// 50 iterations over 36 hand pairs).
type ShowdownMap = HashMap<(Two, Two, Option<Card>), Ordering>;

/// Hand pairs, and the two weights of each. Out of position first.
type WeightedPairs = (Vec<(Two, Two)>, Vec<(f64, f64)>);

// ── SolverError ───────────────────────────────────────────────────────────────

/// Errors that can occur when saving or loading a [`SolverResult`].
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::solver::SolverError;
/// let e = SolverError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "file missing"));
/// assert!(e.to_string().contains("file missing"));
/// ```
#[derive(Debug)]
pub enum SolverError {
    /// An I/O error reading or writing the file.
    Io(std::io::Error),
    /// Stringify `serde_json` errors. `docs/AUDIT_Fable_5.md III.2`
    Json(String),
    /// Stringify `postcard` errors for the same reason
    Binary(String),
    /// A weighted range the solver cannot use.
    Range(String),
    /// A strategy that does not fit this solver's tree or ranges.
    Profile(String),
}

impl fmt::Display for SolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SolverError::Io(e) => write!(f, "I/O error: {e}"),
            SolverError::Json(e) => write!(f, "JSON error: {e}"),
            SolverError::Binary(e) => write!(f, "binary serialization error: {e}"),
            SolverError::Range(e) => write!(f, "bad range: {e}"),
            SolverError::Profile(e) => write!(f, "bad strategy profile: {e}"),
        }
    }
}

impl std::error::Error for SolverError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SolverError::Io(e) => Some(e),
            // Json/Binary carry stringified causes (no live source to chain).
            SolverError::Json(_) | SolverError::Binary(_) | SolverError::Range(_) | SolverError::Profile(_) => None,
        }
    }
}

impl From<std::io::Error> for SolverError {
    fn from(e: std::io::Error) -> Self {
        SolverError::Io(e)
    }
}

// `docs/audits/KERNEL_PURITY_AUDIT.md` §3, fix 1: `serde_json` is optional, behind `json`.
#[cfg(feature = "json")]
#[allow(clippy::disallowed_types)] // blessed seam: format error stringified, never re-exposed
impl From<serde_json::Error> for SolverError {
    fn from(e: serde_json::Error) -> Self {
        SolverError::Json(e.to_string())
    }
}

#[allow(clippy::disallowed_types)] // blessed seam: format error stringified, never re-exposed
impl From<postcard::Error> for SolverError {
    fn from(e: postcard::Error) -> Self {
        SolverError::Binary(e.to_string())
    }
}

// ── WeightedHands ────────────────────────────────────────────────────────────

/// One player's range for the solver: exact hands, each with a weight.
///
/// Only the ratio of the weights matters. A hand of weight zero is kept here,
/// and the solver leaves it out.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - sorted by hand, no hand twice
///   - every weight is finite and not negative, and the total is above zero
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::solver::WeightedHands;
/// use pkcore::arrays::two::Two;
///
/// let range = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0), (Two::HAND_AS_AD, 0.5)]).unwrap();
/// assert_eq!(range.weight(Two::HAND_AS_AD), 0.5);
/// assert_eq!(range.len(), 2);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct WeightedHands {
    hands: Vec<(Two, f64)>,
}

impl WeightedHands {
    /// A range from hands and weights, in any order.
    ///
    /// # Errors
    ///
    /// [`SolverError::Range`] if a hand is blank or listed twice, if a weight is
    /// negative or not finite, or if the total weight is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::arrays::two::Two;
    ///
    /// assert!(WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).is_ok());
    /// assert!(WeightedHands::new(vec![(Two::HAND_AS_AH, -1.0)]).is_err());
    /// assert!(WeightedHands::new(vec![]).is_err());
    /// ```
    pub fn new(mut hands: Vec<(Two, f64)>) -> Result<Self, SolverError> {
        for (hand, weight) in &hands {
            if !hand.is_dealt() {
                return Err(SolverError::Range(format!("{hand} is not a hand")));
            }
            if !weight.is_finite() || *weight < 0.0 {
                return Err(SolverError::Range(format!("{hand} has weight {weight}")));
            }
        }
        hands.sort_unstable_by_key(|(hand, _)| *hand);
        if let Some(pair) = hands.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            return Err(SolverError::Range(format!("{} is listed twice", pair[0].0)));
        }
        if hands.iter().all(|(_, weight)| *weight == 0.0) {
            return Err(SolverError::Range("the total weight is zero".to_string()));
        }
        Ok(WeightedHands { hands })
    }

    /// Every hand of `range` that misses `board`, with weight 1. It is empty if
    /// the board blocks them all.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::card::Card;
    /// use std::str::FromStr;
    ///
    /// let aces = Combos::from_str("AA").unwrap();
    /// assert_eq!(WeightedHands::uniform(&aces, &[]).len(), 6);
    /// assert_eq!(WeightedHands::uniform(&aces, &[Card::ACE_SPADES]).len(), 3);
    /// ```
    #[must_use]
    pub fn uniform(range: &Combos, board: &[Card]) -> Self {
        WeightedHands {
            hands: Solver::sorted_hands(range, board)
                .into_iter()
                .map(|hand| (hand, 1.0))
                .collect(),
        }
    }

    /// The weight of `hand`, or `0.0` if it is not in the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::arrays::two::Two;
    ///
    /// let range = WeightedHands::new(vec![(Two::HAND_AS_AH, 0.25)]).unwrap();
    /// assert_eq!(range.weight(Two::HAND_AS_AH), 0.25);
    /// assert_eq!(range.weight(Two::HAND_AS_AD), 0.0);
    /// ```
    #[must_use]
    pub fn weight(&self, hand: Two) -> f64 {
        self.hands
            .binary_search_by_key(&hand, |(other, _)| *other)
            .map_or(0.0, |position| self.hands[position].1)
    }

    /// The hands and their weights, sorted by hand.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::arrays::two::Two;
    ///
    /// let range = WeightedHands::new(vec![(Two::HAND_AS_AH, 0.25)]).unwrap();
    /// assert_eq!(range.as_slice(), [(Two::HAND_AS_AH, 0.25)]);
    /// ```
    #[must_use]
    pub fn as_slice(&self) -> &[(Two, f64)] {
        &self.hands
    }

    /// How many hands the range lists.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::arrays::two::Two;
    ///
    /// assert_eq!(WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap().len(), 1);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.hands.len()
    }

    /// `true` if the range lists no hand.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    ///
    /// assert!(WeightedHands::uniform(&Combos::default(), &[]).is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.hands.is_empty()
    }

    /// The hands the solver plays: those with a weight above zero.
    fn live(self) -> Self {
        WeightedHands {
            hands: self.hands.into_iter().filter(|(_, weight)| *weight > 0.0).collect(),
        }
    }

    /// The same range with 1 as its largest weight. The product of two raw
    /// weights can be too small or too large for an `f64` (`DEFECT_069`).
    pub(super) fn scaled(&self) -> Self {
        let largest = self.hands.iter().map(|(_, weight)| *weight).fold(0.0, f64::max);
        WeightedHands {
            hands: self
                .hands
                .iter()
                .map(|(hand, weight)| (*hand, weight / largest))
                .collect(),
        }
    }

    pub(super) fn twos(&self) -> Vec<Two> {
        self.hands.iter().map(|(hand, _)| *hand).collect()
    }
}

/// How good a strategy is, measured by best responses. From [`Solver::score`].
///
/// All values are in chips per hand, counted from half the starting pot: a
/// player who wins the starting pot and nothing else gains `pot / 2`.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::solver::Score;
///
/// let score = Score { value: 50.0, best_response: [51.0, -48.0], exploitability: 1.5 };
/// assert_eq!(score.exploitability, (score.best_response[0] + score.best_response[1]) / 2.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    /// What the out-of-position player wins when both follow the strategy.
    pub value: f64,
    /// What each player wins with a best response to the other's strategy. Out
    /// of position first.
    pub best_response: [f64; 2],
    /// Half the sum of what the two players gain by a best response.
    pub exploitability: f64,
}

// ── SolverResult ─────────────────────────────────────────────────────────────

/// The output of a completed [`Solver::solve`] run.
///
/// Contains the number of iterations run, the exploitability of the resulting
/// equilibrium strategy, and the equilibrium [`StrategyProfile`] — the Nash
/// approximation.
///
/// Exploitability is computed via a best-response pass after the CFR iterations
/// complete: see [`Solver::compute_exploitability`] for the full definition.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::combos::Combos;
/// use pkcore::analysis::gto::solver::Solver;
/// use pkcore::analysis::gto::solver_config::SolverConfig;
/// use pkcore::play::board::Board;
/// use std::str::FromStr;
///
/// let config = SolverConfig::new(
///     Combos::from_str("AA,KK").unwrap_or_default(),
///     Combos::from_str("QQ,JJ").unwrap_or_default(),
///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
///     1_000,
///     200,
/// ).with_max_iterations(5);
/// let mut solver = Solver::new(config);
/// let result = solver.solve();
/// assert_eq!(result.iterations, 5);
/// assert!(!result.equilibrium.is_empty());
/// assert!(result.exploitability >= 0.0);
/// ```
#[derive(Debug, Serialize, Deserialize)]
pub struct SolverResult {
    /// Number of CFR iterations that were run.
    pub iterations: usize,
    /// Exploitability in chips (averaged over all hand pairs).
    ///
    /// Measures the Nash gap: how much either player could gain by deviating
    /// unilaterally from the returned equilibrium. A perfect Nash equilibrium
    /// has exploitability `0.0`; more CFR iterations push it toward zero.
    pub exploitability: f64,
    /// The average strategy — the Nash equilibrium approximation.
    ///
    /// This is what CFR guarantees converges to Nash, not the current-iteration
    /// strategy. More iterations → closer to equilibrium.
    pub equilibrium: StrategyProfile,
}

impl SolverResult {
    /// Exploitability as a fraction of `pot`: `0.005` is half a percent.
    ///
    /// `pot` is the pot at the start of the solve, [`SolverConfig::pot`]. For an
    /// empty pot the answer is `0.0` at equilibrium, and infinite otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::SolverResult;
    /// use pkcore::analysis::gto::strategy_profile::StrategyProfile;
    /// use std::collections::HashMap;
    ///
    /// let result = SolverResult {
    ///     iterations: 100,
    ///     exploitability: 1.0,
    ///     equilibrium: StrategyProfile::from_map(HashMap::new()),
    /// };
    /// assert_eq!(result.exploitability_fraction(200), 0.005);
    /// ```
    #[must_use]
    pub fn exploitability_fraction(&self, pot: u64) -> f64 {
        if self.exploitability == 0.0 {
            return 0.0;
        }
        // Exact below 2^53 chips.
        #[allow(clippy::cast_precision_loss)]
        let pot = pot as f64;
        self.exploitability / pot
    }

    // ── Byte / string serialization (always available, including WASM) ────────

    /// Serializes this result to compact binary bytes using postcard.
    ///
    /// Unlike `save_binary` (feature `persistence`) this method does **not** touch
    /// the filesystem, making it safe to call from any target including
    /// WebAssembly. The caller is responsible for persisting the returned bytes
    /// (e.g. writing to a file on native, or passing to JavaScript on WASM).
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Binary`] if serialization fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(2);
    /// let result = Solver::new(config).solve();
    /// let bytes = result.to_binary_bytes().unwrap();
    /// assert!(!bytes.is_empty());
    /// ```
    pub fn to_binary_bytes(&self) -> Result<Vec<u8>, SolverError> {
        Ok(postcard::to_allocvec(self)?)
    }

    /// Deserializes a result from compact binary bytes produced by
    /// [`to_binary_bytes`][Self::to_binary_bytes].
    ///
    /// Safe to call from any target including WebAssembly.
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Binary`] if deserialization fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(2);
    /// let result = Solver::new(config).solve();
    /// let bytes = result.to_binary_bytes().unwrap();
    /// let loaded = pkcore::analysis::gto::solver::SolverResult::from_binary_bytes(&bytes).unwrap();
    /// assert_eq!(loaded.iterations, result.iterations);
    /// ```
    pub fn from_binary_bytes(bytes: &[u8]) -> Result<Self, SolverError> {
        Ok(postcard::from_bytes(bytes)?)
    }

    /// Serializes this result to a pretty-printed JSON string.
    ///
    /// Safe to call from any target including WebAssembly. The caller is
    /// responsible for persisting the string.
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Json`] if serialization fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(2);
    /// let result = Solver::new(config).solve();
    /// let json = result.to_json_string().unwrap();
    /// assert!(json.contains("iterations"));
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §3, fix 1: `serde_json` is optional, behind `json`.
    #[cfg(feature = "json")]
    pub fn to_json_string(&self) -> Result<String, SolverError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Deserializes a result from a JSON string produced by
    /// [`to_json_string`][Self::to_json_string].
    ///
    /// Safe to call from any target including WebAssembly.
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Json`] if deserialization fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(2);
    /// let result = Solver::new(config).solve();
    /// let json = result.to_json_string().unwrap();
    /// let loaded = pkcore::analysis::gto::solver::SolverResult::from_json_str(&json).unwrap();
    /// assert_eq!(loaded.iterations, result.iterations);
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §3, fix 1: `serde_json` is optional, behind `json`.
    #[cfg(feature = "json")]
    pub fn from_json_str(s: &str) -> Result<Self, SolverError> {
        Ok(serde_json::from_str(s)?)
    }

    // ── Filesystem I/O (native only — not available on wasm32) ───────────────

    /// Saves this result using the default format.
    ///
    /// The default format is **compact binary** (postcard). When the crate is
    /// compiled with the `debug-json` feature enabled, the default switches to
    /// pretty-printed JSON for easier inspection during development.
    ///
    /// Use [`save_binary`][Self::save_binary] or [`save_json`][Self::save_json]
    /// to force a specific format regardless of the feature flag.
    ///
    /// *Not available on `wasm32` — use [`to_binary_bytes`][Self::to_binary_bytes]
    /// or [`to_json_string`][Self::to_json_string] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError`] on I/O failure or serialization error.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(5);
    ///
    /// let result = Solver::new(config).solve();
    /// result.save("/tmp/my_solve.bin").unwrap();
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), SolverError> {
        #[cfg(feature = "debug-json")]
        {
            self.save_json(path)
        }
        #[cfg(not(feature = "debug-json"))]
        {
            self.save_binary(path)
        }
    }

    /// Loads a result saved by [`save`][Self::save].
    ///
    /// Uses the same format selection as `save`: binary by default, JSON when
    /// the `debug-json` feature is enabled.
    ///
    /// *Not available on `wasm32` — use [`from_binary_bytes`][Self::from_binary_bytes]
    /// or [`from_json_str`][Self::from_json_str] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError`] on I/O failure or deserialization error.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use pkcore::analysis::gto::solver::SolverResult;
    ///
    /// let result = SolverResult::load("/tmp/my_solve.bin").unwrap();
    /// println!("iterations={} exploitability={:.4}", result.iterations, result.exploitability);
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    pub fn load(path: impl AsRef<Path>) -> Result<Self, SolverError> {
        #[cfg(feature = "debug-json")]
        {
            Self::load_json(path)
        }
        #[cfg(not(feature = "debug-json"))]
        {
            Self::load_binary(path)
        }
    }

    /// Saves this result as compact binary using postcard.
    ///
    /// *Not available on `wasm32` — use [`to_binary_bytes`][Self::to_binary_bytes] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Io`] or [`SolverError::Binary`] on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use pkcore::analysis::gto::combos::Combos;
    /// # use pkcore::analysis::gto::solver::Solver;
    /// # use pkcore::analysis::gto::solver_config::SolverConfig;
    /// # use pkcore::play::board::Board;
    /// # use std::str::FromStr;
    /// # let config = SolverConfig::new(Combos::from_str("AA").unwrap_or_default(),
    /// #     Combos::from_str("KK").unwrap_or_default(),
    /// #     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(), 1_000, 200);
    /// let result = Solver::new(config).solve();
    /// result.save_binary("/tmp/my_solve.bin").unwrap();
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    pub fn save_binary(&self, path: impl AsRef<Path>) -> Result<(), SolverError> {
        let bytes = self.to_binary_bytes()?;
        std::fs::write(path, bytes)?;
        Ok(())
    }

    /// Loads a result previously written by [`save_binary`][Self::save_binary].
    ///
    /// *Not available on `wasm32` — use [`from_binary_bytes`][Self::from_binary_bytes] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Io`] or [`SolverError::Binary`] on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use pkcore::analysis::gto::solver::SolverResult;
    /// let result = SolverResult::load_binary("/tmp/my_solve.bin").unwrap();
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    pub fn load_binary(path: impl AsRef<Path>) -> Result<Self, SolverError> {
        let bytes = std::fs::read(path)?;
        Self::from_binary_bytes(&bytes)
    }

    /// Saves this result as pretty-printed JSON.
    ///
    /// *Not available on `wasm32` — use [`to_json_string`][Self::to_json_string] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Io`] or [`SolverError::Json`] on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use pkcore::analysis::gto::combos::Combos;
    /// # use pkcore::analysis::gto::solver::Solver;
    /// # use pkcore::analysis::gto::solver_config::SolverConfig;
    /// # use pkcore::play::board::Board;
    /// # use std::str::FromStr;
    /// # let config = SolverConfig::new(Combos::from_str("AA").unwrap_or_default(),
    /// #     Combos::from_str("KK").unwrap_or_default(),
    /// #     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(), 1_000, 200);
    /// let result = Solver::new(config).solve();
    /// result.save_json("/tmp/my_solve.json").unwrap();
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "json", feature = "persistence", not(target_arch = "wasm32")))]
    pub fn save_json(&self, path: impl AsRef<Path>) -> Result<(), SolverError> {
        let json = self.to_json_string()?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Loads a result previously written by [`save_json`][Self::save_json].
    ///
    /// *Not available on `wasm32` — use [`from_json_str`][Self::from_json_str] instead.*
    ///
    /// # Errors
    ///
    /// Returns [`SolverError::Io`] or [`SolverError::Json`] on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use pkcore::analysis::gto::solver::SolverResult;
    /// let result = SolverResult::load_json("/tmp/my_solve.json").unwrap();
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1b, fix 2: a file wrapper over the pure byte form, so it needs `persistence`.
    #[cfg(all(feature = "json", feature = "persistence", not(target_arch = "wasm32")))]
    pub fn load_json(path: impl AsRef<Path>) -> Result<Self, SolverError> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json_str(&json)
    }
}

// ── Solver ────────────────────────────────────────────────────────────────────

/// What one CFR iteration does to the stored sums before it adds its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Discounts {
    /// Multiplies stored positive regret.
    pub(super) positive_regret: f64,
    /// Multiplies stored negative regret.
    pub(super) negative_regret: f64,
    /// Multiplies the stored strategy sum.
    pub(super) strategy_sum: f64,
    /// Weight of this iteration's own strategy.
    pub(super) strategy_weight: f64,
}

impl Discounts {
    /// The factors for `iteration` (1-based).
    ///
    /// `DEFECT_030`: DCFR discounts the sums of the `t` finished iterations at
    /// the end of iteration `t`. Here that runs at the start of iteration
    /// `t + 1`, so the exponents see `t = iteration - 1`.
    pub(super) fn for_iteration(variant: &CfrVariant, iteration: usize) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let finished = iteration.saturating_sub(1) as f64;
        match variant {
            CfrVariant::Vanilla => Self {
                positive_regret: 1.0,
                negative_regret: 1.0,
                strategy_sum: 1.0,
                strategy_weight: 1.0,
            },
            CfrVariant::CfrPlus => Self {
                positive_regret: 1.0,
                negative_regret: 1.0,
                strategy_sum: 1.0,
                strategy_weight: finished + 1.0,
            },
            CfrVariant::Discounted { alpha, beta, gamma } => {
                let ratio = |exponent: f64| {
                    let scaled = finished.powf(exponent);
                    scaled / (scaled + 1.0)
                };
                Self {
                    positive_regret: ratio(*alpha),
                    negative_regret: ratio(*beta),
                    strategy_sum: (finished / (finished + 1.0)).powf(*gamma),
                    strategy_weight: 1.0,
                }
            }
        }
    }

    /// Returns `true` if either regret factor changes the stored regret.
    fn discounts_regret(&self) -> bool {
        (self.positive_regret - 1.0).abs() > f64::EPSILON || (self.negative_regret - 1.0).abs() > f64::EPSILON
    }
}

/// Drives CFR over a river game tree until convergence or iteration limit.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - no hand pair shares a card with the other hand or the board
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::combos::Combos;
/// use pkcore::analysis::gto::solver::Solver;
/// use pkcore::analysis::gto::solver_config::SolverConfig;
/// use pkcore::play::board::Board;
/// use std::str::FromStr;
///
/// let config = SolverConfig::new(
///     Combos::from_str("AA,KK").unwrap_or_default(),
///     Combos::from_str("QQ,JJ").unwrap_or_default(),
///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
///     1_000,
///     200,
/// );
/// let mut solver = Solver::new(config);
/// solver.iterate();
/// assert_eq!(solver.iteration(), 1);
/// ```
pub struct Solver {
    /// Full solver configuration: ranges, board, bet sizings, iteration limits.
    pub config: SolverConfig,
    /// The game tree built from `config`.
    pub(super) tree: GameTree,
    /// The hands each player holds, with their weights.
    pub(super) oop: WeightedHands,
    pub(super) ip: WeightedHands,
    /// The weights of each entry of `hand_pairs`, out of position first.
    pair_weights: Vec<(f64, f64)>,
    /// Regret accumulator. Drives the current-iteration strategy via
    /// regret-matching. Floors at zero only for CFR+.
    regrets: RegretAccumulator,
    /// Raw cumulative strategy sums (reach-weighted, not normalised).
    ///
    /// Storing unnormalised sums rather than running averages keeps the update
    /// `O(n_actions)` per node per hand pair. `equilibrium()` normalises once
    /// at the end: `avg[a] = sum[a] / Σ sum[a]`.
    strategy_sum: HashMap<NodeId, HashMap<Two, Vec<f64>>>,
    /// Number of full iterations completed.
    iteration: usize,
    /// Pre-filtered valid `(oop_hand, ip_hand)` pairs.
    ///
    /// A pair is valid if none of the 4 hole cards conflicts with any of the 5
    /// board cards, and the two hands share no card. Computed once in [`new`]
    /// so the inner loop of [`iterate`] never repeats the conflict check.
    hand_pairs: Vec<(Two, Two)>,
    /// Pre-computed showdown winner for every valid hand pair.
    ///
    /// Seven-card hand evaluation is the most expensive part of tree traversal.
    /// Computing it once at construction (O(|pairs|)) rather than on every
    /// showdown terminal visit (O(|pairs| × iterations × `showdowns_per_pair`))
    /// gives a speed-up proportional to `iterations × showdowns_per_pair`.
    showdown_map: ShowdownMap,
}

impl Solver {
    /// Constructs a solver from a [`SolverConfig`].
    ///
    /// Builds the game tree, initialises the regret accumulator and strategy
    /// sums, and pre-computes the valid hand-pair list.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// );
    /// let solver = Solver::new(config);
    /// assert_eq!(solver.iteration(), 0);
    /// ```
    #[must_use]
    pub fn new(config: SolverConfig) -> Self {
        let tree = GameTree::build_river(&config);
        let board_cards = Solver::board_cards(&config.board);
        let oop = WeightedHands::uniform(&config.hero_range, &board_cards);
        let ip = WeightedHands::uniform(&config.villain_range, &board_cards);
        // Only hands that miss the board, so a blocked hand gets no strategy.
        let (oop_hands, ip_hands) = (oop.twos(), ip.twos());
        let regrets = RegretAccumulator::for_hands(&tree, &oop_hands, &ip_hands)
            .with_floor(config.cfr_variant == CfrVariant::CfrPlus);
        let strategy_sum = Solver::zeroed_strategy_sum(&tree, &oop_hands, &ip_hands);
        let (hand_pairs, pair_weights) = Solver::build_hand_pairs(&oop, &ip);
        let showdown_map = Solver::build_showdown_map(&hand_pairs, &config.board);
        Self {
            config,
            tree,
            oop,
            ip,
            pair_weights,
            regrets,
            strategy_sum,
            iteration: 0,
            hand_pairs,
            showdown_map,
        }
    }

    /// A river solver over exact, weighted hands.
    ///
    /// The hands come from `oop` and `ip`. `config.hero_range` and
    /// `config.villain_range` are not read. A pair of hands is dealt in
    /// proportion to the product of its two weights.
    ///
    /// Do not put the result in a `SolverCache`: its key does not have the
    /// weights.
    ///
    /// # Errors
    ///
    /// [`SolverError::Range`] if a hand touches the board, if no hand of one
    /// player can be dealt together with a hand of the other, or if the hands
    /// that can have weights too small to compare.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::{Solver, WeightedHands};
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0), (Two::HAND_QS_QH, 0.5)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// let solver = Solver::new_weighted(config, oop, ip).unwrap();
    /// assert_eq!(solver.hand_pairs().len(), 2);
    /// ```
    pub fn new_weighted(config: SolverConfig, oop: WeightedHands, ip: WeightedHands) -> Result<Self, SolverError> {
        let (oop, ip) = Solver::playable_ranges(&config.board, oop, ip)?;
        let (hand_pairs, pair_weights) = Solver::build_hand_pairs(&oop.scaled(), &ip.scaled());
        if hand_pairs.is_empty() {
            return Err(SolverError::Range("no two hands can be dealt together".to_string()));
        }
        if pair_weights.iter().all(|(oop, ip)| oop * ip == 0.0) {
            return Err(SolverError::Range(
                "the hands that can be dealt together have too little weight".to_string(),
            ));
        }
        let tree = GameTree::build_river(&config);
        let (oop_hands, ip_hands) = (oop.twos(), ip.twos());
        let regrets = RegretAccumulator::for_hands(&tree, &oop_hands, &ip_hands)
            .with_floor(config.cfr_variant == CfrVariant::CfrPlus);
        let strategy_sum = Solver::zeroed_strategy_sum(&tree, &oop_hands, &ip_hands);
        let showdown_map = Solver::build_showdown_map(&hand_pairs, &config.board);
        Ok(Self {
            config,
            tree,
            oop,
            ip,
            pair_weights,
            regrets,
            strategy_sum,
            iteration: 0,
            hand_pairs,
            showdown_map,
        })
    }

    /// Constructs a turn+river solver from a [`SolverConfig`].
    ///
    /// Builds a [`GameTree::build_turn`] tree that fans out at every showdown
    /// continuation via a chance node covering all 48 possible river runout
    /// cards. The showdown map is pre-computed for every `(oop, ip, river_card)`
    /// triple where the river card does not conflict with either player's hand.
    ///
    /// The `config.board` must have a valid flop and turn; its river field is
    /// ignored (the river is the unknown dealt by the chance node).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// // Board needs flop + turn; river field is ignored by build_turn.
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// ).with_max_iterations(5);
    /// let mut solver = Solver::new_turn(config);
    /// assert_eq!(solver.iteration(), 0);
    /// ```
    #[must_use]
    pub fn new_turn(config: SolverConfig) -> Self {
        let tree = GameTree::build_turn(&config);

        // For a turn tree the river card is unknown, so hand pairs are filtered
        // only against the 4 known board cards (flop + turn).
        let board_cards: Vec<Card> = vec![
            config.board.flop.first(),
            config.board.flop.second(),
            config.board.flop.third(),
            config.board.turn,
        ];
        let oop = WeightedHands::uniform(&config.hero_range, &board_cards);
        let ip = WeightedHands::uniform(&config.villain_range, &board_cards);
        // Only hands that miss the board, so a blocked hand gets no strategy.
        let (oop_hands, ip_hands) = (oop.twos(), ip.twos());
        let regrets = RegretAccumulator::for_hands(&tree, &oop_hands, &ip_hands)
            .with_floor(config.cfr_variant == CfrVariant::CfrPlus);
        let strategy_sum = Solver::zeroed_strategy_sum(&tree, &oop_hands, &ip_hands);
        let (hand_pairs, pair_weights) = Solver::build_hand_pairs(&oop, &ip);

        // Enumerate all river runout candidates: 52 cards minus the 4 known.
        let known: HashSet<Card> = board_cards.iter().copied().collect();
        let runout_cards: Vec<Card> = crate::deck::Deck::as_vec()
            .into_iter()
            .filter(|c| !known.contains(c))
            .collect();
        let showdown_map = Solver::build_turn_showdown_map(&hand_pairs, &config.board, &runout_cards);

        Self {
            config,
            tree,
            oop,
            ip,
            pair_weights,
            regrets,
            strategy_sum,
            iteration: 0,
            hand_pairs,
            showdown_map,
        }
    }

    /// Runs one CFR iteration over all valid hand pairs.
    ///
    /// Traverses the full tree for every `(oop_hand, ip_hand)` pair, updating
    /// regrets and strategy sums. Returns the average EV to OOP across all
    /// pairs — a convergence diagnostic (not exploitability).
    ///
    /// As iterations accumulate the average EV stabilises near the game value,
    /// indicating that the strategy is approaching equilibrium.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// );
    /// let mut solver = Solver::new(config);
    /// let _ev = solver.iterate();
    /// assert_eq!(solver.iteration(), 1);
    /// ```
    pub fn iterate(&mut self) -> f64 {
        self.iteration += 1;

        let discounts = Discounts::for_iteration(&self.config.cfr_variant, self.iteration);
        let strategy_weight = discounts.strategy_weight;
        if discounts.discounts_regret() {
            self.regrets
                .scale_signed(discounts.positive_regret, discounts.negative_regret);
        }
        if (discounts.strategy_sum - 1.0).abs() > f64::EPSILON {
            Solver::scale_strategy_sum(&mut self.strategy_sum, discounts.strategy_sum);
        }

        // Clone the pair list so we can mutably borrow `self.regrets` and
        // `self.strategy_sum` inside the loop without hitting borrow-check
        // conflicts with `self.hand_pairs`.
        let pairs = self.hand_pairs.clone();
        let weights = self.pair_weights.clone();
        let root = self.tree.root_id();
        let mut total_ev = 0.0_f64;

        for (&(oop_hand, ip_hand), &(oop_weight, ip_weight)) in pairs.iter().zip(&weights) {
            // Rust's field-level borrow splitting: binding each field to a
            // named local lets the borrow checker see that the immutable
            // borrows (`tree`, `showdown_map`) and the mutable borrows
            // (`regrets`, `strategy_sum`) target distinct memory locations.
            // Without the explicit bindings, passing `&self.tree` and
            // `&mut self.regrets` in the same function call would require the
            // compiler to prove non-aliasing across the whole struct, which
            // NLL handles only when fields are spelled out separately.
            let tree = &self.tree;
            let showdown_map = &self.showdown_map;
            let regrets = &mut self.regrets;
            let strategy_sum = &mut self.strategy_sum;
            let value = Solver::traverse(
                root,
                oop_hand,
                ip_hand,
                oop_weight,
                ip_weight,
                strategy_weight,
                tree,
                showdown_map,
                regrets,
                strategy_sum,
            );
            total_ev += oop_weight * ip_weight * value;
        }

        if pairs.is_empty() {
            0.0
        } else {
            total_ev / self.total_weight()
        }
    }

    /// Runs CFR until the target is met, or for `config.max_iterations`
    /// iterations, and returns the result.
    ///
    /// The target is [`SolverConfig::target_exploitability`], and it is on by
    /// default. It is checked every [`SolverConfig::check_every`] iterations. Set
    /// it to `0.0` to always run to the cap.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// ).with_max_iterations(10);
    /// let mut solver = Solver::new(config);
    /// let result = solver.solve();
    /// assert_eq!(result.iterations, 10);
    /// ```
    pub fn solve(&mut self) -> SolverResult {
        let target = self.config.target_exploitability;
        let check_every = self.config.check_every.max(1);
        for done in 1..=self.config.max_iterations {
            self.iterate();
            if target > 0.0 && done % check_every == 0 {
                let result = self.measure();
                if result.exploitability <= target {
                    return result;
                }
            }
        }
        self.measure()
    }

    /// The average strategy so far, and how far it is from equilibrium.
    fn measure(&self) -> SolverResult {
        let equilibrium = self.equilibrium();
        let exploitability = self.compute_exploitability(&equilibrium);
        SolverResult {
            iterations: self.iteration,
            exploitability,
            equilibrium,
        }
    }

    /// Extracts the current average strategy as a [`StrategyProfile`].
    ///
    /// Normalises the cumulative strategy sums: `avg[a] = sum[a] / Σ sum[a]`.
    /// Nodes that were never visited (zero-probability hands) return a uniform
    /// distribution.
    ///
    /// The average strategy — not the current-iteration strategy — is what CFR
    /// guarantees converges to Nash equilibrium.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// );
    /// let mut solver = Solver::new(config);
    /// for _ in 0..5 { solver.iterate(); }
    /// let eq = solver.equilibrium();
    /// assert!(!eq.is_empty());
    /// ```
    #[must_use]
    pub fn equilibrium(&self) -> StrategyProfile {
        let mut map: HashMap<NodeId, HashMap<Two, ActionFrequencies>> = HashMap::new();
        for (&node_id, hand_map) in &self.strategy_sum {
            let mut inner: HashMap<Two, ActionFrequencies> = HashMap::new();
            for (&hand, sums) in hand_map {
                let total: f64 = sums.iter().sum();
                let freqs: Vec<f64> = if total <= 0.0 {
                    // Never visited — fall back to uniform.
                    #[allow(clippy::cast_precision_loss)]
                    let p = 1.0 / sums.len() as f64;
                    vec![p; sums.len()]
                } else {
                    sums.iter().map(|&s| s / total).collect()
                };
                inner.insert(hand, ActionFrequencies::from_normalized(freqs));
            }
            map.insert(node_id, inner);
        }
        StrategyProfile::from_map(map)
    }

    /// Returns the number of iterations completed so far.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// );
    /// let mut solver = Solver::new(config);
    /// assert_eq!(solver.iteration(), 0);
    /// solver.iterate();
    /// assert_eq!(solver.iteration(), 1);
    /// ```
    #[must_use]
    pub fn iteration(&self) -> usize {
        self.iteration
    }

    /// Returns the `NodeId` of the root node in the solver's game tree.
    ///
    /// Useful for inspecting the equilibrium strategy at the root — e.g., looking
    /// up per-hand action frequencies via [`StrategyProfile::get`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(1);
    /// let solver = Solver::new(config);
    /// let root = solver.root_id();
    /// ```
    #[must_use]
    pub fn root_id(&self) -> NodeId {
        self.tree.root_id()
    }

    /// Returns the pre-filtered list of valid `(oop_hand, ip_hand)` pairs.
    ///
    /// A pair is included only if neither hand conflicts with the board and the
    /// two hands share no card. Computed once at construction — this accessor
    /// provides read-only access without exposing the internal field.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA").unwrap_or_default(),
    ///     Combos::from_str("KK").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000, 200,
    /// ).with_max_iterations(1);
    /// let solver = Solver::new(config);
    /// assert!(!solver.hand_pairs().is_empty());
    /// ```
    #[must_use]
    pub fn hand_pairs(&self) -> &[(Two, Two)] {
        &self.hand_pairs
    }

    /// Computes the exploitability of a strategy profile via best-response passes.
    ///
    /// Two tree traversals are performed:
    ///
    /// 1. **OOP best response** — OOP plays greedily (maximises at its nodes)
    ///    while IP plays the fixed `profile`. OOP sees only its own hand: at each
    ///    node it picks one action against all IP hands that reach it. Returns `br_oop`: the most OOP
    ///    could earn against a non-adapting IP.
    /// 2. **IP best response** — IP plays greedily (minimises OOP payoff at its
    ///    nodes) while OOP plays the fixed `profile`. Returns `br_ip`: the least
    ///    IP would allow OOP to earn against a non-adapting OOP.
    ///
    /// Both values are OOP-centric (positive = OOP gains chips). At Nash
    /// equilibrium they are equal; their gap reflects the Nash distance.
    ///
    /// `exploitability = (br_oop − br_ip) / 2`
    ///
    /// Dividing by 2 splits the gap symmetrically: each player's single-sided
    /// deviation gain is half the total gap. Smaller is better; `0.0` is a
    /// perfect Nash equilibrium.
    ///
    /// Unlike [`Solver::iterate`], this method takes a shared reference — no
    /// state is mutated. It operates on a completed `profile` (typically from
    /// [`Solver::equilibrium`]) and the pre-built game tree and showdown map.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,KK").unwrap_or_default(),
    ///     Combos::from_str("QQ,JJ").unwrap_or_default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// ).with_max_iterations(20);
    /// let mut solver = Solver::new(config);
    /// let result = solver.solve();
    /// assert!(result.exploitability >= 0.0);
    /// ```
    #[must_use]
    pub fn compute_exploitability(&self, profile: &StrategyProfile) -> f64 {
        let (best_for_oop, best_for_ip) = self.best_response_values(profile);
        (best_for_oop - best_for_ip) / 2.0
    }

    /// Scores any strategy on this solver's tree, also one that this solver did
    /// not make.
    ///
    /// It uses the same best response as [`Solver::compute_exploitability`]. That
    /// method plays a missing hand at random; this one refuses.
    ///
    /// # Errors
    ///
    /// [`SolverError::Profile`] if a hand has no strategy at one of its nodes, or
    /// has the wrong number of actions there.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,QQ").unwrap(),
    ///     Combos::from_str("KK").unwrap(),
    ///     Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
    ///     1_000,
    ///     200,
    /// ).with_max_iterations(20);
    /// let mut solver = Solver::new(config);
    /// let result = solver.solve();
    /// let score = solver.score(&result.equilibrium).unwrap();
    /// assert_eq!(score.exploitability, result.exploitability);
    /// ```
    pub fn score(&self, profile: &StrategyProfile) -> Result<Score, SolverError> {
        for index in 0..self.tree.len() {
            let node_id = NodeId::new(index);
            let Some(Node::Action(node)) = self.tree.get(node_id) else {
                continue;
            };
            let range = match node.player {
                Player::Oop => &self.oop,
                Player::Ip => &self.ip,
            };
            for (hand, _) in range.as_slice() {
                let actions = profile.get(node_id, hand).map(|freqs| freqs.as_slice().len());
                if actions != Some(node.actions.len()) {
                    return Err(SolverError::Profile(format!("{hand} has no strategy at {node_id}")));
                }
            }
        }
        let (best_for_oop, best_for_ip) = self.best_response_values(profile);
        Ok(Score {
            value: self.expected_value(profile),
            best_response: [best_for_oop, -best_for_ip],
            exploitability: (best_for_oop - best_for_ip) / 2.0,
        })
    }

    // region Private helpers

    /// Average OOP payoff when both players follow `profile`.
    fn expected_value(&self, profile: &StrategyProfile) -> f64 {
        if self.hand_pairs.is_empty() {
            return 0.0;
        }
        let root = self.tree.root_id();
        let total: f64 = self
            .hand_pairs
            .iter()
            .zip(&self.pair_weights)
            .map(|(&(oop_hand, ip_hand), (oop, ip))| oop * ip * self.pair_value(root, oop_hand, ip_hand, profile))
            .sum();
        total / self.total_weight()
    }

    /// OOP payoff from `node_id` for one pair of hands under `profile`.
    fn pair_value(&self, node_id: NodeId, oop_hand: Two, ip_hand: Two, profile: &StrategyProfile) -> f64 {
        match self.tree.get(node_id) {
            None => 0.0,
            Some(Node::Terminal(terminal)) => Solver::terminal_payoff(terminal, oop_hand, ip_hand, &self.showdown_map),
            Some(Node::Chance(chance)) => {
                let values: Vec<f64> = chance
                    .children
                    .iter()
                    .filter(|(card, _)| !oop_hand.contains_card(*card) && !ip_hand.contains_card(*card))
                    .map(|(_, child)| self.pair_value(*child, oop_hand, ip_hand, profile))
                    .collect();
                #[allow(clippy::cast_precision_loss)]
                let live = values.len().max(1) as f64;
                values.iter().sum::<f64>() / live
            }
            Some(Node::Action(node)) => {
                let hand = match node.player {
                    Player::Oop => oop_hand,
                    Player::Ip => ip_hand,
                };
                let actions = node.children.len();
                node.children
                    .iter()
                    .enumerate()
                    .map(|(action, child)| {
                        Solver::probability(profile, node_id, hand, action, actions)
                            * self.pair_value(*child, oop_hand, ip_hand, profile)
                    })
                    .sum()
            }
        }
    }

    /// The hands with a weight above zero. It is an error if one touches the board.
    pub(super) fn playable_ranges(
        board: &Board,
        oop: WeightedHands,
        ip: WeightedHands,
    ) -> Result<(WeightedHands, WeightedHands), SolverError> {
        let board_cards = Solver::board_cards(board);
        let (oop, ip) = (oop.live(), ip.live());
        let mut hands = oop.as_slice().iter().chain(ip.as_slice());
        match hands.find(|(hand, _)| Solver::conflicts_with_board(*hand, &board_cards)) {
            Some((hand, _)) => Err(SolverError::Range(format!("{hand} touches the board"))),
            None => Ok((oop, ip)),
        }
    }

    /// The five board cards.
    pub(super) fn board_cards(board: &Board) -> Vec<Card> {
        vec![
            board.flop.first(),
            board.flop.second(),
            board.flop.third(),
            board.turn,
            board.river,
        ]
    }

    /// The summed weight of every hand pair. With weights of 1 it is the number
    /// of pairs, exactly.
    fn total_weight(&self) -> f64 {
        self.pair_weights.iter().map(|(oop, ip)| oop * ip).sum()
    }

    /// Initialises the zeroed strategy-sum table from the tree and the hands of each player.
    ///
    /// Structure mirrors [`RegretAccumulator`]: `NodeId → Two → Vec<f64>` where
    /// the inner `Vec` has one zero entry per action. Values accumulate
    /// `reach × strategy[a]` during each iteration and are normalised by
    /// [`Solver::equilibrium`] to produce the average strategy.
    fn zeroed_strategy_sum(
        tree: &GameTree,
        oop_hands: &[Two],
        ip_hands: &[Two],
    ) -> HashMap<NodeId, HashMap<Two, Vec<f64>>> {
        let mut outer: HashMap<NodeId, HashMap<Two, Vec<f64>>> = HashMap::new();
        for idx in 0..tree.len() {
            let node_id = NodeId::new(idx);
            if let Some(Node::Action(action_node)) = tree.get(node_id) {
                let n_actions = action_node.actions.len();
                let hands = match action_node.player {
                    Player::Oop => oop_hands,
                    Player::Ip => ip_hands,
                };
                let inner: HashMap<Two, Vec<f64>> = hands.iter().map(|&hand| (hand, vec![0.0; n_actions])).collect();
                outer.insert(node_id, inner);
            }
        }
        outer
    }

    /// Every `(oop_hand, ip_hand)` pair that shares no card, and its weights.
    ///
    /// The hands already miss the board. Filtering once at construction avoids
    /// repeating the conflict check on every traversal in every iteration.
    fn build_hand_pairs(oop: &WeightedHands, ip: &WeightedHands) -> WeightedPairs {
        oop.as_slice()
            .iter()
            .flat_map(|&(oop_hand, oop_weight)| {
                ip.as_slice()
                    .iter()
                    .filter(move |(ip_hand, _)| !Solver::hands_conflict(oop_hand, *ip_hand))
                    .map(move |&(ip_hand, ip_weight)| ((oop_hand, ip_hand), (oop_weight, ip_weight)))
            })
            .unzip()
    }

    /// The range's hands that miss the board, sorted and without duplicates.
    ///
    /// `Combos` and `Twos` are hash sets, so their order changes from run to
    /// run. CFR updates regrets pair by pair, so the order changes the result.
    fn sorted_hands(range: &Combos, board_cards: &[Card]) -> Vec<Two> {
        let mut hands: Vec<Two> = range
            .iter()
            .flat_map(|combo| Twos::from(*combo).to_vec())
            .filter(|&h| !Solver::conflicts_with_board(h, board_cards))
            .collect();
        hands.sort_unstable();
        hands.dedup();
        hands
    }

    /// Returns `true` if either card in `hand` appears among the given board cards.
    ///
    /// Accepts a slice so the same function works for both 5-card boards (river
    /// trees) and 4-card boards (turn trees, where the river is not yet known).
    fn conflicts_with_board(hand: Two, board: &[Card]) -> bool {
        board.contains(&hand.first()) || board.contains(&hand.second())
    }

    /// Returns `true` if `oop` and `ip` share at least one card.
    fn hands_conflict(oop: Two, ip: Two) -> bool {
        oop.first() == ip.first()
            || oop.first() == ip.second()
            || oop.second() == ip.first()
            || oop.second() == ip.second()
    }

    /// Multiplies every entry in `strategy_sum` by `factor`.
    ///
    /// Used by DCFR's γ step: before this iteration adds its strategy, the
    /// sums of the `t` finished iterations are scaled by `(t / (t + 1))^γ`.
    fn scale_strategy_sum(strategy_sum: &mut HashMap<NodeId, HashMap<Two, Vec<f64>>>, factor: f64) {
        for hand_map in strategy_sum.values_mut() {
            for sums in hand_map.values_mut() {
                for s in sums.iter_mut() {
                    *s *= factor;
                }
            }
        }
    }

    /// Recursive CFR traversal. Returns the counterfactual value to OOP.
    ///
    /// - `oop_reach` — cumulative probability of OOP's actions reaching this node.
    /// - `ip_reach`  — cumulative probability of IP's actions reaching this node.
    ///
    /// **Counterfactual weighting**: regret updates are multiplied by the
    /// *opponent's* reach probability, not the acting player's. This is the key
    /// insight that makes CFR work under hidden information: each player's regret
    /// reflects how much better they could have done if they had *always* played
    /// action `a`, ignoring their own past play.
    ///
    /// For CFR+ the floor (`max(0, accumulated + delta)`) is applied inside
    /// [`RegretAccumulator::update`], so callers pass the raw delta.
    ///
    /// `showdown_map` holds pre-computed hand strength comparisons for every valid
    /// `(oop_hand, ip_hand)` pair, avoiding repeated seven-card evaluations at
    /// every showdown terminal.
    #[allow(clippy::too_many_arguments)] // seven game-state params + two mutable accumulators; no natural grouping reduces this
    fn traverse(
        node_id: NodeId,
        oop_hand: Two,
        ip_hand: Two,
        oop_reach: f64,
        ip_reach: f64,
        strategy_weight: f64,
        tree: &GameTree,
        showdown_map: &ShowdownMap,
        regrets: &mut RegretAccumulator,
        strategy_sum: &mut HashMap<NodeId, HashMap<Two, Vec<f64>>>,
    ) -> f64 {
        match tree.get(node_id) {
            Some(Node::Terminal(t)) => Solver::terminal_payoff(t, oop_hand, ip_hand, showdown_map),

            None => 0.0,

            Some(Node::Chance(chance_node)) => {
                // Average the values of all non-conflicting river runout branches.
                //
                // Each runout card is equi-probable conditional on neither player
                // holding it. Cards already in oop_hand or ip_hand have zero
                // probability for this specific hand pair and are skipped. The
                // remaining branches are averaged uniformly — their relative
                // probabilities are equal given the 4-card known board.
                //
                // The tree stores all 48 candidate runout cards (hand-agnostic).
                // Conflict filtering here is per-traversal (per hand pair), not
                // baked into the tree structure.
                let children: Vec<(Card, NodeId)> = chance_node.children.clone();
                let valid: Vec<(Card, NodeId)> = children
                    .into_iter()
                    .filter(|(card, _)| !oop_hand.contains_card(*card) && !ip_hand.contains_card(*card))
                    .collect();
                if valid.is_empty() {
                    return 0.0;
                }
                #[allow(clippy::cast_precision_loss)]
                let n = valid.len() as f64;
                let sum: f64 = valid
                    .iter()
                    .map(|(_, child_id)| {
                        Solver::traverse(
                            *child_id,
                            oop_hand,
                            ip_hand,
                            oop_reach,
                            ip_reach,
                            strategy_weight,
                            tree,
                            showdown_map,
                            regrets,
                            strategy_sum,
                        )
                    })
                    .sum();
                sum / n
            }

            Some(Node::Action(action_node)) => {
                let player = action_node.player;
                let acting_hand = match player {
                    Player::Oop => oop_hand,
                    Player::Ip => ip_hand,
                };
                let n_actions = action_node.actions.len();

                // Clone child list before releasing the borrow on `action_node`
                // (and therefore `tree`), so `tree` can be re-borrowed inside the
                // recursive calls below.
                let children: Vec<NodeId> = action_node.children.clone();

                // Derive current mixed strategy via regret-matching.
                // Clone the probabilities out before the recursive calls so we
                // release the immutable borrow on `regrets` — mutable borrows
                // happen inside `traverse` and in `regrets.update` below.
                let strategy: Vec<f64> = regrets.current_strategy(node_id, &acting_hand).map_or_else(
                    || {
                        #[allow(clippy::cast_precision_loss)]
                        let p = 1.0 / n_actions as f64;
                        vec![p; n_actions]
                    },
                    |af| af.as_slice().to_vec(),
                );

                // Accumulate strategy sum weighted by the acting player's reach.
                // The average strategy is: sum[a] / Σ sum[a] across all iterations.
                let acting_reach = match player {
                    Player::Oop => oop_reach,
                    Player::Ip => ip_reach,
                };
                if let Some(hand_map) = strategy_sum.get_mut(&node_id)
                    && let Some(sums) = hand_map.get_mut(&acting_hand)
                {
                    for (s, &p) in sums.iter_mut().zip(strategy.iter()) {
                        *s += strategy_weight * acting_reach * p;
                    }
                }

                // Recurse into each action's subtree.
                let mut child_values = vec![0.0_f64; n_actions];
                for (a, &child_id) in children.iter().enumerate() {
                    let (new_oop, new_ip) = match player {
                        Player::Oop => (oop_reach * strategy[a], ip_reach),
                        Player::Ip => (oop_reach, ip_reach * strategy[a]),
                    };
                    child_values[a] = Solver::traverse(
                        child_id,
                        oop_hand,
                        ip_hand,
                        new_oop,
                        new_ip,
                        strategy_weight,
                        tree,
                        showdown_map,
                        regrets,
                        strategy_sum,
                    );
                }

                // Node value = expected payoff to OOP under the current strategy.
                let node_value: f64 = strategy.iter().zip(child_values.iter()).map(|(&p, &v)| p * v).sum();

                // Counterfactual regret update, weighted by the *opponent's* reach.
                //
                // OOP regret for action a = child_value[a] - node_value
                //   (OOP maximises OOP utility — positive regret = should play a more)
                // IP regret for action a  = node_value - child_value[a]
                //   (IP minimises OOP utility — positive regret = a lowered OOP value,
                //    so IP should play it more)
                let counterparty_reach = match player {
                    Player::Oop => ip_reach,
                    Player::Ip => oop_reach,
                };
                let deltas: Vec<f64> = child_values
                    .iter()
                    .map(|&cv| match player {
                        Player::Oop => counterparty_reach * (cv - node_value),
                        Player::Ip => counterparty_reach * (node_value - cv),
                    })
                    .collect();
                regrets.update(node_id, acting_hand, &deltas);

                node_value
            }
        }
    }

    /// Payoff to OOP at a terminal node, in chips relative to the pot.
    ///
    /// Both players contribute symmetrically to the pot — each call or bet
    /// matches the opponent's wager — so OOP's net payoff is always ± `pot / 2`.
    /// The winner nets `+pot/2`; the loser nets `−pot/2`; a showdown tie pays 0.
    ///
    /// At showdown, the result is looked up from `showdown_map` rather than
    /// re-evaluating hands, since the board is fixed for the entire solve.
    fn terminal_payoff(terminal: &TerminalNode, oop_hand: Two, ip_hand: Two, showdown_map: &ShowdownMap) -> f64 {
        // Pot sizes in a river tree are always small relative to 2^52, so the
        // precision loss from u64→f64 is not meaningful for chip-level arithmetic.
        #[allow(clippy::cast_precision_loss)]
        let half_pot = terminal.pot as f64 / 2.0;
        match terminal.outcome {
            TerminalOutcome::Fold { winner: Player::Oop } => half_pot,
            TerminalOutcome::Fold { winner: Player::Ip } => -half_pot,
            TerminalOutcome::Showdown => {
                // Key includes `runout_river`: `None` for river trees (fixed board),
                // `Some(card)` for turn trees (river card from the chance node).
                // `Less` = oop_rank < ip_rank = OOP has stronger hand = OOP wins.
                match showdown_map.get(&(oop_hand, ip_hand, terminal.runout_river)) {
                    Some(Ordering::Less) => half_pot,
                    Some(Ordering::Greater) => -half_pot,
                    _ => 0.0, // tie or entry not in map (shouldn't happen in practice)
                }
            }
        }
    }

    /// Average OOP payoff when OOP best-responds to `profile`, then when IP
    /// does. The gap between the two is the exploitability.
    fn best_response_values(&self, profile: &StrategyProfile) -> (f64, f64) {
        if self.hand_pairs.is_empty() {
            return (0.0, 0.0);
        }
        // BTreeMap, not HashMap: the float sum below must run in a fixed order.
        // Hand → (its weight, opponent hands, their weights).
        let mut oop_opponents: BTreeMap<Two, (f64, Vec<Two>, Vec<f64>)> = BTreeMap::new();
        let mut ip_opponents: BTreeMap<Two, (f64, Vec<Two>, Vec<f64>)> = BTreeMap::new();
        for (&(oop_hand, ip_hand), &(oop_weight, ip_weight)) in self.hand_pairs.iter().zip(&self.pair_weights) {
            let (own, hands, reach) = oop_opponents.entry(oop_hand).or_default();
            *own = oop_weight;
            hands.push(ip_hand);
            reach.push(ip_weight);
            let (own, hands, reach) = ip_opponents.entry(ip_hand).or_default();
            *own = ip_weight;
            hands.push(oop_hand);
            reach.push(oop_weight);
        }
        let root = self.tree.root_id();
        let total = |responder: Player, opponents_of: &BTreeMap<Two, (f64, Vec<Two>, Vec<f64>)>| -> f64 {
            opponents_of
                .iter()
                .map(|(&hand, (own, opponents, reach))| {
                    own * self.best_response(root, responder, hand, opponents, reach, profile)
                })
                .sum()
        };
        let n = self.total_weight();
        (
            total(Player::Oop, &oop_opponents) / n,
            total(Player::Ip, &ip_opponents) / n,
        )
    }

    /// OOP payoff, summed over `opponents` and weighted by `reach`, when
    /// `responder` holds `hand` and plays its best response to `profile`.
    ///
    /// `DEFECT_031`: the responder does not see the opponent's hand. At its own
    /// nodes it picks one action for all `opponents` together. `reach` is how
    /// often the opponent's `profile` gets each opponent hand to this node.
    fn best_response(
        &self,
        node_id: NodeId,
        responder: Player,
        hand: Two,
        opponents: &[Two],
        reach: &[f64],
        profile: &StrategyProfile,
    ) -> f64 {
        let pair = |opponent: Two| match responder {
            Player::Oop => (hand, opponent),
            Player::Ip => (opponent, hand),
        };
        match self.tree.get(node_id) {
            None => 0.0,
            Some(Node::Terminal(terminal)) => opponents
                .iter()
                .zip(reach)
                .map(|(&opponent, &weight)| {
                    let (oop_hand, ip_hand) = pair(opponent);
                    weight * Solver::terminal_payoff(terminal, oop_hand, ip_hand, &self.showdown_map)
                })
                .sum(),
            Some(Node::Chance(chance_node)) => {
                // Each pair averages over the runout cards that miss both hands.
                let live_cards: Vec<usize> = opponents
                    .iter()
                    .map(|&opponent| {
                        chance_node
                            .children
                            .iter()
                            .filter(|(card, _)| !hand.contains_card(*card) && !opponent.contains_card(*card))
                            .count()
                    })
                    .collect();
                chance_node
                    .children
                    .iter()
                    .filter(|(card, _)| !hand.contains_card(*card))
                    .map(|&(card, child_id)| {
                        let child_reach: Vec<f64> = opponents
                            .iter()
                            .zip(reach)
                            .zip(&live_cards)
                            .map(|((&opponent, &weight), &live)| {
                                if live == 0 || opponent.contains_card(card) {
                                    0.0
                                } else {
                                    #[allow(clippy::cast_precision_loss)]
                                    let live = live as f64;
                                    weight / live
                                }
                            })
                            .collect();
                        self.best_response(child_id, responder, hand, opponents, &child_reach, profile)
                    })
                    .sum()
            }
            Some(Node::Action(action_node)) => {
                let n_actions = action_node.children.len();
                if action_node.player == responder {
                    let values = action_node
                        .children
                        .iter()
                        .map(|&child_id| self.best_response(child_id, responder, hand, opponents, reach, profile));
                    let best = match responder {
                        Player::Oop => values.fold(f64::NEG_INFINITY, f64::max),
                        Player::Ip => values.fold(f64::INFINITY, f64::min),
                    };
                    if best.is_finite() { best } else { 0.0 }
                } else {
                    action_node
                        .children
                        .iter()
                        .enumerate()
                        .map(|(action, &child_id)| {
                            let child_reach: Vec<f64> = opponents
                                .iter()
                                .zip(reach)
                                .map(|(&opponent, &weight)| {
                                    weight * Solver::probability(profile, node_id, opponent, action, n_actions)
                                })
                                .collect();
                            self.best_response(child_id, responder, hand, opponents, &child_reach, profile)
                        })
                        .sum()
                }
            }
        }
    }

    /// How often `hand` takes `action` at `node_id` under `profile`. A hand the
    /// profile does not cover plays every action equally.
    fn probability(profile: &StrategyProfile, node_id: NodeId, hand: Two, action: usize, n_actions: usize) -> f64 {
        profile
            .get(node_id, &hand)
            .and_then(|freqs| freqs.get(action))
            .unwrap_or_else(|| {
                #[allow(clippy::cast_precision_loss)]
                let uniform = 1.0 / n_actions as f64;
                uniform
            })
    }

    /// Builds the pre-computed showdown outcome map for a river-only solve.
    ///
    /// For each `(oop_hand, ip_hand)` pair, evaluates both seven-card hands and
    /// stores `oop_rank.cmp(&ip_rank)` under the key `(oop, ip, None)`. Called
    /// once in [`Solver::new`].
    ///
    /// The board is fixed for the entire river solve, so the matchup result is a
    /// pure function of the two hands and never changes across iterations.
    fn build_showdown_map(hand_pairs: &[(Two, Two)], board: &Board) -> ShowdownMap {
        hand_pairs
            .iter()
            .map(|&(oop, ip)| {
                let oop_rank = Seven::from_case_and_board(&oop, board).hand_rank_value();
                let ip_rank = Seven::from_case_and_board(&ip, board).hand_rank_value();
                ((oop, ip, None), oop_rank.cmp(&ip_rank))
            })
            .collect()
    }

    /// Builds the pre-computed showdown outcome map for a turn solve.
    ///
    /// For each `(oop_hand, ip_hand)` pair and each non-conflicting river runout
    /// card, evaluates the seven-card hands using the flop + turn + runout river
    /// and stores the result under key `(oop, ip, Some(river_card))`.
    ///
    /// Hand–card conflicts (runout card already in a player's hole cards) are
    /// filtered out here — those branches will never be visited by `traverse` for
    /// that hand pair anyway, so omitting their entries is harmless and saves
    /// memory.
    ///
    /// `runout_cards` is the set of all candidate river cards (52 minus the 4
    /// known board cards), computed once in [`Solver::new_turn`].
    fn build_turn_showdown_map(hand_pairs: &[(Two, Two)], board: &Board, runout_cards: &[Card]) -> ShowdownMap {
        hand_pairs
            .iter()
            .flat_map(|&(oop, ip)| {
                runout_cards
                    .iter()
                    .filter(move |&&card| !oop.contains_card(card) && !ip.contains_card(card))
                    .map(move |&card| {
                        let oop_rank = Seven::from_case_at_turn(oop, board.flop, board.turn, card).hand_rank_value();
                        let ip_rank = Seven::from_case_at_turn(ip, board.flop, board.turn, card).hand_rank_value();
                        ((oop, ip, Some(card)), oop_rank.cmp(&ip_rank))
                    })
            })
            .collect()
    }

    // end region Private helpers
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__gto__solver__tests {
    use super::*;
    use crate::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
    use crate::play::board::Board;
    use std::str::FromStr;

    fn make_solver() -> Solver {
        let oop = Combos::from_str("AA,KK").unwrap_or_default();
        let ip = Combos::from_str("QQ,JJ").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        Solver::new(SolverConfig::new(oop, ip, board, 1_000, 200))
    }

    #[test]
    fn solve_is_reproducible_across_freshly_parsed_ranges() {
        // Each `Combos::from_str` builds a new `HashSet` with its own random
        // hasher, so iteration order differs between the two solvers.
        let solve = || {
            let config = SolverConfig::new(
                Combos::from_str("AA,KK,QQ,AKs,AQs").unwrap_or_default(),
                Combos::from_str("JJ,TT,99,AJs,KQs").unwrap_or_default(),
                Board::from_str("Jd 8c 5h 3s 2d").unwrap_or_default(),
                1_000,
                200,
            )
            .with_max_iterations(20);
            let mut solver = Solver::new(config);
            let result = solver.solve();
            let nodes: Vec<NodeId> = solver.strategy_sum.keys().copied().collect();
            (result, nodes)
        };
        let (first, nodes) = solve();
        for _ in 0..4 {
            let (next, _) = solve();
            assert_eq!(next.exploitability.to_bits(), first.exploitability.to_bits());
            for &node in &nodes {
                assert_eq!(next.equilibrium.get_map(node), first.equilibrium.get_map(node));
            }
        }
    }

    #[test]
    fn short_stack_payoff_never_exceeds_the_stack() {
        // DEFECT_045: pot 500, stack 100. The most OOP can win is pot / 2 + stack.
        let config = SolverConfig::new(
            Combos::from_str("AA").unwrap_or_default(),
            Combos::from_str("KK").unwrap_or_default(),
            Board::from_str("Jd 8c 5h 3s 2d").unwrap_or_default(),
            100,
            500,
        )
        .with_bet_sizings(BetSizings::uniform(vec![BetSize::two_pot()]));
        let solver = Solver::new(config);
        let (oop_best, _) = solver.best_response_values(&solver.equilibrium());
        assert!(oop_best > 0.0);
        assert!(
            oop_best <= 350.0,
            "OOP best response {oop_best} is above pot / 2 + stack"
        );
    }

    #[test]
    fn test_solver_new_starts_at_iteration_zero() {
        assert_eq!(make_solver().iteration(), 0);
    }

    #[test]
    fn test_solver_hand_pairs_non_empty() {
        assert_ne!(
            make_solver().hand_pairs,
            [] as [(crate::arrays::two::Two, crate::arrays::two::Two); 0]
        );
    }

    #[test]
    fn test_solver_hand_pairs_no_card_conflicts() {
        let solver = make_solver();
        let board_cards: [Card; 5] = [
            solver.config.board.flop.first(),
            solver.config.board.flop.second(),
            solver.config.board.flop.third(),
            solver.config.board.turn,
            solver.config.board.river,
        ];
        for &(oop, ip) in &solver.hand_pairs {
            assert!(!Solver::conflicts_with_board(oop, &board_cards));
            assert!(!Solver::conflicts_with_board(ip, &board_cards));
            assert!(!Solver::hands_conflict(oop, ip));
        }
    }

    #[test]
    fn test_solver_iterate_increments_counter() {
        let mut solver = make_solver();
        solver.iterate();
        assert_eq!(solver.iteration(), 1);
        solver.iterate();
        assert_eq!(solver.iteration(), 2);
    }

    #[test]
    fn test_solver_iterate_does_not_panic() {
        let mut solver = make_solver();
        for _ in 0..5 {
            solver.iterate();
        }
    }

    #[test]
    fn test_solver_solve_runs_max_iterations() {
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200).with_max_iterations(7);
        let result = Solver::new(config).solve();
        assert_eq!(result.iterations, 7);
    }

    #[test]
    fn test_solver_equilibrium_not_empty_after_iterations() {
        let mut solver = make_solver();
        for _ in 0..10 {
            solver.iterate();
        }
        assert!(!solver.equilibrium().is_empty());
    }

    #[test]
    fn test_solver_equilibrium_frequencies_sum_to_one() {
        let mut solver = make_solver();
        for _ in 0..10 {
            solver.iterate();
        }
        let eq = solver.equilibrium();
        // Check every action node in the tree.
        for idx in 0..solver.tree.len() {
            let node_id = NodeId::new(idx);
            if let Some(hand_map) = eq.get_map(node_id) {
                for freq in hand_map.values() {
                    let sum: f64 = freq.as_slice().iter().sum();
                    assert!(
                        (sum - 1.0).abs() < 1e-9,
                        "Node {idx}: frequencies sum to {sum}, expected 1.0"
                    );
                }
            }
        }
    }

    #[test]
    fn test_compute_exploitability_non_negative_after_uniform_start() {
        // A uniform (unexploited) strategy is not Nash, so exploitability must
        // be ≥ 0. We verify the sign contract holds before any CFR runs.
        let solver = make_solver();
        let profile = solver.equilibrium(); // uniform before any iterations
        let expl = solver.compute_exploitability(&profile);
        assert!(expl >= -1e-9, "exploitability must be >= 0.0, got {expl}");
    }

    #[test]
    fn test_compute_exploitability_decreases_with_iterations() {
        // More CFR iterations should reduce exploitability.
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();

        let make = |iters: usize| {
            let config = SolverConfig::new(oop.clone(), ip.clone(), board, 1_000, 200)
                .with_max_iterations(iters)
                .with_target_exploitability(0.0);
            Solver::new(config).solve().exploitability
        };

        let expl_few = make(5);
        let expl_many = make(50);
        assert!(
            expl_many <= expl_few + 1e-6,
            "exploitability should decrease (or stay) with more iterations: \
             5 iters={expl_few:.4}, 50 iters={expl_many:.4}"
        );
    }

    #[test]
    fn test_compute_exploitability_solve_result_matches_manual_call() {
        // SolverResult::exploitability must equal compute_exploitability(&equilibrium).
        let oop = Combos::from_str("AA,KK").unwrap_or_default();
        let ip = Combos::from_str("QQ,JJ").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200).with_max_iterations(10);
        let mut solver = Solver::new(config);
        let result = solver.solve();
        let manual = solver.compute_exploitability(&result.equilibrium);
        assert!(
            (result.exploitability - manual).abs() < 1e-12,
            "SolverResult exploitability {:.6} != manual {:.6}",
            result.exploitability,
            manual
        );
    }

    #[test]
    fn test_solver_strong_range_learns_to_bet() {
        // In the polarized river AA always bets at Nash. The old version of
        // this test used a board straight, where every hand ties, and passed
        // only because folds overpaid the bettor (DEFECT_029).
        let mut solver = Solver::new(
            polarized_config()
                .with_max_iterations(500)
                .with_target_exploitability(0.0),
        );
        let result = solver.solve();
        let root = solver.tree.root_id();
        for hand in hands("AA") {
            let bet = result
                .equilibrium
                .get(root, &hand)
                .and_then(|f| f.get(1))
                .unwrap_or(0.0);
            assert!(bet > 0.9, "{hand} bets {bet:.3}");
        }
    }

    // ── CfrVariant convergence ───────────────────────────────────────────────

    /// Helper: solve AA vs KK on a blank river board for `n` iterations under
    /// the given CFR variant, return exploitability.
    fn exploitability_after(variant: CfrVariant, n: usize) -> f64 {
        let oop = Combos::from_str("AA,KK").unwrap_or_default();
        let ip = Combos::from_str("QQ,JJ").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200)
            .with_max_iterations(n)
            .with_target_exploitability(0.0)
            .with_cfr_variant(variant);
        Solver::new(config).solve().exploitability
    }

    #[test]
    fn test_cfr_variant_vanilla_runs() {
        // Smoke test: vanilla variant completes without panic.
        let expl = exploitability_after(CfrVariant::Vanilla, 20);
        assert!(expl >= 0.0);
    }

    #[test]
    fn test_cfr_variant_cfr_plus_runs() {
        let expl = exploitability_after(CfrVariant::CfrPlus, 20);
        assert!(expl >= 0.0);
    }

    #[test]
    fn test_cfr_variant_discounted_runs() {
        let expl = exploitability_after(
            CfrVariant::Discounted {
                alpha: 1.5,
                beta: 0.0,
                gamma: 2.0,
            },
            20,
        );
        assert!(expl >= 0.0);
    }

    #[test]
    fn test_cfr_plus_converges_faster_than_vanilla() {
        // CFR+ should reach lower exploitability than vanilla in 50 iterations.
        let vanilla = exploitability_after(CfrVariant::Vanilla, 50);
        let cfr_plus = exploitability_after(CfrVariant::CfrPlus, 50);
        assert!(
            cfr_plus < vanilla,
            "CFR+ exploitability ({cfr_plus:.4}) should be below vanilla ({vanilla:.4}) at 50 iters"
        );
    }

    #[test]
    fn test_dcfr_converges_faster_than_vanilla() {
        // DCFR (α=1.5, β=0) should reach lower exploitability than vanilla in 50 iterations.
        let vanilla = exploitability_after(CfrVariant::Vanilla, 50);
        let dcfr = exploitability_after(
            CfrVariant::Discounted {
                alpha: 1.5,
                beta: 0.0,
                gamma: 2.0,
            },
            50,
        );
        assert!(
            dcfr < vanilla,
            "DCFR exploitability ({dcfr:.4}) should be below vanilla ({vanilla:.4}) at 50 iters"
        );
    }

    // ── Solver::new_turn ─────────────────────────────────────────────────────

    fn make_turn_solver() -> Solver {
        // Use single-combo ranges to keep turn-tree tests fast in debug mode.
        // Turn trees are much larger than river trees: 44+ runout branches per
        // chance node × full river action subtree per branch.
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        // Board: flop=2h3d4c, turn=5s; river field (6h) is ignored by build_turn.
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        Solver::new_turn(SolverConfig::new(oop, ip, board, 1_000, 200))
    }

    #[test]
    fn test_solver_new_turn_starts_at_zero() {
        assert_eq!(make_turn_solver().iteration(), 0);
    }

    #[test]
    fn test_solver_new_turn_hand_pairs_non_empty() {
        assert_ne!(
            make_turn_solver().hand_pairs,
            [] as [(crate::arrays::two::Two, crate::arrays::two::Two); 0]
        );
    }

    #[test]
    fn test_solver_new_turn_hand_pairs_use_four_board_cards() {
        // With a turn tree, hands are only filtered against 4 board cards.
        // River card (6h) should NOT exclude hands containing 6h.
        // (AA, KK, QQ, JJ on board 2h3d4c5s — none conflict, so all pairs valid.)
        let solver = make_turn_solver();
        assert_ne!(
            solver.hand_pairs,
            [] as [(crate::arrays::two::Two, crate::arrays::two::Two); 0]
        );
    }

    #[test]
    fn test_solver_turn_iterate_increments_counter() {
        let mut solver = make_turn_solver();
        solver.iterate();
        assert_eq!(solver.iteration(), 1);
    }

    #[test]
    fn test_solver_turn_solve_runs_max_iterations() {
        // Use 1 pair (AA vs KK) and only 3 iterations to stay fast in debug mode.
        // Turn trees are expensive: each iteration traverses 44+ runout branches.
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200).with_max_iterations(3);
        let result = Solver::new_turn(config).solve();
        assert_eq!(result.iterations, 3);
        assert!(!result.equilibrium.is_empty());
    }

    #[test]
    fn test_solver_turn_exploitability_non_negative() {
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200).with_max_iterations(3);
        let result = Solver::new_turn(config).solve();
        assert!(
            result.exploitability >= -1e-9,
            "exploitability must be >= 0, got {}",
            result.exploitability
        );
    }

    // ── SolverResult save / load ──────────────────────────────────────────────

    fn small_result() -> SolverResult {
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let config = SolverConfig::new(oop, ip, board, 1_000, 200).with_max_iterations(5);
        Solver::new(config).solve()
    }

    fn assert_round_trip_eq(original: &SolverResult, loaded: &SolverResult) {
        assert_eq!(loaded.iterations, original.iterations);
        assert!((loaded.exploitability - original.exploitability).abs() < 1e-12);
        assert!(!loaded.equilibrium.is_empty());
    }

    #[test]
    fn test_solver_result_bytes_round_trip() {
        let original = small_result();
        let bytes = original.to_binary_bytes().expect("to_binary_bytes should succeed");
        let loaded = SolverResult::from_binary_bytes(&bytes).expect("from_binary_bytes should succeed");
        assert_round_trip_eq(&original, &loaded);
    }

    #[cfg(feature = "json")]
    #[test]
    fn test_solver_result_json_string_round_trip() {
        let original = small_result();
        let json = original.to_json_string().expect("to_json_string should succeed");
        let loaded = SolverResult::from_json_str(&json).expect("from_json_str should succeed");
        assert_round_trip_eq(&original, &loaded);
    }

    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_binary_round_trip() {
        let original = small_result();
        let path = std::env::temp_dir().join("pkcore_test_solver_binary.bin");
        original.save_binary(&path).expect("save_binary should succeed");
        let loaded = SolverResult::load_binary(&path).expect("load_binary should succeed");
        assert_round_trip_eq(&original, &loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(all(feature = "json", feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_json_round_trip() {
        let original = small_result();
        let path = std::env::temp_dir().join("pkcore_test_solver_json.json");
        original.save_json(&path).expect("save_json should succeed");
        let loaded = SolverResult::load_json(&path).expect("load_json should succeed");
        assert_round_trip_eq(&original, &loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_default_save_load_round_trip() {
        // save/load use binary by default (debug-json feature not enabled in tests).
        let original = small_result();
        let path = std::env::temp_dir().join("pkcore_test_solver_default.bin");
        original.save(&path).expect("save should succeed");
        let loaded = SolverResult::load(&path).expect("load should succeed");
        assert_round_trip_eq(&original, &loaded);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_solver_result_binary_smaller_than_json() {
        // Sanity check: postcard output should be more compact than JSON.
        let result = small_result();
        let bin = postcard::to_allocvec(&result).unwrap();
        let json = serde_json::to_string(&result).unwrap();
        assert!(
            bin.len() < json.len(),
            "binary ({} bytes) should be smaller than JSON ({} bytes)",
            bin.len(),
            json.len()
        );
    }

    #[cfg(feature = "json")]
    #[test]
    fn test_solver_result_from_bad_json_returns_json_error() {
        let result = SolverResult::from_json_str("not valid json {{{{");
        assert!(matches!(result.unwrap_err(), SolverError::Json(_)));
    }

    #[test]
    fn test_solver_result_from_bad_binary_returns_binary_error() {
        let result = SolverResult::from_binary_bytes(b"this is not bincode");
        assert!(matches!(result.unwrap_err(), SolverError::Binary(_)));
    }

    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_load_missing_file_returns_io_error() {
        let result = SolverResult::load_binary("/tmp/pkcore_nonexistent_file_xyz.bin");
        assert!(matches!(result.unwrap_err(), SolverError::Io(_)));
    }

    #[cfg(all(feature = "json", feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_load_bad_json_returns_json_error() {
        let path = std::env::temp_dir().join("pkcore_test_bad_json.json");
        std::fs::write(&path, b"not valid json {{{{").unwrap();
        let result = SolverResult::load_json(&path);
        assert!(matches!(result.unwrap_err(), SolverError::Json(_)));
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(all(feature = "persistence", not(target_arch = "wasm32")))]
    #[test]
    fn test_solver_result_load_bad_binary_returns_binary_error() {
        let path = std::env::temp_dir().join("pkcore_test_bad_bin.bin");
        std::fs::write(&path, b"this is not bincode").unwrap();
        let result = SolverResult::load_binary(&path);
        assert!(matches!(result.unwrap_err(), SolverError::Binary(_)));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_dcfr_discount_factor_formula() {
        // DCFR discounts only finished iterations. Iteration 1 has none, so one
        // DCFR iteration must match one vanilla iteration exactly. The factors
        // themselves are checked in `dcfr_discounts_the_regret_of_finished_iterations`.
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();

        // Vanilla: no discount, regret accumulates linearly.
        let vanilla_config = SolverConfig::new(oop.clone(), ip.clone(), board, 1_000, 200)
            .with_max_iterations(1)
            .with_cfr_variant(CfrVariant::Vanilla);
        let vanilla_expl = Solver::new(vanilla_config).solve().exploitability;

        let dcfr_config = SolverConfig::new(oop, ip, board, 1_000, 200)
            .with_max_iterations(1)
            .with_cfr_variant(CfrVariant::Discounted {
                alpha: 1.5,
                beta: 0.0,
                gamma: 2.0,
            });
        let dcfr_expl = Solver::new(dcfr_config).solve().exploitability;

        assert!(
            (vanilla_expl - dcfr_expl).abs() < 1e-9,
            "at t=1 DCFR discount acts on zero regret — exploitability must equal vanilla \
             (vanilla={vanilla_expl:.6}, dcfr={dcfr_expl:.6})"
        );
    }

    // ── The polarized river: a game with a known answer ─────────────────────
    //
    // OOP holds the nuts (AA) or air (QQ), half the time each. IP holds a
    // bluff catcher (KK). The board pairs nobody. Pot 200, one bet size: pot.
    //
    // Nash: AA always bets. QQ bets half the time, so one bet in three is a
    // bluff. IP calls a bet half the time. After a check, IP checks back.
    // OOP's game value is 50: AA wins 200 on average, QQ loses 100.

    fn polarized_config() -> SolverConfig {
        SolverConfig::new(
            Combos::from_str("AA,QQ").unwrap_or_default(),
            Combos::from_str("KK").unwrap_or_default(),
            Board::from_str("Jd 8c 5h 3s 2d").unwrap_or_default(),
            1_000,
            200,
        )
        .with_bet_sizings(BetSizings::uniform(vec![BetSize::pot()]))
    }

    fn hands(range: &str) -> Vec<Two> {
        Combos::from_str(range)
            .unwrap_or_default()
            .iter()
            .flat_map(|combo| Twos::from(*combo).to_vec())
            .collect()
    }

    fn child(solver: &Solver, node: NodeId, action: usize) -> NodeId {
        match solver.tree.get(node) {
            Some(Node::Action(n)) => n.children[action],
            other => panic!("expected an action node at {node}, got {other:?}"),
        }
    }

    /// The Nash equilibrium of the polarized river, written out by hand.
    fn polarized_nash(solver: &Solver) -> StrategyProfile {
        let root = solver.tree.root_id();
        let ip_after_check = child(solver, root, 0);
        let oop_facing_bet = child(solver, ip_after_check, 1);
        let ip_facing_bet = child(solver, root, 1);

        let freqs = |range: &str, mix: Vec<f64>| -> HashMap<Two, ActionFrequencies> {
            hands(range)
                .into_iter()
                .map(|hand| (hand, ActionFrequencies::from_normalized(mix.clone())))
                .collect()
        };
        let mut root_mix = freqs("AA", vec![0.0, 1.0]);
        root_mix.extend(freqs("QQ", vec![0.5, 0.5]));
        let mut facing_mix = freqs("AA", vec![0.0, 1.0]);
        facing_mix.extend(freqs("QQ", vec![1.0, 0.0]));

        StrategyProfile::from_map(HashMap::from([
            (root, root_mix),
            (ip_after_check, freqs("KK", vec![1.0, 0.0])),
            (oop_facing_bet, facing_mix),
            (ip_facing_bet, freqs("KK", vec![0.5, 0.5])),
        ]))
    }

    #[test]
    fn analytic_equilibrium_has_zero_exploitability() {
        let solver = Solver::new(polarized_config());
        let nash = polarized_nash(&solver);
        let exploitability = solver.compute_exploitability(&nash);
        assert!(exploitability.abs() < 1e-9, "exploitability {exploitability}");
    }

    // ── DEFECT_030: what each variant does to the stored sums ───────────────

    #[test]
    fn dcfr_weights_iteration_s_by_s_over_t_to_the_gamma() {
        // After 10 iterations of the default DCFR (γ = 2), iteration 1 keeps
        // (1/10)² of the weight of iteration 10. The old β = 0 rule kept 2⁻⁹.
        let variant = CfrVariant::default();
        let mut first = Discounts::for_iteration(&variant, 1).strategy_weight;
        for t in 2..=10 {
            first *= Discounts::for_iteration(&variant, t).strategy_sum;
        }
        let last = Discounts::for_iteration(&variant, 10).strategy_weight;
        assert!((first / last - 0.01).abs() < 1e-12, "ratio {}", first / last);
    }

    #[test]
    fn dcfr_discounts_the_regret_of_finished_iterations() {
        // At the start of iteration 3, iterations 1 and 2 are done: t = 2.
        let discounts = Discounts::for_iteration(&CfrVariant::default(), 3);
        let two_to_alpha = 2.0_f64.powf(1.5);
        assert!((discounts.positive_regret - two_to_alpha / (two_to_alpha + 1.0)).abs() < 1e-12);
        assert!((discounts.negative_regret - 0.5).abs() < 1e-12);
        assert!((discounts.strategy_sum - (2.0_f64 / 3.0).powi(2)).abs() < 1e-12);
    }

    #[test]
    fn cfr_plus_weights_iteration_t_by_t() {
        let discounts = Discounts::for_iteration(&CfrVariant::CfrPlus, 7);
        assert_eq!(discounts.strategy_weight, 7.0);
        assert_eq!(discounts.strategy_sum, 1.0);
    }

    #[test]
    fn vanilla_never_discounts() {
        let discounts = Discounts::for_iteration(&CfrVariant::Vanilla, 7);
        assert_eq!(
            (
                discounts.positive_regret,
                discounts.negative_regret,
                discounts.strategy_sum,
                discounts.strategy_weight
            ),
            (1.0, 1.0, 1.0, 1.0)
        );
    }

    #[test]
    fn only_cfr_plus_floors_regret() {
        let floors = |variant: CfrVariant| {
            Solver::new(polarized_config().with_cfr_variant(variant))
                .regrets
                .floors()
        };
        assert!(floors(CfrVariant::CfrPlus));
        assert!(!floors(CfrVariant::Vanilla));
        assert!(!floors(CfrVariant::default()));
    }

    #[test]
    fn default_solver_converges_on_the_polarized_river() {
        let result = Solver::new(
            polarized_config()
                .with_max_iterations(1_000)
                .with_target_exploitability(0.0),
        )
        .solve();
        assert!(result.exploitability < 0.5, "exploitability {}", result.exploitability);
    }

    // ── The early stop (EPIC-129, item 3c) ───────────────────────────────────

    #[test]
    fn solve_stops_at_the_target() {
        let config = polarized_config()
            .with_max_iterations(5_000)
            .with_target_exploitability(1.0)
            .with_check_every(10);
        let mut solver = Solver::new(config);
        let result = solver.solve();
        assert!(result.exploitability <= 1.0, "exploitability {}", result.exploitability);
        assert!(result.iterations < 5_000);
        assert_eq!(result.iterations % 10, 0);
        // The result is the one that was measured at the stop.
        let again = solver.compute_exploitability(&result.equilibrium);
        assert_eq!(result.exploitability.to_bits(), again.to_bits());
    }

    #[test]
    fn solve_stops_at_the_first_check_that_meets_the_target() {
        let config = polarized_config()
            .with_max_iterations(5_000)
            .with_target_exploitability(1.0)
            .with_check_every(10);
        let stopped = Solver::new(config.clone()).solve().iterations;
        let mut solver = Solver::new(config);
        for iteration in 1..stopped {
            solver.iterate();
            if iteration % 10 == 0 {
                assert!(
                    solver.compute_exploitability(&solver.equilibrium()) > 1.0,
                    "{iteration}"
                );
            }
        }
    }

    #[test]
    fn solve_without_a_target_runs_to_the_cap() {
        for target in [0.0, -1.0, f64::NAN] {
            let config = polarized_config()
                .with_max_iterations(300)
                .with_target_exploitability(target)
                .with_check_every(1);
            assert_eq!(Solver::new(config).solve().iterations, 300, "target {target}");
        }
    }

    #[test]
    fn a_target_that_is_not_met_runs_to_the_cap() {
        let config = polarized_config()
            .with_max_iterations(30)
            .with_target_exploitability(1e-9);
        let result = Solver::new(config).solve();
        assert_eq!(result.iterations, 30);
        assert!(result.exploitability > 1e-9);
    }

    #[test]
    fn a_default_solve_may_stop_early() {
        let result = Solver::new(polarized_config()).solve();
        assert!(result.iterations < 10_000);
        assert!(result.exploitability <= 0.1, "exploitability {}", result.exploitability);
    }

    #[test]
    fn checking_does_not_change_the_strategy() {
        let config = polarized_config().with_max_iterations(60);
        let plain = Solver::new(config.clone().with_target_exploitability(0.0)).solve();
        let checked = Solver::new(config.with_target_exploitability(1e-9).with_check_every(1)).solve();
        assert_eq!(plain.exploitability.to_bits(), checked.exploitability.to_bits());
    }

    #[test]
    fn a_check_interval_of_zero_checks_every_iteration() {
        let config = polarized_config()
            .with_max_iterations(5_000)
            .with_target_exploitability(1.0);
        let zero = Solver::new(config.clone().with_check_every(0)).solve();
        let one = Solver::new(config.with_check_every(1)).solve();
        assert_eq!(zero.iterations, one.iterations);
    }

    // ── Weighted ranges and scoring (EPIC-129, items 2d, 3a, 3b) ─────────────

    fn weighted(oop: &[(&str, f64)], ip: &[(&str, f64)]) -> Result<Solver, SolverError> {
        let range = |parts: &[(&str, f64)]| {
            WeightedHands::new(
                parts
                    .iter()
                    .flat_map(|(range, weight)| hands(range).into_iter().map(|hand| (hand, *weight)))
                    .collect(),
            )
        };
        let config = polarized_config()
            .with_max_iterations(200)
            .with_target_exploitability(0.0);
        Solver::new_weighted(config, range(oop)?, range(ip)?)
    }

    fn assert_same_bits(left: &mut Solver, right: &mut Solver) {
        let (one, two) = (left.solve(), right.solve());
        assert_eq!(one.exploitability.to_bits(), two.exploitability.to_bits());
        for index in 0..left.tree.len() {
            let node = NodeId::new(index);
            for (hand, _) in left.oop.as_slice().iter().chain(left.ip.as_slice()) {
                assert_eq!(one.equilibrium.get(node, hand), two.equilibrium.get(node, hand));
            }
        }
    }

    #[test]
    fn weighted_hands_refuses_bad_input() {
        let aces = hands("AA");
        let bad = |hands: Vec<(Two, f64)>| matches!(WeightedHands::new(hands), Err(SolverError::Range(_)));
        assert!(bad(vec![]));
        assert!(bad(vec![(aces[0], 0.0)]));
        assert!(bad(vec![(aces[0], -0.5), (aces[1], 1.0)]));
        assert!(bad(vec![(aces[0], f64::NAN)]));
        assert!(bad(vec![(aces[0], f64::INFINITY)]));
        assert!(bad(vec![(aces[0], 1.0), (aces[0], 0.5)]));
        assert!(bad(vec![(Two::default(), 1.0)]));
    }

    #[test]
    fn weighted_hands_finds_a_weight_in_any_order() {
        let input: Vec<(Two, f64)> = hands("AA").into_iter().zip([0.1, 0.2, 0.3, 0.4, 0.5, 0.6]).collect();
        let range = WeightedHands::new(input.clone()).unwrap();
        for (hand, weight) in input {
            assert_eq!(range.weight(hand).to_bits(), weight.to_bits());
        }
        assert_eq!(range.weight(hands("KK")[0]), 0.0);
        assert!(range.as_slice().is_sorted_by_key(|(hand, _)| *hand));
    }

    #[test]
    fn uniform_weights_give_the_same_bits_as_before() {
        let config = polarized_config()
            .with_max_iterations(200)
            .with_target_exploitability(0.0);
        let mut weighted = weighted(&[("AA", 1.0), ("QQ", 1.0)], &[("KK", 1.0)]).unwrap();
        assert_same_bits(&mut weighted, &mut Solver::new(config));
    }

    #[test]
    fn doubling_every_weight_changes_nothing() {
        let mut one = weighted(&[("AA", 0.3), ("QQ", 0.7)], &[("KK", 0.9)]).unwrap();
        let mut two = weighted(&[("AA", 0.6), ("QQ", 1.4)], &[("KK", 1.8)]).unwrap();
        assert_same_bits(&mut one, &mut two);
    }

    #[test]
    fn a_zero_weight_hand_never_acts() {
        let mut with = weighted(&[("AA", 1.0), ("QQ", 1.0), ("99", 0.0)], &[("KK", 1.0)]).unwrap();
        let mut without = weighted(&[("AA", 1.0), ("QQ", 1.0)], &[("KK", 1.0)]).unwrap();
        assert_eq!(with.hand_pairs(), without.hand_pairs());
        assert_same_bits(&mut with, &mut without);
    }

    /// `DEFECT_069`: only the ratio of the weights matters, at any size.
    #[test]
    fn the_size_of_the_weights_does_not_matter() {
        for (oop, ip) in [(1e-200, 1e-200), (1e308, 1e308), (1e308, 1e-300)] {
            let mut plain = weighted(&[("AA", 1.0), ("QQ", 0.5)], &[("KK", 1.0)]).unwrap();
            let mut scaled = weighted(&[("AA", oop), ("QQ", oop * 0.5)], &[("KK", ip)]).unwrap();
            assert_same_bits(&mut plain, &mut scaled);
        }
    }

    /// `DEFECT_069`: the likely hands share a card, and the rest are too small
    /// to add up.
    #[test]
    fn weights_too_small_to_add_up_are_an_error() {
        let range = |likely: &str, rare: &str| {
            let hand = |text: &str| Two::from_str(text).unwrap();
            WeightedHands::new(vec![(hand(likely), 1.0), (hand(rare), 1e-200)]).unwrap()
        };
        // Only Qs Jh against Kh Th can be dealt.
        let clash = Solver::new_weighted(polarized_config(), range("As Kh", "Qs Jh"), range("As Qs", "Kh Th"));
        assert!(matches!(clash, Err(SolverError::Range(_))));
        // One rare hand is no problem.
        assert!(Solver::new_weighted(polarized_config(), range("As Kh", "Qs Jh"), range("Ac Qc", "Kh Th")).is_ok());
    }

    #[test]
    fn an_empty_range_is_an_error() {
        assert!(matches!(weighted(&[], &[("KK", 1.0)]), Err(SolverError::Range(_))));
        // The only two hands share a card.
        let ace = |hand: Two| WeightedHands::new(vec![(hand, 1.0)]).unwrap();
        let clash = Solver::new_weighted(polarized_config(), ace(Two::HAND_AS_AH), ace(Two::HAND_AS_AD));
        assert!(matches!(clash, Err(SolverError::Range(_))));
    }

    #[test]
    fn a_weighted_hand_on_the_board_is_an_error() {
        // The board has the jack of diamonds.
        assert!(matches!(
            weighted(&[("JJ", 1.0)], &[("KK", 1.0)]),
            Err(SolverError::Range(_))
        ));
    }

    /// QQ at half weight: 6 value hands and 3 bluffs. The pot-size bet needs
    /// exactly one bluff for two value hands, so every QQ bets. IP cannot gain:
    /// call or fold, OOP wins 100 on average. If IP calls half the time, QQ
    /// makes as much by a check.
    #[test]
    fn half_weight_bluffs_all_bet_and_the_value_is_one_hundred() {
        let mut solver = weighted(&[("AA", 1.0), ("QQ", 0.5)], &[("KK", 1.0)]).unwrap();
        let mut nash = polarized_nash(&solver);
        let root = solver.tree.root_id();
        for hand in hands("QQ") {
            nash.get_mut(root)
                .unwrap()
                .insert(hand, ActionFrequencies::from_normalized(vec![0.0, 1.0]));
        }
        let score = solver.score(&nash).unwrap();
        assert!((score.value - 100.0).abs() < 1e-9, "{score:?}");
        assert!((score.best_response[0] - 100.0).abs() < 1e-9, "{score:?}");
        assert!((score.best_response[1] + 100.0).abs() < 1e-9, "{score:?}");

        let result = solver.solve();
        let score = solver.score(&result.equilibrium).unwrap();
        assert!((score.value - 100.0).abs() < 5.0, "{score:?}");
    }

    #[test]
    fn score_matches_compute_exploitability() {
        let mut solver = Solver::new(polarized_config().with_max_iterations(100));
        let result = solver.solve();
        let score = solver.score(&result.equilibrium).unwrap();
        assert_eq!(score.exploitability.to_bits(), result.exploitability.to_bits());
        assert!(score.best_response[0] >= score.value);
        assert!(score.best_response[1] >= -score.value);
    }

    #[test]
    fn analytic_equilibrium_scores_zero() {
        let solver = Solver::new(polarized_config());
        let score = solver.score(&polarized_nash(&solver)).unwrap();
        assert!(score.exploitability.abs() < 1e-9, "{score:?}");
        assert!((score.value - 50.0).abs() < 1e-9, "{score:?}");
    }

    #[test]
    fn score_works_on_a_turn_tree() {
        let config = polarized_config().with_max_iterations(1);
        let mut solver = Solver::new_turn(config);
        let result = solver.solve();
        let score = solver.score(&result.equilibrium).unwrap();
        assert!(score.best_response[0] >= score.value - 1e-9, "{score:?}");
        assert!(score.best_response[1] >= -score.value - 1e-9, "{score:?}");
    }

    #[test]
    fn score_refuses_a_profile_with_a_missing_hand() {
        let solver = Solver::new(polarized_config());
        let mut profile = polarized_nash(&solver);
        profile.get_mut(solver.tree.root_id()).unwrap().remove(&hands("QQ")[0]);
        assert!(matches!(solver.score(&profile), Err(SolverError::Profile(_))));
        let empty = StrategyProfile::from_map(HashMap::new());
        assert!(matches!(solver.score(&empty), Err(SolverError::Profile(_))));
    }

    #[test]
    fn exploitability_fraction_is_a_share_of_the_pot() {
        let mut result = small_result();
        result.exploitability = 5.0;
        assert!((result.exploitability_fraction(200) - 0.025).abs() < 1e-12);
    }

    #[test]
    fn exploitability_fraction_of_an_empty_pot_is_infinite() {
        let mut result = small_result();
        result.exploitability = 5.0;
        assert!(result.exploitability_fraction(0).is_infinite());
        result.exploitability = 0.0;
        assert!(result.exploitability_fraction(0).abs() < f64::EPSILON);
    }

    #[test]
    fn analytic_equilibrium_is_worth_fifty_to_oop() {
        let solver = Solver::new(polarized_config());
        let (best_for_oop, best_for_ip) = solver.best_response_values(&polarized_nash(&solver));
        assert!((best_for_oop - 50.0).abs() < 1e-9, "OOP best response {best_for_oop}");
        assert!((best_for_ip - 50.0).abs() < 1e-9, "IP best response {best_for_ip}");
    }

    #[test]
    fn calling_station_is_exploitable_by_twenty_five() {
        // IP calls every bet. OOP stops bluffing QQ (-100) and AA wins 300:
        // OOP's best response is worth 100, so the gap is (100 - 50) / 2.
        let solver = Solver::new(polarized_config());
        let mut profile = polarized_nash(&solver);
        let ip_facing_bet = child(&solver, solver.tree.root_id(), 1);
        if let Some(by_hand) = profile.get_mut(ip_facing_bet) {
            for freqs in by_hand.values_mut() {
                *freqs = ActionFrequencies::from_normalized(vec![0.0, 1.0]);
            }
        }
        let exploitability = solver.compute_exploitability(&profile);
        assert!((exploitability - 25.0).abs() < 1e-9, "exploitability {exploitability}");
    }

    #[test]
    fn test_fold_payoff_is_half_pot() {
        // When one player folds, the winner collects exactly half the pot from
        // the OOP perspective. Build the smallest possible river tree (one pair
        // of hands, check-or-fold sizing) and verify that the exploitability
        // calculation — which internally calls terminal_payoff — stays finite
        // and consistent with the known pot size.
        //
        // AA vs KK on a blank board: AA is a near-certain favourite so the
        // equilibrium has IP (KK) folding frequently to a pot-sized bet.
        // After enough iterations the OOP best-response value should be close
        // to +half_pot (the amount won when IP folds), not zero or negative.
        let oop = Combos::from_str("AA").unwrap_or_default();
        let ip = Combos::from_str("KK").unwrap_or_default();
        let board = Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default();
        let pot: u64 = 200;
        let half_pot = pot as f64 / 2.0;

        let config = SolverConfig::new(oop, ip, board, 1_000, pot)
            .with_max_iterations(100)
            .with_target_exploitability(0.0);
        let result = Solver::new(config).solve();

        // exploitability is the average best-response gain per hand matchup.
        // It must be non-negative (a best responder never does worse than Nash)
        // and bounded by half_pot (you can't win more than the pot on a fold).
        assert!(
            result.exploitability >= -1e-9,
            "exploitability must be >= 0, got {:.6}",
            result.exploitability
        );
        assert!(
            result.exploitability <= half_pot + 1e-9,
            "exploitability ({:.4}) cannot exceed half_pot ({half_pot})",
            result.exploitability
        );
    }

    /// A hand that holds a board card cannot be dealt, so it has no strategy.
    #[test]
    fn equilibrium_has_no_hand_that_touches_the_board() {
        let config = SolverConfig::new(
            Combos::from_str("JJ,AA").unwrap(),
            Combos::from_str("88,KK").unwrap(),
            Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
            1_000,
            200,
        )
        .with_max_iterations(5);
        let river: fn(SolverConfig) -> Solver = Solver::new;
        for new in [river, Solver::new_turn] {
            let solver = new(config.clone());
            let root = solver.root_id();
            let profile = solver.equilibrium();
            assert!(profile.get(root, &Two::HAND_JD_JC).is_none());
            assert!(profile.get(root, &Two::HAND_JH_JC).is_some());
        }
    }
}
