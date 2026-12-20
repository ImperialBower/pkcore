# Defect: a refused out-of-turn action writes to the event log

**File:** `docs/defects/DEFECT_053_refused_action_writes_the_log.md`  
**Date:** 2026-12-19  
**Severity:** Medium — a refusal changes the table, which breaks the all-or-nothing promise of `apply_action` and can hide a stall in `SimTable`  
**Status:** Fixed in `0.25.0`  
**Introduced in:** `8477e46e` (2026-03-17), when the `act_*` methods first refused an out-of-turn seat. `701afd14` (`DEFECT_051`, `0.21.0`) moved the check into `ensure_can_act` and kept the log line.  
**Fixed in:** `0.25.0`, branch `epic-124_continue` (not yet committed)  
**Found by:** [EPIC-124a](../epics/EPIC-124a_TableAction_Event_Log.md), Finding 1, while sorting the `TableAction` cases no kernel step emits.

---

## Summary

When a seat acted out of turn, `Table` refused the action with
`PKError::TableActionOutOfOrder`, but first it pushed
`TableAction::InvalidPlayerAction` onto `event_log`. So a refused action
changed the table: the log grew by one entry, and `Table`'s `PartialEq`
counts the log. Every other refusal (`RaiseCapReached`,
`InsufficientIncrement`, and the rest) returns before it writes anything.

---

## Symptom

`PokerSession::apply_action(wrong_seat, action)` returned `Err`, and the table
after the call was not equal to the table before it. The new test
`apply_action__out_of_turn_is_refused_and_changes_nothing` failed on its
first action:

```text
assertion `left == right` failed: Fold from an out-of-turn seat changed the table
```

`SimTable::run_street` treats a longer log as progress
(`src/bot/sim.rs:880-892`). Its comment says a rejected action "leaves the
table untouched". A refused out-of-turn action grew the log, so it could read
as progress. With the stronger assertion added below,
`apply_action_does_not_count_a_rejected_action` fails on the old code with
`left: 13`, `right: 14`.

---

## Root Cause

`ensure_can_act`, the turn guard every `act_*` method calls first, logged the
refusal before it returned the error:

```rust
fn ensure_can_act(&mut self, seat_number: u8, attempted: PlayerState) -> Result<(), PKError> {
    let Some(next) = self.try_next_to_act() else {
        return Err(PKError::NoActionPending);
    };
    if seat_number != next {
        let err = TableAction::InvalidPlayerAction(seat_number, attempted);
        self.log(err);
        return Err(PKError::TableActionOutOfOrder(err));
    }
    Ok(())
}
```

`log` is a plain push onto `event_log`. The rule that broke is "a refused
action did not happen, so it changes nothing". The event log records what
happened at the table, and a refusal is not one of those things. The caller
already gets the same facts in the `Err`.

---

## Fix

The guard returns the error and writes nothing. It no longer needs `&mut self`.

```rust
fn ensure_can_act(&self, seat_number: u8, attempted: PlayerState) -> Result<(), PKError> {
    let Some(next) = self.try_next_to_act() else {
        return Err(PKError::NoActionPending);
    };
    if seat_number != next {
        // `DEFECT_053`: a refusal writes nothing, the log included.
        return Err(PKError::TableActionOutOfOrder(TableAction::InvalidPlayerAction(
            seat_number,
            attempted,
        )));
    }
    Ok(())
}
```

The error carries the same `InvalidPlayerAction` value as before, so no
signature changes and the release is not breaking. Every refusal from
`apply_action` is now all-or-nothing, as `SimTable` already assumed.

`InvalidPlayerAction` is now built only inside this error. No step logs it.
[EPIC-124a](../epics/EPIC-124a_TableAction_Event_Log.md) removes the case from
`TableAction` in its breaking release, and `TableActionOutOfOrder` gets its
own fields then (Design 5).

---

## Tests Added

| File | Test name | What it verifies |
|------|-----------|-----------------|
| `src/casino/table/transition.rs` | `apply_action__out_of_turn_is_refused_and_changes_nothing` | each of `Fold`, `Check`, `Call`, `AllIn`, `Bet`, `Raise` from an out-of-turn seat returns `TableActionOutOfOrder` and leaves the whole `Table` equal to the table before |
| `src/bot/sim.rs` | `apply_action_does_not_count_a_rejected_action` (strengthened) | a rejected action no longer grows `event_log`, the signal `run_street` reads as progress |

---

## Coverage Gap

The out-of-turn tests in `src/casino/table.rs` matched only the error type
(`matches!(result, Err(PKError::TableActionOutOfOrder(_)))`). The refusal
tests for the betting rules compare the whole table, which is how those rules
were proven to write nothing; the turn check never got the same test. The
`SimTable` test sent exactly the refused call, but it checked only the action
counter, not the log that `run_street` reads. A test needed to compare the
table, or at least the log, before and after a refusal.

---

## Prevention

- The two tests above. The transition test covers all six `PlayerAction`
  kinds, so a later guard that logs on one path fails it.
- The EPIC-124 3a preconditions in `pkcore.ontology.toml` list, for
  `TR-apply_action`, "Checked in this order; the first that fails is returned
  and nothing changes". This fix makes that comment true for the turn check.
- [EPIC-124a](../epics/EPIC-124a_TableAction_Event_Log.md) Scope: "The log
  records what happened at the table. A rule that was refused did not
  happen."

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/table/actions.rs` | `ensure_can_act` no longer logs; takes `&self` |
| `src/casino/table/transition.rs` | new test |
| `src/bot/sim.rs` | log-length assertion in `apply_action_does_not_count_a_rejected_action` |
