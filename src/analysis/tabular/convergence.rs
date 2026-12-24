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
    use crate::games::kuhn::KuhnGame;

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
