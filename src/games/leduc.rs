//! Leduc hold'em: a six-card, two-round toy game.
//!
//! The next step up from [Kuhn poker](crate::games::kuhn). The rules come from
//! Southey et al. (2005), *Bayes' Bluff: Opponent Modelling in Poker*.
//!
//! # Game Rules
//!
//! - The deck has two Jacks, two Queens and two Kings. Suits do not matter.
//! - Both players ante, and get one private card.
//! - Round one is a betting round with a small fixed bet. Then one public card
//!   is dealt. Round two is a betting round with a big fixed bet.
//! - A round has at most one bet and one raise. Player 0 acts first in both.
//! - At showdown a pair with the public card wins. With no pair the higher card
//!   wins. Equal cards split the pot.
//!
//! # Examples
//!
//! ```
//! use pkcore::games::extensive::{BestResponse, TabularProfile};
//! use pkcore::games::leduc::{LeducGame, LeducRules};
//!
//! let game = LeducGame::new(LeducRules::southey()).unwrap();
//! let uniform = TabularProfile::uniform(&game).unwrap();
//! assert_eq!(uniform.len(), 288);
//! assert!(BestResponse::nash_gap(&game, &uniform).unwrap().nash_conv > 4.7);
//! ```

use crate::PKError;
use crate::games::extensive::{ExtensiveGame, Turn};

// ── LeducRank ────────────────────────────────────────────────────────────────

/// The three ranks in the Leduc deck. There are two cards of each.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - ordered Jack < Queen < King
///
/// # Examples
///
/// ```
/// use pkcore::games::leduc::LeducRank;
///
/// assert!(LeducRank::Jack < LeducRank::King);
/// assert_eq!(LeducRank::Queen.to_string(), "Q");
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LeducRank {
    Jack,
    Queen,
    King,
}

impl LeducRank {
    /// The six physical cards, suits dropped.
    const DECK: [LeducRank; 6] = [
        LeducRank::Jack,
        LeducRank::Jack,
        LeducRank::Queen,
        LeducRank::Queen,
        LeducRank::King,
        LeducRank::King,
    ];
}

impl std::fmt::Display for LeducRank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeducRank::Jack => write!(f, "J"),
            LeducRank::Queen => write!(f, "Q"),
            LeducRank::King => write!(f, "K"),
        }
    }
}

// ── LeducAction ──────────────────────────────────────────────────────────────

/// The actions in Leduc. Not all are legal at every point.
///
/// # Domain
///
/// - **Role:** action (DDD: command)
///
/// # Examples
///
/// ```
/// use pkcore::games::leduc::LeducAction;
///
/// assert_eq!(LeducAction::Raise.to_string(), "Raise");
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LeducAction {
    Check,
    Bet,
    Call,
    Raise,
    Fold,
}

impl std::fmt::Display for LeducAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeducAction::Check => write!(f, "Check"),
            LeducAction::Bet => write!(f, "Bet"),
            LeducAction::Call => write!(f, "Call"),
            LeducAction::Raise => write!(f, "Raise"),
            LeducAction::Fold => write!(f, "Fold"),
        }
    }
}

// ── LeducRules ───────────────────────────────────────────────────────────────

/// The chip sizes and the bet cap. [`LeducGame::new`] checks them.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::games::leduc::LeducRules;
///
/// assert_eq!(LeducRules::southey().big_bet, 4);
/// assert_eq!(LeducRules::half_bet().big_bet, 2);
/// assert_eq!(LeducRules::default(), LeducRules::southey());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LeducRules {
    /// Chips each player puts in before the deal.
    pub ante: u32,
    /// Size of a bet, and of a raise, in round one.
    pub small_bet: u32,
    /// Size of a bet, and of a raise, in round two.
    pub big_bet: u32,
    /// Bets and raises allowed in one round, counted together.
    pub max_bets_per_round: u8,
}

impl LeducRules {
    /// The published game: ante 1, bets 2 and 4, at most two bets a round.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::leduc::LeducRules;
    ///
    /// assert_eq!(LeducRules::southey().to_string(), "ante 1, bets 2 and 4, at most 2 bets a round");
    /// ```
    #[must_use]
    pub const fn southey() -> Self {
        LeducRules {
            ante: 1,
            small_bet: 2,
            big_bet: 4,
            max_bets_per_round: 2,
        }
    }

    /// The game `noambrown/poker_solver` solves: ante 1, bets 1 and 2.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::leduc::LeducRules;
    ///
    /// assert_eq!(LeducRules::half_bet().to_string(), "ante 1, bets 1 and 2, at most 2 bets a round");
    /// ```
    #[must_use]
    pub const fn half_bet() -> Self {
        LeducRules {
            ante: 1,
            small_bet: 1,
            big_bet: 2,
            max_bets_per_round: 2,
        }
    }

    /// The most chips one player can put in, or `None` if it overflows.
    fn max_chips(&self) -> Option<u32> {
        self.small_bet
            .checked_add(self.big_bet)?
            .checked_mul(u32::from(self.max_bets_per_round))?
            .checked_add(self.ante)
    }
}

impl Default for LeducRules {
    fn default() -> Self {
        LeducRules::southey()
    }
}

impl std::fmt::Display for LeducRules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ante {}, bets {} and {}, at most {} bets a round",
            self.ante, self.small_bet, self.big_bet, self.max_bets_per_round
        )
    }
}

// ── LeducState ───────────────────────────────────────────────────────────────

/// A full Leduc position, both private cards included.
///
/// The default state is the one before the deal. [`LeducGame`] makes the rest.
///
/// # Domain
///
/// - **Role:** consistency boundary (DDD: aggregate)
/// - **Invariants:**
///   - only [`LeducGame`] makes a state after the deal
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::ExtensiveGame;
/// use pkcore::games::leduc::{LeducAction, LeducGame};
///
/// let game = LeducGame::default();
/// let (deal, _) = game.chance_outcomes(&game.root()).remove(0);
/// let bet = game.apply(&deal, LeducAction::Bet).unwrap();
/// assert_eq!(bet.chips(), [3, 1]);
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LeducState {
    private: Option<[LeducRank; 2]>,
    public: Option<LeducRank>,
    rounds: [Vec<LeducAction>; 2],
    chips: [u32; 2],
}

impl LeducState {
    /// The private rank of `player`, or `None` before the deal or if there is
    /// no such player.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::leduc::LeducState;
    ///
    /// assert_eq!(LeducState::default().rank(0), None);
    /// ```
    #[must_use]
    pub fn rank(&self, player: usize) -> Option<LeducRank> {
        self.private?.get(player).copied()
    }

    /// The public rank, or `None` until round two.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::leduc::LeducState;
    ///
    /// assert_eq!(LeducState::default().public(), None);
    /// ```
    #[must_use]
    pub fn public(&self) -> Option<LeducRank> {
        self.public
    }

    /// Chips each player has put in, antes included. Zero before the deal.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::leduc::LeducGame;
    ///
    /// let game = LeducGame::default();
    /// assert_eq!(game.root().chips(), [0, 0]);
    /// assert_eq!(game.chance_outcomes(&game.root())[0].0.chips(), [1, 1]);
    /// ```
    #[must_use]
    pub fn chips(&self) -> [u32; 2] {
        self.chips
    }

    /// The betting of the round in progress.
    fn round(&self) -> &[LeducAction] {
        &self.rounds[usize::from(self.public.is_some())]
    }

    /// The player to act if the round is still open. Player 0 opens each round.
    fn next_player(&self) -> usize {
        self.round().len() % 2
    }

    /// Who wins at showdown, or `None` for a split.
    fn showdown_winner(&self) -> Result<Option<usize>, PKError> {
        let private = self.private.ok_or(PKError::NotDealt)?;
        let public = self.public.ok_or(PKError::NotDealt)?;
        // A pair beats any high card, so compare "is it a pair" first.
        let [first, second] = private.map(|rank| (rank == public, rank));
        Ok(match first.cmp(&second) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        })
    }
}

// ── LeducInfoSet ─────────────────────────────────────────────────────────────

/// What one player knows: their own rank, the public rank and all the betting.
///
/// # Domain
///
/// - **Role:** read model
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::ExtensiveGame;
/// use pkcore::games::leduc::{LeducAction, LeducGame};
///
/// let game = LeducGame::default();
/// let (deal, _) = game.chance_outcomes(&game.root()).remove(0);
/// let bet = game.apply(&deal, LeducAction::Bet).unwrap();
/// assert_eq!(game.info_set(&bet, 1).unwrap().to_string(), "J [Bet]");
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LeducInfoSet {
    /// The player's own card.
    pub rank: LeducRank,
    /// The public card, once dealt.
    pub public: Option<LeducRank>,
    /// The betting in round one, then in round two.
    pub rounds: [Vec<LeducAction>; 2],
}

impl std::fmt::Display for LeducInfoSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [first, second] = self.rounds.each_ref().map(|round| {
            let actions: Vec<String> = round.iter().map(ToString::to_string).collect();
            actions.join(", ")
        });
        write!(f, "{} [{first}]", self.rank)?;
        match self.public {
            Some(public) => write!(f, " {public} [{second}]"),
            None => Ok(()),
        }
    }
}

// ── LeducGame ────────────────────────────────────────────────────────────────

/// Leduc hold'em as an [`ExtensiveGame`].
///
/// # Domain
///
/// - **Role:** specification
/// - **Invariants:**
///   - both bet sizes and the bet cap are above zero
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::{ExtensiveGame, Turn};
/// use pkcore::games::leduc::LeducGame;
///
/// let game = LeducGame::default();
/// assert_eq!(game.turn(&game.root()), Turn::Chance);
/// assert_eq!(game.chance_outcomes(&game.root()).len(), 30);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LeducGame {
    rules: LeducRules,
}

impl LeducGame {
    /// Builds the game for `rules`.
    ///
    /// # Errors
    ///
    /// Returns [`PKError::InvalidBetSize`] if a bet size or the cap is zero, or
    /// if the chips of one hand do not fit in a `u32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::games::leduc::{LeducGame, LeducRules};
    ///
    /// assert!(LeducGame::new(LeducRules::half_bet()).is_ok());
    /// let free = LeducRules { big_bet: 0, ..LeducRules::southey() };
    /// assert_eq!(LeducGame::new(free).unwrap_err(), PKError::InvalidBetSize);
    /// ```
    pub fn new(rules: LeducRules) -> Result<Self, PKError> {
        let is_zero = rules.small_bet == 0 || rules.big_bet == 0 || rules.max_bets_per_round == 0;
        if is_zero || rules.max_chips().is_none() {
            return Err(PKError::InvalidBetSize);
        }
        Ok(LeducGame { rules })
    }

    /// The rules in play.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::leduc::{LeducGame, LeducRules};
    ///
    /// assert_eq!(LeducGame::default().rules(), LeducRules::southey());
    /// ```
    #[must_use]
    pub fn rules(&self) -> LeducRules {
        self.rules
    }
}

impl ExtensiveGame for LeducGame {
    type State = LeducState;
    type Action = LeducAction;
    type InfoSet = LeducInfoSet;

    fn root(&self) -> LeducState {
        LeducState::default()
    }

    fn turn(&self, state: &LeducState) -> Turn {
        if state.private.is_none() {
            return Turn::Chance;
        }
        match state.round() {
            [.., LeducAction::Fold] => Turn::Terminal,
            [.., LeducAction::Call] | [LeducAction::Check, LeducAction::Check] => match state.public {
                Some(_) => Turn::Terminal,
                None => Turn::Chance,
            },
            _ => Turn::Player(state.next_player()),
        }
    }

    fn chance_outcomes(&self, state: &LeducState) -> Vec<(LeducState, f64)> {
        if self.turn(state) != Turn::Chance {
            return vec![];
        }
        let deck = LeducRank::DECK;
        let Some(private) = state.private else {
            let mut deals = Vec::with_capacity(30);
            for (i, first) in deck.into_iter().enumerate() {
                for (j, second) in deck.into_iter().enumerate() {
                    if i != j {
                        let deal = LeducState {
                            private: Some([first, second]),
                            chips: [self.rules.ante; 2],
                            ..LeducState::default()
                        };
                        deals.push((deal, 1.0 / 30.0));
                    }
                }
            }
            return deals;
        };
        let mut left = deck.to_vec();
        for rank in private {
            if let Some(index) = left.iter().position(|card| *card == rank) {
                left.remove(index);
            }
        }
        left.into_iter()
            .map(|rank| {
                let mut next = state.clone();
                next.public = Some(rank);
                (next, 0.25)
            })
            .collect()
    }

    /// The rank of each public card. Both Kings look the same.
    fn public_outcomes(&self, state: &LeducState) -> Option<Vec<u32>> {
        if state.private.is_none() || self.turn(state) != Turn::Chance {
            return None;
        }
        let shown = self.chance_outcomes(state);
        Some(
            shown
                .iter()
                .filter_map(|(next, _)| next.public.map(|rank| rank as u32))
                .collect(),
        )
    }

    fn legal_actions(&self, state: &LeducState) -> Vec<LeducAction> {
        if !matches!(self.turn(state), Turn::Player(_)) {
            return vec![];
        }
        let round = state.round();
        if !matches!(round.last(), Some(LeducAction::Bet | LeducAction::Raise)) {
            return vec![LeducAction::Check, LeducAction::Bet];
        }
        let bets = round
            .iter()
            .filter(|action| matches!(action, LeducAction::Bet | LeducAction::Raise))
            .count();
        let mut actions = vec![LeducAction::Fold, LeducAction::Call];
        if bets < usize::from(self.rules.max_bets_per_round) {
            actions.push(LeducAction::Raise);
        }
        actions
    }

    fn apply(&self, state: &LeducState, action: LeducAction) -> Result<LeducState, PKError> {
        if !self.legal_actions(state).contains(&action) {
            return Err(PKError::InvalidAction);
        }
        let player = state.next_player();
        let round = usize::from(state.public.is_some());
        let bet = [self.rules.small_bet, self.rules.big_bet][round];
        let owed = state.chips[1 - player];
        let mut next = state.clone();
        match action {
            LeducAction::Check | LeducAction::Fold => {}
            LeducAction::Call => next.chips[player] = owed,
            LeducAction::Bet | LeducAction::Raise => next.chips[player] = owed + bet,
        }
        next.rounds[round].push(action);
        Ok(next)
    }

    fn info_set(&self, state: &LeducState, player: usize) -> Result<LeducInfoSet, PKError> {
        if player > 1 {
            return Err(PKError::InvalidPosition);
        }
        Ok(LeducInfoSet {
            rank: state.rank(player).ok_or(PKError::NotDealt)?,
            public: state.public,
            rounds: state.rounds.clone(),
        })
    }

    fn payoff(&self, state: &LeducState) -> Result<[f64; 2], PKError> {
        if self.turn(state) != Turn::Terminal {
            return Err(PKError::InvalidAction);
        }
        let winner = if state.round().last() == Some(&LeducAction::Fold) {
            // The folder acted last, so the next player is the winner.
            Some(state.next_player())
        } else {
            state.showdown_winner()?
        };
        Ok(match winner {
            Some(0) => [f64::from(state.chips[1]), -f64::from(state.chips[1])],
            Some(_) => [-f64::from(state.chips[0]), f64::from(state.chips[0])],
            // Both have put in the same, so a split returns it.
            None => [0.0, 0.0],
        })
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[allow(non_snake_case)]
mod games__leduc__tests {
    use super::*;
    use crate::games::extensive::{BestResponse, TabularProfile};
    use LeducAction::{Bet, Call, Check, Fold, Raise};
    use LeducRank::{Jack, King, Queen};

    struct Fixture;

    impl Fixture {
        fn southey() -> LeducGame {
            LeducGame::new(LeducRules::southey()).unwrap()
        }

        fn both() -> [LeducGame; 2] {
            [Self::southey(), LeducGame::new(LeducRules::half_bet()).unwrap()]
        }

        fn deal(first: LeducRank, second: LeducRank) -> LeducState {
            Self::southey()
                .chance_outcomes(&LeducState::default())
                .into_iter()
                .map(|(state, _)| state)
                .find(|state| state.rank(0) == Some(first) && state.rank(1) == Some(second))
                .unwrap()
        }

        fn reveal(state: &LeducState, public: LeducRank) -> LeducState {
            Self::southey()
                .chance_outcomes(state)
                .into_iter()
                .map(|(child, _)| child)
                .find(|child| child.public() == Some(public))
                .unwrap()
        }

        fn keys_after_check_check(first: LeducRank, second: LeducRank) -> Option<Vec<u32>> {
            let game = Self::southey();
            game.public_outcomes(&Self::play(&game, &Self::deal(first, second), &[Check, Check]))
        }

        fn play(game: &LeducGame, state: &LeducState, actions: &[LeducAction]) -> LeducState {
            actions
                .iter()
                .fold(state.clone(), |state, action| game.apply(&state, *action).unwrap())
        }

        /// Plays a whole hand with the published rules and returns the payoff.
        fn hand(private: [LeducRank; 2], first: &[LeducAction], public: LeducRank, second: &[LeducAction]) -> [f64; 2] {
            let game = Self::southey();
            let round_one = Self::play(&game, &Self::deal(private[0], private[1]), first);
            let round_two = Self::play(&game, &Self::reveal(&round_one, public), second);
            game.payoff(&round_two).unwrap()
        }

        fn terminals(game: &LeducGame) -> Vec<LeducState> {
            let mut found = vec![];
            let mut pending = vec![game.root()];
            while let Some(state) = pending.pop() {
                match game.turn(&state) {
                    Turn::Chance => pending.extend(game.chance_outcomes(&state).into_iter().map(|(child, _)| child)),
                    Turn::Player(_) => {
                        for action in game.legal_actions(&state) {
                            pending.push(game.apply(&state, action).unwrap());
                        }
                    }
                    Turn::Terminal => found.push(state),
                }
            }
            found
        }
    }

    #[test]
    fn rules_hold_the_documented_numbers() {
        let southey = LeducRules::southey();
        assert_eq!(
            (
                southey.ante,
                southey.small_bet,
                southey.big_bet,
                southey.max_bets_per_round
            ),
            (1, 2, 4, 2)
        );
        let half_bet = LeducRules::half_bet();
        assert_eq!(
            (
                half_bet.ante,
                half_bet.small_bet,
                half_bet.big_bet,
                half_bet.max_bets_per_round
            ),
            (1, 1, 2, 2)
        );
        assert_eq!(LeducRules::default(), southey);
        assert_eq!(LeducGame::default().rules(), southey);
        assert_eq!(southey.to_string(), "ante 1, bets 2 and 4, at most 2 bets a round");
    }

    #[test]
    fn game_rejects_rules_that_are_not_a_game() {
        let good = LeducRules::southey();
        for bad in [
            LeducRules { small_bet: 0, ..good },
            LeducRules { big_bet: 0, ..good },
            LeducRules {
                max_bets_per_round: 0,
                ..good
            },
            LeducRules {
                small_bet: u32::MAX,
                ..good
            },
            LeducRules { ante: u32::MAX, ..good },
        ] {
            assert_eq!(LeducGame::new(bad).unwrap_err(), PKError::InvalidBetSize, "{bad:?}");
        }
    }

    #[test]
    fn leduc_deal_has_thirty_outcomes() {
        let game = Fixture::southey();
        assert_eq!(game.turn(&game.root()), Turn::Chance);
        let outcomes = game.chance_outcomes(&game.root());
        assert_eq!(outcomes.len(), 30);
        assert!(outcomes.iter().all(|(_, prob)| (prob - 1.0 / 30.0).abs() < 1e-12));
        let pairs = outcomes.iter().filter(|(state, _)| state.rank(0) == state.rank(1));
        assert_eq!(pairs.count(), 6, "each rank can be dealt twice in two orders");
        assert!(outcomes.iter().all(|(state, _)| state.chips() == [1, 1]));
    }

    #[test]
    fn leduc_public_card_has_four_outcomes() {
        let game = Fixture::southey();
        let ended = Fixture::play(&game, &Fixture::deal(Jack, Jack), &[Check, Check]);
        let outcomes = game.chance_outcomes(&ended);
        assert!(outcomes.iter().all(|(_, prob)| (prob - 0.25).abs() < 1e-12));
        let publics: Vec<_> = outcomes.iter().filter_map(|(state, _)| state.public()).collect();
        assert_eq!(publics, [Queen, Queen, King, King], "both Jacks are in the hands");
    }

    #[test]
    fn leduc_check_check_ends_the_round() {
        let game = Fixture::southey();
        let ended = Fixture::play(&game, &Fixture::deal(Jack, King), &[Check, Check]);
        assert_eq!(game.turn(&ended), Turn::Chance);
        assert!(game.legal_actions(&ended).is_empty());
        let round_two = Fixture::reveal(&ended, Queen);
        assert_eq!(game.turn(&round_two), Turn::Player(0));
        let showdown = Fixture::play(&game, &round_two, &[Check, Check]);
        assert_eq!(game.turn(&showdown), Turn::Terminal);
    }

    #[test]
    fn leduc_call_ends_the_round_and_player_zero_acts_first_again() {
        let game = Fixture::southey();
        let ended = Fixture::play(&game, &Fixture::deal(Jack, King), &[Bet, Call]);
        assert_eq!(game.turn(&ended), Turn::Chance);
        assert_eq!(game.turn(&Fixture::reveal(&ended, Queen)), Turn::Player(0));
    }

    #[test]
    fn leduc_legal_actions_follow_the_betting() {
        let game = Fixture::southey();
        let deal = Fixture::deal(Jack, King);
        assert_eq!(game.legal_actions(&deal), [Check, Bet]);
        assert_eq!(game.legal_actions(&Fixture::play(&game, &deal, &[Check])), [Check, Bet]);
        assert_eq!(
            game.legal_actions(&Fixture::play(&game, &deal, &[Bet])),
            [Fold, Call, Raise]
        );
    }

    #[test]
    fn leduc_third_raise_is_not_legal() {
        let game = Fixture::southey();
        let raised = Fixture::play(&game, &Fixture::deal(Jack, King), &[Bet, Raise]);
        assert_eq!(game.legal_actions(&raised), [Fold, Call]);
        assert_eq!(game.apply(&raised, Raise), Err(PKError::InvalidAction));
        // The cap is per round.
        let round_two = Fixture::reveal(&game.apply(&raised, Call).unwrap(), Queen);
        let raised = Fixture::play(&game, &round_two, &[Check, Bet, Raise]);
        assert_eq!(game.legal_actions(&raised), [Fold, Call]);
    }

    #[test]
    fn leduc_bets_grow_in_round_two() {
        let game = Fixture::southey();
        let bet = Fixture::play(&game, &Fixture::deal(Jack, King), &[Bet]);
        assert_eq!(bet.chips(), [3, 1]);
        let raised = game.apply(&bet, Raise).unwrap();
        assert_eq!(raised.chips(), [3, 5]);
        let called = game.apply(&raised, Call).unwrap();
        assert_eq!(called.chips(), [5, 5]);
        let round_two = Fixture::play(&game, &Fixture::reveal(&called, Queen), &[Bet, Raise, Call]);
        assert_eq!(round_two.chips(), [13, 13]);
    }

    #[test]
    fn leduc_fold_pays_the_other_player() {
        let game = Fixture::southey();
        let deal = Fixture::deal(King, Jack);
        for (actions, payoff) in [
            (vec![Bet, Fold], [1.0, -1.0]),
            (vec![Check, Bet, Fold], [-1.0, 1.0]),
            (vec![Bet, Raise, Fold], [-3.0, 3.0]),
        ] {
            let ended = Fixture::play(&game, &deal, &actions);
            assert_eq!(game.turn(&ended), Turn::Terminal, "{actions:?}");
            assert_eq!(game.payoff(&ended).unwrap(), payoff, "{actions:?}");
        }
    }

    #[test]
    fn leduc_pair_beats_high_card() {
        assert_eq!(
            Fixture::hand([Jack, King], &[Check, Check], Jack, &[Bet, Call]),
            [5.0, -5.0]
        );
        assert_eq!(
            Fixture::hand([King, Queen], &[Check, Check], Queen, &[Check, Check]),
            [-1.0, 1.0]
        );
    }

    #[test]
    fn leduc_higher_card_wins_without_a_pair() {
        assert_eq!(
            Fixture::hand([Queen, King], &[Bet, Call], Jack, &[Check, Check]),
            [-3.0, 3.0]
        );
    }

    #[test]
    fn leduc_equal_ranks_split() {
        assert_eq!(
            Fixture::hand([Queen, Queen], &[Bet, Call], King, &[Bet, Raise, Call]),
            [0.0, 0.0]
        );
    }

    #[test]
    fn leduc_info_set_hides_the_other_card() {
        let game = Fixture::southey();
        let against_jack = game.info_set(&Fixture::deal(Queen, Jack), 0).unwrap();
        let against_king = game.info_set(&Fixture::deal(Queen, King), 0).unwrap();
        assert_eq!(against_jack, against_king);
        assert_eq!(against_jack.to_string(), "Q []");
        let round_one = Fixture::play(&game, &Fixture::deal(Queen, King), &[Bet, Call]);
        let round_two = Fixture::play(&game, &Fixture::reveal(&round_one, Jack), &[Check]);
        assert_eq!(
            game.info_set(&round_two, 1).unwrap().to_string(),
            "K [Bet, Call] J [Check]"
        );
    }

    #[test]
    fn leduc_errors_name_the_problem() {
        let game = Fixture::southey();
        let root = game.root();
        assert_eq!(game.info_set(&root, 0), Err(PKError::NotDealt));
        assert_eq!(game.apply(&root, Check), Err(PKError::InvalidAction));
        assert_eq!(game.payoff(&root), Err(PKError::InvalidAction));
        assert_eq!(root.rank(0), None);
        let deal = Fixture::deal(Queen, King);
        assert_eq!(deal.rank(2), None);
        assert_eq!(game.info_set(&deal, 2), Err(PKError::InvalidPosition));
        assert_eq!(game.apply(&deal, Call), Err(PKError::InvalidAction));
        assert_eq!(game.payoff(&deal), Err(PKError::InvalidAction));
        assert!(game.chance_outcomes(&deal).is_empty());
    }

    #[test]
    fn leduc_payoffs_sum_to_zero_at_every_terminal() {
        for game in Fixture::both() {
            let terminals = Fixture::terminals(&game);
            // 30 deals. Round one: 4 folds, 5 ways on. Round two: 4 cards, 9 endings.
            assert_eq!(terminals.len(), 30 * (4 + 5 * 4 * 9));
            for state in terminals {
                let [first, second] = game.payoff(&state).unwrap();
                assert!((first + second).abs() < 1e-12, "{state:?}");
            }
        }
    }

    #[test]
    fn leduc_info_set_count_is_pinned() {
        for game in Fixture::both() {
            // 3 ranks x 6 spots, then 3 x 3 ranks x 5 first rounds x 6 spots.
            assert_eq!(TabularProfile::uniform(&game).unwrap().len(), 18 + 270);
        }
    }

    /// The first number is the one OpenSpiel pins in `exploitability_test.py`.
    /// The second is twice what `noambrown/poker_solver` @ `6a10442` reports.
    #[test]
    fn leduc_uniform_nash_conv_matches_two_other_programs() {
        for (game, expected) in Fixture::both()
            .into_iter()
            .zip([4.747_222_222_222_222, 2.898_611_111_111_111])
        {
            let uniform = TabularProfile::uniform(&game).unwrap();
            let gap = BestResponse::nash_gap(&game, &uniform).unwrap();
            assert!((gap.nash_conv - expected).abs() < 1e-9, "{gap}");
        }
    }

    #[test]
    fn leduc_uniform_profile_is_exploitable() {
        for game in Fixture::both() {
            let uniform = TabularProfile::uniform(&game).unwrap();
            assert!(BestResponse::nash_gap(&game, &uniform).unwrap().nash_conv > 0.0);
            for player in [0, 1] {
                let reply = BestResponse::strategy(&game, &uniform, player).unwrap();
                assert_eq!(reply.len(), 144);
                for (info_set, probs) in reply.iter() {
                    assert_eq!(probs.iter().filter(|prob| **prob == 1.0).count(), 1, "{info_set}");
                }
            }
        }
    }

    #[test]
    fn the_private_deal_shows_nothing() {
        let game = Fixture::southey();
        assert_eq!(game.public_outcomes(&game.root()), None);
        // Not a deal at all.
        assert_eq!(game.public_outcomes(&Fixture::deal(Jack, Queen)), None);
    }

    #[test]
    fn two_kings_show_one_outcome() {
        assert_eq!(Fixture::keys_after_check_check(Jack, Jack), Some(vec![1, 1, 2, 2]));
        assert_eq!(Fixture::keys_after_check_check(Jack, King), Some(vec![0, 1, 1, 2]));
    }
}
