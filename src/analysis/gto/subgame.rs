//! A river spot as a file.
//!
//! [`Subgame`] is the JSON format that `noambrown/poker_solver` documents. It
//! holds everything the file holds, also what pkcore cannot solve. pkcore says
//! what it cannot do in [`Subgame::to_solver_config`], by name.
//!
//! See `docs/epics/EPIC-129_The_River_Oracle.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::analysis::gto::combo::Combo;
use crate::analysis::gto::combos::Combos;
use crate::analysis::gto::solver::{Solver, SolverError, WeightedHands};
use crate::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
use crate::arrays::two::Two;
use crate::card::Card;
use crate::play::board::Board;
use crate::{Pile, Unumable};

/// A river spot. Player 0 is out of position and acts first.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - a key this type does not know is kept, and written back
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::subgame::Subgame;
///
/// let subgame = Subgame::from_json_str(r#"{
///     "board": ["Jd", "8c", "5h", "3s", "2d"],
///     "pot": 200,
///     "stack": 1000,
///     "bet_sizes": [1.0],
///     "include_all_in": false,
///     "max_raises": 1,
///     "players": [
///         {"hands": ["AsAh", "QsQh"], "weights": [1.0, 0.5]},
///         {"hands": ["KsKh"], "weights": [1.0]}
///     ]
/// }"#).unwrap();
/// assert_eq!(subgame.pot, 200);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Subgame {
    /// The five board cards.
    #[serde(with = "card_text")]
    pub board: Vec<Card>,
    /// Chips in the pot before the river betting.
    pub pot: u64,
    /// Chips each player has left.
    pub stack: u64,
    /// Bet sizes as fractions of the pot. Default: `0.5` and `1.0`.
    #[serde(default = "Subgame::default_bet_sizes")]
    pub bet_sizes: Vec<f64>,
    /// Also offer a bet of the whole stack. Default: yes.
    #[serde(default = "Subgame::default_all_in")]
    pub include_all_in: bool,
    /// The most bets and raises in the round. The first bet counts as one.
    /// `0` acts like `1`, as in `poker_solver`. Default: `1000`, which is no
    /// limit in practice.
    #[serde(default = "Subgame::default_max_raises")]
    pub max_raises: u32,
    /// Size lists for one player in one situation.
    #[serde(flatten)]
    pub sizes: SubgameSizes,
    /// Both ranges, out of position first.
    pub players: [SubgamePlayer; 2],
    /// Keys this type does not know.
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Size lists for one player in one situation. A missing list means
/// [`Subgame::bet_sizes`].
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::subgame::SubgameSizes;
///
/// assert!(SubgameSizes::default().oop_first_bets.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubgameSizes {
    /// First bets by the out-of-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oop_first_bets: Option<Vec<f64>>,
    /// First bets by the in-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_first_bets: Option<Vec<f64>>,
    /// First raises by the out-of-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oop_first_raises: Option<Vec<f64>>,
    /// First raises by the in-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_first_raises: Option<Vec<f64>>,
    /// Later raises by the out-of-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oop_next_raises: Option<Vec<f64>>,
    /// Later raises by the in-position player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_next_raises: Option<Vec<f64>>,
}

/// One player's range: `weights[i]` belongs to `hands[i]`.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::subgame::SubgamePlayer;
/// use pkcore::arrays::two::Two;
///
/// let player = SubgamePlayer { hands: vec![Two::HAND_AS_AH], weights: vec![1.0] };
/// assert_eq!(player.hands.len(), player.weights.len());
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubgamePlayer {
    /// Exact hands, four characters each in the file.
    #[serde(with = "hand_text")]
    pub hands: Vec<Two>,
    /// One weight for each hand.
    pub weights: Vec<f64>,
}

/// Why a subgame cannot be read or used.
///
/// # Domain
///
/// - **Role:** domain error
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::subgame::{Subgame, SubgameError};
///
/// assert!(matches!(Subgame::from_json_str("{"), Err(SubgameError::Json(_))));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum SubgameError {
    /// The text is not this format. A card that cannot be read is here too.
    Json(String),
    /// The board is not five different cards.
    Board(String),
    /// A hand holds a board card.
    HandOnBoard {
        /// `0` or `1`.
        player: usize,
        /// The hand.
        hand: Two,
    },
    /// A range lists the same hand twice.
    DuplicateHand {
        /// `0` or `1`.
        player: usize,
        /// The hand.
        hand: Two,
    },
    /// A range has more hands than weights, or fewer.
    LengthMismatch {
        /// `0` or `1`.
        player: usize,
        /// How many hands.
        hands: usize,
        /// How many weights.
        weights: usize,
    },
    /// A weight is negative or not a finite number.
    BadWeight {
        /// `0` or `1`.
        player: usize,
        /// Its position in the list.
        index: usize,
    },
    /// The weights of a range add up to zero.
    EmptyRange {
        /// `0` or `1`.
        player: usize,
    },
    /// The spot is good, but pkcore's solver cannot build the same game.
    Unsupported(Unsupported),
}

impl fmt::Display for SubgameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SubgameError::Json(error) => write!(f, "JSON error: {error}"),
            SubgameError::Board(error) => write!(f, "bad board: {error}"),
            SubgameError::HandOnBoard { player, hand } => write!(f, "player {player}: {hand} touches the board"),
            SubgameError::DuplicateHand { player, hand } => write!(f, "player {player}: {hand} is listed twice"),
            SubgameError::LengthMismatch { player, hands, weights } => {
                write!(f, "player {player}: {hands} hands and {weights} weights")
            }
            SubgameError::BadWeight { player, index } => write!(f, "player {player}: bad weight at {index}"),
            SubgameError::EmptyRange { player } => write!(f, "player {player}: the total weight is zero"),
            SubgameError::Unsupported(reason) => write!(f, "pkcore cannot solve this spot: {reason}"),
        }
    }
}

impl std::error::Error for SubgameError {}

#[allow(clippy::disallowed_types)] // blessed seam: format error stringified, never re-exposed
impl From<serde_json::Error> for SubgameError {
    fn from(error: serde_json::Error) -> Self {
        SubgameError::Json(error.to_string())
    }
}

/// What a file can ask for that pkcore's tree does not have.
///
/// # Domain
///
/// - **Role:** domain error
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::subgame::Unsupported;
///
/// assert!(Unsupported::InexactChips.to_string().contains("whole number"));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unsupported {
    /// A size list for one player or situation is not equal to `bet_sizes`.
    PerPlayerSizes,
    /// A size is not a positive fraction with a denominator of 1000 or less.
    InexactBetSize,
    /// A size is not a whole number of chips in this pot. Solvers round this in
    /// different ways.
    InexactChips,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unsupported::PerPlayerSizes => "it has bet sizes for one player or situation",
            Unsupported::InexactBetSize => "a bet size is not a simple fraction",
            Unsupported::InexactChips => "a bet is not a whole number of chips",
        })
    }
}

impl Subgame {
    const MAX_DENOMINATOR: u32 = 1_000;

    fn default_bet_sizes() -> Vec<f64> {
        vec![0.5, 1.0]
    }

    fn default_all_in() -> bool {
        true
    }

    fn default_max_raises() -> u32 {
        1_000
    }

    /// Reads and checks a subgame.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Json`] if the text is not this format, and every error of
    /// [`Subgame::validate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::subgame::Subgame;
    ///
    /// let json = r#"{"board": ["Jd", "8c", "5h", "3s", "2d"], "pot": 200, "stack": 1000,
    ///     "players": [{"hands": ["AsAh"], "weights": [1.0]}, {"hands": ["KsKh"], "weights": [1.0]}]}"#;
    /// assert_eq!(Subgame::from_json_str(json).unwrap().bet_sizes, [0.5, 1.0]);
    /// ```
    pub fn from_json_str(json: &str) -> Result<Self, SubgameError> {
        let subgame: Subgame = serde_json::from_str(json)?;
        subgame.validate()?;
        Ok(subgame)
    }

    /// Writes the subgame as JSON.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Json`] if it cannot be written.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::subgame::Subgame;
    ///
    /// let json = r#"{"board": ["Jd", "8c", "5h", "3s", "2d"], "pot": 200, "stack": 1000,
    ///     "players": [{"hands": ["AsAh"], "weights": [1.0]}, {"hands": ["KsKh"], "weights": [1.0]}]}"#;
    /// let subgame = Subgame::from_json_str(json).unwrap();
    /// let again = Subgame::from_json_str(&subgame.to_json_string().unwrap()).unwrap();
    /// assert_eq!(subgame, again);
    /// ```
    pub fn to_json_string(&self) -> Result<String, SubgameError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Checks the board, the hands and the weights.
    ///
    /// # Errors
    ///
    /// A [`SubgameError`] that names the first problem.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::subgame::{Subgame, SubgameError};
    ///
    /// // The jack of diamonds is on the board.
    /// let json = r#"{"board": ["Jd", "8c", "5h", "3s", "2d"], "pot": 200, "stack": 1000,
    ///     "players": [{"hands": ["AsJd"], "weights": [1.0]}, {"hands": ["KsKh"], "weights": [1.0]}]}"#;
    /// assert!(matches!(Subgame::from_json_str(json), Err(SubgameError::HandOnBoard { player: 0, .. })));
    /// ```
    pub fn validate(&self) -> Result<(), SubgameError> {
        let distinct: BTreeSet<Card> = self.board.iter().copied().filter(Card::is_dealt).collect();
        if self.board.len() != 5 || distinct.len() != 5 {
            return Err(SubgameError::Board("it needs five different cards".to_string()));
        }
        for (player, range) in self.players.iter().enumerate() {
            let (hands, weights) = (range.hands.len(), range.weights.len());
            if hands != weights {
                return Err(SubgameError::LengthMismatch { player, hands, weights });
            }
            let mut seen = BTreeSet::new();
            for hand in &range.hands {
                if distinct.contains(&hand.first()) || distinct.contains(&hand.second()) {
                    return Err(SubgameError::HandOnBoard { player, hand: *hand });
                }
                if !seen.insert(*hand) {
                    return Err(SubgameError::DuplicateHand { player, hand: *hand });
                }
            }
            if let Some(index) = range
                .weights
                .iter()
                .position(|weight| !weight.is_finite() || *weight < 0.0)
            {
                return Err(SubgameError::BadWeight { player, index });
            }
            if range.weights.iter().all(|weight| *weight == 0.0) {
                return Err(SubgameError::EmptyRange { player });
            }
        }
        Ok(())
    }

    /// The same game for [`Solver::new_weighted`], or the reason pkcore cannot
    /// build it. The ranges in the config are the hand classes; the exact hands
    /// and their weights are in the two [`WeightedHands`], out of position first.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Unsupported`], and every error of [`Subgame::validate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::solver::Solver;
    /// use pkcore::analysis::gto::subgame::Subgame;
    ///
    /// let json = r#"{"board": ["Jd", "8c", "5h", "3s", "2d"], "pot": 200, "stack": 1000,
    ///     "bet_sizes": [1.0], "include_all_in": false, "max_raises": 1,
    ///     "players": [{"hands": ["AsAh"], "weights": [1.0]}, {"hands": ["KsKh"], "weights": [1.0]}]}"#;
    /// let (config, oop, ip) = Subgame::from_json_str(json).unwrap().to_solver_config().unwrap();
    /// assert!(Solver::new_weighted(config, oop, ip).is_ok());
    /// ```
    pub fn to_solver_config(&self) -> Result<(SolverConfig, WeightedHands, WeightedHands), SubgameError> {
        self.validate()?;
        let lists = [
            &self.sizes.oop_first_bets,
            &self.sizes.ip_first_bets,
            &self.sizes.oop_first_raises,
            &self.sizes.ip_first_raises,
            &self.sizes.oop_next_raises,
            &self.sizes.ip_next_raises,
        ];
        if lists.into_iter().flatten().any(|list| *list != self.bet_sizes) {
            return Err(SubgameError::Unsupported(Unsupported::PerPlayerSizes));
        }
        let sizes = self
            .bet_sizes
            .iter()
            .map(|size| self.bet_size(*size).map_err(SubgameError::Unsupported))
            .collect::<Result<Vec<BetSize>, SubgameError>>()?;
        if !Self::raises_are_whole_chips(&sizes, self.pot.into(), self.stack.into(), self.max_raises) {
            return Err(SubgameError::Unsupported(Unsupported::InexactChips));
        }

        let cards: [Card; 5] = self
            .board
            .clone()
            .try_into()
            .map_err(|_| SubgameError::Board("it needs five different cards".to_string()))?;
        let [oop, ip] = &self.players;
        let config = SolverConfig::new(oop.classes(), ip.classes(), Board::from(cards), self.stack, self.pot)
            .with_bet_sizings(
                BetSizings::uniform(sizes)
                    .with_all_in(self.include_all_in)
                    .with_max_raises(self.max_raises),
            );
        Ok((config, oop.weighted(0)?, ip.weighted(1)?))
    }

    /// Whether every bet and raise from here is a whole number of chips. One that is
    /// capped at the stack is whole. `left` is how many can still be made.
    fn raises_are_whole_chips(sizes: &[BetSize], pot: u128, stack: u128, left: u32) -> bool {
        if left == 0 || stack == 0 {
            return true;
        }
        sizes.iter().all(|size| {
            let (numerator, denominator) = size.as_fraction();
            let (wanted, denominator) = (pot * u128::from(numerator), u128::from(denominator));
            let chips = (wanted / denominator).min(stack);
            (wanted % denominator == 0 || chips == stack)
                // A bet of nothing is not in the tree.
                && (chips == 0 || Self::raises_are_whole_chips(sizes, pot + 2 * chips, stack - chips, left - 1))
        })
    }

    /// The exact fraction for a decimal size, if it gives whole chips.
    fn bet_size(&self, size: f64) -> Result<BetSize, Unsupported> {
        if !size.is_finite() || size <= 0.0 {
            return Err(Unsupported::InexactBetSize);
        }
        for denominator in 1..=Self::MAX_DENOMINATOR {
            let numerator = (size * f64::from(denominator)).round();
            if numerator > f64::from(u32::MAX) {
                break;
            }
            // In range and whole, by the two lines above.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let numerator = numerator as u32;
            // Equal, not close: `0.33` is 33/100, and never 1/3.
            #[allow(clippy::float_cmp)]
            if f64::from(numerator) / f64::from(denominator) == size {
                if u128::from(self.pot) * u128::from(numerator) % u128::from(denominator) != 0 {
                    return Err(Unsupported::InexactChips);
                }
                return BetSize::new(numerator, denominator).map_err(|_| Unsupported::InexactBetSize);
            }
        }
        Err(Unsupported::InexactBetSize)
    }

    /// The river spot of a config, with every weight at 1. Hands that touch the
    /// board are left out. The flop and turn sizes are not in this format.
    ///
    /// # Errors
    ///
    /// [`SubgameError::Board`] if the board is not complete, and
    /// [`SubgameError::EmptyRange`] if the board blocks a whole range.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::analysis::gto::subgame::Subgame;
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
    /// let subgame = Subgame::from_solver_config(&config).unwrap();
    /// assert_eq!(subgame.players[0].hands.len(), 12);
    /// ```
    pub fn from_solver_config(config: &SolverConfig) -> Result<Self, SubgameError> {
        let board = Solver::board_cards(&config.board);
        let player = |range: &Combos| {
            let hands = WeightedHands::uniform(range, &board).twos();
            let weights = vec![1.0; hands.len()];
            SubgamePlayer { hands, weights }
        };
        let subgame = Subgame {
            pot: config.pot,
            stack: config.effective_stack,
            bet_sizes: config
                .bet_sizings
                .river
                .iter()
                .map(|size| {
                    let (numerator, denominator) = size.as_fraction();
                    f64::from(numerator) / f64::from(denominator)
                })
                .collect(),
            include_all_in: config.bet_sizings.all_in,
            max_raises: config.bet_sizings.max_raises,
            sizes: SubgameSizes::default(),
            players: [player(&config.hero_range), player(&config.villain_range)],
            extra: BTreeMap::new(),
            board,
        };
        subgame.validate()?;
        Ok(subgame)
    }
}

impl SubgamePlayer {
    /// The hand classes that the hands belong to.
    fn classes(&self) -> Combos {
        Combos::from(self.hands.iter().map(|hand| Combo::from(*hand)).collect::<Vec<Combo>>())
    }

    fn weighted(&self, player: usize) -> Result<WeightedHands, SubgameError> {
        let hands = self.hands.iter().copied().zip(self.weights.iter().copied()).collect();
        // `validate` has refused every other bad range.
        WeightedHands::new(hands).map_err(|_: SolverError| SubgameError::EmptyRange { player })
    }
}

/// Cards as `"Ks"`. `Card`'s own serde writes suit symbols.
mod card_text {
    use super::{Card, FromStr, Unumable};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub(super) fn serialize<S: Serializer>(cards: &[Card], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(cards.iter().map(Unumable::to_pluribus))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Card>, D::Error> {
        Vec::<String>::deserialize(deserializer)?
            .iter()
            .map(|text| match (text.chars().count(), Card::from_str(text)) {
                (2, Ok(card)) => Ok(card),
                _ => Err(D::Error::custom(format!("{text:?} is not a card"))),
            })
            .collect()
    }
}

/// Hands as `"AsKd"`. `Two`'s own serde turns text it cannot read into a blank
/// hand; this is an error here.
pub(super) mod hand_text {
    use super::{FromStr, Pile, Two, Unumable};
    use crate::card::Card;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub(in crate::analysis::gto) fn serialize<S: Serializer>(hands: &[Two], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(hands.iter().map(Unumable::to_pluribus))
    }

    pub(in crate::analysis::gto) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<Two>, D::Error> {
        Vec::<String>::deserialize(deserializer)?
            .iter()
            .map(|text| {
                let characters: Vec<char> = text.chars().collect();
                let card = |part: &[char]| Card::from_str(&part.iter().collect::<String>()).ok();
                let hand = match characters.len() {
                    4 => card(&characters[..2]).zip(card(&characters[2..])),
                    _ => None,
                };
                hand.and_then(|(first, second)| Two::new(first, second).ok())
                    .filter(Pile::is_dealt)
                    .filter(|two| two.first() != two.second())
                    .ok_or_else(|| D::Error::custom(format!("{text:?} is not a hand")))
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__gto__subgame_tests {
    use super::*;

    const POLARISED: &str = include_str!("../../../tests/fixtures/oracle/river/2_polarised.subgame.json");

    struct Fixture;

    impl Fixture {
        fn subgame() -> Subgame {
            Subgame::from_json_str(POLARISED).unwrap()
        }

        fn refusal(change: impl Fn(&mut Subgame)) -> Unsupported {
            let mut subgame = Self::subgame();
            change(&mut subgame);
            match subgame.to_solver_config() {
                Err(SubgameError::Unsupported(reason)) => reason,
                other => panic!("expected a refusal, got {other:?}"),
            }
        }

        fn problem(change: impl Fn(&mut Subgame)) -> SubgameError {
            let mut subgame = Self::subgame();
            change(&mut subgame);
            assert_eq!(subgame.to_solver_config().err(), subgame.validate().err());
            subgame.validate().unwrap_err()
        }
    }

    #[test]
    fn subgame_round_trips() {
        for json in [
            include_str!("../../../tests/fixtures/oracle/river/1_dry_12_hands.subgame.json"),
            POLARISED,
            include_str!("../../../tests/fixtures/oracle/river/3_wet_uniform.subgame.json"),
            include_str!("../../../tests/fixtures/oracle/river/4_wet_weighted.subgame.json"),
            include_str!("../../../tests/fixtures/oracle/river/5_wet_all_in.subgame.json"),
            include_str!("../../../tests/fixtures/oracle/river/6_wet_one_raise.subgame.json"),
        ] {
            let subgame = Subgame::from_json_str(json).unwrap();
            let again = Subgame::from_json_str(&subgame.to_json_string().unwrap()).unwrap();
            assert_eq!(subgame, again);
        }
    }

    #[test]
    fn subgame_writes_plain_card_text() {
        let json = Fixture::subgame().to_json_string().unwrap();
        assert!(json.contains("\"Jd\""), "{json}");
        assert!(json.contains("\"AsAh\""), "{json}");
        assert!(json.is_ascii());
        assert!(!json.contains("oop_first_bets"));
    }

    #[test]
    fn subgame_keeps_unknown_keys() {
        let json = POLARISED.replacen('{', r#"{"gui": {"theme": ["dark", 1]}, "ip_first_bets": [0.25],"#, 1);
        let subgame = Subgame::from_json_str(&json).unwrap();
        assert_eq!(subgame.extra.keys().collect::<Vec<_>>(), ["gui"]);
        assert_eq!(subgame.sizes.ip_first_bets, Some(vec![0.25]));
        let value: serde_json::Value = serde_json::from_str(&subgame.to_json_string().unwrap()).unwrap();
        assert_eq!(value["gui"]["theme"][0], "dark");
        assert_eq!(value["ip_first_bets"][0], 0.25);
    }

    #[test]
    fn missing_optional_keys_take_the_defaults() {
        let json = r#"{"board": ["Jd", "8c", "5h", "3s", "2d"], "pot": 200, "stack": 1000,
            "players": [{"hands": ["AsAh"], "weights": [1]}, {"hands": ["KsKh"], "weights": [1]}]}"#;
        let subgame = Subgame::from_json_str(json).unwrap();
        assert_eq!(subgame.bet_sizes, [0.5, 1.0]);
        assert!(subgame.include_all_in);
        assert_eq!(subgame.max_raises, 1_000);
    }

    #[test]
    fn text_that_is_not_a_card_is_an_error() {
        for (good, bad) in [
            ("\"Jd\"", "\"Jx\""),
            ("\"Jd\"", "\"Jd8\""),
            ("\"AsAh\"", "\"AsA\""),
            ("\"AsAh\"", "\"AsXx\""),
            ("\"AsAh\"", "\"AsAs\""),
            ("\"AsAh\"", "\"AsAhKd\""),
            ("\"AsAh\"", "\"\""),
        ] {
            assert!(POLARISED.contains(good));
            let result = Subgame::from_json_str(&POLARISED.replacen(good, bad, 1));
            assert!(matches!(result, Err(SubgameError::Json(_))), "{bad}: {result:?}");
        }
    }

    #[test]
    fn a_bad_board_is_an_error() {
        assert!(matches!(
            Fixture::problem(|subgame| subgame.board.truncate(4)),
            SubgameError::Board(_)
        ));
        assert!(matches!(
            Fixture::problem(|subgame| subgame.board[1] = subgame.board[0]),
            SubgameError::Board(_)
        ));
        assert!(matches!(
            Fixture::problem(|subgame| subgame.board[1] = Card::BLANK),
            SubgameError::Board(_)
        ));
    }

    #[test]
    fn a_hand_on_the_board_is_an_error() {
        let hand = Two::new(Card::JACK_DIAMONDS, Card::ACE_CLUBS).unwrap();
        let error = Fixture::problem(|subgame| subgame.players[1].hands[0] = hand);
        assert_eq!(error, SubgameError::HandOnBoard { player: 1, hand });
    }

    #[test]
    fn a_hand_listed_twice_is_an_error() {
        let hand = Fixture::subgame().players[0].hands[0];
        let error = Fixture::problem(|subgame| subgame.players[0].hands[1] = hand);
        assert_eq!(error, SubgameError::DuplicateHand { player: 0, hand });
    }

    #[test]
    fn mismatched_lengths_are_an_error() {
        let error = Fixture::problem(|subgame| subgame.players[1].weights.truncate(5));
        assert_eq!(
            error,
            SubgameError::LengthMismatch {
                player: 1,
                hands: 6,
                weights: 5
            }
        );
    }

    #[test]
    fn a_negative_weight_is_an_error() {
        for weight in [-0.1, f64::NAN, f64::INFINITY] {
            let error = Fixture::problem(|subgame| subgame.players[0].weights[2] = weight);
            assert_eq!(error, SubgameError::BadWeight { player: 0, index: 2 });
        }
    }

    #[test]
    fn an_empty_range_is_an_error() {
        let error = Fixture::problem(|subgame| subgame.players[1].weights.fill(0.0));
        assert_eq!(error, SubgameError::EmptyRange { player: 1 });
        let error = Fixture::problem(|subgame| {
            subgame.players[0].hands.clear();
            subgame.players[0].weights.clear();
        });
        assert_eq!(error, SubgameError::EmptyRange { player: 0 });
    }

    #[test]
    fn the_number_of_raises_survives_the_round_trip() {
        for max_raises in [0, 1, 2, 4, 1_000] {
            let mut subgame = Fixture::subgame();
            subgame.max_raises = max_raises;
            let (config, _, _) = subgame.to_solver_config().unwrap();
            assert_eq!(config.bet_sizings.max_raises, max_raises);
            assert_eq!(Subgame::from_solver_config(&config).unwrap().max_raises, max_raises);
        }
    }

    #[test]
    fn a_later_raise_of_inexact_chips_is_refused_by_name() {
        // A bet of 2 into 8, and a raise of 3 into 12. Then a raise of 4.5 into 18.
        let spot = |max_raises: u32| {
            let mut subgame = Fixture::subgame();
            (subgame.pot, subgame.stack) = (8, 1_000);
            subgame.bet_sizes = vec![0.25];
            subgame.max_raises = max_raises;
            subgame.to_solver_config().map(|_| ())
        };
        assert_eq!(spot(2), Ok(()));
        assert_eq!(spot(3), Err(SubgameError::Unsupported(Unsupported::InexactChips)));
    }

    #[test]
    fn a_raise_of_inexact_chips_is_refused_by_name() {
        // A bet of 0.33 is 66. The pot after the call is 332, and 0.33 of it is
        // not whole.
        let thirds = |subgame: &mut Subgame| {
            subgame.bet_sizes = vec![0.33];
            subgame.max_raises = 2;
        };
        assert_eq!(Fixture::refusal(thirds), Unsupported::InexactChips);
        // With 100 chips left after the bet, the raise of 109.56 is all-in.
        let mut subgame = Fixture::subgame();
        thirds(&mut subgame);
        subgame.stack = 166;
        assert!(subgame.to_solver_config().is_ok());
    }

    /// `poker_solver` offers the first bet at 0 too. Measured, in
    /// `docs/EPIC-129_RESULTS.md`.
    #[test]
    fn zero_raises_is_the_same_game_as_one() {
        let export = |max_raises: u32| {
            let mut subgame = Fixture::subgame();
            subgame.max_raises = max_raises;
            let (config, oop, ip) = subgame.to_solver_config().unwrap();
            crate::analysis::gto::solver::Solver::new_weighted(config, oop, ip)
                .unwrap()
                .export_profile()
                .unwrap()
        };
        assert_eq!(export(0), export(1));
    }

    #[test]
    fn per_player_sizes_are_refused_by_name() {
        let refusal = Fixture::refusal(|subgame| subgame.sizes.oop_next_raises = Some(vec![0.5]));
        assert_eq!(refusal, Unsupported::PerPlayerSizes);
        // The same list says nothing new.
        let mut subgame = Fixture::subgame();
        subgame.sizes.oop_next_raises = Some(subgame.bet_sizes.clone());
        assert!(subgame.to_solver_config().is_ok());
    }

    #[test]
    fn an_inexact_size_is_refused_by_name() {
        for size in [std::f64::consts::PI, 1.0 / 1_001.0, 0.0, -1.0, f64::NAN, 1e300] {
            let refusal = Fixture::refusal(|subgame| subgame.bet_sizes = vec![size]);
            assert_eq!(refusal, Unsupported::InexactBetSize, "{size}");
        }
    }

    #[test]
    fn inexact_chips_are_refused_by_name() {
        // A third of 200 is not whole. Neither is 0.333 of it.
        for size in [1.0 / 3.0, 0.333] {
            let refusal = Fixture::refusal(|subgame| subgame.bet_sizes = vec![size]);
            assert_eq!(refusal, Unsupported::InexactChips, "{size}");
        }
    }

    #[test]
    fn a_good_subgame_becomes_the_same_spot() {
        let mut subgame = Fixture::subgame();
        subgame.bet_sizes = vec![0.33, 0.5, 1.5];
        subgame.include_all_in = true;
        subgame.players[0].weights[0] = 0.25;
        let (config, oop, ip) = subgame.to_solver_config().unwrap();
        assert_eq!((config.pot, config.effective_stack), (200, 1_000));
        assert_eq!(config.board, Board::from_str("Jd 8c 5h 3s 2d").unwrap());
        assert_eq!(
            config.bet_sizings.river,
            [(33, 100), (1, 2), (3, 2)].map(|(top, bottom)| BetSize::new(top, bottom).unwrap())
        );
        assert!(config.bet_sizings.all_in);
        assert_eq!((oop.len(), ip.len()), (12, 6));
        assert_eq!(oop.weight(subgame.players[0].hands[0]), 0.25);
    }

    #[test]
    fn config_to_subgame_and_back_is_equal() {
        let config = SolverConfig::new(
            Combos::from_str("AA,QQ").unwrap(),
            Combos::from_str("KK").unwrap(),
            Board::from_str("Jd 8c 5h 3s 2d").unwrap(),
            1_000,
            200,
        )
        .with_bet_sizings(BetSizings::uniform(vec![BetSize::pot(), BetSize::half_pot()]).with_all_in(true));
        let (again, oop, ip) = Subgame::from_solver_config(&config)
            .unwrap()
            .to_solver_config()
            .unwrap();
        assert_eq!(again.hero_range, config.hero_range);
        assert_eq!(again.villain_range, config.villain_range);
        assert_eq!(again.board, config.board);
        assert_eq!(again.bet_sizings, config.bet_sizings);
        assert_eq!((again.pot, again.effective_stack), (config.pot, config.effective_stack));
        assert_eq!(oop, WeightedHands::uniform(&config.hero_range, &[]));
        assert_eq!(ip, WeightedHands::uniform(&config.villain_range, &[]));
    }

    #[test]
    fn a_config_without_a_river_is_an_error() {
        let config = SolverConfig::new(
            Combos::from_str("AA").unwrap(),
            Combos::from_str("KK").unwrap(),
            Board::default(),
            1_000,
            200,
        );
        assert!(matches!(
            Subgame::from_solver_config(&config),
            Err(SubgameError::Board(_))
        ));
    }

    #[test]
    fn every_error_says_what_is_wrong() {
        let hand = Two::HAND_AS_AH;
        for (error, words) in [
            (SubgameError::Json("x".to_string()), "JSON"),
            (SubgameError::Board("x".to_string()), "board"),
            (SubgameError::HandOnBoard { player: 0, hand }, "touches the board"),
            (SubgameError::DuplicateHand { player: 0, hand }, "twice"),
            (SubgameError::BadWeight { player: 0, index: 3 }, "at 3"),
            (SubgameError::EmptyRange { player: 1 }, "player 1"),
            (SubgameError::Unsupported(Unsupported::PerPlayerSizes), "one player"),
            (SubgameError::Unsupported(Unsupported::InexactBetSize), "fraction"),
            (SubgameError::Unsupported(Unsupported::InexactChips), "whole number"),
        ] {
            assert!(error.to_string().contains(words), "{error}");
        }
    }
}
