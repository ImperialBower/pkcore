//! Strategies that go between pkcore and another river solver.
//!
//! [`OracleProfile`] is the strategy file that `noambrown/poker_solver` writes.
//! A decision is named by its history: `root`, or the actions before it, joined
//! by `/`. The actions are `c` (check or call), `f` (fold) and `b500` (bet 500
//! chips).
//!
//! **Score, do not diff.** One spot can have many equilibria, so two good
//! solvers can give two different strategies. They must agree on how good a
//! given strategy is. That is what [`Agreement`] measures.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::analysis::gto::game_tree::{Action, ActionNode, Node, NodeId, Player};
use crate::analysis::gto::solver::{Solver, SolverError, WeightedHands};
use crate::analysis::gto::strategy_profile::{ActionFrequencies, StrategyProfile};
use crate::analysis::gto::subgame::{SubgameError, hand_text};
use crate::arrays::two::Two;

/// A solved strategy for both players, out of position first.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::oracle::OracleProfile;
///
/// let json = r#"{"players": [
///     {"hands": ["AsAh"], "weights": [1.0],
///      "profile": {"root": {"actions": ["c", "b200"], "strategy": [[0.25, 0.75]]}}},
///     {"hands": ["KsKh"], "weights": [1.0], "profile": {}}
/// ]}"#;
/// let profile = OracleProfile::from_json_str(json).unwrap();
/// assert_eq!(profile.players[0].profile["root"].strategy[0][1], 0.75);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OracleProfile {
    /// Out of position first.
    pub players: [OraclePlayer; 2],
}

/// One player's half of an [`OracleProfile`].
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::oracle::OraclePlayer;
/// use std::collections::BTreeMap;
///
/// let player = OraclePlayer { hands: vec![], weights: vec![], profile: BTreeMap::new() };
/// assert!(player.profile.is_empty());
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OraclePlayer {
    /// The player's hands. Each strategy has one row for each, in this order.
    #[serde(with = "hand_text")]
    pub hands: Vec<Two>,
    /// One weight for each hand. `poker_solver` scales them to add up to 1.
    pub weights: Vec<f64>,
    /// History to decision.
    pub profile: BTreeMap<String, OracleNode>,
}

/// One decision: `strategy[hand][action]`.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::oracle::OracleNode;
///
/// let node = OracleNode { actions: vec!["c".into(), "f".into()], strategy: vec![vec![1.0, 0.0]] };
/// assert_eq!(node.actions.len(), node.strategy[0].len());
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OracleNode {
    /// The action labels.
    pub actions: Vec<String>,
    /// One row for each hand, one probability for each action.
    pub strategy: Vec<Vec<f64>>,
}

impl OracleProfile {
    /// Reads a strategy file. [`Solver::import_profile`] checks it against a
    /// spot.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Json`] if the text is not this format.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::oracle::OracleProfile;
    ///
    /// assert!(OracleProfile::from_json_str("{}").is_err());
    /// ```
    pub fn from_json_str(json: &str) -> Result<Self, SubgameError> {
        Ok(serde_json::from_str(json)?)
    }

    /// Writes the strategy as JSON.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Json`] if it cannot be written.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::oracle::OracleProfile;
    ///
    /// let json = r#"{"players": [
    ///     {"hands": ["AsAh"], "weights": [1.0], "profile": {}},
    ///     {"hands": ["KsKh"], "weights": [1.0], "profile": {}}
    /// ]}"#;
    /// let profile = OracleProfile::from_json_str(json).unwrap();
    /// assert!(profile.to_json_string().unwrap().contains("AsAh"));
    /// ```
    pub fn to_json_string(&self) -> Result<String, SubgameError> {
        Ok(serde_json::to_string(self)?)
    }
}

/// How two solutions of one spot compare. All values are in chips per hand.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::oracle::Agreement;
///
/// let agreement = Agreement {
///     value_ours: 50.0,
///     value_theirs: 50.1,
///     exploitability_ours: 0.2,
///     exploitability_theirs_by_us: 0.1,
///     exploitability_theirs_reported: 0.1,
///     max_strategy_difference: 0.4,
/// };
/// assert!((agreement.value_ours - agreement.value_theirs).abs() < 1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agreement {
    /// What the out-of-position player wins with our strategies.
    pub value_ours: f64,
    /// What that player wins with their strategies, by our count.
    pub value_theirs: f64,
    /// Our strategy against our best response.
    pub exploitability_ours: f64,
    /// Their strategy against our best response.
    pub exploitability_theirs_by_us: f64,
    /// What they say their exploitability is. It must equal the field above.
    pub exploitability_theirs_reported: f64,
    /// The largest gap between two probabilities. For information only: two
    /// good strategies can be far apart.
    pub max_strategy_difference: f64,
}

/// One decision of a solver's tree, by name.
struct Decision<'a> {
    id: NodeId,
    node: &'a ActionNode,
    history: String,
    labels: Vec<String>,
}

impl Solver {
    /// This solver's average strategy, with every decision named by its history.
    ///
    /// # Errors
    ///
    /// [`SolverError::Profile`] for a turn tree: this format is for the river.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,QQ").unwrap(),
    ///     Combos::from_str("KK").unwrap(),
    ///     Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
    ///     1_000,
    ///     200,
    /// );
    /// let profile = Solver::new(config).export_profile().unwrap();
    /// assert_eq!(profile.players[0].profile["root"].actions, ["c", "b100", "b200"]);
    /// ```
    pub fn export_profile(&self) -> Result<OracleProfile, SolverError> {
        let equilibrium = self.equilibrium();
        let mut players = [&self.oop, &self.ip].map(|range| OraclePlayer {
            hands: range.twos(),
            weights: range.as_slice().iter().map(|(_, weight)| *weight).collect(),
            profile: BTreeMap::new(),
        });
        for decision in self.decisions()? {
            let player = &mut players[Self::seat(decision.node.player)];
            let strategy = player
                .hands
                .iter()
                .map(|hand| {
                    equilibrium
                        .get(decision.id, hand)
                        .map(|freqs| freqs.as_slice().to_vec())
                        .ok_or_else(|| SolverError::Profile(format!("{hand} has no strategy at {}", decision.history)))
                })
                .collect::<Result<Vec<Vec<f64>>, SolverError>>()?;
            player.profile.insert(
                decision.history,
                OracleNode {
                    actions: decision.labels,
                    strategy,
                },
            );
        }
        Ok(OracleProfile { players })
    }

    /// Another solver's strategy, on this solver's tree. Hands and actions can
    /// be in any order. The weights in `profile` are not used.
    ///
    /// # Errors
    ///
    /// [`SolverError::Profile`] if the decisions, the actions or the hands are
    /// not exactly the ones of this solver, if a row is not a distribution, or
    /// for a turn tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,QQ").unwrap(),
    ///     Combos::from_str("KK").unwrap(),
    ///     Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
    ///     1_000,
    ///     200,
    /// );
    /// let solver = Solver::new(config);
    /// let mut profile = solver.export_profile().unwrap();
    /// assert!(solver.import_profile(&profile).is_ok());
    /// profile.players[0].profile.remove("root");
    /// assert!(solver.import_profile(&profile).is_err());
    /// ```
    pub fn import_profile(&self, profile: &OracleProfile) -> Result<StrategyProfile, SolverError> {
        for (range, player) in [&self.oop, &self.ip].into_iter().zip(&profile.players) {
            Self::same_hands(range, &player.hands)?;
        }
        let decisions = self.decisions()?;
        let theirs: usize = profile.players.iter().map(|player| player.profile.len()).sum();
        let mut map = HashMap::new();
        for decision in &decisions {
            let player = &profile.players[Self::seat(decision.node.player)];
            let node = player
                .profile
                .get(&decision.history)
                .ok_or_else(|| SolverError::Profile(format!("no strategy at {}", decision.history)))?;
            map.insert(decision.id, Self::rows(decision, &player.hands, node)?);
        }
        if theirs != decisions.len() {
            return Err(SolverError::Profile(format!(
                "it has {theirs} decisions, and the tree has {}",
                decisions.len()
            )));
        }
        Ok(StrategyProfile::from_map(map))
    }

    /// Compares this solver's average strategy with another solver's.
    /// `reported` is the exploitability that the other solver gives for its own
    /// strategy.
    ///
    /// # Errors
    ///
    /// Every error of [`Solver::import_profile`] and [`Solver::score`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,QQ").unwrap(),
    ///     Combos::from_str("KK").unwrap(),
    ///     Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
    ///     1_000,
    ///     200,
    /// );
    /// let mut solver = Solver::new(config);
    /// solver.iterate();
    /// let same = solver.export_profile().unwrap();
    /// let agreement = solver.agreement(&same, 0.0).unwrap();
    /// assert_eq!(agreement.max_strategy_difference, 0.0);
    /// ```
    pub fn agreement(&self, theirs: &OracleProfile, reported: f64) -> Result<Agreement, SolverError> {
        self.compare(&self.equilibrium(), theirs, reported)
    }

    /// As [`Solver::agreement`], for a strategy on this solver's tree that this
    /// solver did not make, such as one from
    /// [`RiverSolver`](crate::analysis::gto::river_solver::RiverSolver).
    ///
    /// # Errors
    ///
    /// Every error of [`Solver::import_profile`] and [`Solver::score`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::from_str("AA,QQ").unwrap(),
    ///     Combos::from_str("KK").unwrap(),
    ///     Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
    ///     1_000,
    ///     200,
    /// );
    /// let mut solver = Solver::new(config);
    /// let random = solver.export_profile().unwrap();
    /// solver.solve();
    /// let agreement = solver.compare(&solver.equilibrium(), &random, 0.0).unwrap();
    /// assert!(agreement.exploitability_ours < agreement.exploitability_theirs_by_us);
    /// ```
    pub fn compare(
        &self,
        our_profile: &StrategyProfile,
        theirs: &OracleProfile,
        reported: f64,
    ) -> Result<Agreement, SolverError> {
        let their_profile = self.import_profile(theirs)?;
        let ours = self.score(our_profile)?;
        let theirs = self.score(&their_profile)?;
        let mut max_strategy_difference = 0.0_f64;
        for decision in self.decisions()? {
            for hand in self.range(decision.node.player).twos() {
                let rows = our_profile
                    .get(decision.id, &hand)
                    .zip(their_profile.get(decision.id, &hand));
                for (one, two) in rows
                    .into_iter()
                    .flat_map(|(one, two)| one.as_slice().iter().zip(two.as_slice()))
                {
                    max_strategy_difference = max_strategy_difference.max((one - two).abs());
                }
            }
        }
        Ok(Agreement {
            value_ours: ours.value,
            value_theirs: theirs.value,
            exploitability_ours: ours.exploitability,
            exploitability_theirs_by_us: theirs.exploitability,
            exploitability_theirs_reported: reported,
            max_strategy_difference,
        })
    }

    fn seat(player: Player) -> usize {
        match player {
            Player::Oop => 0,
            Player::Ip => 1,
        }
    }

    fn range(&self, player: Player) -> &WeightedHands {
        match player {
            Player::Oop => &self.oop,
            Player::Ip => &self.ip,
        }
    }

    /// Every decision of a river tree, with its history and action labels.
    fn decisions(&self) -> Result<Vec<Decision<'_>>, SolverError> {
        let mut decisions = vec![];
        let mut open = vec![(self.tree.root_id(), String::new())];
        while let Some((id, path)) = open.pop() {
            let node = match self.tree.get(id) {
                Some(Node::Action(node)) => node,
                Some(Node::Terminal(_)) => continue,
                Some(Node::Chance(_)) | None => {
                    return Err(SolverError::Profile("only a river tree has histories".to_string()));
                }
            };
            let labels: Vec<String> = node
                .actions
                .iter()
                .zip(&node.children)
                .map(|(action, child)| self.label(*action, node, *child))
                .collect();
            for (label, child) in labels.iter().zip(&node.children) {
                let next = if path.is_empty() {
                    label.clone()
                } else {
                    format!("{path}/{label}")
                };
                open.push((*child, next));
            }
            let history = if path.is_empty() { "root".to_string() } else { path };
            decisions.push(Decision {
                id,
                node,
                history,
                labels,
            });
        }
        Ok(decisions)
    }

    /// `c`, `f`, a bet `b` with its chips, or a raise `r` with its chips on top of
    /// the call.
    fn label(&self, action: Action, node: &ActionNode, child: NodeId) -> String {
        match action {
            Action::Check | Action::Call => "c".to_string(),
            Action::Fold => "f".to_string(),
            Action::Bet(_) | Action::Raise(_) | Action::AllIn => {
                let pot = |id: NodeId| match self.tree.get(id) {
                    Some(Node::Action(next)) => next.pot,
                    Some(Node::Terminal(next)) => next.pot,
                    Some(Node::Chance(_)) | None => 0,
                };
                let call = node.actions.iter().position(|other| *other == Action::Call);
                match call.and_then(|index| node.children.get(index)) {
                    Some(call) => format!("r{}", pot(child).saturating_sub(pot(*call))),
                    None => format!("b{}", pot(child).saturating_sub(node.pot)),
                }
            }
        }
    }

    fn same_hands(range: &WeightedHands, theirs: &[Two]) -> Result<(), SolverError> {
        let mut theirs = theirs.to_vec();
        theirs.sort_unstable();
        if range.twos() == theirs {
            Ok(())
        } else {
            Err(SolverError::Profile(
                "its hands are not the hands of this spot".to_string(),
            ))
        }
    }

    /// The rows of `node` by hand, with the actions in the order of the tree.
    fn rows(
        decision: &Decision<'_>,
        hands: &[Two],
        node: &OracleNode,
    ) -> Result<HashMap<Two, ActionFrequencies>, SolverError> {
        /// A row of printed probabilities adds up to 1 only about.
        const TOLERANCE: f64 = 1e-6;
        let bad = |what: &str| SolverError::Profile(format!("{what} at {}", decision.history));

        let order: Vec<usize> = decision
            .labels
            .iter()
            .filter_map(|label| node.actions.iter().position(|action| action == label))
            .collect();
        if order.len() != decision.labels.len() || node.actions.len() != order.len() {
            return Err(bad("other actions"));
        }
        if node.strategy.len() != hands.len() {
            return Err(bad("a row is missing, or there is one too many,"));
        }
        hands
            .iter()
            .zip(&node.strategy)
            .map(|(hand, row)| {
                let sum: f64 = row.iter().sum();
                if row.len() != order.len()
                    || row.iter().any(|prob| !prob.is_finite() || *prob < 0.0)
                    || (sum - 1.0).abs() > TOLERANCE
                {
                    return Err(bad("a row is not a distribution"));
                }
                let freqs = order.iter().map(|position| row[*position]).collect();
                Ok((*hand, ActionFrequencies::from_normalized(freqs)))
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__gto__oracle_tests {
    use super::*;
    use crate::analysis::gto::subgame::Subgame;

    struct Fixture;

    impl Fixture {
        fn dump() -> OracleProfile {
            OracleProfile::from_json_str(include_str!(
                "../../../tests/fixtures/oracle/river/2_polarised.dump.json"
            ))
            .unwrap()
        }

        fn config() -> (
            crate::analysis::gto::solver_config::SolverConfig,
            WeightedHands,
            WeightedHands,
        ) {
            Subgame::from_json_str(include_str!(
                "../../../tests/fixtures/oracle/river/2_polarised.subgame.json"
            ))
            .unwrap()
            .to_solver_config()
            .unwrap()
        }

        fn solver() -> Solver {
            let (config, oop, ip) = Self::config();
            let mut solver = Solver::new_weighted(config.with_max_iterations(50), oop, ip).unwrap();
            solver.solve();
            solver
        }

        fn refusal(change: impl Fn(&mut OracleProfile)) -> String {
            let mut dump = Self::dump();
            change(&mut dump);
            match Self::solver().import_profile(&dump) {
                Err(SolverError::Profile(reason)) => reason,
                other => panic!("expected a refusal, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_dump_round_trips() {
        let dump = Fixture::dump();
        let again = OracleProfile::from_json_str(&dump.to_json_string().unwrap()).unwrap();
        assert_eq!(dump, again);
    }

    #[test]
    fn compare_scores_the_strategy_it_is_given() {
        let solver = Fixture::solver();
        let dump = Fixture::dump();
        let own = solver.compare(&solver.equilibrium(), &dump, 0.25).unwrap();
        assert_eq!(own, solver.agreement(&dump, 0.25).unwrap());
        let theirs = solver.import_profile(&dump).unwrap();
        let same = solver.compare(&theirs, &dump, 0.25).unwrap();
        assert_eq!(same.value_ours.to_bits(), same.value_theirs.to_bits());
        assert_eq!(same.max_strategy_difference.to_bits(), 0.0_f64.to_bits());
        let empty = StrategyProfile::from_map(HashMap::new());
        assert!(matches!(
            solver.compare(&empty, &dump, 0.25),
            Err(SolverError::Profile(_))
        ));
    }

    #[test]
    fn export_names_every_decision() {
        let profile = Fixture::solver().export_profile().unwrap();
        let keys = |player: usize| profile.players[player].profile.keys().cloned().collect::<Vec<_>>();
        assert_eq!(keys(0), ["c/b200", "root"]);
        assert_eq!(keys(1), ["b200", "c"]);
        assert_eq!(profile.players[0].profile["root"].actions, ["c", "b200"]);
        assert_eq!(profile.players[1].profile["b200"].actions, ["f", "c"]);
        for player in &profile.players {
            for node in player.profile.values() {
                assert_eq!(node.strategy.len(), player.hands.len());
                for row in &node.strategy {
                    assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn export_labels_an_all_in_by_its_chips() {
        let (mut config, oop, ip) = Fixture::config();
        config.bet_sizings.all_in = true;
        let solver = Solver::new_weighted(config, oop, ip).unwrap();
        let profile = solver.export_profile().unwrap();
        assert_eq!(profile.players[0].profile["root"].actions, ["c", "b200", "b1000"]);
    }

    /// The names that `poker_solver` prints for this spot.
    #[test]
    fn export_labels_a_raise_by_its_chips_over_the_call() {
        let (mut config, oop, ip) = Fixture::config();
        config.bet_sizings.all_in = true;
        config.bet_sizings.max_raises = 2;
        let solver = Solver::new_weighted(config, oop, ip).unwrap();
        let profile = solver.export_profile().unwrap();
        assert_eq!(profile.players[1].profile["b200"].actions, ["f", "c", "r600", "r800"]);
        assert_eq!(profile.players[1].profile["b1000"].actions, ["f", "c"]);
        assert_eq!(profile.players[0].profile["b200/r600"].actions, ["f", "c"]);
        assert!(solver.import_profile(&profile).is_ok());
    }

    #[test]
    fn export_then_import_is_identity() {
        let solver = Fixture::solver();
        let imported = solver.import_profile(&solver.export_profile().unwrap()).unwrap();
        let equilibrium = solver.equilibrium();
        assert_eq!(imported.len(), equilibrium.len());
        for decision in solver.decisions().unwrap() {
            assert_eq!(imported.get_map(decision.id), equilibrium.get_map(decision.id));
        }
    }

    /// The dump has call before fold; the tree has fold before call.
    #[test]
    fn import_matches_actions_by_name() {
        let solver = Fixture::solver();
        let dump = Fixture::dump();
        assert_eq!(dump.players[1].profile["b200"].actions, ["c", "f"]);
        let imported = solver.import_profile(&dump).unwrap();
        let facing = solver
            .decisions()
            .unwrap()
            .into_iter()
            .find(|decision| decision.history == "b200")
            .unwrap();
        assert_eq!(facing.labels, ["f", "c"]);
        for (hand, row) in dump.players[1]
            .hands
            .iter()
            .zip(&dump.players[1].profile["b200"].strategy)
        {
            assert_eq!(imported.get(facing.id, hand).unwrap().as_slice(), [row[1], row[0]]);
        }
    }

    #[test]
    fn import_does_not_care_about_the_order_of_hands() {
        let solver = Fixture::solver();
        let mut dump = Fixture::dump();
        let before = solver.score(&solver.import_profile(&dump).unwrap()).unwrap();
        for player in &mut dump.players {
            player.hands.reverse();
            for node in player.profile.values_mut() {
                node.strategy.reverse();
            }
        }
        let after = solver.score(&solver.import_profile(&dump).unwrap()).unwrap();
        assert_eq!(before, after);
    }

    #[test]
    fn a_missing_key_is_an_error() {
        let reason = Fixture::refusal(|dump| {
            dump.players[1].profile.remove("c");
        });
        assert_eq!(reason, "no strategy at c");
    }

    #[test]
    fn an_extra_key_is_an_error() {
        let reason = Fixture::refusal(|dump| {
            let node = dump.players[0].profile["root"].clone();
            dump.players[0].profile.insert("c/b999".to_string(), node);
        });
        assert!(reason.contains("5 decisions"), "{reason}");
    }

    #[test]
    fn a_label_that_does_not_match_is_an_error() {
        let rename = |dump: &mut OracleProfile| {
            dump.players[0].profile.get_mut("root").unwrap().actions[1] = "b201".to_string();
        };
        assert_eq!(Fixture::refusal(rename), "other actions at root");
        let repeat = |dump: &mut OracleProfile| {
            dump.players[0]
                .profile
                .get_mut("root")
                .unwrap()
                .actions
                .push("c".to_string());
        };
        assert_eq!(Fixture::refusal(repeat), "other actions at root");
    }

    #[test]
    fn other_hands_are_an_error() {
        let reason = Fixture::refusal(|dump| {
            dump.players[1].hands.pop();
        });
        assert!(reason.contains("hands"), "{reason}");
    }

    #[test]
    fn a_bad_row_is_an_error() {
        for row in [vec![0.5, 0.4], vec![1.5, -0.5], vec![1.0], vec![f64::NAN, 1.0]] {
            let reason = Fixture::refusal(|dump| {
                dump.players[0].profile.get_mut("root").unwrap().strategy[0] = row.clone();
            });
            assert_eq!(reason, "a row is not a distribution at root", "{row:?}");
        }
        let reason = Fixture::refusal(|dump| {
            dump.players[0].profile.get_mut("root").unwrap().strategy.pop();
        });
        assert!(reason.contains("a row is missing"), "{reason}");
    }

    #[test]
    fn a_turn_tree_is_an_error() {
        let (config, _, _) = Fixture::config();
        let solver = Solver::new_turn(config);
        assert!(matches!(solver.export_profile(), Err(SolverError::Profile(_))));
        assert!(matches!(
            solver.import_profile(&Fixture::dump()),
            Err(SolverError::Profile(_))
        ));
    }

    #[test]
    fn agreement_reports_both_sides() {
        let solver = Fixture::solver();
        let agreement = solver.agreement(&Fixture::dump(), 7.0).unwrap();
        let ours = solver.score(&solver.equilibrium()).unwrap();
        assert_eq!(agreement.value_ours, ours.value);
        assert_eq!(agreement.exploitability_ours, ours.exploitability);
        assert_eq!(agreement.exploitability_theirs_reported, 7.0);
        assert!((agreement.value_theirs - 50.0).abs() < 0.5, "{agreement:?}");
        assert!(agreement.max_strategy_difference > 0.0);
    }
}
