//! Outcome-sampling Monte Carlo CFR (Lanctot et al. 2009).
//!
//! One iteration plays one hand for each player. Chance and the other player pick
//! by their own odds. The player being updated explores: they pick evenly with
//! probability `ε`, and by their strategy otherwise. The payoff is divided by the
//! odds of the picks, so a rare hand counts more. This is the cheapest walk, and
//! the noisiest.

use rand::SeedableRng;
use rand::rngs::SmallRng;

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::info_table::{InfoNode, InfoTable};
use crate::analysis::tabular::picks::Picks;
use crate::analysis::tabular::trace::{Footprint, Traced, WalkTrace};
use crate::analysis::tabular::tree::{GameTree, TreeNode};
use crate::games::extensive::{ExtensiveGame, TabularProfile};

/// CFR that learns from one played hand at a time, over any [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - one walk is one path from the root to an end
///   - the walks over every path, weighted by their odds, add up to vanilla CFR
///   - the same game, seed and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::outcome_sampling::OutcomeSampling;
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let exploration = OutcomeSampling::<KuhnGame>::EXPLORATION;
/// let mut solver = OutcomeSampling::new(KuhnGame, 7, exploration).unwrap();
/// solver.run(20_000).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.1);
/// ```
#[derive(Clone, Debug)]
pub struct OutcomeSampling<G: ExtensiveGame> {
    game: G,
    exploration: f64,
    rng: SmallRng,
    tree: GameTree,
    table: InfoTable<G::InfoSet>,
    iteration: u64,
    states_visited: u64,
}

impl<G: ExtensiveGame> OutcomeSampling<G> {
    /// What the paper found to work well across its games.
    pub const EXPLORATION: f64 = 0.6;

    /// Lays out the whole game. All random choices come from `seed`.
    /// `exploration` is how often the player being updated picks evenly. At 0, an
    /// action that the strategy never plays could never change, so 0 is refused.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidFrequency`] unless `0 < exploration <= 1`, or if a
    ///   chance node is not a distribution
    /// - [`PKError::Misaligned`] if the game is not zero-sum, two players share an
    ///   info set, or a public deal has the wrong number of keys
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::analysis::tabular::outcome_sampling::OutcomeSampling;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert!(OutcomeSampling::new(KuhnGame, 7, 0.6).is_ok());
    /// assert_eq!(OutcomeSampling::new(KuhnGame, 7, 0.0).err(), Some(PKError::InvalidFrequency));
    /// ```
    pub fn new(game: G, seed: u64, exploration: f64) -> Result<Self, PKError> {
        if !(exploration > 0.0 && exploration <= 1.0) {
            return Err(PKError::InvalidFrequency);
        }
        let mut table = InfoTable::default();
        let tree = GameTree::build(&game, &mut table)?;
        Ok(OutcomeSampling {
            game,
            exploration,
            rng: SmallRng::seed_from_u64(seed),
            tree,
            table,
            iteration: 0,
            states_visited: 0,
        })
    }

    /// The regrets and strategy sums so far. One run is noisy: only the mean of
    /// many seeds nears the regrets of vanilla CFR.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::outcome_sampling::OutcomeSampling;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(OutcomeSampling::new(KuhnGame, 7, 0.6).unwrap().table().len(), 12);
    /// ```
    #[must_use]
    pub fn table(&self) -> &InfoTable<G::InfoSet> {
        &self.table
    }

    /// One walk for each player. Reports them if `traced`.
    fn iterate(&mut self, traced: bool) -> Vec<WalkTrace> {
        self.iteration += 1;
        let mut walks = vec![];
        for updating in [0, 1] {
            let mut hand = Hand {
                tree: &self.tree.nodes,
                table: &mut self.table.nodes,
                picks: &mut self.rng,
                updating,
                exploration: self.exploration,
                states: 0,
                footprint: traced.then(Footprint::default),
            };
            hand.visit(self.tree.root, 1.0, 1.0);
            let (states, footprint) = (hand.states, hand.footprint);
            self.states_visited += states;
            walks.extend(footprint.map(|footprint| footprint.report(&self.tree, Some(updating), states, states)));
        }
        walks
    }
}

/// One played hand, for one player.
struct Hand<'a, P: Picks> {
    tree: &'a [TreeNode],
    table: &'a mut [InfoNode],
    picks: &'a mut P,
    updating: usize,
    exploration: f64,
    states: u64,
    footprint: Option<Footprint>,
}

impl<P: Picks> Hand<'_, P> {
    /// Plays on from `position`. `theirs` is the other player's own probability of
    /// getting there. `sampled` is the odds of both players' picks so far. The
    /// odds of the deals are left out of both, because they cancel.
    ///
    /// Gives back the payoff to the player being updated, over the odds of all
    /// picks, and how often both strategies would play from here to that end.
    fn visit(&mut self, position: usize, theirs: f64, sampled: f64) -> (f64, f64) {
        self.states += 1;
        let tree = self.tree;
        match &tree[position] {
            TreeNode::Terminal(value) => {
                if let Some(footprint) = &mut self.footprint {
                    footprint.ends.push(position);
                }
                let payoff = if self.updating == 0 { *value } else { -value };
                (payoff / sampled, 1.0)
            }
            TreeNode::Chance { children, .. } => {
                let branch = self.picks.pick(children.iter().map(|(_, prob)| *prob));
                self.visit(children[branch].0, theirs, sampled)
            }
            TreeNode::Decision { player, info, children } => {
                let strategy = self.table[*info].current_strategy();
                if *player != self.updating {
                    for (sum, prob) in self.table[*info].strategy_sum.iter_mut().zip(&strategy) {
                        *sum += theirs / sampled * prob;
                    }
                    let branch = self.picks.pick(strategy.iter().copied());
                    let prob = strategy[branch];
                    let (payoff, tail) = self.visit(children[branch], theirs * prob, sampled * prob);
                    return (payoff, tail * prob);
                }
                // A game has a handful of actions, so the cast is exact.
                #[allow(clippy::cast_precision_loss)]
                let even = self.exploration / children.len() as f64;
                let explore = |prob: f64| even + (1.0 - self.exploration) * prob;
                let branch = self.picks.pick(strategy.iter().map(|prob| explore(*prob)));
                let picked = strategy[branch];
                let (payoff, tail) = self.visit(children[branch], theirs, sampled * explore(picked));
                let weight = payoff * theirs * tail;
                for (action, regret) in self.table[*info].regret.iter_mut().enumerate() {
                    *regret += weight * if action == branch { 1.0 - picked } else { -picked };
                }
                if let Some(footprint) = &mut self.footprint {
                    footprint.info_sets.insert(*info);
                }
                (payoff, tail * picked)
            }
        }
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for OutcomeSampling<G> {
    fn game(&self) -> &G {
        &self.game
    }

    fn run(&mut self, iterations: u64) -> Result<(), PKError> {
        for _ in 0..iterations {
            self.iterate(false);
        }
        Ok(())
    }

    fn iteration(&self) -> u64 {
        self.iteration
    }

    fn states_visited(&self) -> u64 {
        self.states_visited
    }

    fn public_states_visited(&self) -> u64 {
        // One path enters each public state once.
        self.states_visited
    }

    fn average_profile(&self) -> TabularProfile<G::InfoSet> {
        self.table.average_profile()
    }

    fn label(&self) -> String {
        "os".to_string()
    }
}

impl<G: ExtensiveGame> Traced<G> for OutcomeSampling<G> {
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError> {
        Ok(self.iterate(true))
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__outcome_sampling_tests {
    use super::*;
    use crate::analysis::tabular::picks::Script;
    use crate::games::extensive::BestResponse;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        fn kuhn(seed: u64, iterations: u64) -> OutcomeSampling<KuhnGame> {
            let mut solver = OutcomeSampling::new(KuhnGame, seed, 0.6).unwrap();
            solver.run(iterations).unwrap();
            solver
        }

        /// Some iterations in, so that the strategies are not uniform.
        fn trained<G: ExtensiveGame>(game: G) -> OutcomeSampling<G> {
            let mut solver = OutcomeSampling::new(game, 3, 0.6).unwrap();
            solver.run(20).unwrap();
            solver
        }

        fn play(tree: &GameTree, script: &mut Script, table: &mut [InfoNode], updating: usize) {
            let mut hand = Hand {
                tree: &tree.nodes,
                table,
                picks: script,
                updating,
                exploration: 0.6,
                states: 0,
                footprint: None,
            };
            hand.visit(tree.root, 1.0, 1.0);
        }

        /// Plays every hand that can be played. Gives back how many, per player.
        fn check<G: ExtensiveGame + Clone>(game: G) -> [usize; 2] {
            let solver = Self::trained(game.clone());
            [0, 1].map(|updating| {
                Script::adds_up_to_vanilla(game.clone(), &solver.table.nodes, updating, |script, table| {
                    Self::play(&solver.tree, script, table, updating);
                })
            })
        }
    }

    #[test]
    fn exploration_must_be_above_zero() {
        for bad in [0.0, -0.1, 1.1, f64::NAN, f64::INFINITY] {
            let result = OutcomeSampling::new(KuhnGame, 1, bad);
            assert_eq!(result.err(), Some(PKError::InvalidFrequency), "{bad}");
        }
        assert!(OutcomeSampling::new(KuhnGame, 1, 1.0).is_ok());
    }

    #[test]
    fn one_walk_is_one_path() {
        let solver = Fixture::kuhn(1, 1_000);
        // A deal and two or three actions, so four or five states.
        assert!((8_000..=10_000).contains(&solver.states_visited()));
        assert_eq!(solver.public_states_visited(), solver.states_visited());
    }

    #[test]
    fn every_path_weighted_by_its_odds_adds_up_to_vanilla() {
        for hands in Fixture::check(KuhnGame) {
            // 30 ends, less the ones that the other player never picks.
            assert!((12..=30).contains(&hands), "{hands}");
        }
        for hands in Fixture::check(LeducGame::default()) {
            assert!(hands > 1_000, "{hands}");
        }
    }

    /// A walk adds to the average of the other player. Each of Kuhn's six deals
    /// comes up one time in six.
    #[test]
    fn every_path_weighted_by_its_odds_averages_like_vanilla() {
        let solver = Fixture::trained(KuhnGame);
        for updating in [0, 1] {
            Script::averages_like_vanilla(
                KuhnGame,
                &solver.table.nodes,
                1 - updating,
                1.0 / 6.0,
                |script, table| {
                    Fixture::play(&solver.tree, script, table, updating);
                },
            );
        }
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
    fn outcome_sampling_solves_kuhn() {
        let solver = Fixture::kuhn(1, 200_000);
        let gap = BestResponse::nash_gap(solver.game(), &solver.average_profile()).unwrap();
        assert!(gap.exploitability < 0.03, "{gap}");
        assert_eq!(solver.label(), "os");
    }
}
