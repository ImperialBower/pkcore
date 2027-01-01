//! A game laid out once as a list of nodes, so a solver does not ask the game
//! for its rules on every iteration.

use std::collections::BTreeMap;

use crate::PKError;
use crate::analysis::tabular::info_table::InfoTable;
use crate::games::extensive::{Distribution, ExtensiveGame, Turn};

#[derive(Clone, Debug)]
pub(super) enum TreeNode {
    /// What player 0 wins. Player 1 wins the opposite.
    Terminal(f64),
    Chance {
        children: Vec<(usize, f64)>,
        /// Deals with one number are the same deal after different betting, so
        /// a walk that draws one branch draws it once for all of them.
        draw: usize,
        /// `None` is a private deal.
        shown: Option<Shown>,
    },
    Decision {
        player: usize,
        /// Position in [`InfoTable::nodes`].
        info: usize,
        children: Vec<usize>,
    },
}

/// What everyone sees of a public deal.
#[derive(Clone, Debug)]
pub(super) struct Shown {
    /// Position in [`GameTree::public_deals`].
    pub(super) deal: usize,
    /// For each child, the position of its outcome in that deal.
    pub(super) outcomes: Vec<usize>,
}

/// Every state of a game. Children come before their parent.
#[derive(Clone, Debug, Default)]
pub(super) struct GameTree {
    pub(super) nodes: Vec<TreeNode>,
    pub(super) root: usize,
    /// The public state of each node: what someone who sees no private card knows.
    pub(super) public_of: Vec<usize>,
    pub(super) public_states: usize,
    /// For each public deal, the odds of each outcome to someone who sees no
    /// private card.
    pub(super) public_deals: Vec<Vec<f64>>,
    /// The parent of each node, and which branch of it the node is.
    parents: Vec<Option<(usize, usize)>>,
}

impl GameTree {
    /// Walks the whole game, and adds each info set to `table`.
    pub(super) fn build<G: ExtensiveGame>(game: &G, table: &mut InfoTable<G::InfoSet>) -> Result<Self, PKError> {
        let mut layout = Layout {
            game,
            table,
            tree: GameTree::default(),
            publics: BTreeMap::new(),
            draws: BTreeMap::new(),
            deals: BTreeMap::new(),
            keys: vec![],
        };
        let place = Place {
            public: 0,
            chance: 1.0,
            drawn: None,
            board: None,
        };
        let root = layout.grow(&game.root(), place)?;
        let mut tree = layout.tree;
        tree.root = root;
        tree.public_states = layout.publics.len() + 1;
        for odds in &mut tree.public_deals {
            let total: f64 = odds.iter().sum();
            // Exact: a deal has a handful of outcomes.
            #[allow(clippy::cast_precision_loss)]
            let even = 1.0 / odds.len() as f64;
            for odd in odds {
                // A deal that no play can reach still needs odds to draw with.
                *odd = if total > 0.0 { *odd / total } else { even };
            }
        }
        Ok(tree)
    }

    /// Every end of the game, in the order a walk meets them.
    pub(super) fn ends(&self) -> impl Iterator<Item = usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| matches!(node, TreeNode::Terminal(_)))
            .map(|(position, _)| position)
    }

    /// The branch taken at each state on the way from the root to `position`.
    pub(super) fn path(&self, position: usize) -> Vec<usize> {
        let mut path = vec![];
        let mut at = position;
        while let Some((parent, branch)) = self.parents[at] {
            path.push(branch);
            at = parent;
        }
        path.reverse();
        path
    }
}

/// How a public state follows from the one before it.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Edge {
    PrivateDeal,
    Shown(u32),
    Action(usize),
}

/// A deal, and one of its branches or outcomes.
type Dealt = (usize, usize);

/// Where the walk is, beside the state itself.
#[derive(Clone, Copy)]
struct Place {
    public: usize,
    /// The odds of every deal so far.
    chance: f64,
    /// The last deal, and its branch.
    drawn: Option<Dealt>,
    /// The last public deal, and its outcome.
    board: Option<Dealt>,
}

/// A [`GameTree`] as it grows.
struct Layout<'a, G: ExtensiveGame> {
    game: &'a G,
    table: &'a mut InfoTable<G::InfoSet>,
    tree: GameTree,
    publics: BTreeMap<(usize, Edge), usize>,
    /// A deal is known by the deals before it and its own odds.
    draws: BTreeMap<(Option<Dealt>, Vec<u64>), usize>,
    /// A public deal is known by the public outcomes before it.
    deals: BTreeMap<Option<Dealt>, usize>,
    /// For each public deal, the position of each key.
    keys: Vec<BTreeMap<u32, usize>>,
}

impl<G: ExtensiveGame> Layout<'_, G> {
    fn grow(&mut self, state: &G::State, place: Place) -> Result<usize, PKError> {
        let node = match self.game.turn(state) {
            Turn::Terminal => {
                let [first, second] = self.game.payoff(state)?;
                // The solvers track one value, so the game must be zero-sum.
                if (first + second).abs() > Distribution::TOLERANCE {
                    return Err(PKError::Misaligned);
                }
                TreeNode::Terminal(first)
            }
            Turn::Chance => self.grow_deal(state, place)?,
            Turn::Player(player) => {
                if player > 1 {
                    return Err(PKError::InvalidPosition);
                }
                let actions = self.game.legal_actions(state);
                let info = self
                    .table
                    .enter(self.game.info_set(state, player)?, player, actions.len())?;
                let mut children = Vec::with_capacity(actions.len());
                for (branch, action) in actions.into_iter().enumerate() {
                    let public = self.public(place.public, Edge::Action(branch));
                    children.push(self.grow(&self.game.apply(state, action)?, Place { public, ..place })?);
                }
                TreeNode::Decision { player, info, children }
            }
        };
        let position = self.tree.nodes.len();
        match &node {
            TreeNode::Terminal(_) => {}
            TreeNode::Chance { children, .. } => {
                for (branch, (child, _)) in children.iter().enumerate() {
                    self.tree.parents[*child] = Some((position, branch));
                }
            }
            TreeNode::Decision { children, .. } => {
                for (branch, child) in children.iter().enumerate() {
                    self.tree.parents[*child] = Some((position, branch));
                }
            }
        }
        self.tree.nodes.push(node);
        self.tree.public_of.push(place.public);
        self.tree.parents.push(None);
        Ok(position)
    }

    fn grow_deal(&mut self, state: &G::State, place: Place) -> Result<TreeNode, PKError> {
        let outcomes = self.game.chance_outcomes(state);
        Distribution::check(outcomes.iter().map(|(_, prob)| *prob))?;
        let keys = self.game.public_outcomes(state);
        if keys.as_ref().is_some_and(|keys| keys.len() != outcomes.len()) {
            return Err(PKError::Misaligned);
        }
        let next = self.draws.len();
        let odds = outcomes.iter().map(|(_, prob)| prob.to_bits()).collect();
        let draw = *self.draws.entry((place.drawn, odds)).or_insert(next);
        let shown = keys.as_ref().map(|keys| {
            let odds = outcomes.iter().map(|(_, prob)| place.chance * prob);
            self.show(place.board, keys, odds)
        });
        let mut children = Vec::with_capacity(outcomes.len());
        for (branch, (child, prob)) in outcomes.iter().enumerate() {
            let edge = keys
                .as_ref()
                .map_or(Edge::PrivateDeal, |keys| Edge::Shown(keys[branch]));
            let below = Place {
                public: self.public(place.public, edge),
                chance: place.chance * prob,
                drawn: Some((draw, branch)),
                board: shown
                    .as_ref()
                    .map_or(place.board, |shown| Some((shown.deal, shown.outcomes[branch]))),
            };
            children.push((self.grow(child, below)?, *prob));
        }
        Ok(TreeNode::Chance { children, draw, shown })
    }

    /// Adds the odds of each branch to the outcome that it shows.
    fn show(&mut self, board: Option<Dealt>, keys: &[u32], odds: impl Iterator<Item = f64>) -> Shown {
        let next = self.deals.len();
        let deal = *self.deals.entry(board).or_insert(next);
        if deal == next {
            self.keys.push(BTreeMap::new());
            self.tree.public_deals.push(vec![]);
        }
        let totals = &mut self.tree.public_deals[deal];
        let outcomes = keys
            .iter()
            .zip(odds)
            .map(|(key, odd)| {
                let outcome = *self.keys[deal].entry(*key).or_insert(totals.len());
                if outcome == totals.len() {
                    totals.push(0.0);
                }
                totals[outcome] += odd;
                outcome
            })
            .collect();
        Shown { deal, outcomes }
    }

    fn public(&mut self, from: usize, edge: Edge) -> usize {
        // The root is 0.
        let next = self.publics.len() + 1;
        *self.publics.entry((from, edge)).or_insert(next)
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__tree_tests {
    use super::*;
    use crate::games::extensive::GamePath;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    #[test]
    fn tree_holds_every_state_of_the_game() {
        let mut table = InfoTable::default();
        let kuhn = GameTree::build(&KuhnGame, &mut table).unwrap();
        assert_eq!((kuhn.nodes.len(), table.len()), (55, 12));

        let mut table = InfoTable::default();
        let leduc = GameTree::build(&LeducGame::default(), &mut table).unwrap();
        assert_eq!((leduc.nodes.len(), table.len()), (151 + 3_780 + 5_520, 288));
    }

    #[test]
    fn children_come_before_their_parent() {
        let tree = GameTree::build(&KuhnGame, &mut InfoTable::default()).unwrap();
        assert_eq!(tree.root, tree.nodes.len() - 1);
        for (position, node) in tree.nodes.iter().enumerate() {
            let children: Vec<usize> = match node {
                TreeNode::Terminal(_) => vec![],
                TreeNode::Chance { children, .. } => children.iter().map(|(child, _)| *child).collect(),
                TreeNode::Decision { children, .. } => children.clone(),
            };
            assert!(children.iter().all(|child| *child < position));
        }
    }

    #[test]
    fn kuhn_has_10_public_states() {
        let tree = GameTree::build(&KuhnGame, &mut InfoTable::default()).unwrap();
        assert_eq!(tree.public_states, 10);
        assert!(tree.public_deals.is_empty());
    }

    #[test]
    fn leduc_has_241_public_states() {
        let tree = GameTree::build(&LeducGame::default(), &mut InfoTable::default()).unwrap();
        assert_eq!(tree.public_states, 241);
        assert_eq!(tree.public_of.iter().max(), Some(&240));
        assert_eq!(tree.public_of.len(), tree.nodes.len());
    }

    /// One deal, whatever the betting before it was.
    #[test]
    fn each_public_rank_of_leduc_has_odds_one_third() {
        let tree = GameTree::build(&LeducGame::default(), &mut InfoTable::default()).unwrap();
        assert_eq!(tree.public_deals.len(), 1);
        assert_eq!(tree.public_deals[0].len(), 3);
        for odds in &tree.public_deals[0] {
            assert!((odds - 1.0 / 3.0).abs() < 1e-12, "{odds}");
        }
    }

    #[test]
    fn a_path_leads_to_its_node() {
        let game = LeducGame::default();
        let tree = GameTree::build(&game, &mut InfoTable::default()).unwrap();
        assert!(tree.path(tree.root).is_empty());
        for (position, node) in tree.nodes.iter().enumerate() {
            let state = GamePath::state(&game, &tree.path(position)).unwrap();
            match node {
                TreeNode::Terminal(value) => assert_eq!(game.payoff(&state).unwrap()[0].to_bits(), value.to_bits()),
                TreeNode::Chance { .. } => assert_eq!(game.turn(&state), Turn::Chance),
                TreeNode::Decision { player, .. } => assert_eq!(game.turn(&state), Turn::Player(*player)),
            }
        }
    }

    /// A one-move game that breaks one rule of the trait.
    #[derive(Clone, Copy)]
    enum Broken {
        NotZeroSum,
        ThirdPlayer,
        NoActions,
        /// One outcome, two keys.
        TooManyKeys,
    }

    impl ExtensiveGame for Broken {
        type State = bool;
        type Action = ();
        type InfoSet = ();

        fn root(&self) -> bool {
            false
        }

        fn turn(&self, over: &bool) -> Turn {
            match (over, self) {
                (true, _) => Turn::Terminal,
                (false, Broken::ThirdPlayer) => Turn::Player(2),
                (false, Broken::TooManyKeys) => Turn::Chance,
                (false, _) => Turn::Player(0),
            }
        }

        fn chance_outcomes(&self, _: &bool) -> Vec<(bool, f64)> {
            vec![(true, 1.0)]
        }

        fn public_outcomes(&self, _: &bool) -> Option<Vec<u32>> {
            Some(vec![0, 1])
        }

        fn legal_actions(&self, _: &bool) -> Vec<()> {
            match self {
                Broken::NoActions => vec![],
                _ => vec![()],
            }
        }

        fn apply(&self, _: &bool, _: ()) -> Result<bool, PKError> {
            Ok(true)
        }

        fn info_set(&self, _: &bool, _: usize) -> Result<(), PKError> {
            Ok(())
        }

        fn payoff(&self, _: &bool) -> Result<[f64; 2], PKError> {
            Ok([1.0, 1.0])
        }
    }

    #[test]
    fn a_wrong_number_of_keys_is_an_error() {
        let result = GameTree::build(&Broken::TooManyKeys, &mut InfoTable::default());
        assert_eq!(result.err(), Some(PKError::Misaligned));
    }

    #[test]
    fn a_broken_game_is_an_error() {
        for (game, error) in [
            (Broken::NotZeroSum, PKError::Misaligned),
            (Broken::ThirdPlayer, PKError::InvalidPosition),
            (Broken::NoActions, PKError::InvalidAction),
        ] {
            assert_eq!(GameTree::build(&game, &mut InfoTable::default()).err(), Some(error));
        }
    }
}
