---
type: Dataset
title: HUP equity databases
description: The heads-up preflop (HUP) SQLite database family, its single-table schema, and the tools that build and query it.
resource: https://github.com/ImperialBower/pkcore/tree/main/data
tags: [equity, sqlite, preflop, hup]
timestamp: '2026-12-31T00:00:00Z'
---

# What these are

Precomputed heads-up preflop equity results — one row per distinct
starting-hand matchup — persisted in SQLite and loaded through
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

* `examples/calc.rs` — computes matchup results.
* `examples/insert_distinct.rs` — inserts distinct matchups.
* `examples/hup_dump.rs` — dumps database contents.
* `examples/audit_hups.rs` (`make audit-hups`) — counts every matchup again
  without pkcore code and compares `generated/hups.bin` and `hups.db`.
* `examples/export_hups_bin.rs` — exports the binary form
  (`generated/hups.bin`, plus the zstd-compressed `bcm.zst` via
  `generate_bcm`).
* `data/holding/` — working files for gap-filling the matrix
  (`gaps.txt`, `current_hups.csv`, `remaining_unique_shus.csv`,
  `hu_nash_equilibrium`).

# Citations

[1] [hup.rs](https://github.com/ImperialBower/pkcore/blob/main/src/analysis/store/db/hup.rs)
