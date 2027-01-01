# RCA: seven faults in ranges and the solver

**Defect:** [DEFECT_074](DEFECT_074_solver_range_sweep.md). It holds seven faults. This RCA looks for the causes they share.  
**Date:** 2026-12-31  
**Fixed by:** `e8117676` 0.28.4: fix 31 solver, odds, bot and card faults (`0.28.4`, on `fix/casino-sweep`, not tagged)  
**Introduced by:** several commits, see [Timeline](#timeline). The hidden one is `05dc5f72`, 2025-07-27, the catch-all arm  
**Lived:** 272 to 522 days. All are in `v0.28.1`, the latest release. The oldest is in every release from `v0.0.14`  
**Found by:** automated review, 2026-10-17. Faults 1 (most tokens) and 2 were found during the fix, by a check of every token  
**Cause check:** confirmed by run. The seven new tests failed on the old code

## Root cause

1. **The range code turns "I do not know this range" into "this range has no
   hands".** An empty range is a legal value, so nothing after it can see the
   mistake.
2. **The tests list the tokens that somebody typed, not the tokens that the parser
   accepts.** So a missing line is missing from the code and from the test.

## What happened

`42`, `K2s+` and 15 other tokens parsed with no error and gave no hands. `QJ+` gave
A-J, not A-K. `K9s-K6s` gave nothing. Odds and solves that used them were wrong, with
no warning. The solver also kept a strategy for hands that hold a board card. No
report from a user was found.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2025-07-27 | `cc2f9894` | `QJ+`, `QJs+`, `QJo+` are typed with `ACE_JACK` (2) |
| 2025-07-27 | `05dc5f72` | `_ => Twos::default()` is added to `From<Combo>` (1) |
| 2025-08-07 to 08-12 | `59db9e0f`, `13536987` | Dash ranges, one shape at a time (3, 4) |
| 2026-03-30 | `1eb2d0df` | "filled in todo combo ranges": the 18 `todo!()` arms are filled. The tokens with no arm are not seen. `32+` is given `range!(32)` |
| 2026-03-31 | `8ac0210d` | The strategy table is built from all hands (5) |
| 2026-03-31 | `e9b85ef6` | `BetSize` gets a derived `Ord` (6) |
| 2026-04-01 | `bc4ade75` | `ActionFrequencies` gets a derived `Deserialize` (7) |
| 2026-04-03 | `d6713da9` | `BetSize` gets a derived `Deserialize` (6) |
| 2026-10-19 | `f39f5d77` | The review puts 1, 3, 5 and 7 in the debt list |
| 2026-12-31 | `e8117676` | Fixed |

## Why it was made

**Ranges (1 to 4).**

1. Why did `42` give no hands? Because `From<Combo>` has no arm for it, and the last
   arm is `_ => Twos::default()` (`src/analysis/gto/twos.rs:859` at `050639af`).
2. Why was the missing arm not noticed? `Combo` is a struct with constants, not an
   enum. So the compiler cannot list the missing ones, and a `match` must have a
   catch-all.
3. Why an empty set, not an error? `From` cannot fail. `unwrap_range` had the same
   shape: it returned `Self`, and ended in `Combos::default()`.
4. Why `ACE_JACK`? The macro arms were typed by hand, in a file of more than 3,000 lines.
   Likely: a slip while copying the arm for `KJ+`.

**Solver (5).** The hand pairs drop hands that touch the board. The strategy table was
built by a second function that did not. Two places held one rule.

**Stored values (6, 7).** `new` checks the value. The derived `Deserialize` and `Ord`
do not use `new`.

Origin kind: written wrong, all seven.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `parse_individual_range` | 27 tokens: the pairs, `AK`, `AKs` | It compares a token with `range!` of the same token. So it also cannot see an error in the macro |
| `src/macros.rs` tests | `QJ`, and `+` for pairs and aces | No test of `+` for any other high card |
| `unwrap_range__*` | The seven shapes that exist | Nobody listed the shapes that do not |
| `ANALYSIS_String_Parsing.md` | It said that `AKs-AJo` is empty, and called it a likely defect | A document does not fail |
| `test_solver_hand_pairs_no_card_conflicts` | Hand pairs avoid the board | It does not look at the strategy table |
| `BetSize` tests | `new`, `chips`, equality | None for order or loading |

## Contributing factors

- Most solver tests use the board `2h 3d 4c 5s 6h`, where every hand ties. Wrong
  hands change little there. The debt list says so.
- `1eb2d0df` removed the last `todo!()`. That made the list look complete.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `Twos::from(Combo)` | **The catch-all arm is still there** (`src/analysis/gto/twos.rs:877`). The new test covers it, the compiler does not |
| `Three`, `Four`, `Two` and `Seatbit` `From` | The same `_ => default()` arm. Likely harmless for blanks, not checked further |
| `Five` | Its `Deserialize` was derived, so a hand with `A♠` twice loaded. Found by a run, fixed as `DEFECT_077` fault 8 |
| `Solver::new`, `new_turn` | Still accept an empty range. Known, in the defect doc |

## The fix against the cause

Cause 2 is gone for tokens: the test builds the answer by counting, for every token.
Cause 1 is half gone. A dash range is an error now. `Twos::from` can still give an
empty set, and the solver still accepts one.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| `from_str__every_token_gives_its_hands` | 2 | test | done, `e8117676` |
| `InvalidRangeIndex` for a dash range that does not match | 1 | code | done, `e8117676` |
| `cache_key` names every config field | A new field that nobody adds | type | done, `e8117676` |
| Make `Solver::new` refuse an empty range. This breaks callers | 1 | type | open |
| Work out the hands from rank, suffix and `+`, in place of the typed list | 1, 2 | code | open |
| For each type with a checked `new`, a test that loads a bad value | Derived `Deserialize` | test | open |

## Not known

- If any published odds or solve used one of these tokens. Only this repository was
  searched.
- Why `QJ+` was typed with `ACE_JACK`. The commit message is `...`.
