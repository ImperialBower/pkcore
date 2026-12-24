use crate::analysis::eval::Eval;
use crate::analysis::gto::combos::Combos;
use crate::analysis::gto::odds::WinLoseDraw;
use crate::analysis::gto::twos::Twos;
use crate::arrays::seven::Seven;
use crate::arrays::two::Two;
use crate::bard::Bard;
use crate::play::board::Board;
use crate::play::game::Game;
use crate::play::hole_cards::HoleCards;
use crate::play::stages::flop_eval::FlopEval;
use crate::play::stages::turn_eval::TurnEval;
use crate::{GTO, PKError, Pile, SOK};
#[cfg(any(feature = "hup-charts", all(feature = "store", not(target_arch = "wasm32"))))]
use std::collections::HashMap;

use crate::analysis::store::db::hup::HUPResult;
#[cfg(all(feature = "store", not(target_arch = "wasm32")))]
use rusqlite::Connection;
use std::fmt::Display;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Versus {
    pub hero: Two,
    pub villain: Combos,
    pub board: Board,
}

impl Versus {
    #[must_use]
    pub fn new(hero: Two, villain: Combos) -> Self {
        Versus {
            hero,
            villain,
            board: Board::default(),
        }
    }

    #[must_use]
    pub fn new_with_board(hero: Two, villain: Combos, board: Board) -> Self {
        Versus { hero, villain, board }
    }

    #[must_use]
    pub fn combined_odds_at_deal(hups: &[&HUPResult]) -> WinLoseDraw {
        hups.iter().fold(WinLoseDraw::default(), |acc, hup| acc + hup.odds)
    }

    #[must_use]
    pub fn combined_odds_at_flop(&self) -> WinLoseDraw {
        Versus::combined_odds_from_games(&self.games_at_flop())
    }

    /// Hero against every villain hand left, over the rivers still to come.
    ///
    /// All zeros if the board has no turn card, or if the hero holds a card
    /// that is on the board.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::vs::Versus;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let aces = Combos::from_str("AA").unwrap();
    /// let board = Board::from_str("2♣ 7♦ 9♥ Q♣").unwrap();
    /// let odds = Versus::new_with_board(Two::HAND_KS_KH, aces, board).combined_odds_at_turn();
    ///
    /// // Six pairs of aces, 44 rivers each. Two kings are left to save the hero.
    /// assert_eq!((odds.total(), odds.wins), (6 * 44, 6 * 2));
    /// ```
    #[must_use]
    pub fn combined_odds_at_turn(&self) -> WinLoseDraw {
        self.games_at_turn()
            .iter()
            .filter_map(|game| TurnEval::try_from(game).ok())
            .fold(WinLoseDraw::default(), |acc, turn| {
                let (wins, draws) = turn.results.wins_and_ties(0);
                let (losses, _) = turn.results.wins_and_ties(1);
                acc + WinLoseDraw {
                    wins: wins as u64,
                    losses: losses as u64,
                    draws: draws as u64,
                }
            })
    }

    /// Originally was:
    /// ```txt
    /// games
    ///     .iter()
    ///     .map(|game| FlopEval::try_from(game.clone()).unwrap())
    ///     .fold(WinLoseDraw::default(), |acc, fe| acc + WinLoseDraw::from(fe))
    /// ```
    ///
    /// This was an educational refactoring on how to avoid unwraps.
    fn combined_odds_from_games(games: &[Game]) -> WinLoseDraw {
        games
            .iter()
            .filter_map(|game| FlopEval::try_from(game.clone()).ok())
            .fold(WinLoseDraw::default(), |acc, fe| acc + WinLoseDraw::from(fe))
    }

    #[must_use]
    pub fn games_at_flop(&self) -> Vec<Game> {
        self.games_from_twos(&self.remaining_at_flop())
    }

    #[must_use]
    pub fn games_at_turn(&self) -> Vec<Game> {
        self.games_from_twos(&self.remaining_at_turn())
    }

    fn games_from_twos(&self, twos: &Twos) -> Vec<Game> {
        let mut games = Vec::new();

        for two in &twos.to_vec() {
            let game = Game::new(HoleCards::from(vec![self.hero, *two]), self.board);
            games.push(game);
        }

        games
    }

    #[must_use]
    pub fn has_board(&self) -> bool {
        self.board.salright()
    }

    #[must_use]
    pub fn hero(&self) -> &Two {
        &self.hero
    }

    /// Look up heads-up preflop odds for all villain hands from the embedded binary cache.
    ///
    /// # Errors
    ///
    /// Returns `PKError::SqlError` if any matchup is missing from the embedded cache.
    /// A missing entry indicates a corrupt or incomplete cache, so the entire operation fails
    /// rather than returning a partial result that would silently produce wrong equity calculations.
    // `docs/audits/KERNEL_PURITY_AUDIT.md` §3 (hup-charts caveat), fix 2: reads the embedded chart.
    #[cfg(feature = "hup-charts")]
    pub fn hups_at_deal(&self) -> Result<HashMap<Two, HUPResult>, PKError> {
        let mut hm: HashMap<Two, HUPResult> = HashMap::new();

        for two in &self.explode().to_vec() {
            let hup = HUPResult::lookup(&self.hero, two)?;
            hm.insert(*two, self.hup_flip(hup));
        }

        Ok(hm)
    }

    /// Look up heads-up preflop odds for all villain hands directly from a `SQLite` connection.
    ///
    /// # Errors
    ///
    /// Returns `PKError::SqlError` if any matchup is missing from the database.
    /// A missing entry indicates a corrupt or incomplete database, so the entire operation fails
    /// rather than returning a partial result that would silently produce wrong equity calculations.
    #[cfg(all(feature = "store", not(target_arch = "wasm32")))]
    pub fn hups_at_deal_from_db(&self, conn: &Connection) -> Result<HashMap<Two, HUPResult>, PKError> {
        let mut hm: HashMap<Two, HUPResult> = HashMap::new();

        for two in &self.explode().to_vec() {
            let hup = HUPResult::from_db(conn, &self.hero, two)?;
            hm.insert(*two, self.hup_flip(hup));
        }

        Ok(hm)
    }

    #[must_use]
    pub fn hup_flip(&self, hup: HUPResult) -> HUPResult {
        if Bard::from(self.hero) == hup.higher {
            hup
        } else {
            hup.flip_mode()
        }
    }

    #[must_use]
    pub fn villain(&self) -> &Combos {
        &self.villain
    }

    /// The remaining `Twos` that the villain can have, excluding the hero's cards.
    #[must_use]
    pub fn remaining(&self) -> Twos {
        Twos::from(&self.villain)
            .filter_on_not_card(self.hero.first())
            .filter_on_not_card(self.hero.second())
    }

    #[must_use]
    pub fn remaining_at_flop(&self) -> Twos {
        self.remaining()
            .filter_on_not_card(self.board.flop.first())
            .filter_on_not_card(self.board.flop.second())
            .filter_on_not_card(self.board.flop.third())
    }

    #[must_use]
    pub fn remaining_at_turn(&self) -> Twos {
        self.remaining_at_flop().filter_on_not_card(self.board.turn)
    }

    /// The remaining villain hands after removing all five board cards.
    ///
    /// Requires a complete board (flop + turn + river). If the river is not dealt,
    /// the result will still include hands containing the river card.
    #[must_use]
    pub fn remaining_at_river(&self) -> Twos {
        self.remaining_at_turn().filter_on_not_card(self.board.river)
    }

    /// Computes hero vs. villain equity on a complete board (all five cards dealt).
    ///
    /// For each remaining villain hand, the hero's 7-card hand and the villain's 7-card
    /// hand are ranked against the full board. The result is a [`WinLoseDraw`] aggregated
    /// across all villain combos.
    ///
    /// # Errors
    ///
    /// Returns [`PKError::NotDealt`] if the board is not complete (flop + turn + river).
    pub fn combined_odds_at_river(&self) -> Result<WinLoseDraw, PKError> {
        if !self.board.flop.is_dealt() || !self.board.turn.is_dealt() || !self.board.river.is_dealt() {
            return Err(PKError::NotDealt);
        }

        let hero_rank = Eval::from(Seven::from_case_and_board(&self.hero, &self.board));

        let result = self
            .remaining_at_river()
            .to_vec()
            .iter()
            .fold(WinLoseDraw::default(), |acc, villain| {
                let villain_rank = Eval::from(Seven::from_case_and_board(villain, &self.board));
                match hero_rank.cmp(&villain_rank) {
                    std::cmp::Ordering::Greater => {
                        acc + WinLoseDraw {
                            wins: 1,
                            losses: 0,
                            draws: 0,
                        }
                    }
                    std::cmp::Ordering::Less => {
                        acc + WinLoseDraw {
                            wins: 0,
                            losses: 1,
                            draws: 0,
                        }
                    }
                    std::cmp::Ordering::Equal => {
                        acc + WinLoseDraw {
                            wins: 0,
                            losses: 0,
                            draws: 1,
                        }
                    }
                }
            });

        Ok(result)
    }

    /// All the `Twos` including ones in the hero's hand.
    #[must_use]
    pub fn twos(&self) -> Twos {
        Twos::from(&self.villain)
    }
}

impl Display for Versus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.board.salright() {
            write!(
                f,
                "Solver {{ hero: {}, villain: {}, board: {} }}",
                self.hero, self.villain, self.board
            )
        } else {
            write!(f, "Solver {{ hero: {}, villain: {} }}", self.hero, self.villain)
        }
    }
}

impl GTO for Versus {
    fn explode(&self) -> Twos {
        self.remaining()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod arrays__combos__solver_tests {
    use super::*;
    use crate::analysis::gto::combo::Combo;
    use crate::analysis::gto::combo_pairs::ComboPairs;
    use crate::analysis::gto::odds::WinLoseDraw;
    use std::collections::HashMap;
    use std::str::FromStr;

    #[test]
    fn combo_pairs() {
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("66+,AJs+,KQs,AJo+,KQo").unwrap();
        let solver = Versus::new(hero, villain);

        let mut combos_pairs_hashmap: HashMap<Combo, Twos> = HashMap::new();

        // region setup
        combos_pairs_hashmap.insert(
            Combo::COMBO_AA,
            Twos::from(vec![
                Two::HAND_AS_AH,
                Two::HAND_AS_AD,
                Two::HAND_AS_AC,
                Two::HAND_AH_AD,
                Two::HAND_AH_AC,
                Two::HAND_AD_AC,
            ]),
        );

        combos_pairs_hashmap.insert(Combo::COMBO_KK, Twos::from(vec![Two::HAND_KD_KC]));

        combos_pairs_hashmap.insert(
            Combo::COMBO_QQ,
            Twos::from(vec![
                Two::HAND_QS_QH,
                Two::HAND_QS_QD,
                Two::HAND_QS_QC,
                Two::HAND_QH_QD,
                Two::HAND_QH_QC,
                Two::HAND_QD_QC,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_JJ,
            Twos::from(vec![
                Two::HAND_JS_JH,
                Two::HAND_JS_JD,
                Two::HAND_JS_JC,
                Two::HAND_JH_JD,
                Two::HAND_JH_JC,
                Two::HAND_JD_JC,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_TT,
            Twos::from(vec![
                Two::HAND_TS_TH,
                Two::HAND_TS_TD,
                Two::HAND_TS_TC,
                Two::HAND_TH_TD,
                Two::HAND_TH_TC,
                Two::HAND_TD_TC,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_99,
            Twos::from(vec![
                Two::HAND_9S_9H,
                Two::HAND_9S_9D,
                Two::HAND_9S_9C,
                Two::HAND_9H_9D,
                Two::HAND_9H_9C,
                Two::HAND_9D_9C,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_88,
            Twos::from(vec![
                Two::HAND_8S_8H,
                Two::HAND_8S_8D,
                Two::HAND_8S_8C,
                Two::HAND_8H_8D,
                Two::HAND_8H_8C,
                Two::HAND_8D_8C,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_77,
            Twos::from(vec![
                Two::HAND_7S_7H,
                Two::HAND_7S_7D,
                Two::HAND_7S_7C,
                Two::HAND_7H_7D,
                Two::HAND_7H_7C,
                Two::HAND_7D_7C,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_66,
            Twos::from(vec![
                Two::HAND_6S_6H,
                Two::HAND_6S_6D,
                Two::HAND_6S_6C,
                Two::HAND_6H_6D,
                Two::HAND_6H_6C,
                Two::HAND_6D_6C,
            ]),
        );

        combos_pairs_hashmap.insert(Combo::COMBO_AKs, Twos::from(vec![Two::HAND_AD_KD, Two::HAND_AC_KC]));

        combos_pairs_hashmap.insert(
            Combo::COMBO_AKo,
            Twos::from(vec![
                Two::HAND_AS_KD,
                Two::HAND_AS_KC,
                Two::HAND_AH_KD,
                Two::HAND_AH_KC,
                Two::HAND_AD_KC,
                Two::HAND_AC_KD,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_AQs,
            Twos::from(vec![Two::HAND_AS_QS, Two::HAND_AH_QH, Two::HAND_AD_QD, Two::HAND_AC_QC]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_AQo,
            Twos::from(vec![
                Two::HAND_AS_QH,
                Two::HAND_AS_QD,
                Two::HAND_AS_QC,
                Two::HAND_AH_QS,
                Two::HAND_AH_QD,
                Two::HAND_AH_QC,
                Two::HAND_AD_QS,
                Two::HAND_AD_QH,
                Two::HAND_AD_QC,
                Two::HAND_AC_QS,
                Two::HAND_AC_QH,
                Two::HAND_AC_QD,
            ]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_AJs,
            Twos::from(vec![Two::HAND_AS_JS, Two::HAND_AH_JH, Two::HAND_AD_JD, Two::HAND_AC_JC]),
        );

        combos_pairs_hashmap.insert(
            Combo::COMBO_AJo,
            Twos::from(vec![
                Two::HAND_AS_JH,
                Two::HAND_AS_JD,
                Two::HAND_AS_JC,
                Two::HAND_AH_JS,
                Two::HAND_AH_JD,
                Two::HAND_AH_JC,
                Two::HAND_AD_JS,
                Two::HAND_AD_JH,
                Two::HAND_AD_JC,
                Two::HAND_AC_JS,
                Two::HAND_AC_JH,
                Two::HAND_AC_JD,
            ]),
        );

        combos_pairs_hashmap.insert(Combo::COMBO_KQs, Twos::from(vec![Two::HAND_KD_QD, Two::HAND_KC_QC]));

        combos_pairs_hashmap.insert(
            Combo::COMBO_KQo,
            Twos::from(vec![
                Two::HAND_KD_QS,
                Two::HAND_KD_QH,
                Two::HAND_KD_QC,
                Two::HAND_KC_QS,
                Two::HAND_KC_QH,
                Two::HAND_KC_QD,
            ]),
        );
        // endregion

        let expected = ComboPairs::from(combos_pairs_hashmap);
        let actual = solver.combo_pairs();

        assert_eq!(expected, actual);
    }

    #[test]
    fn hup_flip() {
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("KK+").unwrap();
        let solver = Versus::new(hero, villain);

        let hup = HUPResult {
            higher: Bard::from(Two::HAND_AS_AH),
            lower: Bard::from(Two::HAND_KS_KH),
            odds: WinLoseDraw {
                wins: 1_410_336,
                losses: 292_660,
                draws: 9308,
            },
        };

        let flipped_hup = solver.hup_flip(hup);

        assert_eq!(flipped_hup.higher, Bard::from(Two::HAND_KS_KH));
        assert_eq!(flipped_hup.lower, Bard::from(Two::HAND_AS_AH));
        assert_eq!(flipped_hup.odds.draws, 9308);
    }

    // ── Combo blocking audit ─────────────────────────────────────────────────
    //
    // AA expands to exactly 6 combos:
    //   AS_AH, AS_AD, AS_AC, AH_AD, AH_AC, AD_AC
    //
    // Each test removes cards one at a time and verifies the count shrinks
    // correctly, confirming the blocking chain remaining → at_flop → at_turn
    // → at_river works end-to-end.

    #[test]
    fn blocking_remaining_excludes_hero_cards() {
        // Hero holds KS_KH — no overlap with AA, so all 6 AA combos remain.
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("AA").unwrap();
        let solver = Versus::new(hero, villain);

        assert_eq!(6, solver.remaining().len());
    }

    #[test]
    fn blocking_remaining_excludes_hero_cards_with_overlap() {
        // Hero holds AS_AH — both cards appear in AA combos.
        // Any hand containing AS or AH must be removed:
        //   AS_AH (hero's exact hand), AS_AD, AS_AC, AH_AD, AH_AC → 5 removed
        //   AD_AC → 1 remaining
        let hero = Two::HAND_AS_AH;
        let villain = Combos::from_str("AA").unwrap();
        let solver = Versus::new(hero, villain);

        assert_eq!(1, solver.remaining().len());
        assert!(solver.remaining().contains(&Two::HAND_AD_AC));
    }

    #[test]
    fn blocking_remaining_at_flop_excludes_board_cards() {
        // Hero: KS_KH (no overlap with AA).
        // Flop: AS_xx_xx — any villain hand containing AS is removed.
        // AS_AH, AS_AD, AS_AC → 3 removed; AH_AD, AH_AC, AD_AC → 3 remain.
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("AA").unwrap();
        let board = Board::from_str("A♠ 2♣ 3♦ 0 0").unwrap_or_else(|_| {
            use crate::arrays::three::Three;
            use crate::card::Card;
            Board::new(
                Three::from([Card::ACE_SPADES, Card::DEUCE_CLUBS, Card::TREY_DIAMONDS]),
                Card::default(),
                Card::default(),
            )
        });
        let solver = Versus::new_with_board(hero, villain, board);

        let remaining = solver.remaining_at_flop();
        assert_eq!(3, remaining.len());
        assert!(!remaining.contains(&Two::HAND_AS_AH));
        assert!(!remaining.contains(&Two::HAND_AS_AD));
        assert!(!remaining.contains(&Two::HAND_AS_AC));
        assert!(remaining.contains(&Two::HAND_AH_AD));
        assert!(remaining.contains(&Two::HAND_AH_AC));
        assert!(remaining.contains(&Two::HAND_AD_AC));
    }

    #[test]
    fn blocking_remaining_at_turn_excludes_turn_card() {
        // Continuing from the flop scenario: turn is AH.
        // Hands containing AH additionally removed: AH_AD, AH_AC → 2 removed.
        // Only AD_AC remains.
        use crate::arrays::three::Three;
        use crate::card::Card;
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("AA").unwrap();
        let board = Board::new(
            Three::from([Card::ACE_SPADES, Card::DEUCE_CLUBS, Card::TREY_DIAMONDS]),
            Card::ACE_HEARTS,
            Card::default(),
        );
        let solver = Versus::new_with_board(hero, villain, board);

        let remaining = solver.remaining_at_turn();
        assert_eq!(1, remaining.len());
        assert!(remaining.contains(&Two::HAND_AD_AC));
    }

    #[test]
    fn blocking_remaining_at_river_excludes_river_card() {
        // River is AD — removes AD_AC, leaving no villain combos.
        use crate::arrays::three::Three;
        use crate::card::Card;
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("AA").unwrap();
        let board = Board::new(
            Three::from([Card::ACE_SPADES, Card::DEUCE_CLUBS, Card::TREY_DIAMONDS]),
            Card::ACE_HEARTS,
            Card::ACE_DIAMONDS,
        );
        let solver = Versus::new_with_board(hero, villain, board);

        assert_eq!(0, solver.remaining_at_river().len());
    }

    #[test]
    fn blocking_twos_is_unfiltered() {
        // twos() returns the raw villain expansion with no blocking applied —
        // it is intentionally unfiltered and used only for display.
        let hero = Two::HAND_AS_AH;
        let villain = Combos::from_str("AA").unwrap();
        let solver = Versus::new(hero, villain);

        assert_eq!(6, solver.twos().len()); // all 6 AA combos
        assert_eq!(1, solver.remaining().len()); // only AD_AC after blocking
    }

    /// `DEFECT_059`. Kings against aces and queens, checked river by river.
    #[test]
    fn turn_odds_count_only_the_river() {
        let hero = Two::HAND_KS_KH;
        let villain = Combos::from_str("AA,QQ").unwrap();
        let on = |board: &str| Versus::new_with_board(hero, villain.clone(), Board::from_str(board).unwrap());
        let turn = on("2♣ 7♦ 9♥ Q♣").combined_odds_at_turn();

        let known = "K♠ K♥ 2♣ 7♦ 9♥ Q♣";
        let mut by_river = WinLoseDraw::default();
        for river in crate::cards::Cards::deck() {
            if !known.contains(&river.to_string()) {
                by_river = by_river + on(&format!("2♣ 7♦ 9♥ Q♣ {river}")).combined_odds_at_river().unwrap();
            }
        }

        // 6 pairs of aces and 3 of queens, with 44 rivers each.
        assert_eq!(turn.total(), 9 * 44);
        assert_eq!(turn, by_river);
    }

    #[test]
    fn turn_odds_need_a_turn_card() {
        let villain = Combos::from_str("AA").unwrap();
        let versus = Versus::new_with_board(Two::HAND_KS_KH, villain, Board::from_str("2♣ 7♦ 9♥").unwrap());
        assert_eq!(versus.combined_odds_at_turn(), WinLoseDraw::default());
        assert_ne!(versus.combined_odds_at_flop(), WinLoseDraw::default());
    }
}
