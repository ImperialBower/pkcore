//! The poker table engine.
//!
//! Mutation goes through `&mut self`, so the borrow checker — not a runtime
//! `RefCell` — decides who may change the table and when.
//!
//! Until EPIC-83 this sat beside `TableCelled`, an interior-mutability twin
//! built on `Cell` / `RefCell` / `BintCell` / `CardsCell`. That engine is gone;
//! `docs/analysis/ANALYSIS_TableCelled_vs_Table.md` is the retrospective.

use crate::analysis::case_eval::CaseEval;
use crate::analysis::eval::Eval;
use crate::arrays::five::Five;
use crate::arrays::four::Four;
use crate::arrays::seven::Seven;
use crate::arrays::sliced::BoxedCards;
use crate::arrays::two::Two;
use crate::bard::Bard;
use crate::card::Card;
use crate::cards::Cards;
use crate::casino::action::TableAction;
use crate::casino::equity::seat_equity::SeatEquity;
use crate::casino::equity::seatbit::Seatbit;
use crate::casino::equity::table_equity::TableEquity;
use crate::casino::game::ForcedBets;
use crate::casino::tda::Tda;
use crate::casino::winnings::{PotWin, Winnings};
use crate::games::betting_structure::{BetTier, BettingStructure};
use crate::games::omaha::OmahaHigh;
use crate::games::razz::california::California;
use crate::games::{GameFamily, GamePhase, GameType};
use crate::play::board::Board;
use crate::play::game::Game;
use crate::play::hole_cards::HoleCards;
use crate::play::stages::flop_eval::FlopEval;
use crate::play::stages::turn_eval::TurnEval;
use crate::play::visibility::Visibility;
use crate::{PKError, Pile};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use uuid::Uuid;

mod actions;
mod player;
mod seat;
mod seats;
pub mod snapshot;
mod transition;

pub use player::Player;
pub use seat::Seat;
pub use seats::Seats;
pub use snapshot::{BettingState, SNAPSHOT_VERSION, SeatState, TableState};

/// EPIC-32 Phase 5: discriminates Stud-family first-to-act selection.
/// `HighStud` picks the seat with the *best* visible hand (used by Stud
/// Hi on 4th+); `LowRazz` picks the seat with the *worst* visible hand
/// (used by Razz, EPIC-33).
///
/// # Domain
///
/// - **Role:** value object
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VisibleHandMode {
    HighStud,
    LowRazz,
}

// ── Table ───────────────────────────────────────────────────────────────

/// A poker table that uses traditional `&mut self` mutability instead of
/// interior mutability.
///
/// All mutating methods take `&mut self`. The borrow checker enforces that you
/// cannot hold a reference into `self.seats` while also calling `&mut self`
/// methods — use explicit scoping or extract values before calling further
/// methods.
///
/// # Domain
///
/// - **Role:** consistency boundary (DDD: aggregate)
/// - **Invariants:**
///   - INV-1: chips are conserved across a hand (`audit_chip_total`)
///   - INV-2: every action in `legal_actions` is accepted by `apply_action`
///   - INV-3: raise count is capped per street under fixed limit
///   - INV-4: street counters reset at each street
///   - INV-50: no voluntary action is accepted when no seat owes one (`NoActionPending`)
///   - INV-51: a seat gated by TDA 47-A cannot raise, however the raise is spelled (`BettingNotReopened`)
///   - INV-52: a full-stack `Bet` or `Raise` obeys the structure ceiling unless the stack is under it
///
/// # Examples
///
/// ```
/// use pkcore::casino::table::Table;
/// use pkcore::casino::game::ForcedBets;
/// use pkcore::casino::table::{Player, Seat, Seats};
///
/// let seats = Seats::new(vec![
///     Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
///     Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
/// ]);
/// let table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
/// assert_eq!(2, table.seats.size());
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Table {
    pub id: Uuid,
    pub name: String,
    pub game: GameType,
    pub forced: ForcedBets,
    pub phase: GamePhase,
    pub seats: Seats,
    /// Current dealer button position (0-based seat index).
    pub button: u8,
    pub deck: Cards,
    pub board: Cards,
    pub muck: Cards,
    pub pot: usize,
    /// Current highest bet this street.
    pub bet: usize,
    pub raise_increment: usize,
    /// Every event since the table opened, for every hand, not only this one.
    pub event_log: Vec<TableAction>,
    /// Total chips in the system (seats + bets + pot) snapshotted at the start
    /// of each hand by [`act_forced_bets`](Table::act_forced_bets).
    /// Compared against the post-distribution total in
    /// [`end_hand`](Table::end_hand) to detect chip conservation failures.
    pub hand_chip_total: usize,
    /// Hole cards as dealt at the start of the hand, keyed by seat index.
    /// Populated by [`deal_cards_to_seats`](Table::deal_cards_to_seats)
    /// and [`inject_hole_cards`](Table::inject_hole_cards); cleared by
    /// [`reset`](Table::reset). Survives folds so hand histories always
    /// have complete hole card data for every player.
    pub dealt_hole_cards: HashMap<u8, BoxedCards>,
    /// Betting structure (no-limit / pot-limit / fixed-limit) introduced by
    /// EPIC-29 Phase 7. NLHE always carries [`BettingStructure::NoLimit`];
    /// per-variant constructors in EPIC-30 / EPIC-31 / EPIC-32 / EPIC-33
    /// will set this to the variant's structure at table construction.
    pub betting: BettingStructure,
    /// Number of raises that have occurred on the current betting street
    /// (EPIC-30 Phase 2). Reset to 0 at every street boundary
    /// ([`bring_it_in`](Table::bring_it_in)) and at every fresh hand
    /// ([`reset`](Table::reset)). Used by Fixed-Limit variants to
    /// enforce the per-street raise cap; `NoLimit` and `PotLimit` ignore it.
    pub raises_this_street: u8,
    /// In-turn voluntary actions taken on the current betting street
    /// (`DEFECT_009`, TDA 2024 Rule 36). Forced posts such as blinds, antes, and the
    /// stud bring-in, do **not** count. Reset alongside
    /// [`raises_this_street`](Table::raises_this_street) at both the street
    /// boundary ([`bring_it_in`](Table::bring_it_in)) and the hand boundary
    /// ([`reset`](Table::reset)). Read only through
    /// [`substantial_action`](Table::substantial_action).
    pub actions_this_street: u8,
    /// The subset of [`actions_this_street`](Table::actions_this_street) that
    /// put chips in the pot: bet, call, raise and all-in. Checks and folds do
    /// not. This is the whole content of Rule 36's clause A, which
    /// `raises_this_street` cannot express because it counts raises only.
    pub chip_actions_this_street: u8,
    /// Blind money owed but never posted this hand; the gap between
    /// [`forced`](Table::forced) and what the blind seats could actually put up
    /// (`DEFECT_012`, TDA 2024 Rule 54-B). A short all-in blind contributes its
    /// shortfall; a dead blind would contribute the whole amount, once
    /// `DEFECT_008` D8-4 makes dead blinds reachable.
    ///
    /// Accumulated by the two blind-posting paths and cleared at the hand
    /// boundary ([`reset`](Table::reset)), never at a street boundary, because
    /// it describes the hand's blinds rather than the current street. Read only
    /// through [`pot_limit_pot`](Table::pot_limit_pot).
    pub blind_shortfall: usize,
}

impl Table {
    /// A No Limit Hold'em table whose deck is replaced by `dealt`, in order.
    ///
    /// This is how a *known* hand is set up — a replayed hand history, or a
    /// fixture that must produce a specific board. Every deal comes off
    /// `dealt` from the top, so the caller controls exactly which cards land
    /// where, burn cards included.
    ///
    /// Ported from `TableCelled::nlh_primed` by EPIC-83.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::cards::Cards;
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::prelude::Forgiving;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("Ann".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("Bo".to_string(), 1_000)),
    /// ]);
    /// let primed = Cards::forgiving_from_str("A♠ K♠ Q♠ J♠");
    ///
    /// let table = Table::nlh_primed(seats, &primed, ForcedBets::new(50, 100));
    ///
    /// assert_eq!(4, table.deck.len(), "only the primed cards are in the deck");
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn nlh_primed(seats: Seats, dealt: &Cards, forced: ForcedBets) -> Self {
        Self::nlh_primed_with_id(seats, dealt, forced, Uuid::new_v4())
    }

    /// [`Self::nlh_primed`] with a caller-supplied table `id`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::cards::Cards;
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::prelude::Forgiving;
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::nlh_primed_with_id(seats, &Cards::forgiving_from_str("A♠ K♠"), ForcedBets::new(50, 100), id);
    /// assert_eq!(id, t.id);
    /// ```
    #[must_use]
    pub fn nlh_primed_with_id(seats: Seats, dealt: &Cards, forced: ForcedBets, id: Uuid) -> Self {
        let mut table = Table::nlh_from_seats_with_id(seats, forced, id);
        table.deck = dealt.clone();
        table
    }

    /// Constructs a No-Limit Hold'em table from an existing `Seats`.
    ///
    /// The deck is initialised as a standard 52-card deck with any cards
    /// already held by seated players removed.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("V".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("W".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(0, t.pot);
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn nlh_from_seats(seats: Seats, forced: ForcedBets) -> Self {
        Self::nlh_from_seats_with_id(seats, forced, Uuid::new_v4())
    }

    /// [`Self::nlh_from_seats`] with a caller-supplied table `id`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::nlh_from_seats_with_id(seats, ForcedBets::new(50, 100), id);
    /// assert_eq!(id, t.id);
    /// ```
    #[must_use]
    pub fn nlh_from_seats_with_id(seats: Seats, forced: ForcedBets, id: Uuid) -> Self {
        Self::from_seats_with_id(seats, GameType::NoLimitHoldem, forced, id)
    }

    /// Constructs a Fixed-Limit Hold'em table (EPIC-30 Phase 4).
    ///
    /// The convention is: small blind = `small_bet / 2`, big blind =
    /// `small_bet`. The first two streets (preflop, flop) bet and raise in
    /// `small_bet` increments; the turn and river bet in `big_bet`
    /// increments. `raise_cap` is the number of raises permitted per
    /// street after the opening bet (typical: 3, giving a "4-bet cap").
    ///
    /// For tables where the SB isn't exactly half the `small_bet`, call
    /// [`Self::from_seats`] directly with a custom `ForcedBets` and then
    /// assign `table.betting`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::games::GameType;
    /// use pkcore::games::betting_structure::BettingStructure;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::limit_holdem_from_seats(seats, 100, 200, 3);
    /// assert_eq!(GameType::LimitHoldem, t.game);
    /// assert_eq!(50, t.forced.small_blind);
    /// assert_eq!(100, t.forced.big_blind);
    /// assert!(matches!(
    ///     t.betting,
    ///     BettingStructure::FixedLimit { small_bet: 100, big_bet: 200, raise_cap: 3 }
    /// ));
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn limit_holdem_from_seats(seats: Seats, small_bet: usize, big_bet: usize, raise_cap: u8) -> Self {
        Self::limit_holdem_from_seats_with_id(seats, small_bet, big_bet, raise_cap, Uuid::new_v4())
    }

    /// [`Self::limit_holdem_from_seats`] with a caller-supplied table `id`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::limit_holdem_from_seats_with_id(seats, 100, 200, 3, id);
    /// assert_eq!(id, t.id);
    /// ```
    #[must_use]
    pub fn limit_holdem_from_seats_with_id(
        seats: Seats,
        small_bet: usize,
        big_bet: usize,
        raise_cap: u8,
        id: Uuid,
    ) -> Self {
        let forced = ForcedBets::new(small_bet / 2, small_bet);
        let mut t = Self::from_seats_with_id(seats, GameType::LimitHoldem, forced, id);
        t.betting = BettingStructure::FixedLimit {
            small_bet,
            big_bet,
            raise_cap,
        };
        t
    }

    /// Constructs a Pot-Limit Omaha (Hi) table (EPIC-31 Phase 3).
    ///
    /// 4 hole cards per player (resized automatically by
    /// [`Self::from_seats`] per EPIC-31 Phase 1); 5-card community board
    /// (flop/turn/river); blinds posted at construction-time amounts.
    /// `BettingStructure::PotLimit` is set via `GameType::PLO.betting()` —
    /// no override required. Showdown uses
    /// [`crate::games::omaha::OmahaHigh`]'s must-use-2 + must-use-3 rule
    /// via the Omaha-family dispatch in `showdown_*`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::games::GameType;
    /// use pkcore::games::betting_structure::BettingStructure;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::plo_from_seats(seats, (5, 10));
    /// assert_eq!(GameType::PLO, t.game);
    /// assert_eq!(5, t.forced.small_blind);
    /// assert_eq!(10, t.forced.big_blind);
    /// assert_eq!(BettingStructure::PotLimit, t.betting);
    /// // Seats are pre-allocated for 4 hole cards (EPIC-31 Phase 1).
    /// assert_eq!(4, t.seats.get_seat(0).unwrap().cards.len());
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn plo_from_seats(seats: Seats, blinds: (usize, usize)) -> Self {
        Self::plo_from_seats_with_id(seats, blinds, Uuid::new_v4())
    }

    /// [`Self::plo_from_seats`] with a caller-supplied table `id`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::plo_from_seats_with_id(seats, (5, 10), id);
    /// assert_eq!(id, t.id);
    /// ```
    #[must_use]
    pub fn plo_from_seats_with_id(seats: Seats, blinds: (usize, usize), id: Uuid) -> Self {
        let forced = ForcedBets::new(blinds.0, blinds.1);
        Self::from_seats_with_id(seats, GameType::PLO, forced, id)
    }

    /// Constructs a Seven-Card Stud Hi table (EPIC-32 Phase 6).
    ///
    /// Stud Hi uses fixed-limit betting with separate small-bet and
    /// big-bet tiers (the latter applies from 5th street onward). Antes
    /// are posted by every active seat at the start of every hand
    /// ([`Self::act_forced_bets`] dispatches on `GameFamily::StudHi`).
    /// The bring-in is posted by the lowest upcard after 3rd street is
    /// dealt ([`Self::act_bring_in`]); session-level dispatch routes the
    /// hand-loop accordingly.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::games::GameType;
    /// use pkcore::games::betting_structure::BettingStructure;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap();
    /// assert_eq!(GameType::StudHi, t.game);
    /// assert_eq!(2, t.forced.ante);
    /// assert_eq!(5, t.forced.bring_in);
    /// assert!(matches!(
    ///     t.betting,
    ///     BettingStructure::FixedLimit { small_bet: 20, big_bet: 40, raise_cap: 3 }
    /// ));
    /// // Seats pre-allocated for 7 hole cards.
    /// assert_eq!(7, t.seats.get_seat(0).unwrap().cards.len());
    /// ```
    ///
    /// # Errors
    ///
    /// [`PKError::TooManyPlayers`] if `seats` holds more than
    /// [`Self::MAX_STUD_SEATS`]. Nine-handed stud needs 54 cards to reach 6th
    /// street and 63 to reach 7th, against a 52-card deck, so the table could
    /// never be dealt (`DEFECT_018`).
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn stud_hi_from_seats(
        seats: Seats,
        ante: usize,
        bring_in: usize,
        small_bet: usize,
        big_bet: usize,
    ) -> Result<Self, PKError> {
        Self::stud_hi_from_seats_with_id(seats, ante, bring_in, small_bet, big_bet, Uuid::new_v4())
    }

    /// [`Self::stud_hi_from_seats`] with a caller-supplied table `id`.
    ///
    /// # Errors
    ///
    /// [`PKError::TooManyPlayers`] if `seats` holds more than
    /// [`Self::MAX_STUD_SEATS`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::stud_hi_from_seats_with_id(seats, 2, 5, 20, 40, id).unwrap();
    /// assert_eq!(id, t.id);
    /// ```
    pub fn stud_hi_from_seats_with_id(
        seats: Seats,
        ante: usize,
        bring_in: usize,
        small_bet: usize,
        big_bet: usize,
        id: Uuid,
    ) -> Result<Self, PKError> {
        Self::stud_family_from_seats(seats, GameType::StudHi, ante, bring_in, small_bet, big_bet, id)
    }

    /// Largest stud/Razz field a single 52-card deck can serve.
    ///
    /// Eight players need 56 individual cards for seven streets, which is why
    /// [`Self::deal_stud_street`] falls back to a shared 7th-street community
    /// card at this size. Nine players run dry two streets earlier, and no
    /// community card can rescue that (`DEFECT_018`).
    pub const MAX_STUD_SEATS: usize = 8;

    /// Shared body for the two stud-family constructors.
    fn stud_family_from_seats(
        seats: Seats,
        game: GameType,
        ante: usize,
        bring_in: usize,
        small_bet: usize,
        big_bet: usize,
        id: Uuid,
    ) -> Result<Self, PKError> {
        if seats.size() as usize > Self::MAX_STUD_SEATS {
            return Err(PKError::TooManyPlayers);
        }
        let forced = ForcedBets::new_with_ante_and_bring_in(0, 0, ante, bring_in);
        let mut t = Self::from_seats_with_id(seats, game, forced, id);
        t.betting = BettingStructure::FixedLimit {
            small_bet,
            big_bet,
            raise_cap: 3,
        };
        Ok(t)
    }

    /// Constructs a Razz table (EPIC-33 Phase 3). Razz is Seven-Card
    /// Stud with A-5 lowball at showdown and **highest** upcard paying
    /// the bring-in. The engine and dealing semantics are identical to
    /// Stud Hi — the variant-specific dispatch lives in
    /// [`Self::act_bring_in`], `first_to_act_razz`, and
    /// `razz_river_case_eval`.
    ///
    /// Identical signature and body to [`Self::stud_hi_from_seats`]
    /// except the `GameType::Razz` tag drives all the family-aware
    /// dispatch points.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::games::GameType;
    /// use pkcore::games::betting_structure::BettingStructure;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::razz_from_seats(seats, 2, 5, 20, 40).unwrap();
    /// assert_eq!(GameType::Razz, t.game);
    /// assert_eq!(2, t.forced.ante);
    /// assert_eq!(5, t.forced.bring_in);
    /// assert!(matches!(
    ///     t.betting,
    ///     BettingStructure::FixedLimit { small_bet: 20, big_bet: 40, raise_cap: 3 }
    /// ));
    /// // Seats pre-allocated for 7 hole cards.
    /// assert_eq!(7, t.seats.get_seat(0).unwrap().cards.len());
    /// ```
    ///
    /// # Errors
    ///
    /// [`PKError::TooManyPlayers`] if `seats` holds more than
    /// [`Self::MAX_STUD_SEATS`] (`DEFECT_018`).
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn razz_from_seats(
        seats: Seats,
        ante: usize,
        bring_in: usize,
        small_bet: usize,
        big_bet: usize,
    ) -> Result<Self, PKError> {
        Self::razz_from_seats_with_id(seats, ante, bring_in, small_bet, big_bet, Uuid::new_v4())
    }

    /// [`Self::razz_from_seats`] with a caller-supplied table `id`.
    ///
    /// # Errors
    ///
    /// [`PKError::TooManyPlayers`] if `seats` holds more than
    /// [`Self::MAX_STUD_SEATS`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::razz_from_seats_with_id(seats, 2, 5, 20, 40, id).unwrap();
    /// assert_eq!(id, t.id);
    /// ```
    pub fn razz_from_seats_with_id(
        seats: Seats,
        ante: usize,
        bring_in: usize,
        small_bet: usize,
        big_bet: usize,
        id: Uuid,
    ) -> Result<Self, PKError> {
        Self::stud_family_from_seats(seats, GameType::Razz, ante, bring_in, small_bet, big_bet, id)
    }

    /// Generic table constructor parameterised by [`GameType`] (EPIC-29
    /// Phase 8). Per-variant epics (EPIC-30 FLHE, EPIC-31 PLO, EPIC-32
    /// Stud Hi, EPIC-33 Razz) add thin wrappers (`limit_holdem_from_seats`,
    /// `plo_from_seats`, `stud_hi_from_seats`, `razz_from_seats`) that
    /// delegate to this constructor.
    ///
    /// The deck is initialised as a standard 52-card deck with any cards
    /// already held by seated players removed. The `betting` field is
    /// initialised from `game.betting()`; variant constructors that want
    /// concrete fixed-limit bet sizes can override afterward.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::games::GameType;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::from_seats(seats, GameType::NoLimitHoldem, ForcedBets::new(50, 100));
    /// assert_eq!(GameType::NoLimitHoldem, t.game);
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fixes 1a and 8: a random id reads OS
    // entropy, so this shim needs `entropy`. The `_with_id` twin is the kernel path.
    #[cfg(feature = "entropy")]
    pub fn from_seats(seats: Seats, game: GameType, forced: ForcedBets) -> Self {
        Self::from_seats_with_id(seats, game, forced, Uuid::new_v4())
    }

    /// [`Table::from_seats`] with a caller-supplied table `id`, which becomes
    /// both `Table::id` and the event log's opening [`TableAction::TableOpen`].
    ///
    /// The deterministic constructor: `from_seats` is this with a random v4
    /// id, which reads OS entropy. With fixed seat ids (see
    /// [`Player::with_id`]) the same inputs give an equal `Table`.
    ///
    /// # Domain
    ///
    /// - **Role:** creator (DDD: factory)
    /// - **Inputs:**
    ///   - seats: fact
    ///   - game: selection
    ///   - forced: selection
    ///   - id: entropy
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::action::TableAction;
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::games::GameType;
    /// use uuid::Uuid;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 5_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 5_000)),
    /// ]);
    /// let id = Uuid::from_u128(42);
    /// let t = Table::from_seats_with_id(seats, GameType::NoLimitHoldem, ForcedBets::new(50, 100), id);
    /// assert_eq!(id, t.id);
    /// assert_eq!(Some(&TableAction::TableOpen(id)), t.event_log.first());
    /// ```
    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fix 1a: the id-taking constructor, so equal inputs give an equal `Table`.
    pub fn from_seats_with_id(mut seats: Seats, game: GameType, forced: ForcedBets, id: Uuid) -> Self {
        let mut event_log = Vec::new();
        event_log.push(TableAction::TableOpen(id));

        let mut deck = Cards::deck();

        for (i, seat) in seats.0.iter().enumerate() {
            if !seat.is_empty() {
                let Ok(num) = u8::try_from(i) else { continue };
                event_log.push(TableAction::PlayerSeated(num, seat.player.id));
                if seat.cards.has_cards() {
                    let hole = seat.cards.cards();
                    for card in hole.clone() {
                        deck.remove(&card);
                    }
                    event_log.push(TableAction::Dealt(num, Bard::from(hole)));
                }
            }
        }

        // EPIC-31 Phase 1: resize each seat's blank-card storage to match
        // `game.cards_per_player()`. `Seat::new` and `Default` both
        // hardcode `BoxedCards::blanks(2)`, which works for Holdem-family
        // variants but causes `deal_card_to_seat` to fail with
        // `PKError::NoBlankSlots` for PLO (4 cards) and Stud/Razz (7).
        // Seats with pre-dealt cards (used by hand-history replay and the
        // deck-removal path above) are preserved.
        let cards_per = game.cards_per_player() as usize;
        for seat in &mut seats.0 {
            if !seat.is_empty() && !seat.cards.has_cards() && seat.cards.len() != cards_per {
                seat.cards = BoxedCards::blanks(cards_per);
            }
        }

        let name = format!("{game} Table");
        // `GameType` has no bet sizes. Limit Hold'em takes them from the big
        // blind: a small bet of one, a big bet of two (`DEFECT_073`).
        let betting = match (game, game.betting()) {
            (GameType::LimitHoldem, BettingStructure::FixedLimit { raise_cap, .. }) => BettingStructure::FixedLimit {
                small_bet: forced.big_blind,
                big_bet: forced.big_blind.saturating_mul(2),
                raise_cap,
            },
            (_, betting) => betting,
        };

        Table {
            id,
            name,
            game,
            forced,
            phase: GamePhase::NewHand,
            seats,
            button: 0,
            deck,
            board: Cards::default(),
            muck: Cards::default(),
            pot: 0,
            bet: 0,
            raise_increment: 0,
            event_log,
            hand_chip_total: 0,
            dealt_hole_cards: HashMap::new(),
            betting,
            raises_this_street: 0,
            actions_this_street: 0,
            chip_actions_this_street: 0,
            blind_shortfall: 0,
        }
    }

    // ── Seat helpers ──────────────────────────────────────────────────────────

    /// Returns the first occupied seat at or after `start`, wrapping around.
    ///
    /// Unlike `next_occupied_seat_after`, this includes `start` itself in the
    /// search — used for heads-up where the button seat is the small blind.
    fn occupied_seat_at_or_after(&self, start: u8) -> u8 {
        let size = self.seats.0.len();
        if size == 0 {
            return 0;
        }
        for step in 0..size {
            let idx = u8::try_from((start as usize + step) % size).unwrap_or(0);
            if self.seats.get_seat(idx).is_some_and(|s| !s.is_empty()) {
                return idx;
            }
        }
        start
    }

    /// Returns the number of seats that hold a player, ignoring empty ones.
    ///
    /// Distinct from `self.seats.size()`, which counts the physical chairs.
    /// The gap between the two is what a dead button (TDA 2024 Rule 32) opens
    /// up, and the reason the two counts drive different rules: blinds are
    /// derived from positions, while the heads-up rules turn on the head
    /// count.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    ///
    /// let live = |name: &str| Seat::new(Player::new_with_chips(name.to_string(), 5_000));
    /// let seats = Seats::new(vec![live("A"), Seat::default(), live("C")]);
    /// let table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    ///
    /// assert_eq!(3, table.seats.size(), "three chairs");
    /// assert_eq!(2, table.count_occupied_seats(), "two of them have players");
    /// ```
    #[must_use]
    pub fn count_occupied_seats(&self) -> usize {
        self.seats.count_occupied() as usize
    }

    /// Returns the index of the Nth occupied seat after `start`, wrapping. Zero
    /// steps is `start` itself.
    #[must_use]
    pub fn next_occupied_seat_after(&self, start: u8, n: usize) -> u8 {
        let size = self.seats.0.len();
        if size == 0 {
            return 0;
        }
        if n == 0 {
            return start;
        }
        let occupied: Vec<u8> = (1..=size)
            .filter_map(|step| {
                let idx = (start as usize + step) % size;
                let idx_u8 = u8::try_from(idx).ok()?;
                let seat = self.seats.get_seat(idx_u8)?;
                if seat.is_empty() { None } else { Some(idx_u8) }
            })
            .collect();
        if occupied.is_empty() {
            return u8::try_from((start as usize + n) % size).unwrap_or(0);
        }
        let idx = (n - 1) % occupied.len();
        occupied[idx]
    }

    /// Seat index that **owes** the small blind — TDA 2024 Rule 32
    /// (`DEFECT_013`).
    ///
    /// In full-ring play this is the seat one step clockwise of the button **by
    /// position**, occupied or not. Under a dead button that seat may be
    /// vacant, in which case the small blind is *dead* and never posted: see
    /// [`is_small_blind_dead`](Table::is_small_blind_dead). The returned index
    /// is still the position that owed it, because that is what the pot
    /// calculation of Rule 54-B needs to know.
    ///
    /// In heads-up (≤2 occupied seats) the button/dealer is the small blind per
    /// Rule 34-B, and the walk to an occupied seat is kept — heads-up has no
    /// dead blind to model.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// // Full-ring: SB is seat 1 (one step after button at 0).
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("C".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(1, t.determine_small_blind());
    ///
    /// // Heads-up: button (seat 0) IS the small blind.
    /// let hu_seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t2 = Table::nlh_from_seats(hu_seats, ForcedBets::new(50, 100));
    /// assert_eq!(0, t2.determine_small_blind());
    /// ```
    #[must_use]
    pub fn determine_small_blind(&self) -> u8 {
        if self.count_occupied_seats() <= 2 {
            // Heads-up rule (TDA 34-B): the button/dealer is the small blind.
            self.occupied_seat_at_or_after(self.button)
        } else {
            // TDA 32: by position. No walk — an empty seat here means a dead
            // small blind, which is exactly what the rule asks for.
            self.seat_offset_from_button(1)
        }
    }

    /// The seat `offset` steps clockwise of the button **by raw index**,
    /// wrapping. Unlike [`next_occupied_seat_after`](Table::next_occupied_seat_after)
    /// this does not skip empty seats, which is the whole point of a dead
    /// button (TDA 2024 Rule 32).
    #[must_use]
    fn seat_offset_from_button(&self, offset: usize) -> u8 {
        let size = self.seats.0.len();
        if size == 0 {
            return 0;
        }
        u8::try_from((self.button as usize + offset) % size).unwrap_or(0)
    }

    /// TDA 2024 Rule 32 — is the small blind **dead** this hand?
    ///
    /// True when the seat that owes the small blind is vacant, in which case no
    /// small blind is posted at all. This is the case Rule 54-B names directly
    /// ("dead SB, BB posts 200") and the reason a dead button changes pot sizes
    /// rather than merely changing who pays.
    ///
    /// Always false heads-up, where the button is the small blind and is by
    /// definition occupied.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let live = |name: &str| Seat::new(Player::new_with_chips(name.to_string(), 5_000));
    /// // An eliminated player leaves an empty seat behind.
    /// let gone = || Seat::new(Player::new_with_chips(String::new(), 0));
    ///
    /// let seats = Seats::new(vec![live("A"), gone(), gone(), live("D"), live("E")]);
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(100, 200));
    ///
    /// // Button dead on seat 1; the small blind position (seat 2) is empty too.
    /// table.button = 1;
    /// assert!(table.is_small_blind_dead());
    /// assert_eq!(3, table.determine_big_blind(), "the big blind is never dead");
    ///
    /// // Button on seat 3: the small blind position (seat 4) has a player.
    /// table.button = 3;
    /// assert!(!table.is_small_blind_dead());
    /// ```
    #[must_use]
    pub fn is_small_blind_dead(&self) -> bool {
        if self.count_occupied_seats() <= 2 {
            return false;
        }
        self.seats
            .get_seat(self.determine_small_blind())
            .is_none_or(Seat::is_empty)
    }

    /// Seat index of the big blind.
    ///
    /// In full-ring play the big blind position is two steps clockwise of the
    /// button, and — unlike the small blind — it is **never dead**: if that
    /// position is vacant the big blind moves on to the first live player after
    /// it. The 2024 ruleset never names a dead big blind, while Rule 54-B names
    /// a dead small blind outright, and a hand with no big blind would have no
    /// bet to call. TDA 2024 Rule 32 (`DEFECT_013`).
    ///
    /// In heads-up the big blind is the only other occupied seat, one step after
    /// the small blind.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// // Full-ring: BB is seat 2.
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("C".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(2, t.determine_big_blind());
    ///
    /// // Heads-up: BB is seat 1 (the non-button player).
    /// let hu_seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t2 = Table::nlh_from_seats(hu_seats, ForcedBets::new(50, 100));
    /// assert_eq!(1, t2.determine_big_blind());
    /// ```
    #[must_use]
    pub fn determine_big_blind(&self) -> u8 {
        if self.count_occupied_seats() <= 2 {
            // Heads-up: BB is the one seat after the SB/button.
            let sb = self.occupied_seat_at_or_after(self.button);
            self.next_occupied_seat_after(sb, 1)
        } else {
            // TDA 32: start at the position that owes it, then take the first
            // live player from there — the big blind is never dead.
            self.occupied_seat_at_or_after(self.seat_offset_from_button(2))
        }
    }

    /// Seat index of under-the-gun (first to act preflop, or first after button postflop).
    ///
    /// In heads-up, the small blind (button) acts first preflop per standard
    /// heads-up rules.
    #[must_use]
    pub fn determine_utg(&self) -> u8 {
        if self.phase.is_preflop() {
            if self.count_occupied_seats() <= 2 {
                // Heads-up: SB (button) acts first preflop.
                self.occupied_seat_at_or_after(self.button)
            } else {
                // TDA 32: derived from the big blind rather than counted from
                // the button, so a dead small blind does not shift the count.
                self.next_occupied_seat_after(self.determine_big_blind(), 1)
            }
        } else {
            self.next_occupied_seat_after(self.button, 1)
        }
    }

    /// Seat index of the next player to act.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("C".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// // Pre-blinds, UTG is seat 0 (3rd after button at 0 in a 3-player game wraps to 0).
    /// let _ = t.next_to_act();
    /// ```
    #[must_use]
    pub fn next_to_act(&self) -> u8 {
        let utg = self.first_to_act_this_street();
        self.seats.next_to_act(utg).unwrap_or(utg)
    }

    /// The seat that owes the next voluntary action, or `None` when no seat
    /// does: the phase is not a betting phase
    /// ([`GamePhase::is_betting`]), or the street's betting is complete.
    ///
    /// Unlike [`Self::next_to_act`], which always names a seat, this is the
    /// one every `act_*` method checks (`DEFECT_051`).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(None, t.try_next_to_act()); // no hand yet
    ///
    /// t.act_forced_bets().unwrap();
    /// t.deal_cards_to_seats().unwrap();
    /// assert_eq!(Some(t.next_to_act()), t.try_next_to_act());
    /// ```
    #[must_use]
    pub fn try_next_to_act(&self) -> Option<u8> {
        if !self.phase.is_betting() || self.seats.is_betting_complete() {
            return None;
        }
        Some(self.next_to_act())
    }

    /// Returns the seat that acts first on the current street, dispatched
    /// by [`GameFamily`] (EPIC-29 Phase 9). For Hold'em and Omaha this
    /// delegates to [`determine_utg`](Table::determine_utg). For
    /// stud-family games (`StudHi`, `Razz`) the implementation in this
    /// epic returns the position-based seat as a placeholder;
    ///
    /// Hold'em/Omaha -> UTG
    /// Stud Hi       -> Left of bring in on 3rd, best visible hand after
    /// Razz          -> Highest up card bring in lowest hand after
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// // For NLHE, first-to-act-this-street equals determine_utg.
    /// assert_eq!(t.determine_utg(), t.first_to_act_this_street());
    /// ```
    #[must_use]
    pub fn first_to_act_this_street(&self) -> u8 {
        match self.game.family() {
            GameFamily::Holdem | GameFamily::Omaha => self.determine_utg(),
            GameFamily::StudHi => self.first_to_act_stud_hi(),
            GameFamily::Razz => self.first_to_act_razz(),
        }
    }

    /// EPIC-32 Phase 5: Stud Hi first-to-act resolver.
    ///
    /// - **3rd street** (`GamePhase::Stud3rd`): the seat **left of
    ///   bring-in** acts first. The bring-in seat has effectively
    ///   already acted by posting the forced bet.
    /// - **4th–7th street**: the seat showing the **best visible hand**
    ///   acts first (pair > high cards). A tie goes to the
    ///   first seat left of the button; suits never count.
    /// - **Anything else** (e.g. `NewHand`, `Showdown`): falls back to
    ///   position-based UTG so the seam never panics.
    #[must_use]
    fn first_to_act_stud_hi(&self) -> u8 {
        match self.phase.stud_street_index() {
            Some(0) => {
                // 3rd street: action proceeds left of bring-in. Use the
                // 3rd-street-only upcard scan so live and replay agree
                // even when seat.hand carries later-street upcards.
                match self.third_street_extreme_upcard_seat(false) {
                    Some(bring_in_seat) => self.next_occupied_seat_after(bring_in_seat, 1),
                    None => self.determine_utg(),
                }
            }
            Some(_) => self
                .best_visible_hand_seat(VisibleHandMode::HighStud)
                .unwrap_or_else(|| self.determine_utg()),
            None => self.determine_utg(),
        }
    }

    /// EPIC-33: Razz first-to-act resolver. Mirrors Stud Hi but with
    /// inverted modes: 3rd street uses *highest* upcard for bring-in,
    /// and 4th+ uses *worst* visible hand (lowest unpaired cards win
    /// the right to act first).
    #[must_use]
    fn first_to_act_razz(&self) -> u8 {
        match self.phase.stud_street_index() {
            Some(0) => match self.third_street_extreme_upcard_seat(true) {
                Some(bring_in_seat) => self.next_occupied_seat_after(bring_in_seat, 1),
                None => self.determine_utg(),
            },
            Some(_) => self
                .best_visible_hand_seat(VisibleHandMode::LowRazz)
                .unwrap_or_else(|| self.determine_utg()),
            None => self.determine_utg(),
        }
    }

    /// Every seat with its number, clockwise from the left of the button. The
    /// button is last.
    fn seats_left_of_button(&self) -> impl Iterator<Item = (u8, &Seat)> {
        let size = self.seats.0.len();
        let first = self.button as usize + 1;
        (0..size).filter_map(move |step| {
            let idx = (first + step) % size;
            Some((u8::try_from(idx).ok()?, self.seats.0.get(idx)?))
        })
    }

    /// EPIC-32 Phase 5: returns the seat with the strongest visible
    /// hand (`HighStud`) or weakest (`LowRazz`) across all active seats.
    /// `None` if no seat has any face-up cards.
    ///
    /// Strength is a pair-aware ranking on each seat's `up_cards()`:
    /// quads > trips > two-pair > pair > high cards, then rank. Equal hands
    /// go to the first seat left of the button. Suits never count
    /// (`DEFECT_073`).
    #[must_use]
    pub fn best_visible_hand_seat(&self, mode: VisibleHandMode) -> Option<u8> {
        // EPIC-32 Phase 12: scope to the upcards visible on the CURRENT
        // street. During live play seat.hand only holds upcards dealt so
        // far. During replay all 7 cards are injected up-front, so we
        // must truncate to the count appropriate for the current street.
        let up_card_limit: Option<usize> = match self.phase.stud_street_index() {
            Some(0) => Some(1),     // 3rd street: 1 upcard
            Some(1) => Some(2),     // 4th street: 2 upcards
            Some(2) => Some(3),     // 5th street: 3 upcards
            Some(3 | 4) => Some(4), // 6th: 4 upcards; 7th: still 4 (dealt down)
            _ => None,
        };
        let mut best: Option<(u8, u64)> = None;
        for (seat_idx, seat) in self.seats_left_of_button() {
            if seat.is_empty() || !seat.is_in_hand() {
                continue;
            }
            let mut up: Vec<crate::card::Card> = seat.hand.up_cards().collect();
            if let Some(limit) = up_card_limit {
                up.truncate(limit);
            }
            if up.is_empty() {
                continue;
            }
            let strength = Table::visible_strength(&up, matches!(mode, VisibleHandMode::LowRazz));
            let candidate_score = match mode {
                VisibleHandMode::HighStud => strength,
                // For Razz, "best" first-to-act is the LOWEST hand —
                // invert so higher score below wins the comparison.
                VisibleHandMode::LowRazz => u64::MAX - strength,
            };
            let candidate = (seat_idx, candidate_score);
            match best {
                None => best = Some(candidate),
                Some((_, bs)) if candidate_score > bs => best = Some(candidate),
                _ => {}
            }
        }
        best.map(|(seat, _)| seat)
    }

    /// Pair-aware strength score for an unordered slice of visible cards
    /// (EPIC-32 Phase 5). Higher = stronger. Tier dominates ranks:
    /// quads(7) > trips(6) > two-pair(2) > pair(1) > high card(0). Within a
    /// tier, the ranks of the larger groups count first, so a pair of kings
    /// beats a pair of deuces with an ace.
    fn visible_strength(cards: &[Card], ace_low: bool) -> u64 {
        if cards.is_empty() {
            return 0;
        }

        let mut ranks: Vec<u8> = cards
            .iter()
            .map(|c| {
                if ace_low {
                    California::ace_low_rank(c.get_rank())
                } else {
                    c.get_rank() as u8
                }
            })
            .collect();

        let mut rank_count: std::collections::HashMap<u8, u8> = std::collections::HashMap::new();
        for &r in &ranks {
            *rank_count.entry(r).or_insert(0) += 1;
        }
        ranks.sort_unstable_by_key(|rank| std::cmp::Reverse((rank_count.get(rank).copied().unwrap_or(0), *rank)));
        let max_count = rank_count.values().copied().max().unwrap_or(0);
        let pair_count = rank_count.values().filter(|&&v| v == 2).count();
        let tier: u64 = match max_count {
            4 => 7,
            3 => 6,
            2 if pair_count >= 2 => 2,
            2 => 1,
            _ => 0,
        };
        let r0 = u64::from(ranks.first().copied().unwrap_or(0));
        let r1 = u64::from(ranks.get(1).copied().unwrap_or(0));
        let r2 = u64::from(ranks.get(2).copied().unwrap_or(0));
        let r3 = u64::from(ranks.get(3).copied().unwrap_or(0));
        tier * 100_000_000 + r0 * 1_000_000 + r1 * 10_000 + r2 * 100 + r3
    }

    // ── Phase helpers ─────────────────────────────────────────────────────────

    #[must_use]
    pub fn is_preflop(&self) -> bool {
        self.phase.is_preflop()
    }

    #[must_use]
    pub fn is_flop(&self) -> bool {
        self.phase.is_flop()
    }

    #[must_use]
    pub fn is_turn(&self) -> bool {
        self.phase.is_turn()
    }

    #[must_use]
    pub fn is_river(&self) -> bool {
        self.phase.is_river()
    }

    /// True when the current street is the last one the game deals — the
    /// river for board games, 7th street for the stud family.
    ///
    /// Extracted from [`Self::is_game_over`] for `DEFECT_019`, where
    /// `PokerSession::next_step` needs the same test to tell "no streets
    /// remain" apart from a genuine dealing failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// // Pre-flop is not the last street.
    /// assert!(!t.is_last_street());
    /// ```
    #[must_use]
    pub fn is_last_street(&self) -> bool {
        // EPIC-32 Phase 12: Stud hands end after 7th-street betting.
        self.is_river() || self.phase == GamePhase::Stud7th
    }

    /// True when the hand is over (≤1 active players, or river betting complete).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert!(!t.is_game_over());
    /// ```
    #[must_use]
    pub fn is_game_over(&self) -> bool {
        if self.seats.count_active_in_hand() <= 1 {
            return true;
        }
        self.is_last_street() && self.seats.is_betting_complete()
    }

    // ── Chip helpers ──────────────────────────────────────────────────────────

    /// Total chips at the table (player stacks + pot). Used as an audit.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(10_000, t.table_chip_count());
    /// ```
    #[must_use]
    pub fn table_chip_count(&self) -> usize {
        self.seats.total_chip_count() + self.pot
    }

    /// The running pot plus all chips committed by players in the current betting
    /// round.
    ///
    /// During a betting round, player bets live in `player.bet` and are only
    /// swept into [`pot`](Table::pot) when [`bring_it_in`](Table::bring_it_in)
    /// is called. This method sums both to give the true total available for
    /// display and for sizing bot bets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// t.act_forced_bets().unwrap();
    /// // SB posted 50, BB posted 100 — both still in player.bet, not swept to pot yet.
    /// assert_eq!(150, t.effective_pot());
    /// ```
    #[must_use]
    pub fn effective_pot(&self) -> usize {
        let committed: usize = self.seats.0.iter().map(|s| s.player.bet).sum();
        self.pot + committed
    }

    /// The pot a **pot-limit** maximum is computed against — TDA 2024 Rule 54-B
    /// (`DEFECT_012`).
    ///
    /// > Pre-flop **a dead or short all-in blind will not affect pot
    /// > calculation. All pre-flop pot and re-pot bets will assume full blinds
    /// > were posted.**
    ///
    /// Pre-flop this is [`effective_pot`](Table::effective_pot) plus
    /// [`blind_shortfall`](Table::blind_shortfall) — the pot as it *would* be if
    /// every blind had been posted in full. From the flop onward Rule 54-C takes
    /// over and the actual pot is correct, so this is `effective_pot` unchanged.
    ///
    /// The notional pot is deliberately **not** what
    /// [`effective_pot`](Table::effective_pot) returns and not what a bot should
    /// use for pot odds: no extra chips exist, and treating them as if they did
    /// would overstate the price of a call. It exists only to size the
    /// pot-limit ceiling.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("Button".to_string(), 50_000)),
    ///     Seat::new(Player::new_with_chips("SmallBlind".to_string(), 50_000)),
    ///     Seat::new(Player::new_with_chips("ShortBigBlind".to_string(), 100)),
    /// ]);
    /// // PLO 100/200 — the big blind can only put up 100 of the 200 owed.
    /// let mut table = Table::plo_from_seats(seats, (100, 200));
    /// table.act_forced_bets().unwrap();
    ///
    /// assert_eq!(200, table.effective_pot(), "only 200 actually reached the pot");
    /// assert_eq!(100, table.blind_shortfall, "the big blind is 100 short");
    /// assert_eq!(300, table.pot_limit_pot(), "TDA 54-B assumes full blinds");
    /// ```
    #[must_use]
    pub fn pot_limit_pot(&self) -> usize {
        if self.phase.is_preflop() {
            self.effective_pot().saturating_add(self.blind_shortfall)
        } else {
            self.effective_pot()
        }
    }

    /// Number of seats that have a non-zero chip stack (i.e. are still funded).
    ///
    /// Empty seats (no player) and players with exactly zero chips are excluded.
    /// Useful for determining whether enough players remain to continue a session.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 0)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(5, 10));
    /// assert_eq!(1, t.count_funded());
    /// ```
    #[must_use]
    pub fn count_funded(&self) -> usize {
        self.seats
            .0
            .iter()
            .filter(|s| !s.is_empty() && s.player.chips > 0)
            .count()
    }

    /// Removes players whose chip stack has reached zero.
    ///
    /// For each occupied seat with `chips == 0`, the player's name is cleared
    /// (marking the seat as empty for future hands). Returns the seat indices
    /// that were eliminated so callers can display or log the events.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("Alice".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("Bob".to_string(), 0)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(5, 10));
    /// let busted = t.eliminate_busted();
    /// assert_eq!(busted, vec![1]);
    /// assert!(t.seats.get_seat(1).unwrap().is_empty());
    /// ```
    pub fn eliminate_busted(&mut self) -> Vec<u8> {
        let mut eliminated = Vec::new();
        for i in 0..self.seats.size() {
            if let Some(seat) = self.seats.get_seat(i)
                && !seat.is_empty()
                && seat.player.chips == 0
            {
                eliminated.push(i);
            }
        }
        for &i in &eliminated {
            if let Some(seat) = self.seats.get_seat_mut(i) {
                seat.player.handle.clear();
            }
        }
        eliminated
    }

    /// Minimum legal raise increment (big blind when no raise has been made).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(100, t.min_raise());
    /// ```
    #[must_use]
    pub fn min_raise(&self) -> usize {
        // EPIC-29 Phase 7 + EPIC-30 Phase 1: dispatch on betting structure.
        // - `NoLimit` / `PotLimit`: previous behavior unchanged — returns
        //   `raise_increment` if non-zero, else `big_blind`.
        // - `FixedLimit`: returns the small_bet or big_bet for the current
        //   street's bet tier (`current_bet_tier()`).
        //
        // DEFECT_023: `min_raise_for_tier` now takes `big_blind`, so a single
        // call covers every structure — the NoLimit/PotLimit arm no longer
        // needs to route around a hardcoded zero.
        self.betting
            .min_raise_for_tier(self.raise_increment, self.forced.big_blind, self.current_bet_tier())
    }

    /// Minimum legal *absolute* raise-to amount (not the delta over the
    /// current bet).
    ///
    /// Normally this is `self.bet + min_raise()`. The exception is
    /// **completion** (EPIC-32): in Seven-Card Stud the bring-in is a
    /// partial forced bet smaller than the full small bet, so the first
    /// voluntary raise *completes* the bet to one full bet for the street's
    /// tier rather than adding a whole increment on top of the bring-in.
    /// With a 5 bring-in and a 20 small bet, real stud plays
    /// 5 → 20 → 40 → 60 (complete, then full-bet raises), not
    /// 5 → 25 → 45 → 65. Hold'em/Omaha are unaffected because the big blind
    /// already equals a full bet, so `self.bet` is never below `min_raise()`
    /// when action opens.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::games::GamePhase;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap();
    /// t.phase = GamePhase::Stud3rd;
    /// t.bet = 5; // bring-in posted
    /// // Completing the bring-in means raising to the full small bet (20).
    /// assert_eq!(20, t.min_raise_to());
    /// t.bet = 20; // bet completed
    /// assert_eq!(40, t.min_raise_to()); // now a full-bet raise
    /// ```
    #[must_use]
    pub fn min_raise_to(&self) -> usize {
        // Delegates the completion-vs-step rule to `BettingStructure` so the
        // minimum and the fixed-limit maximum are computed from one source and
        // cannot drift (audit P9j.2).
        BettingStructure::completion_raise_to(self.bet, self.min_raise())
    }

    /// Returns the [`BetTier`] for the current `phase` based on the
    /// game's street-descriptor table (EPIC-30 Phase 1).
    ///
    /// Hold'em / Omaha: preflop and flop are `Small`; turn and river are
    /// `Big`. Stud-family variants (EPIC-32 / EPIC-33) will extend this
    /// once their phases are added.
    ///
    /// Off-street phases (`NewHand`, `ShuffleNewDeck`, `Showdown`, …) fall
    /// through to `Big`; callers that care should only invoke this during
    /// the active betting phases.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::games::betting_structure::BetTier;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// // Fresh table is at `NewHand` phase, classified as preflop —
    /// // the tier is `Small`.
    /// assert!(matches!(t.current_bet_tier(), BetTier::Small));
    /// ```
    #[must_use]
    pub fn current_bet_tier(&self) -> BetTier {
        let streets = self.game.streets();
        let idx_opt: Option<usize> = if self.phase.is_preflop() {
            Some(0)
        } else if self.phase.is_flop() {
            Some(1)
        } else if self.phase.is_turn() {
            Some(2)
        } else if self.phase.is_river() {
            Some(3)
        } else {
            // EPIC-32 Phase 1: stud-family phases consult
            // `stud_street_index` (0..=4 for 3rd..7th street).
            self.phase.stud_street_index().map(usize::from)
        };
        match idx_opt.and_then(|i| streets.get(i)) {
            Some(descriptor) => descriptor.bet_tier,
            None => BetTier::Big,
        }
    }

    /// Chips needed for seat `player` to call the current bet.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(0, t.to_call(0)); // no bets placed yet
    /// ```
    #[must_use]
    pub fn to_call(&self, player: u8) -> usize {
        // table.bet is the authoritative required-bet level (full BB even after a partial post).
        // seats.current_bet() returns max(actually posted), which is wrong for short stacks.
        let seat_bet = self.seats.get_seat(player).map_or(0, |s| s.player.bet);
        self.bet.saturating_sub(seat_bet)
    }

    /// Number of times `action` appears in the event log.
    #[must_use]
    pub fn event_count(&self, action: &TableAction) -> usize {
        self.event_log.iter().filter(|a| *a == action).count()
    }

    // ── Hand setup ────────────────────────────────────────────────────────────

    /// Marks the start of a new hand.
    ///
    /// Only the phase and the ledger entry — the table is *not* cleaned up
    /// here. [`reset`](Table::reset) is the method that mucks cards, returns
    /// them to the deck, and audits it; callers that need both run `reset`
    /// first.
    ///
    /// Ported from `TableCelled::act_new_hand` by EPIC-83.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    /// use pkcore::games::GamePhase;
    ///
    /// let mut table = Table::default();
    /// table.act_new_hand();
    ///
    /// assert_eq!(GamePhase::NewHand, table.phase);
    /// ```
    pub fn act_new_hand(&mut self) {
        self.phase = GamePhase::NewHand;
        self.log(TableAction::NewHand);
    }

    /// Shuffles the deck in place and records it.
    ///
    /// Ported from `TableCelled::act_shuffle_deck` by EPIC-83.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    /// use pkcore::games::GamePhase;
    ///
    /// let mut table = Table::default();
    /// let dealt_before = table.deck.len();
    ///
    /// table.act_shuffle_deck();
    ///
    /// assert_eq!(GamePhase::ShuffleNewDeck, table.phase);
    /// assert_eq!(dealt_before, table.deck.len(), "shuffling loses no cards");
    /// ```
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fix 8: shuffles with OS entropy; `act_shuffle_deck_with` is the seeded twin.
    #[cfg(feature = "entropy")]
    pub fn act_shuffle_deck(&mut self) {
        self.act_shuffle_deck_with(&mut rand::rng());
    }

    /// [`Self::act_shuffle_deck`] with a caller-supplied RNG, so the same seed
    /// gives the same deck.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use rand::SeedableRng;
    /// use rand::rngs::SmallRng;
    /// use uuid::Uuid;
    ///
    /// let seats = || Seats::new(vec![
    ///     Seat::new(Player::with_id(Uuid::from_u128(1), "A".to_string(), 1_000)),
    ///     Seat::new(Player::with_id(Uuid::from_u128(2), "B".to_string(), 1_000)),
    /// ]);
    /// let shuffled = || {
    ///     let mut t = Table::nlh_from_seats_with_id(seats(), ForcedBets::new(50, 100), Uuid::nil());
    ///     t.act_shuffle_deck_with(&mut SmallRng::seed_from_u64(7));
    ///     t.deck.to_string() // `Cards` equality ignores order; the string does not
    /// };
    /// assert_eq!(shuffled(), shuffled());
    /// ```
    pub fn act_shuffle_deck_with<R: rand::Rng + ?Sized>(&mut self, rng: &mut R) {
        self.phase = GamePhase::ShuffleNewDeck;
        self.deck.shuffle_in_place_with(rng);
        self.log(TableAction::ShuffleDeck);
    }

    /// The handle of the player at `seat_number`, or an empty string when the
    /// seat does not exist.
    ///
    /// Used to render event-log entries, which name players rather than seat
    /// numbers. Ported from `TableCelled::get_seat_handle` by EPIC-83.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let table = Table::default();
    /// assert_eq!(String::default(), table.get_seat_handle(99), "no such seat");
    /// ```
    #[must_use]
    pub fn get_seat_handle(&self, seat_number: u8) -> String {
        self.seats
            .get_seat(seat_number)
            .map_or_default(|seat| seat.player.handle.clone())
    }

    /// True once any player still in the hand has chips committed this street.
    ///
    /// Distinct from [`Seats::is_betting_complete`](crate::casino::table::Seats::is_betting_complete),
    /// which asks whether the round is *over*. This asks whether it has begun.
    ///
    /// Ported from `TableCelled::is_betting_started` by EPIC-83.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let table = Table::default();
    /// assert!(!table.is_betting_started(), "nobody has bet yet");
    /// ```
    #[must_use]
    pub fn is_betting_started(&self) -> bool {
        self.seats.iter().any(|seat| seat.is_in_hand() && seat.player.bet > 0)
    }

    // ── Street evaluation ─────────────────────────────────────────────────────
    //
    // Ported from `TableCelled` by EPIC-83. Each street has a pair: one that
    // returns a `Result` for callers that handle failure, and a `_display`
    // twin that prints and logs the error instead, for REPLs and replays.

    /// Evaluates the flop for every seat still in the hand.
    ///
    /// # Errors
    ///
    /// [`PKError::NotEnoughCards`] before the flop is out.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let table = Table::default();
    /// assert!(table.eval_flop().is_err(), "no flop has been dealt");
    /// ```
    pub fn eval_flop(&self) -> Result<FlopEval, PKError> {
        FlopEval::try_from(self)
    }

    /// Prints [`eval_flop`](Table::eval_flop), logging instead of failing.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// // Never panics, even with nothing to evaluate.
    /// Table::default().eval_flop_display();
    /// ```
    pub fn eval_flop_display(&self) {
        match self.eval_flop() {
            Ok(eval) => println!("{eval}"),
            Err(error) => log::error!("Failed to FlopEval from table: {error}"),
        }
    }

    /// Evaluates the turn for every seat still in the hand.
    ///
    /// # Errors
    ///
    /// [`PKError::NotEnoughCards`] before the turn is out.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// assert!(Table::default().eval_turn().is_err());
    /// ```
    pub fn eval_turn(&self) -> Result<TurnEval, PKError> {
        TurnEval::try_from(self)
    }

    /// Prints [`eval_turn`](Table::eval_turn), logging instead of failing.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// Table::default().eval_turn_display();
    /// ```
    pub fn eval_turn_display(&self) {
        match self.eval_turn() {
            Ok(eval) => println!("{eval}"),
            Err(error) => log::error!("Failed to TurnEval from table: {error}"),
        }
    }

    /// Ranks every seat's hand on the complete board.
    ///
    /// # Errors
    ///
    /// [`PKError::NotEnoughCards`] before the river is out.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// assert!(Table::default().eval_river().is_err());
    /// ```
    pub fn eval_river(&self) -> Result<CaseEval, PKError> {
        Game::try_from(self)?.river_case_eval()
    }

    /// Prints the river results, logging instead of failing.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// Table::default().eval_river_display();
    /// ```
    pub fn eval_river_display(&self) {
        match Game::try_from(self) {
            Ok(game) => game.river_display_results(),
            Err(error) => log::error!("Failed to create game from table: {error}"),
        }
    }

    // ── Commentary ────────────────────────────────────────────────────────────
    //
    // Presentation over the event ledger, ported from `TableCelled` by
    // EPIC-83. Every entry that names a seat is rendered with that player's
    // handle rather than a bare seat number.

    /// Who is on the clock, in words.
    ///
    /// Returns `"All players have acted"` once the round is complete, and an
    /// empty string when the seat on the clock does not exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let table = Table::default();
    /// // Every seat is empty, so nobody has action left to give. The seat
    /// // still exists, so this is "complete", not "no such seat".
    /// assert_eq!("All players have acted", table.commentary_action_to());
    /// ```
    #[must_use]
    pub fn commentary_action_to(&self) -> String {
        let action_to = self.next_to_act();
        match self.seats.get_seat(action_to) {
            Some(seat) if !self.seats.is_betting_complete() => {
                format!("Action to Seat {} {}", action_to, seat.player.handle)
            }
            Some(_) => "All players have acted".to_string(),
            None => String::default(),
        }
    }

    /// Prints every event in the ledger, one per line, naming players.
    ///
    /// A debugging aid — it writes to stdout rather than returning a string.
    /// Use [`commentary_last`](Table::commentary_last) to capture one line.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let mut table = Table::default();
    /// table.act_new_hand();
    /// table.commentary_dump(); // prints "--- New Hand"
    /// ```
    pub fn commentary_dump(&self) {
        for event in &self.event_log {
            println!("--- {}", self.render_event(event));
        }
    }

    /// The most recent event, rendered.
    ///
    /// Empty when the ledger is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let mut table = Table::default();
    /// table.act_new_hand();
    ///
    /// assert_eq!("New Hand", table.commentary_last());
    /// ```
    #[must_use]
    pub fn commentary_last(&self) -> String {
        self.event_log.last().map_or_default(|event| self.render_event(event))
    }

    /// The most recent event that was a *player* action, as
    /// `"<handle> <action>"`.
    ///
    /// Skips dealer events (shuffles, deals, button moves), so it answers
    /// "what did somebody last do?" rather than "what last happened?".
    /// `None` when no player has acted yet.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// let mut table = Table::default();
    /// table.act_shuffle_deck(); // a dealer event, not a player action
    ///
    /// assert_eq!(None, table.commentary_last_player_action());
    /// ```
    #[must_use]
    pub fn commentary_last_player_action(&self) -> Option<String> {
        let action = self.event_log.iter().rev().find(|action| action.is_player_action())?;
        let seat_number = action.get_seat()?;
        let seat = self.seats.get_seat(seat_number)?;
        Some(format!("{} {}", seat.player.handle, action))
    }

    /// Renders one event, substituting the acting player's handle when the
    /// event names a seat that exists.
    fn render_event(&self, event: &TableAction) -> String {
        match event
            .get_seat()
            .and_then(|seat_number| self.seats.get_seat(seat_number))
        {
            Some(seat) => event.commentary(&seat.player.handle),
            None => event.to_string(),
        }
    }

    // ── Logging ───────────────────────────────────────────────────────────────

    fn log(&mut self, action: TableAction) {
        self.event_log.push(action);
    }

    /// Whether this hand has its small blind, or its antes in Stud and Razz,
    /// which have no blinds (`DEFECT_067`). The log holds every hand, so the
    /// search stops where this one starts.
    fn have_posted_blinds(&self) -> bool {
        let is_stud = matches!(self.game.family(), GameFamily::StudHi | GameFamily::Razz);
        self.event_log
            .iter()
            .rev()
            .take_while(|action| !matches!(action, TableAction::NewHand | TableAction::ResetTable))
            .any(|action| match action {
                TableAction::ForcedBetSmallBlind(_, _) => true,
                TableAction::BetAnteForced(_, _) => is_stud,
                _ => false,
            })
    }

    /// Which betting round the board says we are on.
    ///
    /// Derived purely from how many community cards are out, so it answers
    /// "where is this hand?" even for a table rebuilt from a log, where
    /// `phase` may not have been set. Anything other than 0/3/4/5 cards means
    /// the hand is past betting, so it reports `Showdown`.
    ///
    /// Made public by EPIC-83 for the Pluribus replay path.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    /// use pkcore::games::GamePhase;
    ///
    /// let table = Table::default();
    /// assert_eq!(GamePhase::BettingPreFlop, table.determine_betting_phase());
    /// ```
    #[must_use]
    pub fn determine_betting_phase(&self) -> GamePhase {
        match self.board.len() {
            0 => GamePhase::BettingPreFlop,
            3 => GamePhase::BettingFlop,
            4 => GamePhase::BettingTurn,
            5 => GamePhase::BettingRiver,
            _ => GamePhase::Showdown,
        }
    }

    // ── Dealing ───────────────────────────────────────────────────────────────

    /// Deals one card from the deck to seat `seat_number`.
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards` if the deck is empty.
    /// - `PKError::InvalidSeatNumber` if the seat is not found.
    pub fn deal_card_to_seat(&mut self, seat_number: u8) -> Result<bool, PKError> {
        self.deal_card_to_seat_with_visibility(seat_number, Visibility::Down)
    }

    /// Deals one card to `seat_number` with explicit visibility (EPIC-32
    /// Phase 3). The legacy [`Self::deal_card_to_seat`] now delegates here
    /// with `Visibility::Down`, preserving NLHE/FLHE/PLO behavior. Stud
    /// dealing paths supply `Visibility::Up` for face-up cards on 4th–6th
    /// streets.
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards` if the deck is empty.
    /// - `PKError::InvalidSeatNumber` if the seat is not found.
    /// - `PKError::NoBlankSlots` if the seat's `cards` storage is full.
    pub fn deal_card_to_seat_with_visibility(
        &mut self,
        seat_number: u8,
        visibility: Visibility,
    ) -> Result<bool, PKError> {
        // `DEFECT_073`: check the seat first, so a refusal draws no card.
        let seat = self.seats.get_seat_mut(seat_number).ok_or(PKError::InvalidSeatNumber)?;
        if !seat.cards.as_slice().contains(&Card::BLANK) {
            return Err(PKError::NoBlankSlots);
        }
        let card = self.deck.draw_one()?;
        seat.cards.deal(card)?;
        seat.hand.push(card, visibility);
        let is_dealt = seat.cards.is_dealt();
        self.log(TableAction::Dealt(seat_number, Bard::from(&card)));
        Ok(is_dealt)
    }

    /// Deals Stud 3rd street to every active seat (EPIC-32 Phase 3):
    /// 2 cards Down then 1 card Up, dealt clockwise from left of button.
    /// Sets `phase = GamePhase::Stud3rd`.
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards` if the deck runs dry.
    /// - `PKError::InvalidSeatNumber` if a seat lookup fails.
    pub fn deal_stud_3rd_street(&mut self) -> Result<(), PKError> {
        let seat_count = self.seats.size() as usize;
        let button = self.button;
        // 2 down + 1 up = 3 cards per seat.
        let in_hand_count = (0..seat_count)
            .filter(|&i| u8::try_from(i).is_ok_and(|idx| self.seats.is_seat_in_hand(idx)))
            .count();
        self.log(TableAction::DealingXCards(
            u8::try_from(in_hand_count * 3).unwrap_or_default(),
        ));
        // First round: 2 down cards per seat (deals 2 passes around the table).
        for _ in 0..2 {
            for step in 0..seat_count {
                let idx = u8::try_from((button as usize + 1 + step) % seat_count).unwrap_or(0);
                if self.seats.is_seat_in_hand(idx) {
                    self.deal_card_to_seat_with_visibility(idx, Visibility::Down)?;
                }
            }
        }
        // Second round: 1 up card per seat.
        for step in 0..seat_count {
            let idx = u8::try_from((button as usize + 1 + step) % seat_count).unwrap_or(0);
            if self.seats.is_seat_in_hand(idx) {
                self.deal_card_to_seat_with_visibility(idx, Visibility::Up)?;
            }
        }
        // Mirror dealt_hole_cards for hand-history replay (3 cards on 3rd
        // street).
        self.dealt_hole_cards.clear();
        for (idx, seat) in self.seats.0.iter().enumerate() {
            if !seat.is_empty()
                && seat.cards.has_cards()
                && let Ok(i) = u8::try_from(idx)
            {
                self.dealt_hole_cards.insert(i, seat.cards.clone());
            }
        }
        self.phase = GamePhase::Stud3rd;
        self.log(TableAction::DealtPlayers);
        Ok(())
    }

    /// Deals one additional Stud street to every active seat (EPIC-32
    /// Phase 3). The visibility for the dealt card comes from
    /// `STUD_HI_STREETS`'s `hole_dealt_up` flag: Up for 4th/5th/6th,
    /// Down for 7th. Sets `phase = next_street`.
    ///
    /// # Errors
    ///
    /// - `PKError::InvalidAction` if `next_street` is not a stud-street
    ///   phase or not advanceable (e.g. calling with `Stud3rd`).
    /// - `PKError::NotEnoughCards` if the deck runs dry.
    pub fn deal_stud_street(&mut self, next_street: GamePhase) -> Result<(), PKError> {
        let next_idx = next_street.stud_street_index().ok_or(PKError::InvalidAction)?;
        let streets = self.game.streets();
        let descriptor = streets.get(next_idx as usize).ok_or(PKError::InvalidAction)?;
        let visibility = if descriptor.hole_dealt_up > 0 {
            Visibility::Up
        } else {
            Visibility::Down
        };
        let seat_count = self.seats.size() as usize;
        let button = self.button;
        let in_hand_count = (0..seat_count)
            .filter(|&i| u8::try_from(i).is_ok_and(|idx| self.seats.is_seat_in_hand(idx)))
            .count();
        // DEFECT_018: at a full table the stub cannot serve everyone on 7th
        // street — eight players need 56 cards from a 52-card deck. The
        // standard rule is that the dealer turns a single face-up community
        // card shared by every remaining player in place of individual down
        // cards. Checked before dealing anything, so the table is never left
        // torn half-way through the street.
        if next_street == GamePhase::Stud7th && in_hand_count > self.deck.len() {
            let community = self.deck.draw_one()?;
            self.board.insert(community);
            self.log(TableAction::DealtRiver(Bard::from(&community)));
            self.phase = next_street;
            return Ok(());
        }

        self.log(TableAction::DealingXCards(
            u8::try_from(in_hand_count).unwrap_or_default(),
        ));
        for step in 0..seat_count {
            let idx = u8::try_from((button as usize + 1 + step) % seat_count).unwrap_or(0);
            if self.seats.is_seat_in_hand(idx) {
                self.deal_card_to_seat_with_visibility(idx, visibility)?;
            }
        }
        self.phase = next_street;
        Ok(())
    }

    /// Deals hole cards clockwise to all in-hand seats.
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards` if the deck runs dry.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// t.act_forced_bets().unwrap();
    /// t.deal_cards_to_seats().unwrap();
    /// assert!(t.seats.are_dealt());
    /// ```
    pub fn deal_cards_to_seats(&mut self) -> Result<(), PKError> {
        let cards_per = self.game.cards_per_player() as usize;
        let seat_count = self.seats.size() as usize;
        let button = self.button;

        self.log(TableAction::DealingXCards(
            u8::try_from(seat_count * cards_per).unwrap_or_default(),
        ));

        for _ in 0..cards_per {
            for step in 0..seat_count {
                let idx = u8::try_from((button as usize + 1 + step) % seat_count).unwrap_or(0);
                if self.seats.is_seat_in_hand(idx) {
                    self.deal_card_to_seat(idx)?;
                }
            }
        }

        self.dealt_hole_cards.clear();
        for (idx, seat) in self.seats.0.iter().enumerate() {
            if !seat.is_empty()
                && seat.cards.is_dealt()
                && let Ok(i) = u8::try_from(idx)
            {
                self.dealt_hole_cards.insert(i, seat.cards.clone());
            }
        }

        self.phase = GamePhase::DealHoleCards;
        self.log(TableAction::DealtPlayers);
        Ok(())
    }

    /// Injects known hole cards into seats directly, bypassing deck dealing.
    ///
    /// Use this when replaying a recorded hand where hole cards are already
    /// known (e.g., from a [`HandHistory`](crate::hand_history::HandHistory)).
    /// Sets the phase to [`GamePhase::DealHoleCards`] and logs
    /// [`TableAction::DealtPlayers`] exactly as [`Self::deal_cards_to_seats`]
    /// would, so downstream code behaves identically.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidSeatNumber`] if any seat index is not found.
    /// - [`PKError::InvalidCardIndex`] if a card string cannot be parsed.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// t.act_forced_bets().unwrap();
    /// t.inject_hole_cards(&[(0, "A♠ K♠"), (1, "7♦ 2♣")]).unwrap();
    /// assert!(t.seats.are_dealt());
    /// ```
    pub fn inject_hole_cards(&mut self, entries: &[(u8, &str)]) -> Result<(), PKError> {
        use crate::arrays::sliced::BoxedCards;
        use std::str::FromStr;

        self.dealt_hole_cards.clear();
        for (seat_idx, card_str) in entries {
            let cards = BoxedCards::from_str(card_str)?;
            let seat = self.seats.get_seat_mut(*seat_idx).ok_or(PKError::InvalidSeatNumber)?;
            seat.cards = cards.clone();
            // EPIC-29 Phase 5: rebuild the visibility-aware hand from
            // the injected cards (every card Down, consistent with how
            // NLHE replays work). Stud-family replay will need to carry
            // visibility from the hand-history payload; that lands with
            // EPIC-32 / EPIC-33 once those variants exist.
            seat.hand.clear();
            for card in cards.cards().to_vec() {
                seat.hand.push(card, Visibility::Down);
            }
            self.dealt_hole_cards.insert(*seat_idx, cards);
        }
        self.phase = GamePhase::DealHoleCards;
        self.log(TableAction::DealtPlayers);
        Ok(())
    }

    /// Deals the flop (3 community cards).
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards`
    pub fn deal_flop(&mut self) -> Result<(), PKError> {
        self.phase = GamePhase::DealFlop;
        let burn = self.deck.draw_one()?;
        self.muck.insert(burn);
        let flop = self.deck.draw(3)?;
        for card in flop {
            self.board.insert(card);
        }
        self.log(TableAction::DealtFlop(Bard::from(self.board.clone())));
        Ok(())
    }

    /// Deals the turn (4th community card).
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards`
    pub fn deal_turn(&mut self) -> Result<(), PKError> {
        self.phase = GamePhase::DealTurn;
        let burn = self.deck.draw_one()?;
        self.muck.insert(burn);
        let turn = self.deck.draw_one()?;
        self.board.insert(turn);
        self.log(TableAction::DealtTurn(Bard::from(&turn)));
        Ok(())
    }

    /// Deals the river (5th community card).
    ///
    /// # Errors
    ///
    /// - `PKError::NotEnoughCards`
    pub fn deal_river(&mut self) -> Result<(), PKError> {
        self.phase = GamePhase::DealRiver;
        let burn = self.deck.draw_one()?;
        self.muck.insert(burn);
        let river = self.deck.draw_one()?;
        self.board.insert(river);
        self.log(TableAction::DealtRiver(Bard::from(&river)));
        Ok(())
    }

    // ── Pot management ────────────────────────────────────────────────────────

    /// Collects all current-round bets into the pot and resets player states.
    ///
    /// # Errors
    ///
    /// - `PKError::InvalidAction` if the hand is already over.
    /// - `PKError::ActionIsntFinished` if betting is not complete. The table is
    ///   left untouched.
    pub fn bring_it_in(&mut self) -> Result<usize, PKError> {
        if self.is_game_over() {
            return Err(PKError::InvalidAction);
        }
        let collected = self.seats.bring_it_in()?;
        self.bet = 0;
        self.raise_increment = 0;
        // EPIC-30 Phase 2: reset per-street raise counter at the street
        // boundary so Fixed-Limit raise-cap accounting starts fresh on the
        // next street.
        self.raises_this_street = 0;
        // DEFECT_009 / TDA 2024 Rule 36: substantial action is a property of
        // the betting round, so it dies with the street.
        self.actions_this_street = 0;
        self.chip_actions_this_street = 0;
        self.pot += collected;
        self.log(TableAction::BringItIn(collected));
        self.log(TableAction::PotSize(self.pot));
        Ok(self.pot)
    }

    /// Closes the final betting round and moves all bets into the pot.
    ///
    /// # Errors
    ///
    /// - `PKError::ActionIsntFinished` if betting is not complete.
    pub fn close_it_out(&mut self) -> Result<usize, PKError> {
        let collected = self.seats.close_it_out()?;
        self.pot += collected;
        self.bet = 0;
        self.log(TableAction::BringItIn(collected));
        self.log(TableAction::PotSize(self.pot));
        self.log(TableAction::CloseItOut(self.pot));
        Ok(self.pot)
    }

    // ── Muck / reset ─────────────────────────────────────────────────────────

    /// Moves a single player's cards to the muck.
    pub fn player_mucks_cards(&mut self, seat_number: u8) {
        let cards = {
            if let Some(seat) = self.seats.get_seat_mut(seat_number) {
                if seat.cards.has_cards() {
                    let bard = Bard::from(seat.cards.cards());
                    let c = seat.discard_cards();
                    Some((bard, c))
                } else {
                    None
                }
            } else {
                return;
            }
        };
        if let Some((bard, cards)) = cards {
            self.log(TableAction::MuckPlayerCards(seat_number, bard));
            self.log(TableAction::TakePlayerCards(seat_number, bard));
            self.muck.insert_all(&cards);
        }
    }

    /// Moves all players' cards to the muck.
    pub fn muck_players(&mut self) {
        let size = self.seats.size() as usize;
        let button = self.button as usize;
        for step in 0..size {
            let idx = u8::try_from((button + 1 + step) % size).unwrap_or(0);
            self.player_mucks_cards(idx);
        }
    }

    /// Moves board cards to the muck.
    pub fn muck_board(&mut self) {
        let board = std::mem::take(&mut self.board);
        self.log(TableAction::MuckCards(Bard::from(board.clone())));
        self.muck.insert_all(&board);
    }

    /// Mucks all cards currently in play (players + board).
    pub fn muck_cards_in_play(&mut self) {
        self.muck_players();
        self.muck_board();
    }

    /// Moves the button so the big blind passes to the next player.
    ///
    /// TDA 2024 Rule 32 (dead button): the big blind moves one player per
    /// hand, and the button and small blind follow it by position, so either
    /// can land on an empty chair. Moving the button one chair at a time does
    /// not do that when chairs are empty (`DEFECT_044`).
    ///
    /// After [`Self::abort_hand`] the refunded big blind is still owed, so it
    /// stays on that player (`DEFECT_068`).
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let live = |name: &str| Seat::new(Player::new_with_chips(name.to_string(), 5_000));
    /// let seats = Seats::new(vec![live("A"), live("B"), Seat::default(), Seat::default(), live("E")]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// assert_eq!(4, t.determine_big_blind());
    ///
    /// t.button_up();
    /// assert_eq!(0, t.determine_big_blind());
    /// t.button_up();
    /// assert_eq!(1, t.determine_big_blind());
    /// t.button_up();
    /// assert_eq!(4, t.determine_big_blind());
    /// ```
    pub fn button_up(&mut self) {
        let size = self.seats.size().max(1);
        let (target, is_owed) = self.next_big_blind();
        if is_owed && self.determine_big_blind() == target {
            self.log(TableAction::MoveButton(self.button));
            return;
        }
        let start = self.button;
        for _ in 0..size {
            self.button = (self.button + 1) % size;
            if self.determine_big_blind() == target {
                if self.count_occupied_seats() <= 2 {
                    // Heads-up the button is the small blind (TDA 2024 Rule 34)
                    // and acts last after the flop, so it sits on that chair.
                    self.button = self.determine_small_blind();
                }
                self.log(TableAction::MoveButton(self.button));
                return;
            }
        }
        // No position gives that big blind (fewer than two players).
        self.button = (start + 1) % size;
        self.log(TableAction::MoveButton(self.button));
    }

    /// The seat `button_up` moves the big blind to, and whether that seat owes
    /// it from an aborted hand.
    ///
    /// It is the player after the last one who posted it, unless the button has
    /// moved since, in which case the player after the one the button now gives.
    /// The posted seat wins over the derived one because the player on it may
    /// have left since; the small blind they would have posted is then dead.
    ///
    /// An aborted hand refunds its big blind, so that seat is next again
    /// (`DEFECT_068`). A button move made for an aborted hand does not count.
    fn next_big_blind(&self) -> (u8, bool) {
        let mut in_aborted_hand = false;
        let mut is_after_abort = false;
        for action in self.event_log.iter().rev() {
            match action {
                TableAction::HandAborted(_) => {
                    in_aborted_hand = true;
                    is_after_abort = true;
                }
                TableAction::NewHand | TableAction::ResetTable => in_aborted_hand = false,
                TableAction::ForcedBetBigBlind(seat, _) if in_aborted_hand => {
                    let size = self.seats.size().max(1);
                    let before = if *seat == 0 { size - 1 } else { seat - 1 };
                    return (self.next_occupied_seat_after(before, 1), true);
                }
                TableAction::ForcedBetBigBlind(seat, _) => return (self.next_occupied_seat_after(*seat, 1), false),
                TableAction::MoveButton(_) if !is_after_abort => break,
                _ => {}
            }
        }
        (self.next_occupied_seat_after(self.determine_big_blind(), 1), false)
    }

    /// Resets the table for a new hand: mucks cards, resets states, returns
    /// all cards to the deck, and sorts.
    pub fn reset(&mut self) {
        self.log(TableAction::ResetTable);
        self.muck_cards_in_play();
        self.seats.reset_state();

        let muck = std::mem::take(&mut self.muck);
        self.deck.insert_all(&muck);
        self.deck.sort_in_place();

        let deck_size = self.game.get_deck_size();
        let deck_len = self.deck.len();
        let audit = match deck_len.cmp(&deck_size) {
            std::cmp::Ordering::Less => TableAction::NotEnoughCards,
            std::cmp::Ordering::Greater => TableAction::TooManyCards,
            std::cmp::Ordering::Equal => TableAction::DeckPassesAudit,
        };
        self.log(audit);

        self.pot = 0;
        self.bet = 0;
        self.raise_increment = 0;
        // EPIC-30 Phase 2: reset per-street raise counter when starting
        // a fresh hand.
        self.raises_this_street = 0;
        // DEFECT_009 / TDA 2024 Rule 36: a fresh hand inherits no action count.
        self.actions_this_street = 0;
        self.chip_actions_this_street = 0;
        // DEFECT_012 / TDA 2024 Rule 54-B: the shortfall belongs to the hand
        // whose blinds fell short, so it dies with that hand.
        self.blind_shortfall = 0;
        self.phase = GamePhase::NewHand;
        self.dealt_hole_cards.clear();
    }

    // ── Card helpers ──────────────────────────────────────────────────────────

    /// Effective cards for a seat: hole cards + board.
    #[must_use]
    pub fn effective_player_cards(&self, seat_number: u8) -> Option<Cards> {
        let seat = self.seats.get_seat(seat_number)?;
        Some(seat.cards.cards() + self.board.clone())
    }

    // ── Showdown ──────────────────────────────────────────────────────────────

    /// Builds a [`Game`] from the current board and in-hand seat hole cards.
    /// The muck (burn cards and folded hands) becomes [`Game::dead`].
    ///
    /// Useful for invoking analysis (flop/turn/river evaluation) without going
    /// through the `TryFrom<&Table>` conversions.
    ///
    /// # Errors
    ///
    /// - `PKError::InvalidBoard` if the board cards cannot form a valid [`Board`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 1_000)),
    /// ]);
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// // build_game requires at least 3 board cards; returns Err before the flop is dealt.
    /// assert!(table.build_game().is_err());
    /// ```
    pub fn build_game(&self) -> Result<Game, PKError> {
        let size = self.seats.size() as usize;
        let mut hands = HoleCards::with_capacity(size);
        for seat in &self.seats.0 {
            if seat.is_in_hand() {
                hands.push(Two::try_from(seat.cards.as_slice()).unwrap_or_default());
            } else {
                hands.push(Two::default());
            }
        }
        let board = Board::try_from(self.board.clone())?;
        // The muck holds every burn card and every folded hand.
        Ok(Game {
            hands,
            board,
            dead: self.muck.clone(),
        })
    }

    /// EPIC-31 Phase 2: builds a per-seat [`CaseEval`] for Omaha-family
    /// games. Uses `OmahaHigh::permutations` to enumerate all 60 valid
    /// (2 hole + 3 board) five-card combinations and picks the best by
    /// `Eval` value. Mirrors the structure of
    /// `build_game().river_case_eval()` for the Holdem family — one
    /// `Eval` per seat slot, with `Eval::default()` for empty / folded
    /// seats.
    fn omaha_river_case_eval(&self) -> Result<CaseEval, PKError> {
        let board_five = Five::try_from(self.board.clone())?;
        let mut case_eval = CaseEval::new(Cards::default());
        for seat in &self.seats.0 {
            if seat.is_in_hand() && seat.cards.is_dealt() {
                match Four::try_from(seat.cards.cards()) {
                    Ok(four) => {
                        let omaha = OmahaHigh { hand: four };
                        let best = omaha
                            .permutations(&board_five)
                            .into_iter()
                            .map(Eval::from)
                            .max()
                            .unwrap_or_default();
                        case_eval.push(best);
                    }
                    Err(_) => case_eval.push(Eval::default()),
                }
            } else {
                case_eval.push(Eval::default());
            }
        }
        Ok(case_eval)
    }

    /// EPIC-32 Phase 12: builds a per-seat [`CaseEval`] for Stud-family
    /// games. Stud has no community board — each seat's 7 hole cards
    /// stand alone. Wraps `Seven::try_from(seat.cards.cards())` and
    /// `Eval::from(seven)` per seat, mirroring the Holdem `CaseEval`
    /// shape (one Eval per seat slot; `Eval::default()` for empty /
    /// folded seats).
    fn stud_river_case_eval(&self) -> CaseEval {
        let mut case_eval = CaseEval::new(Cards::default());
        for seat in &self.seats.0 {
            if seat.is_in_hand() {
                match self.stud_showdown_seven(seat) {
                    Ok(seven) => case_eval.push(Eval::from(seven)),
                    Err(_) => case_eval.push(Eval::default()),
                }
            } else {
                case_eval.push(Eval::default());
            }
        }
        case_eval
    }

    /// The seven cards a stud-family seat shows down: its private cards plus
    /// any shared 7th-street community card.
    ///
    /// Normally the board is empty and this is simply the seat's seven private
    /// cards. At a full table the deck cannot deal everyone a seventh card, so
    /// [`Self::deal_stud_street`] turns one face-up community card instead and
    /// every remaining player counts it as their seventh (`DEFECT_018`).
    ///
    /// # Errors
    ///
    /// [`PKError::NotEnoughCards`] or [`PKError::TooManyCards`] if the seat's
    /// cards plus the board do not total exactly seven.
    fn stud_showdown_seven(&self, seat: &Seat) -> Result<Seven, PKError> {
        let mut cards = seat.cards.cards();
        cards.insert_all(&self.board);
        Seven::try_from(cards)
    }

    /// EPIC-33 Phase 2: builds a per-seat [`CaseEval`] for Razz (A-5
    /// lowball). Mirrors `stud_river_case_eval` but routes each seat's
    /// 7 cards through `Eval::from_seven_razz`, which produces an Eval
    /// whose `hand_rank.value` carries the `CaliforniaHandRank` ordinal
    /// (wheel = 1 = best). Because `HandRank::cmp` already treats lower
    /// `value` as a higher hand, the same `CaseEval::winning_seats()`
    /// (max picker) selects the best Razz low.
    fn razz_river_case_eval(&self) -> CaseEval {
        let mut case_eval = CaseEval::new(Cards::default());
        for seat in &self.seats.0 {
            if seat.is_in_hand() {
                match self.stud_showdown_seven(seat) {
                    Ok(seven) => match Eval::from_seven_razz(&seven) {
                        Ok(eval) => case_eval.push(eval),
                        Err(_) => case_eval.push(Eval::default()),
                    },
                    Err(_) => case_eval.push(Eval::default()),
                }
            } else {
                case_eval.push(Eval::default());
            }
        }
        case_eval
    }

    /// EPIC-31 Phase 2 / EPIC-32 Phase 12 / EPIC-33 Phase 2: dispatch
    /// helper for the per-variant showdown eval shape.
    fn river_case_eval_for_variant(&self) -> Result<CaseEval, PKError> {
        match self.game.family() {
            crate::games::GameFamily::Omaha => self.omaha_river_case_eval(),
            crate::games::GameFamily::StudHi => Ok(self.stud_river_case_eval()),
            crate::games::GameFamily::Razz => Ok(self.razz_river_case_eval()),
            crate::games::GameFamily::Holdem => self.build_game()?.showdown_case_eval(),
        }
    }

    /// TDA 2024 Rule 20 — the order in which tied winners take odd chips
    /// (`DEFECT_011`).
    ///
    /// > First, odd chips will be broken into the smallest denomination in
    /// > play. **A)** Board games with 2 or more high or low hands: the odd chip
    /// > goes to the **first seat left of the button**. **B)** Stud, razz, and if
    /// > 2 or more high or low hands in stud/8: the odd chip goes to the **high
    /// > card by suit** in the player's 5-card winning hand.
    ///
    /// Returns `winners` sorted by that precedence — best claim first. The
    /// first clause of the rule does not apply to pkcore: chips are modelled as
    /// integers, so there is no denomination to break.
    ///
    /// The ordering lives here rather than inside the arithmetic split because
    /// the split has no domain context: it cannot see the button or the cards,
    /// and should not learn to.
    ///
    /// **Case C (hi/lo split — the odd chip in the total pot goes to the high
    /// side) is not implemented, because it is unreachable.** pkcore ships no
    /// hi/lo variant; `GameFamily` has no split-pot arm. When one lands, it
    /// belongs here.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(
    ///     (0..8).map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 5_000))).collect(),
    /// );
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(25, 50));
    ///
    /// // Button on seat 7: seat 2 is nearer its left than seat 5, so seat 2 leads.
    /// table.button = 7;
    /// assert_eq!(vec![2, 5], table.tda_odd_chip_order(&[2, 5]));
    ///
    /// // Button on seat 3: the walk wraps, so seat 5 leads and seat 2 follows.
    /// table.button = 3;
    /// assert_eq!(vec![5, 2], table.tda_odd_chip_order(&[2, 5]));
    /// ```
    #[must_use]
    pub fn tda_odd_chip_order(&self, winners: &[u8]) -> Vec<u8> {
        Tda::odd_chip_order(winners, self.game.family(), self.button, self.seats.size(), |seat| {
            self.build_eval_for_seat(seat).hand
        })
    }

    /// Splits `total` among tied `winners`, awarding odd chips by TDA 2024
    /// Rule 20 (`DEFECT_011`). Returns `(seat, share)` pairs.
    fn tda_shares(&self, total: usize, winners: &[u8]) -> Vec<(u8, usize)> {
        Tda::pair_shares(
            total,
            winners,
            self.game.family(),
            self.button,
            self.seats.size(),
            |seat| self.build_eval_for_seat(seat).hand,
        )
    }

    /// True when every seat that contributed to the pot has the same
    /// `chips_in_play`. The simple `divvy_up(pot, winners.len())` payout in
    /// `showdown_headsup` is only correct under this condition; otherwise
    /// side-pot stratification is required and the hand must be routed
    /// through `showdown_multiway`.
    fn heads_up_is_symmetric(&self) -> bool {
        let mut iter = self
            .seats
            .0
            .iter()
            .filter(|s| s.player.chips_in_play > 0)
            .map(|s| s.player.chips_in_play);
        let Some(first) = iter.next() else {
            return true;
        };
        iter.all(|c| c == first)
    }

    fn compute_hand_equity(&self) -> TableEquity {
        let mut v: Vec<SeatEquity> = Vec::new();
        for (i, seat) in self.seats.0.iter().enumerate() {
            if seat.player.chips_in_play > 0 {
                if seat.is_in_hand() {
                    v.push(SeatEquity::new(seat.player.chips_in_play, Seatbit::from(i)));
                } else {
                    v.push(SeatEquity::new(seat.player.chips_in_play, Seatbit::default()));
                }
            }
        }
        if v.is_empty() {
            TableEquity::default()
        } else {
            TableEquity::new(v)
        }
    }

    fn build_eval_for_seat(&self, seat_number: u8) -> Eval {
        // EPIC-31 Phase 2: route Omaha-family per-seat scoring through
        // the must-use-2 + must-use-3 path. Holdem family keeps the
        // existing 7-card best-of-7 logic. EPIC-33 Phase 2: route Razz
        // through the A-5 lowball evaluator.
        match self.game.family() {
            crate::games::GameFamily::Omaha => return self.build_eval_for_seat_omaha(seat_number),
            crate::games::GameFamily::Razz => {
                return self.build_eval_for_seat_razz(seat_number);
            }
            _ => {}
        }
        match self.effective_player_cards(seat_number) {
            Some(cards) => match Seven::try_from(cards) {
                Ok(seven) => Eval::from(seven),
                Err(_) => Eval::default(),
            },
            None => Eval::default(),
        }
    }

    /// EPIC-33 Phase 2: per-seat Razz eval used by post-showdown
    /// logging. Calls `Eval::from_seven_razz` so the resulting
    /// `hand_rank.value` is the `CaliforniaHandRank` ordinal (wheel =
    /// 1 = best low).
    fn build_eval_for_seat_razz(&self, seat_number: u8) -> Eval {
        let Some(seat) = self.seats.get_seat(seat_number) else {
            return Eval::default();
        };
        let Ok(seven) = self.stud_showdown_seven(seat) else {
            return Eval::default();
        };
        Eval::from_seven_razz(&seven).unwrap_or_default()
    }

    /// EPIC-31 Phase 2: per-seat Omaha eval used by post-showdown logging
    /// to remember each seat's best 5-card hand.
    fn build_eval_for_seat_omaha(&self, seat_number: u8) -> Eval {
        let Some(seat) = self.seats.get_seat(seat_number) else {
            return Eval::default();
        };
        if !seat.cards.is_dealt() {
            return Eval::default();
        }
        let Ok(four) = Four::try_from(seat.cards.cards()) else {
            return Eval::default();
        };
        let Ok(board_five) = Five::try_from(self.board.clone()) else {
            return Eval::default();
        };
        let omaha = OmahaHigh { hand: four };
        omaha
            .permutations(&board_five)
            .into_iter()
            .map(Eval::from)
            .max()
            .unwrap_or_default()
    }

    fn showdown_single_seat(&mut self) -> Result<Winnings, PKError> {
        let seats_alive = self.seats.active_in_hand();
        let seat_num = *seats_alive.first().ok_or(PKError::Fubar)?;

        let collected = self.seats.bring_it_in()?;
        self.pot += collected;
        self.bet = 0;

        let pot = self.pot;
        self.pot = 0;

        let equity = SeatEquity::new(pot, Seatbit::from(seat_num));
        let hand_result = self.build_eval_for_seat(seat_num);

        if let Some(seat) = self.seats.get_seat_mut(seat_num) {
            seat.player.chips += pot;
        } else {
            return Err(PKError::InvalidSeatNumber);
        }
        // EPIC-124a 1d: the fold-win is in the log, beside the other results.
        self.log(TableAction::AllFoldedTo(seat_num));

        Ok(Winnings::from(PotWin {
            equity,
            eval: hand_result,
        }))
    }

    fn showdown_headsup(&mut self) -> Result<Winnings, PKError> {
        // When contributors put in unequal amounts (mismatched all-ins, or folded
        // players who left chips in the pot), the simple even-split below is
        // wrong: it ignores side-pot caps and uncalled-bet returns. Delegate
        // to the multiway path, which handles side-pot stratification via
        // TableEquity::winnings.
        if !self.heads_up_is_symmetric() {
            return self.showdown_multiway();
        }

        // EPIC-31 Phase 2: dispatch on family so Omaha uses the
        // must-use-2 + must-use-3 path via `omaha_river_case_eval`.
        let case_result = self.river_case_eval_for_variant()?;
        let winners = case_result.winning_seats();

        self.close_it_out()?;
        self.seats.showdown(self.pot);

        let pot = self.pot;
        self.pot = 0;
        // TDA 2024 Rule 20 (DEFECT_011): the odd chip is placed by button
        // position, not by seat index. Iteration order below is unchanged so the
        // event log still reads in seat order; only the amounts move.
        let shares: HashMap<u8, usize> = self.tda_shares(pot, &winners).into_iter().collect();

        let mut results: Vec<PotWin> = Vec::new();

        for &winner_seat in &winners {
            let share = shares.get(&winner_seat).copied().unwrap_or(0);
            let hand_result = self.build_eval_for_seat(winner_seat);

            let (chips_in_play, player_id, hand_bard) = {
                let seat = self.seats.get_seat_mut(winner_seat).ok_or(PKError::InvalidSeatNumber)?;
                let cip = seat.player.chips_in_play;
                seat.player.chips_in_play = 0;
                seat.player.chips += share;
                (cip, seat.player.id, Bard::from(seat.cards.cards()))
            };
            let chips_won = share.saturating_sub(chips_in_play);

            self.log(TableAction::PlayerWins(
                winner_seat,
                player_id,
                hand_bard,
                chips_won,
                share,
            ));

            results.push(PotWin {
                equity: SeatEquity::new(share, Seatbit::from(winner_seat)),
                eval: hand_result,
            });
        }

        for i in 0..self.seats.0.len() {
            let idx = u8::try_from(i).unwrap_or(0);
            if self.seats.0[i].is_in_hand() && !winners.contains(&idx) {
                let cip = self.seats.0[i].player.chips_in_play;
                self.seats.0[i].player.chips_in_play = 0;
                let player_id = self.seats.0[i].player.id;
                let hand_bard = Bard::from(self.seats.0[i].cards.cards());
                self.log(TableAction::PlayerLoses(idx, player_id, hand_bard, cip));
            }
        }

        Ok(Winnings::from(results))
    }

    #[allow(clippy::too_many_lines)]
    fn showdown_multiway(&mut self) -> Result<Winnings, PKError> {
        let mut equity = self.compute_hand_equity();

        self.close_it_out()?;

        // EPIC-31 Phase 2: dispatch on family so Omaha uses the
        // must-use-2 + must-use-3 path via `omaha_river_case_eval`.
        let case_result = self.river_case_eval_for_variant()?;

        self.seats.showdown(self.pot);

        let mut per_seat: HashMap<u8, usize> = HashMap::new();
        let mut seat_evals: HashMap<u8, Eval> = HashMap::new();

        let mut overall_winners = case_result.winning_seats();
        overall_winners.sort_by(|&a, &b| {
            let rank_a = equity.player_ranking(a).unwrap_or(0);
            let rank_b = equity.player_ranking(b).unwrap_or(0);
            rank_b.cmp(&rank_a)
        });

        let mut last_winner: Option<u8> = None;
        let mut main_pot_paid = false;

        for &winner_seat in &overall_winners {
            if equity.is_empty() {
                break;
            }
            let winner_sb = Seatbit::from(winner_seat);
            let Some(winner_chip_level) = equity
                .equities()
                .iter()
                .find(|e| e.seats != Seatbit::NONE && (e.seats & winner_sb) != Seatbit::NONE)
                .map(|e| e.chips)
            else {
                // This winner's entry was already consumed by a prior layer's
                // `equity.winnings()` call — they were paid then. Continue.
                continue;
            };

            // Tied winners eligible for THIS pot layer = every overall winner
            // whose current commitment can cover the layer's cap. The earlier
            // `== winner_chip_level` form excluded tied winners with deeper
            // commitments (their entry has higher `chips`), causing the lower
            // stack to take the entire main pot uncontested when tied with a
            // deeper stack. Note: we no longer skip on a `processed_chip_levels`
            // set, because in 3+-way asymmetric ties a later iteration's winner
            // may legitimately have the same raw chip-level value as an earlier
            // iteration after side-pot subtraction (e.g., A=100, B=200, C=500
            // tied: iter 2 sees B with chips=100 — that's a *different* layer
            // than iter 1's level, even though the numeric value collides).
            let tied_at_level: Vec<u8> = overall_winners
                .iter()
                .filter(|&&s| {
                    equity.equities().iter().any(|e| {
                        e.seats != Seatbit::NONE
                            && (e.seats & Seatbit::from(s)) != Seatbit::NONE
                            && e.chips >= winner_chip_level
                    })
                })
                .copied()
                .collect();

            let Some((total, remaining)) = equity.winnings(winner_sb) else {
                break;
            };
            equity = remaining;

            // TDA 2024 Rule 20 (DEFECT_011) — applied per pot layer, since each
            // layer is its own split with its own odd chip.
            let shares: HashMap<u8, usize> = self.tda_shares(total, &tied_at_level).into_iter().collect();
            let is_main_pot = !main_pot_paid;
            main_pot_paid = true;

            for &seat_num in &tied_at_level {
                let share = shares.get(&seat_num).copied().unwrap_or(0);
                if let Some(seat) = self.seats.get_seat_mut(seat_num) {
                    seat.player.chips += share;
                }
                if is_main_pot {
                    self.log(TableAction::PlayerWinsMainPot(seat_num, share));
                } else {
                    self.log(TableAction::PlayerWinsSidePot(seat_num, share));
                }
                *per_seat.entry(seat_num).or_insert(0) += share;
                seat_evals
                    .entry(seat_num)
                    .or_insert_with(|| self.build_eval_for_seat(seat_num));
            }
            last_winner = Some(winner_seat);
        }

        while !equity.is_empty() {
            let eligible_seats: Vec<u8> = equity
                .equities()
                .iter()
                .filter(|e| e.seats != Seatbit::NONE)
                .flat_map(|e| (0u8..Seatbit::CAPACITY).filter(move |&i| e.seats.contains(i)))
                .collect();
            if eligible_seats.is_empty() {
                // Only Seatbit::NONE (dead-money) chips remain — no active
                // player can claim them.  Award them to the most recent pot
                // winner to maintain chip conservation.
                let orphaned: usize = equity
                    .equities()
                    .iter()
                    .filter(|e| e.seats == Seatbit::NONE)
                    .map(|e| e.chips)
                    .sum();
                if orphaned > 0 {
                    let recipient = last_winner.or_else(|| overall_winners.first().copied());
                    if let Some(seat_num) = recipient {
                        if let Some(seat) = self.seats.get_seat_mut(seat_num) {
                            seat.player.chips += orphaned;
                        }
                        *per_seat.entry(seat_num).or_insert(0) += orphaned;
                        seat_evals
                            .entry(seat_num)
                            .or_insert_with(|| self.build_eval_for_seat(seat_num));
                        self.log(TableAction::PlayerWinsSidePot(seat_num, orphaned));
                    }
                }
                break;
            }

            let best_result = eligible_seats
                .iter()
                .filter_map(|&s| case_result.get(s as usize))
                .max()
                .copied();
            let Some(best) = best_result else { break };

            let side_winners: Vec<u8> = eligible_seats
                .iter()
                .filter(|&&s| case_result.get(s as usize) == Some(&best))
                .copied()
                .collect();
            if side_winners.is_empty() {
                break;
            }

            let winner_with_lowest = *side_winners
                .iter()
                .min_by_key(|&&s| {
                    equity
                        .equities()
                        .iter()
                        .find(|e| e.seats != Seatbit::NONE && (e.seats & Seatbit::from(s)) != Seatbit::NONE)
                        .map_or(usize::MAX, |e| e.chips)
                })
                .unwrap_or(&side_winners[0]);

            let tied_side: Vec<u8> = side_winners
                .iter()
                .filter(|&&s| {
                    equity
                        .equities()
                        .iter()
                        .any(|e| e.seats != Seatbit::NONE && (e.seats & Seatbit::from(s)) != Seatbit::NONE)
                })
                .copied()
                .collect();

            let Some((total, remaining)) = equity.winnings(Seatbit::from(winner_with_lowest)) else {
                break;
            };
            equity = remaining;

            // TDA 2024 Rule 20 (DEFECT_011).
            let shares: HashMap<u8, usize> = self.tda_shares(total, &tied_side).into_iter().collect();
            for &seat_num in &tied_side {
                let share = shares.get(&seat_num).copied().unwrap_or(0);
                if let Some(seat) = self.seats.get_seat_mut(seat_num) {
                    seat.player.chips += share;
                }
                self.log(TableAction::PlayerWinsSidePot(seat_num, share));
                *per_seat.entry(seat_num).or_insert(0) += share;
                seat_evals
                    .entry(seat_num)
                    .or_insert_with(|| self.build_eval_for_seat(seat_num));
            }
            last_winner = Some(winner_with_lowest);
        }

        self.pot = 0;

        let results: Vec<PotWin> = per_seat
            .into_iter()
            .map(|(seat, chips)| PotWin {
                equity: SeatEquity::new(chips, Seatbit::from(seat)),
                eval: seat_evals.remove(&seat).unwrap_or_default(),
            })
            .collect();

        Ok(Winnings::from(results))
    }

    /// Awards the pot without resetting the table.
    ///
    /// This is the fine tier of [`end_hand`](Self::end_hand), which is exactly
    /// `showdown()` + [`reset`](Self::reset) +
    /// [`audit_chip_total`](Self::audit_chip_total). Call this one when you
    /// need to observe the table *between* the award and the reset — a
    /// spectator UI rendering the showdown while the board and hole cards are
    /// still in play, for instance. Without it the only way to see that state
    /// is to `clone` the whole table before calling `end_hand`.
    ///
    /// Dispatches on how many seats are still in the hand: one is a fold-win,
    /// two is the heads-up path, more is the side-pot-aware multiway path.
    /// Chips move to the winners and `pot` drops to zero; nothing else is
    /// touched, so `board`, `dealt_hole_cards` and every seat's cards survive
    /// the call.
    ///
    /// Use one tier or the other, never both: `showdown()` zeroes the pot, so
    /// a following `end_hand()` would resolve an empty pot and hand back
    /// [`Winnings`] worth nothing.
    ///
    /// # Errors
    ///
    /// - [`PKError::ActionIsntFinished`] if the hand is not yet over.
    /// - [`PKError::Fubar`] if no players are in the hand.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::casino::action::PlayerAction;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 1_000)),
    /// ]);
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// table.act_forced_bets().unwrap();
    /// table.deal_cards_to_seats().unwrap();
    ///
    /// // The small blind folds, so seat 1 wins by default.
    /// let folder = table.next_to_act();
    /// table.apply_action(folder, PlayerAction::Fold).unwrap();
    ///
    /// // The award happens, but the table is NOT reset: the board and every
    /// // seat's cards are still in play, so a UI can render the result.
    /// let winnings = table.showdown().unwrap();
    /// assert_eq!(1, winnings.len());
    /// assert_eq!(0, table.pot);
    /// assert!(!table.dealt_hole_cards.is_empty());
    ///
    /// // Finish the hand yourself.
    /// table.reset();
    /// table.audit_chip_total().unwrap();
    /// assert_eq!(2_000, table.table_chip_count());
    /// ```
    pub fn showdown(&mut self) -> Result<Winnings, PKError> {
        if !self.is_game_over() {
            return Err(PKError::ActionIsntFinished);
        }

        match self.seats.active_in_hand().len() {
            0 => Err(PKError::Fubar),
            1 => self.showdown_single_seat(),
            2 => self.showdown_headsup(),
            _ => self.showdown_multiway(),
        }
    }

    /// Asserts that chips were conserved across the hand.
    ///
    /// Compares [`table_chip_count`](Self::table_chip_count) against
    /// `hand_chip_total`, the total snapshotted when the hand started. This is
    /// the third of the three calls [`end_hand`](Self::end_hand) composes, and
    /// it is separately callable so a caller driving the fine tier can run the
    /// same books check the coarse tier runs.
    ///
    /// # Errors
    ///
    /// [`PKError::ChipAuditFailed`] when the two totals disagree. The
    /// mismatch is also written to `event_log` as
    /// [`TableAction::ChipAuditFailed`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// table.act_forced_bets().unwrap();
    ///
    /// // Nothing has left the table, so the books balance.
    /// table.audit_chip_total().unwrap();
    /// ```
    pub fn audit_chip_total(&mut self) -> Result<(), PKError> {
        let actual = self.table_chip_count();
        if actual != self.hand_chip_total {
            self.log(TableAction::ChipAuditFailed(self.hand_chip_total, actual));
            return Err(PKError::ChipAuditFailed {
                expected: self.hand_chip_total,
                actual,
            });
        }
        Ok(())
    }

    /// Writes the whole table down as compact `postcard` bytes, mid-hand.
    ///
    /// # These bytes are the future of the hand
    ///
    /// The snapshot carries the **undealt deck, in order**. Anyone holding it
    /// can read the runout before it happens. Store it in the host's private
    /// storage; never send it to a player or a spectator. Use
    /// [`PokerSession::view`](crate::casino::session::PokerSession::view) for
    /// anything a person is allowed to see.
    ///
    /// The shape on the wire is [`TableState`], not `Table` itself, so the
    /// engine's fields stay free to change — see [the module
    /// docs](crate::casino::table::snapshot).
    ///
    /// # Errors
    ///
    /// [`PKError::SnapshotCorrupt`] if the state cannot be encoded, which in
    /// practice means an allocation failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    /// use pkcore::casino::action::PlayerAction;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 1_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 1_000)),
    /// ]);
    /// let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// table.act_forced_bets().unwrap();
    /// table.deal_cards_to_seats().unwrap();
    ///
    /// // Stop mid-hand, write it down, and bring it back.
    /// let bytes = table.snapshot().unwrap();
    /// let restored = Table::restore(&bytes).unwrap();
    ///
    /// assert_eq!(table, restored);
    /// assert_eq!(table.next_to_act(), restored.next_to_act());
    /// ```
    pub fn snapshot(&self) -> Result<Vec<u8>, PKError> {
        let state = TableState::from(self);
        postcard::to_allocvec(&state).map_err(|_| PKError::SnapshotCorrupt)
    }

    /// Rebuilds a table from [`snapshot`](Self::snapshot) bytes. Play continues
    /// identically — the undealt deck order is preserved, so the runout is the
    /// one the original table would have dealt.
    ///
    /// # Errors
    ///
    /// - [`PKError::SnapshotCorrupt`] if the bytes do not decode.
    /// - [`PKError::SnapshotVersion`] if the payload's version tag is not
    ///   [`SNAPSHOT_VERSION`]. Checked before any other field is read, so a
    ///   mismatched payload is never half-applied.
    /// - [`PKError::InvalidCardIndex`] if a card index does not parse.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::Table;
    ///
    /// // Garbage is refused, not silently accepted.
    /// assert!(Table::restore(&[0xff, 0xff, 0xff]).is_err());
    /// ```
    pub fn restore(bytes: &[u8]) -> Result<Self, PKError> {
        TableState::check_version(bytes)?;
        let state: TableState = postcard::from_bytes(bytes).map_err(|_| PKError::SnapshotCorrupt)?;
        Table::try_from(&state)
    }

    /// Resolves the hand (showdown or fold-win) and resets the table.
    ///
    /// A composition of three separately callable steps:
    /// [`showdown`](Self::showdown) → [`reset`](Self::reset) →
    /// [`audit_chip_total`](Self::audit_chip_total). Drop to those when you
    /// need to see the table between the award and the reset; stay here
    /// otherwise. Calling both tiers on one hand double-resolves it.
    ///
    /// # Errors
    ///
    /// - `PKError::ActionIsntFinished` if the hand is not yet over.
    /// - `PKError::Fubar` if no players are in hand.
    /// - `PKError::ChipAuditFailed` if chips were not conserved.
    pub fn end_hand(&mut self) -> Result<Winnings, PKError> {
        // DEFECT_055: refuse before logging; `EndHand` still precedes the award events.
        if !self.is_game_over() {
            return Err(PKError::ActionIsntFinished);
        }
        self.log(TableAction::EndHand);

        let winnings = self.showdown()?;

        // Reset before the audit so the table is left in a clean state even if
        // the audit fails and the caller decides to continue.
        self.reset();
        self.audit_chip_total()?;

        Ok(winnings)
    }

    /// Unwinds a hand that cannot be completed, returning every committed chip
    /// to the stack it came from and resetting the table for the next hand.
    ///
    /// This is the counterpart to [`Self::end_hand`] for the case where there
    /// is no showdown to resolve — a dealing failure mid-hand, most often a
    /// dry deck. `end_hand` cannot serve: it refuses a hand that is not over,
    /// and a hand that failed to deal never becomes over (`DEFECT_019`).
    ///
    /// Returns the total number of chips refunded.
    ///
    /// # Errors
    ///
    /// [`PKError::ChipAuditFailed`] if the table's chip count after the unwind
    /// does not match the total snapshotted when the hand started. The refund
    /// still happens; the error reports that the books do not balance.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::casino::table::{Player, Seat, Seats, Table};
    /// use pkcore::casino::game::ForcedBets;
    ///
    /// let seats = Seats::new(vec![
    ///     Seat::new(Player::new_with_chips("A".to_string(), 5_000)),
    ///     Seat::new(Player::new_with_chips("B".to_string(), 5_000)),
    /// ]);
    /// let mut t = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
    /// t.act_forced_bets().unwrap();
    ///
    /// // The blinds are committed; the abort hands them back.
    /// assert_eq!(150, t.abort_hand().unwrap());
    /// assert_eq!(0, t.pot);
    /// assert_eq!(10_000, t.table_chip_count());
    /// ```
    pub fn abort_hand(&mut self) -> Result<usize, PKError> {
        // `chips_in_play` is cumulative for the hand and already includes
        // whatever sits in `player.bet`, so refunding it and zeroing `bet`
        // returns each player to their pre-hand stack exactly once.
        let mut refunded = 0;
        for seat in &mut self.seats.0 {
            if seat.is_empty() {
                continue;
            }
            let committed = seat.player.chips_in_play;
            seat.player.chips += committed;
            seat.player.bet = 0;
            seat.player.chips_in_play = 0;
            refunded += committed;
        }
        self.pot = 0;
        self.log(TableAction::HandAborted(refunded));
        self.reset();

        let actual = self.table_chip_count();
        if actual != self.hand_chip_total {
            self.log(TableAction::ChipAuditFailed(self.hand_chip_total, actual));
            return Err(PKError::ChipAuditFailed {
                expected: self.hand_chip_total,
                actual,
            });
        }

        Ok(refunded)
    }
}

/// A six-handed No Limit Hold'em table with 50/100 blinds, every seat empty
/// and a full sorted deck. Used by demos, doc examples, and quick
/// experiments.
///
/// Mirrors the default the retired `TableCelled` engine used, which
/// EPIC-83 Phase 3 removes.
impl Default for Table {
    fn default() -> Self {
        let seats = Seats::new(
            (0..6)
                .map(|_| {
                    Seat::new_with_cards(
                        Player::default(),
                        BoxedCards::blanks(GameType::NoLimitHoldem.cards_per_player() as usize),
                    )
                })
                .collect(),
        );
        // `docs/audits/KERNEL_PURITY_AUDIT.md` fix 1a: nil from the start, so `TableOpen` logs nil too.
        let mut table = Table::nlh_from_seats_with_id(seats, ForcedBets::new(50, 100), Uuid::nil());
        table.name = "Default No Limit Hold'em Table".to_string();
        table
    }
}

impl Display for Table {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Table: {} [{}]", self.name, self.id)?;
        writeln!(f, "Game: {:?}", self.game)?;
        writeln!(f, "Phase: {:?}", self.phase)?;
        writeln!(f, "Dealer Position: {}", self.button)?;
        writeln!(f, "Board: {}", self.board)?;
        if self.pot > 0 {
            writeln!(f, "Pot Size: {}", self.pot)?;
        }
        write!(f, "{}", self.seats)
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod casino__table_tests {
    use super::*;
    use crate::arrays::three::Three;
    use crate::casino::game::ForcedBets;
    use crate::casino::state::PlayerState;
    use crate::prelude::Forgiving;
    use crate::util::data::TestData;

    fn seats_with_fixed_ids() -> Seats {
        Seats::new(vec![
            Seat::new(Player::with_id(Uuid::from_u128(1), "Alice".to_string(), 10_000)),
            Seat::new(Player::with_id(Uuid::from_u128(2), "Bob".to_string(), 10_000)),
        ])
    }

    const TABLE_ID: Uuid = Uuid::from_u128(42);

    #[test]
    fn act_shuffle_deck_with__same_seed_gives_same_deck() {
        use rand::SeedableRng;
        let shuffled = |seed: u64| {
            let mut table = Table::nlh_from_seats_with_id(seats_with_fixed_ids(), ForcedBets::new(50, 100), TABLE_ID);
            table.act_shuffle_deck_with(&mut rand::rngs::SmallRng::seed_from_u64(seed));
            // `Cards` compares as a set, so compare the ordered rendering.
            table.deck.to_string()
        };
        assert_eq!(shuffled(7), shuffled(7));
        assert_ne!(shuffled(7), shuffled(8));
    }

    #[test]
    fn act_shuffle_deck_with__logs_the_shuffle_and_keeps_every_card() {
        use rand::SeedableRng;
        let mut table = Table::nlh_from_seats_with_id(seats_with_fixed_ids(), ForcedBets::new(50, 100), TABLE_ID);
        let before = table.deck.len();
        table.act_shuffle_deck_with(&mut rand::rngs::SmallRng::seed_from_u64(7));
        assert_eq!(GamePhase::ShuffleNewDeck, table.phase);
        assert_eq!(Some(&TableAction::ShuffleDeck), table.event_log.last());
        assert_eq!(before, table.deck.len());
    }

    fn assert_opened_with(table: &Table, id: Uuid) {
        assert_eq!(id, table.id);
        assert_eq!(Some(&TableAction::TableOpen(id)), table.event_log.first());
    }

    #[test]
    fn nlh_from_seats_with_id__uses_the_given_id() {
        let table = Table::nlh_from_seats_with_id(seats_with_fixed_ids(), ForcedBets::new(50, 100), TABLE_ID);
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(GameType::NoLimitHoldem, table.game);
    }

    #[test]
    fn nlh_primed_with_id__uses_the_given_id_and_the_primed_deck() {
        let primed = Cards::forgiving_from_str("A♠ K♠ Q♠ J♠");
        let table = Table::nlh_primed_with_id(seats_with_fixed_ids(), &primed, ForcedBets::new(50, 100), TABLE_ID);
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(primed, table.deck);
    }

    #[test]
    fn limit_holdem_from_seats_with_id__uses_the_given_id() {
        let table = Table::limit_holdem_from_seats_with_id(seats_with_fixed_ids(), 100, 200, 3, TABLE_ID);
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(GameType::LimitHoldem, table.game);
    }

    #[test]
    fn plo_from_seats_with_id__uses_the_given_id() {
        let table = Table::plo_from_seats_with_id(seats_with_fixed_ids(), (5, 10), TABLE_ID);
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(GameType::PLO, table.game);
    }

    #[test]
    fn stud_hi_from_seats_with_id__uses_the_given_id() {
        let table = Table::stud_hi_from_seats_with_id(seats_with_fixed_ids(), 2, 5, 20, 40, TABLE_ID).unwrap();
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(GameType::StudHi, table.game);
    }

    #[test]
    fn razz_from_seats_with_id__uses_the_given_id() {
        let table = Table::razz_from_seats_with_id(seats_with_fixed_ids(), 2, 5, 20, 40, TABLE_ID).unwrap();
        assert_opened_with(&table, TABLE_ID);
        assert_eq!(GameType::Razz, table.game);
    }

    #[test]
    fn stud_family_with_id__too_many_seats_errors() {
        let seats = Seats::new(
            (0..=Table::MAX_STUD_SEATS)
                .map(|i| Seat::new(Player::with_id(Uuid::from_u128(i as u128 + 1), format!("P{i}"), 100)))
                .collect(),
        );
        assert!(Table::stud_hi_from_seats_with_id(seats.clone(), 2, 5, 20, 40, TABLE_ID).is_err());
        assert!(Table::razz_from_seats_with_id(seats, 2, 5, 20, 40, TABLE_ID).is_err());
    }

    #[cfg(feature = "entropy")]
    #[test]
    fn variant_with_id_twins_match_their_entropy_shims_apart_from_the_id() {
        fn renamed(mut table: Table) -> Table {
            table.id = TABLE_ID;
            table.event_log[0] = TableAction::TableOpen(TABLE_ID);
            table
        }
        let seats = seats_with_fixed_ids;
        let forced = ForcedBets::new(50, 100);
        let primed = Cards::forgiving_from_str("A♠ K♠ Q♠ J♠");
        assert_eq!(
            renamed(Table::nlh_from_seats(seats(), forced)),
            Table::nlh_from_seats_with_id(seats(), forced, TABLE_ID)
        );
        assert_eq!(
            renamed(Table::nlh_primed(seats(), &primed, forced)),
            Table::nlh_primed_with_id(seats(), &primed, forced, TABLE_ID)
        );
        assert_eq!(
            renamed(Table::limit_holdem_from_seats(seats(), 100, 200, 3)),
            Table::limit_holdem_from_seats_with_id(seats(), 100, 200, 3, TABLE_ID)
        );
        assert_eq!(
            renamed(Table::plo_from_seats(seats(), (5, 10))),
            Table::plo_from_seats_with_id(seats(), (5, 10), TABLE_ID)
        );
        assert_eq!(
            renamed(Table::stud_hi_from_seats(seats(), 2, 5, 20, 40).unwrap()),
            Table::stud_hi_from_seats_with_id(seats(), 2, 5, 20, 40, TABLE_ID).unwrap()
        );
        assert_eq!(
            renamed(Table::razz_from_seats(seats(), 2, 5, 20, 40).unwrap()),
            Table::razz_from_seats_with_id(seats(), 2, 5, 20, 40, TABLE_ID).unwrap()
        );
    }

    #[test]
    fn from_seats_with_id__opens_the_event_log_with_the_given_id() {
        let id = Uuid::from_u128(42);
        let table = Table::from_seats_with_id(
            seats_with_fixed_ids(),
            GameType::NoLimitHoldem,
            ForcedBets::new(50, 100),
            id,
        );
        assert_eq!(id, table.id);
        assert_eq!(Some(&TableAction::TableOpen(id)), table.event_log.first());
    }

    #[test]
    fn from_seats_with_id__same_inputs_give_equal_tables() {
        let id = Uuid::from_u128(42);
        let first = Table::from_seats_with_id(
            seats_with_fixed_ids(),
            GameType::NoLimitHoldem,
            ForcedBets::new(50, 100),
            id,
        );
        let second = Table::from_seats_with_id(
            seats_with_fixed_ids(),
            GameType::NoLimitHoldem,
            ForcedBets::new(50, 100),
            id,
        );
        assert_eq!(first, second);
    }

    #[test]
    fn from_seats_with_id__matches_from_seats_apart_from_the_table_id() {
        let id = Uuid::from_u128(42);
        let mut shim = Table::from_seats(
            seats_with_fixed_ids(),
            GameType::NoLimitHoldem,
            ForcedBets::new(50, 100),
        );
        shim.id = id;
        shim.event_log[0] = TableAction::TableOpen(id);
        let injected = Table::from_seats_with_id(
            seats_with_fixed_ids(),
            GameType::NoLimitHoldem,
            ForcedBets::new(50, 100),
            id,
        );
        assert_eq!(shim, injected);
    }

    fn make_two_player_table() -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
        ]);
        Table::nlh_from_seats(seats, ForcedBets::new(50, 100))
    }

    fn make_three_player_table() -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Carol".to_string(), 10_000)),
        ]);
        Table::nlh_from_seats(seats, ForcedBets::new(50, 100))
    }

    fn make_three_player_plo_table() -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Carol".to_string(), 10_000)),
        ]);
        Table::plo_from_seats(seats, (50, 100))
    }

    fn make_stud_table(player_count: usize) -> Table {
        let seats = Seats::new(
            (0..player_count)
                .map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 10_000)))
                .collect(),
        );
        Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap()
    }

    /// `DEFECT_018`: seven seats is the largest stud field that fits in a
    /// 52-card deck without help — 7 × 7 = 49.
    #[test]
    fn deal_stud_street_seven_players_reaches_seventh_street() {
        let mut table = make_stud_table(7);
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();

        for street in [
            GamePhase::Stud4th,
            GamePhase::Stud5th,
            GamePhase::Stud6th,
            GamePhase::Stud7th,
        ] {
            table.deal_stud_street(street).unwrap();
        }

        assert_eq!(GamePhase::Stud7th, table.phase);
        assert!(table.board.is_empty(), "no community card is needed at seven seats");
        for seat in &table.seats.0 {
            assert!(seat.cards.is_dealt(), "every seat holds seven private cards");
        }
    }

    /// `DEFECT_018`: eight seats need 56 cards. The standard rule is a single
    /// face-up community card on 7th street, shared by everyone.
    #[test]
    fn deal_stud_street_eight_players_uses_community_card_on_seventh() {
        let mut table = make_stud_table(8);
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();

        for street in [GamePhase::Stud4th, GamePhase::Stud5th, GamePhase::Stud6th] {
            table.deal_stud_street(street).unwrap();
        }
        table.deal_stud_street(GamePhase::Stud7th).unwrap();

        assert_eq!(GamePhase::Stud7th, table.phase);
        assert_eq!(1, table.board.len(), "exactly one shared 7th-street card");
    }

    /// `DEFECT_018`: the shared 7th-street card is only a fix if the showdown
    /// counts it. With six private cards and one community card, every seat
    /// must still evaluate a real seven-card hand — not `Eval::default()`.
    #[test]
    fn stud_river_case_eval_counts_the_community_card() {
        let mut table = make_stud_table(8);
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        for street in [
            GamePhase::Stud4th,
            GamePhase::Stud5th,
            GamePhase::Stud6th,
            GamePhase::Stud7th,
        ] {
            table.deal_stud_street(street).unwrap();
        }
        assert_eq!(1, table.board.len(), "the fix under test must have fired");

        let case_eval = table.stud_river_case_eval();

        for (i, eval) in case_eval.iter().enumerate() {
            assert_ne!(
                Eval::default(),
                *eval,
                "seat {i} evaluated to a default hand; the community card was not counted"
            );
        }
    }

    /// `DEFECT_018`: same for Razz, which shares the street machine.
    #[test]
    fn razz_river_case_eval_counts_the_community_card() {
        let seats = Seats::new(
            (0..8)
                .map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 10_000)))
                .collect(),
        );
        let mut table = Table::razz_from_seats(seats, 2, 5, 20, 40).unwrap();
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        for street in [
            GamePhase::Stud4th,
            GamePhase::Stud5th,
            GamePhase::Stud6th,
            GamePhase::Stud7th,
        ] {
            table.deal_stud_street(street).unwrap();
        }
        assert_eq!(1, table.board.len(), "the fix under test must have fired");

        let case_eval = table.razz_river_case_eval();

        for (i, eval) in case_eval.iter().enumerate() {
            assert_ne!(Eval::default(), *eval, "seat {i} evaluated to a default Razz hand");
        }
    }

    /// `DEFECT_018`: nine-handed stud cannot be dealt at all — 9 × 6 = 54
    /// exceeds the deck before 7th street is even reached. The constructor
    /// must refuse rather than build an undealable table.
    #[test]
    fn stud_constructors_reject_more_than_eight_seats() {
        let nine = || {
            Seats::new(
                (0..9)
                    .map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 10_000)))
                    .collect(),
            )
        };

        assert!(matches!(
            Table::stud_hi_from_seats(nine(), 2, 5, 20, 40),
            Err(PKError::TooManyPlayers)
        ));
        assert!(matches!(
            Table::razz_from_seats(nine(), 2, 5, 20, 40),
            Err(PKError::TooManyPlayers)
        ));
    }

    fn make_three_player_razz_table() -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Carol".to_string(), 10_000)),
        ]);
        Table::razz_from_seats(seats, 2, 5, 20, 40).unwrap()
    }

    fn make_three_player_stud_table() -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Carol".to_string(), 10_000)),
        ]);
        // ante 2, bring-in 5, small bet 20, big bet 40.
        Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap()
    }

    #[test]
    fn min_raise_to_completes_stud_bring_in() {
        let mut table = make_three_player_stud_table();
        table.phase = GamePhase::Stud3rd;
        // With only the 5 bring-in posted, the minimum legal raise completes
        // to one full small bet (20), NOT bring-in + small bet (25).
        table.bet = 5;
        assert_eq!(20, table.min_raise_to());
        // Once completed, raises step by the full small bet: 20 -> 40 -> 60.
        table.bet = 20;
        assert_eq!(40, table.min_raise_to());
        table.bet = 40;
        assert_eq!(60, table.min_raise_to());
    }

    #[test]
    fn stud_completion_to_small_bet_is_legal() {
        let mut table = make_three_player_stud_table();
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        table.act_bring_in().unwrap();
        // The bring-in posted the partial 5; the next actor completes to the
        // full small bet (20). Before the fix this failed with
        // InsufficientIncrement (the engine demanded 25).
        let completer = table.next_to_act();
        assert!(table.act_raise(completer, 20).is_ok());
        assert_eq!(20, table.bet);
    }

    #[test]
    fn stud_fixed_limit_raise_must_be_exact() {
        let mut table = make_three_player_stud_table();
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        table.act_bring_in().unwrap();
        let completer = table.next_to_act();
        // Fixed-limit allows exactly one raise-to (completion to 20); an
        // in-between amount like 22 — which NLHE/PLO would accept — is illegal.
        assert!(matches!(
            table.act_raise(completer, 22),
            Err(PKError::ExceedsBettingCap)
        ));
        // The rejected raise left state intact (pre-validation before mutation),
        // so the exact completion still succeeds.
        assert!(table.act_raise(completer, 20).is_ok());
    }

    #[test]
    fn stud_antes_are_dead_money() {
        let mut table = make_three_player_stud_table(); // ante 2, bring-in 5
        table.act_forced_bets().unwrap();
        // Three antes of 2 go straight to the pot; none sits in a street bet.
        assert_eq!(6, table.pot);
        for i in 0..3 {
            let seat = table.seats.get_seat(i).unwrap();
            assert_eq!(0, seat.player.bet, "ante must not sit in the street bet");
            assert_eq!(9_998, seat.player.chips); // 10_000 - ante 2
        }
        // Chip conservation: nothing created or destroyed by the antes.
        assert_eq!(30_000, table.table_chip_count());
        // The bring-in posts the FULL 5 (not 5 - 2), and a non-bring-in seat
        // owes the full bring-in with no ante credit.
        table.deal_stud_3rd_street().unwrap();
        table.act_bring_in().unwrap();
        assert_eq!(5, table.bet);
        let actor = table.next_to_act();
        assert_eq!(5, table.to_call(actor));
    }

    // P9a — an ante large enough to felt a seat must transition it to all-in,
    // otherwise it ends chips=0/bet=0/YetToAct: is_all_in() stays false, betting
    // never completes, and run_street stalls. The old post_dead_ante path only
    // moved chips and dropped the all-in transition that act_bet_internal owns.
    #[test]
    fn stud_ante_that_felts_a_seat_transitions_it_all_in() {
        let seats = Seats::new(vec![
            // Shorty's entire 2-chip stack goes to the 2-chip ante.
            Seat::new(Player::new_with_chips("Shorty".to_string(), 2)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Carol".to_string(), 10_000)),
        ]);
        let mut table = Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap();
        table.act_forced_bets().unwrap();
        let shorty = table.seats.get_seat(0).unwrap();
        assert_eq!(0, shorty.player.chips, "the whole stack went to the ante");
        assert_eq!(2, shorty.player.chips_in_play, "ante tracked as dead money");
        assert!(
            shorty.player.is_all_in(),
            "an ante-felted seat must be all-in so betting can complete"
        );
        // Chip conservation still holds across the felting.
        assert_eq!(20_002, table.table_chip_count());
    }

    // P9h — an occupied seat sitting Out with chips must not be charged the ante
    // (it is never dealt into the hand). Only reachable by setting the pub state
    // field directly; the is_active() guard in post_dead handles it.
    #[test]
    fn post_dead_ante_does_not_charge_an_out_seat_with_chips() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
        ]);
        let mut table = Table::stud_hi_from_seats(seats, 2, 5, 20, 40).unwrap();
        table.seats.get_seat_mut(1).unwrap().player.state = PlayerState::Out;
        table.act_antes().unwrap();
        assert_eq!(
            10_000,
            table.seats.get_seat(1).unwrap().player.chips,
            "an Out seat must not be charged the ante"
        );
        assert_eq!(2, table.pot, "only the one active seat antes");
    }

    #[test]
    fn table_nlh_from_seats() {
        let table = make_two_player_table();
        assert_eq!(2, table.seats.size());
        assert_eq!(0, table.pot);
        assert_eq!(GameType::NoLimitHoldem, table.game);
        assert_eq!(GamePhase::NewHand, table.phase);
    }

    #[test]
    fn table_act_forced_bets() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();

        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        assert_eq!(50, table.seats.get_seat(sb).unwrap().player.bet);
        assert_eq!(100, table.seats.get_seat(bb).unwrap().player.bet);
    }

    /// In heads-up the button (seat 0) is the SB, the other player is BB.
    #[test]
    fn table_hu_button_is_small_blind() {
        let table = make_two_player_table(); // button = 0
        assert_eq!(0, table.determine_small_blind(), "button should be SB in HU");
        assert_eq!(1, table.determine_big_blind(), "non-button should be BB in HU");
    }

    /// In heads-up the SB (button) acts first preflop.
    #[test]
    fn table_hu_utg_is_button() {
        let mut table = make_two_player_table(); // button = 0
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        // UTG preflop must be the button (seat 0 = SB) in heads-up.
        assert_eq!(0, table.determine_utg());
    }

    /// After `button_up` in HU the new button (seat 1) becomes SB.
    #[test]
    fn table_hu_button_up_swaps_roles() {
        let mut table = make_two_player_table();
        table.button_up(); // button → 1
        assert_eq!(1, table.determine_small_blind(), "new button (1) should be SB");
        assert_eq!(0, table.determine_big_blind(), "seat 0 should now be BB");
    }

    #[test]
    fn table_deal_cards_to_seats() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        assert!(table.seats.are_dealt());
    }

    #[test]
    fn table_deal_flop() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        // SB calls BB; BB checks option — bets are equal (100 each).
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb).unwrap();
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        assert_eq!(3, table.board.len());
        assert!(table.is_flop());
    }

    #[test]
    fn table_deal_turn() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb).unwrap();
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        // Post-flop: both check to complete betting.
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_turn().unwrap();
        assert_eq!(4, table.board.len());
    }

    // `legal_actions` is exercised in the bot-profiles-gated
    // `transition_surface_tests` module at the end of this file, alongside
    // `apply_action` (both require `casino::action::PlayerAction`).

    #[test]
    fn table_act_fold() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_fold(utg).unwrap();
        assert_eq!(PlayerState::Fold, table.seats.get_seat(utg).unwrap().player.state);
    }

    #[test]
    fn dealt_hole_cards_survive_fold() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        // All 3 seats should have their dealt cards recorded.
        assert_eq!(3, table.dealt_hole_cards.len());

        let utg = table.determine_utg();
        let utg_cards_before = table.dealt_hole_cards.get(&utg).cloned().unwrap();

        table.act_fold(utg).unwrap();

        // Seat's live cards are blanked after fold.
        assert!(!table.seats.get_seat(utg).unwrap().cards.is_dealt());
        // But dealt_hole_cards still has the original cards.
        assert_eq!(Some(&utg_cards_before), table.dealt_hole_cards.get(&utg));
    }

    #[test]
    fn dealt_hole_cards_cleared_on_reset() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        assert!(!table.dealt_hole_cards.is_empty());
        table.reset();
        assert!(table.dealt_hole_cards.is_empty());
    }

    #[test]
    fn dealt_hole_cards_inject() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.inject_hole_cards(&[(0, "A♠ K♠"), (1, "7♦ 2♣")]).unwrap();
        assert_eq!(2, table.dealt_hole_cards.len());
        let seat0 = table.dealt_hole_cards.get(&0).unwrap();
        let seat1 = table.dealt_hole_cards.get(&1).unwrap();
        assert_eq!("A♠ K♠", seat0.to_string());
        assert_eq!("7♦ 2♣", seat1.to_string());
    }

    #[test]
    fn table_act_bet() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_bet(utg, 200).unwrap();
        assert_eq!(200, table.seats.get_seat(utg).unwrap().player.bet);
        assert_eq!(200, table.bet);
    }

    #[test]
    fn table_act_call() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_call(utg).unwrap();
        assert_eq!(PlayerState::Call(100), table.seats.get_seat(utg).unwrap().player.state);
    }

    #[test]
    fn table_act_raise() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_raise(utg, 300).unwrap();
        assert_eq!(PlayerState::Raise(300), table.seats.get_seat(utg).unwrap().player.state);
    }

    #[test]
    fn table_act_raise__under_minimum_does_not_corrupt_state() {
        // Regression test: an under-minimum raise used to deduct chips and set the
        // player to Raise(_) before the increment check failed. After corruption the
        // seat was no longer "next to act", causing every subsequent raise to fail with
        // TableActionOutOfOrder.  The fix pre-validates before touching any state.
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();

        // table.bet = 100 (BB), min_raise = 100, so minimum raise-to = 200.
        // Raising to 150 is below the minimum.
        let chips_before = table.seats.get_seat(utg).unwrap().player.chips;
        let err = table.act_raise(utg, 150);
        assert!(err.is_err(), "expected InsufficientIncrement but got Ok");

        // Seat state must be unchanged — same chips, still next to act.
        assert_eq!(chips_before, table.seats.get_seat(utg).unwrap().player.chips);
        assert_eq!(utg, table.next_to_act());

        // A valid raise to 300 must now succeed on the same seat.
        table.act_raise(utg, 300).unwrap();
        assert_eq!(PlayerState::Raise(300), table.seats.get_seat(utg).unwrap().player.state);
    }

    #[test]
    fn table_act_all_in() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_all_in(utg).unwrap();
        assert!(table.seats.get_seat(utg).unwrap().player.is_all_in());
    }

    /// `DEFECT_025`: with every live seat all-in, calling `act()` must run the
    /// board out and settle. It used to deal the turn, reset both seats to
    /// `YetToAct` with no chips behind, and stall there forever.
    #[test]
    fn act_runs_out_the_board_when_every_live_seat_is_all_in() {
        let mut table = make_two_player_table();
        table.act().unwrap();
        let first = table.next_to_act();
        table.act_all_in(first).unwrap();
        let second = table.next_to_act();
        table.act_call(second).unwrap();

        // Three streets to deal and one settlement: anything past that is a stall.
        for _ in 0..8 {
            if table.event_count(&TableAction::EndHand) > 0 {
                break;
            }
            table.act().unwrap();
        }

        assert_eq!(1, table.event_count(&TableAction::EndHand), "the hand never settled");
        assert!(table.event_log.iter().any(|a| matches!(a, TableAction::DealtRiver(_))));
        assert_eq!(0, table.pot);
        assert_eq!(20_000, table.seats.total_chip_count());
    }

    /// `DEFECT_060`: `act()` found the blinds of hand one in the log, so it
    /// dealt every later hand without blinds.
    #[test]
    fn act_posts_the_blinds_in_every_hand() {
        let mut table = make_two_player_table();
        for hand in 1..=3 {
            table.act().unwrap();
            assert_eq!(150, table.effective_pot(), "hand {hand}");
            let blinds = table
                .event_log
                .iter()
                .filter(|action| matches!(action, TableAction::ForcedBetSmallBlind(_, _)))
                .count();
            assert_eq!(hand, blinds);

            // A second call in the same hand does not post them again.
            table.act().unwrap();
            assert_eq!(150, table.effective_pot(), "hand {hand}");

            table.act_fold(table.next_to_act()).unwrap();
            table.end_hand().unwrap();
        }
    }

    #[test]
    fn act_posts_the_blinds_after_an_aborted_hand() {
        let mut table = make_two_player_table();
        table.act().unwrap();
        table.abort_hand().unwrap();
        assert_eq!(0, table.effective_pot());
        table.act().unwrap();
        assert_eq!(150, table.effective_pot());
    }

    /// `DEFECT_025`: a seat that is all-in stays all-in when `act()` deals the
    /// next street, even while the other seats keep betting.
    #[test]
    fn act_keeps_an_all_in_seat_all_in_across_streets() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Carol".to_string(), 500)),
            Seat::new(Player::new_with_chips("Alice".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("Bob".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act().unwrap();
        let carol = 0;
        let first = table.next_to_act();
        assert_eq!(carol, first, "three-handed, the button acts first pre-flop");
        table.act_all_in(carol).unwrap();
        let sb = table.next_to_act();
        table.act_call(sb).unwrap();
        let bb = table.next_to_act();
        table.act_call(bb).unwrap();

        table.act().unwrap(); // flop
        for _ in 0..2 {
            let seat = table.next_to_act();
            table.act_check(seat).unwrap();
        }
        table.act().unwrap(); // turn

        assert_eq!(4, table.board.len());
        assert!(table.seats.get_seat(carol).unwrap().is_all_in());
        assert_ne!(carol, table.next_to_act());
    }

    #[test]
    fn table_end_hand_single_winner() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        table.act_fold(utg).unwrap();
        let next = table.next_to_act();
        table.act_fold(next).unwrap();
        assert!(table.is_game_over());
        let winnings = table.end_hand().unwrap();
        assert_eq!(1, winnings.len());
        assert!(winnings.first().equity.chips > 0);
    }

    #[test]
    fn table_table_chip_count() {
        let table = make_two_player_table();
        assert_eq!(20_000, table.table_chip_count());
    }

    #[test]
    fn table_min_raise() {
        let table = make_two_player_table();
        assert_eq!(100, table.min_raise());
    }

    #[test]
    fn table_to_call() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        let utg = table.determine_utg();
        assert_eq!(100, table.to_call(utg));
    }

    #[test]
    fn table_reset() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        table.reset();
        assert_eq!(GamePhase::NewHand, table.phase);
        assert_eq!(0, table.pot);
        assert_eq!(52, table.deck.len());
    }

    #[test]
    fn table_button_up() {
        let mut table = make_two_player_table();
        assert_eq!(0, table.button);
        table.button_up();
        assert_eq!(1, table.button);
        table.button_up();
        assert_eq!(0, table.button);
    }

    #[test]
    fn divvy_up_helper() {
        // The arithmetic split now lives in `casino::tda`; what belongs here is
        // that the *seat* mapping honours TDA Rule 20. `casino__tda_tests`
        // covers the arithmetic itself.
        let seats = Seats::new(
            (0..8)
                .map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 5_000)))
                .collect(),
        );
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(25, 50));
        table.button = 7;
        assert_eq!(vec![(2, 88), (5, 87)], table.tda_shares(175, &[2, 5]));
        table.button = 3;
        assert_eq!(vec![(5, 88), (2, 87)], table.tda_shares(175, &[2, 5]));
    }

    #[test]
    fn table_display() {
        let table = make_two_player_table();
        let s = table.to_string();
        assert!(s.contains("No Limit Hold'em Table"));
        assert!(s.contains("Alice"));
        assert!(s.contains("Bob"));
    }

    // ── act_blind_or_all_in / short-stack blind tests ─────────────────────────
    // button = 0 for all new tables, so: seat 0 = button/UTG, seat 1 = SB, seat 2 = BB.

    // Regression: act_forced_bet_big_blind previously logged the intended blind (100) rather
    // than the actual chips posted (60) when the BB seat was short-stacked.
    #[test]
    fn table_short_stack_bb_logs_actual_amount() {
        // button=0: seat 0 = UTG/button, seat 1 = SB, seat 2 = BB
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 60)), // short-stacked
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();

        // The logged event must carry 60 (actual chips posted), not 100 (intended blind).
        assert!(
            table.event_log.contains(&TableAction::ForcedBetBigBlind(2, 60)),
            "expected ForcedBetBigBlind(2, 60) in log, got: {:?}",
            table.event_log
        );
        assert!(
            !table.event_log.contains(&TableAction::ForcedBetBigBlind(2, 100)),
            "ForcedBetBigBlind should not record intended blind when player is short-stacked"
        );
    }

    // Regression: when BB is short-stacked, other players must still call the configured
    // blind amount (the call target stays anchored at full BB). The BB's short post caps
    // what the all-in BB can win at showdown via side-pot stratification, but the call
    // amount itself does not drop. See docs/defects/DEFECT_001_BUGFIX_short_blind_call_target.md.
    #[test]
    fn table_to_call_uses_full_bb_when_bb_short() {
        // button=0: seat 0 = UTG/button, seat 1 = SB, seat 2 = BB (short-stacked)
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 60)), // short-stacked
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        let utg = table.determine_utg();
        // UTG must call the full configured 100, not the 60 BB actually posted.
        assert_eq!(100, table.to_call(utg));
    }

    #[test]
    fn table_bet_is_zero_before_blinds() {
        let table = make_two_player_table();
        assert_eq!(0, table.bet);
    }

    #[test]
    fn table_to_call_zero_before_blinds() {
        let table = make_two_player_table();
        assert_eq!(0, table.to_call(0));
        assert_eq!(0, table.to_call(1));
    }

    #[test]
    fn table_to_call_full_bb_after_forced_bets() {
        // button=0: seat 0 = UTG/button, seat 1 = SB, seat 2 = BB
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 5_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        let utg = table.determine_utg();
        assert_eq!(100, table.to_call(utg));
    }

    #[test]
    fn table_forced_bets_short_bb_to_call_full_amount() {
        // BB (seat 2) has only 30 chips — posts all-in; UTG (seat 0) must still call the
        // full 100 BB. The 70 excess will form a side pot at showdown that BB cannot win,
        // or be returned to UTG as uncalled if no other player matches it.
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 30)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();

        let bb_seat = table.determine_big_blind();
        let bb = table.seats.get_seat(bb_seat).unwrap();
        assert_eq!(PlayerState::AllIn(30), bb.player.state);
        assert_eq!(30, bb.player.bet);
        let _ = bb;

        let utg = table.determine_utg();
        assert_eq!(100, table.to_call(utg));
    }

    #[test]
    fn table_act_call_after_short_blind() {
        // BB (seat 2) short-stack; UTG (seat 0) calls — commits the full 100 BB even
        // though BB only posted 30. Side pots / uncalled returns at showdown reconcile
        // the difference.
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 30)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let utg = table.determine_utg();
        table.act_call(utg).unwrap();

        let utg_seat = table.seats.get_seat(utg).unwrap();
        assert_eq!(100, utg_seat.player.bet);
    }

    // ── Showdown / audit fine tier ────────────────────────────────────────────

    /// The whole point of exposing `showdown()`: it awards the pot but leaves
    /// the hand's cards where they are, so a caller can render the result
    /// before the table is reset.
    #[test]
    fn showdown_awards_the_pot_without_resetting_the_table() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let folder = table.next_to_act();
        table.act_fold(folder).unwrap();

        let winnings = table.showdown().unwrap();

        assert_eq!(1, winnings.len());
        assert_eq!(0, table.pot);
        // `reset()` has NOT run: the hole cards and the phase survive.
        assert!(!table.dealt_hole_cards.is_empty());
        assert_ne!(GamePhase::NewHand, table.phase);
    }

    /// `end_hand` is documented as `showdown` + `reset` + `audit_chip_total`.
    /// Driving the three by hand must land on the same table state and the
    /// same payout as the one coarse call.
    #[test]
    fn showdown_reset_and_audit_compose_to_end_hand() {
        let coarse = {
            let mut table = make_two_player_table();
            table.act_forced_bets().unwrap();
            table.deal_cards_to_seats().unwrap();
            let folder = table.next_to_act();
            table.act_fold(folder).unwrap();
            let winnings = table.end_hand().unwrap();
            (winnings, table.table_chip_count(), table.pot, table.phase)
        };

        let fine = {
            let mut table = make_two_player_table();
            table.act_forced_bets().unwrap();
            table.deal_cards_to_seats().unwrap();
            let folder = table.next_to_act();
            table.act_fold(folder).unwrap();
            let winnings = table.showdown().unwrap();
            table.reset();
            table.audit_chip_total().unwrap();
            (winnings, table.table_chip_count(), table.pot, table.phase)
        };

        assert_eq!(coarse.0, fine.0);
        assert_eq!(coarse.1, fine.1);
        assert_eq!(coarse.2, fine.2);
        assert_eq!(coarse.3, fine.3);
        assert_eq!(20_000, fine.1);
    }

    /// `showdown()` inherits `end_hand`'s guard: a hand still in progress is
    /// refused rather than half-resolved.
    #[test]
    fn showdown_refuses_a_hand_that_is_not_over() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        assert!(matches!(table.showdown(), Err(PKError::ActionIsntFinished)));
    }

    #[test]
    fn audit_chip_total_passes_when_no_chips_have_left_the_table() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();

        assert_eq!(20_000, table.hand_chip_total);
        assert!(table.audit_chip_total().is_ok());
    }

    /// The books are checked against `hand_chip_total`, so corrupting a stack
    /// after the snapshot must be caught — and logged.
    #[test]
    fn audit_chip_total_reports_a_mismatch_and_logs_it() {
        // pins: INV-1
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();

        // Vanish a chip behind the engine's back.
        table.seats.get_seat_mut(0).unwrap().player.chips -= 1;

        let err = table.audit_chip_total().unwrap_err();
        assert_eq!(
            PKError::ChipAuditFailed {
                expected: 20_000,
                actual: 19_999,
            },
            err
        );
        assert!(table.event_log.contains(&TableAction::ChipAuditFailed(20_000, 19_999)));
    }

    // ── Chip audit ────────────────────────────────────────────────────────────

    /// Regression test for the NONE-entry-merge bug in `TableEquity::consolidate`.
    ///
    /// Before the fix, two folded players who invested the **same** number of chips
    /// produced two identical `SeatEquity(N, Seatbit::NONE)` entries. The merge
    /// pass silently collapsed them into one, losing N chips from the payout pool.
    ///
    /// Setup: 5 players × 5,000 chips (25,000 total).
    /// `button=0` → SB=1, BB=2, UTG=3.
    /// Preflop: everyone calls 100 (pot = 500) then the flop is dealt.
    /// Flop: seats 3 and 4 fold — both invested exactly 100 chips → two equal NONE
    /// entries — while seats 0, 1, 2 check through to the river.
    /// `end_hand()` must return `Ok` and leave 25,000 chips on the table.
    #[test]
    fn end_hand__chip_audit_passes_with_equal_fold_investments() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Alice".to_string(), 5_000)), // 0 button
            Seat::new(Player::new_with_chips("Bob".to_string(), 5_000)),   // 1 SB
            Seat::new(Player::new_with_chips("Carol".to_string(), 5_000)), // 2 BB
            Seat::new(Player::new_with_chips("Dave".to_string(), 5_000)),  // 3 UTG
            Seat::new(Player::new_with_chips("Eve".to_string(), 5_000)),   // 4 UTG+1
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));

        // ── Preflop ──
        table.act_forced_bets().unwrap(); // hand_chip_total snapshotted = 25_000
        assert_eq!(25_000, table.hand_chip_total);
        table.deal_cards_to_seats().unwrap();

        // button=0 → UTG = seat 3 (next_occupied_seat_after(0, 3))
        let utg = table.determine_utg(); // seat 3
        table.act_call(utg).unwrap(); // Dave calls 100
        let seat = table.next_to_act(); // seat 4
        table.act_call(seat).unwrap(); // Eve calls 100
        let seat = table.next_to_act(); // seat 0 (button)
        table.act_call(seat).unwrap(); // Alice calls 100
        let seat = table.next_to_act(); // seat 1 (SB, posted 50 → calls 50 more)
        table.act_call(seat).unwrap(); // Bob completes to 100
        let seat = table.next_to_act(); // seat 2 (BB, already in for 100 → checks)
        table.act_check(seat).unwrap(); // Carol checks

        // All 5 players invested exactly 100 chips. Sweep bets → pot = 500.
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.seats.reset_state_in_hand();

        // ── Flop ── (post-flop UTG = seat after button = seat 1)
        // Seats 3 (Dave) and 4 (Eve) fold — chips_in_play = 100 each → two equal NONE entries.
        let seat = table.next_to_act(); // seat 1 (Bob/SB)
        table.act_check(seat).unwrap();
        let seat = table.next_to_act(); // seat 2 (Carol/BB)
        table.act_check(seat).unwrap();
        let seat = table.next_to_act(); // seat 3 (Dave) — fold, chips_in_play stays 100
        table.act_fold(seat).unwrap();
        let seat = table.next_to_act(); // seat 4 (Eve) — fold, chips_in_play stays 100
        table.act_fold(seat).unwrap();
        let seat = table.next_to_act(); // seat 0 (Alice/button)
        table.act_check(seat).unwrap();

        // 3 players remain (seats 0, 1, 2). Advance to turn.
        table.bring_it_in().unwrap();
        table.deal_turn().unwrap();
        table.seats.reset_state_in_hand();

        // ── Turn ── seats 1 → 2 → 0 check through
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();

        // Advance to river.
        table.bring_it_in().unwrap();
        table.deal_river().unwrap();
        table.seats.reset_state_in_hand();

        // ── River ── seats 1 → 2 → 0 check through
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();
        let seat = table.next_to_act();
        table.act_check(seat).unwrap();

        assert!(table.is_game_over(), "river + all-checked → game over");

        // Must not return PKError::ChipAuditFailed.
        let result = table.end_hand();
        assert!(result.is_ok(), "chip audit failed unexpectedly: {result:?}");

        // After reset, all chips must be redistributed (25_000 conserved).
        assert_eq!(
            25_000,
            table.table_chip_count(),
            "chips were not conserved across the hand"
        );
    }

    /// Row 4 full-flow: an active all-in player who contributed more than any
    /// opponent could match must have their unmatched excess returned to them.
    ///
    /// This exercises the second while-loop in `showdown_multiway()` where
    /// `eligible_seats` is non-empty because the over-contributor is still an
    /// active player (not folded) and becomes the sole claimant of their own
    /// side pot.
    ///
    /// Setup: seat 0 (1 000 chips) goes all-in against two short stacks (200 each).
    /// The contested pot is at most 600 (200 × 3); seat 0's unmatched 800 must
    /// be returned regardless of who wins the contested pot.
    #[test]
    fn showdown_multiway__active_over_contributor_gets_excess_returned() {
        use std::str::FromStr;

        let mut seat0 = Seat::new(Player::new_with_chips("BigStack".to_string(), 1_000));
        seat0.cards = BoxedCards::from_str("7♦ 2♣").unwrap();
        let mut seat1 = Seat::new(Player::new_with_chips("Short1".to_string(), 200));
        seat1.cards = BoxedCards::from_str("A♠ A♥").unwrap();
        let mut seat2 = Seat::new(Player::new_with_chips("Short2".to_string(), 200));
        seat2.cards = BoxedCards::from_str("K♠ K♥").unwrap();

        let seats = Seats::new(vec![seat0, seat1, seat2]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));

        // button = 0 → SB = 1, BB = 2; UTG pre-flop = seat 0 (button in 3-handed)
        table.act_forced_bets().unwrap();

        let utg = table.next_to_act(); // seat 0
        table.act_all_in(utg).unwrap(); // 1 000 total chips_in_play
        let next = table.next_to_act(); // seat 1 (SB posted 50 → all-in for 150 more = 200)
        table.act_all_in(next).unwrap();
        let next = table.next_to_act(); // seat 2 (BB posted 100 → all-in for 100 more = 200)
        table.act_all_in(next).unwrap();

        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.deal_turn().unwrap();
        table.deal_river().unwrap();
        assert!(table.is_game_over());

        let result = table.end_hand();
        assert!(result.is_ok(), "end_hand failed: {result:?}");

        // All 1_400 chips (1_000 + 200 + 200) must be conserved.
        assert_eq!(1_400, table.table_chip_count(), "chips must be conserved");

        // Seat 0 over-contributed by 800 relative to what either opponent could match.
        // If seat 0 lost: the while-loop must have returned the unmatched 800 to them.
        // If seat 0 won everything: they hold all 1_400.
        let s0 = table.seats.get_seat(0).unwrap().player.chips;
        assert!(
            s0 == 800 || s0 == 1_400,
            "big-stack should hold 800 (excess returned after losing) or 1_400 (won all); got {s0}"
        );
    }

    // ── Burn card tests ───────────────────────────────────────────────────────

    /// `deal_flop` must burn one card before dealing the three community cards.
    /// After dealing hole cards to 2 players (4 cards consumed), then flop:
    /// deck should have 52 - 4 (hole) - 1 (burn) - 3 (flop) = 44 cards.
    #[test]
    fn deal_flop_burns_a_card() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb).unwrap();
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in().unwrap();

        table.deal_flop().unwrap();

        assert_eq!(44, table.deck.len(), "deck should have 44 cards after burn + flop deal");
    }

    /// `deal_turn` must burn one card before dealing the turn card.
    /// After flop (deck at 44), turn should leave deck at 44 - 1 (burn) - 1 (turn) = 42.
    #[test]
    fn deal_turn_burns_a_card() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb).unwrap();
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in().unwrap();

        let before = table.deck.len();
        table.deal_turn().unwrap();

        assert_eq!(
            before - 2,
            table.deck.len(),
            "turn should consume burn + turn card (2 total)"
        );
    }

    /// After a full hand (hole cards + burn+flop + burn+turn + burn+river) the
    /// deck must be fully restored to 52 cards after `reset()`.
    /// Fails if burn cards are discarded rather than mucked.
    #[test]
    fn reset_restores_deck_to_52_after_burns() -> Result<(), crate::PKError> {
        let mut table = make_two_player_table();
        table.act_forced_bets()?;
        table.deal_cards_to_seats()?;
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb)?;
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in()?;
        table.deal_flop()?;
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in()?;
        table.deal_turn()?;
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in()?;
        table.deal_river()?;
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;

        table.reset();

        assert_eq!(
            52,
            table.deck.len(),
            "reset() must return all 52 cards including burn cards to the deck"
        );
        Ok(())
    }

    /// `deal_river` must burn one card before dealing the river card.
    /// After turn (deck at 42), river should leave deck at 42 - 1 (burn) - 1 (river) = 40.
    #[test]
    fn deal_river_burns_a_card() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let sb = table.determine_small_blind();
        let bb = table.determine_big_blind();
        table.act_call(sb).unwrap();
        table.seats.get_seat_mut(bb).unwrap().player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in().unwrap();
        table.deal_turn().unwrap();
        table.seats.reset_state_in_hand();
        table.seats.0[0].player.state = PlayerState::Check;
        table.seats.0[1].player.state = PlayerState::Check;
        table.bring_it_in().unwrap();

        let before = table.deck.len();
        table.deal_river().unwrap();

        assert_eq!(
            before - 2,
            table.deck.len(),
            "river should consume burn + river card (2 total)"
        );
    }

    // ── Short-stack BB chip-conservation regression tests ────────────────────
    //
    // See docs/defects/DEFECT_001_BUGFIX_short_blind_call_target.md. Under standard cardroom rules,
    // when the BB is all-in for less than the configured blind, other players
    // must still call the full configured BB. Chip conservation is preserved
    // through side-pot stratification (multiway) or uncalled-bet returns
    // (heads-up, or when no second contestant exists at a tier).

    /// Scenario A — multiway: both SB and UTG call. BB all-in for 60 of 100.
    /// Total committed = 260 = main pot 180 (cap 60, all eligible) + side pot
    /// 80 (cap 40, SB and UTG eligible). Chip conservation must hold across
    /// every showdown outcome.
    #[test]
    fn table_short_bb_chip_conservation_multiway_showdown() {
        let starting_total = 5_000 + 5_000 + 60;
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 60)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        // After forced bets, UTG must call the full configured 100, not the
        // 60 BB physically posted.
        let utg = table.determine_utg();
        assert_eq!(100, table.to_call(utg));
        table.act_call(utg).unwrap();

        // SB needs to call 50 more to complete to 100.
        let sb = table.determine_small_blind();
        assert_eq!(50, table.to_call(sb));
        table.act_call(sb).unwrap();

        // BB is all-in (skipped). UTG and SB still active — must check through
        // each post-flop street. bring_it_in already resets state correctly
        // (preserves AllIn for tapped-out seats); calling reset_state_in_hand
        // here would clobber BB's AllIn flag and break round-completion checks.
        table.bring_it_in().unwrap();

        // ── Flop ──
        table.deal_flop().unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();

        // ── Turn ──
        table.bring_it_in().unwrap();
        table.deal_turn().unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();

        // ── River ──
        table.bring_it_in().unwrap();
        table.deal_river().unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();
        let s = table.next_to_act();
        table.act_check(s).unwrap();

        assert!(table.is_game_over());

        let result = table.end_hand();
        assert!(result.is_ok(), "end_hand failed: {result:?}");

        // Chip conservation: total chips on the table after the hand must equal
        // the sum of starting stacks. The pot construction (main 180 + side 80)
        // and all distribution paths must preserve this invariant.
        assert_eq!(
            starting_total,
            table.table_chip_count(),
            "chips not conserved across multiway short-BB showdown"
        );
    }

    /// Scenario B — heads-up after fold (REQUIRED case). Only UTG calls; SB
    /// folds. UTG's 40 chips above BB's all-in cap have no second contestant
    /// and must be returned as an uncalled bet. No awardable side pot exists.
    ///
    /// Chip conservation:
    ///   If BB wins:  BB=170, UTG=4940 (lost only 60), SB=4950. Total `10_060`.
    ///   If UTG wins: BB=0, UTG=5110 (won 110), SB=4950. Total `10_060`.
    ///
    /// The critical assertion is that UTG's ending stack is in {4940, 5110} —
    /// any other value (e.g. 4900 or 5070) means the 40 was not returned.
    #[test]
    fn table_short_bb_uncalled_excess_returned_to_sole_caller() {
        let starting_total = 5_000 + 5_000 + 60;
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 60)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let utg = table.determine_utg();
        assert_eq!(100, table.to_call(utg));
        table.act_call(utg).unwrap(); // UTG commits 100

        let sb = table.determine_small_blind();
        table.act_fold(sb).unwrap(); // SB folds with 50 already in pot

        // BB is all-in, UTG is the only active non-all-in player. Preflop closes.
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.deal_turn().unwrap();
        table.deal_river().unwrap();
        assert!(table.is_game_over());

        let result = table.end_hand();
        assert!(result.is_ok(), "end_hand failed: {result:?}");

        // Chip conservation across the entire hand.
        assert_eq!(
            starting_total,
            table.table_chip_count(),
            "chips not conserved when SB folds short-BB scenario"
        );

        // Specifically verify UTG's 40-chip uncalled excess was returned.
        // UTG ends at 4940 (lost only 60) or 5110 (won 170 main + 40 returned − 100 committed).
        // Any other value means the uncalled-bet-return mechanism failed.
        let utg_chips = table.seats.get_seat(utg).unwrap().player.chips;
        assert!(
            utg_chips == 4_940 || utg_chips == 5_110,
            "UTG ending stack must be 4940 (BB wins) or 5110 (UTG wins); got {utg_chips} \
             — uncalled 40 was not returned"
        );
    }

    /// Scenario C — caller also short. BB all-in for 60, UTG all-in for 80,
    /// SB calls full 100. Three-tier stratification with main pot 180, side
    /// pot 40, and SB's excess 20 returned (no third contestant for that tier).
    ///
    /// Total committed = 60 + 100 + 80 = 240. Awardable = 220, returned = 20.
    #[test]
    fn table_short_bb_caller_also_short_chip_conservation() {
        let starting_total = 80 + 5_000 + 60;
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 80)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 60)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        // UTG cannot cover the 100 call target — must convert to all-in for 80.
        let utg = table.determine_utg();
        table.act_call(utg).unwrap();

        // SB calls 50 more to complete to 100.
        let sb = table.determine_small_blind();
        table.act_call(sb).unwrap();

        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();
        table.deal_turn().unwrap();
        table.deal_river().unwrap();
        assert!(table.is_game_over());

        let result = table.end_hand();
        assert!(result.is_ok(), "end_hand failed: {result:?}");

        assert_eq!(
            starting_total,
            table.table_chip_count(),
            "chips not conserved across three-tier short-stack showdown"
        );

        // SB's 20 excess (over UTG's 80 all-in cap) must be returned regardless
        // of outcome, since no third party committed at that level. SB's ending
        // stack therefore must be at least 4_920 (5000 − 100 + 20 returned)
        // even if SB lost both contested pots.
        let sb_chips = table.seats.get_seat(sb).unwrap().player.chips;
        assert!(
            sb_chips >= 4_920,
            "SB's 20 excess uncalled chips were not returned; SB ended at {sb_chips}"
        );
    }

    /// Min-raise validation must remain anchored to the configured BB even when
    /// the BB is all-in for less. A raise to 130 over a short BB of 30 has an
    /// increment of 30 — less than `min_raise` (100) — and must be rejected.
    /// A raise to 200 has increment 100 = `min_raise` and must be accepted.
    #[test]
    fn table_short_bb_min_raise_anchors_to_full_blind() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("UTG".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("SB".to_string(), 5_000)),
            Seat::new(Player::new_with_chips("BB".to_string(), 30)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        // self.bet should be 100 (configured BB) under standard rules.
        assert_eq!(100, table.bet);
        // min_raise stays at the configured BB even though BB physically posted 30.
        assert_eq!(100, table.min_raise());

        let utg = table.determine_utg();
        // Raise to 130 — increment 30 < min_raise 100 → reject.
        let bad = table.act_raise(utg, 130);
        assert!(
            bad.is_err(),
            "raise to 130 over short-30 BB must be rejected (increment < min_raise)"
        );

        // Raise to 200 — increment 100 = min_raise → accept.
        table
            .act_raise(utg, 200)
            .expect("raise to 200 must be accepted (increment = min_raise)");
    }

    // region PLO

    #[test]
    fn plo_pot_open() {
        let mut table = make_three_player_plo_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let utg = table.determine_utg();

        assert!(table.act_raise(utg, 350).is_ok());
    }

    #[test]
    fn plo_raise_above_pot_is_rejected() {
        let mut table = make_three_player_plo_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let utg = table.determine_utg();

        assert!(matches!(table.act_raise(utg, 351), Err(PKError::ExceedsBettingCap)));
    }

    #[test]
    fn plo_over_pot_all_in_clamps_to_pot() {
        let mut table = make_three_player_plo_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let utg = table.determine_utg();
        let act = table.act_all_in(utg);
        let seat = table.seats.get_seat(utg).unwrap();

        assert!(act.is_ok());
        assert!(!seat.player.is_all_in());
        assert_eq!(9_650, seat.player.chips);
    }

    // P9e — a deep PLO shove clamps to the pot raise. act_all_in's contract is
    // to return chips *committed* (like every other all-in path), not the stack
    // remaining that the internal act_raise reports.
    #[test]
    fn plo_clamped_all_in_returns_chips_committed_not_remaining() {
        let mut table = make_three_player_plo_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let utg = table.determine_utg();
        let committed = table.act_all_in(utg).unwrap();
        assert_eq!(
            350, committed,
            "clamped shove committed the 350 pot-raise, not the stack remaining"
        );
        assert_eq!(350, table.seats.get_seat(utg).unwrap().player.bet);
        // The player is intentionally NOT all-in — the shove was clamped.
        assert!(!table.seats.get_seat(utg).unwrap().player.is_all_in());
    }

    // endregion PLO

    // region P9d/P9f — engine betting guards

    // P9d — act_bet must pre-validate like act_raise: an undersized opening bet
    // is rejected BEFORE the seat mutates, so the seat's chips/state stay intact
    // and it remains next to act. The old path mutated then rejected in
    // set_raise_increment, stranding a live Bet(50) with table.bet still 0.
    #[test]
    fn act_bet_below_minimum_is_rejected_without_mutating_state() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        // Limp/​check to a postflop no-bet state.
        let utg = table.next_to_act();
        table.act_call(utg).unwrap();
        let sb = table.next_to_act();
        table.act_call(sb).unwrap();
        let bb = table.next_to_act();
        table.act_check(bb).unwrap();
        table.bring_it_in().unwrap();
        table.deal_flop().unwrap();

        let actor = table.next_to_act();
        let before_state = table.seats.get_seat(actor).unwrap().player.state;
        let before_chips = table.seats.get_seat(actor).unwrap().player.chips;
        // Opening bet of 50 is below the 100 minimum (postflop min open == BB).
        assert!(matches!(table.act_bet(actor, 50), Err(PKError::InsufficientIncrement)));
        assert_eq!(0, table.bet, "rejected bet must not raise the table bet");
        assert_eq!(
            before_state,
            table.seats.get_seat(actor).unwrap().player.state,
            "rejected bet must not mutate the seat's state"
        );
        assert_eq!(before_chips, table.seats.get_seat(actor).unwrap().player.chips);
        assert_eq!(actor, table.next_to_act(), "the seat is still to act");
    }

    // P9f — an all-in that constitutes at least a full raise must re-open the
    // betting by updating raise_increment. NL 50/100: A raises to 300 (increment
    // 200), B shoves 900 — a full 600 raise — so C's minimum re-raise is 1500,
    // not 900+200=1100. Before the fix, act_all_in never touched raise_increment.
    #[test]
    fn all_in_full_raise_reopens_min_raise() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("B".to_string(), 900)),
            Seat::new(Player::new_with_chips("C".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let a = table.next_to_act();
        table.act_raise(a, 300).unwrap();
        let b = table.next_to_act();
        table.act_all_in(b).unwrap(); // B shoves total 900 (a full 600 raise)

        assert_eq!(
            1500,
            table.min_raise_to(),
            "a full-raise shove re-opens the action by the full 600 increment"
        );
        let c = table.next_to_act();
        assert!(
            matches!(table.act_raise(c, 1100), Err(PKError::InsufficientIncrement)),
            "1100 is 400 short of the re-opened minimum"
        );
        table
            .act_raise(c, 1500)
            .expect("the re-opened minimum re-raise is accepted");
    }

    // P9f (companion) — a sub-minimum all-in leaves `raise_increment` alone,
    // so the minimum re-raise stays measured from the last *full* raise.
    //
    // DEFECT_010 renamed this. It used to be called
    // `sub_min_all_in_does_not_reopen_min_raise`, which read as though it
    // covered TDA Rule 47-A's re-open rights gate — it never did, it only
    // asserts the increment. That misreading is part of why the rights half
    // went unimplemented for so long; the gate itself is pinned in
    // `tests/tda_conformance.rs`.
    #[test]
    fn sub_min_all_in_does_not_change_raise_increment() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("B".to_string(), 450)),
            Seat::new(Player::new_with_chips("C".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let a = table.next_to_act();
        table.act_raise(a, 300).unwrap(); // increment 200
        let b = table.next_to_act();
        table.act_all_in(b).unwrap(); // B shoves total 450 — only 150 over, sub-min
        // The raise increment stays anchored to A's full 200 raise; the sub-min
        // shove does not re-open the action (its delta of 150 < the 200 min).
        assert_eq!(
            200, table.raise_increment,
            "a sub-min all-in must not update the raise increment"
        );
    }

    // DEFECT_027 — a short all-in spelled `Raise` must not lower the table bet.
    // NL 50/100: A raises to 400, B (300 chips) sends Raise(300). The bet stays
    // 400; before the fix it dropped to 300 and C was offered a Check that
    // `act_check` then rejected.
    #[test]
    fn short_all_in_sent_as_raise_does_not_lower_the_table_bet() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("B".to_string(), 300)),
            Seat::new(Player::new_with_chips("C".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let a = table.next_to_act();
        table.act_raise(a, 400).unwrap();
        let b = table.next_to_act();
        table.act_raise(b, 300).unwrap();

        assert_eq!(400, table.bet);
        assert_eq!(300, table.raise_increment);
        let c = table.next_to_act();
        assert!(
            !table
                .legal_actions(c)
                .contains(&crate::casino::action::PlayerAction::Check)
        );
        table.act_call(c).expect("C calls the standing 400");
    }

    // DEFECT_027 — the same short all-in spelled `Bet`.
    #[test]
    fn short_all_in_sent_as_bet_does_not_lower_the_table_bet() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("B".to_string(), 300)),
            Seat::new(Player::new_with_chips("C".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let a = table.next_to_act();
        table.act_raise(a, 400).unwrap();
        let b = table.next_to_act();
        table.act_bet(b, 300).unwrap();

        assert_eq!(400, table.bet);
        assert_eq!(300, table.raise_increment);
    }

    // DEFECT_027 — a raise that exactly covers the stack is still a full raise.
    // A raises to 300 (increment 200); B (900 chips) sends Raise(900), a full
    // 600 raise. It must re-open the action exactly like `act_all_in` does.
    #[test]
    fn full_raise_that_covers_the_stack_sets_the_raise_increment() {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), 10_000)),
            Seat::new(Player::new_with_chips("B".to_string(), 900)),
            Seat::new(Player::new_with_chips("C".to_string(), 10_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let a = table.next_to_act();
        table.act_raise(a, 300).unwrap();
        let b = table.next_to_act();
        table.act_raise(b, 900).unwrap();

        assert_eq!(900, table.bet);
        assert_eq!(1500, table.min_raise_to());
    }

    // DEFECT_028 — TDA 47-A: a player who already acted may only call or fold
    // a short all-in. A raises to 300, B shoves 400 (short), C calls. A's
    // AllIn must become a call of the 100, not a 50,000 re-raise.
    fn gated_after_a_short_all_in(a_stack: usize) -> Table {
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("A".to_string(), a_stack)),
            Seat::new(Player::new_with_chips("B".to_string(), 400)),
            Seat::new(Player::new_with_chips("C".to_string(), 50_000)),
        ]);
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        table.act_raise(0, 300).unwrap();
        table.act_all_in(1).unwrap();
        table.act_call(2).unwrap();
        table
    }

    #[test]
    fn gated_all_in_becomes_a_call() {
        let mut table = gated_after_a_short_all_in(50_000);
        assert!(table.is_reopen_gated(0));

        let committed = table.act_all_in(0).unwrap();

        assert_eq!(400, committed);
        assert_eq!(400, table.bet);
        assert_eq!(49_600, table.seats.get_seat(0).unwrap().player.chips);
        assert!(!table.seats.get_seat(0).unwrap().is_all_in());
        assert!(table.seats.is_betting_complete());
    }

    // The gate must not stop a stack that cannot cover the call from going
    // all-in for less.
    #[test]
    fn gated_short_stack_still_goes_all_in_for_less() {
        let mut table = gated_after_a_short_all_in(350);

        table.act_all_in(0).unwrap();

        assert_eq!(400, table.bet);
        assert!(table.seats.get_seat(0).unwrap().is_all_in());
    }

    // P9j.2 — min_raise_to and the fixed-limit max_raise both go through
    // BettingStructure::completion_raise_to, so in fixed-limit the sole legal
    // raise amount is simultaneously the min and the max. This guards the two
    // altitudes against drifting apart (a drift would make min > max and every FL
    // raise illegal).
    #[test]
    fn fixed_limit_min_and_max_raise_agree_at_completion() {
        let mut table = make_three_player_stud_table();
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        table.act_bring_in().unwrap();
        let actor = table.next_to_act();
        // Completion state: only the 5 bring-in is in; the one legal raise is to 20.
        assert_eq!(20, table.min_raise_to());
        assert_eq!(table.min_raise_to(), table.max_raise_for(actor));
    }

    // endregion P9d/P9f

    // region Razz

    #[test]
    fn razz_bring_in_is_highest_ace_low() {
        let mut table = make_three_player_razz_table();
        for (i, card) in [
            (0u8, Card::KING_HEARTS),
            (1, Card::ACE_SPADES),
            (2, Card::SEVEN_DIAMONDS),
        ] {
            let seat = table.seats.get_seat_mut(i).unwrap();
            seat.player.state = PlayerState::YetToAct;
            seat.hand.push(card, Visibility::Up);
        }

        // Ace is low in Razz so the King should bring it in.
        assert_eq!(Some(0), table.third_street_extreme_upcard_seat(true));
    }

    #[test]
    fn razz_visible_order_prefers_ace_low() {
        let mut table = make_three_player_razz_table();
        let hands = [
            (0u8, [Card::ACE_SPADES, Card::DEUCE_HEARTS, Card::TREY_CLUBS]),
            (1, [Card::EIGHT_SPADES, Card::SEVEN_HEARTS, Card::SIX_CLUBS]),
            (2, [Card::KING_SPADES, Card::QUEEN_HEARTS, Card::JACK_CLUBS]),
        ];
        for (i, cards) in hands {
            let seat = table.seats.get_seat_mut(i).unwrap();
            seat.player.state = PlayerState::YetToAct;
            for c in cards {
                seat.hand.push(c, Visibility::Up);
            }
        }

        // In Razz the best (lowest) visible hand acts first, and the ace is low,
        // so A-2-3 leads over 8-7-6.
        assert_eq!(Some(0), table.best_visible_hand_seat(VisibleHandMode::LowRazz));
    }

    #[test]
    fn razz_next_to_act_follows_bring_in_not_position() {
        let mut table = make_three_player_razz_table();
        table.button = 0;
        table.phase = GamePhase::Stud3rd;

        // Upcards: seat 1 shows the King — the highest under ace-low, so it brings
        // in. Action then opens to its left (seat 2), NOT to position-based UTG
        // (which, with button 0, would be seat 1).
        let hands = [
            (0u8, Card::SEVEN_DIAMONDS),
            (1, Card::KING_HEARTS),
            (2, Card::SIX_CLUBS),
        ];

        for (i, card) in hands {
            let seat = table.seats.get_seat_mut(i).unwrap();
            seat.player.state = PlayerState::YetToAct;
            seat.hand.push(card, Visibility::Up);
        }

        assert_eq!(2, table.next_to_act());
    }

    // endregion Razz

    // region EPIC-83 — ported from TableCelled

    #[test]
    fn a_cloned_table_equals_its_original_until_something_changes() {
        // `TableCelled` derived `Eq`/`PartialEq`; `Table` needs them for
        // parity, because `Nubificus` derives equality through its table.
        // Compare a clone rather than two fresh builds — every `Player::new*`
        // mints a new `Uuid`, so two independently built tables are never
        // equal, and should not be.
        let table = Table::nlh_primed(
            Seats::new(vec![
                Seat::new(Player::new_with_chips("Ann".to_string(), 1_000)),
                Seat::new(Player::new_with_chips("Bo".to_string(), 1_000)),
            ]),
            &cards!("A♠ K♠ Q♠ J♠"),
            ForcedBets::new(50, 100),
        );

        let copy = table.clone();
        assert_eq!(table, copy);

        let mut moved_on = table.clone();
        moved_on.pot += 100;
        assert_ne!(table, moved_on, "a changed pot is a real difference");
    }
    #[test]
    fn nlh_primed_deals_from_the_stacked_deck_in_order() {
        // Priming the deck is how a replayed hand forces known cards out.
        let primed = cards!("A♠ K♠ Q♠ J♠");
        let seats = Seats::new(vec![
            Seat::new(Player::new_with_chips("Ann".to_string(), 1_000)),
            Seat::new(Player::new_with_chips("Bo".to_string(), 1_000)),
        ]);

        let mut table = Table::nlh_primed(seats, &primed, ForcedBets::new(50, 100));

        assert_eq!(4, table.deck.len(), "the deck is exactly what we primed");
        table.deal_card_to_seat(0).unwrap();
        assert_eq!(
            Card::ACE_SPADES,
            table
                .seats
                .get_seat(0)
                .unwrap()
                .cards
                .cards()
                .iter()
                .next()
                .copied()
                .unwrap(),
            "the first primed card goes out first"
        );
    }

    /// A two-handed table dealt out to `street` ("flop" / "turn" / "river").
    fn table_dealt_to(street: &str) -> Table {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        table.deal_flop().unwrap();
        if street != "flop" {
            table.deal_turn().unwrap();
        }
        if street == "river" {
            table.deal_river().unwrap();
        }
        table
    }

    #[test]
    fn eval_flop_evaluates_the_dealt_flop() {
        let table = table_dealt_to("flop");

        let eval = table.eval_flop().unwrap();

        assert_eq!(Three::try_from(table.board.clone()).unwrap(), eval.board);
    }

    #[test]
    fn eval_turn_evaluates_the_dealt_turn() {
        let table = table_dealt_to("turn");

        let eval = table.eval_turn().unwrap();

        assert_eq!(Game::try_from(&table).unwrap(), eval.game);
    }

    #[test]
    fn eval_river_evaluates_the_complete_board() {
        let table = table_dealt_to("river");

        let case_eval = table.eval_river().unwrap();

        assert_eq!(2, case_eval.len(), "one ranked hand per seat");
    }

    #[test]
    fn eval_flop_errors_before_the_flop_is_dealt() {
        let table = make_two_player_table();

        assert!(table.eval_flop().is_err());
    }

    #[test]
    fn eval_display_helpers_survive_a_table_with_no_board() {
        // They log the error rather than propagating it, so the contract is
        // simply that they never panic.
        let table = make_two_player_table();

        table.eval_flop_display();
        table.eval_turn_display();
        table.eval_river_display();
    }

    #[test]
    fn commentary_action_to_names_the_seat_on_the_clock() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();

        let line = table.commentary_action_to();

        let expected = format!("Action to Seat {} ", table.next_to_act());
        assert!(line.starts_with(&expected), "got: {line}");
    }

    #[test]
    fn commentary_action_to_reports_a_finished_round() {
        // Heads-up: once one player folds only one is left in the hand, so
        // there is no more action to give.
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        let on_the_clock = table.next_to_act();
        table.act_fold(on_the_clock).unwrap();

        assert_eq!("All players have acted", table.commentary_action_to());
    }

    #[test]
    fn commentary_last_renders_the_most_recent_event() {
        let mut table = make_two_player_table();
        table.act_new_hand();

        assert_eq!(
            TableAction::NewHand.to_string(),
            table.commentary_last(),
            "a seatless event renders as itself"
        );
    }

    #[test]
    fn commentary_last_is_empty_for_a_table_with_no_events() {
        let mut table = make_two_player_table();
        table.event_log.clear();

        assert_eq!(String::default(), table.commentary_last());
    }

    #[test]
    fn commentary_last_player_action_names_the_player() {
        let mut table = make_two_player_table();
        table.act_forced_bets().unwrap();
        let seat = table.next_to_act();
        let handle = table.get_seat_handle(seat);
        table.act_fold(seat).unwrap();

        let line = table
            .commentary_last_player_action()
            .expect("a fold is a player action");

        assert!(line.starts_with(&handle), "got: {line}");
    }

    #[test]
    fn commentary_last_player_action_is_none_before_anyone_acts() {
        // Posting blinds is a forced bet, not a voluntary player action.
        let mut table = make_two_player_table();
        table.act_new_hand();
        table.act_forced_bets().unwrap();

        assert_eq!(None, table.commentary_last_player_action());
    }

    #[test]
    fn determine_betting_phase_reads_the_board_length() {
        let mut table = make_two_player_table();
        assert_eq!(GamePhase::BettingPreFlop, table.determine_betting_phase());

        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        table.deal_flop().unwrap();
        assert_eq!(GamePhase::BettingFlop, table.determine_betting_phase());

        table.deal_turn().unwrap();
        assert_eq!(GamePhase::BettingTurn, table.determine_betting_phase());

        table.deal_river().unwrap();
        assert_eq!(GamePhase::BettingRiver, table.determine_betting_phase());
    }

    #[test]
    fn get_seat_handle_names_the_seated_player() {
        let table = make_two_player_table();

        assert_eq!("Alice", table.get_seat_handle(0));
    }

    #[test]
    fn get_seat_handle_is_empty_for_a_seat_that_does_not_exist() {
        let table = make_two_player_table();

        assert_eq!(String::default(), table.get_seat_handle(99));
    }

    #[test]
    fn is_betting_started_is_false_before_any_chips_go_in() {
        let table = make_two_player_table();

        assert!(!table.is_betting_started());
    }

    #[test]
    fn is_betting_started_is_true_once_the_blinds_are_posted() {
        let mut table = make_two_player_table();

        table.act_forced_bets().unwrap();

        assert!(table.is_betting_started());
    }

    #[test]
    fn default_is_a_six_handed_no_limit_holdem_table() {
        let table = Table::default();

        assert_eq!(GameType::NoLimitHoldem, table.game);
        assert_eq!(6, table.seats.size());
        assert_eq!(50, table.forced.small_blind);
        assert_eq!(100, table.forced.big_blind);
    }

    #[test]
    fn default_starts_with_a_full_deck_and_an_empty_board() {
        let table = Table::default();

        assert_eq!(52, table.deck.len());
        assert!(table.board.is_empty());
        assert_eq!(0, table.pot);
        assert_eq!(0, table.bet);
    }

    #[test]
    fn act_new_hand_sets_the_phase() {
        let mut table = make_two_player_table();
        table.phase = GamePhase::Showdown;

        table.act_new_hand();

        assert_eq!(GamePhase::NewHand, table.phase);
    }

    #[test]
    fn act_new_hand_logs_the_action() {
        let mut table = make_two_player_table();

        table.act_new_hand();

        assert!(table.event_log.contains(&TableAction::NewHand));
    }

    #[test]
    fn act_shuffle_deck_sets_the_phase() {
        let mut table = make_two_player_table();

        table.act_shuffle_deck();

        assert_eq!(GamePhase::ShuffleNewDeck, table.phase);
    }

    #[test]
    fn act_shuffle_deck_logs_the_action() {
        let mut table = make_two_player_table();

        table.act_shuffle_deck();

        assert!(table.event_log.contains(&TableAction::ShuffleDeck));
    }

    #[test]
    fn act_shuffle_deck_reorders_the_deck_but_keeps_every_card() {
        // `Cards` wraps an `IndexSet`, so `==` is set equality and cannot see
        // order. Compare the ordered sequences instead.
        let mut table = make_two_player_table();
        let before: Vec<Card> = table.deck.iter().copied().collect();

        table.act_shuffle_deck();
        let after: Vec<Card> = table.deck.iter().copied().collect();

        let (mut sorted_before, mut sorted_after) = (before.clone(), after.clone());
        sorted_before.sort_unstable();
        sorted_after.sort_unstable();
        assert_eq!(sorted_before, sorted_after, "exactly the same cards");
        assert_ne!(before, after, "in a different order");
    }

    // endregion EPIC-83

    // region EPIC-83 Phase 3 — tests inherited from the retired `TableCelled`
    //
    // Each of these covers behaviour `Table` has and no `Table` test asserted.
    // They are ports, not new claims: the celled originals are listed in the
    // EPIC-83 Phase 3d audit.

    /// Six seats, live players on 0, 3, 4 and 5; seats 1 and 2 are vacated by
    /// elimination. The button has advanced onto seat 1 — a dead button.
    fn make_dead_button_table() -> Table {
        let mut table = Table::nlh_from_seats(Seats::new(vec![Seat::default(); 6]), ForcedBets::new(100, 200));
        for (index, handle) in [(0, "P0"), (3, "P3"), (4, "P4"), (5, "P5")] {
            let mut player = Player::new_with_chips(handle.to_string(), 50_000);
            player.state = PlayerState::YetToAct;
            table.seats.assign(index, Seat::new(player)).unwrap();
        }
        table.button = 1;
        table
    }

    /// TDA 2024 Rule 32 — blinds are assigned by **position**. The small blind
    /// position (seat 2) is vacant, so it is dead and the big blind is the
    /// first live player from seat 3 on. Walking past both empties would give
    /// seat 4.
    #[test]
    fn dead_button_assigns_blinds_by_position() {
        let table = make_dead_button_table();

        assert_eq!(2, table.determine_small_blind(), "owed by seat 2, occupied or not");
        assert!(table.is_small_blind_dead(), "seat 2 is vacant");
        assert_eq!(3, table.determine_big_blind(), "the big blind is never dead");
    }

    /// A dead small blind is posted by nobody, and is not passed on to the next
    /// live player. Only the big blind on seat 3 has chips in front of it.
    #[test]
    fn dead_small_blind_is_not_posted() {
        let mut table = make_dead_button_table();
        table.act_forced_bets().unwrap();

        let posted: Vec<(u8, usize)> = (0..table.seats.size())
            .filter_map(|index| {
                let bet = table.seats.get_seat(index)?.player.bet;
                (bet > 0).then_some((index, bet))
            })
            .collect();

        assert_eq!(
            vec![(3, 200)],
            posted,
            "TDA 32: the big blind on seat 3 posted; the dead small blind on \
             seat 2 was posted by nobody"
        );
        assert_eq!(200, table.bet, "the bet to call is a full big blind");
    }

    /// Action order follows the blinds, so a dead small blind does not shift
    /// who acts first.
    #[test]
    fn dead_small_blind_leaves_utg_after_the_big_blind() {
        let table = make_dead_button_table();

        assert_eq!(4, table.determine_utg(), "the seat after the big blind on 3");
    }

    /// The over-correction guard: on a full ring the dead button and the
    /// cash-game convention agree.
    #[test]
    fn full_ring_blinds_are_unchanged_by_the_dead_button() {
        let table = Table::nlh_from_seats(Seats::new(TestData::the_hand_seats()), ForcedBets::new(50, 100));

        assert_eq!(0, table.button);
        assert_eq!(1, table.determine_small_blind());
        assert_eq!(2, table.determine_big_blind());
        assert_eq!(3, table.determine_utg());
        assert!(!table.is_small_blind_dead());
    }

    /// Builds tables with empty chairs for the `DEFECT_044` tests.
    struct DeadButton;

    impl DeadButton {
        /// `chairs` seats, players on `occupied`, the button on `button`.
        fn table(chairs: usize, occupied: &[usize], button: u8) -> Table {
            let mut table = Table::nlh_from_seats(Seats::new(vec![Seat::default(); chairs]), ForcedBets::new(100, 200));
            for &index in occupied {
                let mut player = Player::new_with_chips(format!("P{index}"), 50_000);
                player.state = PlayerState::YetToAct;
                table.seats.assign(index, Seat::new(player)).unwrap();
            }
            table.button = button;
            table
        }

        /// One hand that everybody folds.
        fn play(table: &mut Table) {
            table.act().unwrap();
            while !table.is_game_over() {
                table.act_fold(table.next_to_act()).unwrap();
            }
            table.end_hand().unwrap();
        }

        /// The big blind after each of `moves` calls to `button_up`.
        fn big_blinds(table: &mut Table, moves: usize) -> Vec<u8> {
            (0..moves)
                .map(|_| {
                    table.button_up();
                    table.determine_big_blind()
                })
                .collect()
        }
    }

    /// `DEFECT_044`: the big blind moves one player per hand (TDA 2024 Rule
    /// 32), so with empty chairs between players every player still posts it
    /// once an orbit. Moving the button one chair at a time left it on seat 5
    /// for four hands while seats 0 and 1 posted it once each.
    #[test]
    fn button_up_moves_the_big_blind_one_player_past_empty_chairs() {
        let mut table = DeadButton::table(6, &[0, 1, 5], 0);
        assert_eq!(5, table.determine_big_blind());

        assert_eq!(vec![0, 1, 5, 0, 1, 5], DeadButton::big_blinds(&mut table, 6));
    }

    /// `DEFECT_044`: heads-up with empty chairs, the big blind alternates.
    #[test]
    fn button_up_alternates_the_big_blind_heads_up_past_empty_chairs() {
        let mut table = DeadButton::table(6, &[0, 1], 0);
        assert_eq!(1, table.determine_big_blind());

        assert_eq!(vec![0, 1, 0, 1, 0, 1], DeadButton::big_blinds(&mut table, 6));
    }

    /// Heads-up the button never rests on an empty chair: it is the small
    /// blind, and the seat after it acts first after the flop.
    #[test]
    fn button_up_heads_up_puts_the_button_on_the_small_blind() {
        let mut table = DeadButton::table(6, &[0, 3], 0);

        for _ in 0..4 {
            table.button_up();
            assert_eq!(table.determine_small_blind(), table.button);
        }
    }

    /// The big blind of the last hand leaves: the big blind moves to the next
    /// player, and the small blind, which that player would have posted, is
    /// dead. The button lands on the last hand's small blind (TDA 2024 Rule 32).
    #[test]
    fn button_up_after_the_big_blind_leaves_kills_the_small_blind() {
        let mut table = DeadButton::table(6, &[0, 1, 3, 5], 0);
        table.act_forced_bets().unwrap();
        assert_eq!(3, table.determine_big_blind());
        table.seats.assign(3, Seat::default()).unwrap();

        table.button_up();

        assert_eq!(1, table.button, "last hand's small blind");
        assert!(table.is_small_blind_dead());
        assert_eq!(5, table.determine_big_blind());
    }

    /// Down to two players, the one who posted the big blind last hand posts
    /// the small blind now (TDA 2024 Rule 34: no big blind twice in a row).
    #[test]
    fn button_up_into_heads_up_does_not_repeat_the_big_blind() {
        let mut table = DeadButton::table(6, &[0, 1, 5], 4);
        table.act_forced_bets().unwrap();
        assert_eq!(0, table.determine_big_blind());
        table.seats.assign(5, Seat::default()).unwrap();

        table.button_up();

        assert_eq!(0, table.determine_small_blind());
        assert_eq!(1, table.determine_big_blind());
    }

    /// Two `button_up` calls with no hand between them move the big blind two
    /// players, not one: the last posted big blind is stale after the first.
    #[test]
    fn button_up_twice_after_a_hand_moves_the_big_blind_twice() {
        let mut table = DeadButton::table(6, &[0, 1, 3, 5], 0);
        table.act_forced_bets().unwrap();
        assert_eq!(3, table.determine_big_blind());

        assert_eq!(vec![5, 0], DeadButton::big_blinds(&mut table, 2));
    }

    /// `DEFECT_068`: an aborted hand refunds its big blind, so the player who
    /// posted it still owes one.
    #[test]
    fn button_up_after_an_aborted_hand_does_not_skip_the_big_blind() {
        let mut table = DeadButton::table(6, &[0, 1, 3, 5], 0);
        assert_eq!(3, table.determine_big_blind());
        DeadButton::play(&mut table);
        for _ in 0..2 {
            table.act_new_hand();
            table.button_up();
            table.act_forced_bets().unwrap();
            assert_eq!(5, table.determine_big_blind());
            table.abort_hand().unwrap();
        }

        assert_eq!(vec![5, 0], DeadButton::big_blinds(&mut table, 2));
    }

    /// `DEFECT_068`: a hand that is aborted before the big blind is posted
    /// leaves the last completed hand in charge.
    #[test]
    fn button_up_after_a_hand_aborted_with_no_blinds_moves_one_player() {
        let mut table = DeadButton::table(6, &[0, 1, 3, 5], 0);
        DeadButton::play(&mut table);
        table.act_new_hand();
        table.button_up();
        table.abort_hand().unwrap();

        assert_eq!(vec![5, 0], DeadButton::big_blinds(&mut table, 2));
    }

    /// `DEFECT_067`: these games have no small blind, so the ante says that the
    /// forced bets are in.
    #[test]
    fn act_takes_the_ante_once_in_stud_and_razz() {
        for mut table in [make_three_player_stud_table(), make_three_player_razz_table()] {
            for _ in 0..3 {
                table.act().unwrap();
                assert_eq!(6, table.effective_pot());
            }
            table.abort_hand().unwrap();
            table.act().unwrap();
            assert_eq!(6, table.effective_pot(), "the next hand has its own ante");
        }
    }

    /// A freshly built table holds a whole deck and nothing else.
    #[test]
    fn nlh_from_seats_holds_a_full_deck_and_an_empty_board() {
        let table = Table::nlh_from_seats(Seats::new(TestData::the_hand_players()), ForcedBets::new(50, 100));

        assert_eq!("No Limit Hold'em Table", table.name);
        assert_eq!(GameType::NoLimitHoldem, table.game);
        assert_eq!(8, table.seats.size());
        assert_eq!(0, table.button);
        assert_eq!(3, table.next_to_act());
        assert_eq!(52, table.deck.len());
        assert_eq!(0, table.board.len());
        assert_eq!(0, table.muck.len());
        assert_eq!(0, table.pot);
    }

    /// One card, one seat — the primitive `deal_cards_to_seats` is built from.
    #[test]
    fn deal_card_to_seat_deals_a_single_card_to_a_single_seat() {
        let mut table = Table::nlh_from_seats(Seats::new(TestData::the_hand_players()), ForcedBets::new(50, 100));

        // The bool answers "is this seat fully dealt now?", which one card
        // out of two is not.
        assert!(!table.deal_card_to_seat(1).unwrap());

        assert_eq!(1, table.seats.get_seat(1).unwrap().cards.number_of_dealt_cards());
        assert_eq!(51, table.deck.len(), "the card came off the deck");
        for seat_number in [0, 2, 3, 4, 5, 6, 7] {
            assert_eq!(
                0,
                table.seats.get_seat(seat_number).unwrap().cards.number_of_dealt_cards(),
                "seat {seat_number} was not dealt to"
            );
        }
    }

    /// A second hand on a sparse ring deals only to the seats that are in it.
    /// The celled original is `deal_cards_to_seats_second_hand_sparse_six_seat_table`.
    #[test]
    fn deal_cards_to_seats_on_a_second_hand_only_deals_to_occupied_seats() {
        let mut seats = Seats::new(vec![Seat::default(); 6]);
        for (index, handle) in [(0, "Alice"), (3, "Bob")] {
            seats
                .assign(index, Seat::new(Player::new_with_chips(handle.to_string(), 10_000)))
                .unwrap();
        }
        let mut table = Table::nlh_from_seats(seats, ForcedBets::new(50, 100));

        table.seats.set_eligible_to_yet_to_act();
        table.act_new_hand();
        // `act_forced_bets` is what snapshots `hand_chip_total`, so `end_hand`
        // cannot balance its books without it.
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        table.act_fold(table.next_to_act()).unwrap();
        assert!(table.is_game_over());
        table.end_hand().unwrap();

        table.seats.set_eligible_to_yet_to_act();
        table.act_new_hand();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();

        let dealt: Vec<usize> = (0..6)
            .map(|index| table.seats.get_seat(index).unwrap().cards.number_of_dealt_cards())
            .collect();

        assert_eq!(vec![2, 0, 0, 2, 0, 0], dealt);
    }

    /// `DEFECT_055`: a refused `end_hand` wrote `EndHand` to the log.
    #[test]
    fn end_hand__before_the_hand_is_over_is_refused_and_changes_nothing() {
        let mut table = TestData::min_table();
        table.seats.set_eligible_to_yet_to_act();
        table.act_new_hand();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let before = table.clone();

        assert_eq!(Err(PKError::ActionIsntFinished), table.end_hand());

        assert_eq!(before, table);
        assert_eq!(0, table.event_count(&TableAction::EndHand));
    }

    /// `end_hand` hands the cards back before the next hand starts.
    #[test]
    fn end_hand_leaves_every_seat_without_cards() {
        let mut table = TestData::min_table();

        table.seats.set_eligible_to_yet_to_act();
        table.act_new_hand();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        assert!(table.seats.are_dealt(), "the hand was dealt");

        while table.seats.active_in_hand().len() > 1 {
            let next = table.next_to_act();
            table.act_fold(next).unwrap();
        }
        assert!(table.is_game_over());
        table.end_hand().unwrap();

        for seat_number in 0..table.seats.size() {
            assert_eq!(
                0,
                table.seats.get_seat(seat_number).unwrap().cards.number_of_dealt_cards(),
                "seat {seat_number} still holds cards after end_hand"
            );
        }
    }

    /// Acting out of turn is refused, and named as such.
    #[test]
    fn act_bet_out_of_turn_is_rejected_as_out_of_order() {
        let mut table = Table::nlh_from_seats(Seats::new(TestData::min_seats()), ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();

        let result = table.act_bet(1, 200);

        assert!(
            matches!(result, Err(PKError::TableActionOutOfOrder { .. })),
            "expected TableActionOutOfOrder, got {result:?}"
        );
    }

    #[test]
    fn act_all_in_out_of_turn_is_rejected_as_out_of_order() {
        let mut table = Table::nlh_from_seats(Seats::new(TestData::min_seats()), ForcedBets::new(50, 100));
        table.act_forced_bets().unwrap();

        let result = table.act_all_in(1);

        assert!(
            matches!(result, Err(PKError::TableActionOutOfOrder { .. })),
            "expected TableActionOutOfOrder, got {result:?}"
        );
    }

    // endregion EPIC-83 Phase 3

    // region DEFECT_073: the table engine sweep

    #[test]
    fn bring_it_in__refusal_changes_nothing() {
        let mut table = make_three_player_table();
        table.act_forced_bets().unwrap();
        table.deal_cards_to_seats().unwrap();
        let before = table.clone();

        assert_eq!(Err(PKError::ActionIsntFinished), table.bring_it_in());
        assert_eq!(before, table);
    }

    #[test]
    fn deal_card_to_seat__refusal_keeps_the_card_in_the_deck() {
        let mut table = make_two_player_table();
        let before = table.clone();
        assert_eq!(Err(PKError::InvalidSeatNumber), table.deal_card_to_seat(9));
        assert_eq!(before, table);

        table.deal_cards_to_seats().unwrap();
        let before = table.clone();
        assert_eq!(Err(PKError::NoBlankSlots), table.deal_card_to_seat(0));
        assert_eq!(before, table);
    }

    #[test]
    fn next_occupied_seat_after__zero_steps_is_the_start() {
        assert_eq!(1, make_three_player_table().next_occupied_seat_after(1, 0));
    }

    /// The hand named in the result, which also places the odd chip, must
    /// count the shared 7th-street card, as the showdown itself does.
    #[test]
    fn build_eval_for_seat__razz_counts_the_community_card() {
        let seats = Seats::new(
            (0..8)
                .map(|i| Seat::new(Player::new_with_chips(format!("P{i}"), 10_000)))
                .collect(),
        );
        let mut table = Table::razz_from_seats(seats, 2, 5, 20, 40).unwrap();
        table.act_forced_bets().unwrap();
        table.deal_stud_3rd_street().unwrap();
        for street in [
            GamePhase::Stud4th,
            GamePhase::Stud5th,
            GamePhase::Stud6th,
            GamePhase::Stud7th,
        ] {
            table.deal_stud_street(street).unwrap();
        }

        let showdown = table.razz_river_case_eval();
        for seat in 0..8_u8 {
            assert_eq!(showdown.get(seat as usize), Some(&table.build_eval_for_seat(seat)));
        }
    }

    /// Gives each seat its upcards, with the button on `button`.
    fn show_upcards(mut table: Table, button: u8, hands: &[&[Card]]) -> Table {
        table.button = button;
        for (seat, cards) in table.seats.0.iter_mut().zip(hands) {
            for card in *cards {
                seat.hand.push(*card, Visibility::Up);
            }
        }
        table
    }

    /// On 4th street and later, equal boards go to the first seat left of the
    /// button. Suits never count.
    #[test]
    fn best_visible_hand_seat__tie_goes_left_of_the_button() {
        let hands: [&[Card]; 3] = [
            &[Card::KING_SPADES, Card::NINE_SPADES],
            &[Card::KING_HEARTS, Card::NINE_HEARTS],
            &[Card::KING_CLUBS, Card::NINE_CLUBS],
        ];
        for (button, expected) in [(0, 1), (1, 2), (2, 0)] {
            let stud = show_upcards(make_three_player_stud_table(), button, &hands);
            assert_eq!(Some(expected), stud.best_visible_hand_seat(VisibleHandMode::HighStud));

            let razz = show_upcards(make_three_player_razz_table(), button, &hands);
            assert_eq!(Some(expected), razz.best_visible_hand_seat(VisibleHandMode::LowRazz));
        }
    }

    /// The pair counts before the side card.
    #[test]
    fn best_visible_hand_seat__higher_pair_beats_a_higher_kicker() {
        let hands: [&[Card]; 3] = [
            &[Card::ACE_SPADES, Card::DEUCE_SPADES, Card::DEUCE_HEARTS],
            &[Card::KING_SPADES, Card::KING_HEARTS, Card::TREY_CLUBS],
            &[Card::NINE_CLUBS, Card::EIGHT_CLUBS, Card::FOUR_CLUBS],
        ];
        let table = show_upcards(make_three_player_stud_table(), 0, &hands);

        assert_eq!(Some(1), table.best_visible_hand_seat(VisibleHandMode::HighStud));
    }

    /// Razz ignores suits for the bring-in: a tie goes left of the button.
    #[test]
    fn third_street_extreme_upcard_seat__razz_tie_goes_left_of_the_button() {
        let hands: [&[Card]; 3] = [&[Card::KING_SPADES], &[Card::KING_HEARTS], &[Card::KING_CLUBS]];
        for (button, expected) in [(0, 1), (1, 2), (2, 0)] {
            let table = show_upcards(make_three_player_razz_table(), button, &hands);
            assert_eq!(Some(expected), table.third_street_extreme_upcard_seat(true));
        }
    }

    /// Stud Hi does use suits for the bring-in: the lowest suit pays, whoever
    /// has the button.
    #[test]
    fn third_street_extreme_upcard_seat__stud_tie_goes_to_the_lowest_suit() {
        let hands: [&[Card]; 3] = [&[Card::DEUCE_SPADES], &[Card::DEUCE_CLUBS], &[Card::DEUCE_HEARTS]];
        for button in 0..3 {
            let table = show_upcards(make_three_player_stud_table(), button, &hands);
            assert_eq!(Some(1), table.third_street_extreme_upcard_seat(false));
        }
    }

    // endregion DEFECT_073
}
