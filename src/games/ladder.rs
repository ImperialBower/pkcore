//! A small poker game whose rules are dials.
//!
//! [Kuhn poker](crate::games::kuhn) and [Leduc hold'em](crate::games::leduc) are
//! two settings of [`LadderRules`]. Turn one dial at a time to see what it does
//! to a game. See `docs/epics/EPIC-140_The_Solvability_Ladder.md`.
//!
//! # Game Rules
//!
//! - The deck has `copies` cards of each of `ranks` ranks. Suits do not matter.
//! - Both players ante, and get one private card.
//! - Round one is a betting round with a small fixed bet. With a board card, that
//!   card is dealt next, and round two has a big fixed bet.
//! - Player 0 acts first in both rounds.
//! - At showdown a pair with the board card wins. With no pair the higher rank
//!   wins. Equal ranks split the pot.
//!
//! # Examples
//!
//! ```
//! use pkcore::games::extensive::TabularProfile;
//! use pkcore::games::ladder::{LadderGame, LadderRules};
//!
//! let leduc = LadderGame::new(LadderRules::leduc()).unwrap();
//! assert_eq!(TabularProfile::uniform(&leduc).unwrap().len(), 288);
//!
//! let bigger = LadderGame::new(LadderRules::leduc().with_ranks(4)).unwrap();
//! assert_eq!(TabularProfile::uniform(&bigger).unwrap().len(), 504);
//! ```

use crate::PKError;
use crate::games::extensive::{ExtensiveGame, Turn};
use crate::games::leduc::LeducAction;

// ── LadderRules ──────────────────────────────────────────────────────────────

/// The dials. [`LadderGame::new`] checks them.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::games::ladder::LadderRules;
///
/// let rules = LadderRules::kuhn().with_ranks(13);
/// assert_eq!(rules.to_string(), "ranks 13, copies 1, board 0, ante 1, bets 1 and 1, cap 1");
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LadderRules {
    /// Ranks in the deck, 2 or more.
    pub ranks: u8,
    /// Cards of each rank, 1 or more.
    pub copies: u8,
    /// Public cards, 0 or 1. With 0 there is no round two.
    pub board_cards: u8,
    /// Chips each player puts in before the deal.
    pub ante: u32,
    /// Size of a bet, and of a raise, in round one.
    pub small_bet: u32,
    /// Size of a bet, and of a raise, in round two.
    pub big_bet: u32,
    /// Bets and raises allowed in one round, counted together.
    pub max_bets_per_round: u8,
}

impl LadderRules {
    /// Kuhn poker: three cards, no board, one bet of 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::kuhn().copies, 1);
    /// ```
    #[must_use]
    pub const fn kuhn() -> Self {
        LadderRules {
            ranks: 3,
            copies: 1,
            board_cards: 0,
            ante: 1,
            small_bet: 1,
            big_bet: 1,
            max_bets_per_round: 1,
        }
    }

    /// Leduc hold'em with the published bets, 2 and 4.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::leduc().board_cards, 1);
    /// ```
    #[must_use]
    pub const fn leduc() -> Self {
        LadderRules {
            ranks: 3,
            copies: 2,
            board_cards: 1,
            ante: 1,
            small_bet: 2,
            big_bet: 4,
            max_bets_per_round: 2,
        }
    }

    /// The same rules with `ranks` ranks.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::kuhn().with_ranks(5).ranks, 5);
    /// ```
    #[must_use]
    pub const fn with_ranks(self, ranks: u8) -> Self {
        LadderRules { ranks, ..self }
    }

    /// The same rules with `copies` cards of each rank.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::leduc().with_copies(4).copies, 4);
    /// ```
    #[must_use]
    pub const fn with_copies(self, copies: u8) -> Self {
        LadderRules { copies, ..self }
    }

    /// The same rules with `board_cards` public cards.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::leduc().with_board_cards(0).board_cards, 0);
    /// ```
    #[must_use]
    pub const fn with_board_cards(self, board_cards: u8) -> Self {
        LadderRules { board_cards, ..self }
    }

    /// The same rules with other bet sizes for the two rounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// let rules = LadderRules::leduc().with_bets(4, 8);
    /// assert_eq!((rules.small_bet, rules.big_bet), (4, 8));
    /// ```
    #[must_use]
    pub const fn with_bets(self, small_bet: u32, big_bet: u32) -> Self {
        LadderRules {
            small_bet,
            big_bet,
            ..self
        }
    }

    /// The same rules with at most `max_bets_per_round` bets and raises a round.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderRules;
    ///
    /// assert_eq!(LadderRules::leduc().with_max_bets_per_round(4).max_bets_per_round, 4);
    /// ```
    #[must_use]
    pub const fn with_max_bets_per_round(self, max_bets_per_round: u8) -> Self {
        LadderRules {
            max_bets_per_round,
            ..self
        }
    }

    fn deck_size(&self) -> u32 {
        u32::from(self.ranks) * u32::from(self.copies)
    }

    /// The most chips one player can put in, or `None` if it overflows.
    fn max_chips(&self) -> Option<u32> {
        let big_bet = if self.board_cards == 0 { 0 } else { self.big_bet };
        self.small_bet
            .checked_add(big_bet)?
            .checked_mul(u32::from(self.max_bets_per_round))?
            .checked_add(self.ante)
    }
}

/// Kuhn poker, the lowest rung.
impl Default for LadderRules {
    fn default() -> Self {
        LadderRules::kuhn()
    }
}

impl std::fmt::Display for LadderRules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ranks {}, copies {}, board {}, ante {}, bets {} and {}, cap {}",
            self.ranks, self.copies, self.board_cards, self.ante, self.small_bet, self.big_bet, self.max_bets_per_round
        )
    }
}

// ── LadderState ──────────────────────────────────────────────────────────────

/// A full position, both private cards included.
///
/// A rank is a number, and 0 is the lowest. The default state is the one before
/// the deal. [`LadderGame`] makes the rest.
///
/// # Domain
///
/// - **Role:** consistency boundary (DDD: aggregate)
/// - **Invariants:**
///   - only [`LadderGame`] makes a state after the deal
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::ExtensiveGame;
/// use pkcore::games::ladder::LadderGame;
/// use pkcore::games::leduc::LeducAction;
///
/// let game = LadderGame::default();
/// let (deal, _) = game.chance_outcomes(&game.root()).remove(0);
/// let bet = game.apply(&deal, LeducAction::Bet).unwrap();
/// assert_eq!(bet.chips(), [2, 1]);
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadderState {
    private: Option<[u8; 2]>,
    board: Option<u8>,
    rounds: [Vec<LeducAction>; 2],
    chips: [u32; 2],
}

impl LadderState {
    /// The private rank of `player`, or `None` before the deal or if there is
    /// no such player.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderState;
    ///
    /// assert_eq!(LadderState::default().rank(0), None);
    /// ```
    #[must_use]
    pub fn rank(&self, player: usize) -> Option<u8> {
        self.private?.get(player).copied()
    }

    /// The rank of the board card, or `None` until it is dealt.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderState;
    ///
    /// assert_eq!(LadderState::default().board(), None);
    /// ```
    #[must_use]
    pub fn board(&self) -> Option<u8> {
        self.board
    }

    /// Chips each player has put in, antes included. Zero before the deal.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::LadderState;
    ///
    /// assert_eq!(LadderState::default().chips(), [0, 0]);
    /// ```
    #[must_use]
    pub fn chips(&self) -> [u32; 2] {
        self.chips
    }

    /// The betting of the round in progress.
    fn round(&self) -> &[LeducAction] {
        &self.rounds[usize::from(self.board.is_some())]
    }

    /// The player to act if the round is still open. Player 0 opens each round.
    fn next_player(&self) -> usize {
        self.round().len() % 2
    }

    /// Who wins at showdown, or `None` for a split.
    fn showdown_winner(&self) -> Result<Option<usize>, PKError> {
        let private = self.private.ok_or(PKError::NotDealt)?;
        // A pair beats any high card, so compare "is it a pair" first.
        let [first, second] = private.map(|rank| (Some(rank) == self.board, rank));
        Ok(match first.cmp(&second) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        })
    }
}

// ── LadderInfoSet ────────────────────────────────────────────────────────────

/// What one player knows: their own rank, the board rank and all the betting.
///
/// # Domain
///
/// - **Role:** read model
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::ExtensiveGame;
/// use pkcore::games::ladder::LadderGame;
///
/// let game = LadderGame::default();
/// let (deal, _) = game.chance_outcomes(&game.root()).remove(0);
/// assert_eq!(game.info_set(&deal, 1).unwrap().to_string(), "1 []");
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LadderInfoSet {
    /// The player's own rank. 0 is the lowest.
    pub rank: u8,
    /// The board rank, once dealt.
    pub board: Option<u8>,
    /// The betting in round one, then in round two.
    pub rounds: [Vec<LeducAction>; 2],
}

impl std::fmt::Display for LadderInfoSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [first, second] = self.rounds.each_ref().map(|round| {
            let actions: Vec<String> = round.iter().map(ToString::to_string).collect();
            actions.join(", ")
        });
        write!(f, "{} [{first}]", self.rank)?;
        match self.board {
            Some(board) => write!(f, " board {board} [{second}]"),
            None => Ok(()),
        }
    }
}

// ── LadderGame ───────────────────────────────────────────────────────────────

/// The variant that one set of [`LadderRules`] describes.
///
/// Cards are dealt by rank, each with the odds of its cards. Thirteen ranks of
/// four copies is then 169 deals, not 2,652.
///
/// # Domain
///
/// - **Role:** specification
/// - **Invariants:**
///   - the deck has enough cards for both hands and the board
///   - both bet sizes and the bet cap are above zero
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::ExtensiveGame;
/// use pkcore::games::ladder::{LadderGame, LadderRules};
///
/// let game = LadderGame::new(LadderRules::leduc()).unwrap();
/// assert_eq!(game.chance_outcomes(&game.root()).len(), 9);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LadderGame {
    rules: LadderRules,
}

impl LadderGame {
    /// Builds the game for `rules`.
    ///
    /// # Errors
    ///
    /// - [`PKError::NotEnoughCards`] if there are fewer than two ranks, no
    ///   copies, or too few cards to deal
    /// - [`PKError::InvalidCardCount`] if there is more than one board card
    /// - [`PKError::InvalidBetSize`] if a bet size or the cap is zero, or if the
    ///   chips of one hand do not fit in a `u32`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::games::ladder::{LadderGame, LadderRules};
    ///
    /// assert!(LadderGame::new(LadderRules::kuhn()).is_ok());
    /// let one_rank = LadderRules::kuhn().with_ranks(1);
    /// assert_eq!(LadderGame::new(one_rank).unwrap_err(), PKError::NotEnoughCards);
    /// ```
    pub fn new(rules: LadderRules) -> Result<Self, PKError> {
        if rules.board_cards > 1 {
            return Err(PKError::InvalidCardCount);
        }
        if rules.ranks < 2 || rules.deck_size() < 2 + u32::from(rules.board_cards) {
            return Err(PKError::NotEnoughCards);
        }
        let is_zero = rules.small_bet == 0 || rules.big_bet == 0 || rules.max_bets_per_round == 0;
        if is_zero || rules.max_chips().is_none() {
            return Err(PKError::InvalidBetSize);
        }
        Ok(LadderGame { rules })
    }

    /// The rules in play.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::ladder::{LadderGame, LadderRules};
    ///
    /// assert_eq!(LadderGame::default().rules(), LadderRules::kuhn());
    /// ```
    #[must_use]
    pub fn rules(&self) -> LadderRules {
        self.rules
    }

    /// Each rank that can come next, with its odds, when `dealt` are gone.
    fn draws(&self, dealt: &[u8]) -> Vec<(u8, f64)> {
        let copies = u32::from(self.rules.copies);
        let left: Vec<(u8, u32)> = (0..self.rules.ranks)
            .map(|rank| {
                let gone: u32 = dealt.iter().map(|card| u32::from(*card == rank)).sum();
                (rank, copies.saturating_sub(gone))
            })
            .filter(|(_, cards)| *cards > 0)
            .collect();
        let total: u32 = left.iter().map(|(_, cards)| cards).sum();
        left.into_iter()
            .map(|(rank, cards)| (rank, f64::from(cards) / f64::from(total)))
            .collect()
    }
}

impl ExtensiveGame for LadderGame {
    type State = LadderState;
    /// Leduc's actions. The betting is the same.
    type Action = LeducAction;
    type InfoSet = LadderInfoSet;

    fn root(&self) -> LadderState {
        LadderState::default()
    }

    fn turn(&self, state: &LadderState) -> Turn {
        if state.private.is_none() {
            return Turn::Chance;
        }
        match state.round() {
            [.., LeducAction::Fold] => Turn::Terminal,
            [.., LeducAction::Call] | [LeducAction::Check, LeducAction::Check] => {
                if state.board.is_none() && self.rules.board_cards == 1 {
                    Turn::Chance
                } else {
                    Turn::Terminal
                }
            }
            _ => Turn::Player(state.next_player()),
        }
    }

    fn chance_outcomes(&self, state: &LadderState) -> Vec<(LadderState, f64)> {
        if self.turn(state) != Turn::Chance {
            return vec![];
        }
        if let Some(private) = state.private {
            return self
                .draws(&private)
                .into_iter()
                .map(|(rank, prob)| {
                    let mut next = state.clone();
                    next.board = Some(rank);
                    (next, prob)
                })
                .collect();
        }
        let mut deals = vec![];
        for (first, first_prob) in self.draws(&[]) {
            for (second, second_prob) in self.draws(&[first]) {
                let deal = LadderState {
                    private: Some([first, second]),
                    chips: [self.rules.ante; 2],
                    ..LadderState::default()
                };
                deals.push((deal, first_prob * second_prob));
            }
        }
        deals
    }

    /// The rank of each board card.
    fn public_outcomes(&self, state: &LadderState) -> Option<Vec<u32>> {
        let private = state.private?;
        (self.turn(state) == Turn::Chance).then(|| {
            self.draws(&private)
                .into_iter()
                .map(|(rank, _)| u32::from(rank))
                .collect()
        })
    }

    fn legal_actions(&self, state: &LadderState) -> Vec<LeducAction> {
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

    fn apply(&self, state: &LadderState, action: LeducAction) -> Result<LadderState, PKError> {
        if !self.legal_actions(state).contains(&action) {
            return Err(PKError::InvalidAction);
        }
        let player = state.next_player();
        let round = usize::from(state.board.is_some());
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

    fn info_set(&self, state: &LadderState, player: usize) -> Result<LadderInfoSet, PKError> {
        if player > 1 {
            return Err(PKError::InvalidPosition);
        }
        Ok(LadderInfoSet {
            rank: state.rank(player).ok_or(PKError::NotDealt)?,
            board: state.board,
            rounds: state.rounds.clone(),
        })
    }

    fn payoff(&self, state: &LadderState) -> Result<[f64; 2], PKError> {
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
mod games__ladder__tests {
    use super::*;
    use crate::games::extensive::{BestResponse, GamePath, ProfileValue, TabularProfile};
    use crate::games::kuhn::KuhnGame;
    use crate::games::leduc::LeducGame;
    use LeducAction::{Bet, Call, Check, Fold, Raise};

    struct Fixture;

    impl Fixture {
        fn kuhn() -> LadderGame {
            LadderGame::new(LadderRules::kuhn()).unwrap()
        }

        fn leduc() -> LadderGame {
            LadderGame::new(LadderRules::leduc()).unwrap()
        }

        fn deal(game: &LadderGame, private: [u8; 2]) -> LadderState {
            game.chance_outcomes(&game.root())
                .into_iter()
                .map(|(state, _)| state)
                .find(|state| [0, 1].map(|player| state.rank(player)) == private.map(Some))
                .unwrap()
        }

        fn reveal(game: &LadderGame, state: &LadderState, board: u8) -> LadderState {
            game.chance_outcomes(state)
                .into_iter()
                .map(|(child, _)| child)
                .find(|child| child.board() == Some(board))
                .unwrap()
        }

        fn play(game: &LadderGame, state: &LadderState, actions: &[LeducAction]) -> LadderState {
            actions
                .iter()
                .fold(state.clone(), |state, action| game.apply(&state, *action).unwrap())
        }

        /// Checks every state: odds sum to 1, payoffs sum to 0.
        fn check_every_state(game: &LadderGame) {
            let mut pending = vec![game.root()];
            while let Some(state) = pending.pop() {
                match game.turn(&state) {
                    Turn::Chance => {
                        let outcomes = game.chance_outcomes(&state);
                        let total: f64 = outcomes.iter().map(|(_, prob)| prob).sum();
                        assert!((total - 1.0).abs() < 1e-12, "{total} at {state:?}");
                        assert!(outcomes.iter().all(|(_, prob)| *prob > 0.0));
                        pending.extend(outcomes.into_iter().map(|(child, _)| child));
                    }
                    Turn::Player(_) => {
                        for action in game.legal_actions(&state) {
                            pending.push(game.apply(&state, action).unwrap());
                        }
                    }
                    Turn::Terminal => {
                        let [first, second] = game.payoff(&state).unwrap();
                        assert_eq!(first.to_bits(), (0.0 - second).to_bits(), "{state:?}");
                    }
                }
            }
        }

        /// The value and the best replies of even play: one wrong deal weight or
        /// payoff moves them.
        fn even_play<G: ExtensiveGame>(game: &G) -> [f64; 3] {
            let uniform = TabularProfile::uniform(game).unwrap();
            let gap = BestResponse::nash_gap(game, &uniform).unwrap();
            [
                ProfileValue::of(game, &uniform).unwrap()[0],
                gap.best_response[0],
                gap.best_response[1],
            ]
        }

        fn close(left: &[f64], right: &[f64], tolerance: f64) {
            for (one, other) in left.iter().zip(right) {
                assert!((one - other).abs() < tolerance, "{left:?} and {right:?}");
            }
        }
    }

    #[test]
    fn rules_name_the_two_known_games() {
        let kuhn = LadderRules::kuhn();
        assert_eq!((kuhn.ranks, kuhn.copies, kuhn.board_cards), (3, 1, 0));
        assert_eq!(
            (kuhn.ante, kuhn.small_bet, kuhn.big_bet, kuhn.max_bets_per_round),
            (1, 1, 1, 1)
        );
        let leduc = LadderRules::leduc();
        assert_eq!((leduc.ranks, leduc.copies, leduc.board_cards), (3, 2, 1));
        assert_eq!(
            (leduc.ante, leduc.small_bet, leduc.big_bet, leduc.max_bets_per_round),
            (1, 2, 4, 2)
        );
        assert_eq!(LadderRules::default(), kuhn);
        assert_eq!(LadderGame::default().rules(), kuhn);
    }

    #[test]
    fn each_dial_moves_only_its_own_field() {
        let base = LadderRules::leduc();
        assert_eq!(base.with_ranks(5), LadderRules { ranks: 5, ..base });
        assert_eq!(base.with_copies(4), LadderRules { copies: 4, ..base });
        assert_eq!(base.with_board_cards(0), LadderRules { board_cards: 0, ..base });
        assert_eq!(
            base.with_bets(3, 7),
            LadderRules {
                small_bet: 3,
                big_bet: 7,
                ..base
            }
        );
        assert_eq!(
            base.with_max_bets_per_round(3),
            LadderRules {
                max_bets_per_round: 3,
                ..base
            }
        );
    }

    #[test]
    fn rules_display_every_dial() {
        assert_eq!(
            LadderRules::leduc().to_string(),
            "ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 2"
        );
    }

    #[test]
    fn ladder_rejects_a_deck_too_small_to_deal() {
        let base = LadderRules::kuhn();
        for bad in [
            base.with_ranks(0),
            base.with_ranks(1).with_copies(4),
            base.with_copies(0),
            base.with_ranks(2).with_board_cards(1),
        ] {
            assert_eq!(LadderGame::new(bad).unwrap_err(), PKError::NotEnoughCards, "{bad:?}");
        }
        assert!(LadderGame::new(base.with_ranks(2)).is_ok());
        assert!(
            LadderGame::new(base.with_board_cards(1)).is_ok(),
            "three cards, three slots"
        );
    }

    #[test]
    fn ladder_rejects_a_second_board_card() {
        let rules = LadderRules::leduc().with_board_cards(2);
        assert_eq!(LadderGame::new(rules).unwrap_err(), PKError::InvalidCardCount);
    }

    #[test]
    fn ladder_rejects_bets_that_are_not_bets() {
        let base = LadderRules::leduc();
        for bad in [
            base.with_bets(0, 4),
            base.with_bets(2, 0),
            base.with_max_bets_per_round(0),
            base.with_bets(u32::MAX, 1),
            base.with_bets(1, u32::MAX),
            LadderRules { ante: u32::MAX, ..base },
        ] {
            assert_eq!(LadderGame::new(bad).unwrap_err(), PKError::InvalidBetSize, "{bad:?}");
        }
    }

    #[test]
    fn a_big_bet_that_is_never_made_does_not_count_as_chips() {
        assert!(LadderGame::new(LadderRules::kuhn().with_bets(1, u32::MAX)).is_ok());
    }

    #[test]
    fn ladder_kuhn_rung_matches_kuhn_info_sets() {
        let ladder = TabularProfile::uniform(&Fixture::kuhn()).unwrap();
        assert_eq!(ladder.len(), TabularProfile::uniform(&KuhnGame).unwrap().len());
        assert_eq!(ladder.len(), 12);
    }

    #[test]
    fn ladder_leduc_rung_has_288_info_sets() {
        assert_eq!(TabularProfile::uniform(&Fixture::leduc()).unwrap().len(), 288);
    }

    #[test]
    fn even_play_is_worth_the_same_as_in_the_named_games() {
        Fixture::close(
            &Fixture::even_play(&Fixture::kuhn()),
            &Fixture::even_play(&KuhnGame),
            1e-12,
        );
        Fixture::close(
            &Fixture::even_play(&Fixture::leduc()),
            &Fixture::even_play(&LeducGame::default()),
            1e-12,
        );
    }

    #[cfg(feature = "tabular")]
    #[test]
    fn ladder_rungs_have_the_value_of_the_named_games() {
        use crate::analysis::gto::solver_config::CfrVariant;
        use crate::analysis::tabular::TabularSolver;
        use crate::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};

        struct Solved;

        impl Solved {
            fn value<G: ExtensiveGame + Clone>(game: &G) -> f64 {
                let config = CfrConfig {
                    variant: CfrVariant::CfrPlus,
                    order: UpdateOrder::Alternating,
                };
                let mut solver = Cfr::new(game.clone(), config).unwrap();
                solver.run(200).unwrap();
                ProfileValue::of(game, &solver.average_profile()).unwrap()[0]
            }
        }

        // 200 iterations leave about 0.0003 on Kuhn and 0.005 on Leduc.
        let kuhn = Solved::value(&Fixture::kuhn());
        assert!((kuhn - Solved::value(&KuhnGame)).abs() < 0.001, "{kuhn}");
        assert!((kuhn + 1.0 / 18.0).abs() < 0.001, "{kuhn}");
        let leduc = Solved::value(&Fixture::leduc());
        assert!((leduc - Solved::value(&LeducGame::default())).abs() < 0.01, "{leduc}");
    }

    #[test]
    fn odds_sum_to_one_and_payoffs_to_zero_on_every_kind_of_rung() {
        for rules in [
            LadderRules::kuhn(),
            LadderRules::kuhn().with_board_cards(1),
            LadderRules::leduc(),
            LadderRules::leduc().with_board_cards(0),
            LadderRules::leduc().with_ranks(5).with_copies(4),
        ] {
            Fixture::check_every_state(&LadderGame::new(rules).unwrap());
        }
    }

    #[test]
    fn the_deal_is_by_rank_with_card_odds() {
        let full = LadderRules::leduc().with_ranks(13).with_copies(4);
        let game = LadderGame::new(full).unwrap();
        let deals = game.chance_outcomes(&game.root());
        assert_eq!(deals.len(), 169);
        // A pair: 4/52 × 3/51. Two ranks: 4/52 × 4/51.
        for (state, prob) in &deals {
            let second = if state.rank(0) == state.rank(1) { 3.0 } else { 4.0 };
            assert!((prob - 4.0 / 52.0 * second / 51.0).abs() < 1e-15);
        }
    }

    #[test]
    fn one_copy_of_each_rank_deals_no_pairs() {
        let game = Fixture::kuhn();
        let deals = game.chance_outcomes(&game.root());
        assert_eq!(deals.len(), 6);
        assert!(deals.iter().all(|(state, _)| state.rank(0) != state.rank(1)));
    }

    #[test]
    fn the_board_card_is_public() {
        let game = Fixture::leduc();
        let closed = Fixture::play(&game, &Fixture::deal(&game, [0, 2]), &[Check, Check]);
        assert_eq!(game.turn(&closed), Turn::Chance);
        assert_eq!(game.public_outcomes(&closed), Some(vec![0, 1, 2]));
        let odds: Vec<f64> = game.chance_outcomes(&closed).iter().map(|(_, prob)| *prob).collect();
        assert_eq!(odds, [0.25, 0.5, 0.25]);

        let pair = Fixture::play(&game, &Fixture::deal(&game, [0, 0]), &[Check, Check]);
        assert_eq!(game.public_outcomes(&pair), Some(vec![1, 2]), "both low cards are gone");
    }

    #[test]
    fn a_private_deal_and_a_decision_have_no_public_outcomes() {
        let game = Fixture::leduc();
        assert_eq!(game.public_outcomes(&game.root()), None);
        assert_eq!(game.public_outcomes(&Fixture::deal(&game, [0, 2])), None);
    }

    #[test]
    fn a_game_with_no_board_ends_after_one_round() {
        let game = LadderGame::new(LadderRules::leduc().with_board_cards(0)).unwrap();
        let end = Fixture::play(&game, &Fixture::deal(&game, [0, 2]), &[Bet, Raise, Call]);
        assert_eq!(game.turn(&end), Turn::Terminal);
        assert_eq!(game.payoff(&end).unwrap(), [-5.0, 5.0]);
    }

    #[test]
    fn a_pair_with_the_board_beats_a_higher_card() {
        let game = Fixture::leduc();
        let closed = Fixture::play(&game, &Fixture::deal(&game, [0, 2]), &[Check, Check]);
        let paired = Fixture::play(&game, &Fixture::reveal(&game, &closed, 0), &[Bet, Call]);
        assert_eq!(game.payoff(&paired).unwrap(), [5.0, -5.0]);
        let missed = Fixture::play(&game, &Fixture::reveal(&game, &closed, 1), &[Bet, Call]);
        assert_eq!(game.payoff(&missed).unwrap(), [-5.0, 5.0]);
    }

    #[test]
    fn ladder_tie_splits_the_pot() {
        let game = LadderGame::new(LadderRules::leduc().with_board_cards(0)).unwrap();
        let tie = Fixture::play(&game, &Fixture::deal(&game, [1, 1]), &[Bet, Call]);
        assert_eq!(game.payoff(&tie).unwrap(), [0.0, 0.0]);
    }

    #[test]
    fn a_fold_loses_only_what_is_in() {
        let game = Fixture::leduc();
        let deal = Fixture::deal(&game, [2, 0]);
        let first_folds = Fixture::play(&game, &deal, &[Check, Bet, Fold]);
        assert_eq!(game.payoff(&first_folds).unwrap(), [-1.0, 1.0]);
        let second_folds = Fixture::play(&game, &deal, &[Bet, Raise]);
        assert_eq!(
            game.payoff(&game.apply(&second_folds, Fold).unwrap()).unwrap(),
            [-3.0, 3.0]
        );
    }

    #[test]
    fn the_cap_stops_the_raises() {
        let game = LadderGame::new(LadderRules::leduc().with_max_bets_per_round(3)).unwrap();
        let deal = Fixture::deal(&game, [0, 2]);
        assert_eq!(game.legal_actions(&deal), [Check, Bet]);
        let twice = Fixture::play(&game, &deal, &[Bet, Raise]);
        assert_eq!(game.legal_actions(&twice), [Fold, Call, Raise]);
        let capped = game.apply(&twice, Raise).unwrap();
        assert_eq!(capped.chips(), [7, 5]);
        assert_eq!(game.legal_actions(&capped), [Fold, Call]);
        assert_eq!(game.apply(&capped, Raise), Err(PKError::InvalidAction));
    }

    #[test]
    fn a_question_at_the_wrong_time_is_an_error() {
        let game = Fixture::leduc();
        let root = game.root();
        let deal = Fixture::deal(&game, [0, 2]);
        assert_eq!(game.info_set(&root, 0), Err(PKError::NotDealt));
        assert_eq!(game.info_set(&deal, 2), Err(PKError::InvalidPosition));
        assert_eq!(game.payoff(&deal), Err(PKError::InvalidAction));
        assert_eq!(game.apply(&root, Check), Err(PKError::InvalidAction));
        assert!(game.chance_outcomes(&deal).is_empty());
        assert!(game.legal_actions(&root).is_empty());
        assert_eq!((root.rank(0), deal.rank(2), deal.board()), (None, None, None));
    }

    #[test]
    fn an_info_set_hides_the_other_card() {
        let game = Fixture::leduc();
        let one = Fixture::play(&game, &Fixture::deal(&game, [0, 1]), &[Bet]);
        let other = Fixture::play(&game, &Fixture::deal(&game, [2, 1]), &[Bet]);
        assert_eq!(game.info_set(&one, 1), game.info_set(&other, 1));
        assert_ne!(game.info_set(&one, 0), game.info_set(&other, 0));
    }

    #[test]
    fn an_info_set_displays_cards_and_betting() {
        let game = Fixture::leduc();
        let closed = Fixture::play(&game, &Fixture::deal(&game, [0, 2]), &[Check, Check]);
        assert_eq!(game.info_set(&closed, 0).unwrap().to_string(), "0 [Check, Check]");
        let bet = Fixture::play(&game, &Fixture::reveal(&game, &closed, 1), &[Bet]);
        assert_eq!(
            game.info_set(&bet, 1).unwrap().to_string(),
            "2 [Check, Check] board 1 [Bet]"
        );
    }

    #[test]
    fn a_path_plays_the_ladder() {
        // The first deal is ranks 0 and 1. Bet, fold.
        let game = Fixture::kuhn();
        let end = GamePath::state(&game, &[0, 1, 0]).unwrap();
        assert_eq!(game.payoff(&end).unwrap(), [1.0, -1.0]);
    }
}
