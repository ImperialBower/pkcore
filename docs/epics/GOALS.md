# Goals

This file has three goals. **Work on Goal 2, then on Goal 3.** Goal 1 is
done. It stays here so that its checks can be run again. Deliverable IDs do
not repeat: Goal 1 has D-1 to D-6, Goal 2 has D-7 to D-12, and Goal 3 starts
at D-13.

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
| D-7 | The README leads to the toy pages and to the solver commands | Run: `sed -n 1,60p README.md`<br>See: the play links `https://imperialbower.github.io/pktoy/kuhn/` and `https://imperialbower.github.io/pktoy/leduc/`, and the commands `--example toy_bench` and `make oracle-river` | shown 2026-12-29 a5888bc0 |
| D-8 | The README ends where the use ends | Run: `wc -l README.md; grep -c -e '^## TODO' -e '^## Potential Libraries' -e '^## TMI' README.md`<br>See: 600 lines or fewer (774 today), then a count of `0` (3 today). The text that left is in `docs/` | todo |
| D-9 | The root holds project files only | Run: `git ls-files ':(glob)*'`<br>See: 21 names or fewer (24 today). None is `pkcore-v0.7.0.epub`, `DIARY.md` or `DIARY_LINKED.md` | shown 2026-12-29 a5888bc0 |
| D-10 | The security policy names the current version, and a check keeps it so | Run (new): `make check-docs`<br>See: `OK: SECURITY.md supports 0.NN.x`, where `0.NN` is the minor version in `Cargo.toml`. With a wrong number in `SECURITY.md`, the command fails | shown 2026-12-29 a5888bc0 |
| D-11 | A person sees how fast each solver is on the recorded spots | Run: `make oracle-river`<br>See: each row of the table has two new cells: seconds for pkcore and seconds for the oracle, both solved to 0.5% of the pot | shown 2026-12-29 a5888bc0 |
| D-12 | pkcore's river tree has a raise, and the two solvers agree on it | Run: `cargo test --features full --test oracle_river`<br>See: `test result: ok` with 7 tests (6 today). The new one checks a recorded spot with `"max_raises": 2`, which is one bet and one raise. No oracle binary is needed | shown 2026-12-29 a5888bc0 |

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

# Goal 3: the fast river and the safe pile (after Goal 2)

**pkcore solves every recorded river spot in at most 10 times the seconds
that `noambrown/poker_solver` needs, and no card type has a `Pile` method
that panics because the type cannot do it.**

Why: these are two of the largest faults in
`docs/analysis/PAGEANT_PKCORE_VS_POKER_SOLVER.md`. The river solver walks the
tree once for each pair of hands, and is about 65 to 2,600 times slower than
`poker_solver` (`docs/EPIC-129_RESULTS.md`). The `Pile` trait asks every card
type for methods that some cannot do, so `src/` has 46 `unimplemented!` calls.

Set: 2026-12-29

## Deliverables

| ID | Deliverable | Show | Status |
|---|---|---|---|
| D-17 | pkcore's trees take any number of raises, on the turn and on the river, and the two solvers agree on a river spot with three raises | Run: `make oracle-river`<br>See: a seventh row, for a spot with `"max_raises": 4` (one bet and three raises), and `yes` in its last cell | shown 2026-12-30 uncommitted |
| D-13 | pkcore has a second river solver that walks the tree once for a whole range, and it agrees with the oracle | Run: `make oracle-river`<br>See: each row has a new cell, the seconds for the fast solver. `Agrees` is `yes` in each row, and it now covers the fast solver too | shown 2026-12-30 uncommitted |
| D-14 | The fast solver is fast | Run: `make oracle-river`<br>See: in each row, the fast solver's seconds are at most 10 times the oracle's. Both go to 0.5% of the pot | shown 2026-12-30 uncommitted |
| D-15 | Every card type can give a card by its place, and can be cleaned | Run (new): `cargo run --example pile`<br>See: one line for each type that has `Pile`, with its first card from `card_at(0)` and its cards after `clean()`. No panic. Today `Seven` panics on both | shown 2026-12-30 uncommitted |
| D-16 | A type that cannot add, swap or find the nuts does not have the method | Run: `git grep -nE '^[^/]*unimplemented!' -- src`<br>See: no lines (46 today). Then run (new): `cargo test --doc Pile`<br>See: `test result: ok`, with a `compile fail` test that calls `add` on a `Five` | shown 2026-12-30 uncommitted |

Status is `todo`, `doing`, or `shown <YYYY-MM-DD> <short commit>`.

## Not goals

- Do not remove or change the solver that walks by pairs. It stays as the check on the fast one.
- Do not start the `pksolver` repo. No flop, no fast turn solver, no threads and no GPU.
- Do not read or copy `poker_solver` code to write pkcore code. Run it as an oracle only.
- Do not swap an `unimplemented!` for another panic, or for an empty or wrong answer.
- Do not merge the card collection types, and do not split large files.
- Do not add a dependency, and do not loosen a tolerance to make a check pass.

## Assumptions

- D-17 comes first, although its number is the highest. The developer added it on 2026-12-29. The fast solver can then be tested on spots with many raises.
- D-17 changes `BetSizings::river_raise` (yes or no) to a number, `max_raises`. As in `poker_solver`, the first bet counts as one, and the limit is for each street.
- D-17 adds a test, so D-12's check now shows 8 tests, not 7.
- The fast solver goes into pkcore, for the river only. EPIC-131 plans it for `pksolver`, so EPIC-131 needs a note.
- "At most 10 times" is a target, not a measurement. Nobody has timed such a solver in pkcore.
- The two pkcore solvers are compared by score and game value, not by exact strategy. The pair solver changes its regrets between pairs, so the numbers differ.
- `add`, `swap` and `the_nuts` (with `evals`) move from `Pile` to small new traits. This breaks the public API. The version and the changelog must say so.
- `pkcore.py` and `pkcore.js` use `Pile`. They change after the release, not in this goal.
- `docs/TECHNICAL_DEBT.md` says the `Pile` panics are on purpose. D-16 reverses that, so the note and the `#[should_panic]` tests for these methods change with it.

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
