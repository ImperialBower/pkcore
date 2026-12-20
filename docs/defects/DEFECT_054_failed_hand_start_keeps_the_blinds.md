# Defect: a failed hand start keeps the blinds it posted

**File:** `docs/defects/DEFECT_054_failed_hand_start_keeps_the_blinds.md`  
**Date:** 2026-12-19  
**Severity:** Medium — a retry after the error posts the small blind a second time, and the session looks idle while chips sit in front of a seat  
**Status:** Fixed in `0.25.1`  
**Introduced in:** `f5adebf6` (2026-10-21, EPIC-93), which split the hand start into `begin_hand`. The start was never atomic before that either.  
**Fixed in:** `0.25.1` (not yet committed)  
**Found by:** the `/backlog` automated review of 2026-12-19 ([`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md), "`PokerSession::begin_hand` is not atomic").

---

## Summary

`PokerSession::begin_hand` posts the forced bets and then deals. If a step
failed partway, for example a big-blind seat with no chips, the error came
back but the small blind stayed posted. The phase was still `NewHand`, so
`is_hand_in_progress()` said `false`, and a second `start_hand` posted the
small blind again. The session's own fields were also half-written: the
pending blinds were used up, and `forced_at_hand_start` and
`shuffled_deck_str` named a hand that never started.

---

## Symptom

Heads-up, small blind 50, big blind 100. Alice has 10,000 chips and Bob has
0. `start_hand_with_deck(Cards::deck())` returns `InsufficientChips`, and then:

```text
assertion `left == right` failed
  left: [(10000, 0), (0, 0)]
 right: [(9950, 50), (0, 0)]
```

Alice's 50 is out of her stack, with no hand to win it back in.

---

## Root Cause

```rust
fn begin_hand(&mut self) -> Result<(), PKError> {
    self.table.act_new_hand();
    if let Some(pending) = self.pending_forced.take() {
        self.table.forced = pending;
    }
    self.forced_at_hand_start = self.table.forced;
    self.shuffled_deck_str = Some(self.table.deck.to_string());
    self.table.act_forced_bets()?;   // small blind posted, then the big blind fails
    // ... deal ...
    self.hand_number += 1;
    Ok(())
}
```

Every `?` after the first post returned with chips committed and no unwind.
`Table::act_forced_bets` sets the phase to `ForcedBets` only at its end, so
a failure inside it left the phase at `NewHand`. The rule that broke: a call
that returns an error leaves no chips committed.

---

## Fix

The fallible part moved into `post_and_deal`. On an error, `begin_hand` calls
`Table::abort_hand`, which hands back every committed chip, logs
`HandAborted` and resets the table. It then puts back the forced bets it
replaced. The session's fields (`pending_forced`, `forced_at_hand_start`,
`shuffled_deck_str`, `hand_number`) are written only after the post and the
deal succeed.

The log keeps `ShuffleDeck`, `NewHand`, the posts and the abort. That is
what happened at the table, and it matches the `Dealer` path. The ontology
now declares those events as `emits-on-error` on the three start
transitions.

If the abort's own chip audit fails, that error is returned in place of
the first one. A failed audit is the more serious fault.

---

## Tests Added

| File | Test name | What it verifies |
|------|-----------|-----------------|
| `src/casino/session.rs` | `start_hand_with_deck__a_failed_blind_post_changes_no_chips` | two failed starts in a row leave every stack whole, the pot at 0, no hand in progress, `hand_number` at 0 and no recorded deck |

---

## Prevention

- The test tries the start twice, so it catches the double post as well as
  the stuck chips.
- The same shape is still open in `Dealer::start_hand`
  ([`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md), "Busted seats stay in hand")
  and in `SimTable::run_hand` (2026-12-19 review).

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/session.rs` | `begin_hand` unwinds on error; new private `post_and_deal`; `start_hand` error doc |
| `pkcore.ontology.toml` | `emits-on-error` on `TR-start_hand`, `TR-start_hand_with`, `TR-start_hand_with_deck` |
| `docs/PKCORE_LEDGER.md` | regenerated |
