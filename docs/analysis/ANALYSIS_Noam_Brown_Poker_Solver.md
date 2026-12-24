# Gap Analysis: `noambrown/poker_solver` and pkcore

> **Provenance.** Written 2026-12-24. pkcore `main` @ `682f4ddf` (`0.25.4`,
> `Cargo.toml:4`). `noambrown/poker_solver` @ `6a10442` (2026-01-05, MIT,
> two commits), read from a local checkout at
> `~/src/github.com/noambrown/poker_solver`.
>
> **What was run.** The reference Python solver, on Kuhn and Leduc, with
> `python3 -I -B` (Python 3.13.7). Its numbers are in
> [Reference numbers](#reference-numbers).
>
> **What was not run.** The C++ river solver was not built. The Python river
> solver and the GUI were not run. No pkcore test was run. Every statement
> about those parts comes from reading the code, and says so where it
> matters.
>
> **Citations.** `ps:` means a path inside the `poker_solver` checkout.
> Every other path is in pkcore.

## Verdict

`poker_solver` is small (7,858 lines, 39 files) and does one thing well: it
solves one river betting round, fast, with every standard algorithm, and it
shows the algorithms side by side on two toy games first.

pkcore's solver is broader and better tested, and it is slow and narrow in
exactly the places `poker_solver` is strong.

| | `poker_solver` | pkcore |
|---|---|---|
| Toy games | Kuhn, Leduc | Kuhn |
| Algorithms | CFR, CFR+, Linear CFR, DCFR, MCCFR, Fictitious Play | CFR, CFR+, DCFR |
| Update order | simultaneous or alternating | one mixed scheme, logged as debt |
| Hold'em streets | river | river and turn |
| River tree | bets, raises, all-in, raise cap | bets only |
| Ranges | weight per exact hand | no weights reach the solver |
| Showdown cost | linear in hands | quadratic in hands |
| Spot as a file | yes, JSON | no |
| Tests | none | 47 in the solver file, 54 in Kuhn |
| Checked against another solver | no | no |

Most of the speed and tree gaps are **already planned** in the `pksolver`
block (EPIC-130 to EPIC-139). Three gaps are not planned anywhere. They are
the three new EPICs:

- [EPIC-127 Leduc Poker and the Game Trait](../epics/EPIC-127_Leduc_and_the_Game_Trait.md)
- [EPIC-128 The Algorithm Bench](../epics/EPIC-128_The_Algorithm_Bench.md)
- [EPIC-129 The River Oracle](../epics/EPIC-129_The_River_Oracle.md)

---

## What `poker_solver` is

**Layout.** `ps:python/` is the reference (1,601 lines of algorithms, 704 of
games, 2,435 of command-line and GUI). `ps:cpp/` is the fast river solver
(2,895 lines). There is no test directory, no Makefile and no CI, although
`ps:AGENTS.md:7`, `:15` and `:21` describe them.

**Games.**

- Kuhn poker (`ps:python/src/games/kuhn.py`, 94 lines).
- Leduc poker (`ps:python/src/games/leduc.py`, 243 lines). Ante 1, at most
  two bets a round (`:10`), bets of **1 and 2** (`:71`). The published game
  uses 2 and 4. This is a half-bet Leduc. Its game value is not the one in
  the papers.
- One river betting round of no-limit hold'em
  (`ps:python/src/games/river_holdem.py`, 367 lines).

All three expose the same informal interface: `initial_state`,
`is_terminal`, `current_player`, `chance_outcomes`, `legal_actions`,
`next_state`, `infoset_key`, `terminal_utility`. The toy-game algorithms
are written once against it.

**Algorithms on the toy games.**

| Algorithm | Where | Options |
|---|---|---|
| CFR | `ps:python/src/algorithms/cfr.py:20` | simultaneous or alternating (`:127-138`) |
| CFR+ | same, `use_plus` (`:11`) | floor applied after the walk (`:43-58`); linear averaging (`:117-118`) |
| DCFR | same, `use_dcfr` (`:14-17`) | α 1.5, β 0, γ 2; discount at `ps:python/src/algorithms/infoset.py:34-51` |
| External-sampling MCCFR | `ps:python/src/algorithms/mccfr.py:15` | seeded (`:12`) |
| Fictitious Play | `ps:python/src/algorithms/fictitious_play.py:32` | optimistic, linear, alternating (`:10-13`) |
| Best response, exploitability | `ps:python/src/algorithms/evaluation.py:36-129` | exact; `0.5 × (br0 + br1)` (`:126-129`) |

**The river solver.**

- **Config** (`ps:python/src/games/river_holdem.py:128-143`): board, pot,
  one stack per player, pot-fraction bet sizes, six optional per-player
  lists (first bet, first raise, later raises, for each of the two
  players), an all-in switch, a raise cap, and per-hand weights for each
  range.
- **Tree** (`:211-275`): check or bet; facing a bet, call, fold or raise.
  A bet is `round(pot × size)`, capped at the stack (`:233-236`). A raise
  is sized on the pot after the call (`:257-261`). All-in is added if the
  switch is on (`:239`, `:270`). A bet counts toward the raise cap
  (`:249`, `:349`).
- **Vector form.** One information set per public history, holding a row
  per hand (`ps:python/src/algorithms/vector_cfr.py:31-38`). The walk
  carries one reach number per hand.
- **Showdown in linear time**
  (`ps:python/src/algorithms/vector_eval.py:83-124`,
  `ps:cpp/src/vector_eval.cpp:90-131`): sort the opponent's hands by
  strength once, take running sums of their reach, read each hand's
  win, tie and lose weight from the sums, then subtract the opponent
  hands that share a card with it. A quadratic version is kept for
  checking (`ps:python/src/algorithms/naive_eval.py:16-42`).
- **Algorithms:** CFR, CFR+, Linear CFR and DCFR in C++
  (`ps:cpp/src/trainer.h:9-14`), always alternating
  (`ps:cpp/src/trainer.cpp:366-368`); MCCFR with an optional linear
  weighting (`ps:cpp/src/mccfr.h:13`, `ps:cpp/src/mccfr.cpp:119-139`);
  Fictitious Play in Python only
  (`ps:python/src/algorithms/vector_fp.py:32`).
- **Storage:** flat arrays per node (`ps:cpp/src/trainer.cpp:13-25`),
  `float` by default, `double` with a build switch
  (`ps:cpp/src/trainer.h:22-27`, `ps:cpp/CMakeLists.txt:12`).
- **Output:** exploitability at chosen iteration counts, in chips and in
  percent of pot, with seconds (`ps:cpp/src/main.cpp:451-463`); a stop at a
  target (`:51`); a JSON dump of the whole strategy (`:222-290`).
- **GUI** (`ps:python/src/cli/subgame_gui.py`, 2,108 lines, Tk): a 13×13
  range grid with a paint brush and per-combo weights, a tree form, save
  and load of the subgame JSON, a run button that calls the C++ binary
  (`:1535`), and a solution view with reach probabilities.

**Hand evaluation.** Seven cards are scored by trying all 21 five-card
subsets (`ps:python/src/games/river_holdem.py:94-102`). This runs once per
hand at setup, so its cost does not matter there.

---

## What pkcore has

**The hold'em solver** (`src/analysis/gto/`, 17,959 lines with its range
tables).

- **Variants:** `CfrVariant { Vanilla, CfrPlus, Discounted { alpha, beta,
  gamma } }` (`src/analysis/gto/solver_config.rs:53-78`). Default DCFR
  `1.5 / 0 / 2` (`:80-90`).
- **Traversal:** one walk per `(oop_hand, ip_hand)` pair
  (`src/analysis/gto/solver.rs:831-856`, `:1209-1220`). Regrets change in
  place between pairs. Cost per iteration is hands × hands × nodes.
- **Showdowns:** a `HashMap` from hand pair to winner, built once
  (`src/analysis/gto/solver.rs:104`).
- **Trees:** river and turn (`GameTree::build_river`, `build_turn`). The
  turn tree has a chance node for the river card. Bets only: facing a bet,
  fold or call (`src/analysis/gto/game_tree.rs:808-812`). Bets cap at the
  stack (`:969-986`).
- **Sizes:** one list per street, shared by both players
  (`src/analysis/gto/solver_config.rs:321-328`), as exact fractions
  (`:119-122`). Chips round down (`:267-272`).
- **Ranges:** `Combos`, a set, parsed from range strings. No weights reach
  the solver (`src/analysis/gto/solver.rs:844-850`).
- **Exploitability:** exact, not clairvoyant since `DEFECT_031`
  (`src/analysis/gto/solver.rs:1086-1089`), in chips per hand
  (`:210`).
- **Results:** `SolverResult` to JSON or binary, and a disk cache
  (`src/analysis/gto/solver.rs:323`, `src/analysis/gto/solver_cache.rs`).
- **Tests:** a polarised river with a hand-worked equilibrium
  (`src/analysis/gto/solver.rs:2091-2153`), and bit-for-bit repeatability.

**Kuhn** (`src/games/kuhn.rs`, 1,850 lines): the game, the closed-form
equilibrium (`:664`), a vanilla CFR trainer (`:827`), exact best response
by listing all 64 pure policies (`:1073-1076`), and a test that the game
value converges to −1/18 (`tests/kuhn_poker.rs:242-244`).

**Around it:** a lookup-table hand evaluator, a multi-way equity engine, a
full table engine for several poker variants, typed errors, and a rule
against `unwrap` in library code. `poker_solver` has none of these
and does not try to.

---

## The gaps

"Planned" means an EPIC already covers it. Those rows need no new EPIC.

| # | Capability | `poker_solver` | pkcore today | Covered by |
|---|---|---|---|---|
| 1 | Leduc poker | yes (`ps:python/src/games/leduc.py`) | none; a search for `leduc` in `src/` finds nothing | **EPIC-127 (new)**. EPIC-131 only assumes one exists (`docs/epics/EPIC-131_Vectorised_Engine.md:176-177`) |
| 2 | One game interface for all toy games | yes, informal | none; no `trait` in `src/games/` | **EPIC-127 (new)** |
| 3 | Best response for any game | yes (`ps:python/src/algorithms/evaluation.py:36`) | Kuhn only, 64-policy list (`src/games/kuhn.rs:1073`) | **EPIC-127 (new)** |
| 4 | One meaning of "exploitability" | yes, half the sum | two: sum in Kuhn (`src/games/kuhn.rs:963-966`), half the gap in hold'em (`src/analysis/gto/solver.rs:1086-1089`) | **EPIC-127 (new)**, `NashGap` |
| 5 | Textbook CFR update order | partly, see [Findings](#findings-in-poker_solver) | no; in place, pair by pair (`docs/TECHNICAL_DEBT.md:460`) | **EPIC-128 (new)** for toy games; EPIC-131 for hold'em |
| 6 | Alternating updates | yes | no; out of scope in EPIC-16 (`docs/epics/EPIC-16_DCFR.md:282-290`) | **EPIC-128 (new)**; EPIC-131 (`:104-108`) |
| 7 | Linear CFR by name | yes (`ps:cpp/src/trainer.h:12`) | no | **EPIC-128 (new)**, `CfrVariant::linear()` |
| 8 | External-sampling MCCFR | yes | no; out of scope in EPIC-15 and EPIC-16 | **EPIC-128 (new)**, toy games only |
| 9 | Fictitious Play | yes | no | **EPIC-128 (new)** |
| 10 | Convergence table across algorithms | yes (`ps:python/src/cli/run_exploitability.py:19`) | no; two "faster than vanilla" tests use an all-tie board (`docs/TECHNICAL_DEBT.md:459`) | **EPIC-128 (new)** |
| 11 | A spot as a file | yes (`ps:README.md:34-55`) | no; `SolverConfig` has no serde (`src/analysis/gto/solver_config.rs:408`) | **EPIC-129 (new)**. EPIC-130 plans a TOML file for pksolver only (`:132`) |
| 12 | A strategy as a readable file | yes, keyed by history with labels | node ids and indexes, no labels (`src/analysis/gto/solver.rs:207-221`) | **EPIC-129 (new)** |
| 13 | A check against another solver | no | no; planned, and with no named oracle until 2026-12-24 (`docs/epics/EPIC-130_Reference_Spot.md:133`, `:214`) | **EPIC-129 (new)** names one, river only |
| 14 | Per-hand weights into the solver | yes | no (`src/analysis/gto/solver.rs:844-850`) | **EPIC-129 (new)** for the reference solver; EPIC-131 item 3 (`:109`) for the engine |
| 15 | Stop at a target | yes (`ps:cpp/src/main.cpp:51`) | field exists, never read (`docs/TECHNICAL_DEBT.md:462`) | **EPIC-129 (new)** |
| 16 | Exploitability in percent of pot | yes (`ps:cpp/src/main.cpp:455`) | chips only | **EPIC-129 (new)**; EPIC-134 for the engine |
| 17 | All-in as a switch | yes | no; oversize bets cap (`src/analysis/gto/game_tree.rs:969-986`) | **EPIC-129 (new)**; EPIC-132 for the engine |
| 18 | Raises and a raise cap | yes | no (`src/analysis/gto/game_tree.rs:808-812`) | Planned: EPIC-132 (`docs/epics/EPIC-132_Trees.md:17-22`) |
| 19 | Per-player size lists | yes, in Python | no | Planned: EPIC-132 |
| 20 | Separate "first raise" and "later raise" lists | yes, in Python | no | Was not planned. Now an open question in EPIC-132, item 1a. See [Changes to planned EPICs](#changes-to-planned-epics) |
| 21 | Range-at-once traversal | yes | no | Planned: EPIC-131 (`:19-26`) |
| 22 | Linear-time showdown with blockers | yes | no | Planned: EPIC-131 (`:59-64` in that document) |
| 23 | Flat arrays for regrets | yes | nested `HashMap`s (`src/analysis/gto/regret.rs:97`) | Planned: EPIC-131 |
| 24 | `float` or `double` switch | yes | `f64` only | Not needed. EPIC-131 fixes `f32` storage; EPIC-133 adds `i16` |
| 25 | A range editor and a solution viewer | yes, Tk | none in pkcore | Planned: EPIC-137, in pkgto-web |
| 26 | Reach probabilities in the viewer | yes | — | Was not named. Now in EPIC-137, Work Item 4 and exit criterion 4. See [Changes to planned EPICs](#changes-to-planned-epics) |

**Where pkcore is ahead.** These are not gaps to close; they are reasons the
comparison is not one-sided.

- A turn tree with a river chance node. `poker_solver` is river only.
- Range strings (`"66+, AJo"`). `poker_solver` takes a list of exact hands.
- Exact chip arithmetic. `poker_solver` rounds a decimal.
- An analytic test with a known answer. `poker_solver` has no tests.
- Typed errors, a disk cache, saved results.
- A written record of its own solver defects (`DEFECT_029`, `030`, `031`,
  `045`).

---

## Findings in `poker_solver`

These matter because EPIC-129 uses it as an oracle. All are from reading.
None was confirmed by a run, except where stated.

1. **No tests.** `ps:python/tests` does not exist (checked with `ls`).
   `ps:AGENTS.md:7` and `:31` describe it. The repo's correctness rests on
   its convergence numbers.
2. **Leduc is not the published Leduc.** Bets are 1 and 2
   (`ps:python/src/games/leduc.py:71`). Numbers from it cannot be compared
   with the literature. EPIC-127 models both rule sets for this reason.
3. **The C++ loader ignores the six per-player size lists.** A search for
   `oop_first` in `ps:cpp/` finds nothing; the loader reads `bet_sizes`,
   `include_all_in` and `max_raises`
   (`ps:cpp/src/subgame_config.cpp:379-386`). `ps:README.md:53-54` says the
   lists are optional and does not say the C++ solver drops them. The GUI
   writes them into the file it hands to the C++ binary
   (`ps:python/src/cli/subgame_gui.py:262-270`, `:1535`). So a spot with
   advanced sizes is solved without them. EPIC-129's fixtures use
   `bet_sizes` only, and item 0c confirms this by running.
4. **Python and C++ round a half chip differently.** Python's `round`
   rounds a half to the even number
   (`ps:python/src/games/river_holdem.py:233`). C++ `std::round` rounds it
   away from zero (`ps:cpp/src/river_game.cpp:54`). A pot of 1001 with a
   half-pot bet gives 500 in one and 501 in the other. This is from the
   language rules, not from a run.
5. **Vanilla CFR on the toy games changes regrets during the walk.**
   Without `use_plus`, a regret is added at once
   (`ps:python/src/algorithms/cfr.py:38-41`), and a later visit to the same
   information set in the same iteration reads it (`:84`). CFR+ defers
   (`:43-58`). So "CFR" in its table is the in-place form. pkcore's
   `KuhnCfr` does the same (`src/games/kuhn.rs:878-880`). EPIC-128 builds
   the form where the strategy is frozen for the whole iteration.
6. **Fictitious Play averages per information set without reach weights**
   (`ps:python/src/algorithms/fictitious_play.py:26-29`, `:70-82`). The
   published extensive-form method weights the average by the probability
   of reaching the set (Heinrich, Lanctot and Silver 2015). On Kuhn its
   numbers fall. On Leduc they stop falling: `0.030929` at 800 iterations
   and `0.043996` at 1,600 (measured, see below). That fits the reading.
   It does not prove it; no other cause was ruled out. EPIC-128 builds the
   published form, and its test 4a makes the difference visible.
7. **Linear weighting applies only with CFR+ in the toy trainer**
   (`ps:python/src/algorithms/cfr.py:117-118`). There is no Linear CFR on
   the toy games; the name exists only in C++
   (`ps:cpp/src/trainer.cpp:347-349`).
8. **The build uses `-ffast-math` and `-march=native`**
   (`ps:cpp/CMakeLists.txt:32`). Results can differ between machines in
   the last digits. EPIC-129 compares within a tolerance, not by bits.
9. **The documents describe more than exists.** `ps:AGENTS.md:4` lists an
   algorithm named FLOP; no code has it. `ps:README.md:36` says "both C++
   solvers"; there is one. `ps:AGENTS.md:27` and `:37` mention Rust; there
   is none.

---

## Reference numbers

Measured on 2026-12-24 from `poker_solver` @ `6a10442` with Python 3.13.7:

```sh
python3 -I -B python/src/cli/run_exploitability.py --game kuhn
python3 -I -B python/src/cli/run_exploitability.py --game leduc --algo <name>
```

Exploitability is `0.5 × (br0 + br1)` in chips per hand
(`ps:python/src/algorithms/evaluation.py:126-129`). Columns are iteration
counts. "sim" is simultaneous updates, "alt" is alternating. CFR+ uses
linear averaging. MCCFR uses seed 7, and one of its iterations is one
sampled deal per player, so its columns are not comparable with the others.

**Kuhn** (all rows in 2.9 seconds):

| Algorithm | 25 | 50 | 100 | 200 | 400 | 800 | 1600 |
|---|---|---|---|---|---|---|---|
| CFR, sim | 0.048120 | 0.027034 | 0.023301 | 0.011947 | 0.011118 | 0.008039 | 0.005387 |
| CFR, alt | 0.039037 | 0.027325 | 0.023364 | 0.014968 | 0.010478 | 0.007180 | 0.005127 |
| CFR+, sim | 0.048002 | 0.024623 | 0.015742 | 0.009930 | 0.005547 | 0.003572 | 0.002532 |
| CFR+, alt | 0.003411 | 0.002797 | 0.001194 | 0.000295 | 0.000254 | 0.000141 | 0.000052 |
| DCFR, sim | 0.063903 | 0.024247 | 0.011490 | 0.011264 | 0.006842 | 0.003955 | 0.002237 |
| MCCFR | 0.196201 | 0.148343 | 0.117633 | 0.078709 | 0.052845 | 0.035629 | 0.020856 |
| FP, linear, alt | 0.017960 | 0.011901 | 0.001947 | 0.002964 | 0.001726 | 0.001205 | 0.001070 |

**Leduc, half-bet rules** (CFR and CFR+ about 4.4 minutes each, DCFR 1.9
minutes, Fictitious Play 7.6 minutes, in pure Python):

| Algorithm | 25 | 50 | 100 | 200 | 400 | 800 | 1600 |
|---|---|---|---|---|---|---|---|
| CFR, sim | 0.108020 | 0.066034 | 0.038713 | 0.025884 | 0.017289 | 0.011028 | 0.008085 |
| CFR, alt | 0.167902 | 0.089306 | 0.058172 | 0.034085 | 0.022712 | 0.016269 | 0.011078 |
| CFR+, sim | 0.163586 | 0.069046 | 0.027290 | 0.016189 | 0.008172 | 0.005084 | 0.003332 |
| CFR+, alt | 0.082076 | 0.026805 | 0.011122 | 0.003250 | 0.000898 | 0.000224 | 0.000066 |
| DCFR, sim | 0.054939 | 0.036777 | 0.029152 | 0.023560 | 0.018403 | 0.013352 | 0.009717 |
| MCCFR | 1.315657 | 1.237701 | 1.136333 | 1.002446 | 0.933796 | 0.828834 | 0.549590 |
| FP, linear, alt | 0.080624 | 0.068358 | 0.068226 | 0.038418 | 0.033956 | 0.030929 | 0.043996 |

What the tables say.

- **Alternating CFR+ wins by a wide margin on both games.** At 1,600
  iterations it is about 100 times closer than vanilla CFR on Kuhn and on
  Leduc. This is the comparison pkcore cannot show today (gap 6).
- **Simultaneous DCFR is not better than vanilla CFR on this Leduc**
  (`0.009717` against `0.008085`). pkcore's default is DCFR with updates
  that are not alternating. That default deserves a measurement. EPIC-128
  item 5c makes it.
- **Its Fictitious Play gets worse on Leduc between 800 and 1,600
  iterations.** Every other row falls. See finding 6.
- **pkcore's Kuhn numbers are twice these for the same strategy.**
  `KuhnCfr::exploitability` is the sum, not half of it
  (`src/games/kuhn.rs:963-966`). EPIC-17's target of `< 0.005` at 10,000
  iterations (`docs/epics/EPIC-17_Kuhn_Poker-CLOSED.md:153-157`) is
  `< 0.0025` in this table's unit.

---

## pkcore beside the reference

Measured on 2026-12-24 with pkcore `0.26.0` (EPIC-128). Rows without "oracle"
are pkcore. MCCFR uses seed 7 in both programs, but not the same random
generator. A release build does both tables in about 5 seconds. The reference
has no row for alternating DCFR or for the other forms of Fictitious Play. Its
program has no Linear CFR option, so those rows are its DCFR with all three
exponents forced to 1. The same method with the default exponents gives its
normal Kuhn DCFR row.

```sh
cargo run --features full --example toy_bench -- --oracle
```

**Kuhn**

| Algorithm | 25 | 50 | 100 | 200 | 400 | 800 | 1600 |
|---|---|---|---|---|---|---|---|
| cfr | 0.056587 | 0.036218 | 0.025675 | 0.017306 | 0.012631 | 0.008280 | 0.005867 |
| cfr, oracle | 0.048120 | 0.027034 | 0.023301 | 0.011947 | 0.011118 | 0.008039 | 0.005387 |
| cfr (alt) | 0.029478 | 0.015177 | 0.008226 | 0.003330 | 0.001927 | 0.000882 | 0.000717 |
| cfr (alt), oracle | 0.039037 | 0.027325 | 0.023364 | 0.014968 | 0.010478 | 0.007180 | 0.005127 |
| cfr+ | 0.048002 | 0.024623 | 0.015742 | 0.009930 | 0.005547 | 0.003572 | 0.002532 |
| cfr+, oracle | 0.048002 | 0.024623 | 0.015742 | 0.009930 | 0.005547 | 0.003572 | 0.002532 |
| cfr+ (alt) | 0.003411 | 0.002797 | 0.001194 | 0.000295 | 0.000254 | 0.000141 | 0.000052 |
| cfr+ (alt), oracle | 0.003411 | 0.002797 | 0.001194 | 0.000295 | 0.000254 | 0.000141 | 0.000052 |
| linear cfr | 0.052043 | 0.035799 | 0.025946 | 0.018440 | 0.012743 | 0.008715 | 0.006551 |
| linear cfr, oracle | 0.033919 | 0.021756 | 0.026983 | 0.016758 | 0.007875 | 0.009614 | 0.007348 |
| linear cfr (alt) | 0.007079 | 0.002372 | 0.001089 | 0.000527 | 0.000287 | 0.000125 | 0.000057 |
| linear cfr (alt), oracle | 0.046265 | 0.033295 | 0.023999 | 0.017193 | 0.012276 | 0.008739 | 0.006206 |
| dcfr | 0.071227 | 0.032127 | 0.017753 | 0.010043 | 0.009231 | 0.003996 | 0.003762 |
| dcfr, oracle | 0.063903 | 0.024247 | 0.011490 | 0.011264 | 0.006842 | 0.003955 | 0.002237 |
| dcfr (alt) | 0.008593 | 0.003198 | 0.001666 | 0.000909 | 0.000444 | 0.000190 | 0.000131 |
| mccfr | 0.261574 | 0.211737 | 0.145518 | 0.071968 | 0.046794 | 0.043223 | 0.018532 |
| mccfr, oracle | 0.196201 | 0.148343 | 0.117633 | 0.078709 | 0.052845 | 0.035629 | 0.020856 |
| mccfr (linear) | 0.198760 | 0.142809 | 0.088126 | 0.045154 | 0.044134 | 0.013827 | 0.025461 |
| fp | 0.053333 | 0.035000 | 0.023333 | 0.016250 | 0.011042 | 0.007292 | 0.005156 |
| fp (alt) | 0.023333 | 0.006667 | 0.007500 | 0.005833 | 0.003750 | 0.001979 | 0.000729 |
| fp (linear) | 0.043590 | 0.040000 | 0.027129 | 0.017347 | 0.011960 | 0.008773 | 0.005867 |
| fp (linear, alt) | 0.024872 | 0.012941 | 0.004901 | 0.003901 | 0.002506 | 0.001832 | 0.001231 |
| fp (linear, alt), oracle | 0.017960 | 0.011901 | 0.001947 | 0.002964 | 0.001726 | 0.001205 | 0.001070 |
| fp (optimistic) | 0.020000 | 0.010000 | 0.004167 | 0.002500 | 0.001458 | 0.000625 | 0.000260 |
| fp (optimistic, alt) | 0.016667 | 0.006667 | 0.003333 | 0.001250 | 0.001250 | 0.000417 | 0.000208 |
| fp (linear, optimistic) | 0.033077 | 0.014118 | 0.004422 | 0.001849 | 0.001361 | 0.000344 | 0.000168 |
| fp (linear, optimistic, alt) | 0.005128 | 0.004183 | 0.003729 | 0.002633 | 0.000528 | 0.000242 | 0.000116 |

**Leduc, half-bet rules**

| Algorithm | 25 | 50 | 100 | 200 | 400 | 800 | 1600 |
|---|---|---|---|---|---|---|---|
| cfr | 0.301497 | 0.173789 | 0.101037 | 0.064379 | 0.038780 | 0.025351 | 0.018686 |
| cfr, oracle | 0.108020 | 0.066034 | 0.038713 | 0.025884 | 0.017289 | 0.011028 | 0.008085 |
| cfr (alt) | 0.198804 | 0.100154 | 0.055101 | 0.030333 | 0.015299 | 0.009216 | 0.004741 |
| cfr (alt), oracle | 0.167902 | 0.089306 | 0.058172 | 0.034085 | 0.022712 | 0.016269 | 0.011078 |
| cfr+ | 0.163586 | 0.069046 | 0.027290 | 0.016189 | 0.008172 | 0.005085 | 0.003355 |
| cfr+, oracle | 0.163586 | 0.069046 | 0.027290 | 0.016189 | 0.008172 | 0.005084 | 0.003332 |
| cfr+ (alt) | 0.082076 | 0.026805 | 0.011122 | 0.003243 | 0.000881 | 0.000229 | 0.000065 |
| cfr+ (alt), oracle | 0.082076 | 0.026805 | 0.011122 | 0.003250 | 0.000898 | 0.000224 | 0.000066 |
| linear cfr | 0.301731 | 0.193782 | 0.118188 | 0.076610 | 0.047417 | 0.026360 | 0.019805 |
| linear cfr, oracle | 0.086865 | 0.061432 | 0.035414 | 0.025147 | 0.016775 | 0.011418 | 0.007906 |
| linear cfr (alt) | 0.098153 | 0.047306 | 0.025161 | 0.011418 | 0.006974 | 0.004777 | 0.002772 |
| linear cfr (alt), oracle | 0.125646 | 0.063491 | 0.043742 | 0.030078 | 0.025729 | 0.020262 | 0.016330 |
| dcfr | 0.246940 | 0.098611 | 0.042278 | 0.021355 | 0.010554 | 0.005731 | 0.003586 |
| dcfr, oracle | 0.054939 | 0.036777 | 0.029152 | 0.023560 | 0.018403 | 0.013352 | 0.009717 |
| dcfr (alt) | 0.052610 | 0.014813 | 0.004588 | 0.001329 | 0.000426 | 0.000178 | 0.000078 |
| mccfr | 1.838054 | 1.565301 | 1.404393 | 1.201904 | 0.867404 | 0.500506 | 0.343444 |
| mccfr, oracle | 1.315657 | 1.237701 | 1.136333 | 1.002446 | 0.933796 | 0.828834 | 0.549590 |
| mccfr (linear) | 1.584682 | 1.518545 | 1.524127 | 1.180852 | 0.815705 | 0.434982 | 0.265191 |
| fp | 0.592000 | 0.333333 | 0.181667 | 0.107333 | 0.063208 | 0.040812 | 0.027146 |
| fp (alt) | 0.430667 | 0.221333 | 0.121667 | 0.063250 | 0.035417 | 0.020792 | 0.010969 |
| fp (linear) | 0.621692 | 0.277124 | 0.138333 | 0.084973 | 0.068246 | 0.036010 | 0.025877 |
| fp (linear, alt) | 0.237590 | 0.096118 | 0.057792 | 0.030761 | 0.016496 | 0.011472 | 0.007645 |
| fp (linear, alt), oracle | 0.080624 | 0.068358 | 0.068226 | 0.038418 | 0.033956 | 0.030929 | 0.043996 |
| fp (optimistic) | 0.558667 | 0.294333 | 0.147333 | 0.075333 | 0.036500 | 0.018042 | 0.008948 |
| fp (optimistic, alt) | 0.376667 | 0.181000 | 0.087667 | 0.042750 | 0.020750 | 0.010583 | 0.004969 |
| fp (linear, optimistic) | 0.487231 | 0.197111 | 0.069660 | 0.041976 | 0.020726 | 0.009693 | 0.005763 |
| fp (linear, optimistic, alt) | 0.192769 | 0.079830 | 0.038356 | 0.015960 | 0.009827 | 0.004816 | 0.002588 |

What the tables say.

- **CFR+ is the same algorithm in both programs.** Both CFR+ rows are equal to
  six digits on Kuhn. On Leduc they are equal for the first 100 iterations, and
  within 3% after that.
- **Plain CFR is worse in pkcore, on both games.** On Leduc at 1,600 it is
  `0.018686` against `0.008085`, which is 2.31 times. The cause is the freeze
  rule: pkcore waits for the end of a walk before it changes a regret, and the
  reference does not. This was tested, not assumed. A throwaway program with
  in-place updates gave the reference's Kuhn row to six digits, and `0.108020
  0.066034 0.038713 0.025884` for the first four Leduc cells.
- **Linear CFR, simultaneous, is worse in pkcore on Leduc** in every cell: at
  1,600 it is `0.019805` against `0.007906`, which is 2.51 times. The freeze
  rule is the main cause. With in-place updates the same throwaway program gave
  `0.008510`. It did not give the reference's row exactly, so another small
  difference is left, and it is not explained. On Kuhn, pkcore is worse in four
  of seven cells and better at 1,600. Alternating Linear CFR is better in pkcore
  in every cell of both games.
- **DCFR (simultaneous) is worse in pkcore on Kuhn in all cells but one, and at 25 to 100
  iterations on Leduc.** It has the same difference in update rule. That cause
  was not tested on its own. From 200 iterations on Leduc, pkcore is better.
- **Plain CFR, alternating, is worse in pkcore on Leduc at 25 and 50
  iterations** and better from 100 on. The likely cause is the same, also not
  tested on its own.
- **Fictitious Play is better in pkcore on Leduc**: `0.007645` against
  `0.043996` at 1,600, and it keeps falling. pkcore weights each response by its
  own reach (Heinrich et al. 2015). The reference averages the rows without that
  weight (finding 6). pkcore is worse at 25 and 50 iterations on Leduc, and in
  every cell on Kuhn, by 2.52 times at worst. At 1,600 on Kuhn it is 1.15 times. The
  different average is the likely cause; it was not tested on its own.
- **MCCFR goes both ways.** Each cell is one random run, so pkcore is worse in
  some cells and better in others. At 1,600 it is better on both games. The unit
  tests use the mean of ten seeds.
- **The optimistic form helps Fictitious Play** at 1,600 iterations in every
  pair of rows above.
- **Alternating updates help every variant.** On Leduc, alternating DCFR ends
  at `0.000078` and simultaneous DCFR at `0.003586`. The hold'em solver's
  default is DCFR and is not alternating.

---

## The new EPICs

Three free numbers were left in pkcore's fourth block (`ROADMAP.md:422`).
These three take them. The block is now full.

| EPIC | Builds | Closes gaps | Depends on |
|---|---|---|---|
| [127 Leduc and the Game Trait](../epics/EPIC-127_Leduc_and_the_Game_Trait.md) | `ExtensiveGame`, Leduc with two rule sets, a generic exact best response, `NashGap` | 1, 2, 3, 4 | EPIC-17 |
| [128 The Algorithm Bench](../epics/EPIC-128_The_Algorithm_Bench.md) | textbook CFR, CFR+, Linear CFR, DCFR, both update orders, seeded MCCFR, Fictitious Play, a convergence harness, behind a `tabular` feature | 5, 6, 7, 8, 9, 10 | EPIC-127 |
| [129 The River Oracle](../epics/EPIC-129_The_River_Oracle.md) | the subgame JSON in and out, the strategy dump in and out, scoring a foreign strategy, weighted ranges, a working early stop, percent of pot, all-in, and a recorded cross-check | 11, 12, 13, 14, 15, 16, 17 | EPIC-15, 15a, 16 |

**Order.** EPIC-129 is the most valuable and does not wait on the other
two. It gives pkcore's solver its first outside check, and it gives
EPIC-130 the oracle it needs for the river. EPIC-127 then EPIC-128 can run
beside it.

**Why they are in pkcore.** EPIC-130 block decision 1 keeps the fast engine
in `pksolver` (`docs/epics/EPIC-130_Reference_Spot.md:201-208`). None of
these three is that engine. EPIC-127 and EPIC-128 are toy games and plain
reference code, next to Kuhn. EPIC-129 is a file format and three small
changes to the reference solver that block decision 2 says is kept
(`docs/epics/EPIC-130_Reference_Spot.md:209-213`). `pksolver` depends on
pkcore, so it can use all three.

---

## Changes to planned EPICs

**Applied 2026-12-24.** Each changed document has an "Amended 2026-12-24"
note under its Provenance, and each changed line is marked. No Status row
was changed: nothing has landed. The first five were this analysis's
suggestions. The last two were found while applying them.

1. **EPIC-130** (`docs/epics/EPIC-130_Reference_Spot.md`): Scope 2, Work
   Items 1b and 1d, Block Decision 3, Block dependencies, Compatibility.
   `noambrown/poker_solver` is now the named oracle for the river
   sub-spot, through EPIC-129.
   - It covers the **bet / fold / call** form only. That is the form
     pkcore's solver builds. It cannot express the spot's `2.5×` raise: it
     sizes a raise as a fraction of the pot after the call
     (`ps:cpp/src/river_game.cpp:80-85`).
   - The flop spot and the turn sub-spot still have no named oracle.
   - Item 1d keeps the strategy difference for information. The check is
     now the oracle's strategy scored by pkcore's best response.
     Equilibria are not unique, so two correct solvers can differ.
   - Block Decision 3 records that this analysis read the oracle's code.
2. **EPIC-131** (`docs/epics/EPIC-131_Vectorised_Engine.md`): Scope 3,
   Test Plan, Reuse, Dependencies. The Kuhn and Leduc adapter targets
   EPIC-127's `ExtensiveGame`, with EPIC-128's solvers as the reference
   and `LeducRules::southey()` as the Leduc. Weighted ranges also accept
   EPIC-129's per-hand `WeightedHands`.
3. **EPIC-132** (`docs/epics/EPIC-132_Trees.md`): Scope 1, new Work Item
   1a, Reuse, Dependencies. Open question: one raise list, or a first-raise
   list and a later-raises list as `poker_solver` has
   (`ps:python/src/games/river_holdem.py:134-139`).
4. **EPIC-137** (`docs/epics/EPIC-137_The_App.md`): Summary, Work Item 4,
   Dependencies, new exit criterion 4. The result browser shows reach per
   hand from EPIC-134's `normalized_weights`. `poker_solver`'s second
   commit is a fix to this same view, which says it is easy to get wrong.
5. **`docs/TECHNICAL_DEBT.md:462`**: a dated note. Both open parts are now
   EPIC-129 Work Items (3c and 1e). The default target is `0.1`
   (`src/analysis/gto/solver_config.rs:464`), so wiring it changes what a
   default `solve()` returns.
6. **EPIC-131, a test that cannot pass as written** (found while applying
   2). The plan asks for strategy agreement with pkcore's solver within
   `1e-4` "at equal iterations". EPIC-131 uses alternating updates.
   pkcore's solver updates both players in one walk, in place, pair by
   pair (`src/analysis/gto/solver.rs:831-856`,
   `docs/TECHNICAL_DEBT.md:460`). Different update orders give different
   strategies at the same iteration count. The amended plan compares at
   convergence: game value, and each strategy scored by the other solver's
   best response. This is from reading the two designs, not from a run.
7. **EPIC-132, three rounding rules** (found while applying 3). EPIC-132
   rounds a chip half-up. pkcore rounds down
   (`src/analysis/gto/solver_config.rs:267-272`). The oracle rounds to
   nearest. EPIC-132 also says its river and turn trees must agree with
   pkcore's builders. They will not, where a size does not divide exactly:
   two thirds of a 100 pot is 66 in pkcore and 67 in EPIC-132. New Work
   Item 1b asks for the decision. It is the owner's to make.

---

## Oracle, never source

EPIC-130 block decision 3 says a third-party solver is run for numbers and
"its code is never read for implementation and never copied"
(`docs/epics/EPIC-130_Reference_Spot.md:214-220`).

This analysis read `poker_solver`'s code. That was the task. To keep the
rule's intent:

- This document says what the code does and where. It quotes no code.
- The three EPICs take every algorithm from its paper and say so in their
  References. Their Rust sketches are new.
- EPIC-128 item 0d and EPIC-129's Phase 0 both work from papers and from
  running the oracle, not from its source.
- The file formats in EPIC-129 are the repo's documented input and output
  (`ps:README.md:34-55`). A format is an interface.
- `poker_solver` is MIT. pkcore is `MIT OR Apache-2.0`. Running it and
  recording its numbers needs no licence step. Copying code would need its
  notice kept; nothing is copied.

One thing only the owner can decide: the linear-time showdown is described
in [What `poker_solver` is](#what-poker_solver-is) at the level of the
published method (Johanson et al. 2011). If the person who builds EPIC-131
should not see even that, they should not read that section.

---

## Not covered here

- Speed. Nothing was timed on the river. EPIC-130 item 1c is where pkcore's
  solver gets timed; EPIC-129 Phase 0 is where the oracle gets built.
- The Python river solver's numbers. A uniform range is about a thousand
  hands; pure Python would take too long to be worth it.
- Whether `poker_solver`'s river results are correct. It has no tests.
  EPIC-129 item 4f says what to do when the two disagree.
- Multi-way pots, preflop, abstraction, real-time search. Neither project
  does them.
