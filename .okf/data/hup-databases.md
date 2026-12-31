---
type: Dataset
title: HUP equity databases
description: The heads-up preflop (HUP) odds chart as SQLite and as the embedded binary, its schema, and the steps to change and check it.
resource: https://github.com/ImperialBower/pkcore/tree/main/data
tags: [equity, sqlite, preflop, hup]
timestamp: '2026-12-31T00:00:00Z'
---

# What these are

Precomputed heads-up preflop equity results, one row for each pair of
starting hands (812,175). Many rows are the same matchup in other suits; 47,008
are truly different. The library reads the embedded `generated/hups.bin`
(`HUPResult::lookup`, feature `hup-charts`). The SQLite form is read through
`analysis::store::db::hup::HUPResult` (`Sqlable` trait, `store`
feature). The path is read from the `HUPS_DB_PATH` environment variable
and defaults to `generated/hups.db`, which is in git.

# Schema

All databases in the family share one table:

| Column | Type | Description |
|---|---|---|
| `id` | integer PK | Row id. |
| `higher` | integer | Higher starting hand, encoded as a `Bard` bit representation. |
| `lower` | integer | Lower starting hand, encoded as a `Bard`. |
| `higher_wins` | integer | Boards won by the higher hand. |
| `lower_wins` | integer | Boards won by the lower hand. |
| `ties` | integer | Split-pot boards. |

In Rust this surfaces as `HUPResult { higher: Bard, lower: Bard, odds:
WinLoseDraw }`.

# The files

| File | Rows | Note |
|---|---|---|
| `generated/hups.db` | 812,175 | All matchups. `generated/hups.bin` is made from it. |
| `data/sample_hups.db` | 3,506 | A small sample for tests. |

`make audit-hups` checks the first against an exact count. The test
`sample_db_agrees_with_the_chart` checks the second. Five older snapshots in
`data/` had wrong rows and were deleted on 2026-12-31 (DEFECT_072); they are in
the git history.

# Pipeline and tools

* `examples/insert_distinct.rs` — inserts distinct matchups. It skips a matchup
  that is already there, so it does not correct a wrong row.
* `examples/export_distinct_shus.rs` — makes the list that it reads,
  `data/csv/shus/distinct_masked_shus.csv` (47,008 rows).
* `examples/hup_dump.rs` — dumps database contents.
* `examples/audit_hups.rs` (`make audit-hups`) — counts every matchup again
  without pkcore code and compares `generated/hups.bin` and `hups.db`.
* `examples/export_hups_bin.rs` — exports the binary form
  (`generated/hups.bin`). `examples/generate_bcm.rs` makes `bcm.zst`.
* `data/holding/` — working files for gap-filling the matrix
  (`gaps.txt`, `current_hups.csv`, `remaining_unique_shus.csv`,
  `hu_nash_equilibrium`). Old; the odds in them are not checked.

# To change the chart

1. Change `generated/hups.db`. Keep a copy of the old file.
2. Run `make generate-hups-bin`.
3. Run `make audit-hups OLD=<old file>`. It must pass.
4. Put the checksum that it prints in `AUDITED`, in
   `src/analysis/store/embedded/hup_cache.rs`.
5. Make the bots' hand order again: `cargo run --release --example
   export_hand_order > src/bot/hand_order_table.rs`.

Why these steps: [preflop chart and suit twins](/pitfalls/preflop-chart-suit-twins.md).

# Citations

[1] [hup.rs](https://github.com/ImperialBower/pkcore/blob/main/src/analysis/store/db/hup.rs)
