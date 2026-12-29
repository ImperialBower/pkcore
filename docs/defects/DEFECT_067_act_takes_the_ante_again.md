# Defect: `Table::act` takes the ante again in Stud and Razz

**File:** `docs/defects/DEFECT_067_act_takes_the_ante_again.md`  
**Date:** 2026-12-29  
**Severity:** Medium — wrong stacks and pot for code that drives Stud or Razz with `Table::act`; `PokerSession` has its own path  
**Status:** Fixed in `0.27.2`  
**Fixed in:** `0.27.2` (not yet committed)  
**Found by:** the automated review of 2026-12-28 in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test

---

## Summary

Each call to `Table::act` in one Stud or Razz hand took every ante again. With
three players and an ante of 10, three calls gave pots of 30, 60 and 90.

---

## Root Cause

`act` posts the forced bets if `have_posted_blinds` is false. That method looked
only for a small blind. Stud and Razz have none, so it was always false.

---

## Fix

For Stud and Razz, `have_posted_blinds` looks for an ante in this hand. Hold'em
and Omaha still look for the small blind.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `act_takes_the_ante_once_in_stud_and_razz` | three calls, one ante; the next hand has its own |

---

## Prevention

A check for "is this hand started" must name the event that each game family logs.

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/table.rs` | `have_posted_blinds` |
