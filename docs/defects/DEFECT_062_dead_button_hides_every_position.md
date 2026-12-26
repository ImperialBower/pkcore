# Defect: a dead button hides every bot position

**File:** `docs/defects/DEFECT_062_dead_button_hides_every_position.md`  
**Date:** 2026-12-26  
**Severity:** Medium — bots play their flat strategy for the whole hand  
**Status:** Fixed in `0.26.2`  
**Introduced in:** `42834fec` (2026-04-23)  
**Fixed in:** `0.26.2` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-26

---

## Summary

When the button was on an empty chair, `TableSnapshot::position()` was `None`
for every seat. Bots with position charts then played one flat range from every
seat, and `RangeModel` had no position for a villain.

---

## Root Cause

The snapshot looked for the button in the list of occupied seats. An empty
chair is not in that list. Since DEFECT_044 the button lands on empty chairs, as
TDA 2024 Rule 32 asks.

---

## Fix

The player before the empty chair acts last after the flop, so that player now
has the button position. The next two are the small and big blind.

Not changed: with a dead *small blind*, the first player after the button is
still named small blind, though that player posts the big blind. It is in
[`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md).

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `a_dead_button_gives_the_button_position_to_the_player_before_it` | four players, with and without a wrap past seat 0 |
| `a_live_button_keeps_its_position` | no change when the button has a player |

---

## Prevention

Test seat code with empty chairs.

---

## Affected Code

| File | Change |
|------|--------|
| `src/bot/table_snapshot.rs` | `dealer_button` in `from_table` |
