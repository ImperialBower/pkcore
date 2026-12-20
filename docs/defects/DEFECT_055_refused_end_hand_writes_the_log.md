# Defect: a refused `end_hand` writes `EndHand` to the log

**File:** `docs/defects/DEFECT_055_refused_end_hand_writes_the_log.md`  
**Date:** 2026-12-19  
**Severity:** Low — the table's chips and cards are right, but the log says the hand ended while it is still live  
**Status:** Fixed in `0.25.1`  
**Introduced in:** `49f9a6b8` (2026-07-06)  
**Fixed in:** `0.25.1` (not yet committed)  
**Found by:** the `/backlog` automated review of 2026-12-19 ([`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)). Same class as [`DEFECT_053`](DEFECT_053_refused_action_writes_the_log.md).

---

## Summary

`Table::end_hand` logged `TableAction::EndHand` and only then called
`showdown()`, which refuses with `ActionIsntFinished` while the hand is
live. So a refused `end_hand` (or `PokerSession::end_hand`) still wrote
"hand over" to `event_log`, and a later, real `end_hand` wrote a second one.

---

## Symptom

After the blinds and the deal, `table.end_hand()` returns
`Err(ActionIsntFinished)`, and the table is no longer equal to the table
before the call: its log ends in `EndHand`.

---

## Root Cause

```rust
pub fn end_hand(&mut self) -> Result<Winnings, PKError> {
    self.log(TableAction::EndHand);
    let winnings = self.showdown()?;
    // ...
}
```

The log line ran before the check. The rule that broke (EPIC-124a Scope):
the log records what happened at the table, and a refused call did not
happen.

---

## Fix

`end_hand` checks `is_game_over()` first and returns `ActionIsntFinished`
before it writes anything. `EndHand` is still logged before the award
events, so the order of a finished hand's log does not change.

---

## Tests Added

| File | Test name | What it verifies |
|------|-----------|-----------------|
| `src/casino/table.rs` | `end_hand__before_the_hand_is_over_is_refused_and_changes_nothing` | a mid-hand `end_hand` returns `ActionIsntFinished`, leaves the whole `Table` equal to before, and logs no `EndHand` |

---

## Prevention

`DEFECT_053` fixed this class for out-of-turn actions only. Refusal tests
should compare the whole `Table` before and after, as both tests here do.

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/table.rs` | `end_hand` checks before it logs; new test |
