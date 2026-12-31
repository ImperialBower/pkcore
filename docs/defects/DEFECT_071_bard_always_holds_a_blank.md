# Defect: a `Bard` always holds a blank card

**File:** `docs/defects/DEFECT_071_bard_always_holds_a_blank.md`  
**Date:** 2026-12-30  
**Severity:** Low — nothing in pkcore asked a `Bard` this  
**Status:** Fixed in `0.28.1`  
**Fixed in:** `0.28.1` (not yet committed)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)

---

## Summary

On every `Bard`, `contains(&Card::BLANK)` and `contains_blank()` were true, and
`is_dealt()` was false.

---

## Root Cause

`contains` turned the card into a `Bard` and checked `(self & card) == card`. A
blank card, or a card with frequency bits, turns into `0`. `self & 0 == 0` is
always true.

---

## Fix

`contains` now checks that `self & card` is not `0`. One card is one bit, so the
answer for each of the 52 cards is the same as before.

An empty `Bard` holds no blank card, so `is_dealt()` is true for it. `Cards` does
the same.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `pile__contains_no_blank` | no `Bard` holds a blank card, from empty to full |
| `pile__is_dealt` | a `Bard` and its `Cards` give the same answer |
| `pile__contains_agrees_with_to_vec` | `contains` matches `to_vec`, also for a blank and a marked card |

---

## Prevention

`Bard` has its own `contains`, for speed. A test now checks it against `to_vec`,
which is what the default `contains` uses.
