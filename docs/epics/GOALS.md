# Goals

This file has two goals. **Work on Goal 2.** Goal 1 is done. It stays
here so that its checks can be run again. Deliverable IDs do not repeat:
Goal 1 has D-1 to D-6, and Goal 2 starts at D-7.

# Goal 2: the front door and the raise

**A stranger gets from pkcore's README to a live page in two minutes, and
pkcore's river solver solves a spot with a raise, agrees with
`noambrown/poker_solver` on it, and shows its speed beside it.**

Why: the pageant found where pkcore loses points. The README is 774 lines
and does not name its two toy pages. The root is crowded and the security
policy names an old version. The river solver has no raise, and nobody
has timed it. The report is
`docs/analysis/PAGEANT_PKCORE_VS_POKER_SOLVER.md`.

Set: 2026-12-28

## Deliverables

| ID | Deliverable | Show | Status |
|---|---|---|---|
| D-7 | The README leads to the toy pages and to the solver commands | Run: `sed -n 1,60p README.md`<br>See: the play links `https://imperialbower.github.io/pktoy/kuhn/` and `https://imperialbower.github.io/pktoy/leduc/`, and the commands `--example toy_bench` and `make oracle-river` | shown 2026-12-29 ad0cfe5a |
| D-8 | The README ends where the use ends | Run: `wc -l README.md; grep -c -e '^## TODO' -e '^## Potential Libraries' -e '^## TMI' README.md`<br>See: 600 lines or fewer (774 today), then a count of `0` (3 today). The text that left is in `docs/` | todo |
| D-9 | The root holds project files only | Run: `git ls-files ':(glob)*'`<br>See: 21 names or fewer (24 today). None is `pkcore-v0.7.0.epub`, `DIARY.md` or `DIARY_LINKED.md` | todo |
| D-10 | The security policy names the current version, and a check keeps it so | Run (new): `make check-docs`<br>See: `OK: SECURITY.md supports 0.NN.x`, where `0.NN` is the minor version in `Cargo.toml`. With a wrong number in `SECURITY.md`, the command fails | todo |
| D-11 | A person sees how fast each solver is on the recorded spots | Run: `make oracle-river`<br>See: each row of the table has two new cells: seconds for pkcore and seconds for the oracle, both solved to 0.5% of the pot | todo |
| D-12 | pkcore's river tree has a raise, and the two solvers agree on it | Run: `cargo test --features full --test oracle_river`<br>See: `test result: ok` with 7 tests (6 today). The new one checks a recorded spot with `"max_raises": 2`, which is one bet and one raise. No oracle binary is needed | todo |

Status is `todo`, `doing`, or `shown <YYYY-MM-DD> <short commit>`.

## Not goals

- Do not build the fast loop (the range-at-once walk of EPIC-131) or any other part of the pksolver block. The raise in D-12 is the one exception.
- Do not read or copy `poker_solver` code to write pkcore code. Run it as an oracle only. Do not vendor it, and do not add it to `make ayce` or to CI.
- Do not change the toy repo (`pktoy`), and do not build a new page. This goal is for this repo.
- Do not fix the `Pile` trait, and do not split large files such as `src/games/razz/california.rs`.
- Do not add a dependency. The default build does not change.
- Do not change an existing test or loosen a tolerance to make a check pass. The one exception is `raises_are_refused_by_name`, for D-12.

## Assumptions

- The raise goes into pkcore's own `GameTree`. EPIC-132 says raises belong to `pksolver` and change no pkcore code. The developer chose pkcore on 2026-12-28, so EPIC-132 needs a note.
- D-12 is one raise on the river. `max_raises` counts the first bet as one, so the spot has `"max_raises": 2`. More raises come later.
- D-12 needs a new recording, `tests/fixtures/oracle/river/6_*.json`, made with `make oracle-record`.
- D-8 moves the TODO, libraries and TMI sections to `docs/`. The long Examples section stays in the README.
- D-9 moves the two diaries and the e-book to `docs/`, and `make diary-links` follows them.
- D-10's check is a new Makefile target, not a Rust test.

# Goal 1: the toy bench and the river oracle (done 2026-12-24)

**Everything in this section is history.** Its Not goals and Assumptions
ended with it. They do not bind Goal 2. The text is kept as it was.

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

D-12 adds a sixth spot. After it, D-5 and D-6 show six rows, not five.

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

# For agents

1. Before you start a task, name the deliverable it serves (`D-n`). If it
   serves none, say so and ask before you do it.
2. Unless told otherwise, work on the first deliverable that is not `shown`.
   Today that is in Goal 2.
3. A deliverable is done only when its Run step gives its See result. Check
   it with `/showme D-n`. Passing tests are not enough.
4. Do not do things in the "Not goals" of the goal you work on. If one of
   them blocks you, stop and say so.
5. Do not edit a Goal, the Deliverables text, or Not goals. Propose the
   change to the developer.
