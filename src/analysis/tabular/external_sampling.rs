//! External-sampling Monte Carlo CFR (Lanctot et al. 2009).
//!
//! One iteration does one walk for each player. In the walk for player `i`,
//! chance and the other player each pick one branch at random, and player `i`
//! tries every action. Regret is `value[a] − node_value`, with no reach factor,
//! because the sampling supplies it.
//!
//! The average strategy is updated at the *other* player's nodes. The walk gets
//! to such a node with that player's own probability, so adding the strategy with
//! weight 1 gives the reach-weighted average.

use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::info_table::InfoTable;
use crate::analysis::tabular::tree::{GameTree, TreeNode};
use crate::games::extensive::{ExtensiveGame, TabularProfile};

/// Monte Carlo CFR over any [`ExtensiveGame`]. It visits few states per
/// iteration, so compare it by [`states_visited`](TabularSolver::states_visited).
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - the same game, seed and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::external_sampling::ExternalSampling;
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = ExternalSampling::new(KuhnGame, 7, false).unwrap();
/// solver.run(20_000).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.1);
/// ```
#[derive(Clone, Debug)]
pub struct ExternalSampling<G: ExtensiveGame> {
    game: G,
    linear: bool,
    rng: SmallRng,
    tree: GameTree,
    table: InfoTable<G::InfoSet>,
    iteration: u64,
    states_visited: u64,
}

impl<G: ExtensiveGame> ExternalSampling<G> {
    /// Lays out the whole game. All random choices come from `seed`. With
    /// `linear`, iteration `t` counts `t` times.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - [`PKError::Misaligned`] if the game is not zero-sum, or two players
    ///   share an info set
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::external_sampling::ExternalSampling;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let solver = ExternalSampling::new(KuhnGame, 7, true).unwrap();
    /// assert_eq!(solver.label(), "mccfr (linear)");
    /// ```
    pub fn new(game: G, seed: u64, linear: bool) -> Result<Self, PKError> {
        let mut table = InfoTable::default();
        let tree = GameTree::build(&game, &mut table)?;
        Ok(ExternalSampling {
            game,
            linear,
            rng: SmallRng::seed_from_u64(seed),
            tree,
            table,
            iteration: 0,
            states_visited: 0,
        })
    }

    /// One position, picked with the given probabilities.
    fn pick(rng: &mut SmallRng, probs: impl Iterator<Item = f64>) -> usize {
        let mut left: f64 = rng.random();
        let mut last = 0;
        for (position, prob) in probs.enumerate() {
            if prob > 0.0 {
                if left < prob {
                    return position;
                }
                left -= prob;
                last = position;
            }
        }
        // Rounding can leave a crumb. The last possible branch takes it.
        last
    }
}

/// One sampled pass over the tree, for one player.
struct Sample<'a, I: Ord> {
    tree: &'a [TreeNode],
    table: &'a mut InfoTable<I>,
    rng: &'a mut SmallRng,
    updating: usize,
    weight: f64,
    visited: u64,
}

impl<I: Ord> Sample<'_, I> {
    /// The sampled value of `position` to the player being updated.
    fn visit<G: ExtensiveGame<InfoSet = I>>(&mut self, position: usize) -> f64 {
        self.visited += 1;
        let tree = self.tree;
        match &tree[position] {
            TreeNode::Terminal(value) if self.updating == 0 => *value,
            TreeNode::Terminal(value) => -value,
            TreeNode::Chance(children) => {
                let branch = ExternalSampling::<G>::pick(self.rng, children.iter().map(|(_, prob)| *prob));
                self.visit::<G>(children[branch].0)
            }
            TreeNode::Decision { player, info, children } => {
                let strategy = self.table.nodes[*info].current_strategy();
                if *player != self.updating {
                    for (sum, prob) in self.table.nodes[*info].strategy_sum.iter_mut().zip(&strategy) {
                        *sum += self.weight * prob;
                    }
                    let branch = ExternalSampling::<G>::pick(self.rng, strategy.into_iter());
                    return self.visit::<G>(children[branch]);
                }
                let values: Vec<f64> = children.iter().map(|child| self.visit::<G>(*child)).collect();
                let node_value: f64 = values.iter().zip(&strategy).map(|(value, prob)| value * prob).sum();
                for (regret, value) in self.table.nodes[*info].regret.iter_mut().zip(values) {
                    *regret += self.weight * (value - node_value);
                }
                node_value
            }
        }
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for ExternalSampling<G> {
    fn game(&self) -> &G {
        &self.game
    }

    fn run(&mut self, iterations: u64) -> Result<(), PKError> {
        for _ in 0..iterations {
            self.iteration += 1;
            // Exact below 2^53 iterations.
            #[allow(clippy::cast_precision_loss)]
            let weight = if self.linear { self.iteration as f64 } else { 1.0 };
            for updating in [0, 1] {
                let mut sample = Sample {
                    tree: &self.tree.nodes,
                    table: &mut self.table,
                    rng: &mut self.rng,
                    updating,
                    weight,
                    visited: 0,
                };
                sample.visit::<G>(self.tree.root);
                self.states_visited += sample.visited;
            }
        }
        Ok(())
    }

    fn iteration(&self) -> u64 {
        self.iteration
    }

    fn states_visited(&self) -> u64 {
        self.states_visited
    }

    fn average_profile(&self) -> TabularProfile<G::InfoSet> {
        self.table.average_profile()
    }

    fn label(&self) -> String {
        if self.linear { "mccfr (linear)" } else { "mccfr" }.to_string()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__external_sampling_tests {
    use super::*;
    use crate::analysis::gto::solver_config::CfrVariant;
    use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
    use crate::games::extensive::BestResponse;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        /// Mean exploitability over seeds 1 to 10.
        fn mean<G: ExtensiveGame + Clone>(game: &G, linear: bool, iterations: u64) -> f64 {
            let total: f64 = (1..=10)
                .map(|seed| {
                    let mut solver = ExternalSampling::new(game.clone(), seed, linear).unwrap();
                    solver.run(iterations).unwrap();
                    BestResponse::nash_gap(game, &solver.average_profile())
                        .unwrap()
                        .exploitability
                })
                .sum();
            total / 10.0
        }

        fn kuhn(seed: u64, iterations: u64) -> ExternalSampling<KuhnGame> {
            let mut solver = ExternalSampling::new(KuhnGame, seed, false).unwrap();
            solver.run(iterations).unwrap();
            solver
        }
    }

    #[test]
    fn same_seed_same_result() {
        assert_eq!(
            Fixture::kuhn(7, 500).average_profile(),
            Fixture::kuhn(7, 500).average_profile()
        );
    }

    #[test]
    fn different_seed_different_result() {
        assert_ne!(
            Fixture::kuhn(7, 500).average_profile(),
            Fixture::kuhn(8, 500).average_profile()
        );
    }

    #[test]
    fn split_runs_equal_one_long_run() {
        let mut parts = Fixture::kuhn(7, 200);
        parts.run(300).unwrap();
        assert_eq!(Fixture::kuhn(7, 500).average_profile(), parts.average_profile());
        assert_eq!(parts.iteration(), 500);
    }

    #[test]
    fn external_sampling_solves_kuhn() {
        let mean = Fixture::mean(&KuhnGame, false, 100_000);
        assert!(mean < 0.03, "{mean}");
    }

    #[test]
    fn external_sampling_visits_fewer_states() {
        let mut sampled = ExternalSampling::new(LeducGame::default(), 1, false).unwrap();
        let config = CfrConfig {
            variant: CfrVariant::Vanilla,
            order: UpdateOrder::Simultaneous,
        };
        let mut full = Cfr::new(LeducGame::default(), config).unwrap();
        sampled.run(20).unwrap();
        full.run(20).unwrap();
        assert!(sampled.states_visited() > 0);
        assert!(10 * sampled.states_visited() < full.states_visited());
    }

    #[test]
    fn linear_external_sampling_is_not_worse_on_leduc() {
        let game = LeducGame::default();
        let plain = Fixture::mean(&game, false, 5_000);
        let linear = Fixture::mean(&game, true, 5_000);
        assert!(linear <= plain, "linear {linear}, plain {plain}");
    }

    #[test]
    fn pick_follows_the_probabilities() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut counts = [0_u32; 3];
        for _ in 0..10_000 {
            counts[ExternalSampling::<KuhnGame>::pick(&mut rng, [0.2, 0.0, 0.8].into_iter())] += 1;
        }
        assert_eq!(counts[1], 0);
        assert!((1_800..2_200).contains(&counts[0]), "{counts:?}");
    }

    #[test]
    fn labels_name_the_weighting() {
        assert_eq!(ExternalSampling::new(KuhnGame, 1, false).unwrap().label(), "mccfr");
        assert_eq!(
            ExternalSampling::new(KuhnGame, 1, true).unwrap().label(),
            "mccfr (linear)"
        );
    }
}
