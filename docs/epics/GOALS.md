# Goal

**A person can run pkcore's own commands and see two things: Kuhn and Leduc
solved by every textbook algorithm beside the reference numbers, and
pkcore's river solver agreeing with `noambrown/poker_solver` on five fixed
spots.**

Why: the comparison found three gaps. pkcore has one toy game, one textbook
algorithm, and a river solver that no other solver has ever checked. The
plans are EPIC-127, EPIC-128 and EPIC-129 in `docs/epics/`.

Set: 2026-12-24

## Deliverables

| ID | Deliverable | Show | Status |
|---|---|---|---|
| D-1 | Leduc is a game pkcore can walk and measure (EPIC-127) | Run (new): `cargo run --features full --example leduc_tree`<br>See: the Leduc rules, the information-set count that EPIC-127 records, and the uniform profile's `NashGap` | shown 2026-12-24 0dc19975 |
| D-2 | One algorithm converges on Kuhn through the new bench (EPIC-128, Phases 0–2 and 5) | Run (new): `cargo run --features full --example toy_bench -- --game kuhn --algo cfr+ --alternating`<br>See: one table row with seven cells, 25 to 1,600 iterations; the last cell is `0.000104` or less | shown 2026-12-24 5aefa2a8 |
| D-3 | Every algorithm runs on Leduc beside the reference numbers (EPIC-128, the rest) | Run (new): `cargo run --features full --example toy_bench -- --game leduc --oracle`<br>See: rows for CFR, CFR+, Linear CFR, DCFR, MCCFR and Fictitious Play, with the oracle's row under each; at 1,600 each deterministic pkcore cell is at most twice the oracle's, except plain `cfr`, which is at most 2.5 times, and simultaneous `linear cfr`, which is at most 3 times (EPIC-128, As built 1) | shown 2026-12-24 868c6230 |
| D-4 | The river solver stops at its target and reports percent of pot (EPIC-129, items 3c and 3d) | Run: `cargo run --features full --example gto_solver`<br>See: `Iterations run` is less than `Max iters`, and the exploitability line also shows percent of pot | shown 2026-12-24 df666770 |
| D-5 | pkcore reads a river spot and the oracle's strategy from files, and its best response agrees with the oracle (EPIC-129, Phases 1–4) | Run (new): `cargo test --features full --test oracle_river`<br>See: `test result: ok`, with all five fixtures checked and no oracle binary needed | shown 2026-12-24 6eaf17e3 |
| D-6 | The live cross-check runs with one command (EPIC-129, items 0d, 4b, 4e) | Run (new): `make oracle-river`<br>See: a table of five rows; each score is within `1e-6 × pot` of the oracle's number, and each game value differs by less than 0.5% of pot | shown 2026-12-24 e743781a |

Status is `todo`, `doing`, or `shown <YYYY-MM-DD> <short commit>`.

## Already true

- Kuhn and vanilla CFR exist (`src/games/kuhn.rs`).
- The oracle checkout is at `../../noambrown/poker_solver`, commit `6a10442`.
- The reference numbers are in `docs/analysis/ANALYSIS_Noam_Brown_Poker_Solver.md`.

## Not goals

- Do not start the pksolver block (EPIC-130 to EPIC-139): no vectorised engine, no raises in the tree.
- Do not read or copy `poker_solver` code to write pkcore code. Run it as an oracle only. Take algorithms from the papers.
- Do not vendor the oracle, and do not add it to `make ayce` or to CI.
- Do not add a dependency. `tabular` stays opt-in. The default build does not change.
- Do not change an existing Kuhn test or loosen a tolerance to make a check pass.
- Do not fix the items in the pageant report (README length, the `Pile` trait, large files).

## Assumptions

- "The epics" are EPIC-127, EPIC-128 and EPIC-129. The amended EPIC-130, 131, 132 and 137 are not part of this goal.
- D-4 shows through `examples/gto_solver.rs`. The example gets a target it can reach.
- D-3 uses the half-bet Leduc rules, because the oracle's numbers are for that game.

## For agents

1. Before you start a task, name the deliverable it serves (`D-n`). If it
   serves none, say so and ask before you do it.
2. Unless told otherwise, work on the first deliverable that is not `shown`.
3. A deliverable is done only when its Run step gives its See result. Check
   it with `/showme D-n`. Passing tests are not enough.
4. Do not do things in "Not goals". If one of them blocks you, stop and say so.
5. Do not edit the Goal, the Deliverables text, or Not goals. Propose the
   change to the developer.
