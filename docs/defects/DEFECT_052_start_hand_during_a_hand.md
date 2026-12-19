# Defect: a second start during a hand swaps the live deck

**File:** `docs/defects/DEFECT_052_start_hand_during_a_hand.md`  
**Date:** 2026-12-19  
**Severity:** High — the hand in progress keeps going with a deck that holds cards already dealt  
**Status:** Fixed in `0.25.0`  
**Introduced in:** `2721c418` (2026-04-12), when `PokerSession::start_hand` was first written. No version had a guard.  
**Fixed in:** `0.25.0`, branch `epic-124_continue` (not yet committed)  
**Found by:** [EPIC-124](../epics/EPIC-124_Kernel_Ontology.md) work item 3a, Finding 10. Writing a precondition for each error showed that no error stands for "a hand is in progress".

---

## Summary

`PokerSession::start_hand`, `start_hand_with` and `start_hand_with_deck` did
not check whether a hand was already in progress. A second call during a hand
reshuffled the live deck, or replaced it with a new one. Then it failed with
`InsufficientChips`, which names the wrong rule. The hand stayed in progress
with a full 52-card deck, so the next street could deal a card a player
already held.

---

## Symptom

A scratch program on a three-seat no-limit table (blinds 50/100):

```text
first start: Ok(())
in progress: true
second start: Err(InsufficientChips)
deck before/after: 46 -> 52
```

Six cards were in the players' hands, so 46 were left in the deck. After the
failed second start, the deck held 52 cards again, the six dealt cards among
them. The session gave no sign that its state had changed: `hand_number`, the
pot and the event log did not move.

---

## Root Cause

Both public entry points changed the deck before any check:

```rust
pub fn start_hand_with<R: rand::Rng + ?Sized>(&mut self, rng: &mut R) -> Result<(), PKError> {
    self.table.deck.shuffle_in_place_with(rng);
    self.begin_hand()
}

pub fn start_hand_with_deck(&mut self, deck: Cards) -> Result<(), PKError> {
    if deck.len() != Cards::DECK_SIZE {
        return Err(PKError::InvalidCardCount);
    }
    self.table.deck = deck;
    self.begin_hand()
}
```

`begin_hand` then applied the pending forced bets, recorded
`shuffled_deck_str` and posted the blinds. The small blind already had its 50
in, so posting 50 again added no chips, and `Player::act_bet_internal`
refused it:

```rust
let additional_bet = bet_type.amount().saturating_sub(self.bet);
if additional_bet == 0 {
    return Err(PKError::InsufficientChips);
}
```

The call returned at that point. The deck had already changed, and
`shuffled_deck_str` now described a deck nobody dealt from. The rule that
broke is "a hand starts only when no hand is in progress". The code checked
it nowhere, and `PKError` had no case for it.

---

## Fix

A new error case, `PKError::HandInProgress`, and a guard that runs first in
both entry points, before the deck is touched. `start_hand` delegates to
`start_hand_with`, so it is covered too.

```rust
pub fn start_hand_with<R: rand::Rng + ?Sized>(&mut self, rng: &mut R) -> Result<(), PKError> {
    self.ensure_no_hand_in_progress()?;
    self.table.deck.shuffle_in_place_with(rng);
    self.begin_hand()
}

pub fn start_hand_with_deck(&mut self, deck: Cards) -> Result<(), PKError> {
    self.ensure_no_hand_in_progress()?;
    if deck.len() != Cards::DECK_SIZE {
        return Err(PKError::InvalidCardCount);
    }
    self.table.deck = deck;
    self.begin_hand()
}

fn ensure_no_hand_in_progress(&self) -> Result<(), PKError> {
    if self.is_hand_in_progress() {
        return Err(PKError::HandInProgress);
    }
    Ok(())
}
```

The guard uses `is_hand_in_progress`, the public read that already answers
this question (`hand_number > 0` and the phase is not `NewHand`). `end_hand`
and `abort_hand` both reset the phase to `NewHand`, so a normal loop (start,
play, end, start) is not affected. A hand that is over but not yet ended is
still in progress: the caller must call `end_hand` first, which pays the pots.

`HandInProgress` is added at the end of `PKError`, so the variant numbers of
the existing cases do not change for binary formats such as `postcard`.
`PKError` is `#[non_exhaustive]`, so the new case breaks no downstream
`match`. This is new public API, so the version is a minor bump.

When both rules fail (a short deck during a hand), the call now returns
`HandInProgress`, not `InvalidCardCount`.

---

## Tests Added

| File | Test name | What it verifies |
|------|-----------|-----------------|
| `src/casino/session.rs` | `start_hand_with_deck__during_a_hand_is_refused_and_changes_nothing` | a second `start_hand_with_deck` returns `HandInProgress` and leaves the table, `hand_number` and `shuffled_deck_str` as they were |
| `src/casino/session.rs` | `start_hand_with__during_a_hand_is_refused_and_changes_nothing` | the same for the seeded shuffle path |
| `src/casino/session.rs` | `start_hand_with_deck__after_abort_hand_is_accepted` | the guard does not refuse a start after `abort_hand` |
| `src/lib.rs` | `pkerror_display_hand_in_progress` | the `Display` text of the new case |

The doc example on `start_hand_with_deck` now shows the `HandInProgress`
refusal, then the `InvalidCardCount` refusal after `abort_hand`. Before, its
"not a full deck" line ran during a hand and passed only because the call
failed for some reason.

The two "during a hand" tests failed before the fix with
`left: Err(HandInProgress)`, `right: Err(InsufficientChips)`.

---

## Coverage Gap

Every caller in the suite (`run_hand`, the bot self-play loop, the replay and
TDA conformance tests) calls `end_hand` or `abort_hand` before the next start,
so no test ever started a hand during a hand. The tests for the start methods
checked what a start does from a clean session, and the one refusal test
(`start_hand_with_deck__a_deck_that_is_not_52_cards_is_refused_and_changes_nothing`)
used a fresh session. A test needed to call a start method twice in a row and
compare the deck before and after.

The doc example came close. It called `start_hand_with_deck` during a hand,
but it asserted only `is_err()`. The wrong error passed that assertion.

---

## Prevention

- The four tests above.
- `pkcore.ontology.toml` now writes "no hand is in progress" as the first
  precondition of `TR-start_hand`, `TR-start_hand_with` and
  `TR-start_hand_with_deck`, with `fails-with = "HandInProgress"`. It is
  commented out, like every precondition, until `PKError` is split
  (EPIC-124 0d).
- The class of defect is "an error path that changes state first". EPIC-124
  3a lists each transition's preconditions and the order they are checked in.
  The same check, "does anything change before this error?", applies to every
  precondition in the file. OB-5 records the one known case left:
  `next_actor` can fail after it sweeps the bets.

---

## Affected Code

| File | Change |
|------|--------|
| `src/lib.rs` | new `PKError::HandInProgress` (last case), its `Display` text and test |
| `src/casino/session.rs` | `ensure_no_hand_in_progress` guard, first in `start_hand_with` and `start_hand_with_deck`; `# Errors` docs and the `start_hand_with_deck` doc example; three tests |
| `pkcore.ontology.toml` | the `HandInProgress` precondition on the three start transitions |
| `docs/epics/EPIC-124_Kernel_Ontology.md` | Finding 10 marked fixed |
