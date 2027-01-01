# RCA: the heads-up preflop chart has wrong rows

**Defect:** [DEFECT_072](DEFECT_072_preflop_chart_wrong_rows.md)  
**Date:** 2026-12-31  
**Fixed by:** `ad5747ec` 0.28.1: correct the preflop chart and the suit twins (`0.28.1`, not tagged yet)  
**Introduced by:** three commits, see [Why it was made](#why-it-was-made). First: `2b32dd80` getting closer preflop, 2023-07-27  
**Lived:** 1,251 days, from the first wrong rows (`e3a1533b`, 2023-07-28) to the fix (2026-12-30). In tags `v0.0.11` to `v0.28.0`; the full chart from `v0.0.14`  
**Found by:** a check of the suit twins while `examples/preflop.rs` was being fixed  
**Cause check:** confirmed by run

## Root cause

1. **Stored odds were never made again after the code that copied them was
   corrected.** Results went from one database to the next for three years. Each
   code fix left the old wrong rows in place, and later copies spread them.
2. **No automatic check compared the chart with anything outside the chart.** The
   known answer, 47,008 different matchups, was in the repository from 2023 as a
   comment. The code gave another number, and nothing failed.

## What happened

To save time, one count was copied to all suit twins of a matchup: the same
matchup in other suits. The rule for "twin" was wrong, in three ways over time.
39,395 of 812,175 rows got wrong odds. A♠ 9♠ against A♥ 5♠ showed 28.3% wins; the
exact count is 61.0%. The public lookups and the bots' hand order used these rows.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2023-07-27 | `2b32dd80` | `HUPResult` gets suit shifts. They do not swap wins and losses when the hands trade places |
| 2023-07-28 | `e3a1533b` | First wrong rows in git: 99 in `data/sample_hups.db` |
| 2023-08-08 | `5a460c8d` | `SuitTexture` is added, with seven kinds |
| 2023-08-12 | `5d7b6b4c` | `Masked::shifts` uses texture and ranks to find twins |
| 2023-08-13 | `3fd822e1` | `examples/inc.rs` copies odds to twins: 2,627 new wrong rows in `data/hups.db` |
| 2023-08-20 | `b7141ea9`, `a13d5dbe` | `examples/audit.rs` is added. 1,069 rows corrected, 302 dropped, 1,485 stay wrong |
| 2023-09-15 | `4db372e4` | More kinds of texture, and the swap is fixed. The same commit adds the inverted lookup, which is the fault that DEFECT_072 names. Stored rows are not made again |
| 2025-07-29 | `3b40ec5b` | The old rows, 1,522 of them wrong, start `generated/hups.db` |
| 2025-08-06 | `2101760d` | `examples/unq.rs` copies every row to its twins: 36,779 wrong |
| 2025-08-25 | `52fafc5a` | The database is complete: 39,395 wrong |
| 2026-03-23 | `e13a806e` | `generated/hups.bin` is made from it and put in the library |
| 2026-07-31 | `831af460` | DECON-10 records that the two ways to find twins do not agree |
| 2026-08-21 | `6992afcb` | The `TODO DEFECT` marker on `Masked`, there since `4db372e4`, is retired |
| 2026-09-02 | `0ed358b2` | The bots' hand order is made from the chart |
| 2026-12-30 | `ad5747ec` | Fixed |

## Why it was made

1. Why were rows wrong? Because they held the odds of another matchup, or their own
   odds with wins and losses swapped. Every wrong row was compared with the exact
   counts and with the older databases:

   | Source of the wrong odds | Rows |
   |---|---|
   | Wins and losses not swapped (`2b32dd80`) | 1,372 |
   | Seven textures were too few (`5a460c8d`, `5d7b6b4c`) | 23,141 |
   | Inverted lookup (`4db372e4`) | 14,882 |

   So 24,513 rows (62%) have odds that were already wrong in `data/hups.db` on
   2023-08-20. The fault that DEFECT_072 names made only the other 38%.
2. Why did the twin rule give other matchups? Because it compared a label, not the
   cards. With seven labels, A♠ K♠ - J♠ 5♥ and A♠ K♠ - J♥ 5♠ were the same. With
   sixteen, the label still depended on which hand is higher
   (`src/arrays/matchups/masked.rs:596` at `233779f6`).
3. Why did old errors stay after the 2023 fixes? Because the tools skip a matchup
   that is already in the database (`examples/insert_distinct.rs`, `unq.rs`). They
   add rows. They do not correct them.
4. Why did nobody make the rows again? Because nothing said that a stored row
   depends on the version of the twin code. A row does not show if it was counted
   or copied.

Origin kind: written wrong, three times. Two were corrected in the code only.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `distinct` count | `examples/distinct.rs` printed 44,161, later 47,320, next to `TARGET: 47,008` | A person had to read it. No test compared the numbers |
| `shifty__shifts` tests | 7♦ 7♣ - 6♠ 6♥ | Two pairs with four suits have no false twins |
| `defect_type4_1123` tests | There are 24 shifts | They count the shifts. They do not look at which ones. Ignored since `10e30609` |
| `fold` and `fold_inverted` tests | The odds of a twin that the test gives | The twin was right. The fault was in the choice of twins |
| `db_is_valid` | No row is there two times | It does not read the odds |
| `table_matches_the_chart` | The hand order agrees with the chart | Both come from the same wrong rows |
| AA against KK is 0.8195 (`src/bot/preflop_equity.rs`) | One well-known matchup | Its rows were right |
| `examples/audit.rs` | Counts random rows again and stops on an error | A person must run it. It needs the card-map file. It picks from a list in which 1,298 of 47,125 rows were wrong, so one short run could pass |

## Contributing factors

- A full count was slow in 2023, so copying was attractive. An exact count of all
  matchups took 135 seconds on 2026-12-30.
- Most tests of this code are ignored, because the old `shifts` read all 812,175
  matchups.
- Three warnings were in the repository and did not lead to a check of the chart:
  the "TODO: Defect watch" notes on `SuitTexture`, the `TODO DEFECT` marker, and
  DECON-10. The marker was retired because the two `defect_type4` tests passed.

## Same fault in other places

As found. On 2026-12-31 the first five databases in `data/` were deleted and
`sample_hups.db` was corrected.

| Where I looked | Result |
|---|---|
| `generated/hups.db` now | 0 wrong rows |
| `data/hups.db` | 1,522 of 34,854 rows wrong |
| `data/last_hups.db` | 1,522 of 33,699 wrong |
| `data/clean_hups.db` | 3,036 of 88,069 wrong |
| `data/old_clean_hups.db` | 2,062 of 58,062 wrong |
| `data/dhups.db` | 761 of 22,529 wrong |
| `data/sample_hups.db` | 99 of 3,506 wrong. Two tests use it, but they do not read the odds |
| `data/csv/shus/distinct_masked_shus.csv` | Missed 3,003 of 47,008 matchups until 2026-12-31. `audit.rs` and `insert_distinct.rs` read it |
| `Masked::my_shifts` | No false twins: the same texture and the same ranks always give one matchup. It can miss twins that trade places |

## The fix against the cause

The fix removes the faults and every wrong row in the chart. It removes only part of
the causes:

- **Twin rule:** removed. It now changes the suits of the cards and uses no label.
- **Old rows:** corrected one time. The copying tools still skip existing rows.
- **No outside check:** partly removed. `lookup__exact_counts` checks five rows.
  `lookup__shifts_have_the_same_odds` finds twins that disagree, but not a group in
  which every row has the same wrong odds. The count of 47,008 is in tests that are
  ignored, and CI does not run them.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| Find twins from the cards (`in_other_suits`) | Wrong twin rule | code | done, `ad5747ec` |
| Check one chart row in 97 against its twins | No outside check | test | done, `ad5747ec` |
| `make audit-hups`: counts one matchup from each of the 47,008 groups, with its own hand ranker, and compares the chart | No outside check | tool, run when the chart changes | done 2026-12-31, `examples/audit_hups.rs` |
| Pin a checksum of `generated/hups.bin` in a test, so that a new chart fails until the tool above has passed | Old rows, no outside check | test | done 2026-12-31, `chart_is_the_audited_one` |
| Run the 47,008 count in CI | No outside check | CI | done 2026-12-31 in `0.28.3`, `distinct__count` is no longer ignored |
| Make `distinct_masked_shus.csv` again | Audit cannot pick 3,003 matchups | data | done 2026-12-31, `distinct_from_csv_has_every_matchup_once` |
| Delete five unused databases in `data/`; correct `sample_hups.db` | Old rows copied again | data | done 2026-12-31, `sample_db_agrees_with_the_chart` |

## Not known

- If `audit.rs` was run on the full 2025 database. No commit or note says so.
- How 88 of the 14,882 rows got their odds. They hold the odds of a matchup with the
  same ranks, but not of a direct false twin. Likely: a wrong row was copied again.

**How this was checked:** the new tests were added to a copy of `233779f6` and run
there: 5 of 6 fail, and `shifts__blank_has_none` passes. Each old database was read
from git and compared with the exact counts. The three sources were separated by
comparing the wrong odds with the older databases; the textures were computed again
in a script. The exact counts first used pkcore's own hand ranker. `make audit-hups`
uses no pkcore code and agrees: 0 wrong rows now, 39,395 before, and no row that was
right was changed.
