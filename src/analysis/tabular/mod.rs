//! Textbook equilibrium solvers for small games. Behind the `tabular` feature.
//!
//! These solvers keep one row of numbers per information set, for any
//! [`ExtensiveGame`]. They are made to be correct and easy to read. For hold'em,
//! use [`Solver`](crate::analysis::gto::solver::Solver). See
//! `docs/epics/EPIC-128_The_Algorithm_Bench.md`.
//!
//! The sampling solvers draw a part of the game and walk the rest. On average,
//! each one does what vanilla CFR does. See
//! `docs/epics/EPIC-141_The_Sampling_Family.md`.
//!
//! | Solver | Private deals | Public deals | Their actions | My actions |
//! |---|---|---|---|---|
//! | [`Cfr`](cfr::Cfr) | all | all | all | all |
//! | [`PublicChanceSampling`](public_chance_sampling::PublicChanceSampling) | all | one | all | all |
//! | [`ChanceSampling`](chance_sampling::ChanceSampling) | one | one | all | all |
//! | [`ExternalSampling`](external_sampling::ExternalSampling) | one | one | one | all |
//! | [`OutcomeSampling`](outcome_sampling::OutcomeSampling) | one | one | one | one |
//!
//! # Examples
//!
//! ```
//! use pkcore::analysis::gto::solver_config::CfrVariant;
//! use pkcore::analysis::tabular::TabularSolver;
//! use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
//! use pkcore::games::extensive::BestResponse;
//! use pkcore::games::kuhn::KuhnGame;
//!
//! let config = CfrConfig { variant: CfrVariant::CfrPlus, order: UpdateOrder::Alternating };
//! let mut solver = Cfr::new(KuhnGame, config).unwrap();
//! solver.run(400).unwrap();
//!
//! let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
//! assert!(gap.exploitability < 0.001);
//! ```

use crate::PKError;
use crate::games::extensive::{ExtensiveGame, TabularProfile};

pub mod cfr;
pub mod chance_sampling;
mod chance_walk;
pub mod convergence;
pub mod external_sampling;
pub mod fictitious_play;
pub mod info_table;
pub mod outcome_sampling;
mod picks;
pub mod public_chance_sampling;
pub mod trace;
mod tree;

/// Anything that improves a strategy one iteration at a time.
///
/// # Domain
///
/// - **Role:** specification
/// - **Invariants:**
///   - two runs of `a` and `b` iterations equal one run of `a + b`
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
/// solver.run(10).unwrap();
/// assert_eq!(solver.iteration(), 10);
/// ```
pub trait TabularSolver<G: ExtensiveGame> {
    /// The game being solved.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::leduc::{LeducGame, LeducRules};
    ///
    /// let solver = Cfr::new(LeducGame::default(), CfrConfig::default()).unwrap();
    /// assert_eq!(solver.game().rules(), LeducRules::southey());
    /// ```
    fn game(&self) -> &G;

    /// Does `iterations` more.
    ///
    /// # Errors
    ///
    /// Passes on any error from the game.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// assert!(solver.run(1).is_ok());
    /// ```
    fn run(&mut self, iterations: u64) -> Result<(), PKError>;

    /// How many iterations are done.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(Cfr::new(KuhnGame, CfrConfig::default()).unwrap().iteration(), 0);
    /// ```
    fn iteration(&self) -> u64;

    /// How many game states all iterations have visited. This is the fair way
    /// to compare a sampling algorithm with one that walks the whole tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// solver.run(2).unwrap();
    /// assert_eq!(solver.states_visited(), 2 * 55);
    /// ```
    fn states_visited(&self) -> u64;

    /// How many public states all walks have entered, each counted once per
    /// walk. A public state is what someone who sees no private card can tell
    /// apart. This is the fair unit for a method that handles every private hand
    /// at one public state together.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// solver.run(2).unwrap();
    /// // The deal, then nine betting sequences.
    /// assert_eq!(solver.public_states_visited(), 2 * 10);
    /// ```
    fn public_states_visited(&self) -> u64;

    /// The average strategy so far. This is the one that converges.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// assert_eq!(solver.average_profile().len(), 12);
    /// ```
    fn average_profile(&self) -> TabularProfile<G::InfoSet>;

    /// A short name for tables, such as `cfr+ (alt)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(Cfr::new(KuhnGame, CfrConfig::default()).unwrap().label(), "dcfr");
    /// ```
    fn label(&self) -> String;
}
