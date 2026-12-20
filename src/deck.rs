use crate::card::Card;
use crate::cards::Cards;
use itertools::Itertools;
#[cfg(feature = "parallel")]
use rayon::prelude::*;
#[cfg(feature = "parallel")]
use rayon::slice::Iter;
use std::array::IntoIter;

/// Represents a Standard52 deck as an immutable array of
/// Cactus Kev Cards (`PokerCard`).
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - INV-48: the 52 cards in canonical order
///   - INV-49: only instance is `POKER_DECK`
///
/// # Examples
///
/// The only deck is [`POKER_DECK`]:
///
/// ```
/// use pkcore::deck::{DECK_ARRAY, Deck, POKER_DECK};
///
/// let deck: Deck = POKER_DECK;
/// assert_eq!(POKER_DECK, deck);
/// assert_eq!(52, DECK_ARRAY.len());
/// ```
///
/// Code outside this module cannot build another one: the field is private
/// and there is no constructor. The compiler holds INV-49, so a test that
/// does not compile pins it.
///
/// ```compile_fail
/// // pins: INV-49
/// use pkcore::deck::{DECK_ARRAY, Deck, POKER_DECK};
///
/// let deck = Deck(DECK_ARRAY);
/// assert_eq!(POKER_DECK, deck);
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Deck([Card; 52]);

pub const DECK_ARRAY: [Card; 52] = [
    Card::ACE_SPADES,
    Card::KING_SPADES,
    Card::QUEEN_SPADES,
    Card::JACK_SPADES,
    Card::TEN_SPADES,
    Card::NINE_SPADES,
    Card::EIGHT_SPADES,
    Card::SEVEN_SPADES,
    Card::SIX_SPADES,
    Card::FIVE_SPADES,
    Card::FOUR_SPADES,
    Card::TREY_SPADES,
    Card::DEUCE_SPADES,
    Card::ACE_HEARTS,
    Card::KING_HEARTS,
    Card::QUEEN_HEARTS,
    Card::JACK_HEARTS,
    Card::TEN_HEARTS,
    Card::NINE_HEARTS,
    Card::EIGHT_HEARTS,
    Card::SEVEN_HEARTS,
    Card::SIX_HEARTS,
    Card::FIVE_HEARTS,
    Card::FOUR_HEARTS,
    Card::TREY_HEARTS,
    Card::DEUCE_HEARTS,
    Card::ACE_DIAMONDS,
    Card::KING_DIAMONDS,
    Card::QUEEN_DIAMONDS,
    Card::JACK_DIAMONDS,
    Card::TEN_DIAMONDS,
    Card::NINE_DIAMONDS,
    Card::EIGHT_DIAMONDS,
    Card::SEVEN_DIAMONDS,
    Card::SIX_DIAMONDS,
    Card::FIVE_DIAMONDS,
    Card::FOUR_DIAMONDS,
    Card::TREY_DIAMONDS,
    Card::DEUCE_DIAMONDS,
    Card::ACE_CLUBS,
    Card::KING_CLUBS,
    Card::QUEEN_CLUBS,
    Card::JACK_CLUBS,
    Card::TEN_CLUBS,
    Card::NINE_CLUBS,
    Card::EIGHT_CLUBS,
    Card::SEVEN_CLUBS,
    Card::SIX_CLUBS,
    Card::FIVE_CLUBS,
    Card::FOUR_CLUBS,
    Card::TREY_CLUBS,
    Card::DEUCE_CLUBS,
];

pub const POKER_DECK: Deck = Deck(DECK_ARRAY);

impl Deck {
    /// The card at `index` in the canonical deck order, or `None` past the
    /// 52nd card.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::deck::Deck;
    ///
    /// assert_eq!(Some(Deck::as_vec()[0]), Deck::get(0));
    /// assert_eq!(None, Deck::get(52));
    /// ```
    #[must_use]
    pub fn get(index: usize) -> Option<Card> {
        POKER_DECK.0.get(index).copied()
    }

    pub fn iter() -> impl Iterator<Item = &'static Card> {
        POKER_DECK.0.iter()
    }

    /// A parallel iterator borrowing the whole deck.
    ///
    /// Requires the `parallel` feature; see the [crate-level notes on
    /// parallelism](crate#parallelism).
    #[cfg(feature = "parallel")]
    #[must_use]
    pub fn par_iter<'data>() -> Iter<'data, Card> {
        POKER_DECK.0.par_iter()
    }

    #[must_use]
    pub fn array_iter() -> IntoIter<Card, 52> {
        POKER_DECK.0.into_iter()
    }

    pub fn combinations(&self, k: usize) -> impl Iterator<Item = Vec<Card>> {
        self.0.into_iter().combinations(k)
    }

    #[must_use]
    pub fn len() -> usize {
        POKER_DECK.0.len()
    }

    #[must_use]
    pub fn poker_cards() -> Cards {
        Cards::from(POKER_DECK.0.to_vec())
    }

    #[must_use]
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §1a, fix 8: reads OS entropy, so it needs `entropy`.
    #[cfg(feature = "entropy")]
    pub fn poker_cards_shuffled() -> Cards {
        let mut cards = Deck::poker_cards();
        cards.shuffle_in_place();
        cards
    }

    /// Return a heap-allocated vector containing the 52 cards in deck order.
    ///
    /// This is a convenience function that returns the deck as a `Vec<Card>`.
    ///
    /// # Examples
    /// ```rust
    /// use pkcore::deck::Deck;
    /// // Get a vector of cards
    /// let vec = Deck::as_vec();
    /// assert_eq!(vec.len(), 52);
    /// // first element matches the deck's first card
    /// assert_eq!(vec[0], pkcore::deck::DECK_ARRAY[0]);
    /// ```
    #[must_use]
    pub fn as_vec() -> Vec<Card> {
        POKER_DECK.0.to_vec()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod poker_deck_tests {
    use super::*;

    #[test]
    fn combinations() {
        assert_eq!(1_326, POKER_DECK.combinations(2).count());
        assert_eq!(2_598_960, POKER_DECK.combinations(5).count());
    }

    #[test]
    fn poker_cards() {
        let cards = Deck::poker_cards();

        for card in Deck::iter() {
            let got = cards.get(card);
            assert!(got.is_some());
            assert_eq!(got.unwrap(), card);
        }
        assert_eq!(cards.len(), Deck::len());
    }

    #[test]
    fn as_vec_happy_path() {
        let v = Deck::as_vec();
        assert_eq!(v.len(), Deck::len());
        assert_eq!(Some(v[0]), Deck::get(0));
    }

    #[test]
    fn get__out_of_range_is_none() {
        assert_eq!(Some(POKER_DECK.0[51]), Deck::get(51));
        assert_eq!(None, Deck::get(Deck::len()));
    }

    #[test]
    fn as_vec__is_in_card_number_order() {
        // pins: INV-48
        use crate::card_number::CardNumber;
        use strum::IntoEnumIterator;

        let expected: Vec<Card> = CardNumber::iter().map(|number| Card::from(number as u32)).collect();

        assert_eq!(Deck::as_vec(), expected);
        assert_eq!(Deck::get(0), Some(Card::ACE_SPADES));
        assert_eq!(Deck::get(51), Some(Card::DEUCE_CLUBS));
    }
}
