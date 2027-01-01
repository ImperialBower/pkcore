//! Exact measures of a small game: how big it is, and how one strategy does
//! against another.
//!
//! Both work on any [`ExtensiveGame`] and need no solver. See
//! `docs/epics/EPIC-140_The_Solvability_Ladder.md`.
//!
//! # Examples
//!
//! ```
//! use pkcore::games::extensive::TabularProfile;
//! use pkcore::games::kuhn::{KuhnGame, KuhnStrategy};
//! use pkcore::games::measure::{GameSize, Matchup};
//!
//! assert_eq!(GameSize::of(&KuhnGame, 1_000).unwrap().states(), 55);
//!
//! let equilibrium = TabularProfile::from(&KuhnStrategy::gto(0.2).unwrap());
//! let random = TabularProfile::uniform(&KuhnGame).unwrap();
//! let matchup = Matchup::play(&KuhnGame, &equilibrium, &random).unwrap();
//! assert!(matchup.edge > 0.0);
//! ```

use std::collections::BTreeSet;

use crate::PKError;
use crate::games::extensive::{Distribution, ExtensiveGame, TabularProfile, Turn};

// ── GameSize ─────────────────────────────────────────────────────────────────

/// How big a game is, counted state by state.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::games::kuhn::KuhnGame;
/// use pkcore::games::measure::GameSize;
///
/// let size = GameSize::of(&KuhnGame, 1_000).unwrap();
/// assert_eq!(size.info_sets, [6, 6]);
/// assert_eq!((size.decision_states, size.chance_states, size.terminal_states), (24, 1, 30));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameSize {
    /// Information sets of player 0, then of player 1.
    pub info_sets: [usize; 2],
    /// States where a player acts.
    pub decision_states: u64,
    /// States where a card is dealt.
    pub chance_states: u64,
    /// States where the game is over.
    pub terminal_states: u64,
}

impl GameSize {
    /// Counts `game` in one walk, and gives up after `state_limit` states.
    ///
    /// # Errors
    ///
    /// - [`PKError::StateLimitReached`] if there are more states than that
    /// - [`PKError::InvalidPosition`] if a third player acts
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::games::leduc::LeducGame;
    /// use pkcore::games::measure::GameSize;
    ///
    /// let leduc = LeducGame::default();
    /// assert_eq!(GameSize::of(&leduc, 10_000).unwrap().states(), 9_451);
    /// assert_eq!(GameSize::of(&leduc, 9_000), Err(PKError::StateLimitReached));
    /// ```
    pub fn of<G: ExtensiveGame>(game: &G, state_limit: u64) -> Result<Self, PKError> {
        let mut info_sets = [BTreeSet::new(), BTreeSet::new()];
        let mut size = GameSize {
            info_sets: [0, 0],
            decision_states: 0,
            chance_states: 0,
            terminal_states: 0,
        };
        let mut pending = vec![game.root()];
        while let Some(state) = pending.pop() {
            if size.states() >= state_limit {
                return Err(PKError::StateLimitReached);
            }
            match game.turn(&state) {
                Turn::Terminal => size.terminal_states += 1,
                Turn::Chance => {
                    size.chance_states += 1;
                    pending.extend(game.chance_outcomes(&state).into_iter().map(|(child, _)| child));
                }
                Turn::Player(player) => {
                    size.decision_states += 1;
                    info_sets
                        .get_mut(player)
                        .ok_or(PKError::InvalidPosition)?
                        .insert(game.info_set(&state, player)?);
                    for action in game.legal_actions(&state) {
                        pending.push(game.apply(&state, action)?);
                    }
                }
            }
        }
        size.info_sets = info_sets.map(|sets| sets.len());
        Ok(size)
    }

    /// Every state: decisions, deals and ends.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::kuhn::KuhnGame;
    /// use pkcore::games::measure::GameSize;
    ///
    /// assert_eq!(GameSize::of(&KuhnGame, 55).unwrap().states(), 55);
    /// ```
    #[must_use]
    pub fn states(&self) -> u64 {
        self.decision_states + self.chance_states + self.terminal_states
    }

    /// The information sets of both players.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::kuhn::KuhnGame;
    /// use pkcore::games::measure::GameSize;
    ///
    /// assert_eq!(GameSize::of(&KuhnGame, 55).unwrap().total_info_sets(), 12);
    /// ```
    #[must_use]
    pub fn total_info_sets(&self) -> usize {
        self.info_sets[0] + self.info_sets[1]
    }
}

impl std::fmt::Display for GameSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} info sets, {} states", self.total_info_sets(), self.states())
    }
}

// ── Matchup ──────────────────────────────────────────────────────────────────

/// What one strategy wins from another, when they change seats every hand.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - exact: every play of the game is added up, and nothing is sampled
///
/// # Examples
///
/// ```
/// use pkcore::games::measure::Matchup;
///
/// let matchup = Matchup { edge: 0.1, spread: 1.0 };
/// assert_eq!(matchup.hands_to_show(Matchup::Z_95), Some(271));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matchup {
    /// Mean chips a hand for the first strategy, both seats averaged.
    pub edge: f64,
    /// Standard deviation of one hand, in chips. The part of a result that comes
    /// from the seat is not luck, so it is not in here.
    pub spread: f64,
}

impl Matchup {
    /// A result this many deviations above zero is luck one time in twenty.
    pub const Z_95: f64 = 1.645;

    /// Plays `hero` against `villain` in both seats.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidPosition`] if a third player acts
    /// - [`PKError::Incomplete`] if an info set has no row, even one that is
    ///   never reached
    /// - [`PKError::InvalidLength`] if a row does not match the legal actions
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    /// use pkcore::games::kuhn::KuhnGame;
    /// use pkcore::games::measure::Matchup;
    ///
    /// let random = TabularProfile::uniform(&KuhnGame).unwrap();
    /// let mirror = Matchup::play(&KuhnGame, &random, &random).unwrap();
    /// assert!(mirror.edge.abs() < 1e-12);
    /// ```
    pub fn play<G: ExtensiveGame>(
        game: &G,
        hero: &TabularProfile<G::InfoSet>,
        villain: &TabularProfile<G::InfoSet>,
    ) -> Result<Self, PKError> {
        let first = Moments::walk(game, [hero, villain], 0)?;
        let second = Moments::walk(game, [villain, hero], 1)?;
        Ok(Matchup {
            edge: f64::midpoint(first.mean, second.mean),
            spread: f64::midpoint(first.variance(), second.variance()).sqrt(),
        })
    }

    /// Hands until the edge stands `z` deviations clear of zero:
    /// `(z × spread / edge)²`, rounded up. `None` without an edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::measure::Matchup;
    ///
    /// let losing = Matchup { edge: -0.1, spread: 1.0 };
    /// assert_eq!(losing.hands_to_show(Matchup::Z_95), None);
    /// ```
    #[must_use]
    pub fn hands_to_show(&self, z: f64) -> Option<u64> {
        let hands = (z * self.spread / self.edge).powi(2).ceil();
        // A count past `u64::MAX` stays there.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        (self.edge > 0.0 && !hands.is_nan()).then(|| hands.max(1.0) as u64)
    }
}

impl std::fmt::Display for Matchup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "edge {:.6}, spread {:.6}", self.edge, self.spread)
    }
}

/// The mean of a result and of its square.
#[derive(Clone, Copy, Default)]
struct Moments {
    mean: f64,
    square: f64,
}

impl Moments {
    /// Every play of `game`, seen from `seat`. `profiles` has one for each seat.
    fn walk<G: ExtensiveGame>(
        game: &G,
        profiles: [&TabularProfile<G::InfoSet>; 2],
        seat: usize,
    ) -> Result<Self, PKError> {
        let mut moments = Moments::default();
        let mut pending = vec![(game.root(), 1.0)];
        while let Some((state, reach)) = pending.pop() {
            match game.turn(&state) {
                Turn::Terminal => {
                    let won = game.payoff(&state)?[seat];
                    moments.mean += reach * won;
                    moments.square += reach * won * won;
                }
                Turn::Chance => {
                    let outcomes = game.chance_outcomes(&state);
                    Distribution::check(outcomes.iter().map(|(_, prob)| *prob))?;
                    pending.extend(outcomes.into_iter().map(|(child, prob)| (child, reach * prob)));
                }
                Turn::Player(player) => {
                    let profile = profiles.get(player).ok_or(PKError::InvalidPosition)?;
                    let actions = game.legal_actions(&state);
                    let row = profile
                        .get(&game.info_set(&state, player)?)
                        .ok_or(PKError::Incomplete)?;
                    if row.len() != actions.len() {
                        return Err(PKError::InvalidLength);
                    }
                    for (action, prob) in actions.into_iter().zip(row) {
                        pending.push((game.apply(&state, action)?, reach * prob));
                    }
                }
            }
        }
        Ok(moments)
    }

    fn variance(&self) -> f64 {
        // Rounding can leave a hair below zero.
        (self.square - self.mean * self.mean).max(0.0)
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod games__measure__tests {
    use super::*;
    use crate::games::kuhn::{KuhnGame, KuhnStrategy};
    use crate::games::leduc::LeducGame;

    /// A coin is tossed. Player 0 calls it, and wins `prize` if right.
    struct Coin {
        prize: f64,
    }

    #[derive(Clone)]
    enum Toss {
        InTheAir,
        Landed(bool),
        Called(bool),
    }

    impl ExtensiveGame for Coin {
        type State = Toss;
        type Action = bool;
        type InfoSet = ();

        fn root(&self) -> Toss {
            Toss::InTheAir
        }

        fn turn(&self, state: &Toss) -> Turn {
            match state {
                Toss::InTheAir => Turn::Chance,
                Toss::Landed(_) => Turn::Player(0),
                Toss::Called(_) => Turn::Terminal,
            }
        }

        fn chance_outcomes(&self, _: &Toss) -> Vec<(Toss, f64)> {
            vec![(Toss::Landed(true), 0.5), (Toss::Landed(false), 0.5)]
        }

        fn legal_actions(&self, _: &Toss) -> Vec<bool> {
            vec![true, false]
        }

        fn apply(&self, state: &Toss, call: bool) -> Result<Toss, PKError> {
            match state {
                Toss::Landed(heads) => Ok(Toss::Called(*heads == call)),
                _ => Err(PKError::InvalidAction),
            }
        }

        fn info_set(&self, _: &Toss, _: usize) -> Result<(), PKError> {
            Ok(())
        }

        fn payoff(&self, state: &Toss) -> Result<[f64; 2], PKError> {
            match state {
                Toss::Called(true) => Ok([self.prize, -self.prize]),
                _ => Ok([-1.0, 1.0]),
            }
        }
    }

    /// Nobody does anything. Player 0 wins two.
    struct Gift;

    impl ExtensiveGame for Gift {
        type State = ();
        type Action = ();
        type InfoSet = ();

        fn root(&self) {}

        fn turn(&self, (): &()) -> Turn {
            Turn::Terminal
        }

        fn chance_outcomes(&self, (): &()) -> Vec<((), f64)> {
            vec![]
        }

        fn legal_actions(&self, (): &()) -> Vec<()> {
            vec![]
        }

        fn apply(&self, (): &(), (): ()) -> Result<(), PKError> {
            Err(PKError::InvalidAction)
        }

        fn info_set(&self, (): &(), _: usize) -> Result<(), PKError> {
            Ok(())
        }

        fn payoff(&self, (): &()) -> Result<[f64; 2], PKError> {
            Ok([2.0, -2.0])
        }
    }

    /// A game that never ends.
    struct Endless;

    impl ExtensiveGame for Endless {
        type State = u64;
        type Action = ();
        type InfoSet = u64;

        fn root(&self) -> u64 {
            0
        }

        fn turn(&self, _: &u64) -> Turn {
            Turn::Player(0)
        }

        fn chance_outcomes(&self, _: &u64) -> Vec<(u64, f64)> {
            vec![]
        }

        fn legal_actions(&self, _: &u64) -> Vec<()> {
            vec![()]
        }

        fn apply(&self, state: &u64, (): ()) -> Result<u64, PKError> {
            Ok(state + 1)
        }

        fn info_set(&self, state: &u64, _: usize) -> Result<u64, PKError> {
            Ok(*state)
        }

        fn payoff(&self, _: &u64) -> Result<[f64; 2], PKError> {
            Err(PKError::InvalidAction)
        }
    }

    struct Fixture;

    impl Fixture {
        fn close(left: f64, right: f64) {
            assert!((left - right).abs() < 1e-12, "{left} and {right}");
        }
    }

    #[test]
    fn size_counts_the_coin_game_by_hand() {
        let size = GameSize::of(&Coin { prize: 1.0 }, 100).unwrap();
        let by_hand = GameSize {
            info_sets: [1, 0],
            decision_states: 2,
            chance_states: 1,
            terminal_states: 4,
        };
        assert_eq!(size, by_hand);
        assert_eq!(size.states(), 7);
        assert_eq!(size.total_info_sets(), 1);
    }

    #[test]
    fn size_matches_the_known_games() {
        let kuhn = GameSize::of(&KuhnGame, 1_000).unwrap();
        assert_eq!((kuhn.info_sets, kuhn.states()), ([6, 6], 55));
        let leduc = GameSize::of(&LeducGame::default(), 10_000).unwrap();
        assert_eq!((leduc.info_sets, leduc.chance_states), ([144, 144], 151));
        assert_eq!((leduc.decision_states, leduc.terminal_states), (3_780, 5_520));
    }

    #[test]
    fn size_stops_at_the_state_limit() {
        assert_eq!(GameSize::of(&Endless, 1_000), Err(PKError::StateLimitReached));
        assert_eq!(GameSize::of(&KuhnGame, 54), Err(PKError::StateLimitReached));
        assert!(GameSize::of(&KuhnGame, 55).is_ok(), "the limit itself is allowed");
    }

    #[test]
    fn size_displays_its_counts() {
        let size = GameSize::of(&KuhnGame, 100).unwrap();
        assert_eq!(size.to_string(), "12 info sets, 55 states");
    }

    #[test]
    fn matchup_of_a_profile_with_itself_has_zero_edge() {
        let uniform = TabularProfile::uniform(&LeducGame::default()).unwrap();
        let matchup = Matchup::play(&LeducGame::default(), &uniform, &uniform).unwrap();
        Fixture::close(matchup.edge, 0.0);
        assert!(matchup.spread > 1.0);
    }

    #[test]
    fn matchup_edge_is_antisymmetric() {
        let uniform = TabularProfile::uniform(&KuhnGame).unwrap();
        let equilibrium = TabularProfile::from(&KuhnStrategy::gto(0.2).unwrap());
        let ahead = Matchup::play(&KuhnGame, &equilibrium, &uniform).unwrap();
        let behind = Matchup::play(&KuhnGame, &uniform, &equilibrium).unwrap();
        assert!(ahead.edge > 0.05, "{ahead:?}");
        Fixture::close(ahead.edge, -behind.edge);
        Fixture::close(ahead.spread, behind.spread);
    }

    #[test]
    fn matchup_sums_the_coin_game_by_hand() {
        // Right wins 3 and wrong loses 1. In each seat the mean is 1 or -1 and
        // the deviation is 2.
        let coin = Coin { prize: 3.0 };
        let uniform = TabularProfile::uniform(&coin).unwrap();
        let matchup = Matchup::play(&coin, &uniform, &uniform).unwrap();
        Fixture::close(matchup.edge, 0.0);
        Fixture::close(matchup.spread, 2.0);
    }

    /// Player 0 always wins two and player 1 always loses two. That is the seat,
    /// not luck.
    #[test]
    fn matchup_spread_of_a_fixed_result_is_zero() {
        let nobody = TabularProfile::default();
        let matchup = Matchup::play(&Gift, &nobody, &nobody).unwrap();
        Fixture::close(matchup.edge, 0.0);
        Fixture::close(matchup.spread, 0.0);
    }

    #[test]
    fn matchup_needs_a_full_profile() {
        let uniform = TabularProfile::uniform(&KuhnGame).unwrap();
        let empty = TabularProfile::default();
        assert_eq!(Matchup::play(&KuhnGame, &uniform, &empty), Err(PKError::Incomplete));
        assert_eq!(Matchup::play(&KuhnGame, &empty, &uniform), Err(PKError::Incomplete));

        let mut short = TabularProfile::default();
        short.set((), vec![1.0]).unwrap();
        let coin = Coin { prize: 1.0 };
        assert_eq!(Matchup::play(&coin, &short, &short), Err(PKError::InvalidLength));
    }

    #[test]
    fn hands_to_show_by_hand() {
        let matchup = Matchup { edge: 0.1, spread: 1.0 };
        // (1.645 × 10)² is 270.6.
        assert_eq!(matchup.hands_to_show(Matchup::Z_95), Some(271));
        assert_eq!(matchup.hands_to_show(1.0), Some(100));
    }

    #[test]
    fn hands_to_show_is_none_without_an_edge() {
        for edge in [0.0, -0.1, f64::NAN] {
            assert_eq!(Matchup { edge, spread: 1.0 }.hands_to_show(Matchup::Z_95), None);
        }
    }

    #[test]
    fn a_sure_win_shows_in_one_hand() {
        let sure = Matchup { edge: 1.0, spread: 0.0 };
        assert_eq!(sure.hands_to_show(Matchup::Z_95), Some(1));
    }

    #[test]
    fn matchup_displays_edge_and_spread() {
        let matchup = Matchup { edge: 0.5, spread: 2.0 };
        assert_eq!(matchup.to_string(), "edge 0.500000, spread 2.000000");
    }
}
