# Defect: recorded hands lose positions when a chair is empty

**File:** `docs/defects/DEFECT_066_recorded_hands_lose_positions.md`  
**Date:** 2026-12-27  
**Severity:** Medium — player stats by position are wrong; play is not affected  
**Status:** Fixed in `0.27.1`  
**Fixed in:** `0.27.1` (not yet committed)  
**Found by:** reading the source while fixing [`DEFECT_065`](DEFECT_065_dead_small_blind_shifts_positions.md); proved by four failing tests on 2026-12-27

---

## Summary

With the button on an empty chair, no player in a recorded hand had a position.
With an empty small-blind chair, the positions moved by one.
`StatsRegistry::ingest_hand` and `HandCollection::hands_by_position` both had
the fault.

---

## Root Cause

Both had their own copy of the seat math, and both looked only at the occupied
seats. [`DEFECT_062`](DEFECT_062_dead_button_hides_every_position.md) and
`DEFECT_065` fixed the same math in `TableSnapshot` only.

---

## Fix

`HandHistory::positions` now does the seat math for both callers, with the rules
of `TableSnapshot::from_table`. The engine records a dead small blind as a post
of 0 by the empty chair, so a post by a seat with no player marks it.

A record from another program that leaves out that post still has the shift: the
record does not show that the small blind was dead.

A hand with no recorded button now has no positions. `ingest_hand` used seat 0.

There are no charts for 7, 8 or 10 seats, so six, seven or nine players with a
dead small blind have no position, as in `DEFECT_065`.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `hands_by_position_with_a_dead_button` | button on an empty chair, also past the last player |
| `hands_by_position_with_a_dead_small_blind` | five players use the six-handed positions; nobody has `SB` |
| `ingest_hand_with_a_dead_button_keeps_the_positions` | the counts by position |
| `ingest_hand_with_a_dead_small_blind_does_not_shift_the_positions` | the counts by position |
| `ingest_hand_without_a_button_has_no_positions` | no guess at seat 0 |

---

## Prevention

One function does the seat math for recorded hands. `TableSnapshot` still has
its own copy for live tables: change both together.

---

## Affected Code

| File | Change |
|------|--------|
| `src/hand_history.rs` | new `positions` and `is_small_blind_dead`; `hand_has_position` uses them |
| `src/analysis/player_stats.rs` | `ingest_hand` uses `positions` |
