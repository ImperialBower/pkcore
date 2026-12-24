# EPIC-129: The River Oracle — subgame files and a cross-check (ORACLE)

> **Provenance.** Drafted 2026-12-24 against pkcore `main` @ `682f4ddf`
> (`0.25.4`, `Cargo.toml:4`). It comes from the gap analysis in
> [`ANALYSIS_Noam_Brown_Poker_Solver.md`](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md),
> which compared pkcore with `noambrown/poker_solver` @ `6a10442`. The file
> formats described here are that repo's documented input and output. Its
> C++ solver was **not built or run** for this draft; Phase 0 does that.
> `ps:` marks a path inside that repo. No Rust in this document has been
> compiled. Every Rust block is a sketch.

## Summary

- **Builds:** a river spot as a file. pkcore reads and writes the subgame
  JSON that `noambrown/poker_solver` uses, reads that solver's strategy
  dump, and can score a foreign strategy with its own best response. Three
  small changes to the hold'em `Solver` make the two solvers comparable:
  weighted ranges, an early stop that works, and a result in percent of
  pot.
- **Why:** pkcore's solver has never been checked against another solver.
  EPIC-130 plans that check and names no oracle
  (`docs/epics/EPIC-130_Reference_Spot.md:133`, `:214`). A spot cannot be
  loaded from a file at all: `SolverConfig` has no serde
  (`src/analysis/gto/solver_config.rs:408`).
- **Shape:** a `Subgame` type that holds everything the file holds, even
  the parts pkcore's tree cannot build yet. Converting it to a
  `SolverConfig` either works or returns a typed "not supported" error. The
  oracle is a Make variable that points at a checkout. It is never
  vendored and its code is never copied.
- **Proves it:** on fixed river spots, pkcore's best response scores the
  oracle's strategy at the same exploitability the oracle reports, and the
  two solvers agree on the value of the game.
- **Status:** Built in `0.26.0`, except the Make targets and the example that
  runs the live check (items 0d, 4b, 4c). [As built](#as-built) lists where the
  code differs from the sketches. [Results](../EPIC-129_RESULTS.md).

---

## Context

**A spot lives only in code.** `SolverConfig` derives `Clone, Debug` and
nothing else (`src/analysis/gto/solver_config.rs:408`). `BetSizings`
(`:320`) and `CfrVariant` (`:52`) have no serde either. Only `BetSize` does
(`:118`). A result can be saved (`SolverResult::to_json_string`,
`src/analysis/gto/solver.rs:323`) but the question that produced it cannot.
The saved result holds node ids and action indexes with no tree and no
labels (`src/analysis/gto/solver.rs:207-221`), so it cannot be read without
the code that made it.

**Ranges have no weights.** The solver takes `Combos`, a set
(`src/analysis/gto/solver_config.rs:410-413`). Every hand pair starts with
reach `1.0` (`src/analysis/gto/solver.rs:844-850`). `WeightedCombos` exists
(`src/analysis/gto/weighted_combos.rs:59`) but it only post-processes
output; it does not feed the solver. A real river range is weighted, because
the earlier streets thinned it.

**The early stop is documented and not wired.**
`SolverConfig::target_exploitability` says "Stop early if exploitability
drops below this threshold (chips/100 hands)"
(`src/analysis/gto/solver_config.rs:425-426`). `Solver::solve` always runs
`max_iterations` (`src/analysis/gto/solver.rs:889-901`). The unit in the
comment is also wrong: the number is chips per hand, averaged over hand
pairs (`src/analysis/gto/solver.rs:210`). Logged at
`docs/TECHNICAL_DEBT.md:462`.

**No all-in option.** A bet bigger than the stack is capped to the stack,
and sizes that cap to the same amount merge
(`src/analysis/gto/game_tree.rs:969-986`). There is no way to ask for
"also offer all-in".

**No raises.** Facing a bet, a player may fold or call
(`src/analysis/gto/game_tree.rs:808-812`). `Action::Raise` is defined
(`src/analysis/gto/game_tree.rs:204`) and no builder emits it. EPIC-132
plans raises for the new engine in `pksolver`
(`docs/epics/EPIC-132_Trees.md:17-22`).

**The planned cross-check has no oracle.** EPIC-130 item 1b is "Oracle run;
root strategy / EV / equity / exploitability pinned", and item 1d is
"River sub-spot: pkcore solver vs oracle"
(`docs/epics/EPIC-130_Reference_Spot.md:133`, `:135`). Block decision 3
says only "an independent third-party solver"
(`docs/epics/EPIC-130_Reference_Spot.md:214`).

**A candidate oracle is on disk.** `noambrown/poker_solver` is an MIT
river solver with a documented JSON input (`ps:README.md:34-55`),
a C++ binary that reads it (`ps:cpp/src/subgame_config.cpp:379-386`), a flag
to stop at a target (`ps:cpp/src/main.cpp:51`), a strategy dump
(`ps:cpp/src/main.cpp:222-290`), and exploitability printed in chips and in
percent of pot (`ps:cpp/src/main.cpp:451-455`). It solves the river only.

### What this EPIC explicitly does NOT do

- It does **not** add raises to pkcore's tree. `Subgame` can hold a
  raise tree. `Subgame::to_solver_config` refuses it with a typed error.
  Raises are EPIC-132.
- It does **not** make pkcore's solver fast. Pair-by-pair traversal stays.
  That is EPIC-131.
- It does **not** vendor, fork, submodule or copy the oracle. Block
  decision 3 stands (`docs/epics/EPIC-130_Reference_Spot.md:214-220`).
- It does **not** cover the turn or the flop. This oracle is river only.
  EPIC-130's turn sub-spot still needs another oracle.
- It does **not** replace `spot-130.toml`
  (`docs/epics/EPIC-130_Reference_Spot.md:132`). That file is pksolver's.
  This one is the oracle's format.
- It does **not** run the oracle in CI. CI uses recorded fixtures.

---

## Status

| Component | Status |
|---|---|
| `Subgame`, `SubgamePlayer`, `SubgameSizes` and JSON in and out | **Complete** (`0.26.0`) |
| `Subgame::to_solver_config` with typed refusals | **Complete** (`0.26.0`) |
| `OracleProfile`: read the oracle's strategy dump | **Complete** (`0.26.0`) |
| `Solver::export_profile`: write pkcore's result in the same shape | **Complete** (`0.26.0`) |
| `Solver::score`: best response against a foreign profile | **Complete** (`0.26.0`) |
| Weighted ranges into the solver (`WeightedHands`) | **Complete** (`0.26.0`) |
| `target_exploitability` wired, with a check interval | **Complete** (`0.26.0`) |
| `SolverResult::exploitability_fraction` (percent of pot) | **Complete** (`0.26.0`) |
| Explicit all-in size in the river tree | **Complete** (`0.26.0`) |
| `make oracle-build`, `make oracle-river`, fixtures, results table | Fixtures and results done; the Make targets are planned |
| EPIC-130 items 1b and 1d pointed at this oracle (river only) | **Complete** (document edit, 2026-12-24) |

---

## Goals

- **A river spot is a file** that two different solvers can read.
- **pkcore can score a strategy it did not make.** This is the strongest
  check there is: it does not depend on both solvers finding the same
  equilibrium.
- **The reference solver takes weighted ranges**, so it can be a reference
  on real spots.
- **The early stop works**, and the number it uses has one unit.
- **The oracle stays an oracle.** Run it, read its numbers, never its code.

## Scope

**The subgame file.** One JSON object.

| Key | Type | Meaning |
|---|---|---|
| `board` | 5 strings | the river board, e.g. `"Ks"` |
| `pot` | integer | chips in the pot before any river action |
| `stack` | integer | chips each player has left behind |
| `bet_sizes` | numbers | pot fractions, e.g. `0.5`, `1.0` |
| `include_all_in` | boolean | also offer the whole stack |
| `max_raises` | integer | most bets and raises in the round; a bet counts as one |
| `oop_first_bets`, `ip_first_bets`, `oop_first_raises`, `ip_first_raises`, `oop_next_raises`, `ip_next_raises` | numbers, optional | per-player, per-situation size lists; each falls back to `bet_sizes` |
| `players` | 2 objects | player 0 acts first (out of position) |
| `players[i].hands` | strings | four characters each, e.g. `"AsKd"` |
| `players[i].weights` | numbers | one per hand, not negative |

**Reading.**

- A missing optional key takes the default the format documents.
- An unknown key is kept and written back unchanged, so a round trip does
  not lose data.
- A hand that touches the board is an error, not a silent drop.
- `hands` and `weights` of different lengths is an error.
- A negative or non-finite weight is an error. A range with total weight
  zero is an error.

**Converting to pkcore's solver.** `to_solver_config` succeeds only when
pkcore's tree can build the same game. Each reason to refuse is one named
case:

- `max_raises` greater than 1 (pkcore has no raises).
- Any of the six per-situation lists differs from `bet_sizes` (pkcore
  shares one list per street between both players,
  `src/analysis/gto/solver_config.rs:321-328`).
- A bet size that is not an exact fraction with a denominator of 1000 or
  less (pkcore's `BetSize` is a ratio of two `u32`,
  `src/analysis/gto/solver_config.rs:119-122`).
- A bet whose chip amount is not a whole number for this pot. The oracle
  rounds to the nearest chip. pkcore rounds down
  (`src/analysis/gto/solver_config.rs:267-272`). The two agree only when
  the division is exact, so the conversion insists on it.

**Player order.** `players[0]` is out of position and acts first. In
`SolverConfig` that is `hero_range`: the solver treats hero as the first
actor (`src/analysis/gto/solver.rs:691-703`), although the field comment
says the opposite (`src/analysis/gto/solver_config.rs:410-413`,
`docs/TECHNICAL_DEBT.md:462`). Item 1e fixes the comment.

**The strategy dump.** One JSON object with `players`, each with `hands`,
`weights` and `profile`. `profile` maps a history key to `actions` (labels)
and `strategy` (one row per hand, one probability per action).

- The history key is `"root"` or labels joined by `/`.
- Labels are `c` (check or call), `f` (fold), `b<chips>` (bet) and
  `r<chips>` (raise by that many chips on top of the call).

**Scoring.** `Solver::score(profile)` returns, for each player, the value of
a best response to the other player's part of `profile`, and the
exploitability: half the sum of the two gains, in chips per hand. It uses
the same best response as `compute_exploitability`
(`src/analysis/gto/solver.rs:1086-1089`). A hand or a node that is in the
tree and not in the profile is an error.

**Weighted ranges.** The reach of hand pair `(a, b)` at the root is
`weight(a) × weight(b)`. Every average over pairs is weighted the same way.
Weights of all `1.0` give today's numbers, bit for bit.

**The early stop.** With a target set, the solver measures exploitability
every `check_every` iterations and stops when it is at or below the target.
The target is in chips per hand. Without a target, nothing changes.

**All-in.** With `all_in` on, each open-bet node also offers a bet of the
whole remaining stack, unless a listed size already caps to it.

**The oracle.**

- It is found through a Make variable, `ORACLE_SRC`. The default is
  `../../noambrown/poker_solver`.
- `make oracle-build` checks that the checkout is at the pinned commit and
  builds it out of tree, under `target/oracle/`, with double precision.
- If `ORACLE_SRC` does not exist, the oracle targets say so and stop. No
  other target depends on them.
- The oracle's C++ loader reads `bet_sizes` only. It does not read the six
  per-situation lists (`ps:cpp/src/subgame_config.cpp:379-386`).
  Every fixture uses `bet_sizes` only.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A river spot as data | `Subgame` | ✅ done |
| One player's weighted range | `SubgamePlayer`, `WeightedHands` | ✅ done |
| Size lists per player and situation | `SubgameSizes` | 🟡 one list per street (`src/analysis/gto/solver_config.rs:321-328`); per-player lists planned in EPIC-132 |
| All-in as an option | `BetSizings::all_in` | ✅ done |
| Raise cap | `Subgame::max_raises` | ❌ absent in the tree (`src/analysis/gto/game_tree.rs:808-812`) |
| A solved strategy as data | `OracleProfile` | ✅ done |
| Score a foreign strategy | `Solver::score` | ✅ done |
| Stop at a target | `Solver::solve` | ✅ done |
| Exploitability in percent of pot | `SolverResult::exploitability_fraction` | ✅ done |
| An independent oracle | `make oracle-river` | ❌ absent; planned without a name in EPIC-130 (`:133`, `:214`) |

---

## Design

### `Subgame` (`src/analysis/gto/subgame.rs`, new, behind `json`)

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Subgame {
    pub board: Vec<Card>,                    // exactly five
    pub pot: u64,
    pub stack: u64,
    pub bet_sizes: Vec<f64>,
    pub include_all_in: bool,
    pub max_raises: u32,
    #[serde(flatten)]
    pub sizes: SubgameSizes,
    pub players: [SubgamePlayer; 2],
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,   // unknown keys, kept
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubgameSizes {
    pub oop_first_bets: Option<Vec<f64>>,
    pub ip_first_bets: Option<Vec<f64>>,
    pub oop_first_raises: Option<Vec<f64>>,
    pub ip_first_raises: Option<Vec<f64>>,
    pub oop_next_raises: Option<Vec<f64>>,
    pub ip_next_raises: Option<Vec<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubgamePlayer {
    pub hands: Vec<Two>,
    pub weights: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SubgameError {
    Json(String),
    Board(String),
    HandOnBoard { player: usize, hand: Two },
    LengthMismatch { player: usize, hands: usize, weights: usize },
    BadWeight { player: usize, index: usize },
    EmptyRange { player: usize },
    Unsupported(Unsupported),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unsupported {
    Raises,
    PerPlayerSizes,
    InexactBetSize,
    InexactChips,
}

impl Subgame {
    pub fn from_json_str(json: &str) -> Result<Self, SubgameError>;
    pub fn to_json_string(&self) -> Result<String, SubgameError>;
    pub fn validate(&self) -> Result<(), SubgameError>;

    /// The same game for pkcore's solver, or the reason it cannot build it.
    pub fn to_solver_config(&self) -> Result<(SolverConfig, WeightedHands, WeightedHands), SubgameError>;

    /// A subgame from a pkcore configuration, with weights of 1.0.
    pub fn from_solver_config(config: &SolverConfig) -> Result<Self, SubgameError>;
}
```

- **It holds more than pkcore can solve.** The type is the file. The
  conversion is where pkcore says what it cannot do. A file with raises
  parses, round-trips and can be handed to the oracle; pkcore's solver
  refuses it by name. When EPIC-132 lands, `pksolver` can take the same
  `Subgame` and refuse less. `pksolver` depends on pkcore
  (`docs/epics/EPIC-130_Reference_Spot.md:205-208`), so the type is in the
  right crate.
- **`f64` sizes in the file, `BetSize` in the solver.** The file format
  uses pot fractions as decimals. pkcore counts chips with rationals
  (`docs/epics/EPIC-130_Reference_Spot.md:231-234`, block decision 5). The
  conversion finds the smallest fraction that equals the decimal and
  refuses if there is none. No `f64` reaches a chip count.
- **`Unsupported` is an enum, not a string.** A caller can match on it. A
  test can assert the exact reason.
- **Behind `json`.** `serde_json` is optional (`Cargo.toml:168`). The pure
  twin rule holds: these functions take and return strings. File helpers,
  if wanted, go behind `persistence` like `SolverResult::save`.
- **`extra` keeps unknown keys.** The compared repo's GUI writes keys its
  own C++ loader ignores. A tool that drops them on a round trip would
  quietly change someone's file.
- **Serde for `Two` and `Card` as strings.** `"AsKd"` and `"Ks"`. If the
  existing serde forms differ, the module uses `#[serde(with = "…")]`
  helper modules, which is one of the allowed shapes for free functions.

### `WeightedHands` and the solver (`src/analysis/gto/solver.rs`)

```rust
/// One player's range for the solver: distinct hands, each with a weight.
#[derive(Clone, Debug, PartialEq)]
pub struct WeightedHands {
    hands: Vec<(Two, f64)>,   // sorted by hand, no duplicates
}

impl WeightedHands {
    pub fn new(hands: Vec<(Two, f64)>) -> Result<Self, SolverError>;
    pub fn uniform(range: &Combos, board: &[Card]) -> Self;
    pub fn weight(&self, hand: Two) -> f64;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

impl Solver {
    /// A river solver over weighted ranges. Errors on an empty range.
    pub fn new_weighted(
        config: SolverConfig,
        oop: WeightedHands,
        ip: WeightedHands,
    ) -> Result<Self, SolverError>;
}
```

- **A new constructor, not a new field.** `Solver::new` is infallible
  (`src/analysis/gto/solver.rs:691`) and "solves" an empty range to
  exploitability `0.0`, which is logged as a fail-open defect
  (`docs/TECHNICAL_DEBT.md:465`). The new entry point returns `Result`.
  `Solver::new` keeps its signature and calls the same code with uniform
  weights.
- **Per hand, not per hand class.** `WeightedCombos` stores a whole percent
  per class (`src/analysis/gto/weighted_combos.rs:59`). The file has a
  decimal per exact hand. EPIC-120's `HandRange` is the planned home for
  suit-specific ranges (`docs/epics/EPIC-120_Suit_Specific_Ranges.md:25`).
  When it lands, `WeightedHands` gains a `From<&HandRange>` and nothing
  else changes.
- **Where the weight goes.** The root call passes `1.0, 1.0` today
  (`src/analysis/gto/solver.rs:844-850`). It becomes the two weights. The
  best response and the average value weight pairs the same way. A test
  pins that uniform weights give the same bits as before.

### The early stop and the unit

```rust
impl SolverConfig {
    /// How often `solve` measures exploitability when a target is set.
    pub fn with_check_every(mut self, iterations: usize) -> Self;
}

impl SolverResult {
    /// Exploitability as a fraction of `pot`: `exploitability / pot`.
    pub fn exploitability_fraction(&self, pot: u64) -> f64;
}
```

- `solve` reads `target_exploitability`. A target of `0.0` or less means
  "no target".
- **The default target is `0.1`, not zero**
  (`src/analysis/gto/solver_config.rs:464`). So once the field is read, a
  default `solve()` may stop before `max_iterations`. That is what the
  field's comment has always said, but it is a change in what callers get:
  `SolverResult::iterations` can be smaller, and the strategy is the one
  at the stop. Item 3c lists every caller and decides, for each, whether
  it wants the early stop or `with_target_exploitability(0.0)`.
- The check is on a schedule because one best response costs about as much
  as one iteration.
- The field comment at `src/analysis/gto/solver_config.rs:425` changes from
  "chips/100 hands" to "chips per hand".
- `SolverCache` hashes the target into its key
  (`src/analysis/gto/solver_cache.rs:381`). A cached entry for a run that
  stopped early must not be served for a run with a different target; the
  key already separates them. `check_every` joins the key.

### All-in

```rust
pub struct BetSizings {
    pub flop: Vec<BetSize>,
    pub turn: Vec<BetSize>,
    pub river: Vec<BetSize>,
    pub all_in: bool,          // new; default false
}
```

`capped_bets` (`src/analysis/gto/game_tree.rs:972`) appends the remaining
stack when `all_in` is on and no listed size already caps to it. The
action needs a label; item 3e decides between a new `Action::AllIn` and a
`Bet` with the exact ratio. A new public field on `BetSizings` is a
breaking change for anyone who builds the struct by name. `BetSizings::new`
and `uniform` (`src/analysis/gto/solver_config.rs:347`, `:363`) keep their
signatures and set `false`.

### `OracleProfile`, export and score (`src/analysis/gto/oracle.rs`, new, behind `json`)

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OracleProfile {
    pub players: [OraclePlayer; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OraclePlayer {
    pub hands: Vec<Two>,
    pub weights: Vec<f64>,
    pub profile: BTreeMap<String, OracleNode>,   // history key → node
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OracleNode {
    pub actions: Vec<String>,        // "c", "f", "b500", "r1500"
    pub strategy: Vec<Vec<f64>>,     // [hand][action]
}

/// How two solutions of one spot compare.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agreement {
    pub value_ours: f64,
    pub value_theirs: f64,
    pub exploitability_ours: f64,            // our strategy, our best response
    pub exploitability_theirs_by_us: f64,    // their strategy, our best response
    pub exploitability_theirs_reported: f64, // what the oracle printed
    pub max_strategy_difference: f64,        // information only
}

impl OracleProfile {
    pub fn from_json_str(json: &str) -> Result<Self, SubgameError>;
    pub fn to_json_string(&self) -> Result<String, SubgameError>;
}

impl Solver {
    /// This solver's average strategy, keyed by history, with labels.
    pub fn export_profile(&self) -> Result<OracleProfile, SolverError>;

    /// A foreign profile, mapped onto this solver's tree.
    pub fn import_profile(&self, profile: &OracleProfile) -> Result<StrategyProfile, SolverError>;

    /// Best-response values and exploitability of any profile on this tree.
    pub fn score(&self, profile: &StrategyProfile) -> Result<Score, SolverError>;
}
```

- **Score, do not diff.** A poker spot can have many equilibria. Two
  correct solvers may disagree on a strategy and both be right. What they
  cannot disagree on is the value of the game, and how exploitable a given
  strategy is. So the check that matters is
  `exploitability_theirs_by_us ≈ exploitability_theirs_reported`: pkcore's
  best response and the oracle's best response, on the same strategy,
  must return the same number. `max_strategy_difference` is reported and
  never asserted. EPIC-130 item 1d asks for it
  (`docs/epics/EPIC-130_Reference_Spot.md:135`); this EPIC supplies it with
  that warning attached.
- **History keys, not node ids.** A key like `c/b500` means the same thing
  in both solvers. A `NodeId` means something only inside one tree
  (`src/analysis/gto/solver.rs:207-221`). `import_profile` walks pkcore's
  tree by label and returns an error if a key has no node, or a node has no
  key.
- **`score` makes the private best response public** in one narrow form.
  `best_response_values` stays private (`src/analysis/gto/solver.rs:1388`).

### The oracle targets (`Makefile`)

```make
ORACLE_SRC    ?= ../../noambrown/poker_solver
ORACLE_COMMIT ?= 6a10442
ORACLE_BIN    := target/oracle/river_solver_optimized

oracle-build:   ## Build the river oracle out of tree (needs cmake and a C++17 compiler)
oracle-river:   ## Solve each fixture with the oracle and with pkcore; print the table
oracle-record:  ## Re-record tests/fixtures/oracle/*.dump.json from the oracle
```

- `oracle-build` runs `cmake -S $(ORACLE_SRC)/cpp -B target/oracle
  -DCFR_USE_DOUBLE=ON` and builds. It first compares
  `git -C $(ORACLE_SRC) rev-parse --short HEAD` with `ORACLE_COMMIT` and
  stops on a mismatch. Double precision is that repo's own option
  (`ps:cpp/CMakeLists.txt:12`).
- `oracle-river` runs `examples/oracle_river.rs`, which shells out to
  `ORACLE_BIN --config <fixture> --target-exp <x> --dump-strategy <tmp>`,
  solves the same fixture with pkcore, and prints one row of `Agreement`
  per fixture.
- Nothing from the oracle's source tree is copied into pkcore. The
  fixtures hold spots written here and numbers the oracle printed.
- `make ayce` does not call these targets. A machine without the checkout
  or without `cmake` loses nothing.

---

## Work Items

### Phase 0 — The oracle on this machine

- [x] **0a.** Build the oracle by hand, out of tree, in double precision.
  Record the compiler, the commit and the build command in
  `docs/EPIC-129_RESULTS.md`.
- [x] **0b.** Write one small spot by hand: a dry board, 12 hands per
  player, pot 1000, stack 1000, `bet_sizes` `[0.5, 1.0]`,
  `include_all_in: false`, `max_raises: 1`. Run the oracle to a target of
  0.1% of pot with `--dump-strategy`. Confirm by eye that the dump has the
  shape in [Scope](#scope). If it differs, fix [Scope](#scope) first.
- [x] **0c.** Confirm the three format facts this EPIC depends on, by
  running, not by reading: a bet counts toward `max_raises`; `stack` is
  chips behind; the C++ binary ignores the six per-situation lists.
  Record each result. Stop and re-plan if one is false.
- [ ] **0d.** Add `ORACLE_SRC`, `ORACLE_COMMIT` and `oracle-build` to the
  `Makefile`, with `##` help text. Add `target/oracle/` to nothing: it is
  already under `target/`.

### Phase 1 — The subgame file

- [x] **1a.** `Subgame`, `SubgameSizes`, `SubgamePlayer`, `SubgameError`,
  `Unsupported` in `src/analysis/gto/subgame.rs`, behind `json`. Tests in
  `analysis__gto__subgame_tests`: the 0b fixture parses; a round trip is
  equal; an unknown key survives a round trip.
- [x] **1b.** `Subgame::validate`. One test per error case in
  [Scope](#scope), "Reading".
- [x] **1c.** `Subgame::to_solver_config`. One test per `Unsupported` case,
  and one success test whose `SolverConfig` has the expected pot, stack,
  board and sizes.
- [x] **1d.** `Subgame::from_solver_config`. Test: config → subgame →
  config is equal for the polarised-river spot already in the test suite
  (`src/analysis/gto/solver.rs:2091-2150`).
- [x] **1e.** Fix the swapped `hero_range` / `villain_range` field comments
  (`src/analysis/gto/solver_config.rs:410-413`). Tick that part of
  `docs/TECHNICAL_DEBT.md:462`.

### Phase 2 — Profiles in and out, and scoring

- [x] **2a.** `OracleProfile`, `OraclePlayer`, `OracleNode`. Test: the 0b
  dump parses and round-trips.
- [x] **2b.** `Solver::export_profile`. Test: every row sums to 1; the keys
  of a check/bet/call/fold tree are exactly the expected set.
- [x] **2c.** `Solver::import_profile`. Tests: export then import is the
  same `StrategyProfile`; a missing key is an error; an extra key is an
  error; a label that does not match the tree is an error.
- [x] **2d.** `Score` and `Solver::score`. Test:
  `score_matches_compute_exploitability` on the solver's own equilibrium;
  `analytic_equilibrium_scores_zero` on the polarised river
  (`src/analysis/gto/solver.rs:2153`).

### Phase 3 — The solver catches up

- [x] **3a.** `WeightedHands` and `Solver::new_weighted`. Tests:
  `uniform_weights_give_the_same_bits_as_before`;
  `an_empty_range_is_an_error`; `a_zero_weight_hand_never_acts`;
  `doubling_every_weight_changes_nothing`.
- [x] **3b.** A weighted analytic test. Take the polarised river and give
  the bluffing hand half weight. Work the equilibrium by hand. Assert it.
- [x] **3c.** Wire `target_exploitability` and add `with_check_every`.
  First list every caller of `Solver::solve` in `src/`, `examples/`,
  `tests/` and the downstream repos that `/audit-release` covers. The
  default target is `0.1` (`src/analysis/gto/solver_config.rs:464`), so
  each of them may now stop early. Tests that assert
  `result.iterations == max` (for example the doc test at
  `src/analysis/gto/solver.rs:886-887`) set the target to `0.0`. Tests:
  `solve_stops_at_the_target`; `solve_without_a_target_runs_to_the_cap`;
  `a_default_solve_may_stop_early`. Fix the unit comment. Tick the rest of
  `docs/TECHNICAL_DEBT.md:462`.
  *Done 2026-12-24.* The default interval is 25 iterations, and an interval
  of `0` acts as `1`. Callers: tests that name an iteration count above 25 set
  the target to `0.0`. The doc tests run 25 iterations or fewer, so they did not
  change. `examples/gto_solver.rs` uses a target of 1 chip, which is 0.5% of
  its pot. `examples/two_tables.rs` keeps the default. Downstream, only
  `pkcore.py` calls `solve`. It gets the early stop when it moves to `0.26.0`.
- [x] **3d.** `SolverResult::exploitability_fraction`. Unit and doc test.
- [x] **3e.** `BetSizings::all_in` and the tree change. Tests:
  `all_in_is_offered_once`; `all_in_off_is_todays_tree` (node count
  equal). `Subgame::to_solver_config` now maps `include_all_in`.
- [x] **3f.** `SolverCache`: add `check_every` and `all_in` to the key and
  bump `FORMAT_VERSION` (`src/analysis/gto/solver_cache.rs`). Test that the
  two new knobs change the key.

### Phase 4 — The cross-check

- [x] **4a.** Five fixtures under `tests/fixtures/oracle/`, each a
  `*.subgame.json` written here: (1) the 0b spot; (2) the polarised river
  as a file; (3) a wet board, 40 hands each, uniform; (4) the same with
  weights from 0.1 to 1.0; (5) the same with `include_all_in: true`.
- [ ] **4b.** `examples/oracle_river.rs` and `make oracle-river`. It
  prints the `Agreement` table.
- [ ] **4c.** *(The recordings are committed; the Make target is not built.)* `make oracle-record` writes `*.dump.json` and
  `*.oracle.json` (the exploitability and value the oracle printed) beside
  each fixture. Commit them with the oracle commit and date in a
  `README.md` in that folder.
- [x] **4d.** Integration test `tests/oracle_river.rs`, gated on `json`.
  It needs no oracle binary: it reads the recorded dumps. For each
  fixture: `import_profile` succeeds; `score` of the oracle's strategy is
  within `1e-6 × pot` of the oracle's reported exploitability; pkcore's own
  solve reaches 0.5% of pot; the two game values differ by less than 0.5%
  of pot.
- [x] **4e.** Write `docs/EPIC-129_RESULTS.md`: the table, the tolerances
  reached, and every disagreement with its cause.
- [x] **4f.** *(Not needed: 4d passes at the planned tolerance.)* If 4d fails on best-response agreement, do not loosen the
  tolerance. One of the two best responses is wrong. Find which with the
  polarised river, where the answer is known. Open a `DEFECT_NNN` if it is
  pkcore's.

### Phase 5 — Records and EPIC-130

- [x] **5a.** Add a note to EPIC-130: items 1b and 1d may use this oracle
  for the river sub-spot; the turn sub-spot still needs another. Do not
  edit EPIC-130's Status rows. *Done 2026-12-24, as a document edit:*
  EPIC-130 Scope 2, items 1b and 1d, Block Decision 3 and Block
  dependencies now name this oracle, for the bet / fold / call form of
  the river sub-spot. EPIC-131, EPIC-132 and EPIC-137 point here too.
- [x] **5b.** Add the two modules to `.okf/modules/analysis.md`, and a
  pitfall entry for "equilibria are not unique: score, do not diff". Run
  `/okf:validate .okf --strict`.
- [ ] **5c.** Bump the version. `BetSizings::all_in` is a new public field
  on a struct with public fields: that is a breaking change, so this is a
  minor bump while pkcore is `0.x`, with a `Changed` entry in
  `CHANGELOG.md` that says so. Run `/audit-release` for the consumers that
  build `BetSizings` by name.
- [ ] **5d.** Flip this document's Status rows and the ROADMAP row.

---

## As built

1. **The oracle does not print the value of the game.** `value_theirs` is the
   value of the oracle's strategy, by pkcore's count. So the check on game values
   does not use a number from the oracle. The check on exploitability does.
2. **Actions are matched by name.** The oracle lists call before fold.
3. **All-in is a new case, `Action::AllIn`.** A `Bet` with an exact ratio does
   not fit in two `u32` for every stack.
4. **`Subgame` has its own text form for cards.** `Card`'s serde writes suit
   symbols, and `Two`'s serde turns text it cannot read into a blank hand.
5. **`SubgameError` has one more case, `DuplicateHand`.**
6. **`Agreement` comes from `Solver::agreement`.** `Score` also has the value of
   the game.
7. **`SolverCache` must not store a weighted solve.** Its key is a
   `SolverConfig`, which does not have the weights. The docs of `new_weighted`
   say so.
8. **The defaults of `Subgame`** (`bet_sizes`, `include_all_in`, `max_raises`)
   are the ones the oracle uses. This was checked by leaving each one out. The
   oracle also has defaults for the board, pot, stack and players. pkcore wants
   those in the file.

---

## Test Plan

- `subgame_round_trips`, `subgame_keeps_unknown_keys` — the file is not
  changed by reading it.
- `a_hand_on_the_board_is_an_error`, `mismatched_lengths_are_an_error`,
  `a_negative_weight_is_an_error`, `an_empty_range_is_an_error` — no
  silent drops.
- `raises_are_refused_by_name`, `per_player_sizes_are_refused_by_name`,
  `an_inexact_size_is_refused_by_name`, `inexact_chips_are_refused_by_name`
  — every refusal has its own case.
- `config_to_subgame_and_back_is_equal` — the two forms agree.
- `export_then_import_is_identity`, `a_missing_key_is_an_error`,
  `an_extra_key_is_an_error` — history keys map one to one.
- `score_matches_compute_exploitability`,
  `analytic_equilibrium_scores_zero` — scoring is the same best response.
- `uniform_weights_give_the_same_bits_as_before`,
  `a_zero_weight_hand_never_acts`, `doubling_every_weight_changes_nothing`,
  and the half-weight analytic test — weights are right.
- `solve_stops_at_the_target`, `solve_without_a_target_runs_to_the_cap` —
  the early stop.
- `all_in_is_offered_once`, `all_in_off_is_todays_tree` — the tree change
  is additive.
- `tests/oracle_river.rs` — pkcore's best response agrees with the
  oracle's on the oracle's own strategies.

Every public function also gets a doc test, as `CLAUDE.md` requires.

## Key Files

| File | Role |
|---|---|
| `src/analysis/gto/subgame.rs` | `Subgame` and its errors (new, `json`) |
| `src/analysis/gto/oracle.rs` | `OracleProfile`, `Agreement` (new, `json`) |
| `src/analysis/gto/solver.rs` | `WeightedHands`, `new_weighted`, `export_profile`, `import_profile`, `score`, early stop (edit) |
| `src/analysis/gto/solver_config.rs` | `with_check_every`, `BetSizings::all_in`, comment fixes (edit) |
| `src/analysis/gto/game_tree.rs` | all-in in `capped_bets` (edit) |
| `src/analysis/gto/solver_cache.rs` | key and format version (edit) |
| `examples/oracle_river.rs` | the cross-check runner (new) |
| `tests/oracle_river.rs` | the recorded cross-check (new) |
| `tests/fixtures/oracle/` | five spots, five dumps, a README (new) |
| `Makefile` | `oracle-build`, `oracle-river`, `oracle-record` (edit) |
| `docs/EPIC-129_RESULTS.md` | the results table (new) |

## Reuse (do NOT recreate)

- `src/analysis/gto/solver.rs:1086-1089` and the private best response
  behind it — `score` calls it. Do not write a second best response.
- `src/analysis/gto/solver.rs:2091-2150` — the polarised river with a
  hand-worked equilibrium. It is the arbiter when two solvers disagree.
- `src/analysis/gto/solver.rs:1131-1175` — hand-pair building and the
  board and blocker filters. `new_weighted` goes through them.
- `src/analysis/gto/solver_config.rs:119-290` — `BetSize`. The file's
  decimals convert to it; they do not replace it.
- `src/analysis/gto/solver.rs:323`, `:358` — the pure JSON twins on
  `SolverResult`. The new types follow the same pattern and the same
  `json` gate.
- `src/analysis/gto/solver_cache.rs` — the `PKSC` header and
  `FORMAT_VERSION`. Bump it; do not add a second versioning scheme.

## Compatibility

- **Preserves** `Solver::new`, `Solver::new_turn`, `Solver::iterate`,
  `SolverResult`'s fields, and every number from a solve that runs to its
  iteration cap.
- **Adds** two modules behind `json`, one constructor, three solver
  methods, two config builders, one result method, three Make targets, one
  example, one integration test.
- **Changes** `solve` when a positive target is set: it may stop early.
  The default target is `0.1` chips
  (`src/analysis/gto/solver_config.rs:464`), so this reaches every caller
  that did not set one. That is what the field's documentation already
  says, and it is still a behaviour change. It goes in `CHANGELOG.md`
  under `Changed`, and the release audit checks every downstream caller
  of `Solver::solve`.
- **Breaks** struct-literal construction of `BetSizings` (one new public
  field). `BetSizings::new` and `uniform` do not change.
- **Cache:** every `SolverCache` entry is orphaned once, by the format
  version bump. A miss and a re-solve, not a wrong answer.
- No new dependency. The oracle is not a dependency.

## Dependencies

- **Blocks:** nothing. It supplies EPIC-130 items 1b and 1d with a named
  river oracle, and EPIC-131 with a `Subgame` type and recorded fixtures.
- **Built on:** EPIC-15 (the solver), EPIC-15a (the cache), EPIC-16 (the
  variants).
- **Related:** EPIC-130 (block decisions 2, 3 and 5), EPIC-131 (weighted
  reach is its item 3, `docs/epics/EPIC-131_Vectorised_Engine.md:109`),
  EPIC-132 (raises and per-player sizes; it should read `SubgameSizes`
  before it fixes its own grammar, because the oracle splits raise sizes
  into "first raise" and "later raises" and EPIC-132 does not),
  EPIC-120 (`HandRange`), EPIC-128 (the same oracle idea on toy games),
  EPIC-37 (`SolveJob` wraps `iterate`; the early stop must not break it).

## Verification

```bash
make lint
cargo test --features full --lib -- analysis::gto::subgame
cargo test --features full --lib -- analysis::gto::oracle
cargo test --features full --lib -- analysis::gto::solver
cargo test --features full --lib -- analysis::gto::game_tree
cargo test --features full --lib -- analysis::gto::solver_cache
cargo test --features full --doc -- analysis::gto
cargo test --features full --test oracle_river
make check-purity

# With the oracle checkout present
make oracle-build
make oracle-river
```

Exit criteria:

1. A river spot round-trips through `Subgame` JSON without change, and the
   oracle binary accepts the file pkcore wrote.
2. On all five fixtures, pkcore's best response scores the oracle's
   strategy within `1e-6 × pot` of the oracle's own number.
3. On all five fixtures, the two solvers' game values differ by less than
   0.5% of pot.
4. `Solver::solve` stops early when a target is set, and
   `docs/TECHNICAL_DEBT.md:462` has no open part left.
5. With uniform weights, `all_in` off and the target set to `0.0`, every
   existing solver test passes unchanged, bit for bit.
6. `make lint` and `make check-purity` are green. Nothing from the oracle's
   source tree is in the repo.

---

## Risks

1. **The format facts are from reading.** Phase 0 runs the oracle before
   any Rust is written. Item 0c is a stop rule.
2. **The oracle is two commits old and has no tests of its own.** It is an
   independent implementation, not a proven one. A disagreement means "one
   of us is wrong", and the polarised river decides which.
3. **Chip rounding.** The oracle rounds to nearest, pkcore rounds down.
   The conversion refuses spots where they differ. Fixtures use pots where
   every size divides.
4. **`-ffast-math` in the oracle's build** (`ps:cpp/CMakeLists.txt:32`).
   Its sums may differ in the last digits. The tolerance is `1e-6 × pot`,
   not bits.
5. **Reading the oracle's code.** Block decision 3 says its code is never
   read for implementation. The gap analysis read it to describe what it
   does. Whoever builds EPIC-131 should work from that EPIC and the
   papers, and treat the analysis document as a description of behaviour.
6. **The pinned commit moves.** `ORACLE_COMMIT` is a variable. A new pin
   means re-recording fixtures in one commit, with the reason.
7. **A breaking field on `BetSizings`.** If that is unwanted in this
   release, 3e can ship as `BetSizings::with_all_in` on a private field
   after making the struct's fields private in the next breaking release.

## References

- `noambrown/poker_solver` @ `6a10442` (MIT), `ps:README.md:34-55`: the
  subgame JSON format. Used as an oracle. Not a source for code.
- Brown, N., & Sandholm, T. (2019). *Solving Imperfect-Information Games via
  Discounted Regret Minimization.* AAAI.
- Johanson, M., et al. (2011). *Accelerating Best Response Calculation in
  Large Extensive Games.* IJCAI.
- [`DEFECT_031`](../defects/DEFECT_031_clairvoyant_exploitability.md): the
  last time pkcore's best response was wrong. It is why this check exists.
- [`ANALYSIS_Noam_Brown_Poker_Solver.md`](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md).
