# Defect: the heads-up preflop chart has wrong rows

**File:** `docs/defects/DEFECT_072_preflop_chart_wrong_rows.md`  
**Date:** 2026-12-30  
**Severity:** High — wrong odds from the public API, and bots play from them  
**Status:** Fixed in `0.28.1`  
**Fixed in:** `0.28.1` (`ad5747ec`)  
**RCA:** [RCA_072](RCA_072_preflop_chart_wrong_rows.md)  
**Found by:** a check of the suit twins in `examples/preflop.rs`

---

## Summary

39,395 of the 812,175 rows in `generated/hups.bin` were wrong (4.9%), in 2,545 of
the 47,008 different matchups. For A♠ 9♠ against A♥ 5♠:

| | Wins | Losses | Ties |
|---|---|---|---|
| Chart | 483,740 | 970,762 | 257,802 |
| Exact | 1,044,491 | 410,011 | 257,802 |

`HUPResult::lookup`, `SortedHeadsUp::hup_result`, `Versus::hups_at_deal` and
`preflop_charts: hup` read the chart. `src/bot/hand_order_table.rs` comes from it,
so the bots' hand order was a little wrong too: AKs had 65.8% against a random
hand, not 67.0%.

---

## Root Cause

`Masked::shifts` gives the same matchup in other suits. It looked for matchups
with the same `SuitTexture` and the same ranks, also with the two hands turned
round. But the texture depends on which hand is higher. With the hands turned
round, the same texture can be another matchup: A♠ 5♠ - A♥ 9♠ for A♠ 9♠ - A♥ 5♠.

The chart was made with one count for each group, copied to the whole group. So
some matchups got the odds of another one. This fault made 14,882 of the wrong
rows (38%).

The other 24,513 (62%) have odds that were already wrong in `data/hups.db` in
August 2023, and were copied into the chart later:

- 23,141 rows: `SuitTexture` had only seven kinds then, so different matchups
  looked the same.
- 1,372 rows: the wins and losses did not change places when the hands did.

Both faults were corrected in the code by 2023-09-15 (`4db372e4`), but the saved
rows were not made again.

`HUPResult::shifts` had a second fault: it kept the wins and losses in place if
the two hands have the same ranks. No shift showed it, because `Masked::shifts`
left those shifts out.

---

## Fix

- `Masked::shifts` and `HUPResult::shifts` now change the suits of the cards, in
  all 24 orders. They no longer read the texture.
- Every matchup was counted again over all 2,598,960 boards. Only the wrong rows
  in `generated/hups.db` were changed. `hups.bin` and `hand_order_table.rs` were
  made again from it.
- `data/csv/shus/distinct_masked_shus.csv` was made with the old shifts and missed
  3,003 of the 47,008 matchups. `examples/export_distinct_shus.rs` made it again.
- All six old databases in `data/` had wrong rows. Five were not used and are
  deleted. `data/sample_hups.db` is corrected.

The count agrees exactly with the 772,780 rows that were not changed.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `shifts__only_the_same_matchup` | no shift is another matchup |
| `shifts__same_ranks` | shifts that turn the hands round are there |
| `shifts__blank_has_none` | a blank matchup has no shifts |
| `shifty__shifts__keep_the_odds_with_the_hand` | the odds follow the hand |
| `lookup__exact_counts` | five rows that were wrong, or near one, against exact counts |
| `lookup__shifts_have_the_same_odds` | one chart row in 97 agrees with all its shifts |
| `distinct__count` (ignored until `0.28.3`) | there are 47,008 different matchups |

`distinct` in `sorted_heads_up.rs` (ignored, slow) looked for 4 of the 6 shifts,
so it could fail by chance. It now looks for all of them.

---

## Prevention

One chart row in 97 is now checked against its shifts, and five rows against exact
counts. `make audit-hups` counts the whole chart again without pkcore code; run it
each time the chart changes. The RCA lists what is still open.
