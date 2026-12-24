# Defect: a draw counts as zero EV

**File:** `docs/defects/DEFECT_057_a_draw_counts_as_zero_ev.md`  
**Date:** 2026-12-24  
**Severity:** Medium — a call that makes money could be shown as a fold, and the reverse  
**Status:** Fixed in `0.26.1`  
**Introduced in:** `54ff45b3` (2026-03-31)  
**Fixed in:** `0.26.1` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-24

---

## Summary

`Ev` gave a draw no value. A draw splits the pot, so it pays half of
`pot - call`. With 300 in the pot and 100 to call, a hand that always draws
wins 100 chips. `Ev` said 0, and `is_positive()` said `false`.

---

## Root Cause

The module treated a draw as "call returned, pot unchanged". That is true only
when the pot equals the call. The test `test_ev_draws_do_not_affect_decision`
used 100 and 100, so it passed and pinned the mistake.

`PotOdds::is_profitable` had the right arithmetic. Its docs told the caller to
pass `win_percentage`, which leaves the draws out.

---

## Fix

The numerator is now `wins × pot - losses × call + draws × (pot - call) / 2`.
The sum is kept in half chips (`i128`), so `is_positive()` and `as_chips()` are
exact. `numerator()` still returns whole chips and rounds toward zero.

The split is between two players, as `WinLoseDraw` is. The `PotOdds` docs now
say that equity is wins plus half of the draws.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `a_draw_wins_half_of_what_was_in_the_pot` | the value of a draw, above and below zero |
| `draws_can_turn_a_fold_into_a_call` | the decision changes |
| `half_a_chip_still_counts` | an odd pot is not rounded away |
| `a_draw_is_worth_nothing_when_the_pot_equals_the_call` | replaces the old test, with the same pot and call |

---

## Prevention

Do not test a formula only where one of its terms is zero.

---

## Affected Code

| File | Change |
|------|--------|
| `src/analysis/ev.rs` | `half_chips`, used by all three results |
| `src/analysis/pot_odds.rs` | docs only |
