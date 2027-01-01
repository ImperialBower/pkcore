//! What one iteration of a solver entered, so that a page can draw it.

use std::collections::BTreeSet;

use crate::PKError;
use crate::analysis::tabular::TabularSolver;
use crate::analysis::tabular::tree::GameTree;
use crate::games::extensive::ExtensiveGame;

/// What one walk entered.
///
/// # Domain
///
/// - **Role:** read model
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::outcome_sampling::OutcomeSampling;
/// use pkcore::analysis::tabular::trace::Traced;
/// use pkcore::games::extensive::{ExtensiveGame, GamePath, Turn};
/// use pkcore::games::kuhn::KuhnGame;
///
/// let mut solver = OutcomeSampling::new(KuhnGame, 7, 0.6).unwrap();
/// let walks = solver.trace_iteration().unwrap();
/// let end = GamePath::state(&KuhnGame, &walks[0].ends[0]).unwrap();
/// assert_eq!(KuhnGame.turn(&end), Turn::Terminal);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WalkTrace {
    /// The player whose regrets the walk updated. `None` if it updated both.
    pub updating: Option<usize>,
    /// How many states the walk entered.
    pub states: u64,
    /// How many public states the walk entered, each counted once.
    pub public_states: u64,
    /// How many information sets got a regret update, each counted once. An
    /// update can be 0.
    pub info_sets_updated: u64,
    /// Every end the walk reached, as a path for
    /// [`GamePath::state`](crate::games::extensive::GamePath::state).
    pub ends: Vec<Vec<usize>>,
}

/// A solver that can say what an iteration entered.
///
/// # Domain
///
/// - **Role:** specification
/// - **Invariants:**
///   - a traced iteration leaves the same bits as `run(1)`
///
/// # Examples
///
/// ```
/// use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
/// use pkcore::analysis::tabular::trace::Traced;
/// use pkcore::games::leduc::LeducGame;
///
/// let mut solver = ChanceSampling::new(LeducGame::default(), 7).unwrap();
/// let walks = solver.trace_iteration().unwrap();
/// assert_eq!((walks.len(), walks[0].states, walks[0].info_sets_updated), (2, 91, 18));
/// ```
pub trait Traced<G: ExtensiveGame>: TabularSolver<G> {
    /// Does one iteration, exactly as `run(1)` does, and reports each walk.
    ///
    /// # Errors
    ///
    /// Passes on any error from the game.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::tabular::TabularSolver;
    /// use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig};
    /// use pkcore::analysis::tabular::trace::Traced;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let mut solver = Cfr::new(KuhnGame, CfrConfig::default()).unwrap();
    /// let walks = solver.trace_iteration().unwrap();
    /// // Six deals, and five ways to play each one.
    /// assert_eq!((walks.len(), walks[0].ends.len()), (1, 30));
    /// assert_eq!(solver.iteration(), 1);
    /// ```
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError>;
}

/// Tree positions that a traced walk writes down as it goes.
#[derive(Clone, Debug, Default)]
pub(super) struct Footprint {
    pub(super) ends: Vec<usize>,
    pub(super) info_sets: BTreeSet<usize>,
}

impl Footprint {
    pub(super) fn report(self, tree: &GameTree, updating: Option<usize>, states: u64, public_states: u64) -> WalkTrace {
        WalkTrace {
            updating,
            states,
            public_states,
            info_sets_updated: self.info_sets.len() as u64,
            ends: self.ends.into_iter().map(|end| tree.path(end)).collect(),
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__trace_tests {
    use super::*;
    use crate::analysis::gto::solver_config::CfrVariant;
    use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
    use crate::analysis::tabular::chance_sampling::ChanceSampling;
    use crate::analysis::tabular::external_sampling::ExternalSampling;
    use crate::analysis::tabular::outcome_sampling::OutcomeSampling;
    use crate::analysis::tabular::public_chance_sampling::PublicChanceSampling;
    use crate::games::extensive::{GamePath, Turn};
    use crate::games::leduc::LeducGame;

    /// What the ends of one walk have in common.
    struct Reached {
        ends: usize,
        deals: BTreeSet<usize>,
        boards: BTreeSet<String>,
    }

    struct Fixture;

    impl Fixture {
        fn vanilla() -> Cfr<LeducGame> {
            let config = CfrConfig {
                variant: CfrVariant::Vanilla,
                order: UpdateOrder::Alternating,
            };
            Cfr::new(LeducGame::default(), config).unwrap()
        }

        /// Runs `plain` and traces `traced`. They must stay equal to the bit.
        /// Gives back the last iteration.
        fn trace<S: Traced<LeducGame>>(mut plain: S, mut traced: S) -> Vec<WalkTrace> {
            let mut walks = vec![];
            let mut states = 0;
            for _ in 0..30 {
                plain.run(1).unwrap();
                walks = traced.trace_iteration().unwrap();
                states += walks.iter().map(|walk| walk.states).sum::<u64>();
            }
            assert_eq!(Self::bits(&plain), Self::bits(&traced));
            assert_eq!((plain.iteration(), traced.iteration()), (30, 30));
            assert_eq!((plain.states_visited(), traced.states_visited()), (states, states));
            assert_eq!(plain.public_states_visited(), traced.public_states_visited());
            assert_eq!([walks[0].updating, walks[1].updating], [Some(0), Some(1)]);
            walks
        }

        fn bits<S: TabularSolver<LeducGame>>(solver: &S) -> Vec<u64> {
            solver
                .average_profile()
                .iter()
                .flat_map(|(_, probs)| probs.iter().map(|prob| prob.to_bits()).collect::<Vec<_>>())
                .collect()
        }

        /// Plays each end through the game's own rules.
        fn reached(walk: &WalkTrace) -> Reached {
            let game = LeducGame::default();
            let mut reached = Reached {
                ends: walk.ends.iter().collect::<BTreeSet<_>>().len(),
                deals: BTreeSet::new(),
                boards: BTreeSet::new(),
            };
            assert_eq!(reached.ends, walk.ends.len(), "no end twice");
            for end in &walk.ends {
                let state = GamePath::state(&game, end).unwrap();
                assert_eq!(game.turn(&state), Turn::Terminal);
                reached.deals.insert(end[0]);
                reached.boards.extend(state.public().map(|rank| rank.to_string()));
            }
            reached
        }
    }

    #[test]
    fn the_ends_of_one_walk__vanilla() {
        for walk in Fixture::trace(Fixture::vanilla(), Fixture::vanilla()) {
            let reached = Fixture::reached(&walk);
            assert_eq!(
                (reached.ends, reached.deals.len(), reached.boards.len()),
                (5_520, 30, 3)
            );
            assert_eq!(
                (walk.states, walk.public_states, walk.info_sets_updated),
                (9_451, 241, 144)
            );
        }
    }

    #[test]
    fn the_ends_of_one_walk__public_chance_sampling() {
        let solver = || PublicChanceSampling::new(LeducGame::default(), 7).unwrap();
        for walk in Fixture::trace(solver(), solver()) {
            let reached = Fixture::reached(&walk);
            assert_eq!((reached.deals.len(), reached.boards.len()), (30, 1));
            assert_eq!(
                (walk.states, walk.public_states, walk.info_sets_updated),
                (3_451, 91, 54)
            );
        }
    }

    #[test]
    fn the_ends_of_one_walk__chance_sampling() {
        let solver = || ChanceSampling::new(LeducGame::default(), 7).unwrap();
        for walk in Fixture::trace(solver(), solver()) {
            let reached = Fixture::reached(&walk);
            assert_eq!((reached.deals.len(), reached.boards.len()), (1, 1));
            assert_eq!((walk.states, walk.public_states, walk.info_sets_updated), (91, 91, 18));
        }
    }

    #[test]
    fn the_ends_of_one_walk__external_sampling() {
        let solver = || ExternalSampling::new(LeducGame::default(), 7, false).unwrap();
        for walk in Fixture::trace(solver(), solver()) {
            let reached = Fixture::reached(&walk);
            assert_eq!(reached.deals.len(), 1);
            assert!(reached.ends > 1 && walk.states < 91, "{walk:?}");
            assert_eq!(walk.public_states, walk.states);
        }
    }

    #[test]
    fn the_ends_of_one_walk__outcome_sampling() {
        let solver = || OutcomeSampling::new(LeducGame::default(), 7, 0.6).unwrap();
        for walk in Fixture::trace(solver(), solver()) {
            assert_eq!(Fixture::reached(&walk).ends, 1);
            assert_eq!(walk.states, walk.ends[0].len() as u64 + 1);
            assert_eq!(walk.public_states, walk.states);
        }
    }

    #[test]
    fn a_walk_for_both_players_names_neither() {
        let mut solver = Cfr::new(LeducGame::default(), CfrConfig::default()).unwrap();
        let walks = solver.trace_iteration().unwrap();
        assert_eq!(
            (walks.len(), walks[0].updating, walks[0].info_sets_updated),
            (1, None, 288)
        );
    }
}
