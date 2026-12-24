//! A game laid out once as a list of nodes, so a solver does not ask the game
//! for its rules on every iteration.

use crate::PKError;
use crate::analysis::tabular::info_table::InfoTable;
use crate::games::extensive::{Distribution, ExtensiveGame, Turn};

#[derive(Clone, Debug)]
pub(super) enum TreeNode {
    /// What player 0 wins. Player 1 wins the opposite.
    Terminal(f64),
    Chance(Vec<(usize, f64)>),
    Decision {
        player: usize,
        /// Position in [`InfoTable::nodes`].
        info: usize,
        children: Vec<usize>,
    },
}

/// Every state of a game. Children come before their parent.
#[derive(Clone, Debug)]
pub(super) struct GameTree {
    pub(super) nodes: Vec<TreeNode>,
    pub(super) root: usize,
}

impl GameTree {
    /// Walks the whole game, and adds each info set to `table`.
    pub(super) fn build<G: ExtensiveGame>(game: &G, table: &mut InfoTable<G::InfoSet>) -> Result<Self, PKError> {
        let mut tree = GameTree { nodes: vec![], root: 0 };
        tree.root = tree.grow(game, table, &game.root())?;
        Ok(tree)
    }

    fn grow<G: ExtensiveGame>(
        &mut self,
        game: &G,
        table: &mut InfoTable<G::InfoSet>,
        state: &G::State,
    ) -> Result<usize, PKError> {
        let node = match game.turn(state) {
            Turn::Terminal => {
                let [first, second] = game.payoff(state)?;
                // The solvers track one value, so the game must be zero-sum.
                if (first + second).abs() > Distribution::TOLERANCE {
                    return Err(PKError::Misaligned);
                }
                TreeNode::Terminal(first)
            }
            Turn::Chance => {
                let outcomes = game.chance_outcomes(state);
                Distribution::check(outcomes.iter().map(|(_, prob)| *prob))?;
                let mut children = Vec::with_capacity(outcomes.len());
                for (child, prob) in &outcomes {
                    children.push((self.grow(game, table, child)?, *prob));
                }
                TreeNode::Chance(children)
            }
            Turn::Player(player) => {
                if player > 1 {
                    return Err(PKError::InvalidPosition);
                }
                let actions = game.legal_actions(state);
                let info = table.enter(game.info_set(state, player)?, player, actions.len())?;
                let mut children = Vec::with_capacity(actions.len());
                for action in actions {
                    children.push(self.grow(game, table, &game.apply(state, action)?)?);
                }
                TreeNode::Decision { player, info, children }
            }
        };
        self.nodes.push(node);
        Ok(self.nodes.len() - 1)
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__tree_tests {
    use super::*;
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
                TreeNode::Chance(children) => children.iter().map(|(child, _)| *child).collect(),
                TreeNode::Decision { children, .. } => children.clone(),
            };
            assert!(children.iter().all(|child| *child < position));
        }
    }

    /// A one-move game that breaks one rule of the trait.
    #[derive(Clone, Copy)]
    enum Broken {
        NotZeroSum,
        ThirdPlayer,
        NoActions,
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
                (false, _) => Turn::Player(0),
            }
        }

        fn chance_outcomes(&self, _: &bool) -> Vec<(bool, f64)> {
            vec![]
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
