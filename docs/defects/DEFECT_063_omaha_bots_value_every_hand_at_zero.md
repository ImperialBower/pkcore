# Defect: Omaha bots value every starting hand at zero

**File:** `docs/defects/DEFECT_063_omaha_bots_value_every_hand_at_zero.md`  
**Date:** 2026-12-26  
**Severity:** High for Omaha — the bots treated aces as the worst hand; hold'em is not affected  
**Status:** Fixed in `0.26.2`  
**Introduced in:** `b44ed88c` (2026-05-15)  
**Fixed in:** `0.26.2` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-26

---

## Summary

A bot on an Omaha table saw every four-card starting hand as frequency 0, the
same as a hand outside its range. The `BotProfile::for_plo` docs said that the
lookup used the top two of the four cards.

---

## Root Cause

`open_raise_frequency` and `open_raise_contains` turned the hole cards into a
`Two`. With four cards that fails, and the failure meant "not in range". No test
used an Omaha table.

---

## Fix

Both now look at every pair in the hole cards. The best pair sets the
frequency. A hold'em hand has one pair, so its answer is the same.

One hold'em case changes. When two entries cover a hand (`AA:0.3, QQ+`), the
highest frequency now wins. Before, the answer was random, because
`WeightedCombos` is a `HashMap`.

This is the documented stopgap, not Omaha strategy. Six chances per hand make
these bots open too many hands. After the flop they still have no correct Omaha
hand value: see [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md).

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `four_hole_cards_play_as_their_best_two` | the best pair wins, in any order; junk is still 0 |
| `a_plo_bot_values_aces_before_the_flop` | a `for_plo` bot on an Omaha table |
| `fewer_than_two_hole_cards_never_open` | no cards, no open |
| `the_highest_frequency_wins_when_two_entries_cover_a_hand` | the same answer every time, in either order |

---

## Prevention

Test a bot on every game it has a profile for.

---

## Affected Code

| File | Change |
|------|--------|
| `src/bot/range_strategy.rs` | `pairs_of`, used by both lookups |
| `src/bot/profile.rs` | docs only |
