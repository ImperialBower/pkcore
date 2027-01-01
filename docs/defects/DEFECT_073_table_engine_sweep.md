# Defect: sixteen small faults in the table engine

**File:** `docs/defects/DEFECT_073_table_engine_sweep.md`  
**Date:** 2026-12-31  
**Severity:** Medium — two of them stop a hand from starting  
**Status:** Fixed in `0.28.4`  
**Fixed in:** `0.28.4` (1 to 13 in `97f11099`; 14 to 16 not yet committed)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md);
the bring-in fault, two Razz faults and the pair fault were found while checking the others  
**Root cause analysis:** [RCA_073](RCA_073_table_engine_sweep.md)

---

## Summary

One pass over the open `src/casino/` items in the debt list. Each fault has a test
that failed before its fix.

| # | What was wrong | Where | Test |
|---|---|---|---|
| 1 | If an ante took the last chip of a blind, the hand could not start. In a `PokerSession` it failed the same way each time | `act_forced_bets` | `act_forced_bets__ante_takes_the_last_chip_of_a_blind`, `act_forced_bets__hand_with_a_felted_blind_plays_to_the_end` |
| 2 | The same for the bring-in in Stud and Razz | `act_bring_in` | `act_bring_in__seat_felted_by_the_ante_posts_nothing` |
| 3 | A Limit Hold'em table from `from_seats` had bet sizes of 0, so a raise of nothing was legal | `from_seats_with_id` | `act_raise__limit_table_from_seats_has_real_bet_sizes` |
| 4 | In eight-handed Razz with a shared 7th-street card, the result named an empty hand. That hand also places the odd chip | `build_eval_for_seat_razz` | `build_eval_for_seat__razz_counts_the_community_card` |
| 5 | A folded seat could say `Ready`, and was then in the hand again | `Dealer::do_ready` | `act_ready__folded_seat_waits_for_the_next_hand` |
| 6 | `Dealer` started a Stud or Razz hand, then dealt it a flop | `Dealer::start_hand` | `start_hand__stud_table_is_refused` |
| 7 | At the raise cap, `act_all_in` returned the chips added, not the chips committed | `act_all_in` | `act_all_in__capped_call_returns_chips_committed` |
| 8 | A refused `bring_it_in` set the bet to call to 0 | `Table::bring_it_in` | `bring_it_in__refusal_changes_nothing` |
| 9 | A refused deal took a card from the deck and logged it | `deal_card_to_seat_with_visibility` | `deal_card_to_seat__refusal_keeps_the_card_in_the_deck` |
| 10 | An old snapshot could be called corrupt, not old | `Table::restore`, `PokerSession::restore` | `restore_reads_the_version_before_the_rest` |
| 11 | `PlayerState` `Ord` said that different states with one amount are equal | `state.rs` | `ord_agrees_with_eq` |
| 12 | `reset_state_in_hand` made all-in seats owe an action | `seats.rs` | `reset_state_in_hand__keeps_an_all_in_seat` |
| 13 | `next_occupied_seat_after(start, 0)` panicked | `table.rs` | `next_occupied_seat_after__zero_steps_is_the_start` |
| 14 | On 4th street and later, equal boards went to the lowest seat number, not to the first seat left of the button | `best_visible_hand_seat` | `best_visible_hand_seat__tie_goes_left_of_the_button` |
| 15 | In Razz, a suit broke a tie for the bring-in. Razz ignores suits | `third_street_extreme_upcard_seat` | `third_street_extreme_upcard_seat__razz_tie_goes_left_of_the_button` |
| 16 | The side card counted before the pair, so 2-2-A acted before K-K-3 in Stud | `visible_strength` | `best_visible_hand_seat__higher_pair_beats_a_higher_kicker` |

---

## Fix

Most fixes check before they change anything. The ones that made a choice:

- **1 and 2:** a seat with no chips left posts 0. The full blind or bring-in is
  still the bet to call, as for a short blind.
- **3:** the small bet is one big blind and the big bet is two, as in
  `limit_holdem_from_seats`. Stud and Razz have no blinds to take a size from,
  so `from_seats` still gives them 0. Use `stud_hi_from_seats` or
  `razz_from_seats`.
- **5:** the seat does not have to ask again. `start_hand` deals in every seat
  that has chips.
- **14 and 15:** the developer gave the rule on 2026-12-31. Suits count only for
  the Stud bring-in, where the lowest suit pays. All other ties go to the first
  seat left of the button. EPIC-32 and EPIC-33 said suit, and are corrected.
- **11:** the betting rules in `state.rs` compare amounts now, so they do the
  same as before.

---

## Not fixed here

- **Stud and Razz replay** still stops at 3rd street. That is a feature.
- **Not proven:** a showdown with a seat whose cards cannot be read, a table with
  more than 16 seats, and `u8` seat numbers that do not fit. No way to reach them
  in play was found.

---

## Prevention

A refused action must change nothing. The tests for 8 and 9 compare the whole table
before and after, as the `DEFECT_051` tests do.
