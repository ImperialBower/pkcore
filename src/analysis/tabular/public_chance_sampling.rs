//! Public chance sampling (Johanson et al. 2012), one state at a time.
//!
//! One iteration does one walk for each player. A walk draws one outcome of every
//! public deal, and walks every private deal and every action. Outcomes, not
//! cards: if two cards look the same to everyone, a walk enters both.
//!
//! The paper walks all private hands at once, which makes this method fast. This
//! one goes state by state. It shows what the method does, not its speed. Compare
//! it by [`public_states_visited`](TabularSolver::public_states_visited).

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::chance_walk::{ChanceSampler, Draw};
use crate::analysis::tabular::info_table::InfoTable;
use crate::analysis::tabular::trace::{Traced, WalkTrace};
use crate::games::extensive::{ExtensiveGame, TabularProfile};

/// CFR that draws the board and walks every hand, over any [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - every state of an info set sees the same strategy in one walk
///   - on a game with no public deal, it is vanilla CFR with alternating updates
///   - the walks over every board, weighted by their odds, add up to vanilla CFR
///   - the same game, seed and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::public_chance_sampling::PublicChanceSampling;
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = PublicChanceSampling::new(KuhnGame, 7).unwrap();
/// solver.run(400).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.02);
/// ```
#[derive(Clone, Debug)]
pub struct PublicChanceSampling<G: ExtensiveGame>(ChanceSampler<G>);

impl<G: ExtensiveGame> PublicChanceSampling<G> {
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
    /// use pkcore::analysis::tabular::public_chance_sampling::PublicChanceSampling;
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let mut solver = PublicChanceSampling::new(LeducGame::default(), 7).unwrap();
    /// solver.run(1).unwrap();
    /// assert_eq!(solver.states_visited(), 2 * 3_451);
    /// assert_eq!(solver.public_states_visited(), 2 * 91);
    /// ```
    pub fn new(game: G, seed: u64) -> Result<Self, PKError> {
        Ok(PublicChanceSampling(ChanceSampler::new(game, seed, Draw::PublicDeals)?))
    }

    /// The regrets and strategy sums so far. One run is noisy: only the mean of
    /// many seeds nears the regrets of vanilla CFR.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::public_chance_sampling::PublicChanceSampling;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(PublicChanceSampling::new(KuhnGame, 7).unwrap().table().len(), 12);
    /// ```
    #[must_use]
    pub fn table(&self) -> &InfoTable<G::InfoSet> {
        &self.0.table
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for PublicChanceSampling<G> {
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
        "pcs".to_string()
    }
}

impl<G: ExtensiveGame> Traced<G> for PublicChanceSampling<G> {
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError> {
        Ok(self.0.iterate(true))
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__public_chance_sampling_tests {
    use super::*;
    use crate::analysis::gto::solver_config::CfrVariant;
    use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
    use crate::games::extensive::BestResponse;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        fn leduc(seed: u64, iterations: u64) -> PublicChanceSampling<LeducGame> {
            let mut solver = PublicChanceSampling::new(LeducGame::default(), seed).unwrap();
            solver.run(iterations).unwrap();
            solver
        }
    }

    #[test]
    fn one_walk_enters_one_board_and_every_deal() {
        let solver = Fixture::leduc(1, 20);
        assert_eq!(solver.states_visited(), 20 * 2 * 3_451);
        assert_eq!(solver.public_states_visited(), 20 * 2 * 91);
    }

    /// Kuhn meets each information set through two deals, so this also fails if a
    /// walk sees its own updates.
    #[test]
    fn without_a_public_deal_it_is_vanilla() {
        for iterations in [1, 2, 50] {
            let config = CfrConfig {
                variant: CfrVariant::Vanilla,
                order: UpdateOrder::Alternating,
            };
            let mut vanilla = Cfr::new(KuhnGame, config).unwrap();
            let mut sampled = PublicChanceSampling::new(KuhnGame, 7).unwrap();
            vanilla.run(iterations).unwrap();
            sampled.run(iterations).unwrap();
            for (left, right) in vanilla.table().nodes().iter().zip(sampled.0.table.nodes()) {
                for (left, right) in [
                    (left.regret(), right.regret()),
                    (left.strategy_sum(), right.strategy_sum()),
                ] {
                    assert!(
                        left.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-12),
                        "{iterations}: {left:?} {right:?}"
                    );
                }
            }
            assert_eq!(vanilla.states_visited(), sampled.states_visited());
            assert_eq!(vanilla.public_states_visited(), sampled.public_states_visited());
        }
    }

    #[test]
    fn same_seed_same_result() {
        let profile = Fixture::leduc(7, 20).average_profile();
        assert_eq!(profile, Fixture::leduc(7, 20).average_profile());
        assert_ne!(profile, Fixture::leduc(8, 20).average_profile());
    }

    #[test]
    fn split_runs_equal_one_long_run() {
        let mut parts = Fixture::leduc(7, 8);
        parts.run(12).unwrap();
        assert_eq!(Fixture::leduc(7, 20).average_profile(), parts.average_profile());
        assert_eq!(parts.iteration(), 20);
    }

    #[test]
    fn public_chance_sampling_solves_leduc() {
        let solver = Fixture::leduc(1, 200);
        let gap = BestResponse::nash_gap(solver.game(), &solver.average_profile()).unwrap();
        assert!(gap.exploitability < 0.8, "{gap}");
        assert_eq!(solver.label(), "pcs");
    }
}
