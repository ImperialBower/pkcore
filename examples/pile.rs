//! Every type that is a [`Pile`]: its first card, and its cards after `clean`.
//!
//! `clean` strips the frequency bits. An evaluator sets them to mark a pair. So
//! each pile starts with a marked ace, if its type can hold one.
//!
//! ```bash
//! cargo run --example pile
//! ```

use pkcore::arrays::hole_cards::twos::StartingHands;
use pkcore::prelude::*;

struct Table;

impl Table {
    fn row<P: Pile + Clone>(name: &str, pile: P) {
        let marked = |pile: &P| pile.to_vec().iter().filter(|card| card.clean() != **card).count();
        let first = pile.clone().card_at(0).unwrap_or_default().to_string();
        let clean = pile.clean();
        let cards: Vec<String> = clean.to_vec().iter().map(Card::to_string).collect();
        println!(
            "| {name:<13} | {first:<10} | {:<20} | {} -> {} |",
            cards.join(" "),
            marked(&pile),
            marked(&clean)
        );
    }

    fn print() {
        let ace = Card::ACE_SPADES.frequency_paired();
        let (king, queen, jack) = (Card::KING_HEARTS, Card::QUEEN_DIAMONDS, Card::JACK_CLUBS);
        let (ten, nine, eight) = (Card::TEN_SPADES, Card::NINE_HEARTS, Card::EIGHT_DIAMONDS);
        let twos = [Two::from([ace, king]), Two::from([queen, jack])];
        let five = [ace, king, queen, jack, ten];

        println!("| Type          | card_at(0) | clean()              | Marked |");
        println!("|---------------|------------|----------------------|--------|");
        Self::row("Card", ace);
        Self::row("Two", twos[0]);
        Self::row("Three", Three::from([ace, king, queen]));
        Self::row("Four", Four::from([ace, king, queen, jack]));
        Self::row("Five", Five::from(five));
        Self::row("Six", Six::from([ace, king, queen, jack, ten, nine]));
        Self::row("Seven", Seven::from([ace, king, queen, jack, ten, nine, eight]));
        Self::row("Board", Board::from(five));
        Self::row("OmahaHigh", OmahaHigh::from([ace, king, queen, jack]));
        Self::row("HoleCards", HoleCards::from(twos.to_vec()));
        Self::row("StartingHands", StartingHands::from(twos));
        Self::row("SortedHeadsUp", SortedHeadsUp::new(twos[0], twos[1]));
        Self::row("BoxedCards", BoxedCards::from(five.to_vec()));
        Self::row("Cards", Cards::from(five.to_vec()));
        Self::row("CardsCell", CardsCell::from(five.to_vec()));
        // A `Bard` has one bit for each card, so it has no place for the mark.
        Self::row("Bard", Bard::from(vec![Card::ACE_SPADES, king, queen]));
    }
}

fn main() {
    Table::print();
}
