//! Chance-sampled CFR (Zinkevich et al. 2007).
//!
//! One iteration does one walk for each player. A walk draws one branch of every
//! deal, and tries every action of both players. Regret is `their reach ×
//! (value[a] − node_value)`. There is no chance factor: the odds of the draw
//! cancel it.

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::chance_walk::{ChanceSampler, Draw};
use crate::analysis::tabular::info_table::InfoTable;
use crate::analysis::tabular::trace::{Traced, WalkTrace};
use crate::games::extensive::{ExtensiveGame, TabularProfile};

/// CFR that draws the cards and walks the betting, over any [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - one walk enters one deal, and the same public cards after any betting
///   - the walks over every deal, weighted by their odds, add up to vanilla CFR
///   - the same game, seed and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = ChanceSampling::new(KuhnGame, 7).unwrap();
/// solver.run(5_000).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.05);
/// ```
#[derive(Clone, Debug)]
pub struct ChanceSampling<G: ExtensiveGame>(ChanceSampler<G>);

impl<G: ExtensiveGame> ChanceSampling<G> {
    /// Lays out the whole game. All random choices come from `seed`.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - [`PKError::Misaligned`] if the game is not zero-sum, two players share an
    ///   info set, or a public deal has the wrong number of keys
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let mut solver = ChanceSampling::new(LeducGame::default(), 7).unwrap();
    /// solver.run(1).unwrap();
    /// // One deal, for each of two players. The whole game has 9,451 states.
    /// assert_eq!(solver.states_visited(), 2 * 91);
    /// ```
    pub fn new(game: G, seed: u64) -> Result<Self, PKError> {
        Ok(ChanceSampling(ChanceSampler::new(game, seed, Draw::EveryDeal)?))
    }

    /// The regrets and strategy sums so far. One run is noisy: only the mean of
    /// many seeds nears the regrets of vanilla CFR.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(ChanceSampling::new(KuhnGame, 7).unwrap().table().len(), 12);
    /// ```
    #[must_use]
    pub fn table(&self) -> &InfoTable<G::InfoSet> {
        &self.0.table
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for ChanceSampling<G> {
    fn game(&self) -> &G {
        &self.0.game
    }

    fn run(&mut self, iterations: u64) -> Result<(), PKError> {
        for _ in 0..iterations {
            self.0.iterate(false);
        }
        Ok(())
    }

    fn iteration(&self) -> u64 {
        self.0.iteration
    }

    fn states_visited(&self) -> u64 {
        self.0.states_visited
    }

    fn public_states_visited(&self) -> u64 {
        self.0.public_states_visited
    }

    fn average_profile(&self) -> TabularProfile<G::InfoSet> {
        self.0.table.average_profile()
    }

    fn label(&self) -> String {
        "cs".to_string()
    }
}

impl<G: ExtensiveGame> Traced<G> for ChanceSampling<G> {
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError> {
        Ok(self.0.iterate(true))
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__chance_sampling_tests {
    use super::*;
    use crate::games::extensive::BestResponse;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        fn kuhn(seed: u64, iterations: u64) -> ChanceSampling<KuhnGame> {
            let mut solver = ChanceSampling::new(KuhnGame, seed).unwrap();
            solver.run(iterations).unwrap();
            solver
        }
    }

    #[test]
    fn one_walk_enters_one_deal() {
        let kuhn = Fixture::kuhn(1, 50);
        assert_eq!(kuhn.states_visited(), 50 * 2 * 10);
        assert_eq!(kuhn.public_states_visited(), kuhn.states_visited());

        let mut leduc = ChanceSampling::new(LeducGame::default(), 1).unwrap();
        leduc.run(50).unwrap();
        assert_eq!(leduc.states_visited(), 50 * 2 * 91);
        assert_eq!(leduc.public_states_visited(), leduc.states_visited());
    }

    #[test]
    fn same_seed_same_result() {
        let profile = Fixture::kuhn(7, 500).average_profile();
        assert_eq!(profile, Fixture::kuhn(7, 500).average_profile());
        assert_ne!(profile, Fixture::kuhn(8, 500).average_profile());
    }

    #[test]
    fn split_runs_equal_one_long_run() {
        let mut parts = Fixture::kuhn(7, 200);
        parts.run(300).unwrap();
        assert_eq!(Fixture::kuhn(7, 500).average_profile(), parts.average_profile());
        assert_eq!(parts.iteration(), 500);
    }

    #[test]
    fn chance_sampling_solves_kuhn() {
        let solver = Fixture::kuhn(1, 50_000);
        let gap = BestResponse::nash_gap(solver.game(), &solver.average_profile()).unwrap();
        assert!(gap.exploitability < 0.02, "{gap}");
        assert_eq!(solver.label(), "cs");
    }
}
