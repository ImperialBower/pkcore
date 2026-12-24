# Defect: `EightOrBetter::from` misses most lows

**File:** `docs/defects/DEFECT_058_eight_or_better_misses_most_lows.md`  
**Date:** 2026-12-24  
**Severity:** Medium — wrong name for a low; no pot was paid wrong, because the table does not use this type  
**Status:** Fixed in `0.26.1`  
**Introduced in:** `6ca77f76` (2024-04-02)  
**Fixed in:** `0.26.1` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-24

---

## Summary

`EightOrBetter::from(Five)` named 5 of the 56 possible lows correctly. It
returned `NoLow` for 50 of them, and `High65432` for 7-5-4-3-A.
`is_eight_or_better` was right, so the two disagreed.

---

## Root Cause

The `match` listed six bit patterns by hand and sent the rest to `NoLow`. The
sixth pattern was labelled 6-5-4-3-2 but was the pattern of 7-5-4-3-A.

---

## Fix

The `match` now lists all 56 patterns, on the same bits as the enum values. A
pair leaves fewer than five bits and still gives `NoLow`.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `every_low_has_its_own_value` | all 56 lows: the result equals the bits of the hand |
| `from_five` | six more lows, plus a pair and a nine-high |

---

## Prevention

Test every value when there are only 56. The old test had its missing cases commented out.

---

## Affected Code

| File | Change |
|------|--------|
| `src/analysis/omaha.rs` | the full `match` |
| `docs/deconstruct/vectors/lowball-ranking/eight-or-better.json` | two class names, made again by `decon_dump` |
