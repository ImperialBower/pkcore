# RCA: a bot file with a broken range loads

**Defect:** [DEFECT_076](DEFECT_076_bot_sweep.md), fault 8. Faults 1 to 7 are in [RCA_076](RCA_076_bot_sweep.md).  
**Date:** 2026-12-31  
**Fixed by:** `20b784d7` 0.28.4: refuse a broken range and a repeated card on load (`0.28.4`, on `fix/casino-sweep`, not tagged)  
**Introduced by:** `d6713da9` starting on bot subepic, 2026-04-03  
**Lived:** 272 days, in releases `v0.0.35` to `v0.28.1`. The effect on opponents is from `0ed358b2`, 120 days, `v0.12.0` to `v0.28.1`  
**Found by:** the search for the same fault in RCA_076  
**Cause check:** confirmed by run. Both new tests failed before the fix

## Root cause

1. **A range is stored as plain text, and nothing checks the text when it comes
   in.** Each place that uses it parses it again, and each one chose its own answer for
   a typo.
2. **"There is no range" and "the range is broken" both become `None`.** The fallback
   was designed for the first one only.

## What happened

A bot file had a typo in a range, such as `QQ+, AKx9`. It loaded with no error. With
`ranges: position_aware`, the bot uses its own ranges to guess what opponents hold.
The broken range became `PlayerSpec::Random`, so the bot thought that an opponent
could hold any hand. Likely: its odds were then too high. No shipped bot file had such a typo:
`every_shipped_range_parses` passed the first time it ran.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2026-04-03 | `d6713da9` | `RangeStrategy` is added. Its three ranges are `String`, with a derived `Deserialize` |
| 2026-04-23 | `96f0ff25` | `Percentage`, a field of the same struct, gets a check on load |
| 2026-04-24 | `c47bcc94` | `WeightedRange` gets its own loader. It takes any text |
| 2026-09-02 | `0ed358b2` | EPIC-39: opponents get a range. A range that does not parse becomes `Random` |
| 2026-10-19 | `f39f5d77` | The review finds the same typo for the bot's own hand (fault 1), not for opponents |
| 2026-12-31 | `e8117676` | Fault 1 is fixed where the range is used, not where it loads |
| 2026-12-31 | `20b784d7` | Fixed |

## Why it was made

1. Why any hand? Because `villain_range` gave `None`, and `villain_range_specs` turns
   `None` into `Random` (`src/bot/range_model.rs:243` at `7a0760f4`).
2. Why `None` for a typo? `WeightedRange::to_combos` ends with `.ok()?`. That drops the
   parse error.
3. Why was that accepted? `EPIC-39` chose it: "Fallback is to `Random`, never to an
   empty range". Its reason is a range that leaves no legal hand. It does not speak of
   a typo.
4. Why did a typo get that far? The fields are `String`. A `String` is always valid.
5. Why was it not checked on load? No doc said that a range must parse. The
   `# Domain` block of `RangeStrategy` listed one rule, for the percentage.

Origin kind: never specified.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `villain_specs_fall_back_to_random_without_a_playbook` | `Random` when there is no playbook | It shows that the fallback works. It does not ask if the input was broken |
| `test_combo_weight_deserialize_*` | The ways to write a weight | All the ranges in them are good |
| The assert on `"not a range"` in `src/bot/weighted_range.rs` | `to_combos` gives `None` for bad text | It records the lost error as right |
| The YAML round-trip tests | Built-in profiles | No typo in them |
| The 2026-10-17 review | The bot's own range | It did not follow the same text to the opponent code |
| The type | Nothing | `String` accepts all text |

## Contributing factors

- A bot with wrong odds still plays legal poker. No test of legal play can see it.
- `Combo::from_str` prints "Unable to process". That is easy to miss in a long run.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `RangeStrategy::new`, `WeightedRange::from_flat` and `push` | **Live.** They take any text in code. Known, in the defect doc |
| `HandHistory` text fields: `board`, `hole_cards`, `cards`, `best_hand` | The same shape: text on load, parsed later. By reading. Not checked what a typo does |
| `AnalysisContext::hero_range`, `villain_range` | The same shape. By reading |
| `Subgame` | Safe, by reading. It has a `validate` step that refuses a bad hand or board |

## The fix against the cause

Cause 1 is gone for files. It is still there in code, because the field is still a
`String`. Cause 2 is still there: `None` has two meanings in `to_combos`.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| Refuse a broken range on load, in `RangeStrategy` and `WeightedRange` | 1 | code | done, `20b784d7` |
| `every_shipped_range_parses` | 1 | test | done, `e8117676` |
| Store a parsed range type in place of a `String`. This breaks callers | 1 | type | open |
| Make `to_combos` return a `Result`, so that empty and broken are different. This breaks callers | 2 | type | open |
| A test that loads a `HandHistory` with a typo in each text field, and expects an error | 1 | test | open |

## Not known

- If a bot file outside this repository had a typo. Only this repository was searched.
- How much the wrong range changed a bot's play. It was not measured.
