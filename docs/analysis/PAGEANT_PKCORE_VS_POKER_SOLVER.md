# Pageant: pkcore vs poker_solver

2026-12-28 · pkcore at `29798db0`, with its two toy pages: pktoy-kuhn at
`ca18251` and pktoy-leduc at `cf603e2` · poker_solver at `6a10442` ·
focus: the toy pages count as pkcore's visual and interactive part

This report replaces the report of 2026-12-24 (pkcore at `1e7e7d0b`).

**There are two contestants.** pkcore is the home repo.
`noambrown/poker_solver` is the visitor. `ImperialBower/pktoy-kuhn` and
`ImperialBower/pktoy-leduc` are not contestants. They are part of the
pkcore project: two small web pages that let a person see and try what
pkcore works out. They get no score of their own. Their evidence counts
on pkcore's side, the good and the bad, in the same way that
poker_solver's GUI counts on its side.

A path that starts with `ps:` is in poker_solver. A path that starts
with `kuhn:` is in pktoy-kuhn. A path that starts with `leduc:` is in
pktoy-leduc. Every other path is in pkcore.

All four checkouts equal their host's default branch on this date. No
code was run for this report. The points are a judgment for this pair,
not a measurement. Change one score and run the script again to see the
result move.

## Crown

**CLEAR WIN: pkcore, 80.5 to 53.5.** Read the next paragraph before you
use that number.

The lead is 27 points. 20.5 of them come from three rounds: Proof, Docs
and Upkeep. pkcore has about 2,760 tests, 21 CI checks that pass on this
commit, a changelog and 116 tags. poker_solver has no test, no CI, no
changelog and two commits. On the three rounds that judge the code and
its front door (First impression, Talent, Craft) pkcore leads by 5.5
points.

The two repos do different jobs. pkcore is a wide poker library.
poker_solver is a small research solver for one street. So the total
compares the quality of the work, not which one to use for a job. They
meet head to head in two places:

- **The river solver: poker_solver still wins, 8 to 7.** It has raises
  and a fast loop. pkcore has neither. The gap was 8 to 5 four days ago.
  pkcore's solver now stops at its target, takes hand weights, and
  agrees with poker_solver's answer on five recorded spots.
- **Seeing and trying it: pkcore wins, 9 to 6.** This is where the toy
  pages count. A person can open two live pages, play Kuhn and Leduc
  against pkcore, train a strategy, and work through fourteen short
  lessons. About 340 browser tests check those pages. poker_solver has a
  real desktop GUI for its river solver, with no test and no start
  command.

**What the toy pages add to pkcore:**

- They win one round for it, worth 1.5 points of the lead.
- They are proof in three other rounds: two outside programs build on
  the published crate, their tests pin pkcore's numbers to published
  values in a real browser, and their lessons explain the math.
- They add no points in First impression, because pkcore's README does
  not name them. The only link is in `ROADMAP.md:29-30`. One line in the
  README would fix that.

Who should pick which:

- You want a **poker library to build on**: pick pkcore. The other repo
  is not a library.
- You want to **learn Kuhn or Leduc, or show them to someone**: use
  pkcore's toy pages.
- You want a **river solver with raises, to run or to study today**:
  pick poker_solver. Check its numbers yourself, because it ships no
  test.

Confidence: high on Proof, Docs and Upkeep, where the evidence is
countable. Medium on Talent and Craft, where one point either way is
fair. The win does not depend on the toy pages: without the last round,
pkcore still leads by more than 25 points. Neither repo says it is
replaced or archived. pkcore calls itself "Work In Progress"
(`README.md:11`).

## Contestants

| | pkcore | poker_solver |
|---|---|---|
| Kind | library (Rust crate, published), with two web pages in sibling repos | research and sample code, with two command-line tools and a desktop GUI |
| Aim, in its own words | "Rust poker library." Hold'em, Omaha, Stud, Razz (`README.md:13-18`) | "builds a no-limit Texas hold'em river subgame solver, starting with Kuhn and Leduc poker for validation" (`ps:README.md:3`) |
| Stack | Rust 2024, toolchain pinned at 1.100.1. The pages: Rust to WebAssembly, plain JavaScript, Playwright | Python (standard library only) and C++17 with CMake |
| Size | about 157,000 source lines, plus about 6,000 in the two pages | about 6,900 source lines |

The two toy pages, in their own words:

- pktoy-kuhn: "Interactive Kuhn poker trainer powered by pkcore +
  WebAssembly" (`kuhn:README.md:3`).
- pktoy-leduc: "All rules, payoffs and strategies come from pkcore, and
  so does every number in the lessons. This repo only draws them"
  (`leduc:README.md:33-34`).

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
| files | 1126 | 39 |
| languages | Rust 156638, Python 577, Shell 267 | Python 4236, C++ 2378, C/C++ header 263 |
| source files | 337 | 32 |
| source lines | 157482 | 6877 |
| separate test files | 30 | 0 |
| separate test lines | 6239 | 0 |
| tests inside source files | 2781 | 0 |
| prose doc lines | 83534 | 102 |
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
| head | 29798db0 | 6a10442 |
| commits | 1769 | 2 |
| first commit | 2022-05-15 | 2026-01-05 |
| last commit | 2026-12-28 | 2026-01-05 |
| commits last 12 months | 944 | 2 |
| authors | 4 | 1 |
| tags | 116 | 0 |

Rows I corrected. The script names one CI file; pkcore has six. pkcore
has a `Cargo.lock` on disk, but git ignores it (`.gitignore:30`).
poker_solver needs no lockfile: its Python imports only the standard
library and its C++ has no dependency. Test counts are by marker and are
rough.

The toy pages, for the record:

| Fact | pktoy-kuhn | pktoy-leduc |
|---|---|---|
| files | 124 | 146 |
| languages | JavaScript 1382, Rust 1050, TypeScript 38 | Rust 2079, JavaScript 1712, TypeScript 45 |
| Rust tests | 23 | 62 |
| browser tests | about 180, by marker | 164, by its own count (`leduc:Makefile:34`) |
| readme lines | 39 | 102 |
| ci | 2 workflow files | 2 workflow files |
| lockfile | Cargo.lock, package-lock.json | Cargo.lock, package-lock.json |
| commits | 45 | 15 |
| first commit | 2026-04-07 | 2026-12-24 |
| last commit | 2026-12-27 | 2026-12-28 |
| tags | 5 | 3 |

About 90 files in each toy repo are a `docs/deconstruct/` pack. The
script counts each pack's 667-line dump script as JavaScript source. It
does not count the page scripts, because they are inside HTML files: 730
lines in `kuhn:www/index.html:855-1587` and 570 lines in
`leduc:www/index.html:559-1129`.

From the host: poker_solver has 245 stars and 33 forks, one open pull
request and no release. pkcore's last release is `v0.27.1`
(2026-12-27). Both toy pages are live and were released on the same day
(`v0.4.1`, `v0.3.0`). These stay off the scorecard.

## Scorecard

The six standard rounds have the skill's default weights. Two ad hoc
rounds share the last 10 points.

| Round | Weight | pkcore | poker_solver | pkcore pts | poker_solver pts | Sash |
|---|---|---|---|---|---|---|
| First impression | 10.0 | 7 | 6 | 7.0 | 6.0 | pkcore |
| Talent | 25.0 | 8 | 7 | 20.0 | 17.5 | pkcore |
| Craft | 20.0 | 7 | 6 | 14.0 | 12.0 | pkcore |
| Proof | 15.0 | 9 | 2 | 13.5 | 3.0 | pkcore |
| Docs | 10.0 | 9 | 3 | 9.0 | 3.0 | pkcore |
| Upkeep | 10.0 | 9 | 5 | 9.0 | 5.0 | pkcore |
| Solver head to head | 5.0 | 7 | 8 | 3.5 | 4.0 | poker_solver |
| Seeing and trying it | 5.0 | 9 | 6 | 4.5 | 3.0 | pkcore |
| **Total** | **100** |  |  | **80.5** | **53.5** | 7 to 1 |

CLEAR WIN: pkcore leads by 27.0.

**How this scorecard was chosen, and its limit.** The 2026-12-24 report
had one ad hoc round, Solver head to head, at 10 points. This report
keeps that round and its anchors, and adds one round for the focus the
developer gave: the toy pages as the visual and interactive part of
pkcore. Each gets 5 points. The second round was added after I had read
all four repos, so it was not locked blind. Its effect on the lead is
1.5 points. Give all 10 points back to Solver head to head, and the
result is 79.5 to 54.5.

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

**pkcore, 7.** The top of the README says what it is and gives a short
example (`README.md:13-18`, `:27`). Setup names the prerequisites and
the pinned toolchain, and its four `make` targets exist
(`README.md:51-63`; `Makefile:14`, `:105`, `:174`, `:297`). Two
licences. Minuses: the README is 774 lines and ends with a TODO list
(`README.md:573`), a list of libraries the author may use
(`README.md:728`) and a personal section (`README.md:744`). It has no
word on Kuhn, Leduc, the algorithm bench or the solver cross-check. A
bare `make` needs a private repo, which the README admits
(`README.md:64-66`). The top level has 24 tracked files, with an e-book
and two diaries among them.

*The toy pages add nothing here.* Each has a good front door of its own:
a play link, a lessons link, and in pktoy-leduc a "Run it" section whose
five commands exist (`kuhn:README.md:9-11`, `leduc:README.md:6-9`,
`:36-60`). Both link to pkcore. pkcore does not link back from its
README. A stranger finds them only in a table in `ROADMAP.md:29-30`.

**poker_solver, 6.** One paragraph says what it is (`ps:README.md:3`).
Three start commands, and each names a module or a build target that
exists (`ps:README.md:17`, `:23`, `:29-31`; `ps:cpp/CMakeLists.txt:14`).
MIT licence. Seven entries at the top level. Minuses: no Python version,
no compiler or CMake version, no sample output.

Gap: pkcore tells a stranger more and its commands are checked by its
Makefile, but it buries the start under 700 lines and hides its best
demo. The visitor is short and tidy with holes.

### Talent (25)

**pkcore, 8.** Each game the README names has code: `src/games/omaha.rs`,
`src/games/stud.rs`, `src/games/razz.rs`, and the table in
`src/casino/table.rs`. A CI job replays hands for all four variants
(`.github/workflows/ci.yml:79`). Errors go through one enum
(`src/lib.rs:571`). New since the last report: Leduc beside Kuhn, and
CFR, CFR+, Linear CFR, DCFR, MCCFR and Fictitious Play behind one
command (`examples/toy_bench.rs:31-52`). Minuses: one real stub,
`unimplemented!("Some day..")` (`src/bard.rs:588`). The repo's own debt
list has 118 open items (`docs/TECHNICAL_DEBT.md`). The crate still
calls itself a prototype (`Cargo.toml:3`).

*The toy pages are proof here, not points.* Two programs outside the
repo build on the published crate with its lean feature set, for a
browser (`kuhn:Cargo.toml:15`, `leduc:Cargo.toml:16`). So the game and
solver API works for a user who is not the author's own test.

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

Files read. pkcore: `src/lib.rs`, `src/games/razz/california.rs`,
`src/analysis/gto/solver.rs`, `src/analysis/tabular/cfr.rs`,
`examples/toy_bench.rs` (parts). poker_solver:
`ps:python/src/algorithms/cfr.py`, `ps:cpp/src/vector_eval.cpp`,
`ps:cpp/src/main.cpp`, `ps:cpp/src/subgame_config.cpp`,
`ps:python/src/cli/run_exploitability.py`. The toy pages and the GUI are
judged in the last round.

**pkcore, 7.** A clear module tree (`src/lib.rs:439-460`). Types carry
meaning: the algorithm is an enum, so two cannot be on at once
(`src/analysis/gto/solver_config.rs:53`). Lints are strict and package
wide (`Cargo.toml:33-35`). The only `unsafe` is a counting allocator for
tests (`src/lib.rs:487`). The new solver code reads well: one file
header states the update rule, and the walk is about 45 lines
(`src/analysis/tabular/cfr.rs:1-17`, `:262-312`). Minuses: the public
`Pile` trait (`src/lib.rs:923`) is too wide. `src/` has 60
`unimplemented!` calls, most of them in types that cannot do what the
trait asks, and each is a panic in library code
(`src/arrays/five.rs:347`, `src/arrays/seven.rs:228`,
`src/play/board.rs:153`). The README lists a dozen overlapping card
collections to merge (`README.md:576-590`). One file is 17,601 lines
(`src/games/razz/california.rs:84`, `:6264`, `:7622`).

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

**pkcore, 9.** 2,623 `#[test]` functions in `src/` and 139 in `tests/`.
Two fuzz targets and a mutation test config. CI tests on three
toolchains (`.github/workflows/basic.yaml:26`), and runs clippy,
format, docs, a semver check, a build with no default features and a
WASM build. The host shows 21 checks, all `success`, on `29798db0`. New
since the last report: the river solver is checked against poker_solver
on five recorded spots, with one test that proves the check can fail
(`tests/oracle_river.rs:59-85`, `:89`). The toy-game algorithms are held
to a multiple of poker_solver's numbers, and the value of Leduc is
pinned to the published one (`tests/toy_convergence.rs:79-96`,
`:122-130`). Minuses: coverage only reports and blocks nothing
(`.github/workflows/basic.yaml:152`). CI runs on Linux only. Two
toy-game rows miss the planned limit, at 2.31 and 2.51 times the
reference, and the tests say so (`tests/toy_convergence.rs:99-120`).
The repo's own debt list says the older solver tests use a board where
every showdown is a tie, and that the solver accepts an empty range
(`docs/TECHNICAL_DEBT.md:496`, `:503`).

*The toy pages are a second line of proof.* Their tests pin pkcore's
numbers to textbook values, through the published crate, in a real
browser: -1/18 for Kuhn (`kuhn:src/math.rs:437`) and -0.0856 for Leduc
(`leduc:src/math.rs:783`, `leduc:tests/training.spec.ts:25-27`). The
host shows their checks as `success` on both commits. The score stays
at 9: this is more of what pkcore already proves.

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
on every change, and now checks itself against the other. The other
gives you a number to look at.

### Docs (10)

**pkcore, 9.** About 27,000 lines of `///` comments and about 970 doc
examples, which CI builds. A changelog kept to the day
(`CHANGELOG.md:8`). Design notes that say why (`docs/epics/`), 67 files
of defect write-ups (`docs/defects/`), 55 examples. Minuses: no
CONTRIBUTING file. There is a lot of prose (83,000 lines) and no map for
a newcomer past the README.

*The toy pages add a kind of doc that pkcore has none of:* fourteen
lessons a reader can move (`kuhn:www/math.js:208-660`,
`leduc:README.md:8-17`), and for each page a pack that takes it apart so
that another person can rebuild it
(`leduc:docs/deconstruct/specific/README.md:1-9`,
`kuhn:docs/deconstruct/specific/README.md:1-9`). They do not fix the two
minuses above, so the score stays at 9.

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

**pkcore, 9.** 944 commits in twelve months, 116 tags, a release the day
before this report, and `Cargo.toml` equals the newest tag. Dependabot
weekly (`.github/dependabot.yml`), a pinned toolchain
(`rust-toolchain.toml`), CI actions pinned by hash
(`.github/workflows/ci.yml:26`). Minus: the security policy says the
supported version is `0.15.x` (`SECURITY.md:7-10`). The crate is at
`0.27.1`.

*The toy pages keep step.* Both depend on pkcore `0.27` and both were
released on the day pkcore `0.27.1` was. Neither has Dependabot.

**poker_solver, 5.** Two commits, both on 2026-01-05. No tag, no
release. Nothing can go stale, because it has no dependency. Nothing in
the files says it is broken. Nothing says it is finished either. This is
the anchor's "quiet but whole".

Gap: one is looked after daily. The other was published once and left.

### Solver head to head (5)

**pkcore, 7 (was 5).** New since `1e7e7d0b`: `solve` stops at its target
(`src/analysis/gto/solver.rs:1205-1217`). Exploitability comes as a
fraction of the pot (`src/analysis/gto/solver.rs:450`). Each hand has a
weight (`src/analysis/gto/solver.rs:204`, `:987`). A spot is read from a
JSON file, and the answer agrees with poker_solver's on five recorded
spots (`tests/oracle_river.rs:59-85`). River and turn trees
(`src/analysis/gto/game_tree.rs:665`, `:722`). Still missing: raises
(`src/analysis/gto/game_tree.rs:833`). The loop still walks the tree
once for each pair of hands (`src/analysis/gto/solver.rs:1143`).

**poker_solver, 8 (no change).** CFR, CFR+, Linear CFR, DCFR and two
MCCFR forms (`ps:cpp/src/trainer.h:10-13`, `ps:cpp/src/main.cpp:49`).
Raises with a cap (`ps:cpp/src/river_game.cpp:76-88`). A weight for each
hand (`ps:cpp/src/river_game.cpp:219-223`). A showdown in linear time
(`ps:cpp/src/vector_eval.cpp:90-110`). A stop at a target and
exploitability in percent of pot (`ps:cpp/src/main.cpp:51`,
`:451-463`). Minus: river only. No turn.

Gap: on the river the visitor still has the fuller and faster design.
pkcore closed the gap from 3 points to 1. It alone reaches the turn, and
it alone has a test that holds the two solvers to the same answer.

### Seeing and trying it (5)

**pkcore, 9, through its toy pages.** Without them, pkcore shows its
work as text in a terminal (55 examples).

- **No install.** Both pages are live. The READMEs link to the trainer
  and to the lessons (`kuhn:README.md:9-11`, `leduc:README.md:6-9`).
- **What a person can do.** Play either seat against a pkcore strategy
  and see how likely each of its actions was. In Kuhn, move a slider
  through the whole family of perfect strategies
  (`kuhn:src/lib.rs:283-291`) and watch CFR learn beside the exact
  answer (`kuhn:src/lib.rs:414-435`). In Leduc, train a strategy while
  the page stays usable (`leduc:www/worker.js:1-9`), play it, and read
  the range that the game's value is in, next to the published value
  (`leduc:src/opponent.rs:57-63`, `leduc:www/index.html:565`).
- **It teaches.** Seven lessons for each game, from "How big is the
  game?" to "How does a computer learn it?" (`kuhn:README.md:13-19`,
  `leduc:README.md:11-17`). The lessons keep their text when the engine
  does not load (`kuhn:tests/math.spec.ts:63`).
- **Tests check the front end.** About 180 browser tests for Kuhn and
  164 for Leduc. Leduc's run twice, on its own page and inside a frame,
  and a guard fails if one goes missing
  (`leduc:playwright.config.ts:34-42`, `leduc:Makefile:34-42`).

Minuses:

- pkcore's README does not name either page (`ROADMAP.md:29-30` is the
  only link). That holds the score under 10.
- The pages show Kuhn and Leduc only. Nothing here shows Hold'em, the
  river solver or the algorithm bench.
- pktoy-kuhn is the looser of the two: no lint or format check in CI,
  three entry points that can panic (`kuhn:src/lib.rs:202`, `:395`,
  `:447`), one block written twice (`kuhn:src/lib.rs:385-409`,
  `:437-466`), and CI that builds with `stable` where the manifest names
  1.100.1 (`kuhn:Cargo.toml:6`,
  `kuhn:.github/workflows/deploy.yml:24`).
- In both, deploy does not wait for the tests
  (`kuhn:.github/workflows/deploy.yml:17-63`,
  `leduc:.github/workflows/deploy.yml:54`), one browser is tested, and
  the trainer's script sits inside its HTML file.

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
on every push.

## pkcore: strengths and minuses

Strengths:

- Proof on every change: 21 passing checks, three toolchains, fuzz
  targets, a semver check (`.github/workflows/basic.yaml:26`).
- Its solvers are held to an outside reference: five river spots and the
  toy-game table (`tests/oracle_river.rs:59-85`,
  `tests/toy_convergence.rs:79-130`).
- Two live pages where a person plays against it and learns the math,
  with about 340 browser tests (`leduc:README.md:6-28`,
  `kuhn:README.md:9-19`).
- Breadth with code behind it: four game families, a table engine, two
  toy games and six textbook algorithms (`src/games/`,
  `examples/toy_bench.rs:31-52`).
- A changelog and a tag for every release (`CHANGELOG.md:8`).
- Strict lints for the whole package (`Cargo.toml:33-35`).
- It writes its own faults down (`docs/TECHNICAL_DEBT.md`,
  `docs/defects/`).

Minuses:

- The `Pile` trait makes many types panic on methods they cannot do: 60
  `unimplemented!` calls in `src/` (`src/lib.rs:923`,
  `src/arrays/five.rs:347`).
- A 774-line README that ends in notes to self, and names neither the
  toy pages nor the newest solver work (`README.md:573`, `:728`,
  `:744`).
- The river solver has no raises and a pair loop
  (`src/analysis/gto/game_tree.rs:833`,
  `src/analysis/gto/solver.rs:1143`).
- A 17,601-line source file (`src/games/razz/california.rs`).
- The security policy names a version twelve minor releases old
  (`SECURITY.md:7-10`).
- A crowded top level: 24 tracked files, an e-book and two diaries.

### The toy pages, one against the other (no score)

pktoy-leduc is the better-made of the two. pktoy-kuhn is eight months
older and less strict.

| | pktoy-kuhn | pktoy-leduc |
|---|---|---|
| README | no word on how to build or run it | "Run it" with five commands that exist (`leduc:README.md:36-60`) |
| Errors | three `expect` calls in entry points (`kuhn:src/lib.rs:202`, `:395`, `:447`) | one error type, one JSON exit, lints that refuse a panic (`leduc:src/error.rs:9-58`, `leduc:src/lib.rs:46-52`, `leduc:Cargo.toml:23-26`) |
| Lint in CI | none | format and clippy, warnings denied (`leduc:.github/workflows/test.yml:32-33`) |
| Pins | CI uses `stable`; actions by tag (`kuhn:.github/workflows/deploy.yml:21-24`) | toolchain file; actions by hash (`leduc:rust-toolchain.toml`, `leduc:.github/workflows/test.yml:16`) |
| Docs | one note is out of date: it says three entry points, the page imports eight (`kuhn:docs/demo-evaluation.md:10-11`, `kuhn:www/index.html:856`) | a page contract that a test checks (`leduc:LAB.md:1-10`, `leduc:tests/contract.spec.ts:8-12`) |
| Both | no changelog, no Dependabot, deploy does not wait for tests, golden vectors with no check | the same |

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

- Raises with a cap, and the range-at-once walk with a sorted,
  prefix-sum showdown. Take the idea, not the code: pkcore's own rule is
  to run the other solver as an oracle and never read its source. Both
  are planned (`docs/epics/EPIC-131_Vectorised_Engine.md`,
  `docs/epics/EPIC-132_Trees.md`).
- A front end for the river solver itself. poker_solver's GUI lets a
  person paint two ranges, solve, and read the strategy node by node
  (`ps:python/src/cli/subgame_gui.py:652`, `:832`). pkcore's pages stop
  at the toy games. This may not carry over as is: pkcore's solver has a
  pair loop, so a full range may be too slow in a browser until the
  vectorised engine exists.
- A README a stranger can read in two minutes. The visitor needs 59
  lines. Move `README.md:573-774` (TODO, libraries, personal section) to
  `docs/`.
- A tidy top level: move `pkcore-v0.7.0.epub`, `DIARY.md` and
  `DIARY_LINKED.md` out of the root.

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
- From the toy pages: say which stakes the toy game uses, where a person
  will see it (`leduc:src/table.rs:107-113`), and show the published
  value beside the solved one (`leduc:www/index.html:565`).
- From the toy pages: tests that drive the front end
  (`leduc:tests/training.spec.ts:14-28`). This will not carry over as
  is: the GUI is a desktop window, not a web page, so it needs another
  test tool.
- A changelog and tags, so a user can name the version they checked.
- A contributor guide that matches the repo, and a start command for
  the GUI in the README.

**Inside the pkcore project** (not from a rival, so not part of the
steal list proper):

- Name both toy pages near the top of pkcore's `README.md`, with their
  play links. This is the cheapest point on the scorecard.
- pktoy-kuhn should take pktoy-leduc's `make lint` and its CI step, its
  error type, its toolchain file and hash pins, its "Run it" section,
  and its test-count guard (see the table above). Expect a first format
  run with many changes: `kuhn:src/lib.rs` is aligned by hand.
- Both toy pages should take pkcore's changelog and Dependabot
  (`CHANGELOG.md:8`, `.github/dependabot.yml`), and make deploy wait
  for the test jobs.
- Fix or delete `kuhn:docs/demo-evaluation.md`. Bring
  `SECURITY.md:7-10` up to the current version.

## Not judged

- **No code was run** for this report, in any repo. "Has tests" is what
  the files show. "Passes" is what the host's CI shows for that commit.
  The visitor has no CI, so it has no such result.
- **No front end was opened.** The toy pages and the GUI were judged
  from their files. The live sites were not visited, and the GUI was
  not started.
- **The judge was not blind.** Earlier work in this repo gave me
  knowledge of both contestants, and an earlier pass of this report on
  the same day scored the toy pages as two more contestants. The
  developer then set the framing used here: the toy pages are part of
  the pkcore project. I kept the default weights and the first report's
  ad hoc round, and say above what the second ad hoc round is worth.
- **Home advantage.** pkcore and both toy pages have the same author
  and the same house rules. I scored only what the files show. The house
  rules themselves earned no points.
- **An uneven count of front ends.** pkcore's side has two pages in two
  extra repos. poker_solver's GUI is inside its one repo. I judged each
  side's front end as a whole.
- **Uncommitted files.** pkcore's `docs/TECHNICAL_DEBT.md` and
  `docs/BACKLOG.md` have uncommitted edits. The debt count and its line
  numbers are from the file on disk.
- **Speed.** No timing of either solver. "Slow" and "fast" are from the
  shape of the loops.
- **Correctness of results.** I did not check a solved strategy from
  either repo.
- **Sampling.** In pkcore I read parts of five source files out of 337.
  In poker_solver, five out of 32, and the outline of the GUI. In the
  toy pages, most of the Rust and script files in part or in full. The
  small repos got a larger share read.
- **Steering text.** No repo tries to steer a judge. pkcore and
  poker_solver have a guide for coding agents (`CLAUDE.md`,
  `ps:AGENTS.md`). I counted neither as a plus.
- **Not looked at:** security of any repo, licences of dependencies,
  pkcore's `perf/` crate, pkcore's other web demo that the README links
  (`README.md:291`), and the browser tests' own code past three files in
  each toy page.
