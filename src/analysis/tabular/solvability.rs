//! How hard a game is to solve, and how long luck hides the one who solved it.
//!
//! Every game gets the same solver, so the rows compare. It is alternating DCFR:
//! on Leduc with the published bets it is ahead of every other deterministic
//! solver here at each checkpoint from 25 to 1,600 iterations. A sampling solver
//! would make the cost depend on a seed.
//!
//! This is the cost of an **exact** solution of a **small** game. It does not
//! measure real bots, and it does not say how a real game behaves. See
//! `docs/epics/EPIC-140_The_Solvability_Ladder.md`.
//!
//! # Examples
//!
//! ```
//! use pkcore::analysis::tabular::solvability::{Solvability, SolvabilityConfig};
//! use pkcore::games::kuhn::KuhnGame;
//!
//! let row = Solvability::measure(&KuhnGame, SolvabilityConfig::default()).unwrap();
//! assert!(row.cost.reached);
//! assert!(row.versus_uniform.edge > row.versus_early.edge);
//! ```

use crate::PKError;
use crate::analysis::gto::solver_config::CfrVariant;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
use crate::analysis::tabular::convergence::Convergence;
use crate::games::extensive::{ExtensiveGame, NashGap, TabularProfile};
use crate::games::measure::{GameSize, Matchup};

// ── SolvabilityConfig ────────────────────────────────────────────────────────

/// When to stop solving, and when not to start.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::solvability::SolvabilityConfig;
///
/// let rough = SolvabilityConfig { target: 0.01, ..SolvabilityConfig::default() };
/// assert_eq!(rough.max_iterations, 10_000);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolvabilityConfig {
    /// Exploitability to reach, in chips a hand. With an ante of 1, that is antes.
    ///
    /// A loose target can stop the solver before the opponent who
    /// [studied a little](Solvability::EARLY_ITERATIONS). That row then has no
    /// edge to show.
    pub target: f64,
    /// Iterations between two looks at the exploitability.
    pub check_every: u64,
    /// Iterations after which the solver gives up.
    pub max_iterations: u64,
    /// A game with more states than this is not solved.
    pub state_limit: u64,
}

impl Default for SolvabilityConfig {
    fn default() -> Self {
        SolvabilityConfig {
            target: 0.0001,
            check_every: 5,
            max_iterations: 10_000,
            state_limit: 2_000_000,
        }
    }
}

// ── SolveCost ────────────────────────────────────────────────────────────────

/// What it took to solve a game.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - the same game and config give the same bits, on any machine
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::solvability::{SolveCost, SolvabilityConfig};
/// use pkcore::games::kuhn::KuhnGame;
///
/// let cost = SolveCost::measure(&KuhnGame, SolvabilityConfig::default()).unwrap();
/// assert_eq!(cost.states_visited, cost.iterations * 2 * 55);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolveCost {
    /// Iterations done.
    pub iterations: u64,
    /// Game states visited. This is the cost.
    pub states_visited: u64,
    /// `false` if the iteration cap came before the target. The cost is then
    /// too low.
    pub reached: bool,
    /// How far the strategy is from equilibrium.
    pub gap: NashGap,
}

impl SolveCost {
    /// Solves `game` and reports the cost.
    ///
    /// # Errors
    ///
    /// - [`PKError::StateLimitReached`] if the game is over the state limit
    /// - [`PKError::InsufficientIncrement`] if `check_every` is zero
    /// - any error from the solver or from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::solvability::{SolveCost, SolvabilityConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let hurried = SolvabilityConfig { max_iterations: 1, ..SolvabilityConfig::default() };
    /// assert!(!SolveCost::measure(&KuhnGame, hurried).unwrap().reached);
    /// ```
    pub fn measure<G: ExtensiveGame + Clone>(game: &G, config: SolvabilityConfig) -> Result<Self, PKError> {
        GameSize::of(game, config.state_limit)?;
        Ok(Self::solve(game, config)?.0)
    }

    /// The cost, and the strategy it bought.
    fn solve<G: ExtensiveGame + Clone>(
        game: &G,
        config: SolvabilityConfig,
    ) -> Result<(Self, TabularProfile<G::InfoSet>), PKError> {
        let mut solver = Cfr::new(game.clone(), Solvability::solver())?;
        let point = Convergence::until(&mut solver, config.target, config.check_every, config.max_iterations)?;
        let cost = SolveCost {
            iterations: point.iterations,
            states_visited: point.states_visited,
            reached: point.gap.exploitability <= config.target,
            gap: point.gap,
        };
        Ok((cost, solver.average_profile()))
    }
}

// ── SolvabilityClass ─────────────────────────────────────────────────────────

/// A game in two digits, such as `C6-H3`: about a million states to solve it,
/// about a thousand hands before the solver's edge shows over a player who
/// studied a little.
///
/// The label says how big, never how good.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::solvability::SolvabilityClass;
///
/// let class = SolvabilityClass { cost: 6, shelter: Some(3) };
/// assert_eq!(class.to_string(), "C6-H3");
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SolvabilityClass {
    /// Power of ten of the states visited.
    pub cost: u8,
    /// Power of ten of the hands to show an edge over
    /// [`Solvability::versus_early`]. Random play loses so fast in every game
    /// that it does not tell them apart. `None` if there is no edge to show.
    pub shelter: Option<u8>,
}

impl SolvabilityClass {
    /// The power of ten below `count`. Zero counts as one.
    fn power(count: u64) -> u8 {
        // At most 19, so the fallback is never used.
        u8::try_from(count.max(1).ilog10()).unwrap_or(u8::MAX)
    }
}

impl std::fmt::Display for SolvabilityClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.shelter {
            Some(shelter) => write!(f, "C{}-H{shelter}", self.cost),
            None => write!(f, "C{}-never", self.cost),
        }
    }
}

// ── Solvability ──────────────────────────────────────────────────────────────

/// One row of the ladder: every measure of one game.
///
/// # Domain
///
/// - **Role:** read model
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::solvability::{Solvability, SolvabilityConfig};
/// use pkcore::games::ladder::LadderGame;
///
/// let row = Solvability::measure(&LadderGame::default(), SolvabilityConfig::default()).unwrap();
/// assert_eq!(row.size.total_info_sets(), 12);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solvability {
    /// How big the game is.
    pub size: GameSize,
    /// What it took to solve.
    pub cost: SolveCost,
    /// The solved strategy against one that picks at random.
    pub versus_uniform: Matchup,
    /// The solved strategy against one that studied a little:
    /// [`EARLY_ITERATIONS`](Self::EARLY_ITERATIONS) of the same solver.
    pub versus_early: Matchup,
    /// Share of the information sets where the solved strategy mixes: some
    /// action has a weight from 0.05 to 0.95. Sets that the strategy itself
    /// avoids are counted too.
    pub mixed_share: f64,
}

impl Solvability {
    /// How long the opponent who studied a little has studied.
    pub const EARLY_ITERATIONS: u64 = Convergence::CHECKPOINTS[0];

    const MIXED: std::ops::RangeInclusive<f64> = 0.05..=0.95;

    /// The solver behind every row: alternating DCFR.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::UpdateOrder;
    /// use pkcore::analysis::tabular::solvability::Solvability;
    ///
    /// assert_eq!(Solvability::solver().order, UpdateOrder::Alternating);
    /// ```
    #[must_use]
    pub fn solver() -> CfrConfig {
        CfrConfig {
            variant: CfrVariant::default(),
            order: UpdateOrder::Alternating,
        }
    }

    /// Counts `game`, solves it, and plays the solution against both opponents.
    ///
    /// # Errors
    ///
    /// The same as [`SolveCost::measure`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::analysis::tabular::solvability::{Solvability, SolvabilityConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let tiny = SolvabilityConfig { state_limit: 10, ..SolvabilityConfig::default() };
    /// assert_eq!(Solvability::measure(&KuhnGame, tiny), Err(PKError::StateLimitReached));
    /// ```
    pub fn measure<G: ExtensiveGame + Clone>(game: &G, config: SolvabilityConfig) -> Result<Self, PKError> {
        let size = GameSize::of(game, config.state_limit)?;
        let (cost, solved) = SolveCost::solve(game, config)?;
        let mut student = Cfr::new(game.clone(), Self::solver())?;
        student.run(Self::EARLY_ITERATIONS)?;
        Ok(Solvability {
            size,
            cost,
            versus_uniform: Matchup::play(game, &solved, &TabularProfile::uniform(game)?)?,
            versus_early: Matchup::play(game, &solved, &student.average_profile())?,
            mixed_share: Self::mixed_share_of(&solved),
        })
    }

    /// The two-part label.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::solvability::{Solvability, SolvabilityConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let row = Solvability::measure(&KuhnGame, SolvabilityConfig::default()).unwrap();
    /// assert!(row.class().to_string().starts_with('C'));
    /// ```
    #[must_use]
    pub fn class(&self) -> SolvabilityClass {
        SolvabilityClass {
            cost: SolvabilityClass::power(self.cost.states_visited),
            shelter: self
                .versus_early
                .hands_to_show(Matchup::Z_95)
                .map(SolvabilityClass::power),
        }
    }

    /// An empty profile mixes nowhere.
    // Exact: far fewer than 2^53 info sets.
    #[allow(clippy::cast_precision_loss)]
    fn mixed_share_of<I: Ord + Clone>(profile: &TabularProfile<I>) -> f64 {
        let mixed = profile
            .iter()
            .filter(|(_, row)| row.iter().any(|prob| Self::MIXED.contains(prob)))
            .count();
        mixed as f64 / profile.len().max(1) as f64
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__solvability_tests {
    use super::*;
    use crate::games::kuhn::KuhnGame;
    use crate::games::ladder::{LadderGame, LadderRules};

    struct Fixture;

    impl Fixture {
        const QUICK: SolvabilityConfig = SolvabilityConfig {
            target: 0.01,
            check_every: 10,
            max_iterations: 2_000,
            state_limit: 100_000,
        };

        fn leduc() -> LadderGame {
            LadderGame::new(LadderRules::leduc()).unwrap()
        }
    }

    #[test]
    fn config_defaults_are_the_documented_ones() {
        let config = SolvabilityConfig::default();
        assert!((config.target - 0.0001).abs() < 1e-15);
        assert_eq!((config.check_every, config.max_iterations), (5, 10_000));
        assert_eq!(config.state_limit, 2_000_000);
    }

    #[test]
    fn solve_cost_is_repeatable() {
        let one = SolveCost::measure(&KuhnGame, Fixture::QUICK).unwrap();
        let other = SolveCost::measure(&KuhnGame, Fixture::QUICK).unwrap();
        assert_eq!(one, other);
        assert!(one.reached);
        assert!(one.gap.exploitability <= 0.01);
        assert_eq!(one.states_visited, one.iterations * 2 * 55);
    }

    #[test]
    fn solve_cost_reports_a_missed_target() {
        let config = SolvabilityConfig {
            target: 0.0,
            max_iterations: 20,
            ..Fixture::QUICK
        };
        let cost = SolveCost::measure(&KuhnGame, config).unwrap();
        assert!(!cost.reached);
        assert_eq!(cost.iterations, 20);
    }

    #[test]
    fn a_game_over_the_state_limit_is_not_solved() {
        let config = SolvabilityConfig {
            state_limit: 54,
            ..Fixture::QUICK
        };
        assert_eq!(SolveCost::measure(&KuhnGame, config), Err(PKError::StateLimitReached));
        assert_eq!(Solvability::measure(&KuhnGame, config), Err(PKError::StateLimitReached));
    }

    #[test]
    fn solved_profile_does_not_lose_to_uniform() {
        let kuhn = Solvability::measure(&KuhnGame, Fixture::QUICK).unwrap();
        let leduc = Solvability::measure(&Fixture::leduc(), Fixture::QUICK).unwrap();
        for row in [&kuhn, &leduc] {
            assert!(row.versus_uniform.edge >= -Fixture::QUICK.target, "{row:?}");
            assert!(row.versus_early.edge >= -Fixture::QUICK.target, "{row:?}");
            assert!(row.versus_early.edge < row.versus_uniform.edge, "{row:?}");
        }
    }

    #[test]
    fn a_row_joins_the_measures_of_one_game() {
        let row = Solvability::measure(&KuhnGame, Fixture::QUICK).unwrap();
        assert_eq!(row.size, GameSize::of(&KuhnGame, 100).unwrap());
        assert_eq!(row.cost, SolveCost::measure(&KuhnGame, Fixture::QUICK).unwrap());
        assert!(row.mixed_share > 0.0 && row.mixed_share < 1.0, "{row:?}");
    }

    #[test]
    fn mixed_share_counts_the_rows_between_the_bounds() {
        let mut profile = TabularProfile::default();
        for (key, row) in [
            (0, vec![1.0, 0.0]),
            (1, vec![0.5, 0.5]),
            (2, vec![0.04, 0.96]),
            (3, vec![0.0, 0.3, 0.7]),
        ] {
            profile.set(key, row).unwrap();
        }
        assert!((Solvability::mixed_share_of(&profile) - 0.5).abs() < 1e-15);
        assert!(Solvability::mixed_share_of(&TabularProfile::<u8>::default()).abs() < 1e-15);
    }

    #[test]
    fn class_is_a_power_of_ten_of_each_measure() {
        let mut row = Solvability::measure(&KuhnGame, Fixture::QUICK).unwrap();
        row.cost.states_visited = 1_000_000;
        row.versus_early = Matchup { edge: 0.1, spread: 2.0 };
        // (1.645 × 20)² is 1,083.
        let class = SolvabilityClass {
            cost: 6,
            shelter: Some(3),
        };
        assert_eq!(row.class(), class);
        row.cost.states_visited = 999_999;
        row.versus_early.edge = 0.0;
        let class = SolvabilityClass { cost: 5, shelter: None };
        assert_eq!(row.class(), class);
        row.cost.states_visited = 0;
        assert_eq!(row.class().cost, 0);
    }

    #[test]
    fn class_displays_as_cost_and_shelter() {
        let hidden = SolvabilityClass {
            cost: 6,
            shelter: Some(3),
        };
        assert_eq!(hidden.to_string(), "C6-H3");
        let never = SolvabilityClass { cost: 6, shelter: None };
        assert_eq!(never.to_string(), "C6-never");
    }

    #[test]
    fn the_solver_is_deterministic_dcfr() {
        let solver = Cfr::new(KuhnGame, Solvability::solver()).unwrap();
        assert_eq!(solver.label(), "dcfr (alt)");
    }
}
