# Defect: eight faults in the bot layer

**File:** `docs/defects/DEFECT_076_bot_sweep.md`  
**Date:** 2026-12-31  
**Severity:** Medium — bots play wrong, the table stays right  
**Status:** Fixed in `0.28.4`  
**Fixed in:** `0.28.4` (`e8117676`; 8 in `20b784d7`)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)  
**Root cause analysis:** [RCA_076](RCA_076_bot_sweep.md). Fault 8: [RCA](RCA_076_broken_range_loads.md)

---

## The faults

| # | Fault | Where | Test |
|---|---|---|---|
| 1 | One bad token in `open_raise` made the bot open every hand | `RangeStrategy` | `a_bad_open_raise_range_opens_nothing` |
| 2 | `ExploitativeDecider` changed the profile, then the inner decider changed it again when its `exploit` knob was on | `exploitative_decider.rs` | `the_adjustment_is_applied_once` |
| 3 | A bot with a strong hand went all-in when a rule did not let it raise (the raise cap, or a short all-in before it) | `decider.rs` | `a_strong_hand_that_may_not_raise_does_not_shove` |
| 4 | The trainer searched outside its limits. `lambda: 0` gave `NaN` | `trainer.rs` | `lambda_zero_still_makes_one_candidate` |
| 5 | A PokerBench card string with a non-ASCII letter stopped the program | `parse_cards_concat` | `parse_cards_concat__non_ascii_is_an_error` |
| 6 | `Terminal::receive_range` read its own prompt, not the input | `terminal.rs` | `receive_range_from__reads_the_input_not_the_prompt` |
| 7 | `RandomOrdering` never gave `Greater` | `random_ordering.rs` | `sample_gives_every_ordering` |
| 8 | A bot file with a typo in a range loaded with no error. The bot then gave an opponent any hand | `RangeStrategy`, `WeightedRange` | `deserialize__a_broken_range_is_an_error`, `deserialize_a_broken_range_is_an_error` |

## Fix

- **1:** a range that does not parse opens nothing. An empty range still opens
  every hand, as before. `every_shipped_range_parses` checks each built-in profile,
  each playbook and each file in `data/bots`.
- **2:** the wrapper turns the knob off in the profile that it passes on.
- **3:** the bot goes all-in only when its stack is too short for a raise. When a
  rule stops the raise, it calls, or checks if there is nothing to call.
- **4:** each candidate stays in `LO..=HI`, and there is always one. The limit has
  no test of its own.
- **8:** a file with a broken range does not load, and the error shows the range. An
  empty range still loads. Found by [RCA_076](RCA_076_bot_sweep.md).

Seeded bot games can change because of 2 and 3.

## Not fixed here

- A broken range that is set in code, with `RangeStrategy::new` or `from_flat`, still
  gives an opponent any hand. Those functions cannot return an error.
- The "aggro" rule lowers `value_threshold` to call more, but a call does not use
  that number. The right call rule is a choice.
- `parse_chips` rounds `2.5bb` to 3.
