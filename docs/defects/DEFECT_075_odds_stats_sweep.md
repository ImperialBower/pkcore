# Defect: ten faults in odds, stats and stores

**File:** `docs/defects/DEFECT_075_odds_stats_sweep.md`  
**Date:** 2026-12-31  
**Severity:** High — fault 1 gives wrong odds with no error  
**Status:** Fixed in `0.28.4`  
**Fixed in:** `0.28.4` (`e8117676`; PFR in `3a018691`)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md);
faults 4 and 5 were found while fixing 3  
**Root cause analysis:** [RCA_075](RCA_075_odds_stats_sweep.md)

---

## The faults

| # | Fault | Where | Test |
|---|---|---|---|
| 1 | With two or more range seats, or a random seat before a range seat, sampled odds were wrong. `AA,QQ` against `AA` gave 48% ties. The right answer is 14% | `EquityEngine`, `sample_once` | `range_seats_are_uniform_over_the_deals_that_fit`, `a_random_seat_gives_the_same_odds_before_or_after_a_range_seat` |
| 2 | A preflop all-in over the bet was not a raise, so it did not count for PFR, 3-bet, 4-bet or c-bet | `player_stats.rs` | `preflop_all_in_over_the_bet_is_a_raise` |
| 3 | A second raise after a check counted as a second check-raise. An all-in check-raise did not count | `player_stats.rs` | `check_raise_counts_once_and_counts_an_all_in` |
| 4 | An opener who 4-bet had no 4-bet chance on record, so the count could be more than the chances. The same for a limp and a re-raise. A 5-bet counted as a 4-bet | `player_stats.rs` | `four_bet_count_is_never_more_than_its_chances` |
| 5 | An opener who 4-bet, then folded to a 5-bet, counted as "folded to a 3-bet" | `player_stats.rs` | the same test |
| 6 | The big blind who won with no action had a PFR chance on record | `player_stats.rs` | `pfr_opportunity_needs_an_action` |
| 7 | A cut-off `bcm.zst` loaded as a smaller map | `SevenFiveBCM::load_rank_map` | `load_rank_map__cut_off_file_is_err` |
| 8 | `SevenFiveBCM::insert` failed when the record was there | `binary_card_map.rs` | `insert__twice_is_not_an_error` |
| 9 | A database with no table was valid, and `read_db` gave an empty list | `hup.rs` | `a_database_with_no_table_is_not_valid` |
| 10 | A damaged Pluribus line parsed as a different hand. A file that cannot be read gave no hands | `nubibus.rs` | `from_str__damaged_line_is_an_error`, `read_in_log__missing_file_is_an_error` |

## Root cause of fault 1

The seats were dealt in order. When a later seat got a card that was gone, only that
seat picked again. So a first hand that blocks the second was as likely as one that
does not. It must be less likely, because fewer deals have it.

## Fix

- **1:** a clash throws away the whole deal. Random seats are dealt last, because
  every set of range hands leaves them the same number of deals. Seeded results
  change for these requests. Requests with one range seat and no random seat before
  it do not change.
- **2 to 6:** the stats follow the bet to match, so an all-in for less is a call. A
  chance to 3-bet or 4-bet is one action that faces that bet, once per hand.
- **7 to 10:** the error is reported. `db_count` still gives `(0, 0)` and
  `select_all` an empty list, because they cannot return an error.
- The `regex` dependency is gone. `split_once` does its one job.

**PFR counts every preflop raise**, once per hand: an open, a 3-bet or a later
raise. Before, only the open counted. The owner chose this on 2026-12-31, and most
trackers do the same. Test: `pfr_counts_any_preflop_raise_once_per_hand`.

Saved stats keep their old counts. Only new hands use the new rules.

## Not a defect

`PlayerWins::case_evals_flop` cannot drop a seat. That needs a runout with fewer
than two cards, and it asks for two.

## Not fixed here

- **Three `/deconstruct` vector files** are out of date.
- `CaseEvals::from_holdem_at_*` drops a runout that gives an error.
