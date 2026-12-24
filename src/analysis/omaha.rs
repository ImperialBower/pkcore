use crate::Pile;
use crate::arrays::five::Five;
use crate::cards::Cards;

/// An eight-or-better low hand for hi/lo games.
///
/// # Domain
///
/// - **Role:** value object
#[derive(Debug, Eq, PartialEq)]
pub enum EightOrBetter {
    Wheel = 0b11111,         // 5♠ 4♠ 3♠ 2♠ A♠
    High6 = 0b10_1111,       // 6♠ 4♠ 3♠ 2♠ A♠
    High65 = 0b11_0111,      // 6♠ 5♠ 3♠ 2♠ A♠
    High654 = 0b11_1011,     // 6♠ 5♠ 4♠ 2♠ A♠
    High6543 = 0b11_1101,    // 6♠ 5♠ 4♠ 3♠ A♠
    High65432 = 0b11_1110,   // 6♣ 5♣ 4♣ 3♣ 2♣
    High7 = 0b100_1111,      // 7♣ 4♣ 3♣ 2♣ A♣
    High75 = 0b101_0111,     // 7♣ 5♣ 3♣ 2♣ A♣
    High754 = 0b101_1011,    // 7♣ 5♣ 4♣ 2♣ A♣
    High7543 = 0b101_1101,   // 7♣ 5♣ 4♣ 3♣ A♣
    High75432 = 0b101_1110,  // 7♣ 5♣ 4♣ 3♣ 2♣
    High76 = 0b110_0111,     // 7♣ 6♣ 3♣ 2♣ A♣
    High764 = 0b110_1011,    // 7♣ 6♣ 4♣ 2♣ A♣
    High7643 = 0b110_1101,   // 7♣ 6♣ 4♣ 3♣ A♣
    High76432 = 0b110_1110,  // 7♣ 6♣ 4♣ 3♣ 2♣
    High765 = 0b111_0011,    // 7♣ 6♣ 5♣ 2♣ A♣
    High7653 = 0b111_0101,   // 7♣ 6♣ 5♣ 3♣ A♣
    High76532 = 0b111_0110,  // 7♣ 6♣ 5♣ 3♣ 2♣
    High7654 = 0b111_1001,   // 7♣ 6♣ 5♣ 4♣ A♣
    High76542 = 0b111_1010,  // 7♣ 6♣ 5♣ 4♣ 2♣
    High76543 = 0b111_1100,  // 7♣ 6♣ 5♣ 4♣ 3♣
    High8 = 0b1000_1111,     // 8♣ 4♣ 3♣ 2♣ A♣
    High85 = 0b1001_0111,    // 8♣ 5♣ 3♣ 2♣ A♣
    High854 = 0b1001_1011,   // 8♣ 5♣ 4♣ 2♣ A♣
    High8543 = 0b1001_1101,  // 8♣ 5♣ 4♣ 3♣ A♣
    High85432 = 0b1001_1110, // 8♣ 5♣ 4♣ 3♣ 2♣
    High86 = 0b1010_0111,    // 8♣ 6♣ 3♣ 2♣ A♣
    High864 = 0b1010_1011,   // 8♣ 6♣ 4♣ 2♣ A♣
    High8643 = 0b1010_1101,  // 8♣ 6♣ 4♣ 3♣ A♣
    High86432 = 0b1010_1110, // 8♣ 6♣ 4♣ 3♣ 2♣
    High865 = 0b1011_0011,   // 8♣ 6♣ 5♣ 2♣ A♣
    High8653 = 0b1011_0101,  // 8♣ 6♣ 5♣ 3♣ A♣
    High86532 = 0b1011_0110, // 8♣ 6♣ 5♣ 3♣ 2♣
    High8654 = 0b1011_1001,  // 8♣ 6♣ 5♣ 4♣ A♣
    High86542 = 0b1011_1010, // 8♣ 6♣ 5♣ 4♣ 2♣
    High86543 = 0b1011_1100, // 8♣ 6♣ 5♣ 4♣ 3♣
    High87 = 0b1100_0111,    // 8♣ 7♣ 3♣ 2♣ A♣
    High874 = 0b1100_1011,   // 8♣ 7♣ 4♣ 2♣ A♣
    High8743 = 0b1100_1101,  // 8♣ 7♣ 4♣ 3♣ A♣
    High87432 = 0b1100_1110, // 8♣ 7♣ 4♣ 3♣ 2♣
    High875 = 0b1101_0011,   // 8♣ 7♣ 5♣ 2♣ A♣ // I love how copilot has no idea how to process these values.
    High8753 = 0b1101_0101,  // 8♣ 7♣ 5♣ 3♣ A♣
    High87532 = 0b1101_0110, // 8♣ 7♣ 5♣ 3♣ 2♣
    High8754 = 0b1101_1001,  // 8♣ 7♣ 5♣ 4♣ A♣
    High87542 = 0b1101_1010, // 8♣ 7♣ 5♣ 4♣ 2♣
    High87543 = 0b1101_1100, // 8♣ 7♣ 5♣ 4♣ 3♣
    High876 = 0b1110_0011,   // 8♣ 7♣ 6♣ 2♣ A♣
    High8763 = 0b1110_0101,  // 8♣ 7♣ 6♣ 3♣ A♣
    High87632 = 0b1110_0110, // 8♣ 7♣ 6♣ 3♣ 2♣
    High8764 = 0b1110_1001,  // 8♣ 7♣ 6♣ 4♣ A♣
    High87642 = 0b1110_1010, // 8♣ 7♣ 6♣ 4♣ 2♣
    High87643 = 0b1110_1100, // 8♣ 7♣ 6♣ 4♣ 3♣
    High8765 = 0b1111_0001,  // 8♣ 7♣ 6♣ 5♣ A♣
    High87652 = 0b1111_0010, // 8♣ 7♣ 6♣ 5♣ 2♣
    High87653 = 0b1111_0100, // 8♣ 7♣ 6♣ 5♣ 3♣
    High87654 = 0b1111_1000, // 8♣ 7♣ 6♣ 5♣ 4♣
    NoLow = 0,
}

impl EightOrBetter {
    pub const EIGHT_OR_BETTER_CKC_MASK: u32 = 0b0001_0000_0111_1111_0000_0000_0000_0000;
    pub const LO_BIT_ACE: u32 = 0b0000_0001;
    pub const LO_BIT_DEUCE: u32 = 0b0000_0010;
    pub const LO_BIT_TREY: u32 = 0b0000_0100;
    pub const LO_BIT_FOUR: u32 = 0b0000_1000;
    pub const LO_BIT_FIVE: u32 = 0b0001_0000;
    pub const LO_BIT_SIX: u32 = 0b0010_0000;
    pub const LO_BIT_SEVEN: u32 = 0b0100_0000;
    pub const LO_BIT_EIGHT: u32 = 0b1000_0000;

    fn filter_on_8or_better(collapsed: u32) -> u32 {
        collapsed & EightOrBetter::EIGHT_OR_BETTER_CKC_MASK
    }

    #[must_use]
    pub fn get_low_bits(cards: &Cards) -> u8 {
        cards
            .iter()
            .fold(0, |acc, card| acc | card.get_rank().to_eight_or_better_lo_bit())
    }

    #[must_use]
    pub fn is_eight_or_better(five: Five) -> bool {
        let filtered = EightOrBetter::filter_on_8or_better(five.collapse());
        filtered.count_ones() == 5
    }

    #[must_use]
    pub fn filter(five: Five) -> Option<u8> {
        let filtered = five.to_eight_or_better_bits();
        match filtered.count_ones() {
            5 => Some(filtered),
            _ => None,
        }
    }
}

impl From<Five> for EightOrBetter {
    fn from(five: Five) -> Self {
        // Each pattern is the value of its variant. A pair leaves fewer than
        // five bits, so it matches nothing.
        match five.to_eight_or_better_bits() {
            0b0001_1111 => EightOrBetter::Wheel,
            0b0010_1111 => EightOrBetter::High6,
            0b0011_0111 => EightOrBetter::High65,
            0b0011_1011 => EightOrBetter::High654,
            0b0011_1101 => EightOrBetter::High6543,
            0b0011_1110 => EightOrBetter::High65432,
            0b0100_1111 => EightOrBetter::High7,
            0b0101_0111 => EightOrBetter::High75,
            0b0101_1011 => EightOrBetter::High754,
            0b0101_1101 => EightOrBetter::High7543,
            0b0101_1110 => EightOrBetter::High75432,
            0b0110_0111 => EightOrBetter::High76,
            0b0110_1011 => EightOrBetter::High764,
            0b0110_1101 => EightOrBetter::High7643,
            0b0110_1110 => EightOrBetter::High76432,
            0b0111_0011 => EightOrBetter::High765,
            0b0111_0101 => EightOrBetter::High7653,
            0b0111_0110 => EightOrBetter::High76532,
            0b0111_1001 => EightOrBetter::High7654,
            0b0111_1010 => EightOrBetter::High76542,
            0b0111_1100 => EightOrBetter::High76543,
            0b1000_1111 => EightOrBetter::High8,
            0b1001_0111 => EightOrBetter::High85,
            0b1001_1011 => EightOrBetter::High854,
            0b1001_1101 => EightOrBetter::High8543,
            0b1001_1110 => EightOrBetter::High85432,
            0b1010_0111 => EightOrBetter::High86,
            0b1010_1011 => EightOrBetter::High864,
            0b1010_1101 => EightOrBetter::High8643,
            0b1010_1110 => EightOrBetter::High86432,
            0b1011_0011 => EightOrBetter::High865,
            0b1011_0101 => EightOrBetter::High8653,
            0b1011_0110 => EightOrBetter::High86532,
            0b1011_1001 => EightOrBetter::High8654,
            0b1011_1010 => EightOrBetter::High86542,
            0b1011_1100 => EightOrBetter::High86543,
            0b1100_0111 => EightOrBetter::High87,
            0b1100_1011 => EightOrBetter::High874,
            0b1100_1101 => EightOrBetter::High8743,
            0b1100_1110 => EightOrBetter::High87432,
            0b1101_0011 => EightOrBetter::High875,
            0b1101_0101 => EightOrBetter::High8753,
            0b1101_0110 => EightOrBetter::High87532,
            0b1101_1001 => EightOrBetter::High8754,
            0b1101_1010 => EightOrBetter::High87542,
            0b1101_1100 => EightOrBetter::High87543,
            0b1110_0011 => EightOrBetter::High876,
            0b1110_0101 => EightOrBetter::High8763,
            0b1110_0110 => EightOrBetter::High87632,
            0b1110_1001 => EightOrBetter::High8764,
            0b1110_1010 => EightOrBetter::High87642,
            0b1110_1100 => EightOrBetter::High87643,
            0b1111_0001 => EightOrBetter::High8765,
            0b1111_0010 => EightOrBetter::High87652,
            0b1111_0100 => EightOrBetter::High87653,
            0b1111_1000 => EightOrBetter::High87654,
            _ => EightOrBetter::NoLow,
        }
    }
}

// impl From<u32> for EightOrBetter {
//     fn from(collapsed: u32) -> Self {
//         EightOrBetter::from(collapsed)
//     }
// }

#[cfg(test)]
#[allow(non_snake_case)]
mod lookups__omaha_tests {
    use super::*;
    use rstest::rstest;
    use std::str::FromStr;

    #[test]
    fn test_me() {
        let five = Five::from_str("A♠ 5♠ 4♠ 3♠ 2♠").unwrap();
        let eight_or_better = EightOrBetter::from(five);

        assert_eq!(eight_or_better, EightOrBetter::Wheel);
    }

    #[rstest]
    #[case("A♠ 5♠ 4♠ 3♠ 2♠", 0b0001_0000_0000_1111_0000_0000_0000_0000)]
    #[case("6♠ 5♠ 4♠ 3♠ 2♠", 0b0000_0000_0001_1111_0000_0000_0000_0000)]
    #[case("8♠ 7♠ 6♠ 3♠ 2♠", 0b0000_0000_0111_0011_0000_0000_0000_0000)]
    #[case("K♠ Q♠ J♠ T♠ 9♠", 0b0000_0000_0000_0000_0000_0000_0000_0000)]
    fn filter_on_8or_better(#[case] index: &'static str, #[case] expected: u32) {
        let collapsed = Five::from_str(index).unwrap().collapse();

        assert_eq!(EightOrBetter::filter_on_8or_better(collapsed), expected);
    }

    /// `DEFECT_058`: only 5 of these 56 were right.
    #[test]
    fn every_low_has_its_own_value() {
        let ranks = ["A", "2", "3", "4", "5", "6", "7", "8"];
        let mut lows = 0;
        for bits in 1..=u8::MAX {
            if bits.count_ones() != 5 {
                continue;
            }
            let index: Vec<String> = (0..8)
                .filter(|bit| bits & (1 << bit) != 0)
                .map(|bit| format!("{}♠", ranks[bit]))
                .collect();
            let low = EightOrBetter::from(Five::from_str(&index.join(" ")).unwrap());
            assert_eq!(low as u8, bits, "{index:?}");
            lows += 1;
        }
        assert_eq!(lows, 56);
    }

    #[rstest]
    #[case("5♠ 4♠ 3♠ 2♠ A♠", EightOrBetter::Wheel)]
    #[case("6♠ 4♠ 3♠ 2♠ A♠", EightOrBetter::High6)]
    #[case("6♠ 5♠ 3♠ 2♠ A♠", EightOrBetter::High65)]
    #[case("6♠ 5♠ 4♠ 2♠ A♠", EightOrBetter::High654)]
    #[case("6♠ 5♠ 4♠ 3♠ A♠", EightOrBetter::High6543)]
    #[case("6♠ 5♦ 4♠ 3♠ 2♠", EightOrBetter::High65432)]
    #[case("7♠ 4♠ 3♠ 2♠ A♠", EightOrBetter::High7)]
    #[case("7♠ 5♠ 4♠ 3♠ A♠", EightOrBetter::High7543)]
    #[case("7♠ 6♠ 5♠ 4♠ 3♠", EightOrBetter::High76543)]
    #[case("8♠ 6♠ 5♠ 2♦ A♠", EightOrBetter::High865)]
    #[case("8♠ 7♠ 6♠ 5♠ 4♠", EightOrBetter::High87654)]
    #[case("8♠ 8♦ 4♠ 3♠ 2♠", EightOrBetter::NoLow)]
    #[case("9♠ 4♠ 3♠ 2♠ A♠", EightOrBetter::NoLow)]
    #[case("K♠ Q♠ J♠ T♠ 9♠", EightOrBetter::NoLow)]
    fn from_five(#[case] index: &'static str, #[case] expected: EightOrBetter) {
        let five = Five::from_str(index).unwrap();

        assert_eq!(EightOrBetter::from(five), expected);
    }
}
