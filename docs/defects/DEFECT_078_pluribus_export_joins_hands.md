# Defect: the Pluribus export joins all the hands of a table

**File:** `docs/defects/DEFECT_078_pluribus_export_joins_hands.md`  
**Date:** 2027-01-01  
**Severity:** Medium — wrong or no export for a live table; replayed logs were right  
**Status:** Fixed in `0.30.0`  
**Fixed in:** `0.30.0` (`d3a57569`)  
**Found by:** automated review (2026-12-19), in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)  
**Root cause analysis:** [RCA_078](RCA_078_pluribus_export_joins_hands.md)

---

## Summary

`Pluribus::try_from(&Table)` was right only for a table rebuilt from a Pluribus
log: one hand, button on the last seat, 10,000 chips each. A live table broke it
in four ways:

1. After a second hand, it gave `TooManyCards`.
2. With the button on another seat, the names, cards and winnings were in the
   wrong order.
3. Winnings counted all the hands, not the latest one.
4. An aborted hand was exported as a real one.

---

## Root Cause

`Harvest::from(&Table)` read the full event log and skipped `NewHand`,
`ResetTable` and `HandAborted`. `try_from` listed players from seat 0, but the
format puts the small blind first. It took winnings as the stack less
`STARTING_STACK`.

---

## Fix

- `NewHand` and `HandAborted` start an empty hand. After `ResetTable`, so does the
  first blind or dealt card, because `SimTable` and a bare `Table` log no
  `NewHand`.
- Players are listed from the seat that posted the small blind.
- Winnings are the chips won less the chips put in, both from the log.

A table with no small blind in its latest hand still lists from seat 0. A hand
in which a seat got no cards is an error (`NotEnoughCards`).

---

## Tests Added

All in `src/analysis/nubibus.rs`.

| Test name | What it verifies |
|-----------|-----------------|
| `export__first_player_is_the_small_blind` | order and winnings with the button on seat 0 |
| `export__second_hand_holds_nothing_of_the_first` | actions, cards, board and winnings of hand two, and that the line replays |
| `export__second_hand_without_a_new_hand_marker` | the split works with no `NewHand` in the log |
| `export__winnings_match_the_stacks_hand_after_hand` | winnings match the stacks over many hands, with all-ins |
| `export__an_aborted_hand_is_an_error` | an aborted hand is not exported |
| `export__the_hand_after_an_aborted_hand` | the hand after it is right |

The 10,000-hand corpus test (`pluribus__corpus_replays_and_re_exports`) still
passes, so the new way to count winnings agrees with the real logs.

---

## Prevention

Every older export test used a table that came from a log, so none could see
these faults. The new tests play live hands with `PokerSession`.
