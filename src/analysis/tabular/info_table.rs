//! One row of regrets and strategy sums per information set.

use std::collections::BTreeMap;

use crate::PKError;
use crate::games::extensive::TabularProfile;

/// Accumulated regret and strategy sum for one information set.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - both rows have one entry per legal action
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::info_table::InfoNode;
///
/// let node = InfoNode::new(2);
/// assert_eq!(node.current_strategy(), [0.5, 0.5]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct InfoNode {
    pub(super) regret: Vec<f64>,
    pub(super) strategy_sum: Vec<f64>,
}

impl InfoNode {
    /// An empty row for `actions` legal actions.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoNode;
    ///
    /// assert_eq!(InfoNode::new(3).regret(), [0.0, 0.0, 0.0]);
    /// ```
    #[must_use]
    pub fn new(actions: usize) -> Self {
        InfoNode {
            regret: vec![0.0; actions],
            strategy_sum: vec![0.0; actions],
        }
    }

    /// Accumulated regret, one entry per action.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoNode;
    ///
    /// assert_eq!(InfoNode::new(1).regret(), [0.0]);
    /// ```
    #[must_use]
    pub fn regret(&self) -> &[f64] {
        &self.regret
    }

    /// Accumulated strategy, one entry per action. Not normalised.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoNode;
    ///
    /// assert_eq!(InfoNode::new(1).strategy_sum(), [0.0]);
    /// ```
    #[must_use]
    pub fn strategy_sum(&self) -> &[f64] {
        &self.strategy_sum
    }

    /// Regret matching: play each action in proportion to its positive regret.
    /// If there is none, play uniformly.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoNode;
    ///
    /// assert_eq!(InfoNode::new(4).current_strategy(), [0.25; 4]);
    /// ```
    #[must_use]
    pub fn current_strategy(&self) -> Vec<f64> {
        Self::normalise(self.regret.iter().map(|value| value.max(0.0)).collect())
    }

    /// The strategy sum, normalised. Uniform if the row was never reached.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoNode;
    ///
    /// assert_eq!(InfoNode::new(2).average_strategy(), [0.5, 0.5]);
    /// ```
    #[must_use]
    pub fn average_strategy(&self) -> Vec<f64> {
        Self::normalise(self.strategy_sum.clone())
    }

    fn normalise(mut weights: Vec<f64>) -> Vec<f64> {
        let total: f64 = weights.iter().sum();
        if total > 0.0 {
            for weight in &mut weights {
                *weight /= total;
            }
        } else {
            // A game has a handful of actions, so the cast is exact.
            #[allow(clippy::cast_precision_loss)]
            let uniform = 1.0 / weights.len() as f64;
            weights.fill(uniform);
        }
        weights
    }
}

/// One [`InfoNode`] per information set, in a fixed order.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - an info set always has the same player and the same number of actions
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
/// use pkcore::games::kuhn::KuhnGame;
///
/// let solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
/// assert_eq!(solver.table().len(), 12);
/// ```
#[derive(Clone, Debug)]
pub struct InfoTable<I: Ord> {
    index: BTreeMap<I, usize>,
    pub(super) nodes: Vec<InfoNode>,
    owners: Vec<usize>,
}

impl<I: Ord> Default for InfoTable<I> {
    fn default() -> Self {
        InfoTable {
            index: BTreeMap::new(),
            nodes: vec![],
            owners: vec![],
        }
    }
}

impl<I: Ord + Clone> InfoTable<I> {
    /// The position of `info_set` in [`nodes`](Self::nodes). Adds it if it is new.
    pub(super) fn enter(&mut self, info_set: I, player: usize, actions: usize) -> Result<usize, PKError> {
        if actions == 0 {
            return Err(PKError::InvalidAction);
        }
        let next = self.nodes.len();
        let position = *self.index.entry(info_set).or_insert(next);
        if position == next {
            self.nodes.push(InfoNode::new(actions));
            self.owners.push(player);
        }
        if self.owners[position] != player {
            return Err(PKError::Misaligned);
        }
        if self.nodes[position].regret.len() != actions {
            return Err(PKError::InvalidLength);
        }
        Ok(position)
    }

    /// The rows of the players that `chosen` marks.
    pub(super) fn owned_by(&mut self, chosen: [bool; 2]) -> impl Iterator<Item = &mut InfoNode> {
        self.nodes
            .iter_mut()
            .zip(&self.owners)
            .filter(move |(_, owner)| chosen[**owner])
            .map(|(node, _)| node)
    }

    /// The positions of the players that `chosen` marks.
    pub(super) fn positions_of(&self, chosen: [bool; 2]) -> impl Iterator<Item = usize> {
        self.owners
            .iter()
            .enumerate()
            .filter(move |(_, owner)| chosen[**owner])
            .map(|(position, _)| position)
    }

    /// The row for `info_set`, or `None` if the game has no such info set.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::{KuhnCard, KuhnGame, KuhnHistory, KuhnInfoSet};
    ///
    /// let solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// let jack = KuhnInfoSet::new(KuhnCard::Jack, KuhnHistory::new());
    /// assert_eq!(solver.table().node(&jack).unwrap().regret(), [0.0, 0.0]);
    /// ```
    #[must_use]
    pub fn node(&self, info_set: &I) -> Option<&InfoNode> {
        self.nodes.get(*self.index.get(info_set)?)
    }

    /// Every row, in the order the tree walk first meets them.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// assert!(solver.table().nodes().iter().all(|node| node.regret().len() == 2));
    /// ```
    #[must_use]
    pub fn nodes(&self) -> &[InfoNode] {
        &self.nodes
    }

    /// The average strategy at every info set.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::games::extensive::TabularProfile;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// assert_eq!(solver.table().average_profile(), TabularProfile::uniform(&KuhnGame).unwrap());
    /// ```
    #[must_use]
    pub fn average_profile(&self) -> TabularProfile<I> {
        TabularProfile::from_valid_rows(
            self.index
                .iter()
                .map(|(info_set, position)| (info_set.clone(), self.nodes[*position].average_strategy())),
        )
    }

    /// The number of info sets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoTable;
    ///
    /// assert_eq!(InfoTable::<u8>::default().len(), 0);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// `true` if there are no info sets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::info_table::InfoTable;
    ///
    /// assert!(InfoTable::<u8>::default().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__info_table_tests {
    use super::*;

    #[test]
    fn regret_matching_is_uniform_without_positive_regret() {
        let mut node = InfoNode::new(4);
        assert_eq!(node.current_strategy(), [0.25; 4]);
        node.regret = vec![-1.0, 0.0, -3.0, 0.0];
        assert_eq!(node.current_strategy(), [0.25; 4]);
    }

    #[test]
    fn regret_matching_is_proportional() {
        let mut node = InfoNode::new(3);
        node.regret = vec![3.0, -5.0, 1.0];
        assert_eq!(node.current_strategy(), [0.75, 0.0, 0.25]);
    }

    #[test]
    fn average_strategy_normalises_the_sum() {
        let mut node = InfoNode::new(2);
        assert_eq!(node.average_strategy(), [0.5, 0.5]);
        node.strategy_sum = vec![1.0, 3.0];
        assert_eq!(node.average_strategy(), [0.25, 0.75]);
        assert_eq!(node.strategy_sum(), [1.0, 3.0]);
        assert_eq!(node.regret(), [0.0, 0.0]);
    }

    #[test]
    fn table_finds_a_node_by_info_set() {
        let mut table = InfoTable::default();
        assert!(table.is_empty());
        assert_eq!(table.enter("b", 0, 2), Ok(0));
        assert_eq!(table.enter("a", 1, 3), Ok(1));
        assert_eq!(table.enter("b", 0, 2), Ok(0));
        assert_eq!(table.len(), 2);
        assert_eq!(table.node(&"a").map(|node| node.regret().len()), Some(3));
        assert!(table.node(&"c").is_none());
    }

    #[test]
    fn table_rejects_an_info_set_that_changes() {
        let mut table = InfoTable::default();
        table.enter("a", 0, 2).unwrap();
        assert_eq!(table.enter("a", 0, 3), Err(PKError::InvalidLength));
        assert_eq!(table.enter("a", 1, 2), Err(PKError::Misaligned));
        assert_eq!(table.enter("b", 0, 0), Err(PKError::InvalidAction));
    }

    #[test]
    fn average_profile_has_one_distribution_per_info_set() {
        let mut table = InfoTable::default();
        table.enter("a", 0, 2).unwrap();
        table.enter("b", 1, 3).unwrap();
        table.nodes[1].strategy_sum = vec![2.0, 1.0, 1.0];
        let profile = table.average_profile();
        assert_eq!(profile.get(&"a"), Some([0.5, 0.5].as_slice()));
        assert_eq!(profile.get(&"b"), Some([0.5, 0.25, 0.25].as_slice()));
    }
}
