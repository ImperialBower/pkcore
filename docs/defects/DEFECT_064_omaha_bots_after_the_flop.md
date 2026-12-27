# Defect: Omaha bots have no correct hand value after the flop

**File:** `docs/defects/DEFECT_064_omaha_bots_after_the_flop.md`  
**Date:** 2026-12-26  
**Severity:** High for Omaha — hold'em is not affected  
**Status:** Fixed in `0.26.3`  
**Fixed in:** `0.26.3` (not yet committed)  
**Found by:** reading the source while fixing [`DEFECT_063`](DEFECT_063_omaha_bots_value_every_hand_at_zero.md); proved by a failing test on 2026-12-26

---

## Summary

On the flop, an Omaha bot scored the best five of its seven cards. Four aces in
the hand counted as four aces; the legal hand is one pair. On the turn and
river the bot had no hand value and played by aggression only.

---

## Root Cause

`RuleBasedDecider::proxy_equity` chose an evaluator by the number of cards: 5, 6
or 7. Omaha has 7, 8 or 9. Seven matched the hold'em river evaluator, which does
not know the two-card rule. Eight and nine matched nothing.

---

## Fix

Four hole cards with a board of three or more now go to `omaha_rank`, which
tries each pair of hole cards with each three board cards.

This is still a hand-rank proxy, not Omaha equity. It does not see draws, and it
uses the same scale as hold'em, though Omaha hands are stronger on average.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `a_plo_bot_values_two_hole_cards_and_three_board_cards` | flop, turn and river, each with a better hand that is not legal |

---

## Prevention

Test a bot on every street of every game it has a profile for.

---

## Affected Code

| File | Change |
|------|--------|
| `src/bot/decider.rs` | `omaha_rank`, used by `proxy_equity` |
