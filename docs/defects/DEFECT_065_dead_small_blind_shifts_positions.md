# Defect: a dead small blind shifts every bot position by one

**File:** `docs/defects/DEFECT_065_dead_small_blind_shifts_positions.md`  
**Date:** 2026-12-26  
**Severity:** Medium — bots use the wrong chart for the whole hand  
**Status:** Fixed in `0.26.3`  
**Fixed in:** `0.26.3` (not yet committed)  
**Found by:** reading the source while fixing [`DEFECT_062`](DEFECT_062_dead_button_hides_every_position.md); proved by a failing test on 2026-12-26

---

## Summary

With an empty small-blind chair, the first player after the button was named
small blind but posted the big blind. Each player up to the button had the
position of the player before them. `RangeModel` gave villains the same wrong
positions.

---

## Root Cause

`TableSnapshot` gave `Position::from_seat` only the occupied seats. A dead small
blind has no player, so its place was lost.

---

## Fix

When `Table::is_small_blind_dead` is true, `TableSnapshot::seat_count` counts the
empty chair, and the seats after the button move up by one. Nobody has the `SB`
position. Five players and a dead small blind use the six-handed charts.

There are no charts for 7, 8 or 10 seats. Six, seven or nine players with a dead
small blind therefore have no position, and play their flat strategy.

Not changed: `StatsRegistry::ingest_hand` and `HandCollection` work out positions
from recorded hands on their own, and still have this fault. See
[`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md).

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `a_dead_small_blind_does_not_shift_the_positions` | with a wrap past seat 0, and with a dead button too |
| `heads_up_has_no_dead_small_blind` | no change with two players |
| `a_dead_small_blind_does_not_shift_the_villains` | the villain ranges |

---

## Prevention

Test seat code with an empty chair in each blind position.

---

## Affected Code

| File | Change |
|------|--------|
| `src/bot/table_snapshot.rs` | `seat_count` and `logical_seat` in `from_table`; `logical_index`, `position_of` |
| `src/bot/range_model.rs` | `villain_range` uses `position_of` |
