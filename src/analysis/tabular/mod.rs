//! Textbook equilibrium solvers for small games. Behind the `tabular` feature.
//!
//! These solvers keep one row of numbers per information set, for any
//! [`ExtensiveGame`]. They are made to be correct and easy to read. For hold'em,
//! use [`Solver`](crate::analysis::gto::solver::Solver). See
//! `docs/epics/EPIC-128_The_Algorithm_Bench.md`.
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
pub mod convergence;
pub mod external_sampling;
pub mod fictitious_play;
pub mod info_table;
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
