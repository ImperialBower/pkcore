# Defect: turn odds ignore the turn card

**File:** `docs/defects/DEFECT_059_turn_odds_ignore_the_turn_card.md`  
**Date:** 2026-12-24  
**Severity:** High — the wrong equity, with no error  
**Status:** Fixed in `0.26.1`  
**Introduced in:** `793aca4f` (2025-09-01)  
**Fixed in:** `0.26.1` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-24

---

## Summary

`Versus::combined_odds_at_turn` removed the turn card from the villain range,
but then scored the hands from the flop. The hero got flop odds. `RangeEquity`
had the same wrong answer on a turn board.

---

## Root Cause

The flop and the turn shared `combined_odds_from_games`, which always used
`FlopEval`.

---

## Fix

The turn now uses `TurnEval`, which goes over the 44 rivers left. A board with
no turn card gives zero outcomes. Before, it gave flop odds.

Not changed: both street methods still skip a game that has an error, for
example a hero card that is on the board. To return the error would break the
public API. It stays in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md).

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `turn_odds_count_only_the_river` | equals the sum of `combined_odds_at_river` over every river |
| `turn_odds_need_a_turn_card` | no turn card, no outcomes |

---

## Prevention

Check the number of outcomes. 9 villain hands and 44 rivers must give 396.

---

## Affected Code

| File | Change |
|------|--------|
| `src/analysis/gto/vs.rs` | `combined_odds_at_turn` uses `TurnEval`; new doc test |
