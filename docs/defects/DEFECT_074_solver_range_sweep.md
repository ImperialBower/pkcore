# Defect: seven faults in ranges and the solver

**File:** `docs/defects/DEFECT_074_solver_range_sweep.md`  
**Date:** 2026-12-31  
**Severity:** Medium — some ranges silently lost hands, so odds and solves that used them were wrong  
**Status:** Fixed in `0.28.4`  
**Fixed in:** `0.28.4` (`e8117676`)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md);
faults 1 and 2 were found by a check of every range token  
**Root cause analysis:** [RCA_074](RCA_074_solver_range_sweep.md)

---

## Summary

A range string could parse with no error and give no hands, or the wrong hands.
The solver also gave a strategy to hands that cannot be dealt.

## The faults

| # | Fault | Where | Test |
|---|---|---|---|
| 1 | `42`, `42s`, `42o`, `42+`, `42s+`, `42o+`, `43+`, `43s+`, `43o+`, `32s+`, `32o+`, `K2s+`, `K2o+`, `Q2s+`, `Q2o+`, `J2s+` and `J2o+` gave no hands. `32+` gave only `32` | `Twos::from(Combo)` | `from_str__every_token_gives_its_hands` |
| 2 | `QJ+`, `QJs+` and `QJo+` gave A-J in place of A-K | `range!` | the same test |
| 3 | `K9s-K6s`, `97s-64s` and all other dash ranges that are not pairs, connectors or ace-x gave no hands | `Combos::unwrap_range` | `from_str__dash_ranges` |
| 4 | A dash range whose ends do not match (`AKs-QJo`) gave no hands and no error. Now `InvalidRangeIndex` | `Combos::unwrap_range` | `from_str__dash_range_with_two_shapes_is_an_error` |
| 5 | A hand that holds a board card got a uniform strategy, which changed the averages in `WeightedCombos::after_action` | `Solver::new`, `new_turn` | `equilibrium_has_no_hand_that_touches_the_board` |
| 6 | `BetSize` sorted 1/2 before 1/3, and a stored size with a zero denominator loaded, then panicked in `chips` | `solver_config.rs` | `bet_size_ord_is_by_size`, `bet_size_deserialize_refuses_a_zero_denominator` |
| 7 | A stored `ActionFrequencies` loaded when it was empty or did not add up to 1 | `strategy_profile.rs` | `action_frequencies_deserialize_refuses_bad_lists` |

## Root cause

`Twos::from(Combo)` is a list typed by hand, and its last line is
`_ => Twos::default()`. A missing line is an empty range, not an error. The tests
checked only the tokens that were in the list.

## Fix

- **1, 2:** the missing lines are in. The test works out the hands of every token
  by counting and compares.
- **3, 4:** one rule replaces the list of shapes. The ends must share a suffix, and
  either the high card or the gap.
- **5:** the solver tables hold only hands that miss the board.
- **Cache:** `SolverCache` format 4, so old entries miss.
- `SolverCache::cache_key` names every config field. A new field that is not
  hashed does not compile.

## What `+` means

It did not change. For pairs and connectors it goes up (`54s+` is `54s`, `65s` …
`AKs`). For all others the low card goes up (`K6s+` is `K6s` … `KQs`). `32+` and
`43+` are connectors, so they follow the first rule.

## Not fixed here

- **`Solver::new` and `new_turn` accept an empty range**, and `Versus` skips a game
  that gives an error. A fix changes the return type, which breaks callers.
- **`Combos::from_str` drops `:0.5`.** That is its documented behavior.
  `WeightedCombos` keeps it.
