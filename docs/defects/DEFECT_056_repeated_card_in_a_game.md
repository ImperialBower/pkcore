# Defect: a `Game` with the same card twice is scored, not refused

**File:** `docs/defects/DEFECT_056_repeated_card_in_a_game.md`  
**Date:** 2026-12-23  
**Severity:** Medium — wrong odds with no error, but only for input that is already wrong  
**Status:** Fixed in `0.25.4`  
**Introduced in:** `79e642fc` (2022-05-29), when `Game` was added with no check; `da6ce246` (2026-10-25, `0.20.0`) added `check_dead` for `dead` cards only  
**Fixed in:** `0.25.4` (not yet committed)  
**Found by:** the plasticity audit of 2026-12-23 ([`PLASTIC_AUDIT.md`](../PLASTIC_AUDIT.md) P-17)

---

## Summary

`Game` accepted a card that was in two hands, or in a hand and on the board.
The analysis calls then gave odds for a deal that cannot happen. The README
`calc` example did this with 5♦ until `0.25.2`.

---

## Root Cause

```rust
let mut known = self.board.cards();
known.insert_all(&self.hands.cards());
if self.dead.iter().any(|card| known.contains(card)) { /* DuplicateCard */ }
```

`Cards` is a set. Joining the hands and the board in one drops the repeats
before anything looks at them, so only `dead` was compared. Also,
`RiverEval::try_from` and `Game::river_case_eval` never called `check_dead`.

`EquityEngine::compute` was right all along: it counts the known cards in a
`Vec` and refuses the first repeat.

---

## Fix

`check_dead` walks hands, board and `dead` as a list, skips blank cards, and
returns `DuplicateCard` on the first repeat. The two river paths now call it.

`Table` pays pots through a crate-private `Game::showdown_case_eval`, which
does not check. A refused showdown would leave the chips in the pot.

`Game::new` still does not check, because it cannot fail. `turn_case_evals`
and `turn_calculations` cannot fail either, and still do not check.

---

## Tests Added

All in `src/play/game.rs`.

| Test name | What it verifies |
|-----------|-----------------|
| `check_dead_rejects_a_card_in_a_hand_and_on_the_board` | hand against board |
| `check_dead_rejects_a_card_in_two_hands` | hand against hand |
| `check_dead_rejects_a_card_twice_on_the_board` | board against itself |
| `check_dead_ignores_blank_cards` | empty seats and undealt streets are not repeats |
| `stage_evals_reject_a_repeated_card` | flop, turn and river evals return `DuplicateCard` |
| `street_equities_reject_a_repeated_card_on_every_street` | preflop to river |

---

## Prevention

Do not look for repeats in a `Cards`. It is a set, so it has none.

---

## Affected Code

| File | Change |
|------|--------|
| `src/play/game.rs` | `check_dead` finds every repeat; `river_case_eval` calls it; new `showdown_case_eval` |
| `src/play/stages/river_eval.rs` | `TryFrom<Game>` calls `check_dead` |
| `src/casino/table.rs` | the hold'em showdown uses `showdown_case_eval` |
