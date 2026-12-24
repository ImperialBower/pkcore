# Defect: `Table::act()` posts blinds only in hand one

**File:** `docs/defects/DEFECT_060_act_posts_blinds_only_once.md`  
**Date:** 2026-12-24  
**Severity:** Medium — free hands after the first; no known caller plays more than one hand this way  
**Status:** Fixed in `0.26.1`  
**Introduced in:** `8f2763f4` (2026-02-13)  
**Fixed in:** `0.26.1` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-24

---

## Summary

`Table::act()` runs a table by itself. It posted the blinds in the first hand
and never again. `Dealer`, `PokerSession` and `SimTable` post blinds their own
way and were right.

---

## Root Cause

`have_posted_blinds` looked for a small blind in the whole event log. The log
keeps every hand, so the blind of hand one was always found.

---

## Fix

The search goes back from the end of the log and stops at `NewHand` or
`ResetTable`. `end_hand` and `abort_hand` both log `ResetTable`.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `act_posts_the_blinds_in_every_hand` | three hands, 150 in the pot each, and no second post in one hand |
| `act_posts_the_blinds_after_an_aborted_hand` | the same after `abort_hand` |

---

## Prevention

The event log holds the whole session. A question about this hand must stop where this hand starts.

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/table.rs` | `have_posted_blinds` |
