# Defect: `Streets::from_event_log` joins two hands

**File:** `docs/defects/DEFECT_079_streets_join_hands.md`  
**Date:** 2027-01-01  
**Severity:** Low — `pkdealer` and `bowery` cut the log to one hand first  
**Status:** Fixed in `0.30.0`  
**Fixed in:** `0.30.0` (not yet committed)  
**Found by:** [RCA_078](RCA_078_pluribus_export_joins_hands.md), by a run

---

## Summary

Given the full log of a table, `Streets::from_event_log` put the actions of every
hand into one hand. Two hands of 8 preflop actions gave one hand of 16. There was
no error.

---

## Root Cause

The same as [DEFECT_078](DEFECT_078_pluribus_export_joins_hands.md):
`Table::event_log` holds every hand, and the reader did not split it.

---

## Fix

`TableAction::latest_hand`, inside the crate, gives the part of a log that belongs
to the latest hand. `Streets` and the Pluribus export both use it. An ante also
starts a hand, because antes come before the blinds.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `streets_from_event_log__two_hands_give_the_latest` | two and three hands, with and without `NewHand` |
| `streets_from_event_log__an_ante_opens_the_latest_hand` | the antes of the latest hand are kept |
| `latest_hand__starts_at_the_last_opening` | each way that a hand can start |
| `latest_hand__aborted_or_empty_has_no_events` | an aborted hand, and an empty log |

---

## Prevention

Code that needs one hand calls `TableAction::latest_hand`. The doc comment on
`Table::event_log` now says that it holds every hand.
