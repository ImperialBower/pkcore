//! How fast a solver gets close to equilibrium.

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::games::extensive::{BestResponse, ExtensiveGame, NashGap};

/// One measurement of a solver.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
/// use pkcore::analysis::tabular::convergence::Convergence;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
/// let points = Convergence::table(&mut solver, &[10]).unwrap();
/// assert_eq!(points[0].iterations, 10);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvergencePoint {
    /// Iterations done so far.
    pub iterations: u64,
    /// Game states visited so far.
    pub states_visited: u64,
    /// Public states visited so far, each counted once per walk.
    pub public_states_visited: u64,
    /// How far the average strategy is from equilibrium.
    pub gap: NashGap,
}

/// Runs a solver and measures it.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::convergence::Convergence;
///
/// assert_eq!(Convergence::CHECKPOINTS[6], 1_600);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Convergence;

impl Convergence {
    /// The schedule of the reference numbers. Each step doubles.
    pub const CHECKPOINTS: [u64; 7] = [25, 50, 100, 200, 400, 800, 1_600];

    /// Runs `solver` to each checkpoint and measures it there.
    ///
    /// # Errors
    ///
    /// - [`PKError::Misaligned`] if the solver is already past a checkpoint
    /// - any error from the solver or from [`BestResponse::nash_gap`]
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::analysis::tabular::convergence::Convergence;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// let points = Convergence::table(&mut solver, &[25, 100]).unwrap();
    /// assert!(points[1].gap.exploitability < points[0].gap.exploitability);
    /// ```
    pub fn table<G, S>(solver: &mut S, checkpoints: &[u64]) -> Result<Vec<ConvergencePoint>, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        let mut points = Vec::with_capacity(checkpoints.len());
        for checkpoint in checkpoints {
            let more = checkpoint.checked_sub(solver.iteration()).ok_or(PKError::Misaligned)?;
            solver.run(more)?;
            points.push(Self::measure(solver)?);
        }
        Ok(points)
    }

    /// Runs `solver` until it has visited each budget of states in turn, and
    /// measures it there. An iteration of one method can cost a thousand times an
    /// iteration of another, so this is the fair way to compare them.
    ///
    /// A solver stops after the iteration that reaches the budget, so it can go
    /// over. If it is already there, it is measured as it is.
    ///
    /// # Errors
    ///
    /// - [`PKError::InsufficientIncrement`] if an iteration visits nothing
    /// - any error from the solver or from [`BestResponse::nash_gap`]
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
    /// use pkcore::analysis::tabular::convergence::Convergence;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = ChanceSampling::new(KuhnGame, 7).unwrap();
    /// let points = Convergence::at_states(&mut solver, &[1_000, 1_001]).unwrap();
    /// // One iteration is two walks of ten states.
    /// assert_eq!((points[0].iterations, points[1].iterations), (50, 51));
    /// ```
    pub fn at_states<G, S>(solver: &mut S, budgets: &[u64]) -> Result<Vec<ConvergencePoint>, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        Self::at_cost(solver, budgets, S::states_visited)
    }

    /// The same as [`at_states`](Self::at_states), counted in public states.
    ///
    /// # Errors
    ///
    /// The same as [`at_states`](Self::at_states).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::convergence::Convergence;
    /// use pkcore::analysis::tabular::public_chance_sampling::PublicChanceSampling;
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let mut solver = PublicChanceSampling::new(LeducGame::default(), 7).unwrap();
    /// let points = Convergence::at_public_states(&mut solver, &[1_000]).unwrap();
    /// assert_eq!(points[0].public_states_visited, 6 * 2 * 91);
    /// ```
    pub fn at_public_states<G, S>(solver: &mut S, budgets: &[u64]) -> Result<Vec<ConvergencePoint>, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        Self::at_cost(solver, budgets, S::public_states_visited)
    }

    fn at_cost<G, S>(solver: &mut S, budgets: &[u64], cost: fn(&S) -> u64) -> Result<Vec<ConvergencePoint>, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        let mut points = Vec::with_capacity(budgets.len());
        for budget in budgets {
            while cost(solver) < *budget {
                let before = cost(solver);
                solver.run(1)?;
                if cost(solver) == before {
                    return Err(PKError::InsufficientIncrement);
                }
            }
            points.push(Self::measure(solver)?);
        }
        Ok(points)
    }

    /// Runs until the exploitability is `target` or less, or the solver has done
    /// `max_iterations`. Measures every `check_every` iterations, because one
    /// measurement costs two tree walks.
    ///
    /// # Errors
    ///
    /// - [`PKError::InsufficientIncrement`] if `check_every` is zero
    /// - any error from the solver or from [`BestResponse::nash_gap`]
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::analysis::tabular::convergence::Convergence;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// let point = Convergence::until(&mut solver, 0.02, 10, 10_000).unwrap();
    /// assert!(point.gap.exploitability <= 0.02);
    /// assert!(point.iterations < 10_000);
    /// ```
    pub fn until<G, S>(
        solver: &mut S,
        target: f64,
        check_every: u64,
        max_iterations: u64,
    ) -> Result<ConvergencePoint, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        if check_every == 0 {
            return Err(PKError::InsufficientIncrement);
        }
        loop {
            let point = Self::measure(solver)?;
            let left = max_iterations.saturating_sub(point.iterations);
            if point.gap.exploitability <= target || left == 0 {
                return Ok(point);
            }
            solver.run(check_every.min(left))?;
        }
    }

    fn measure<G, S>(solver: &S) -> Result<ConvergencePoint, PKError>
    where
        G: ExtensiveGame,
        S: TabularSolver<G>,
    {
        Ok(ConvergencePoint {
            iterations: solver.iteration(),
            states_visited: solver.states_visited(),
            public_states_visited: solver.public_states_visited(),
            gap: BestResponse::nash_gap(solver.game(), &solver.average_profile())?,
        })
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__convergence_tests {
    use super::*;
    use crate::analysis::gto::solver_config::CfrVariant;
    use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
    use crate::games::extensive::TabularProfile;
    use crate::games::kuhn::{KuhnGame, KuhnInfoSet};

    struct Fixture;

    impl Fixture {
        fn solver() -> Cfr<KuhnGame> {
            let config = CfrConfig {
                variant: CfrVariant::CfrPlus,
                order: UpdateOrder::Alternating,
            };
            Cfr::new(KuhnGame, config).unwrap()
        }
    }

    #[test]
    fn table_has_one_point_per_checkpoint() {
        let points = Convergence::table(&mut Fixture::solver(), &Convergence::CHECKPOINTS).unwrap();
        let iterations: Vec<u64> = points.iter().map(|point| point.iterations).collect();
        assert_eq!(iterations, [25, 50, 100, 200, 400, 800, 1_600]);
        assert_eq!(points[0].states_visited, 25 * 2 * 55);
        assert!(points[6].gap.exploitability < points[0].gap.exploitability);
    }

    #[test]
    fn at_states_stops_at_each_budget() {
        // One iteration is two walks: 110 states, 20 public states.
        let points = Convergence::at_states(&mut Fixture::solver(), &[1, 110, 111, 1_000]).unwrap();
        let states: Vec<u64> = points.iter().map(|point| point.states_visited).collect();
        assert_eq!(states, [110, 110, 220, 1_100]);

        let points = Convergence::at_public_states(&mut Fixture::solver(), &[20, 21]).unwrap();
        let public: Vec<u64> = points.iter().map(|point| point.public_states_visited).collect();
        assert_eq!(public, [20, 40]);
    }

    /// A solver that never does anything must not run for ever.
    struct Idle;

    impl TabularSolver<KuhnGame> for Idle {
        fn game(&self) -> &KuhnGame {
            &KuhnGame
        }

        fn run(&mut self, _: u64) -> Result<(), PKError> {
            Ok(())
        }

        fn iteration(&self) -> u64 {
            0
        }

        fn states_visited(&self) -> u64 {
            0
        }

        fn public_states_visited(&self) -> u64 {
            0
        }

        fn average_profile(&self) -> TabularProfile<KuhnInfoSet> {
            TabularProfile::default()
        }

        fn label(&self) -> String {
            String::new()
        }
    }

    #[test]
    fn at_states_refuses_a_solver_that_stands_still() {
        assert_eq!(
            Convergence::at_states(&mut Idle, &[1]),
            Err(PKError::InsufficientIncrement)
        );
    }

    #[test]
    fn table_refuses_a_checkpoint_in_the_past() {
        let mut solver = Fixture::solver();
        assert_eq!(Convergence::table(&mut solver, &[50, 25]), Err(PKError::Misaligned));
    }

    #[test]
    fn until_stops_at_the_target() {
        let point = Convergence::until(&mut Fixture::solver(), 0.01, 5, 10_000).unwrap();
        assert!(point.gap.exploitability <= 0.01);
        assert!(point.iterations < 200, "{point:?}");
        assert_eq!(point.iterations % 5, 0);
        let before = Convergence::table(&mut Fixture::solver(), &[point.iterations - 5]).unwrap();
        assert!(before[0].gap.exploitability > 0.01, "it did not run past the target");
    }

    #[test]
    fn until_stops_at_the_cap() {
        let point = Convergence::until(&mut Fixture::solver(), 0.0, 10, 25).unwrap();
        assert_eq!(point.iterations, 25);
        assert!(point.gap.exploitability > 0.0);
    }

    #[test]
    fn until_does_not_run_a_solver_that_is_already_there() {
        let mut solver = Fixture::solver();
        solver.run(100).unwrap();
        assert_eq!(Convergence::until(&mut solver, 1.0, 10, 1_000).unwrap().iterations, 100);
    }

    #[test]
    fn until_refuses_a_zero_step() {
        let result = Convergence::until(&mut Fixture::solver(), 0.1, 0, 10);
        assert_eq!(result, Err(PKError::InsufficientIncrement));
    }
}
