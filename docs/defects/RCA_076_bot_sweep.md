# RCA: seven faults in the bot layer

**Defect:** [DEFECT_076](DEFECT_076_bot_sweep.md). It holds seven faults. This RCA looks for the causes they share.  
**Date:** 2026-12-31  
**Fixed by:** `e8117676` 0.28.4: fix 31 solver, odds, bot and card faults (`0.28.4`, on `fix/casino-sweep`, not tagged)  
**Introduced by:** seven commits, see [Timeline](#timeline)  
**Lived:** 138 to 1,670 days. All are in `v0.28.1`, the latest release  
**Found by:** automated review, 2026-10-17  
**Cause check:** confirmed by run for 1, 2, 3, 5, 7 and the `lambda` part of 4. By reading for 6 and the limits part of 4

## Root cause

1. **One answer stood for two reasons, and the caller acted on only one.** `None`
   meant "the stack is short" or "a rule forbids it". `1.0` meant "no range was
   given" or "the range is broken".
2. **A feature was built a second time next to the first, and nothing tested the
   two together.**
3. **Code that nothing calls has no test.** Faults 6 and 7 are in code with no caller.

## What happened

A typo in a bot's range made it open every hand. A bot with a strong hand went
all-in when it was only allowed to call. A wrapped bot could adjust to its opponent
twice. The table stayed correct: every action was legal. The bot only played badly.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2022-06-05 | `a36e3512` | `RandomOrdering` picks from two of three values (7) |
| 2025-07-24 | `5e944170` | `receive_range` is a stub that prints the prompt and reads nothing (6) |
| 2026-04-23 | `4ecbfa10`, then `0a6e8215` | Open ranges, "fail-open" on a bad string (1) |
| 2026-05-02 | `47594639` | `ExploitativeDecider`, the wrapper |
| 2026-05-02 | `50cc76f4` | The trainer (4) |
| 2026-06-19 | `0eb6bcf9` | The PokerBench reader (5) |
| 2026-07-17 | `c5204db4` | EPIC-36 adds the `exploit` knob inside the decider. Fault 2 is now possible |
| 2026-08-15 | `5edf57b1` | The DEFECT_007 fix: `None` becomes all-in for a strong hand (3) |
| 2026-08-18 | `9afddb83` | DEFECT_010 gives `None` one more meaning (3) |
| 2026-10-19 | `f39f5d77` | In the debt list |
| 2026-12-31 | `e8117676` | Fixed |

## Why it was made

**The all-in (3).**

1. Why did the bot shove? `sized_raise_to` gave `None`, and the code read that as a
   short stack.
2. Why? The DEFECT_007 table gives the reason: "The whole stack is less than one
   minimum increment". But `raise_bounds` already gave `None` at the raise cap, in
   the same commit.
3. Why did it get worse? DEFECT_010 added the reopen rule to `raise_bounds` three
   days later. Its doc says "No decider logic changed — the deciders were already
   consulting `snap.raise_bounds()` correctly". That was true for legal actions, and
   not for this meaning.

**The open range (1).** Written on purpose. The doc comment said "fail-open". It gave
no reason. Likely: to keep a bot playing. But the safe answer to a broken range is to
fold.

**The double adjustment (2).** `EPIC-36` says that the wrapper "remains available for
callers who prefer" it. It does not say what happens with both.

**The rest (4 to 7).** One-line faults. The trainer limits are applied when a
candidate is decoded, so the search itself could leave them.

Origin kind: 1, 4, 5, 6 and 7 written wrong; 2 made wrong later, by `c5204db4`; 3
written wrong for the cap, and made wider later by `9afddb83`.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `open_raise_*` tests | Good ranges and an empty one | No broken range. No test that the shipped ranges parse |
| `decide_never_returns_a_raise_the_engine_would_reject` | Each action is legal | An all-in is legal. The test also uses heads-up no-limit only |
| `raise_bounds_is_none_when_the_fixed_limit_cap_is_reached` | The bounds | Not what the bot does with them |
| `exploit_off_returns_none_and_heavy_engages_with_stats` | The knob | No wrapper in the test |
| `hot_stats_diverge_from_baseline_in_at_least_one_seed` | The wrapper changes something | The knob is off, and "different" does not mean "right" |
| `training_config_default_is_valid` | The default settings | Not `lambda: 0` |
| `parse_cards_concat_*` | ASCII cards | The reader gets plain text only |
| Dead-code lint | Private code | 6 and 7 are public, so the compiler does not warn |

## Contributing factors

- A bot that plays badly does not fail a test. Only its results change.
- Fault 3 came in with the fix for another defect.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `RangeModel::villain_range` | **Fixed after this RCA**, as fault 8, for bot files. A broken range for an opponent gives `PlayerSpec::Random`, which is any hand. It is the same fault as 1, on the other side of the table (`src/bot/range_model.rs:92`, `:243`) |
| `WeightedRange::from_flat`, `RangeStrategy::new` | **Live.** They accept any text in code. Loading a file is fixed |
| `Two::from_pluribus` with `♠` | Safe, run. It gives an error |
| Other `None` cases of `sized_raise_to` and `sized_bet_amount` | Safe, by reading. They fold, check or go on to the call rule |

## The fix against the cause

Cause 1 is gone for the bot's own range and for the all-in. For an
opponent's range it is gone for bot files, and still there for a range set in code. Cause 2 is gone for this pair: the wrapper turns the knob off.
Cause 3 is still there. The two functions have tests now, and still no caller.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| `every_shipped_range_parses` | 1 | test | done, `e8117676` |
| `the_adjustment_is_applied_once` | 2 | test | done, `e8117676` |
| Check each range when a profile loads, and refuse a broken one | 1 | code | done, fault 8 |
| Let `raise_bounds` say why: an enum with `ShortStack`, `Capped`, `NotReopened` in place of `None`. This breaks callers | 1 | type | open |
| Run the legal-action test for Limit, Pot-Limit and three or more seats, and refuse an all-in when the bot has a full raise behind and a rule stops it | 1 | test | open |
| Remove `receive_range` and `RandomOrdering`, or give them a caller | 3 | code | open |

## Not known

- How much the faults changed bot win rates. No games were played again to measure it.
- Why "fail-open" was chosen. The commits and EPICs give no reason.
