# RCA: faults in odds, stats and stores

**Defect:** [DEFECT_075](DEFECT_075_odds_stats_sweep.md). It holds ten faults and one rule change (PFR). This RCA looks for the causes they share.  
**Date:** 2026-12-31  
**Fixed by:** `e8117676` 0.28.4: fix 31 solver, odds, bot and card faults, and `3a018691` 0.28.4: count every preflop raise in PFR (`0.28.4`, not tagged)  
**Introduced by:** `1b09d630` (1), `07a59f35` (2 to 6), `40818d78` (7), and older store commits (8 to 10)  
**Lived:** 209 to 1,261 days. All are in `v0.28.1`, the latest release. Fault 1 is in every release from `v0.1.4`  
**Found by:** automated review, 2026-10-17. Faults 4 and 5 were found during the fix  
**Cause check:** confirmed by run. The 11 new tests, and the PFR test, failed with the old rules

## Root cause

1. **The tests use the simple case, and the faults need two things at once.** Two
   range seats. A raise that is also an all-in. A player who raises twice.
2. **The stats had names but no written rules.** The design lists
   `four_bet_opportunities` and does not say what one is.
3. **In the stores, a read that fails becomes "nothing there".** An empty answer and
   a failed read look the same.

## What happened

The worst is fault 1. Sampled odds were wrong when two or more seats had ranges.
`AA,QQ` against `AA` gave 48% ties. The right answer is 14%. Player stats counted too
few raises from short stacks, and a 4-bet count could be more than its chances. Bots
read those stats. A damaged file or hand line loaded with no error.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2023-07-19 | `8872e79b` | The plain `INSERT INTO bcm` (8) |
| 2023-07-29 | `5f877f69` | `db_is_valid` compares two counts. Zero equals zero (9) |
| 2023-10-22 | `f01d97c3` | Pluribus parsing with `unwrap_or_default` (10) |
| 2025-06-27 | `f3f978ac` | `select_all` logs a failed query and gives an empty list (9) |
| 2026-03-27 | `40818d78` | `bcm.zst`: the read loop stops at any error (7) |
| 2026-04-25 | `07a59f35` | Player stats (2 to 6) |
| 2026-06-05 | `1b09d630` | The equity engine (1) |
| 2026-10-19 | `f39f5d77` | In the debt list |
| 2026-12-31 | `e8117676`, `3a018691` | Fixed |

## Why it was made

**Odds (1).**

1. Why too many ties? Because a second seat that clashed picked again, and the first
   seat kept its hand (`pick_range` in `src/analysis/equity/engine.rs`, from
   `1b09d630`).
2. Why is that wrong? It makes a first hand that blocks the second as likely as one
   that does not. The doc comment says only that the pick "doesn't collide".
3. Why was it not seen? For one range seat after known hands the method is right.
   Nothing said that it is wrong for two.

**Stats (2 to 6, and PFR).**

1. Why was an all-in not a raise? The code matched the action name `Raise`. `AllIn`
   is a separate name, and it does not say if it is a raise or a call.
2. Why was the 4-bet chance missing? A chance was counted only on a player's first
   action. An opener faces a 3-bet on the second.
3. Why did nobody choose otherwise? `EPIC-26` names each counter and defines none.
   The same gap let PFR leave out a 3-bet.

**Stores (7 to 10).** `Sqlable::select_all` returns a `Vec`, so it has no place for an
error. The others had a place and did not use it. The `Sqlable` doc says that
`insert` "should not throw if the record is already there". `HUPResult` does that;
`SevenFiveBCM` did not (8).

Origin kind: 1 and 7 to 10 written wrong; 2 to 6 and PFR never specified.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `compute__range_player`, `compute__dead_cards_filter_a_range` | A range seat | One range seat in each |
| `compute__monte_carlo_matches_exact_within_tolerance` | Sampled odds equal exact odds. The right test | Only for known hands. Not for ranges |
| `three_bet_and_fold_to_three_bet`, `check_raise_detected` | A raise, a re-raise, a fold | No all-in, and no player who raises twice |
| `ratios_handle_division_by_zero` | No chances | Nothing checks that a count is not more than its chances |
| `load_rank_map__missing_file_is_err` | A missing file | Not a cut-off one |
| `db_is_valid` test | A good database | Not one with no table |
| Pluribus corpus tests | 10,000 real hands | All the lines are good |

## Contributing factors

- A wrong percentage looks like a right one. None of these faults stops a program.
- `parse_isizes_still_reads_nonsense_as_zero` is a test that records lenient reading
  as right. It made lenient look like the plan.

## Same fault in other places

By reading, except where it says run:

| Where I looked | Result |
|---|---|
| `SevenFiveBCM::select_all` | **Live.** A missing table gives an empty list (`src/analysis/store/bcm/binary_card_map.rs:418`) |
| `HUPResult::db_count`, `select_all` | The same, kept on purpose. The defect doc says so |
| `src/casino/table.rs:2590` to `2786` | **Worth a look.** At showdown, an error becomes `Eval::default()` in five places |
| `CaseEvals::from_holdem_at_*` | Drops a runout that gives an error. Known, in the debt list |
| Flop, and turn and river stats | Two copies of the check-raise code. Both were fixed |

## The fix against the cause

Cause 1 is gone for these cases. Cause 2 is gone for the counters that changed: the
rules are in the doc comments and tests. Cause 3 is still there: the `Sqlable` trait
cannot report a failed read.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| A test that compares sampled range odds with a full count of the legal deals | 1 | test | done, `range_seats_are_uniform_over_the_deals_that_fit` |
| A test for each fault | The faults | test | done, `e8117676`, `3a018691` |
| A test that plays many bot hands and checks that every count is at most its chances | 1, 2 | test | open |
| A definition for every counter in `PlayerStats`, with an all-in example | 2 | doc | open |
| Give `Sqlable::select_all` a `Result`. This breaks callers | 3 | type | open |
| Check the five `Eval::default()` arms at showdown | 3 | review | open |

## Not known

- How far off real bot games were. No game was replayed with the old and new stats.
- If anyone used two range seats with sampling. Only this repository was searched.
