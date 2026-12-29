# Defect: an aborted hand makes a player skip the big blind

**File:** `docs/defects/DEFECT_068_aborted_hand_skips_a_big_blind.md`  
**Date:** 2026-12-29  
**Severity:** Low — needs a hand that fails to start, or a call to `abort_hand`  
**Status:** Fixed in `0.27.2`  
**Fixed in:** `0.27.2` (not yet committed)  
**Found by:** the automated review of 2026-12-28 in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test

---

## Summary

After `Dealer::start_hand` failed, or after `abort_hand` and a button move, the
next hand gave the big blind to the player after the one who had just got it
back. That player never posted it.

---

## Root Cause

`button_up` moves on from the last `ForcedBetBigBlind` in the event log. The
aborted hand's entry stays in the log, and nothing checked for `HandAborted`.

---

## Fix

`Table::next_big_blind` replaces `last_big_blind`. If the last hand was aborted,
its big blind is still owed by the same seat. Button moves made for that hand do
not count. If the button already gives that big blind, it stays where it is.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `button_up_after_an_aborted_hand_does_not_skip_the_big_blind` | two aborted hands in a row, then normal play |
| `button_up_after_a_hand_aborted_with_no_blinds_moves_one_player` | aborted before the blinds |
| `a_failed_start_hand_does_not_skip_a_big_blind` | the same through `Dealer` |

---

## Prevention

Code that reads the event log must decide what an aborted hand means for it.

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/table.rs` | `next_big_blind`, `button_up` |
