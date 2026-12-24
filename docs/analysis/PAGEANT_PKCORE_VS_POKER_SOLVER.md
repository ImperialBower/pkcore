# Pageant: pkcore vs poker_solver

2026-12-24 · pkcore at `1e7e7d0b` · poker_solver at `6a10442` · focus: none

Both checkouts equal their host's default branch on this date. pkcore is
the home repo. `noambrown/poker_solver` is the visitor. A path that starts
with `ps:` is a path inside poker_solver. Every other path is in pkcore.

No code was run for this report. The points are a judgment for this pair,
not a measurement. Change one score and run the script again to see the
result move.

## Crown

**CLEAR WIN: pkcore, 77.5 to 54.5.** Read the next paragraph before you
use that number.

The lead is 23 points. 20.5 of them come from three rounds: Proof, Docs
and Upkeep. pkcore has about 2,500 tests, 20 CI checks that pass on this
commit, a changelog and 110 tags. poker_solver has no test, no CI, no
changelog and two commits. On the four rounds that judge the code itself
(First impression, Talent, Craft, Solver head to head) pkcore leads by
2.5 points. That is a tie.

The two repos do different jobs. pkcore is a wide poker library.
poker_solver is a small research solver for one street. So the total
compares the quality of the work, not which one to use for a job.

**On the one job they share, poker_solver wins, 8 to 5.** It has five
algorithms, raises, hand weights, a fast loop and a stop at a target.
pkcore's solver has three algorithms, no raises, a slow loop and a target
it never reads. pkcore does solve the turn. poker_solver does not.

Who should pick which:

- You want a **river solver to run or to study today**: pick poker_solver.
  Check its numbers yourself, because it ships no test.
- You want a **poker library to build on**: pick pkcore. The other repo is
  not a library.

Confidence: high on the three engineering rounds, where the evidence is
countable. Medium on Talent and Craft, where one point either way is fair.
Neither repo says it is replaced or archived. pkcore calls itself "Work In
Progress" (`README.md:11`).

## Contestants

| | pkcore | poker_solver |
|---|---|---|
| Kind | library (Rust crate, published) | research and sample code, with two command-line tools and a GUI |
| Aim, in its own words | "Rust poker library." Hold'em, Omaha, Stud, Razz (`README.md:13-18`) | "builds a no-limit Texas hold'em river subgame solver, starting with Kuhn and Leduc poker for validation" (`ps:README.md:3`) |
| Stack | Rust 2024, toolchain pinned at 1.100.1 | Python (standard library only) and C++17 with CMake |
| Size | about 150,000 source lines | about 6,900 source lines |

**Comparability: apples and oranges.** Each repo is judged against its own
aim in Talent. The ad hoc round is the one place where they do the same
job, and there they are judged head to head.

## Tale of the tape

From `pageant.py tape`. Facts only. Big is not good.

| Fact | pkcore | poker_solver |
|---|---|---|
| files | 1076 | 39 |
| languages | Rust 148912, Python 577, Shell 267 | Python 4236, C++ 2378, C/C++ header 263 |
| source files | 323 | 32 |
| source lines | 149756 | 6877 |
| separate test files | 28 | 0 |
| separate test lines | 6037 | 0 |
| tests inside source files | 2592 | 0 |
| prose doc lines | 80531 | 102 |
| readme lines | 774 | 59 |
| biggest source file | src/games/razz/california.rs (17559) | python/src/cli/subgame_gui.py (1924) |
| todo markers | 95 | 0 |
| license | LICENSE-MIT (and LICENSE-APACHE) | LICENSE (MIT) |
| changelog | CHANGELOG.md | none |
| contributing | none | CONTRIBUTING.md |
| ci | 6 workflow files | none |
| task runner | Makefile | none |
| manifests | Cargo.toml | none at the root (`ps:cpp/CMakeLists.txt`) |
| lockfile | none tracked | none |
| commits | 1727 | 2 |
| first commit | 2022-05-15 | 2026-01-05 |
| last commit | 2026-12-24 | 2026-01-05 |
| commits last 12 months | 913 | 2 |
| authors | 4 | 1 |
| tags | 110 | 0 |

Rows I corrected. The script names one CI file; pkcore has six. pkcore has
a `Cargo.lock` on disk, but git ignores it (`.gitignore:30`). The visitor
needs no lockfile: its Python imports only the standard library and its
C++ has no dependency. Test counts are by marker and are rough.

From the host: poker_solver has 238 stars and 33 forks, one open pull
request (opened 2026-12-22) and no release. pkcore's last release is
`v0.25.3` (2026-12-23). These stay off the scorecard.

## Scorecard

Locked before the rounds were scored. The weights are the skill's
defaults. One ad hoc round takes the last 10 points.

| Round | Weight | pkcore | poker_solver | pkcore pts | poker_solver pts | Sash |
|---|---|---|---|---|---|---|
| First impression | 10.0 | 7 | 6 | 7.0 | 6.0 | pkcore |
| Talent | 25.0 | 8 | 7 | 20.0 | 17.5 | pkcore |
| Craft | 20.0 | 7 | 6 | 14.0 | 12.0 | pkcore |
| Proof | 15.0 | 9 | 2 | 13.5 | 3.0 | pkcore |
| Docs | 10.0 | 9 | 3 | 9.0 | 3.0 | pkcore |
| Upkeep | 10.0 | 9 | 5 | 9.0 | 5.0 | pkcore |
| Solver head to head | 10.0 | 5 | 8 | 5.0 | 8.0 | poker_solver |
| **Total** | **100** | | | **77.5** | **54.5** | 6 to 1 |

CLEAR WIN: pkcore leads by 23.0.

**Solver head to head** anchors, written before the scores:

- **2:** A solver in name. One algorithm on toy inputs, or wrong by reading.
- **5:** Solves a real river spot, right by reading. One to three
  algorithms. A narrow tree (no raises) or a slow hot loop.
- **8:** Several algorithms, raise trees, weighted ranges, a hot loop that
  visits each node once for the whole range, exploitability measured, a
  stop at a target.
- **10:** All that, plus turn or flop, and published numbers that check it.

## Rounds

### First impression (10)

**pkcore, 7.** The top of the README says what it is and gives a
three-line example (`README.md:13-18`, `:27-45`). Setup names the
prerequisites and the pinned toolchain (`README.md:51-63`). The four `make`
targets it names exist (`Makefile:14`, `:102`, `:171`, `:260`). Two
licences. Minuses: the README is 774 lines and ends with a TODO list
(`README.md:573`), a list of libraries the author may use
(`README.md:728`) and a personal essay (`README.md:744`). A bare `make`
needs a private repo, which the README admits (`README.md:64-66`). The top
level has 24 tracked files, with an e-book and two diaries among them.

**poker_solver, 6.** One paragraph says what it is (`ps:README.md:3`).
Three start commands, and each names a module or a build target that
exists (`ps:README.md:17`, `:23`, `:29-31`; `ps:cpp/CMakeLists.txt:14`).
MIT licence. Seven entries at the top level. Minuses: no Python version,
no compiler or CMake version, no sample output. The biggest program in the
repo, the GUI, has no start command (`ps:README.md:36` and `:59` only
mention it).

Gap: pkcore tells a stranger more and its commands are checked by its
Makefile, but it buries the start under 700 lines. The visitor is short
and tidy with holes.

### Talent (25)

**pkcore, 8.** Each game the README names has code: `src/games/omaha.rs`,
`src/games/stud.rs`, `src/games/razz.rs`, and the table in `src/casino/table.rs`. The host
shows a CI job that replays hands for all four variants, and it passes
(`.github/workflows/ci.yml:79`). Errors go through one enum
(`src/lib.rs:571`). Minuses: one real stub, `unimplemented!("Some day..")`
(`src/bard.rs:588`). The repo's own debt list has 124 open items
(`docs/TECHNICAL_DEBT.md`). The crate still calls itself a prototype
(`Cargo.toml:3`).

**poker_solver, 7.** Every algorithm it names has code: one trainer with
CFR, CFR+ and DCFR switches (`ps:python/src/algorithms/cfr.py:9-17`),
MCCFR and Fictitious Play in their own files, and four C++ algorithms
(`ps:cpp/src/trainer.h:10-13`). Kuhn, Leduc and the river game are all
there. No stub and no TODO marker in the repo. Bad input is refused with a
message (`ps:cpp/src/cards.cpp:14-56`, `ps:cpp/src/river_game.cpp:221`).
Minuses: the README offers six "advanced sizing arrays"
(`ps:README.md:53-54`), but the C++ loader reads only `bet_sizes`,
`include_all_in` and `max_raises` (`ps:cpp/src/subgame_config.cpp:381-386`).
So the fast solver drops them without a word. The Leduc game bets 1 and 2
(`ps:python/src/games/leduc.py:71`). The usual Leduc bets 2 and 4. The
repo does not say so, and Leduc is there "for validation".

Gap: both do what they say. The visitor has one claimed feature that the
fast path drops in silence, and a validation game that is not the
standard one.

### Craft (20)

Files read. pkcore: `src/lib.rs`, `src/games/razz/california.rs`,
`src/analysis/gto/solver.rs`, `src/analysis/gto/game_tree.rs`,
`src/casino/table.rs` (parts). poker_solver:
`ps:python/src/algorithms/cfr.py`, `ps:cpp/src/vector_eval.cpp`,
`ps:cpp/src/main.cpp`, `ps:cpp/src/subgame_config.cpp`,
`ps:python/src/cli/subgame_gui.py` (parts).

**pkcore, 7.** A clear module tree (`src/lib.rs:439-460`). Types carry
meaning: the algorithm is an enum, so two cannot be on at once
(`src/analysis/gto/solver_config.rs:53`). Lints are strict and package
wide: pedantic, `unwrap_used`, `expect_used` (`Cargo.toml:33-35`). The
only `unsafe` is a counting allocator for tests (`src/lib.rs:487`).
Minuses: the public `Pile` trait (`src/lib.rs:923`) is too wide. About 45
implementations answer a method with `unimplemented!`, which is a panic in
library code (`src/arrays/five.rs:347`, `src/arrays/seven.rs:228`,
`src/play/board.rs:153`). The README itself lists twelve overlapping card
collections to merge (`README.md:575-590`). One file is 17,601 lines: an
enum of about 6,000 hand names and the matches for it
(`src/games/razz/california.rs:84`, `:6264`, `:7622`). Some functions are
long: 196 lines (`src/casino/table.rs:2866`), 147 lines
(`src/analysis/gto/solver.rs:1209`).

**poker_solver, 6.** The core is small and easy to read. Most core files
are 50 to 300 lines. The showdown is neat: sort once, then prefix sums and
a blocker fix (`ps:cpp/src/vector_eval.cpp:90-110`). The few comments say
why (`ps:python/src/algorithms/cfr.py:43`,
`ps:cpp/src/vector_eval.cpp:103`). Minuses: the GUI is one 2,108-line file,
with one class from line 287 to the end and methods of 179 and 130 lines
(`ps:python/src/cli/subgame_gui.py:652`, `:832`). The algorithm is picked
by four booleans, and the type lets two be on at once
(`ps:python/src/algorithms/cfr.py:11-14`). The game object is untyped and
information-set keys are strings (`ps:python/src/algorithms/cfr.py:21-29`).
None of the 225 Python functions has a docstring. The C++ has its own JSON
reader and writer (`ps:cpp/src/subgame_config.cpp:39-150`,
`ps:cpp/src/main.cpp:138`, `:222`). The same game logic lives in Python
and in C++, with nothing to keep the two the same
(`ps:python/src/games/river_holdem.py:233`, `ps:cpp/src/river_game.cpp:54`).
The build turns on `-ffast-math` for a numeric solver
(`ps:cpp/CMakeLists.txt:32`).

Gap: both have a clean core and one very large file. pkcore enforces its
rules with lints and types. The visitor's rules live in a guide that
nothing enforces.

### Proof (15)

**pkcore, 9.** About 2,430 `#[test]` functions in `src/` and 126 in
`tests/`. Two fuzz targets (`fuzz/fuzz_targets/`). Mutation test config
(`mutants.toml`). CI tests on three toolchains
(`.github/workflows/basic.yaml:17-26`), and runs clippy, format, docs, a
semver check, a build with no default features, coverage and a WASM
build. The host shows 20 checks, all `success`, on `1e7e7d0b`. Minuses:
coverage only reports and blocks nothing (`.github/workflows/basic.yaml:163`).
CI runs on Linux only. The repo's own debt list says the solver tests
long used a board where every showdown is a tie, and that this is only
partly fixed (`docs/TECHNICAL_DEBT.md:459`).

**poker_solver, 2.** No test file. No `assert` anywhere in `ps:python/` or
`ps:cpp/`. No CI: the host shows 0 check runs. No lint or format config.
Its guide asks for tests in `python/tests` and 90% coverage
(`ps:AGENTS.md:30-33`), and that folder does not exist. What it does have:
exact exploitability printed at each checkpoint
(`ps:cpp/src/main.cpp:451-463`), fixed seeds (`ps:cpp/src/main.cpp:36`),
and a slow evaluator that could check the fast one
(`ps:python/src/algorithms/vector_cfr.py:24`, `:167`). No command turns
that check on, and nothing compares the two.

Gap: this is the round that decides the pageant. One repo checks itself on
every change. The other gives you a number to look at.

### Docs (10)

**pkcore, 9.** About 25,000 lines of `///` comments and about 930 doc
examples, which CI builds. A changelog kept to the day
(`CHANGELOG.md:8`). Design notes that say why (`docs/epics/`,
`docs/KERNEL_ADR.md`), 57 defect write-ups (`docs/defects/`), 52 examples,
a security policy (`SECURITY.md:3-17`). Minuses: no CONTRIBUTING file;
the README section is a licence clause only (`README.md:710`). There is a
lot of prose (80,000 lines) and no map for a newcomer past the README.

**poker_solver, 3.** A good README section on the JSON file
(`ps:README.md:34-54`). Past that: 56 comment lines in the whole repo, no
docstring, no changelog, no word on the strategy file it writes. The
contributor guide describes a repo that is not there: `python/tests/`
(`ps:AGENTS.md:7`), an algorithm called "FLOP" (`ps:AGENTS.md:4`), Rust
(`ps:AGENTS.md:27`, `:37`) and `make` targets with no Makefile
(`ps:AGENTS.md:15-20`). The README says "both C++ solvers"
(`ps:README.md:36`); there is one.

Gap: pkcore documents the API and the reasons, and a machine checks part
of it. The visitor's one guide misleads.

### Upkeep (10)

**pkcore, 9.** 913 commits in twelve months, 110 tags, a release the day
before this report. Dependabot weekly (`.github/dependabot.yml`), a
pinned toolchain (`rust-toolchain.toml`), CI actions pinned by hash
(`.github/workflows/ci.yml:26`), a daily security workflow, supported
versions written down (`SECURITY.md:3`). Minus: `Cargo.toml` is at
`0.25.4` and the newest tag is `v0.25.3`.

**poker_solver, 5.** Two commits, both on 2026-01-05. No tag, no release.
Nothing can go stale, because it has no dependency. Nothing in the files
says it is broken. Nothing says it is finished either. This is the
anchor's "quiet but whole".

Gap: one is looked after daily. The other was published once and left.

### Solver head to head (10)

**pkcore, 5.** Three variants (`src/analysis/gto/solver_config.rs:53-78`).
River and turn trees (`src/analysis/gto/game_tree.rs:645`, `:702`).
Exploitability is measured (`src/analysis/gto/solver.rs:1086`). Minuses:
no raises (`src/analysis/gto/game_tree.rs:808-812`). The loop walks the
tree once for each pair of hands (`src/analysis/gto/solver.rs:831`). Each
pair starts at reach 1.0, so a range has no weights
(`src/analysis/gto/solver.rs:844-850`). `solve` always runs the maximum
count; the target it documents is never read
(`src/analysis/gto/solver.rs:889-893`).

**poker_solver, 8.** CFR, CFR+, Linear CFR, DCFR and two MCCFR forms
(`ps:cpp/src/trainer.h:10-13`, `ps:cpp/src/main.cpp:49`). Raises with a
cap (`ps:cpp/src/river_game.cpp:76-88`). A weight for each hand
(`ps:cpp/src/river_game.cpp:219-223`). A showdown in linear time
(`ps:cpp/src/vector_eval.cpp:90-110`). A stop at a target and
exploitability in percent of pot (`ps:cpp/src/main.cpp:51`, `:451-463`).
Minus: river only. No turn.

Gap: on the river the visitor is the fuller and faster design. pkcore
alone reaches the turn.

## pkcore: strengths and minuses

Strengths:

- Proof on every change: 20 passing checks, three toolchains, fuzz
  targets, a semver check (`.github/workflows/basic.yaml:17-26`).
- Strict lints for the whole package (`Cargo.toml:33-35`).
- A changelog and tags for every release (`CHANGELOG.md:8`).
- Breadth with code behind it: four game families and a table engine
  (`src/games/`, `src/casino/table.rs`).
- It writes its own faults down (`docs/TECHNICAL_DEBT.md`, `docs/defects/`).

Minuses:

- The `Pile` trait makes about 45 types panic on methods they cannot do
  (`src/lib.rs:923`, `src/arrays/five.rs:347`).
- The solver is narrow and slow next to the visitor's: no raises, a pair
  loop, no weights, a dead target (`src/analysis/gto/game_tree.rs:808-812`,
  `src/analysis/gto/solver.rs:831`, `:889-893`).
- A 17,601-line source file (`src/games/razz/california.rs`).
- A 774-line README that ends in notes to self (`README.md:573`, `:728`,
  `:744`), and a crowded top level.
- Twelve overlapping card collections, by its own count
  (`README.md:575-590`).

## poker_solver: strengths and minuses

Strengths:

- The river solver design: one visit per node for the whole range, and a
  linear showdown (`ps:cpp/src/vector_eval.cpp:90-110`).
- Six algorithms in a few hundred lines each (`ps:cpp/src/trainer.h:10-13`).
- Raises, weights, all-in and a target stop in one small config
  (`ps:README.md:38-50`).
- No dependency at all. Nothing to install for the Python side.
- A short README whose commands match the code (`ps:README.md:14-32`).

Minuses:

- No test, no CI, no lint (`ps:AGENTS.md:30-33` asks for all three).
- The guide describes folders, tools and an algorithm that do not exist
  (`ps:AGENTS.md:4`, `:7`, `:15-20`, `:27`).
- The C++ loader drops six size lists the README offers
  (`ps:cpp/src/subgame_config.cpp:381-386`, `ps:README.md:53-54`).
- A 2,108-line GUI file with no start command in the README
  (`ps:python/src/cli/subgame_gui.py:287`).
- Two copies of the game logic, in two languages, with nothing to keep
  them equal (`ps:python/src/games/river_holdem.py:233`,
  `ps:cpp/src/river_game.cpp:54`).
- Leduc with half-size bets and no note (`ps:python/src/games/leduc.py:71`).

## Steal list

Nothing here was tried. Each item is from reading.

**pkcore should take from poker_solver:**

- The river design: range-at-once traversal and a sorted, prefix-sum
  showdown. Take the idea, not the code: pkcore's own rule is "oracle,
  never source" (`docs/epics/EPIC-130_Reference_Spot.md:214-220`). It is
  already planned as `docs/epics/EPIC-131_Vectorised_Engine.md`.
- Raises with a cap, hand weights, an all-in switch, a working stop at a
  target, percent of pot. Planned in
  `docs/epics/EPIC-129_The_River_Oracle.md` and
  `docs/epics/EPIC-132_Trees.md`.
- More algorithms on toy games, and Leduc. Planned in
  `docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md` and
  `docs/epics/EPIC-128_The_Algorithm_Bench.md`.
- A README a stranger can read in two minutes. The visitor needs 59
  lines. Move `README.md:573-774` (TODO, libraries, essay) to `docs/`.
- A tidy top level: move `pkcore-v0.7.0.epub`, `DIARY.md` and
  `DIARY_LINKED.md` out of the root.
- A spot as one small JSON file (`ps:README.md:38-50`). Planned in
  EPIC-129.

**poker_solver should take from pkcore:**

- Tests that pin known answers, as its own guide asks
  (`ps:AGENTS.md:32`). pkcore's `tests/kuhn_poker.rs` is a model: it pins
  the Kuhn value. This may not carry over as is: the visitor's Leduc is
  not the standard game, so its expected value must be worked out first.
- One CI workflow that runs tests, lint and format
  (`.github/workflows/basic.yaml`).
- An enum for the algorithm in place of four booleans
  (`src/analysis/gto/solver_config.rs:53` against
  `ps:python/src/algorithms/cfr.py:11-14`).
- A changelog and tags, so a user can name the version they checked.
- A contributor guide that matches the repo. Cut what is not there.
- Either read the six size lists in C++ or say in the README that only
  Python reads them.

## Not judged

- **No code was run** for this report, in either repo. "Has tests" is
  what the files show. "Passes" is what the host's CI shows for pkcore.
  The visitor has no CI, so it has no such result.
- **The judge was not blind.** Earlier in the same session I wrote a gap
  analysis of these two repos
  (`docs/analysis/ANALYSIS_Noam_Brown_Poker_Solver.md`), so I knew both
  before I locked the scorecard. To limit that, I kept the default
  weights and added one ad hoc round only. In that earlier work I ran the
  visitor's toy solver. No number from those runs is used here.
- **Home advantage.** I know pkcore's rules and reasons. I scored only
  what the files show.
- **Speed.** No timing of either solver. "Slow" and "fast" above are from
  the shape of the loops.
- **Correctness of results.** I did not check a solved strategy from
  either repo.
- **Sampling.** In pkcore I read parts of five source files out of 323.
  In poker_solver I read parts of five out of 32. The visitor is small, so
  its sample is a larger share.
- **Steering text.** Neither repo tries to steer a judge. Both have a
  guide for coding agents (`CLAUDE.md`, `ps:AGENTS.md`). I counted
  neither as a plus.
- **Not looked at:** security of either repo, licences of dependencies,
  the GUI on screen, pkcore's `perf/` crate and `examples/`.
