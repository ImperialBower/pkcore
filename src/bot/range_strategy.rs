//! Preflop range charts and postflop frequency configuration.
//!
//! [`RangeStrategy`] holds the range strings a bot uses for preflop decisions
//! (open-raise, 3-bet, call a 3-bet) and a postflop continuation-bet
//! frequency. Range strings follow pkcore's standard format, including
//! per-combo frequencies via the `:f` suffix (e.g. `"AA:1.0, KK:0.9"`).

use crate::analysis::gto::combos::Combos;
use crate::analysis::gto::twos::Twos;
use crate::analysis::gto::weighted_combos::WeightedCombos;
use crate::arrays::two::Two;
use crate::bot::betting_strategy::Percentage;
use crate::cards::Cards;
use serde::{Deserialize, Deserializer, Serialize};

// ── RangeStrategy ─────────────────────────────────────────────────────────────

/// Preflop opening and response ranges, plus a postflop c-bet frequency.
///
/// Range strings use pkcore's standard notation. When EPIC-25 (range
/// frequencies) is complete, per-combo frequencies can be included with the
/// `:f` suffix, e.g. `"AA:1.0, KK:0.8, QQ:0.6"`.
///
/// Use the named constructors for common archetypes or build a custom
/// strategy with [`RangeStrategy::new`].
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - `postflop_cbet_frequency` is in 0..=100
///   - `Deserialize` refuses a range that does not parse
///
/// # Examples
///
/// ```
/// use pkcore::bot::range_strategy::RangeStrategy;
///
/// let strategy = RangeStrategy::tight_passive();
/// assert!(!strategy.open_raise.is_empty());
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RangeStrategy {
    /// Hands the bot open-raises with from any position.
    #[serde(deserialize_with = "RangeStrategy::deserialize_range")]
    pub open_raise: String,
    /// Hands the bot 3-bets with when facing an open raise.
    #[serde(deserialize_with = "RangeStrategy::deserialize_range")]
    pub three_bet: String,
    /// Hands the bot calls a 3-bet with.
    #[serde(deserialize_with = "RangeStrategy::deserialize_range")]
    pub call_three_bet: String,
    /// How often the bot continuation-bets on the flop after raising preflop,
    /// expressed as a whole-number percentage in `0..=100`.
    pub postflop_cbet_frequency: Percentage,
}

impl RangeStrategy {
    fn deserialize_range<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
        let range = String::deserialize(deserializer)?;
        if !range.trim().is_empty() && range.parse::<WeightedCombos>().is_err() {
            return Err(serde::de::Error::custom(format!("invalid range: {range:?}")));
        }
        Ok(range)
    }

    /// Creates a `RangeStrategy` with explicit values.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::new("AA,KK", "AA", "KK", 50);
    /// assert_eq!(s.open_raise, "AA,KK");
    /// assert_eq!(s.postflop_cbet_frequency, 50);
    /// ```
    #[must_use]
    pub fn new(
        open_raise: impl Into<String>,
        three_bet: impl Into<String>,
        call_three_bet: impl Into<String>,
        postflop_cbet_frequency: u8,
    ) -> Self {
        Self {
            open_raise: open_raise.into(),
            three_bet: three_bet.into(),
            call_three_bet: call_three_bet.into(),
            postflop_cbet_frequency: Percentage(postflop_cbet_frequency.min(100)),
        }
    }

    /// A tight-passive archetype — strong hands only, infrequent c-bets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::tight_passive();
    /// assert!(s.postflop_cbet_frequency < 50);
    /// ```
    #[must_use]
    pub fn tight_passive() -> Self {
        Self::new("QQ+, AKs", "KK+", "QQ, AKs", 30)
    }

    /// A loose-aggressive archetype — wide ranges, frequent c-bets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::loose_aggressive();
    /// assert!(s.postflop_cbet_frequency > 50);
    /// ```
    #[must_use]
    pub fn loose_aggressive() -> Self {
        Self::new("22+, AT+, 54s+", "QQ+, AKs, AQs", "TT+, AQs+", 75)
    }

    /// A GTO-informed archetype — balanced open range, moderate c-bet frequency.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::gto();
    /// assert_eq!(s.postflop_cbet_frequency, 50);
    /// ```
    #[must_use]
    pub fn gto() -> Self {
        Self::new(
            "QQ+, JJ:0.95, TT:0.8, AKs, AQs, AJs:0.7, AKo, AQo:0.85, KQs:0.9",
            "QQ+, AKs",
            "JJ+, AQs+",
            50,
        )
    }

    /// A tight-aggressive archetype — selective ranges with strong postflop aggression.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::tight_aggressive();
    /// assert!(s.postflop_cbet_frequency > 50);
    /// ```
    #[must_use]
    pub fn tight_aggressive() -> Self {
        Self::new("JJ+, AQs+, KQs, AKo", "QQ+, AKs", "JJ+, AQs+", 65)
    }

    /// A loose-passive archetype — wide hand selection, infrequent c-bets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::loose_passive();
    /// assert!(s.postflop_cbet_frequency < 30);
    /// ```
    #[must_use]
    pub fn loose_passive() -> Self {
        Self::new(
            "22+, AKs-A2s, KTs+, QTs+, J9s+, T8s+, 98s, ATo+, KTo+",
            "QQ+, AKs",
            "TT+, AJs+",
            15,
        )
    }

    /// A maniac archetype — extremely wide ranges, maximum c-bet frequency.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::maniac();
    /// assert_eq!(s.postflop_cbet_frequency, 90);
    /// ```
    #[must_use]
    pub fn maniac() -> Self {
        Self::new("22+, AT+, 54s+", "TT+, AQs, AQo+, KQs", "88+, ATs+", 90)
    }

    /// An ABC archetype — very tight ranges, bets strong hands only.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::abc();
    /// assert!(s.postflop_cbet_frequency > 50);
    /// ```
    #[must_use]
    pub fn abc() -> Self {
        Self::new("QQ+, AKs, AKo", "AA, KK", "QQ, AKs", 60)
    }

    /// A short-stack-ninja archetype — push-or-fold ranges, 100% c-bet.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    ///
    /// let s = RangeStrategy::short_stack_ninja();
    /// assert_eq!(s.postflop_cbet_frequency, 100);
    /// ```
    #[must_use]
    pub fn short_stack_ninja() -> Self {
        Self::new("77+, ATs+, KQs, AJo+, KQo", "AA, KK, QQ", "", 100)
    }

    /// Returns `true` when `hole_cards` fall within the `open_raise` range.
    ///
    /// An empty `open_raise` string is treated as "any hand opens" and always
    /// returns `true`. A parse failure on the range string returns `false`, so a
    /// typo never opens every hand. Returns `false` for fewer than two hole cards (e.g. if cards
    /// have not been dealt yet). With more than two, as in Omaha, any two of
    /// them may be in the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    /// use pkcore::cards::Cards;
    /// use std::str::FromStr;
    ///
    /// let s = RangeStrategy::new("QQ+, AKs", "AA", "KK", 50);
    /// let qq = Cards::from_str("Q♠ Q♥").unwrap();
    /// let junk = Cards::from_str("7♠ 2♦").unwrap();
    ///
    /// assert!(s.open_raise_contains(&qq));
    /// assert!(!s.open_raise_contains(&junk));
    /// ```
    #[must_use]
    pub fn open_raise_contains(&self, hole_cards: &Cards) -> bool {
        if self.open_raise.is_empty() {
            return true;
        }
        let Ok(combos) = self.open_raise.parse::<Combos>() else {
            return false;
        };
        let range = Twos::from(combos);
        Self::pairs_of(hole_cards).iter().any(|two| range.contains(two))
    }

    /// Every two-card hand in `hole_cards`: one in hold'em, six in Omaha.
    fn pairs_of(hole_cards: &Cards) -> Vec<Two> {
        hole_cards
            .combinations(2)
            .filter_map(|pair| Two::try_from(pair.as_slice()).ok())
            .collect()
    }

    /// Returns the play-frequency `[0.0, 1.0]` for `hole_cards` in the open-raise range.
    ///
    /// When the range string includes per-combo `:f` suffixes (e.g. `"KQo:0.6"`),
    /// the stored weight is returned directly. Hands without a suffix default to
    /// `1.0`. Hands absent from the range return `0.0`.
    ///
    /// An empty `open_raise` string returns `1.0` (any hand opens). A parse
    /// failure returns `0.0`, so a typo never opens every hand. Returns `0.0` for fewer than two
    /// hole cards. With more than two, as in Omaha, the best two count.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::bot::range_strategy::RangeStrategy;
    /// use pkcore::cards::Cards;
    /// use std::str::FromStr;
    ///
    /// let s = RangeStrategy::new("QQ+, JJ:0.7, AKo:0.5", "AA", "KK", 50);
    /// let qq = Cards::from_str("Q♠ Q♥").unwrap();
    /// let jj = Cards::from_str("J♠ J♥").unwrap();
    /// let junk = Cards::from_str("7♠ 2♦").unwrap();
    ///
    /// assert_eq!(s.open_raise_frequency(&qq), 1.0);
    /// assert_eq!(s.open_raise_frequency(&jj), 0.7);
    /// assert_eq!(s.open_raise_frequency(&junk), 0.0);
    ///
    /// let omaha = Cards::from_str("J♠ 7♦ J♥ 2♣").unwrap();
    /// assert_eq!(s.open_raise_frequency(&omaha), 0.7);
    /// ```
    #[must_use]
    pub fn open_raise_frequency(&self, hole_cards: &Cards) -> f64 {
        if self.open_raise.is_empty() {
            return 1.0;
        }
        let Ok(wc) = self.open_raise.parse::<WeightedCombos>() else {
            return 0.0;
        };
        // weighted_twos() expands plus-notation combos (e.g. QQ+) to specific
        // hands before comparing, matching the same expansion used by
        // open_raise_contains via Twos::from(combos). The order is random, so
        // when two entries cover a hand the highest frequency wins.
        let pairs = Self::pairs_of(hole_cards);
        wc.weighted_twos()
            .into_iter()
            .filter(|(two, _)| pairs.contains(two))
            .map(|(_, frequency)| frequency)
            .fold(0.0, f64::max)
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[allow(non_snake_case)]
mod bot__range_strategy_tests {
    use super::*;
    use std::str::FromStr;

    /// `DEFECT_076`: a typo used to load, and made an opponent's range any hand.
    #[test]
    fn deserialize__a_broken_range_is_an_error() {
        let good = serde_json::to_value(RangeStrategy::new("QQ+, JJ:0.7", "", "KK", 50)).unwrap();
        assert!(serde_json::from_value::<RangeStrategy>(good.clone()).is_ok());
        for field in ["open_raise", "three_bet", "call_three_bet"] {
            let mut bad = good.clone();
            bad[field] = "QQ+, AKx9".into();
            let error = serde_json::from_value::<RangeStrategy>(bad).unwrap_err();
            assert!(error.to_string().contains("AKx9"), "{field}: {error}");
        }
    }

    /// A range that does not parse folds every hand, so each shipped one must parse.
    #[test]
    fn every_shipped_range_parses() {
        use crate::bot::profile::{BotProfile, PlayStyle};
        use crate::casino::position::Position;
        use strum::IntoEnumIterator;

        let mut profiles = BotProfile::default_profiles();
        for style in [
            PlayStyle::TightAggressive,
            PlayStyle::LoosePassive,
            PlayStyle::LooseAggressive,
        ] {
            profiles.extend([
                BotProfile::for_limit_holdem(&style),
                BotProfile::for_plo(&style),
                BotProfile::for_stud_hi(&style),
                BotProfile::for_razz(&style),
            ]);
        }
        #[cfg(feature = "bot-profiles")]
        {
            let mut folders = vec![std::path::PathBuf::from("data/bots")];
            while let Some(folder) = folders.pop() {
                for entry in std::fs::read_dir(folder).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        folders.push(path);
                    } else {
                        let yaml = std::fs::read_to_string(&path).unwrap();
                        profiles.push(BotProfile::from_yaml_str(&yaml).unwrap());
                    }
                }
            }
        }

        for profile in &profiles {
            let flat = &profile.range_strategy;
            for range in [&flat.open_raise, &flat.three_bet, &flat.call_three_bet] {
                assert!(
                    range.is_empty() || range.parse::<WeightedCombos>().is_ok(),
                    "{}: {range}",
                    profile.name
                );
            }
            for (seats, position) in (2..=10).flat_map(|seats| Position::iter().map(move |position| (seats, position)))
            {
                for combo in profile
                    .range_for(seats, position, "open_raise")
                    .iter()
                    .flat_map(|range| range.combos())
                {
                    assert!(
                        combo.range.parse::<WeightedCombos>().is_ok(),
                        "{} {seats} {position:?}: {}",
                        profile.name,
                        combo.range
                    );
                }
            }
        }
    }

    /// `DEFECT_076`: one bad token used to open every hand.
    #[test]
    fn a_bad_open_raise_range_opens_nothing() {
        let strategy = RangeStrategy::new("QQ+, AKx9", "AA", "KK", 50);
        for hand in ["7♠ 2♦", "A♠ A♥"] {
            let cards = Cards::from_str(hand).unwrap();
            assert!(!strategy.open_raise_contains(&cards), "{hand}");
            assert_eq!(0.0, strategy.open_raise_frequency(&cards), "{hand}");
        }
    }

    #[test]
    fn range_strategy_new_fields() {
        let s = RangeStrategy::new("AA,KK", "AA", "KK", 50);
        assert_eq!(s.open_raise, "AA,KK");
        assert_eq!(s.three_bet, "AA");
        assert_eq!(s.call_three_bet, "KK");
        assert_eq!(s.postflop_cbet_frequency, 50);
    }

    #[test]
    fn tight_passive() {
        let s = RangeStrategy::tight_passive();
        assert_ne!(s.open_raise, "");
        assert!(s.postflop_cbet_frequency < 50);
    }

    #[test]
    fn loose_aggressive() {
        let s = RangeStrategy::loose_aggressive();
        assert!(s.postflop_cbet_frequency > 50);
    }

    #[test]
    fn gto() {
        let s = RangeStrategy::gto();
        assert_eq!(s.postflop_cbet_frequency, 50);
    }

    #[test]
    fn tight_aggressive() {
        let s = RangeStrategy::tight_aggressive();
        assert_ne!(s.open_raise, "");
        assert!(s.postflop_cbet_frequency > 50);
    }

    #[test]
    fn loose_passive() {
        let s = RangeStrategy::loose_passive();
        assert_ne!(s.open_raise, "");
        assert!(s.postflop_cbet_frequency < 30);
    }

    #[test]
    fn maniac() {
        let s = RangeStrategy::maniac();
        assert_eq!(s.postflop_cbet_frequency, 90);
    }

    #[test]
    fn abc() {
        let s = RangeStrategy::abc();
        assert_ne!(s.open_raise, "");
        assert!(s.postflop_cbet_frequency > 50);
    }

    #[test]
    fn short_stack_ninja() {
        let s = RangeStrategy::short_stack_ninja();
        assert_eq!(s.postflop_cbet_frequency, 100);
        assert_eq!(s.call_three_bet, "");
    }

    #[test]
    fn serde_round_trip() {
        let s = RangeStrategy::gto();
        let json = serde_json::to_string(&s).unwrap();
        let loaded: RangeStrategy = serde_json::from_str(&json).unwrap();
        assert_eq!(s, loaded);
    }

    // ── open_raise_contains tests ─────────────────────────────────────────────

    #[test]
    fn open_raise_contains_in_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+, AKs", "AA", "KK", 50);
        // QQ is in the range
        let qq = Cards::from_str("Q♠ Q♥").unwrap();
        assert!(s.open_raise_contains(&qq));
        // AA is covered by QQ+ expansion
        let aa = Cards::from_str("A♠ A♥").unwrap();
        assert!(s.open_raise_contains(&aa));
        // AKs is explicitly listed
        let aks = Cards::from_str("A♠ K♠").unwrap();
        assert!(s.open_raise_contains(&aks));
    }

    #[test]
    fn open_raise_contains_out_of_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+, AKs", "AA", "KK", 50);
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        assert!(!s.open_raise_contains(&junk));
        // JJ is below QQ+
        let jj = Cards::from_str("J♠ J♥").unwrap();
        assert!(!s.open_raise_contains(&jj));
    }

    #[test]
    fn open_raise_contains_empty_range_always_true() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("", "", "", 50);
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        // Empty open_raise → any hand opens
        assert!(s.open_raise_contains(&junk));
    }

    #[test]
    fn open_raise_contains_empty_cards_returns_false() {
        let s = RangeStrategy::new("QQ+", "", "", 50);
        let empty = Cards::default();
        // No cards dealt → cannot determine membership → false
        assert!(!s.open_raise_contains(&empty));
    }

    // ── Case-insensitivity tests ──────────────────────────────────────────────

    #[test]
    fn open_raise_contains_lowercase_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("qq+, aks", "aa", "kk", 50);
        let qq = Cards::from_str("Q♠ Q♥").unwrap();
        assert!(s.open_raise_contains(&qq));
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        assert!(!s.open_raise_contains(&junk));
    }

    #[test]
    fn open_raise_contains_mixed_case_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("Qq+, AkS", "Aa", "Kk", 50);
        let qq = Cards::from_str("Q♠ Q♥").unwrap();
        assert!(s.open_raise_contains(&qq));
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        assert!(!s.open_raise_contains(&junk));
    }

    #[test]
    fn open_raise_contains_case_does_not_change_membership() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let upper = RangeStrategy::new("QQ+, AKs", "AA", "KK", 50);
        let lower = RangeStrategy::new("qq+, aks", "aa", "kk", 50);
        let mixed = RangeStrategy::new("Qq+, Aks", "Aa", "Kk", 50);
        for raw in &["Q♠ Q♥", "A♠ K♠", "7♠ 2♦", "J♠ J♥"] {
            let cards = Cards::from_str(raw).unwrap();
            assert_eq!(upper.open_raise_contains(&cards), lower.open_raise_contains(&cards));
            assert_eq!(upper.open_raise_contains(&cards), mixed.open_raise_contains(&cards));
        }
    }

    // ── open_raise_frequency tests ────────────────────────────────────────────

    #[test]
    fn open_raise_frequency__full_weight() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+", "AA", "KK", 50);
        let qq = Cards::from_str("Q♠ Q♥").unwrap();
        assert_eq!(s.open_raise_frequency(&qq), 1.0);
    }

    #[test]
    fn open_raise_frequency__partial_weight() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+, JJ:0.7", "AA", "KK", 50);
        let jj = Cards::from_str("J♠ J♥").unwrap();
        assert_eq!(s.open_raise_frequency(&jj), 0.7);
    }

    #[test]
    fn open_raise_frequency__not_in_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+", "AA", "KK", 50);
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        assert_eq!(s.open_raise_frequency(&junk), 0.0);
    }

    #[test]
    fn open_raise_frequency__empty_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("", "", "", 50);
        let junk = Cards::from_str("7♠ 2♦").unwrap();
        assert_eq!(s.open_raise_frequency(&junk), 1.0);
    }

    #[test]
    fn open_raise_frequency__zero_weight_is_out_of_range() {
        use crate::cards::Cards;
        use std::str::FromStr;
        let s = RangeStrategy::new("QQ+, JJ:0.0", "AA", "KK", 50);
        let jj = Cards::from_str("J♠ J♥").unwrap();
        assert_eq!(s.open_raise_frequency(&jj), 0.0);
    }

    /// `DEFECT_063`: four cards were "not a two-card hand", so frequency 0.
    #[test]
    fn four_hole_cards_play_as_their_best_two() {
        let strategy = RangeStrategy::new("QQ+, JJ:0.7, AKs:0.5", "", "", 0);
        for (cards, frequency) in [
            ("7♠ Q♠ 2♦ Q♥", 1.0),
            ("J♠ 7♦ J♥ 2♣", 0.7),
            ("J♠ A♦ J♥ K♦", 0.7),
            ("K♦ 9♠ 4♥ A♦", 0.5),
            ("9♠ 7♦ 4♥ 2♣", 0.0),
        ] {
            let hole_cards = Cards::from_str(cards).unwrap();
            assert_eq!(frequency, strategy.open_raise_frequency(&hole_cards), "{cards}");
            assert_eq!(frequency > 0.0, strategy.open_raise_contains(&hole_cards), "{cards}");
        }
    }

    #[test]
    fn fewer_than_two_hole_cards_never_open() {
        let strategy = RangeStrategy::new("QQ+", "", "", 0);
        for hole_cards in [Cards::default(), Cards::from_str("A♠").unwrap()] {
            assert_eq!(0.0, strategy.open_raise_frequency(&hole_cards));
            assert!(!strategy.open_raise_contains(&hole_cards));
        }
    }

    #[test]
    fn the_highest_frequency_wins_when_two_entries_cover_a_hand() {
        let aces = Cards::from_str("A♠ A♥").unwrap();
        // The range is a map with a random order: once is not proof.
        for _ in 0..50 {
            for range in ["AA:0.3, QQ+", "QQ+, AA:0.3"] {
                assert_eq!(1.0, RangeStrategy::new(range, "", "", 0).open_raise_frequency(&aces));
            }
        }
    }
}
