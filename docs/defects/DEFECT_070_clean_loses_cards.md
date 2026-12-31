# Defect: `clean` loses cards on three types

**File:** `docs/defects/DEFECT_070_clean_loses_cards.md`  
**Date:** 2026-12-30  
**Severity:** Low — nothing in pkcore called it on these types  
**Status:** Fixed in `0.28.0`  
**Fixed in:** `0.28.0` (not yet committed)  
**Found by:** the work on D-15 in [`GOALS.md`](../epics/GOALS.md); the `Bard` part was in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)

---

## Summary

`Pile::clean` strips the frequency bits and keeps the cards. On three types it
gave other cards back:

- `Bard::clean` deleted the 23 highest cards.
- `StartingHands::clean` gave an empty collection.
- `BoxedCards::clean` gave blanks.

---

## Root Cause

`Bard` used the mask of a `Card`, but a `Bard` has one bit for each card and no
frequency bits. The other two built a new, empty value.

The test `pile__clean` in `src/bard.rs` expected the wrong answer, so it did not
find the fault.

---

## Fix

`Bard::clean` gives the same `Bard` back. The other two clean each card.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `every_pile_gives_a_card_by_its_place_and_can_be_cleaned` | 14 types keep each card and lose its mark |
| `pile__clean` (`src/bard.rs`, changed) | a `Bard`, and a full deck, stay the same |

---

## Prevention

One test now checks every type that can hold a marked card in the same way.
`cargo run --example pile` shows all 16 types.
