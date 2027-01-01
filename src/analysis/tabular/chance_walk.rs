//! The walk that [`ChanceSampling`](super::chance_sampling::ChanceSampling) and
//! [`PublicChanceSampling`](super::public_chance_sampling::PublicChanceSampling)
//! share. They differ only in what they draw at a deal.

use rand::SeedableRng;
use rand::rngs::SmallRng;

use crate::PKError;
use crate::analysis::tabular::info_table::{InfoNode, InfoTable};
use crate::analysis::tabular::picks::Picks;
use crate::analysis::tabular::trace::{Footprint, WalkTrace};
use crate::analysis::tabular::tree::{GameTree, TreeNode};
use crate::games::extensive::ExtensiveGame;

/// What one walk draws.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Draw {
    /// One branch of every deal.
    EveryDeal,
    /// One outcome of every public deal, and all private cards.
    PublicDeals,
}

/// A solver that draws some deals, and walks every action of both players.
#[derive(Clone, Debug)]
pub(super) struct ChanceSampler<G: ExtensiveGame> {
    pub(super) game: G,
    draw: Draw,
    rng: SmallRng,
    tree: GameTree,
    pub(super) table: InfoTable<G::InfoSet>,
    pub(super) iteration: u64,
    pub(super) states_visited: u64,
    pub(super) public_states_visited: u64,
}

impl<G: ExtensiveGame> ChanceSampler<G> {
    pub(super) fn new(game: G, seed: u64, draw: Draw) -> Result<Self, PKError> {
        let mut table = InfoTable::default();
        let tree = GameTree::build(&game, &mut table)?;
        Ok(ChanceSampler {
            game,
            draw,
            rng: SmallRng::seed_from_u64(seed),
            tree,
            table,
            iteration: 0,
            states_visited: 0,
            public_states_visited: 0,
        })
    }

    /// One walk for each player. Reports them if `traced`.
    pub(super) fn iterate(&mut self, traced: bool) -> Vec<WalkTrace> {
        self.iteration += 1;
        let mut walks = vec![];
        for updating in [0, 1] {
            let footprint = traced.then(Footprint::default);
            let walk = ChanceWalk::run(
                &self.tree,
                &mut self.table.nodes,
                &mut self.rng,
                self.draw,
                updating,
                footprint,
            );
            self.states_visited += walk.states;
            self.public_states_visited += walk.public_states;
            walks.extend(
                walk.footprint
                    .map(|footprint| footprint.report(&self.tree, Some(updating), walk.states, walk.public_states)),
            );
        }
        walks
    }
}

/// What a walk leaves behind, beside its updates.
struct Walked {
    states: u64,
    public_states: u64,
    footprint: Option<Footprint>,
}

/// One walk, for one player.
struct ChanceWalk<'a, P: Picks> {
    tree: &'a GameTree,
    table: &'a mut [InfoNode],
    picks: &'a mut P,
    draw: Draw,
    updating: usize,
    /// Every strategy, read before the walk. Empty if the walk reads each one
    /// when it gets there.
    strategies: Vec<Vec<f64>>,
    /// What this walk drew for each deal it has met. A short list.
    drawn: Vec<(usize, usize)>,
    /// Regret changes, kept back so that no state of this walk sees them.
    changes: Vec<(usize, Vec<f64>)>,
    /// Which public states the walk has entered. Empty if it enters each once.
    seen: Vec<bool>,
    states: u64,
    public_states: u64,
    footprint: Option<Footprint>,
}

impl<'a, P: Picks> ChanceWalk<'a, P> {
    fn run(
        tree: &'a GameTree,
        table: &'a mut [InfoNode],
        picks: &'a mut P,
        draw: Draw,
        updating: usize,
        footprint: Option<Footprint>,
    ) -> Walked {
        let (strategies, seen) = match draw {
            // One deal meets few information sets, so reading them all costs more
            // than the walk. It also enters a public state through one state only.
            Draw::EveryDeal => (vec![], vec![]),
            Draw::PublicDeals => (
                table.iter().map(InfoNode::current_strategy).collect(),
                vec![false; tree.public_states],
            ),
        };
        let mut walk = ChanceWalk {
            tree,
            table,
            picks,
            draw,
            updating,
            strategies,
            drawn: vec![],
            changes: vec![],
            seen,
            states: 0,
            public_states: 0,
            footprint,
        };
        walk.visit(tree.root, [1.0, 1.0], 1.0);
        for (info, change) in walk.changes {
            for (regret, more) in walk.table[info].regret.iter_mut().zip(change) {
                *regret += more;
            }
        }
        Walked {
            states: walk.states,
            public_states: walk.public_states,
            footprint: walk.footprint,
        }
    }

    /// The value of `position` to player 0. `reach` is each player's own
    /// probability of getting there. `chance` is the weight of the deals: their
    /// odds, over the odds that this walk drew them.
    fn visit(&mut self, position: usize, reach: [f64; 2], chance: f64) -> f64 {
        self.enter(position);
        let tree = self.tree;
        match &tree.nodes[position] {
            TreeNode::Terminal(value) => {
                if let Some(footprint) = &mut self.footprint {
                    footprint.ends.push(position);
                }
                *value
            }
            TreeNode::Chance { children, draw, shown } => match (self.draw, shown) {
                // The odds of the draw cancel the odds of the deal.
                (Draw::EveryDeal, _) => {
                    let branch = self.drawn(*draw, children.iter().map(|(_, prob)| *prob));
                    self.visit(children[branch].0, reach, chance)
                }
                (Draw::PublicDeals, None) => children
                    .iter()
                    .map(|(child, prob)| prob * self.visit(*child, reach, chance * prob))
                    .sum(),
                (Draw::PublicDeals, Some(shown)) => {
                    let odds = &tree.public_deals[shown.deal];
                    let drawn = self.drawn(shown.deal, odds.iter().copied());
                    // Every branch that shows it. Two cards can show one rank.
                    children
                        .iter()
                        .zip(&shown.outcomes)
                        .filter(|(_, outcome)| **outcome == drawn)
                        .map(|((child, prob), _)| {
                            let weight = prob / odds[drawn];
                            weight * self.visit(*child, reach, chance * weight)
                        })
                        .sum()
                }
            },
            TreeNode::Decision { player, info, children } => {
                let strategy = self
                    .strategies
                    .get(*info)
                    .cloned()
                    .unwrap_or_else(|| self.table[*info].current_strategy());
                let mut values = Vec::with_capacity(children.len());
                let mut node_value = 0.0;
                for (child, prob) in children.iter().zip(&strategy) {
                    let mut child_reach = reach;
                    child_reach[*player] *= prob;
                    let value = self.visit(*child, child_reach, chance);
                    node_value += prob * value;
                    values.push(value);
                }
                if *player == self.updating {
                    let sign = if *player == 0 { 1.0 } else { -1.0 };
                    let others = sign * chance * reach[1 - player];
                    for value in &mut values {
                        *value = others * (*value - node_value);
                    }
                    self.changes.push((*info, values));
                    for (sum, prob) in self.table[*info].strategy_sum.iter_mut().zip(&strategy) {
                        *sum += reach[*player] * prob;
                    }
                    if let Some(footprint) = &mut self.footprint {
                        footprint.info_sets.insert(*info);
                    }
                }
                node_value
            }
        }
    }

    fn enter(&mut self, position: usize) {
        self.states += 1;
        let is_new = self
            .seen
            .get_mut(self.tree.public_of[position])
            .is_none_or(|seen| !std::mem::replace(seen, true));
        self.public_states += u64::from(is_new);
    }

    /// What this walk drew for `deal`. Draws it the first time.
    fn drawn(&mut self, deal: usize, odds: impl Iterator<Item = f64>) -> usize {
        if let Some((_, position)) = self.drawn.iter().find(|(known, _)| *known == deal) {
            return *position;
        }
        let position = self.picks.pick(odds);
        self.drawn.push((deal, position));
        position
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__chance_walk_tests {
    use super::*;
    use crate::analysis::tabular::picks::Script;
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;

    struct Fixture;

    impl Fixture {
        /// Some iterations in, so that the strategies are not uniform.
        fn trained<G: ExtensiveGame>(game: G, draw: Draw) -> ChanceSampler<G> {
            let mut sampler = ChanceSampler::new(game, 3, draw).unwrap();
            for _ in 0..20 {
                sampler.iterate(false);
            }
            sampler
        }

        /// Takes every draw, weights each walk by its odds, and compares the sum
        /// with one vanilla walk. Gives back the number of draws.
        fn check<G: ExtensiveGame + Clone>(game: G, draw: Draw) -> usize {
            let sampler = Self::trained(game.clone(), draw);
            let counts = [0, 1].map(|updating| {
                Script::adds_up_to_vanilla(game.clone(), &sampler.table.nodes, updating, |script, table| {
                    ChanceWalk::run(&sampler.tree, table, script, draw, updating, None);
                })
            });
            assert_eq!(counts[0], counts[1]);
            counts[0]
        }
    }

    /// Each of Kuhn's six deals comes up one time in six. Without a public deal,
    /// public chance sampling meets all six.
    #[test]
    fn every_draw_weighted_by_its_odds_averages_like_vanilla() {
        for (draw, share) in [(Draw::EveryDeal, 1.0 / 6.0), (Draw::PublicDeals, 1.0)] {
            let sampler = Fixture::trained(KuhnGame, draw);
            for updating in [0, 1] {
                Script::averages_like_vanilla(KuhnGame, &sampler.table.nodes, updating, share, |script, table| {
                    ChanceWalk::run(&sampler.tree, table, script, draw, updating, None);
                });
            }
        }
    }

    #[test]
    fn every_deal_weighted_by_its_odds_adds_up_to_vanilla() {
        assert_eq!(Fixture::check(KuhnGame, Draw::EveryDeal), 6);
        assert_eq!(Fixture::check(LeducGame::default(), Draw::EveryDeal), 30 * 4);
    }

    #[test]
    fn every_board_weighted_by_its_odds_adds_up_to_vanilla() {
        assert_eq!(Fixture::check(KuhnGame, Draw::PublicDeals), 1);
        assert_eq!(Fixture::check(LeducGame::default(), Draw::PublicDeals), 3);
    }
}
