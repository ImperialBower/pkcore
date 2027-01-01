//! Counterfactual regret minimization: vanilla, CFR+, Linear and Discounted.
//!
//! `t` counts iterations from 1. In each iteration, at each information set:
//!
//! - **Vanilla** (Zinkevich et al. 2007): add `reach_of_others × (value[a] −
//!   node_value)` to the regret of each action. Add `own_reach × strategy[a]` to
//!   the strategy sum.
//! - **CFR+** (Tammelin 2014): the same, then set regret below zero to zero. The
//!   strategy counts `t` times.
//! - **DCFR** (Brown & Sandholm 2019): the same as vanilla, then multiply
//!   positive regret by `t^α / (t^α + 1)`, negative regret by `t^β / (t^β + 1)`
//!   and the strategy sum by `(t / (t + 1))^γ`.
//! - **Linear CFR** is DCFR with `α = β = γ = 1`.
//!
//! **The freeze rule.** Many deals reach one information set. All of them see the
//! same strategy in one walk, because the strategies are read before the walk
//! starts. The floor and the discounts are applied after it ends.

use crate::PKError;
use crate::analysis::gto::solver_config::CfrVariant;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::info_table::{InfoNode, InfoTable};
use crate::analysis::tabular::trace::{Footprint, Traced, WalkTrace};
use crate::analysis::tabular::tree::{GameTree, TreeNode};
use crate::games::extensive::{ExtensiveGame, TabularProfile};

/// Which player's regrets one tree walk updates.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::cfr::UpdateOrder;
///
/// assert_eq!(UpdateOrder::default(), UpdateOrder::Simultaneous);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UpdateOrder {
    /// One walk per iteration updates both players.
    #[default]
    Simultaneous,
    /// Two walks per iteration. The first updates player 0. The second updates
    /// player 1, against player 0's new strategy.
    Alternating,
}

/// Which CFR to run.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::solver_config::CfrVariant;
/// use pkcore::analysis::tabular::cfr::CfrConfig;
///
/// assert_eq!(CfrConfig::default().variant, CfrVariant::default());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CfrConfig {
    /// How regret and the average strategy are weighted.
    pub variant: CfrVariant,
    /// Who is updated in each walk.
    pub order: UpdateOrder,
}

/// Tabular CFR over any [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - every state of an info set sees the same strategy in one walk
///   - the same config and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
/// solver.run(200).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.05);
/// ```
#[derive(Clone, Debug)]
pub struct Cfr<G: ExtensiveGame> {
    game: G,
    config: CfrConfig,
    tree: GameTree,
    table: InfoTable<G::InfoSet>,
    iteration: u64,
    states_visited: u64,
    public_states_visited: u64,
}

impl<G: ExtensiveGame> Cfr<G> {
    /// Lays out the whole game, ready for the first iteration.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidFrequency`] if a discount exponent is not finite, or a
    ///   chance node is not a distribution
    /// - [`PKError::Misaligned`] if the game is not zero-sum, or two players
    ///   share an info set
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let solver = Cfr::new(LeducGame::default(), CfrConfig::default()).unwrap();
    /// assert_eq!(solver.table().len(), 288);
    /// ```
    pub fn new(game: G, config: CfrConfig) -> Result<Self, PKError> {
        if let CfrVariant::Discounted { alpha, beta, gamma } = config.variant
            && ![alpha, beta, gamma].iter().all(|exponent| exponent.is_finite())
        {
            return Err(PKError::InvalidFrequency);
        }
        let mut table = InfoTable::default();
        let tree = GameTree::build(&game, &mut table)?;
        Ok(Cfr {
            game,
            config,
            tree,
            table,
            iteration: 0,
            states_visited: 0,
            public_states_visited: 0,
        })
    }

    /// The regrets and strategy sums so far.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(Cfr::new(KuhnGame, CfrConfig::default()).unwrap().table().len(), 12);
    /// ```
    #[must_use]
    pub fn table(&self) -> &InfoTable<G::InfoSet> {
        &self.table
    }

    /// One walk, then the floor or the discounts, for the players in `updates`.
    fn walk_and_settle(&mut self, updates: [bool; 2]) {
        let strategies: Vec<Vec<f64>> = self.table.nodes.iter().map(InfoNode::current_strategy).collect();
        let mut walk = Walk {
            tree: &self.tree.nodes,
            strategies: &strategies,
            table: &mut self.table.nodes,
            updates,
            weight: match self.config.variant {
                CfrVariant::CfrPlus => Self::as_float(self.iteration),
                CfrVariant::Vanilla | CfrVariant::Discounted { .. } => 1.0,
            },
            visited: 0,
        };
        walk.visit(self.tree.root, [1.0, 1.0], 1.0);
        self.states_visited += walk.visited;
        self.public_states_visited += self.tree.public_states as u64;

        match self.config.variant {
            CfrVariant::Vanilla => {}
            CfrVariant::CfrPlus => {
                for node in self.table.owned_by(updates) {
                    for regret in &mut node.regret {
                        *regret = regret.max(0.0);
                    }
                }
            }
            CfrVariant::Discounted { alpha, beta, gamma } => {
                let positive = Self::regret_factor(self.iteration, alpha);
                let negative = Self::regret_factor(self.iteration, beta);
                let average = Self::strategy_factor(self.iteration, gamma);
                for node in self.table.owned_by(updates) {
                    for regret in &mut node.regret {
                        *regret *= if *regret > 0.0 { positive } else { negative };
                    }
                    for sum in &mut node.strategy_sum {
                        *sum *= average;
                    }
                }
            }
        }
    }

    /// The players that each walk of one iteration updates.
    fn walks(&self) -> &'static [[bool; 2]] {
        match self.config.order {
            UpdateOrder::Simultaneous => &[[true, true]],
            UpdateOrder::Alternating => &[[true, false], [false, true]],
        }
    }

    /// One vanilla walk from `start`, which only changes the sets of `updating`.
    #[cfg(test)]
    pub(super) fn vanilla_walk(game: G, start: &[InfoNode], updating: usize) -> Vec<InfoNode> {
        let config = CfrConfig {
            variant: CfrVariant::Vanilla,
            order: UpdateOrder::Alternating,
        };
        let mut solver = Cfr::new(game, config).unwrap();
        solver.table.nodes = start.to_vec();
        solver.walk_and_settle(solver.walks()[updating]);
        solver.table.nodes
    }

    /// `t^e / (t^e + 1)`, written so that a large `t^e` gives 1 and not NaN.
    fn regret_factor(iteration: u64, exponent: f64) -> f64 {
        1.0 / (1.0 + Self::as_float(iteration).powf(-exponent))
    }

    /// `(t / (t + 1))^e`.
    fn strategy_factor(iteration: u64, exponent: f64) -> f64 {
        let iteration = Self::as_float(iteration);
        (iteration / (iteration + 1.0)).powf(exponent)
    }

    /// Exact below 2^53 iterations.
    #[allow(clippy::cast_precision_loss)]
    fn as_float(iteration: u64) -> f64 {
        iteration as f64
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for Cfr<G> {
    fn game(&self) -> &G {
        &self.game
    }

    fn run(&mut self, iterations: u64) -> Result<(), PKError> {
        for _ in 0..iterations {
            self.iteration += 1;
            for updates in self.walks() {
                self.walk_and_settle(*updates);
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

    fn public_states_visited(&self) -> u64 {
        self.public_states_visited
    }

    fn average_profile(&self) -> TabularProfile<G::InfoSet> {
        self.table.average_profile()
    }

    fn label(&self) -> String {
        let name = match &self.config.variant {
            CfrVariant::Vanilla => "cfr",
            CfrVariant::CfrPlus => "cfr+",
            variant if *variant == CfrVariant::linear() => "linear cfr",
            CfrVariant::Discounted { .. } => "dcfr",
        };
        match self.config.order {
            UpdateOrder::Simultaneous => name.to_string(),
            UpdateOrder::Alternating => format!("{name} (alt)"),
        }
    }
}

impl<G: ExtensiveGame> Traced<G> for Cfr<G> {
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError> {
        self.run(1)?;
        // A full walk enters everything, so there is nothing to write down.
        let walks = self.walks().iter().map(|updates| {
            let footprint = Footprint {
                ends: self.tree.ends().collect(),
                info_sets: self.table.positions_of(*updates).collect(),
            };
            let updating = match updates {
                [true, false] => Some(0),
                [false, true] => Some(1),
                _ => None,
            };
            let (states, public_states) = (self.tree.nodes.len() as u64, self.tree.public_states as u64);
            footprint.report(&self.tree, updating, states, public_states)
        });
        Ok(walks.collect())
    }
}

/// One pass over the tree. The strategies are fixed for the whole pass.
struct Walk<'a> {
    tree: &'a [TreeNode],
    strategies: &'a [Vec<f64>],
    table: &'a mut [InfoNode],
    updates: [bool; 2],
    /// How much this iteration's strategy counts in the average.
    weight: f64,
    visited: u64,
}

impl Walk<'_> {
    /// The value of `position` to player 0. `reach` is each player's own
    /// probability of getting there, and `chance` is the deal's.
    fn visit(&mut self, position: usize, reach: [f64; 2], chance: f64) -> f64 {
        self.visited += 1;
        let tree = self.tree;
        match &tree[position] {
            TreeNode::Terminal(value) => *value,
            TreeNode::Chance { children, .. } => children
                .iter()
                .map(|(child, prob)| prob * self.visit(*child, reach, chance * prob))
                .sum(),
            TreeNode::Decision { player, info, children } => {
                let strategies = self.strategies;
                let strategy = &strategies[*info];
                let mut values = Vec::with_capacity(children.len());
                let mut node_value = 0.0;
                for (child, prob) in children.iter().zip(strategy) {
                    let mut child_reach = reach;
                    child_reach[*player] *= prob;
                    let value = self.visit(*child, child_reach, chance);
                    node_value += prob * value;
                    values.push(value);
                }
                if self.updates[*player] {
                    let sign = if *player == 0 { 1.0 } else { -1.0 };
                    let others = sign * chance * reach[1 - player];
                    let own = self.weight * reach[*player];
                    let node = &mut self.table[*info];
                    for (regret, value) in node.regret.iter_mut().zip(values) {
                        *regret += others * (value - node_value);
                    }
                    for (sum, prob) in node.strategy_sum.iter_mut().zip(strategy) {
                        *sum += own * prob;
                    }
                }
                node_value
            }
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__cfr_tests {
    use super::*;
    use crate::games::extensive::BestResponse;
    use crate::games::kuhn::{KuhnAction, KuhnCard, KuhnGame, KuhnHistory, KuhnInfoSet, KuhnStrategy};
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        fn kuhn(variant: CfrVariant, order: UpdateOrder, iterations: u64) -> Cfr<KuhnGame> {
            let mut solver = Cfr::new(KuhnGame, CfrConfig { variant, order }).unwrap();
            solver.run(iterations).unwrap();
            solver
        }

        fn exploitability(solver: &Cfr<KuhnGame>) -> f64 {
            BestResponse::nash_gap(&KuhnGame, &solver.average_profile())
                .unwrap()
                .exploitability
        }

        fn info_set(card: KuhnCard, actions: &[KuhnAction]) -> KuhnInfoSet {
            let history = actions
                .iter()
                .fold(KuhnHistory::new(), |history, action| history.push(*action));
            KuhnInfoSet::new(card, history)
        }

        fn regret(solver: &Cfr<KuhnGame>, card: KuhnCard, actions: &[KuhnAction]) -> Vec<f64> {
            let info_set = Self::info_set(card, actions);
            solver.table().node(&info_set).unwrap().regret().to_vec()
        }

        fn close(left: &[f64], right: &[f64]) -> bool {
            left.len() == right.len() && left.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-12)
        }
    }

    /// Worked by hand. Both players play uniformly in the first iteration.
    ///
    /// Player 1 holds a Queen and faces a bet. A fold is worth -1. A call is
    /// worth +2 against the Jack and -2 against the King. Each deal arrives with
    /// weight 1/6 x 1/2. So the call is worth 0 in total, the fold -1/6, and the
    /// node -1/12. An in-place update would use a changed strategy for the second
    /// deal, and give other numbers.
    #[test]
    fn vanilla_cfr_follows_the_freeze_rule() {
        let solver = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1);
        let queen = Fixture::regret(&solver, KuhnCard::Queen, &[KuhnAction::Bet]);
        assert!(Fixture::close(&queen, &[-1.0 / 12.0, 1.0 / 12.0]), "{queen:?}");
        for (info_set, probs) in solver.average_profile().iter() {
            assert!(Fixture::close(probs, &[0.5, 0.5]), "{info_set}: {probs:?}");
        }
    }

    #[test]
    fn vanilla_cfr_solves_kuhn() {
        let solver = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1_600);
        assert!(Fixture::exploitability(&solver) < 0.01);

        // Kuhn has a family of equilibria, one for each alpha in [0, 1/3]. The
        // answer must be close to one member of it, at all twelve info sets.
        let learned = solver.average_profile();
        let nearest = (0..=100)
            .map(|step| {
                let analytic = TabularProfile::from(&KuhnStrategy::gto(f64::from(step) / 300.0).unwrap());
                analytic
                    .iter()
                    .map(|(info_set, expected)| (learned.get(info_set).unwrap()[1] - expected[1]).abs())
                    .fold(0.0, f64::max)
            })
            .fold(f64::INFINITY, f64::min);
        assert!(nearest < 0.05, "{nearest}");
    }

    #[test]
    fn vanilla_cfr_keeps_negative_regret() {
        let solver = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 10);
        assert!(
            solver
                .table()
                .nodes()
                .iter()
                .any(|node| node.regret().iter().any(|value| *value < 0.0))
        );
    }

    #[test]
    fn cfr_plus_never_stores_negative_regret() {
        for order in [UpdateOrder::Simultaneous, UpdateOrder::Alternating] {
            let mut solver = Fixture::kuhn(CfrVariant::CfrPlus, order, 0);
            for _ in 0..50 {
                solver.run(1).unwrap();
                for node in solver.table().nodes() {
                    assert!(node.regret().iter().all(|value| *value >= 0.0));
                }
            }
        }
    }

    #[test]
    fn cfr_plus_beats_vanilla_on_kuhn_at_1600() {
        let vanilla = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1_600);
        let plus = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Simultaneous, 1_600);
        assert!(Fixture::exploitability(&plus) < Fixture::exploitability(&vanilla));
    }

    #[test]
    fn discount_factors_match_the_paper() {
        for (iteration, exponent, expected) in [
            (1, 1.5, 0.5),
            (4, 1.5, 8.0 / 9.0),
            (7, 0.0, 0.5),
            (3, 1.0, 0.75),
            (2, 5_000.0, 1.0),
        ] {
            let factor = Cfr::<KuhnGame>::regret_factor(iteration, exponent);
            assert!(
                (factor - expected).abs() < 1e-12,
                "t {iteration}, exponent {exponent}: {factor}"
            );
        }
        assert!((Cfr::<KuhnGame>::strategy_factor(3, 2.0) - 9.0 / 16.0).abs() < 1e-12);
        assert!((Cfr::<KuhnGame>::strategy_factor(3, 0.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn dcfr_halves_every_regret_after_the_first_iteration() {
        let vanilla = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1);
        let dcfr = Fixture::kuhn(CfrVariant::default(), UpdateOrder::Simultaneous, 1);
        for (plain, discounted) in vanilla.table().nodes().iter().zip(dcfr.table().nodes()) {
            let half: Vec<f64> = plain.regret().iter().map(|value| value / 2.0).collect();
            assert!(Fixture::close(&half, discounted.regret()));
        }
    }

    #[test]
    fn dcfr_solves_kuhn() {
        for order in [UpdateOrder::Simultaneous, UpdateOrder::Alternating] {
            let solver = Fixture::kuhn(CfrVariant::default(), order, 1_600);
            assert!(Fixture::exploitability(&solver) < 0.005, "{}", solver.label());
        }
    }

    /// The left side counts iteration `t` exactly `t` times. The right side gets
    /// there with discounts.
    #[test]
    fn linear_cfr_equals_dcfr_one_one_one() {
        let discounted = Fixture::kuhn(CfrVariant::linear(), UpdateOrder::Simultaneous, 200);
        let mut explicit = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 0);
        for iteration in 1..=200_u32 {
            let before = explicit.table.nodes.clone();
            explicit.run(1).unwrap();
            for (node, old) in explicit.table.nodes.iter_mut().zip(before) {
                for (now, then) in node.regret.iter_mut().zip(old.regret) {
                    *now = then + f64::from(iteration) * (*now - then);
                }
                for (now, then) in node.strategy_sum.iter_mut().zip(old.strategy_sum) {
                    *now = then + f64::from(iteration) * (*now - then);
                }
            }
        }
        for (info_set, probs) in explicit.average_profile().iter() {
            let found = discounted.average_profile().get(info_set).unwrap().to_vec();
            assert!((found[0] - probs[0]).abs() < 1e-9, "{info_set}: {found:?} {probs:?}");
        }
    }

    #[test]
    fn alternating_walks_the_tree_twice() {
        let once = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 10);
        let twice = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Alternating, 10);
        // The deal, then 9 states for each of 6 deals.
        assert_eq!(once.states_visited(), 10 * 55);
        assert_eq!(twice.states_visited(), 2 * once.states_visited());
        assert_eq!((once.iteration(), twice.iteration()), (10, 10));
    }

    #[test]
    fn one_vanilla_walk_enters_every_public_state() {
        assert_eq!(
            Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1).public_states_visited(),
            10
        );
        let config = CfrConfig {
            variant: CfrVariant::Vanilla,
            order: UpdateOrder::Alternating,
        };
        let mut leduc = Cfr::new(LeducGame::default(), config).unwrap();
        leduc.run(3).unwrap();
        assert_eq!(leduc.public_states_visited(), 3 * 2 * 241);
    }

    #[test]
    fn alternating_cfr_plus_beats_simultaneous_on_kuhn_at_1600() {
        let together = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Simultaneous, 1_600);
        let in_turn = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Alternating, 1_600);
        assert!(Fixture::exploitability(&in_turn) < Fixture::exploitability(&together));
    }

    #[test]
    fn alternating_cfr_plus_is_ten_times_closer_than_vanilla() {
        let vanilla = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 1_600);
        let plus = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Alternating, 1_600);
        assert!(10.0 * Fixture::exploitability(&plus) < Fixture::exploitability(&vanilla));
    }

    #[test]
    fn cfr_is_bit_for_bit_repeatable() {
        for variant in [CfrVariant::Vanilla, CfrVariant::CfrPlus, CfrVariant::default()] {
            let mut bits = vec![];
            for _ in 0..2 {
                let solver = Fixture::kuhn(variant.clone(), UpdateOrder::Alternating, 100);
                let run: Vec<u64> = solver
                    .average_profile()
                    .iter()
                    .flat_map(|(_, probs)| probs.iter().map(|prob| prob.to_bits()).collect::<Vec<_>>())
                    .collect();
                bits.push(run);
            }
            assert_eq!(bits[0], bits[1], "{variant:?}");
        }
    }

    #[test]
    fn split_runs_equal_one_long_run() {
        let whole = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Alternating, 100);
        let mut parts = Fixture::kuhn(CfrVariant::CfrPlus, UpdateOrder::Alternating, 30);
        parts.run(70).unwrap();
        assert_eq!(whole.average_profile(), parts.average_profile());
    }

    #[test]
    fn an_untrained_solver_plays_uniformly() {
        let solver = Fixture::kuhn(CfrVariant::Vanilla, UpdateOrder::Simultaneous, 0);
        assert_eq!(solver.average_profile(), TabularProfile::uniform(&KuhnGame).unwrap());
    }

    #[test]
    fn a_discount_that_is_not_a_number_is_an_error() {
        for bad in [f64::NAN, f64::INFINITY] {
            let variant = CfrVariant::Discounted {
                alpha: 1.5,
                beta: bad,
                gamma: 2.0,
            };
            let order = UpdateOrder::Simultaneous;
            assert_eq!(
                Cfr::new(KuhnGame, CfrConfig { variant, order }).err(),
                Some(PKError::InvalidFrequency)
            );
        }
    }

    #[test]
    fn labels_name_the_variant_and_the_order() {
        for (variant, name) in [
            (CfrVariant::Vanilla, "cfr"),
            (CfrVariant::CfrPlus, "cfr+"),
            (CfrVariant::linear(), "linear cfr"),
            (CfrVariant::default(), "dcfr"),
        ] {
            assert_eq!(
                Fixture::kuhn(variant.clone(), UpdateOrder::Simultaneous, 0).label(),
                name
            );
            let alternating = Fixture::kuhn(variant, UpdateOrder::Alternating, 0);
            assert_eq!(alternating.label(), format!("{name} (alt)"));
        }
    }

    #[test]
    fn cfr_plus_learns_leduc() {
        let config = CfrConfig {
            variant: CfrVariant::CfrPlus,
            order: UpdateOrder::Alternating,
        };
        let mut solver = Cfr::new(LeducGame::default(), config).unwrap();
        assert_eq!(solver.table().len(), 288);
        solver.run(50).unwrap();
        let gap = BestResponse::nash_gap(solver.game(), &solver.average_profile()).unwrap();
        assert!(gap.exploitability < 0.1, "{gap}");
    }
}
