//! Fictitious Play: each player keeps answering the other's average strategy.
//!
//! In each iteration each player finds a best response to the opponent's average
//! (Brown 1951) and mixes it into their own. The mixing follows Heinrich et al.
//! (2015): at each information set, the average weights each response by the
//! probability that the response itself reaches the set. A plain average of the
//! rows is a different, wrong strategy.

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::cfr::UpdateOrder;
use crate::analysis::tabular::info_table::{InfoNode, InfoTable};
use crate::analysis::tabular::tree::{GameTree, TreeNode};
use crate::games::extensive::{BestResponse, ExtensiveGame, TabularProfile};

/// Which Fictitious Play to run.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::fictitious_play::FpConfig;
///
/// assert!(!FpConfig::default().linear);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FpConfig {
    /// The response of iteration `t` counts `t` times.
    pub linear: bool,
    /// Answer an average that counts the opponent's latest response once more.
    pub optimistic: bool,
    /// With [`UpdateOrder::Alternating`], player 1 answers an average that
    /// already has player 0's response from the same iteration.
    pub order: UpdateOrder,
}

/// Fictitious Play over any [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - the average weights each response by its own reach
///   - the same config and iterations give the same bits
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::TabularSolver;
/// use pkcore::analysis::tabular::fictitious_play::{FictitiousPlay, FpConfig};
/// use pkcore::games::extensive::BestResponse;
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = FictitiousPlay::new(KuhnGame, FpConfig::default()).unwrap();
/// solver.run(400).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
/// assert!(gap.exploitability < 0.05);
/// ```
#[derive(Clone, Debug)]
pub struct FictitiousPlay<G: ExtensiveGame> {
    game: G,
    config: FpConfig,
    tree: GameTree,
    /// Only the strategy sums are used.
    table: InfoTable<G::InfoSet>,
    /// What the latest response of each player added, for the optimistic form.
    latest: Vec<Vec<f64>>,
    /// The tree positions in each info set.
    members: Vec<Vec<usize>>,
    iteration: u64,
    states_visited: u64,
    public_states_visited: u64,
}

impl<G: ExtensiveGame> FictitiousPlay<G> {
    /// Lays out the whole game.
    ///
    /// # Errors
    ///
    /// - [`PKError::Misaligned`] if the game does not have perfect recall, is not
    ///   zero-sum, or two players share an info set
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::UpdateOrder;
    /// use pkcore::analysis::tabular::fictitious_play::{FictitiousPlay, FpConfig};
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let config = FpConfig { linear: true, optimistic: false, order: UpdateOrder::Alternating };
    /// let solver = FictitiousPlay::new(LeducGame::default(), config).unwrap();
    /// assert_eq!(solver.label(), "fp (linear, alt)");
    /// ```
    pub fn new(game: G, config: FpConfig) -> Result<Self, PKError> {
        let mut table = InfoTable::default();
        let tree = GameTree::build(&game, &mut table)?;
        // The public routine checks perfect recall, which `reply` relies on.
        BestResponse::nash_gap(&game, &table.average_profile())?;
        let mut members = vec![vec![]; table.len()];
        for (position, node) in tree.nodes.iter().enumerate() {
            if let TreeNode::Decision { info, .. } = node {
                members[*info].push(position);
            }
        }
        let latest = table
            .nodes()
            .iter()
            .map(|node| vec![0.0; node.regret().len()])
            .collect();
        Ok(FictitiousPlay {
            game,
            config,
            tree,
            table,
            latest,
            members,
            iteration: 0,
            states_visited: 0,
            public_states_visited: 0,
        })
    }

    /// The strategies a response is computed against.
    fn opponent_strategies(&self) -> Vec<Vec<f64>> {
        if !self.config.optimistic {
            return self.table.nodes.iter().map(InfoNode::average_strategy).collect();
        }
        self.table
            .nodes
            .iter()
            .zip(&self.latest)
            .map(|(node, latest)| {
                let mut twice = node.clone();
                for (sum, extra) in twice.strategy_sum.iter_mut().zip(latest) {
                    *sum += extra;
                }
                twice.average_strategy()
            })
            .collect()
    }

    /// The best response of `player` to `strategies`: one action per info set. The same method as
    /// [`BestResponse`], on a tree that is already laid out.
    fn reply(&mut self, player: usize, strategies: &[Vec<f64>]) -> Vec<usize> {
        let nodes = &self.tree.nodes;
        // Parents come after their children, so go backwards from the root.
        let mut reach = vec![0.0; nodes.len()];
        reach[self.tree.root] = 1.0;
        for (position, node) in nodes.iter().enumerate().rev() {
            match node {
                TreeNode::Terminal(_) => {}
                TreeNode::Chance { children, .. } => {
                    for (child, prob) in children {
                        reach[*child] = reach[position] * prob;
                    }
                }
                TreeNode::Decision {
                    player: actor,
                    info,
                    children,
                } => {
                    for (child, prob) in children.iter().zip(&strategies[*info]) {
                        reach[*child] = reach[position] * if *actor == player { 1.0 } else { *prob };
                    }
                }
            }
        }

        // An info set is numbered after the ones above it, so the last comes first.
        let mut choices = vec![0; self.members.len()];
        for (info, members) in self.members.iter().enumerate().rev() {
            let TreeNode::Decision { player: actor, .. } = nodes[members[0]] else {
                continue;
            };
            if actor != player {
                continue;
            }
            let mut best = f64::NEG_INFINITY;
            for action in 0..strategies[info].len() {
                let value: f64 = members
                    .iter()
                    .map(|position| match &nodes[*position] {
                        TreeNode::Decision { children, .. } => {
                            reach[*position] * Self::value(nodes, children[action], player, strategies, &choices)
                        }
                        TreeNode::Terminal(_) | TreeNode::Chance { .. } => 0.0,
                    })
                    .sum();
                if value > best {
                    best = value;
                    choices[info] = action;
                }
            }
        }
        self.states_visited += nodes.len() as u64;
        self.public_states_visited += self.tree.public_states as u64;
        choices
    }

    /// What `player` wins from `position` with `choices` against `strategies`.
    fn value(nodes: &[TreeNode], position: usize, player: usize, strategies: &[Vec<f64>], choices: &[usize]) -> f64 {
        let next = |child: usize| Self::value(nodes, child, player, strategies, choices);
        match &nodes[position] {
            TreeNode::Terminal(value) if player == 0 => *value,
            TreeNode::Terminal(value) => -value,
            TreeNode::Chance { children, .. } => children.iter().map(|(child, prob)| prob * next(*child)).sum(),
            TreeNode::Decision {
                player: actor,
                info,
                children,
            } => {
                if *actor == player {
                    next(children[choices[*info]])
                } else {
                    children
                        .iter()
                        .zip(&strategies[*info])
                        .map(|(child, prob)| prob * next(*child))
                        .sum()
                }
            }
        }
    }

    /// Adds a response to the average of `player`. A set that the response does
    /// not reach gets nothing.
    fn mix(&mut self, player: usize, choices: &[usize], weight: f64) {
        let mut reached = vec![false; self.tree.nodes.len()];
        reached[self.tree.root] = true;
        for (position, node) in self.tree.nodes.iter().enumerate().rev() {
            if !reached[position] {
                continue;
            }
            match node {
                TreeNode::Terminal(_) => {}
                TreeNode::Chance { children, .. } => {
                    for (child, _) in children {
                        reached[*child] = true;
                    }
                }
                TreeNode::Decision {
                    player: actor,
                    info,
                    children,
                } => {
                    if *actor == player {
                        reached[children[choices[*info]]] = true;
                    } else {
                        for child in children {
                            reached[*child] = true;
                        }
                    }
                }
            }
        }
        for (info, members) in self.members.iter().enumerate() {
            // With perfect recall the player's own reach is the same at every
            // state of the set, so the first state speaks for all.
            let first = members[0];
            if !matches!(self.tree.nodes[first], TreeNode::Decision { player: actor, .. } if actor == player) {
                continue;
            }
            self.latest[info].fill(0.0);
            if reached[first] {
                self.latest[info][choices[info]] = weight;
                self.table.nodes[info].strategy_sum[choices[info]] += weight;
            }
        }
    }
}

impl<G: ExtensiveGame> TabularSolver<G> for FictitiousPlay<G> {
    fn game(&self) -> &G {
        &self.game
    }

    fn run(&mut self, iterations: u64) -> Result<(), PKError> {
        for _ in 0..iterations {
            self.iteration += 1;
            // Exact below 2^53 iterations.
            #[allow(clippy::cast_precision_loss)]
            let weight = if self.config.linear { self.iteration as f64 } else { 1.0 };
            let strategies = self.opponent_strategies();
            let first = self.reply(0, &strategies);
            match self.config.order {
                UpdateOrder::Simultaneous => {
                    let second = self.reply(1, &strategies);
                    self.mix(0, &first, weight);
                    self.mix(1, &second, weight);
                }
                UpdateOrder::Alternating => {
                    self.mix(0, &first, weight);
                    let strategies = self.opponent_strategies();
                    let second = self.reply(1, &strategies);
                    self.mix(1, &second, weight);
                }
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
        let choices: Vec<&str> = [
            (self.config.linear, "linear"),
            (self.config.optimistic, "optimistic"),
            (self.config.order == UpdateOrder::Alternating, "alt"),
        ]
        .into_iter()
        .filter_map(|(chosen, name)| chosen.then_some(name))
        .collect();
        if choices.is_empty() {
            "fp".to_string()
        } else {
            format!("fp ({})", choices.join(", "))
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__fictitious_play_tests {
    use super::*;
    use crate::games::extensive::Turn;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    /// Player 0 moves twice: left ends the game, right leads to a second choice.
    /// Player 1 never moves. Info set 0 is the first choice, 1 the second.
    #[derive(Clone, Copy)]
    struct TwoLevels;

    impl ExtensiveGame for TwoLevels {
        type State = Vec<bool>;
        type Action = bool;
        type InfoSet = usize;

        fn root(&self) -> Vec<bool> {
            vec![]
        }

        fn turn(&self, state: &Vec<bool>) -> Turn {
            match state.as_slice() {
                [] | [true] => Turn::Player(0),
                _ => Turn::Terminal,
            }
        }

        fn chance_outcomes(&self, _: &Vec<bool>) -> Vec<(Vec<bool>, f64)> {
            vec![]
        }

        fn legal_actions(&self, _: &Vec<bool>) -> Vec<bool> {
            vec![false, true]
        }

        fn apply(&self, state: &Vec<bool>, right: bool) -> Result<Vec<bool>, PKError> {
            let mut next = state.clone();
            next.push(right);
            Ok(next)
        }

        fn info_set(&self, state: &Vec<bool>, _: usize) -> Result<usize, PKError> {
            Ok(state.len())
        }

        fn payoff(&self, _: &Vec<bool>) -> Result<[f64; 2], PKError> {
            Ok([0.0, 0.0])
        }
    }

    struct Fixture;

    impl Fixture {
        fn config(linear: bool, optimistic: bool, order: UpdateOrder) -> FpConfig {
            FpConfig {
                linear,
                optimistic,
                order,
            }
        }

        fn kuhn(config: FpConfig, iterations: u64) -> FictitiousPlay<KuhnGame> {
            let mut solver = FictitiousPlay::new(KuhnGame, config).unwrap();
            solver.run(iterations).unwrap();
            solver
        }

        fn every_config() -> Vec<FpConfig> {
            let mut configs = vec![];
            for linear in [false, true] {
                for optimistic in [false, true] {
                    for order in [UpdateOrder::Simultaneous, UpdateOrder::Alternating] {
                        configs.push(Self::config(linear, optimistic, order));
                    }
                }
            }
            configs
        }
    }

    /// Reply one goes right, then right. Reply two goes left, so it never gets to
    /// the second choice, where it says left. The second choice must stay "right".
    /// A plain average of the two rows would say one half.
    #[test]
    fn fictitious_play_average_is_reach_weighted() {
        let mut solver = FictitiousPlay::new(TwoLevels, FpConfig::default()).unwrap();
        solver.mix(0, &[1, 1], 1.0);
        solver.mix(0, &[0, 0], 1.0);
        let average = solver.average_profile();
        assert_eq!(average.get(&0), Some([0.5, 0.5].as_slice()));
        assert_eq!(average.get(&1), Some([0.0, 1.0].as_slice()));
    }

    #[test]
    fn linear_form_counts_iteration_t_t_times() {
        for (linear, total) in [(false, 4.0), (true, 1.0 + 2.0 + 3.0 + 4.0)] {
            let solver = Fixture::kuhn(Fixture::config(linear, false, UpdateOrder::Simultaneous), 4);
            // Player 0's first choice is always reached, so its row holds every weight.
            let first: f64 = solver.table.nodes()[0].strategy_sum().iter().sum();
            assert!((first - total).abs() < 1e-12, "linear {linear}: {first}");
        }
    }

    #[test]
    fn optimistic_form_counts_the_latest_response_twice() {
        let mut plain = FictitiousPlay::new(TwoLevels, FpConfig::default()).unwrap();
        let config = Fixture::config(false, true, UpdateOrder::Simultaneous);
        let mut optimistic = FictitiousPlay::new(TwoLevels, config).unwrap();
        for solver in [&mut plain, &mut optimistic] {
            solver.mix(0, &[1, 1], 1.0);
            solver.mix(0, &[0, 0], 1.0);
        }
        assert_eq!(plain.opponent_strategies()[0], [0.5, 0.5]);
        assert_eq!(optimistic.opponent_strategies()[0], [2.0 / 3.0, 1.0 / 3.0]);
        assert_eq!(plain.average_profile(), optimistic.average_profile());
    }

    #[test]
    fn fictitious_play_solves_kuhn() {
        for config in Fixture::every_config() {
            let solver = Fixture::kuhn(config, 1_600);
            let gap = BestResponse::nash_gap(&KuhnGame, &solver.average_profile()).unwrap();
            assert!(gap.exploitability < 0.01, "{}: {gap}", solver.label());
        }
    }

    /// The solver finds replies on its own copy of the tree, because the public
    /// routine lays the game out again on every call. The two must agree.
    #[test]
    fn the_reply_is_as_good_as_the_public_best_response() {
        let mut solver = FictitiousPlay::new(LeducGame::default(), FpConfig::default()).unwrap();
        for _ in 0..5 {
            solver.run(1).unwrap();
            let average = solver.average_profile();
            for player in [0, 1] {
                let strategies = solver.opponent_strategies();
                let reply = solver.reply(player, &strategies);
                let expected = BestResponse::value(solver.game(), &average, player).unwrap();
                let tree = &solver.tree;
                let found = FictitiousPlay::<LeducGame>::value(&tree.nodes, tree.root, player, &strategies, &reply);
                assert!((found - expected).abs() < 1e-12, "{found} vs {expected}");
            }
        }
    }

    #[test]
    fn alternating_answers_the_newest_average() {
        let together = Fixture::kuhn(Fixture::config(false, false, UpdateOrder::Simultaneous), 1);
        let in_turn = Fixture::kuhn(Fixture::config(false, false, UpdateOrder::Alternating), 1);
        assert_ne!(together.average_profile(), in_turn.average_profile());
    }

    #[test]
    fn fictitious_play_is_repeatable() {
        for config in Fixture::every_config() {
            assert_eq!(
                Fixture::kuhn(config, 50).average_profile(),
                Fixture::kuhn(config, 50).average_profile()
            );
        }
    }

    #[test]
    fn a_game_without_perfect_recall_is_an_error() {
        #[derive(Clone, Copy)]
        struct Forgetful;

        impl ExtensiveGame for Forgetful {
            type State = Vec<bool>;
            type Action = bool;
            type InfoSet = ();

            fn root(&self) -> Vec<bool> {
                TwoLevels.root()
            }
            fn turn(&self, state: &Vec<bool>) -> Turn {
                TwoLevels.turn(state)
            }
            fn chance_outcomes(&self, state: &Vec<bool>) -> Vec<(Vec<bool>, f64)> {
                TwoLevels.chance_outcomes(state)
            }
            fn legal_actions(&self, state: &Vec<bool>) -> Vec<bool> {
                TwoLevels.legal_actions(state)
            }
            fn apply(&self, state: &Vec<bool>, right: bool) -> Result<Vec<bool>, PKError> {
                TwoLevels.apply(state, right)
            }
            fn info_set(&self, _: &Vec<bool>, _: usize) -> Result<(), PKError> {
                Ok(())
            }
            fn payoff(&self, state: &Vec<bool>) -> Result<[f64; 2], PKError> {
                TwoLevels.payoff(state)
            }
        }

        let result = FictitiousPlay::new(Forgetful, FpConfig::default());
        assert_eq!(result.err(), Some(PKError::Misaligned));
    }

    #[test]
    fn labels_name_every_choice() {
        let labels: Vec<String> = Fixture::every_config()
            .into_iter()
            .map(|config| Fixture::kuhn(config, 0).label())
            .collect();
        assert_eq!(
            labels,
            [
                "fp",
                "fp (alt)",
                "fp (optimistic)",
                "fp (optimistic, alt)",
                "fp (linear)",
                "fp (linear, alt)",
                "fp (linear, optimistic)",
                "fp (linear, optimistic, alt)",
            ]
        );
    }
}
