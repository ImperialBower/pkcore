# Pageant: pkcore vs poker_solver

2026-12-29 · pkcore at `c187acbc` (branch `d11`, version `0.28.0`, not
released), with its toy pages: pktoy at `2a7a66a` · poker_solver at
`6a10442` · focus: the toy pages count as pkcore's visual and
interactive part

This report replaces the report of 2026-12-28 (pkcore at `29798db0`).

**There are two contestants.** pkcore is the home repo.
`noambrown/poker_solver` is the visitor. `ImperialBower/pktoy` is not a
contestant. It is part of the pkcore project: small web pages that let a
person see and try what pkcore works out. It gets no score of its own.
Its evidence counts on pkcore's side, the good and the bad, in the same
way that poker_solver's GUI counts on its side.

A path that starts with `ps:` is in poker_solver. A path that starts
with `toy:` is in pktoy. Every other path is in pkcore.

poker_solver and pktoy are judged at their host's default branch on this
date. pkcore is not: its commit is open pull request #197, three commits
ahead of `main` (`a5b9022b`). No code was run for this report. The
points are a judgment for this pair, not a measurement. Change one score
and run the script again to see the result move.

## What changed since 2026-12-28

| | Then | Now | Score |
|---|---|---|---|
| pkcore's README | did not name the toy pages | links to both, near the top (`README.md:20-40`) | First impression 7 → 8, Seeing and trying it 9 → 10 |
| pkcore's top level | 24 files, with an e-book and two diaries | 21 files, all project files | part of the same point |
| The toy pages | two repos, pktoy-kuhn and pktoy-leduc | one repo, pktoy, with a third game and a page on five solver methods. The old repos are archived and send visitors on (`toy:redirects/`) | counted above |
| `SECURITY.md` | named `0.15.x` | names `0.28.x`, and CI checks it (`Makefile:215`, `.github/workflows/ci.yml:111`) | none |
| pkcore's river solver | no raises | one raise over each river bet, checked on a sixth spot (`tests/oracle_river.rs:88`) | none |
| Speed | not timed | timed by pkcore's own tool: pkcore is about 65 to 2,600 times slower (`docs/EPIC-129_RESULTS.md:51-63`) | none |
| poker_solver | `6a10442` | the same commit | none |

pkcore gains 1.5 points. poker_solver's score does not move.

## Crown

**CLEAR WIN: pkcore, 82.0 to 53.5.** Read the next paragraph before you
use that number.

The lead is 28.5 points. 20.5 of them come from three rounds: Proof,
Docs and Upkeep. pkcore has about 2,770 tests, CI on every change, a
changelog and 117 tags. poker_solver has no test, no CI, no changelog
and two commits. On the three rounds that judge the code and its front
door (First impression, Talent, Craft) pkcore leads by 6.5 points.

The two repos do different jobs. pkcore is a wide poker library.
poker_solver is a small research solver for one street. So the total
compares the quality of the work, not which one to use for a job. They
meet head to head in two places:

- **The river solver: poker_solver still wins, 8 to 7.** pkcore now has
  one raise, and the two solvers agree on it. But the new timing shows
  what the missing fast loop costs. On six small spots, poker_solver
  gets to the same target about 65 to 2,600 times faster. The one-point
  gap is too small to show that. If speed is what you need, the choice
  is not close.
- **Seeing and trying it: pkcore wins, 10 to 6.** A person can open live
  pages from pkcore's README, play Kuhn and Leduc against pkcore, train
  a strategy, and work through short lessons. 459 browser tests check
  those pages. poker_solver has a real desktop GUI for its river solver,
  with no test and no start command.

**What the toy pages add to pkcore:**

- They win one round for it, worth 2 points of the lead.
- They are proof in three other rounds: an outside program builds on the
  published crate, its tests pin pkcore's numbers to published values in
  a real browser, and its lessons explain the math.
- They now help First impression too, because the README links to them.

Who should pick which:

- You want a **poker library to build on**: pick pkcore. The other repo
  is not a library.
- You want to **learn Kuhn or Leduc, or show them to someone**: use
  pkcore's toy pages.
- You want a **river solver to run or to study today**, with full
  ranges or more than one raise: pick poker_solver. It ships no test,
  but pkcore's best response now agrees with it on six spots.

Confidence: high on Proof, Docs and Upkeep, where the evidence is
countable. Medium on Talent and Craft, where one point either way is
fair. The win does not depend on the toy pages: without the last round,
pkcore still leads by more than 25 points. Neither repo says it is
replaced or archived. pkcore calls itself "Work In Progress"
(`README.md:11`).

## Contestants

| | pkcore | poker_solver |
|---|---|---|
| Kind | library (Rust crate, published), with web pages in a sibling repo | research and sample code, with two command-line tools and a desktop GUI |
| Aim, in its own words | "Rust poker library." Hold'em, Omaha, Stud, Razz (`README.md:13-18`) | "builds a no-limit Texas hold'em river subgame solver, starting with Kuhn and Leduc poker for validation" (`ps:README.md:3`) |
| Stack | Rust 2024, toolchain pinned at 1.100.1. The pages: Rust to WebAssembly, plain JavaScript, Playwright | Python (standard library only) and C++17 with CMake |
| Size | about 158,000 source lines, plus about 8,000 in pktoy | about 6,900 source lines |

pktoy, in its own words: "Toy games that teach the math behind poker
solvers" (`toy:README.md:11`).

**Comparability: apples and oranges.** Each repo is judged against its
own aim in Talent. The two ad hoc rounds are the places where both do
the same job, and there they are judged head to head.

**How the toy pages are counted.** Each round scores pkcore. Then one
paragraph says what the toy pages add or take away in that round. A
fault in a toy page is counted once, in the last round.

## Tale of the tape

From `pageant.py tape`. Facts only. Big is not good.

| Fact | pkcore | poker_solver |
|---|---|---|
| files | 1132 | 39 |
| languages | Rust 157132, Python 577, Shell 267 | Python 4236, C++ 2378, C/C++ header 263 |
| source files | 337 | 32 |
| source lines | 157976 | 6877 |
| separate test files | 30 | 0 |
| separate test lines | 6251 | 0 |
| tests inside source files | 2797 | 0 |
| prose doc lines | 84058 | 102 |
| readme lines | 798 | 59 |
| biggest source file | src/games/razz/california.rs (17559) | python/src/cli/subgame_gui.py (1924) |
| todo markers | 95 | 0 |
| license | LICENSE-MIT (and LICENSE-APACHE) | LICENSE (MIT) |
| changelog | CHANGELOG.md | none |
| contributing | none | CONTRIBUTING.md |
| ci | 6 workflow files | none |
| task runner | Makefile | none |
| manifests | Cargo.toml | none at the root (`ps:cpp/CMakeLists.txt`) |
| lockfile | none tracked | none |
| head | c187acbc | 6a10442 |
| commits | 1781 | 2 |
| first commit | 2022-05-15 | 2026-01-05 |
| last commit | 2026-12-29 | 2026-01-05 |
| commits last 12 months | 944 | 2 |
| authors | 4 | 1 |
| tags | 117 | 0 |

Rows I corrected. The script names one CI file; pkcore has six. pkcore
has a `Cargo.lock` on disk, but git ignores it (`.gitignore:30`).
poker_solver needs no lockfile: its Python imports only the standard
library and its C++ has no dependency. Test counts are by marker and are
rough.

pktoy, for the record:

| Fact | pktoy |
|---|---|
| files | 323, of which 196 are `deconstruct/` packs |
| languages | Rust 4691, JavaScript 3625, TypeScript 68 |
| Rust tests | 124 |
| browser tests | 459, by its own count (`toy:Makefile:6`) |
| readme lines | 58 |
| ci | 3 workflow files |
| lockfile | Cargo.lock, package-lock.json |
| commits | 96, with the history of the old repos |
| last release | `v0.7.3`, 2026-12-29 |

The script's line counts for pktoy leave out the trainers' scripts,
because they are inside HTML files (`toy:www/kuhn/index.html:855`,
`toy:www/leduc/index.html:559`).

From the host: poker_solver has 248 stars and 33 forks, one open pull
request (2026-12-22) and no release. pkcore's last release is `v0.27.2`
(2026-12-29). The toy pages answer at the addresses in the README. These
stay off the scorecard.

## Scorecard

The rounds, weights and anchors are the ones of the 2026-12-28 report.
They were locked before this pass. The six standard rounds have the
skill's default weights. Two ad hoc rounds share the last 10 points.

| Round | Weight | pkcore | poker_solver | pkcore pts | poker_solver pts | Sash |
|---|---|---|---|---|---|---|
| First impression | 10.0 | 8 | 6 | 8.0 | 6.0 | pkcore |
| Talent | 25.0 | 8 | 7 | 20.0 | 17.5 | pkcore |
| Craft | 20.0 | 7 | 6 | 14.0 | 12.0 | pkcore |
| Proof | 15.0 | 9 | 2 | 13.5 | 3.0 | pkcore |
| Docs | 10.0 | 9 | 3 | 9.0 | 3.0 | pkcore |
| Upkeep | 10.0 | 9 | 5 | 9.0 | 5.0 | pkcore |
| Solver head to head | 5.0 | 7 | 8 | 3.5 | 4.0 | poker_solver |
| Seeing and trying it | 5.0 | 10 | 6 | 5.0 | 3.0 | pkcore |
| **Total** | **100** |  |  | **82.0** | **53.5** | 7 to 1 |

CLEAR WIN: pkcore leads by 28.5.

**The limit of this scorecard.** The first report (2026-12-24) had one
ad hoc round, Solver head to head, at 10 points. The second ad hoc round
came on 2026-12-28, for the focus the developer gave, after the repos had
been read. So it was not locked blind. Give all 10 points back to Solver
head to head, and the result is 80.5 to 54.5.

**Solver head to head** anchors, unchanged from the first report:

- **2:** A solver in name. One algorithm on toy inputs, or wrong by
  reading.
- **5:** Solves a real river spot, right by reading. One to three
  algorithms. A narrow tree (no raises) or a slow hot loop.
- **8:** Several algorithms, raise trees, weighted ranges, a hot loop
  that visits each node once for the whole range, exploitability
  measured, a stop at a target.
- **10:** All that, plus turn or flop, and published numbers that check
  it.

**Seeing and trying it** anchors:

- **2:** Text output only, or a front end that cannot start by reading.
- **5:** A front end that works by reading and covers what it sets out
  to show. A user must build it, or find the start command alone. No
  test of it.
- **8:** A person can see and change the numbers with no install, or
  with one written command. Tests check the front end.
- **10:** All that, plus it teaches why the numbers are what they are,
  and a stranger finds it from the front door.

## Rounds

### First impression (10)

**pkcore, 8 (was 7).** The top of the README says what it is
(`README.md:13-18`). Then "See it work" gives two play links and two
solver commands, and says what the second command needs
(`README.md:20-40`). Then an install line and a short example
(`README.md:51`). Setup names the prerequisites and the pinned
toolchain, and its four `make` targets exist (`README.md:75-87`;
`Makefile:14`, `:106`, `:175`, `:313`). Two licences. The top level has
21 tracked files, all of them project files. Minuses: the README is now
798 lines, 24 more than before. It still ends with a TODO list
(`README.md:597`), a list of libraries the author may use
(`README.md:752`) and a personal section (`README.md:768`). A bare `make`
needs a private repo, which the README admits (`README.md:89-91`).

*The toy pages help here now.* A stranger gets from the README to a live
game in one click. The README does not name the lessons or the
three-card cycle.

**poker_solver, 6.** One paragraph says what it is (`ps:README.md:3`).
Three start commands, and each names a module or a build target that
exists (`ps:README.md:17`, `:23`, `:29-31`; `ps:cpp/CMakeLists.txt:14`).
MIT licence. Seven entries at the top level. Minuses: no Python version,
no compiler or CMake version, no sample output.

Gap: pkcore tells a stranger more, shows a live demo first, and its
commands are checked by its Makefile. But its README is still far too
long. The visitor is short and tidy with holes.

### Talent (25)

**pkcore, 8.** Each game the README names has code: `src/games/omaha.rs`,
`src/games/stud.rs`, `src/games/razz.rs`, and the table in
`src/casino/table.rs`. A CI job replays hands for all four variants
(`.github/workflows/ci.yml:79`). Errors go through one enum
(`src/lib.rs:571`). Kuhn and Leduc run under CFR, CFR+, Linear CFR,
DCFR, MCCFR and Fictitious Play behind one command
(`examples/toy_bench.rs:31-52`). Three faults in real play and in the
solver were found and fixed since the last report
(`docs/defects/DEFECT_067_act_takes_the_ante_again.md`, and 068 and
069). Minuses: one real stub, `unimplemented!("Some day..")`
(`src/bard.rs:588`). The repo's own debt list has 117 open items
(`docs/TECHNICAL_DEBT.md`). The crate still calls itself a prototype
(`Cargo.toml:3`).

*The toy pages are proof here, not points.* A program outside the repo
builds on the published crate with its lean feature set, for a browser
(`toy:Cargo.toml:14`). So the game and solver API works for a user who
is not the author's own test.

**poker_solver, 7.** Every algorithm it names has code: one trainer with
CFR, CFR+ and DCFR switches (`ps:python/src/algorithms/cfr.py:9-17`),
MCCFR and Fictitious Play in their own files, and four C++ algorithms
(`ps:cpp/src/trainer.h:10-13`). Kuhn, Leduc and the river game are all
there. No stub and no TODO marker. Bad input is refused with a message
(`ps:cpp/src/cards.cpp:14-56`, `ps:cpp/src/river_game.cpp:221`).
Minuses: the README offers six "advanced sizing arrays"
(`ps:README.md:53-54`), but the C++ loader reads only `bet_sizes`,
`include_all_in` and `max_raises`
(`ps:cpp/src/subgame_config.cpp:381-386`). So the fast solver drops them
without a word. The Leduc game bets 1 and 2
(`ps:python/src/games/leduc.py:71`). The usual Leduc bets 2 and 4. The
repo does not say so, and Leduc is there "for validation".

Gap: both do what they say. The visitor has one claimed feature that the
fast path drops in silence, and a validation game that is not the
standard one.

### Craft (20)

Files read. pkcore, this time: `src/analysis/gto/game_tree.rs`,
`src/analysis/gto/solver.rs`, `src/analysis/gto/subgame.rs`,
`src/analysis/tabular/cfr.rs`, `examples/oracle_river.rs` (parts). The
points on `src/lib.rs` and `src/games/razz/california.rs` are from the
last report; I checked that the cited lines are the same. poker_solver
has not changed. I read again parts of
`ps:python/src/algorithms/cfr.py`, `ps:cpp/src/vector_eval.cpp`,
`ps:cpp/src/main.cpp`, `ps:cpp/src/river_game.cpp` and
`ps:cpp/src/subgame_config.cpp`. The toy pages and the GUI are judged in
the last round.

**pkcore, 7.** A clear module tree (`src/lib.rs:439-460`). Types carry
meaning: the algorithm is an enum, so two cannot be on at once
(`src/analysis/gto/solver_config.rs:53`). Lints are strict and package
wide (`Cargo.toml:33-35`). The only `unsafe` is a counting allocator for
tests (`src/lib.rs:487`). The toy-solver walk is about 45 lines
(`src/analysis/tabular/cfr.rs:1-17`, `:262-312`). The new raise is a
small idea said once: a raise is a bet into the pot after the call
(`src/analysis/gto/game_tree.rs:1079-1092`). Minuses: that raise had to
be written into two near-twin functions, one for a river tree and one
for a river under a turn. Each now takes eight arguments and switches
off the lint that says so (`src/analysis/gto/game_tree.rs:857-858`,
`:1014-1015`). The public `Pile` trait (`src/lib.rs:923`) is too wide.
`src/` has 46 `unimplemented!` calls, most of them in types that cannot
do what the trait asks, and each is a panic in library code
(`src/arrays/five.rs:347`, `src/arrays/seven.rs:228`,
`src/play/board.rs:153`). The last report said 60; that count also had
comments and `todo!` in it. The code has not changed. The README lists a dozen
overlapping card collections to merge (`README.md:601-613`). One file is
17,601 lines (`src/games/razz/california.rs:84`, `:6264`, `:7622`).

**poker_solver, 6.** The core is small and easy to read. Most core files
are 50 to 300 lines. The showdown is neat: sort once, then prefix sums
and a blocker fix (`ps:cpp/src/vector_eval.cpp:90-110`). The few
comments say why (`ps:python/src/algorithms/cfr.py:43`). Minuses: the
algorithm is picked by four booleans, and the type lets two be on at
once (`ps:python/src/algorithms/cfr.py:11-14`). Information-set keys are
strings (`ps:python/src/algorithms/cfr.py:21-29`). No Python function
has a docstring. The C++ has its own JSON reader and writer
(`ps:cpp/src/subgame_config.cpp:39-150`). The same game logic lives in
Python and in C++, with nothing to keep the two the same
(`ps:python/src/games/river_holdem.py:233`,
`ps:cpp/src/river_game.cpp:54`). The build turns on `-ffast-math` for a
numeric solver (`ps:cpp/CMakeLists.txt:32`).

Gap: both have a clean core and old sores. pkcore enforces its rules
with lints and types. The visitor's rules live in a guide that nothing
enforces.

### Proof (15)

**pkcore, 9.** 2,628 `#[test]` functions in `src/` and 140 in `tests/`.
Two fuzz targets and a mutation test config. CI tests on three
toolchains (`.github/workflows/basic.yaml:26`), and runs clippy,
format, docs, a semver check, a build with no default features and a
WASM build. The host shows every check that decides a result as
`success` on `main` (`a5b9022b`). On `c187acbc`, 17 checks were
`success`, one was neutral and two were still running when this was written. The river solver
is checked against poker_solver on six recorded spots. The new one has a
raise, and its test first proves that the raise is used
(`tests/oracle_river.rs:88-97`). One test proves that the check can fail
(`tests/oracle_river.rs:102`). The toy-game algorithms are held to a
multiple of poker_solver's numbers, and the value of Leduc is pinned to
the published one (`tests/toy_convergence.rs:79-96`, `:122-130`).
Minuses: coverage only reports and blocks nothing
(`.github/workflows/basic.yaml:152`). CI runs on Linux only. Two
toy-game rows miss the planned limit, at 2.31 and 2.51 times the
reference, and the tests say so (`tests/toy_convergence.rs:99-120`). The
repo's own debt list says the older solver tests use a board where every
showdown is a tie, and that `Solver::new` accepts an empty range
(`docs/TECHNICAL_DEBT.md:514`, `:521`).

*The toy pages are a second line of proof.* Their tests pin pkcore's
numbers to textbook values, through the published crate: -1/18 for Kuhn
(`toy:games/kuhn/src/math.rs:489`) and -0.0856 for Leduc, in Rust and in
a real browser (`toy:games/leduc/src/math.rs:1049`,
`toy:tests/leduc/training.spec.ts:25-27`). The host shows their checks
as `success`. The score stays at 9: this is more of what pkcore already
proves.

**poker_solver, 2.** No test file. No `assert` anywhere in `ps:python/`
or `ps:cpp/`. No CI: the host shows 0 check runs. No lint or format
config. Its guide asks for tests in `python/tests` and 90% coverage
(`ps:AGENTS.md:30-33`), and that folder does not exist. What it does
have: exact exploitability printed at each checkpoint
(`ps:cpp/src/main.cpp:451-463`), fixed seeds (`ps:cpp/src/main.cpp:36`),
and a slow evaluator that could check the fast one
(`ps:python/src/algorithms/vector_cfr.py:24`, `:167`). No command turns
that check on.

Gap: this is the round that decides the pageant. One repo checks itself
on every change, and checks itself against the other. The other gives
you a number to look at.

### Docs (10)

**pkcore, 9.** About 27,500 lines of `///` comments and about 1,000 doc
examples, which CI builds. A changelog kept to the day
(`CHANGELOG.md:8`). Design notes that say why (`docs/epics/`), 70 files
of defect write-ups (`docs/defects/`), 55 examples. The new timing page
says what is counted, what is not, and how the visitor's time was worked
out (`docs/EPIC-129_RESULTS.md:66-82`). Minuses: no CONTRIBUTING file.
There is a lot of prose (84,000 lines) and no map for a newcomer past
the README.

*The toy pages add a kind of doc that pkcore has none of:* 19 lessons a
reader can move, five for the cycle and seven each for Kuhn and Leduc
(`toy:docs/kuhn/README.md:5`, `:11-19`, `toy:docs/leduc/README.md:8-17`).
A new page runs five solver methods one step at a time
(`toy:www/leduc/methods.html:41-332`). They do not fix the two minuses
above, so the score stays at 9.

**poker_solver, 3.** A good README section on the JSON file
(`ps:README.md:34-54`). Past that: 56 comment lines in the whole repo,
no docstring, no changelog, no word on the strategy file it writes. The
contributor guide describes a repo that is not there: `python/tests/`
(`ps:AGENTS.md:7`), an algorithm called "FLOP" (`ps:AGENTS.md:4`), Rust
(`ps:AGENTS.md:27`, `:37`) and `make` targets with no Makefile
(`ps:AGENTS.md:15-20`). The README says "both C++ solvers"
(`ps:README.md:36`); there is one.

Gap: pkcore documents the API and the reasons, and a machine checks part
of it. The visitor's one guide misleads.

### Upkeep (10)

**pkcore, 9.** 944 commits in twelve months, 117 tags, a release on the
day of this report. Dependabot weekly (`.github/dependabot.yml`), a
pinned toolchain (`rust-toolchain.toml`), CI actions pinned by hash
(`.github/workflows/ci.yml:26`). The security policy now names the
current version, and CI fails if it does not (`SECURITY.md:7-10`,
`Makefile:215`). That was the only minus last time.

Why not 10? Two small faults, both about versions. The changelog has a
dated section for `0.27.3`, but there is no such tag or release
(`CHANGELOG.md:41`). And the new check ties the policy to `Cargo.toml`,
not to what is published. So on this commit the policy says "only the
latest published minor release" and names `0.28.x`, while the newest
version a user can get is `0.27.2`. A release closes that gap. A 10 here
would add one point and change nothing else.

*The toy pages keep step.* pktoy depends on pkcore `0.27.1`
(`toy:Cargo.toml:14`), has Dependabot (`toy:.github/dependabot.yml`) and
was released on the day of this report.

**poker_solver, 5.** Two commits, both on 2026-01-05. No tag, no
release. One pull request, open since 2026-12-22. Nothing can go stale,
because it has no dependency. Nothing in the files says it is broken.
Nothing says it is finished either. This is the anchor's "quiet but
whole".

Gap: one is looked after daily. The other was published once and left.

### Solver head to head (5)

**pkcore, 7 (no change).** New: one raise over each river bet, off by
default (`src/analysis/gto/game_tree.rs:1081`,
`src/analysis/gto/solver_config.rs:355`), read from the same JSON file
as poker_solver's (`src/analysis/gto/subgame.rs:391`). The two solvers
agree on it (`tests/oracle_river.rs:88`). It still has a stop at a target
(`src/analysis/gto/solver.rs:1224`), exploitability as a part of the pot
(`src/analysis/gto/solver.rs:463`), a weight for each hand
(`src/analysis/gto/solver.rs:204`, `:1001`), and river and turn trees
(`src/analysis/gto/game_tree.rs:685`, `:742`). Still missing: a second
raise, which it refuses by name (`src/analysis/gto/subgame.rs:391`), any
raise on the turn, and the fast loop. The loop walks the tree once for
each pair of hands (`src/analysis/gto/solver.rs:1162`).

**What the fast loop is worth.** pkcore now times both solvers to 0.5%
of the pot and publishes the result against itself
(`docs/EPIC-129_RESULTS.md:51-63`):

| Spot | pkcore, seconds | poker_solver, seconds | Times slower |
|---|---|---|---|
| Polarised river (best case) | 0.0036 | 0.000056 | about 65 |
| Wet board, 40 hands | 0.33 | 0.00026 | about 1,300 |
| Wet board, 20 hands, one raise (worst case) | 2.3 | 0.00088 | about 2,600 |

These are pkcore's recorded numbers, not mine. They are for small
ranges. The walk is by pairs, so a full range should be worse.

Why still 7? The raise moves pkcore up. The timing shows that the
missing piece weighs more than its shape alone told us. The anchor for 8
asks for raise trees and a loop that visits each node once for the whole
range. pkcore has part of the first and none of the second.

**poker_solver, 8 (no change).** CFR, CFR+, Linear CFR, DCFR and two
MCCFR forms (`ps:cpp/src/trainer.h:10-13`, `ps:cpp/src/main.cpp:49`).
Raises with a cap (`ps:cpp/src/river_game.cpp:76-88`). A weight for each
hand (`ps:cpp/src/river_game.cpp:219-223`). A showdown in linear time
(`ps:cpp/src/vector_eval.cpp:90-110`). A stop at a target and
exploitability in percent of pot (`ps:cpp/src/main.cpp:51`,
`:451-463`). Minus: river only. No turn.

Gap: on the river the visitor has the fuller tree and a design that is
about 65 to 2,600 times faster on
the recorded spots. pkcore alone reaches the turn,
and it alone has a test that holds the two solvers to the same answer.

### Seeing and trying it (5)

**pkcore, 10 (was 9), through its toy pages.** Without them, pkcore
shows its work as text in a terminal (55 examples).

- **A stranger finds it.** The play links are the first thing after the
  README's introduction (`README.md:25-26`). The last report named this
  gap as the one thing that held the score under 10.
- **No install.** The pages are live.
- **What a person can do.** Play either seat against a pkcore strategy
  and see how likely each of its actions was. In Kuhn, move a slider
  through the whole family of perfect strategies
  (`toy:www/kuhn/index.html:795-801`) and watch CFR learn beside the
  exact answer (`toy:games/kuhn/src/lib.rs:429`). In Leduc, train a
  strategy while the page stays usable (`toy:www/leduc/worker.js:1-9`),
  play it, and read the range that the game's value is in, next to the
  published value (`toy:games/leduc/src/opponent.rs:57-63`,
  `toy:www/leduc/index.html:565`).
- **It teaches.** 19 lessons over three games, from "How big is the
  game?" to "How does a computer learn it?", and a page on CFR, CFR+,
  DCFR, Fictitious Play and sampled CFR. The lessons keep their text when
  the engine does not load (`toy:tests/kuhn/math.spec.ts:63`).
- **Tests check the front end, and guard the deploy.** 459 browser
  tests, and a guard fails if one goes missing (`toy:Makefile:6`). The
  site deploys only after lint and tests pass
  (`toy:.github/workflows/pages.yaml:35-43`). Last time it did not wait.

Faults that remain. None is in the anchor, so none takes the 10 away,
but a 10 here means "meets the anchor", not "finished":

- The pages show toy games only. Nothing here shows Hold'em or the river
  solver.
- One browser is tested (`toy:playwright.config.ts`).
- The Kuhn code has one block written twice
  (`toy:games/kuhn/src/lib.rs:391`, `:443`). The trainers' scripts sit
  inside their HTML files.
- No changelog. One note is out of date: it says three functions
  (`toy:docs/kuhn/demo-evaluation.md:10`), and there are more.

**poker_solver, 6.** A desktop GUI for the river solver, in one file
(`ps:python/src/cli/subgame_gui.py:287`). It covers the whole job: a
13 by 13 range grid for each player with a brush and a weight for each
single hand (`ps:python/src/cli/subgame_gui.py:652`, `:1255`, `:1292`),
the bet tree and the algorithm (`ps:python/src/cli/subgame_gui.py:535`),
a solve button that runs the C++ solver and can stop it
(`ps:python/src/cli/subgame_gui.py:1476-1504`, `:1552`), the solved
strategy on the grid, node by node
(`ps:python/src/cli/subgame_gui.py:832`, `:1947`), and save and load of
the spot as JSON (`ps:python/src/cli/subgame_gui.py:1417-1430`). It
needs no package beyond Python. Minuses: the README has no command to
start it (`ps:README.md:36` and `:59` only mention it). The C++ solver
must be built first (`ps:python/src/cli/subgame_gui.py:273-279`). No
test. It is one 2,108-line file with one class from line 287 to the end.
It explains nothing: it is a tool, not a lesson. The toy games have text
output only (`ps:python/src/cli/run_exploitability.py:137-138`).

Gap: poker_solver's GUI does more of its repo's main job. pkcore's pages
do a smaller job, and do it in the open: no install, lessons, and tests
before every deploy.

## pkcore: strengths and minuses

Strengths:

- Proof on every change: three toolchains, fuzz targets, a semver check
  (`.github/workflows/basic.yaml:26`).
- Its solvers are held to an outside reference: six river spots and the
  toy-game table (`tests/oracle_river.rs:59-97`,
  `tests/toy_convergence.rs:79-130`).
- Live pages, linked from the README, where a person plays against it
  and learns the math, with 459 browser tests (`README.md:25-26`,
  `toy:Makefile:6`).
- Breadth with code behind it: four game families, a table engine, two
  toy games and six textbook algorithms (`src/games/`,
  `examples/toy_bench.rs:31-52`).
- A changelog, and a tag for almost every version (`CHANGELOG.md:8`).
- Strict lints for the whole package (`Cargo.toml:33-35`).
- It writes its own faults down, now with a table that shows how much
  slower it is than its rival (`docs/TECHNICAL_DEBT.md`,
  `docs/defects/`, `docs/EPIC-129_RESULTS.md:51-63`).

Minuses:

- The river solver is about 65 to 2,600 times slower than
  poker_solver's on the recorded spots, because of its pair loop
  (`src/analysis/gto/solver.rs:1162`, `docs/EPIC-129_RESULTS.md:51-63`).
- The `Pile` trait makes many types panic on methods they cannot do: 46
  `unimplemented!` calls in `src/` (`src/lib.rs:923`,
  `src/arrays/five.rs:347`).
- A 798-line README that ends in notes to self (`README.md:597`,
  `:752`, `:768`).
- One raise only, and only on the river
  (`src/analysis/gto/subgame.rs:391`).
- A 17,601-line source file (`src/games/razz/california.rs`).
- Twin tree builders with eight arguments each
  (`src/analysis/gto/game_tree.rs:857`, `:1014`).

## poker_solver: strengths and minuses

Strengths:

- The river solver design: one visit per node for the whole range, and a
  linear showdown (`ps:cpp/src/vector_eval.cpp:90-110`).
- Six algorithms in a few hundred lines each
  (`ps:cpp/src/trainer.h:10-13`).
- Raises, weights, all-in and a target stop in one small config
  (`ps:README.md:38-50`).
- A GUI that covers the whole river job, from range to solved strategy
  (`ps:python/src/cli/subgame_gui.py:652`, `:832`, `:1476`).
- No dependency at all. Nothing to install for the Python side.
- A short README whose commands match the code (`ps:README.md:14-32`).

Minuses:

- No test, no CI, no lint (`ps:AGENTS.md:30-33` asks for all three).
- The guide describes folders, tools and an algorithm that do not exist
  (`ps:AGENTS.md:4`, `:7`, `:15-20`, `:27`).
- The C++ loader drops six size lists the README offers
  (`ps:cpp/src/subgame_config.cpp:381-386`, `ps:README.md:53-54`).
- The GUI is one 2,108-line file with no start command in the README and
  no test (`ps:python/src/cli/subgame_gui.py:287`).
- Two copies of the game logic, in two languages, with nothing to keep
  them equal (`ps:python/src/games/river_holdem.py:233`,
  `ps:cpp/src/river_game.cpp:54`).
- Leduc with half-size bets and no note, and no published value to check
  against (`ps:python/src/games/leduc.py:71`).

## Steal list

Nothing here was tried. Each item is from reading.

**pkcore should take from poker_solver:**

- The range-at-once walk with a sorted, prefix-sum showdown. This is now
  the biggest gap, and it has a number. Take the idea, not the code:
  pkcore's own rule is to run the other solver as an oracle and not to
  copy it. It is planned (`docs/epics/EPIC-131_Vectorised_Engine.md`),
  and the current goal rules it out for now (`docs/epics/GOALS.md`).
- More than one raise, with a cap (`docs/epics/EPIC-132_Trees.md`).
- A front end for the river solver itself. poker_solver's GUI lets a
  person paint two ranges, solve, and read the strategy node by node
  (`ps:python/src/cli/subgame_gui.py:652`, `:832`). This may not carry
  over as is: with the pair loop, 20 hands and one raise take 2.3
  seconds on the author's own machine. A full range in a browser must
  wait for the fast loop.
- A README a stranger can read in two minutes. The visitor needs 59
  lines. Move the TODO, libraries and personal sections
  (`README.md:597`, `:752`, `:768`) to `docs/`.

**poker_solver should take from pkcore:**

- Tests that pin known answers, as its own guide asks
  (`ps:AGENTS.md:32`). Models: `tests/kuhn_poker.rs:247` pins the Kuhn
  value, and `tests/toy_convergence.rs:122-130` pins the Leduc value.
  This may not carry over as is: the visitor's Leduc is not the standard
  game, so its expected value must be worked out first.
- Recorded spots with recorded answers, so a later change cannot move a
  result in silence (`tests/oracle_river.rs:59-85`).
- One CI workflow that runs tests, lint and format
  (`.github/workflows/basic.yaml`).
- An enum for the algorithm in place of four booleans
  (`src/analysis/gto/solver_config.rs:53` against
  `ps:python/src/algorithms/cfr.py:11-14`).
- From the toy pages: show the published value beside the solved one
  (`toy:www/leduc/index.html:565`).
- From the toy pages: tests that drive the front end
  (`toy:tests/leduc/training.spec.ts:14-28`). This will not carry over
  as is: the GUI is a desktop window, not a web page, so it needs another
  test tool.
- A changelog and tags, so a user can name the version they checked.
- A contributor guide that matches the repo, and a start command for
  the GUI in the README.

**Inside the pkcore project** (not from a rival, so not part of the
steal list proper):

- Shorten the README. It is the last large fault at the front door.
- Tag `0.27.3`, or say in the changelog that it was not released.
- Make one river tree builder out of the two twins before the tree gets
  a second raise.
- pktoy should take pkcore's changelog (`CHANGELOG.md:8`).
- Fix or delete `toy:docs/kuhn/demo-evaluation.md`.

## Not judged

- **No code was run** for this report, in any repo. "Has tests" is what
  the files show. "Passes" is what the host's CI shows for that commit.
  The visitor has no CI, so it has no such result.
- **No front end was used.** The toy pages and the GUI were judged from
  their files. I checked only that the live addresses answer. The GUI was
  not started.
- **The judge was not blind.** Earlier work in this repo gave me
  knowledge of both contestants. I read the last report first, and its
  scores were my starting point. The three pkcore scores that could have
  moved for what was fixed (First impression, Upkeep, Seeing and trying
  it) were each checked against the anchor. Two moved.
- **pkcore worked from the last report.** Its current goal was written
  to fix what that report found (`docs/epics/GOALS.md`). So some of its
  gain is from fixing the list. The fixes are real, but the visitor had
  no such list.
- **Home advantage.** pkcore and pktoy have the same author and the same
  house rules. I scored only what the files show.
- **An uneven count of front ends.** pkcore's pages are in an extra
  repo. poker_solver's GUI is inside its one repo. I judged each side's
  front end as a whole.
- **Work in progress.** pkcore's commit is an open pull request. pktoy
  has newer, uncommitted work on this machine; it was left out.
- **Speed.** The times are from pkcore's own tool and page, on one Apple
  M1, on six small spots. poker_solver's time is calculated, not timed
  directly (`docs/EPIC-129_RESULTS.md:71-73`). I did not repeat them.
- **Correctness of results.** I did not check a solved strategy from
  either repo.
- **Sampling.** In pkcore I read parts of a few source files out of 337.
  In poker_solver, parts of the core files; the points on its GUI and
  its Python river game are from the last report, on the same commit. In
  pktoy, the Kuhn code, the workflows and the test config, and parts of
  the rest.
- **Steering text.** No repo tries to steer a judge. All three have a
  guide for coding agents (`CLAUDE.md`, `toy:CLAUDE.md`, `ps:AGENTS.md`).
  I counted none as a plus.
- **Not looked at:** security of any repo, licences of dependencies,
  pkcore's `perf/` crate, and pkcore's other web demo that the README
  links (`README.md:315`).
