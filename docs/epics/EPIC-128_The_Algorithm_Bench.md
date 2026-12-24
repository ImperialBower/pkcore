# EPIC-128: The Algorithm Bench (BENCH)

> **Provenance.** Drafted 2026-12-24 against pkcore `main` @ `682f4ddf`
> (`0.25.4`, `Cargo.toml:4`). It comes from the gap analysis in
> [`ANALYSIS_Noam_Brown_Poker_Solver.md`](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md),
> which compared pkcore with `noambrown/poker_solver` @ `6a10442`. Every
> algorithm here is taken from its paper, listed under
> [References](#references). The compared repo is used for numbers only.
> `ps:` marks a path inside that repo. No Rust in this document has been
> compiled. Every Rust block is a sketch.

## Summary

- **Builds:** the family of equilibrium-finding algorithms, written once
  over EPIC-127's `ExtensiveGame` trait: CFR, CFR+, Linear CFR and DCFR
  with simultaneous or alternating updates; external-sampling Monte Carlo
  CFR; and Fictitious Play. Plus a small harness that prints how fast each
  one converges.
- **Why:** pkcore has two CFR implementations and neither is the textbook
  one. `KuhnCfr` is vanilla only and works on Kuhn only
  (`src/games/kuhn.rs:827`). The hold'em `Solver` updates regrets hand pair
  by hand pair inside one iteration (`src/analysis/gto/solver.rs:831-856`),
  which `docs/TECHNICAL_DEBT.md:460` records as "not textbook CFR". There
  is no sampling algorithm and no Fictitious Play anywhere.
- **Shape:** a `tabular` module behind an opt-in feature. One table of
  regrets and strategy sums per information set. Each algorithm is one
  type that implements one small trait, so the harness can run any of
  them on any game.
- **Proves it:** a convergence table for Kuhn and for Leduc, one row per
  algorithm, checked against the same table measured from the compared
  repo. Each row has a test that fails if the algorithm stops converging.
- **Status:** Complete in `0.26.0`. [As built](#as-built) lists where the code
  differs from the sketches, and one known miss.

---

## Context

**What pkcore has.**

- `KuhnCfr` (`src/games/kuhn.rs:827`): vanilla CFR, Kuhn only. `train`
  loops over the six deals and updates the tables as it goes
  (`src/games/kuhn.rs:878-880`).
- `CfrVariant { Vanilla, CfrPlus, Discounted { alpha, beta, gamma } }`
  (`src/analysis/gto/solver_config.rs:53-78`), used by the hold'em `Solver`.
  The default is DCFR with `1.5 / 0 / 2`
  (`src/analysis/gto/solver_config.rs:80-90`).
- The hold'em `Solver` walks the tree once per `(oop_hand, ip_hand)` pair
  and changes regrets in place between pairs
  (`src/analysis/gto/solver.rs:831-856`, `:1209-1220`). Later pairs in an
  iteration see regrets that earlier pairs changed. One traversal updates
  both players.
- EPIC-16 put alternating updates and all sampling out of scope
  (`docs/epics/EPIC-16_DCFR.md:282-290`).

**What pkcore does not have.**

- **Linear CFR** as a named choice.
- **Alternating updates**, the scheme CFR+ was published with.
- **Any sampling CFR.** `kuhn.rs` says "no Monte Carlo sampling needed"
  (`src/games/kuhn.rs:806-807`). True for Kuhn. Not true for anything big.
- **Fictitious Play.** A search for `fictitious` in `src/` finds nothing.
- **A way to compare algorithms.** Two tests claim a variant "converges
  faster than vanilla", and both use a board where every hand ties
  (`src/analysis/gto/solver.rs:1802-1865`, `docs/TECHNICAL_DEBT.md:459`).

**What the compared repo shows.** It runs CFR, CFR+, DCFR, external-sampling
MCCFR and Fictitious Play on Kuhn and Leduc and prints exploitability at
fixed iteration counts (`ps:python/src/cli/run_exploitability.py:19`,
`:101-123`). The numbers measured from it on 2026-12-24 are in the
analysis document, section "Reference numbers". On Kuhn, CFR+ with
alternating updates reaches `0.000052` at 1,600 iterations. Vanilla CFR
reaches `0.005387`. That is a factor of one hundred, and pkcore cannot
show it today.

**Why this is in pkcore and not in `pksolver`.** EPIC-130 block decision 1
keeps the fast hold'em engine out of pkcore
(`docs/epics/EPIC-130_Reference_Spot.md:201-208`). This EPIC is not that
engine. It is a few hundred lines of plain tabular code for toy games,
behind an opt-in feature, where Kuhn already lives. Its job is to be
correct and easy to read. EPIC-131 can then test its fast engine against
it on Kuhn and Leduc (`docs/epics/EPIC-131_Vectorised_Engine.md:176-177`).

### What this EPIC explicitly does NOT do

- It does **not** change the hold'em `Solver` or its update order. That is
  logged debt (`docs/TECHNICAL_DEBT.md:460`) and EPIC-131's ground.
- It does **not** solve hold'em. A table keyed by information set does not
  fit a thousand hands per node.
- It does **not** remove or change `KuhnCfr`. It stays as the worked
  example the Kuhn tutorial material points at.
- It adds **no** outcome sampling, no chance sampling, no CFR-BR, no deep
  methods, no abstraction.
- It does **not** promise the same numbers as the compared repo. See
  [Scope](#scope), "Comparing with the oracle".

---

## Status

| Component | Status |
|---|---|
| `tabular` feature and module (`src/analysis/tabular/`) | Complete (`0.26.0`) |
| `InfoTable` (regrets and strategy sums per information set) | Complete (`0.26.0`) |
| `TabularSolver` trait | Complete (`0.26.0`) |
| `Cfr`: Vanilla, CFR+, DCFR, simultaneous and alternating | Complete (`0.26.0`) |
| `CfrVariant::linear()` (Linear CFR as DCFR `1 / 1 / 1`) | Complete (`0.26.0`) |
| `ExternalSampling` (seeded Monte Carlo CFR) | Complete (`0.26.0`) |
| `FictitiousPlay` (plain, linear, optimistic) | Complete (`0.26.0`) |
| `Convergence` harness and `examples/toy_bench.rs` | Complete (`0.26.0`) |
| Oracle fixture `tests/fixtures/oracle/toy_convergence.json` | Complete (`0.26.0`) |
| Convergence tests, Kuhn and Leduc | Complete (`0.26.0`); one known miss, see [As built](#as-built) |

---

## Goals

- **Textbook CFR**, where every regret update in an iteration uses the
  strategy from the start of that iteration.
- **Every variant in one place**, chosen by data, so a comparison is one
  loop.
- **A sampling algorithm** with a seed, so a run can be repeated bit for
  bit.
- **Fictitious Play**, as the simplest algorithm that is not regret
  matching. It is the baseline the others are measured against.
- **A convergence table** that a person can read and a test can check.
- **No cost to anyone who does not ask for it.** The lean build does not
  compile this module.

## Scope

The rules each algorithm must obey. `t` counts iterations from 1.

**Regret matching.** At an information set, play each action in proportion
to its positive accumulated regret. If no regret is positive, play
uniformly.

**Vanilla CFR.** For the player to act, `regret[a] += reach_of_others ×
(value[a] − node_value)`. `strategy_sum[a] += own_reach × strategy[a]`.
The average strategy is `strategy_sum` normalised.

**The freeze rule.** One information set is reached from many deals. All of
them must see the same strategy in one iteration. So regret changes are
collected during the traversal and applied when it ends. The CFR+ floor
(below) is also applied once, at the end. This is the rule the hold'em
`Solver` and `KuhnCfr` do not follow today.

**CFR+.** After each iteration, regret below zero is set to zero. Iteration
`t`'s strategy is added to the sum with weight `t`.

**DCFR.** After each iteration, positive regret is multiplied by
`t^α / (t^α + 1)`, negative regret by `t^β / (t^β + 1)`, and the strategy
sum by `(t / (t + 1))^γ`. These are the formulas `CfrVariant::Discounted`
already documents (`src/analysis/gto/solver_config.rs:61-67`).

**Linear CFR.** Iteration `t` counts `t` times, for regret and for the
average. It is DCFR with `α = β = γ = 1`. `CfrVariant::linear()` returns
that value. A test proves the two forms give the same strategy.

**Update order.**

- *Simultaneous:* one iteration walks the tree once and updates both
  players.
- *Alternating:* one iteration walks the tree twice. The first walk updates
  only player 0. The second walk updates only player 1 and already sees
  player 0's new strategy.

**External-sampling MCCFR.** One iteration does one walk per player. In the
walk for player `i`: chance picks one outcome at random, the other player
picks one action at random from their current strategy, and player `i`
tries every action. Regret is `value[a] − node_value` with no reach factor;
the sampling supplies it. The average strategy must be an unbiased estimate
of the reach-weighted average. The random numbers come from one seed. The
same seed gives the same result.

**Fictitious Play.** Each iteration, each player computes a best response
to the other player's average strategy and mixes it into their own average.
The mixing is done in the extensive-form way (Heinrich et al. 2015): at each
information set the new average weights the old average and the best
response by the probability that each one reaches that set. A plain
per-set average of probabilities is not the same thing and is not used.

- *Linear:* iteration `t`'s response counts `t` times.
- *Optimistic:* the response is computed against an average in which the
  opponent's latest response is counted one extra time.
- *Alternating:* player 1 responds to an average that already holds player
  0's response from the same iteration.

**Exploitability.** Always `NashGap::exploitability` from EPIC-127: half the
sum of the two best-response gains. This is the convention of the hold'em
solver (`src/analysis/gto/solver.rs:1086-1089`) and of the compared repo.

**Comparing with the oracle.** The oracle table is a guide, not a
byte-level target.

- The compared repo's vanilla CFR changes regrets inside a traversal. This
  EPIC's freeze rule does not. The two give different numbers at the same
  iteration count.
- Its Fictitious Play averages probabilities per set without reach weights.
  This EPIC does not. On Leduc that row rises between 800 and 1,600
  iterations (`0.030929` to `0.043996`), so it is a weak bound there.
- Its MCCFR uses a different random generator.
- So the tests assert bounds: at 1,600 iterations each pkcore row must be at
  or below twice the oracle's row for the same algorithm and game. Item 5c
  records where pkcore is worse than the oracle and why.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| Regret matching | `InfoTable::current_strategy` | ✅ done |
| Vanilla CFR | `Cfr` with `CfrVariant::Vanilla` | ✅ done |
| CFR+ | `Cfr` with `CfrVariant::CfrPlus` | ✅ done |
| DCFR | `Cfr` with `CfrVariant::Discounted` | ✅ done |
| Linear CFR | `CfrVariant::linear()` | ✅ done |
| Alternating updates | `UpdateOrder::Alternating` | ✅ done |
| External-sampling MCCFR | `ExternalSampling` | ✅ done |
| Fictitious Play | `FictitiousPlay` | ✅ done |
| Convergence curve | `Convergence`, `ConvergencePoint` | ✅ done |
| Stop at a target | `Convergence::until` | ✅ done |

---

## Design

### Feature and layout

```toml
# Cargo.toml
## Tabular equilibrium solvers for toy games (EPIC-128): CFR, CFR+, Linear
## CFR, DCFR, external-sampling MCCFR and Fictitious Play over
## `games::extensive::ExtensiveGame`. Pure compute. Opt-in.
tabular = []
```

`tabular` joins `full`. It is not in `default`. The module is
`src/analysis/tabular/` with one file per Thing: `info_table.rs`, `cfr.rs`,
`external_sampling.rs`, `fictitious_play.rs`, `convergence.rs`.

Why a feature when Kuhn has none: Kuhn is rules. This is a set of solvers
that most pkcore users will never call. `make check-purity` is the gate
that the default tree stays lean.

### `InfoTable` (`src/analysis/tabular/info_table.rs`)

```rust
/// Accumulated regret and strategy sum for one information set.
#[derive(Clone, Debug)]
pub struct InfoNode {
    regret: Vec<f64>,
    strategy_sum: Vec<f64>,
}

/// One `InfoNode` per information set, in a fixed order.
#[derive(Clone, Debug)]
pub struct InfoTable<I: Ord> {
    nodes: BTreeMap<I, InfoNode>,
}

impl<I: Ord + Clone> InfoTable<I> {
    pub fn new() -> Self;
    pub fn current_strategy(&self, info_set: &I, actions: usize) -> Vec<f64>;
    pub fn average_profile(&self) -> TabularProfile<I>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

`BTreeMap`, not `HashMap`: the order is fixed, so results are the same on
every run. The hold'em solver's nested `HashMap`s
(`src/analysis/gto/regret.rs:97`) are why it needed a determinism fix in
`0.20.9`.

### `TabularSolver` (`src/analysis/tabular/mod.rs`)

```rust
/// Anything that improves a strategy one iteration at a time.
pub trait TabularSolver<G: ExtensiveGame> {
    fn game(&self) -> &G;
    fn run(&mut self, iterations: u64) -> Result<(), PKError>;
    fn iteration(&self) -> u64;
    fn average_profile(&self) -> TabularProfile<G::InfoSet>;
    /// Short name for tables: "cfr+ (alt)", "dcfr", "mccfr", "fp (lin)".
    fn label(&self) -> String;
}
```

The harness needs exactly these five things. Nothing else is shared, so
nothing else is in the trait.

### `Cfr` (`src/analysis/tabular/cfr.rs`)

```rust
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UpdateOrder {
    #[default]
    Simultaneous,
    Alternating,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CfrConfig {
    pub variant: CfrVariant,     // reused from analysis::gto::solver_config
    pub order: UpdateOrder,
}

pub struct Cfr<G: ExtensiveGame> { /* game, config, table, iteration, pending */ }

impl<G: ExtensiveGame> Cfr<G> {
    pub fn new(game: G, config: CfrConfig) -> Self;
}
```

And one addition beside the existing enum
(`src/analysis/gto/solver_config.rs:53`):

```rust
impl CfrVariant {
    /// Linear CFR: iteration `t` counts `t` times. Equal to
    /// `Discounted { alpha: 1.0, beta: 1.0, gamma: 1.0 }`.
    pub const fn linear() -> Self;
}
```

- **Reuse `CfrVariant`.** EPIC-131 also plans to reuse it
  (`docs/epics/EPIC-131_Vectorised_Engine.md:28-30`). One enum for three
  solvers means one place to document the formulas.
- **No new `Linear` case.** A fourth enum case would be a breaking change
  for every `match` on `CfrVariant`, and Linear CFR is already expressible.
  A constructor is additive.
- **A `pending` buffer for the freeze rule.** Regret changes go into it
  during a walk and into the table after. It costs one extra vector per
  touched information set. It buys the textbook algorithm.
- **`UpdateOrder` is separate from `CfrVariant`.** They are independent
  choices. The compared repo's table shows alternating CFR+ beating
  simultaneous CFR+ by a factor of fifty on Kuhn; a reader should be able
  to change one knob and see it.

### `ExternalSampling` (`src/analysis/tabular/external_sampling.rs`)

```rust
pub struct ExternalSampling<G: ExtensiveGame> { /* game, table, rng, iteration, linear */ }

impl<G: ExtensiveGame> ExternalSampling<G> {
    /// `linear`: weight iteration `t` by `t`.
    pub fn new(game: G, seed: u64, linear: bool) -> Self;
}
```

- **The seed is an argument.** No call reads the operating system's
  randomness. This is the kernel's twin rule: every random convenience has
  a twin that takes the seed (`Cargo.toml`, the `entropy` feature notes).
  The generator is `SmallRng::seed_from_u64`, as the equity engine uses
  (`src/analysis/equity/engine.rs:292`).
- **No "iterations equal iterations" claim.** One MCCFR iteration touches
  one deal. One CFR iteration touches all of them. The harness reports both
  the iteration count and the number of states visited, so the comparison
  is fair.

### `FictitiousPlay` (`src/analysis/tabular/fictitious_play.rs`)

```rust
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FpConfig {
    pub linear: bool,
    pub optimistic: bool,
    pub order: UpdateOrder,
}

pub struct FictitiousPlay<G: ExtensiveGame> { /* game, config, averages, iteration */ }

impl<G: ExtensiveGame> FictitiousPlay<G> {
    pub fn new(game: G, config: FpConfig) -> Self;
}
```

It calls `BestResponse::strategy` from EPIC-127. That is the reason
EPIC-127 makes the reply public and not only its value.

### `Convergence` (`src/analysis/tabular/convergence.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvergencePoint {
    pub iterations: u64,
    pub states_visited: u64,
    pub gap: NashGap,
}

pub struct Convergence;

impl Convergence {
    /// The doubling schedule 25, 50, 100, …, 1600.
    pub const CHECKPOINTS: [u64; 7];

    /// Run `solver` to each checkpoint and measure the gap there.
    pub fn table<G, S>(solver: &mut S, checkpoints: &[u64]) -> Result<Vec<ConvergencePoint>, PKError>
    where G: ExtensiveGame, S: TabularSolver<G>;

    /// Run until `exploitability <= target`, checking every `check_every`
    /// iterations, or stop at `max_iterations`.
    pub fn until<G, S>(solver: &mut S, target: f64, check_every: u64, max_iterations: u64)
        -> Result<ConvergencePoint, PKError>
    where G: ExtensiveGame, S: TabularSolver<G>;
}
```

- **The same checkpoints as the oracle**, so the two tables line up row by
  row.
- **`until` is the early stop the hold'em solver documents and does not
  have** (`src/analysis/gto/solver_config.rs:425-426`,
  `docs/TECHNICAL_DEBT.md:462`). Here it is real, and it checks on a
  schedule because a best response costs a full tree walk.

### `examples/toy_bench.rs`

```text
cargo run --features full --example toy_bench -- --game leduc
cargo run --features full --example toy_bench -- --game kuhn --algo cfr+ --alternating
```

It prints one Markdown table per game: algorithms down, checkpoints across,
exploitability in each cell. With `--oracle` it prints the fixture's row
under each of pkcore's rows.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** EPIC-127 is done: `ExtensiveGame`, `KuhnGame`, `LeducGame`,
  `BestResponse::strategy` and `NashGap` exist.
- [x] **0b.** Add the `tabular` feature to `Cargo.toml` and to `full`. Add
  an empty `src/analysis/tabular/mod.rs` behind it. `make check-purity` and
  `cargo check --no-default-features` are green.
- [x] **0c.** Commit the oracle fixture
  `tests/fixtures/oracle/toy_convergence.json`: the two tables in the
  analysis document ("Reference numbers"), with the repo URL, commit
  `6a10442`, the Python version, the command, and the date. The Leduc
  rules of the fixture are `LeducRules::half_bet()`.
- [x] **0d.** *(Checked against the DCFR, MCCFR and Fictitious Self-Play papers. Vanilla CFR, CFR+ and Brown 1951 were not re-read.)* Read each paper under [References](#references) for the
  algorithm it defines. Write the update rule of each as one doc comment
  before any code. The compared repo's code is not opened for this.

### Phase 1 — The table and vanilla CFR

- [x] **1a.** `InfoNode`, `InfoTable`. Tests in
  `analysis__tabular__info_table_tests`: uniform when no regret is
  positive; proportional when some is; `average_profile` rows sum to 1.
- [x] **1b.** `TabularSolver`, `UpdateOrder`, `CfrConfig`, `Cfr` with
  `Vanilla` and `Simultaneous`. Test
  `vanilla_cfr_follows_the_freeze_rule`: after one iteration on Kuhn, the
  strategy used at an information set is uniform for every deal that
  reaches it.
- [x] **1c.** Test `vanilla_cfr_solves_kuhn`: `exploitability < 0.01` at
  1,600 iterations, and the average strategy is inside the analytic family
  `KuhnStrategy::gto(alpha)` (`src/games/kuhn.rs:664`) within `0.05`.
- [x] **1d.** `cargo test --features full --lib -- analysis::tabular` green.

### Phase 2 — The variants

- [x] **2a.** CFR+. Test `cfr_plus_never_stores_negative_regret`. Test
  `cfr_plus_beats_vanilla_on_kuhn_at_1600`.
- [x] **2b.** DCFR. Test `dcfr_with_zero_discount_is_vanilla`: with
  exponents large enough that every factor is 1 within `1e-12`, the
  strategy equals vanilla's.
- [x] **2c.** `CfrVariant::linear()` in
  `src/analysis/gto/solver_config.rs`. Test
  `linear_cfr_equals_dcfr_one_one_one`: an explicit iteration-weighted
  run and `Discounted { 1, 1, 1 }` give the same average strategy within
  `1e-9` at 200 iterations. Unit test and doc test for the constructor.
- [x] **2d.** `UpdateOrder::Alternating`. Test
  `alternating_walks_the_tree_twice`: `states_visited` doubles. Test
  `alternating_cfr_plus_beats_simultaneous_on_kuhn_at_1600`.
- [x] **2e.** Test `cfr_is_bit_for_bit_repeatable`: two fresh solvers, same
  config, 100 iterations, equal `f64` bits.

### Phase 3 — Sampling

- [x] **3a.** `ExternalSampling`. Test `same_seed_same_result` and
  `different_seed_different_result`.
- [x] **3b.** Test `external_sampling_solves_kuhn`: mean exploitability
  over seeds 1 to 10 is below `0.03` at 100,000 iterations.
- [x] **3c.** Test `external_sampling_visits_fewer_states`: at equal
  iteration counts on Leduc, `states_visited` is below one tenth of
  vanilla CFR's.
- [x] **3d.** Linear weighting. Test
  `linear_external_sampling_is_not_worse_on_leduc` over ten seeds.

### Phase 4 — Fictitious Play

- [x] **4a.** `FpConfig`, `FictitiousPlay`, plain form. Test
  `fictitious_play_average_is_reach_weighted`: on a hand-built two-level
  game where the plain per-set average and the reach-weighted average
  differ, the solver returns the reach-weighted one.
- [x] **4b.** Test `fictitious_play_solves_kuhn`: `exploitability < 0.01`
  at 1,600 iterations.
- [x] **4c.** Linear and optimistic forms. One test each that the form
  changes the weights as [Scope](#scope) says.

### Phase 5 — The bench

- [x] **5a.** `ConvergencePoint`, `Convergence::table`,
  `Convergence::until`. Test `until_stops_at_the_target` and
  `until_stops_at_the_cap`.
- [x] **5b.** `examples/toy_bench.rs`. It must also run under
  `cargo test --features full --example toy_bench`.
- [x] **5c.** Run the bench on Kuhn and on Leduc (`half_bet`). Write both
  tables into `docs/analysis/ANALYSIS_Noam_Brown_Poker_Solver.md` beside
  the oracle tables. For every cell where pkcore is worse than the oracle,
  write one line that says why.
- [x] **5d.** Integration test `tests/toy_convergence.rs`: for each
  deterministic algorithm and each game, pkcore's value at 1,600
  iterations is at or below twice the fixture's value. It is gated on
  `tabular`.
- [x] **5e.** Run the bench on `LeducRules::southey()`. Check the game
  value against the published one from EPIC-127 item 0b, within `1e-3`.

### Phase 6 — Records

- [x] **6a.** Add `analysis::tabular` to the `[[not-this-kernel]]` list in
  `pkcore.ontology.toml`. Run `make ontology`.
- [x] **6b.** Add the module to `.okf/modules/analysis.md`. Run
  `/okf:validate .okf --strict`.
- [x] **6c.** Add a line to `docs/TECHNICAL_DEBT.md:460` that the textbook
  reference now exists in `analysis::tabular`.
- [x] **6d.** Bump the version (minor), add the `CHANGELOG.md` entry, flip
  this document's Status rows and the ROADMAP row.

---

## Test Plan

- `regret_matching_is_uniform_without_positive_regret`,
  `regret_matching_is_proportional` — the base rule.
- `vanilla_cfr_follows_the_freeze_rule` — the textbook update order.
- `vanilla_cfr_solves_kuhn` — it converges, and to the right family.
- `cfr_plus_never_stores_negative_regret` — the floor.
- `dcfr_with_zero_discount_is_vanilla` — the discount is the only change.
- `linear_cfr_equals_dcfr_one_one_one` — Linear CFR is what the docs say.
- `alternating_walks_the_tree_twice` — the update order is what it says.
- `cfr_plus_beats_vanilla_on_kuhn_at_1600`,
  `alternating_cfr_plus_beats_simultaneous_on_kuhn_at_1600` — the two
  comparisons the compared repo's table shows, on a game where hands do
  not all tie.
- `cfr_is_bit_for_bit_repeatable`, `same_seed_same_result` — determinism.
- `external_sampling_solves_kuhn`, `external_sampling_visits_fewer_states`
  — sampling converges and is cheaper per iteration.
- `fictitious_play_average_is_reach_weighted`, `fictitious_play_solves_kuhn`
  — the right average, and it converges.
- `until_stops_at_the_target`, `until_stops_at_the_cap` — the early stop.
- `tests/toy_convergence.rs` — every row against the oracle fixture.

Every public function also gets a doc test, as `CLAUDE.md` requires.

## Key Files

| File | Role |
|---|---|
| `src/analysis/tabular/mod.rs` | `TabularSolver`, re-exports (new) |
| `src/analysis/tabular/info_table.rs` | `InfoNode`, `InfoTable` (new) |
| `src/analysis/tabular/cfr.rs` | `Cfr`, `CfrConfig`, `UpdateOrder` (new) |
| `src/analysis/tabular/external_sampling.rs` | `ExternalSampling` (new) |
| `src/analysis/tabular/fictitious_play.rs` | `FictitiousPlay`, `FpConfig` (new) |
| `src/analysis/tabular/convergence.rs` | `Convergence`, `ConvergencePoint` (new) |
| `src/analysis/gto/solver_config.rs` | `CfrVariant::linear()` (edit) |
| `src/analysis/mod.rs` | one gated `pub mod` (edit) |
| `Cargo.toml` | the `tabular` feature; `toy_bench` example entry (edit) |
| `examples/toy_bench.rs` | the bench (new) |
| `tests/toy_convergence.rs` | pkcore against the fixture (new) |
| `tests/fixtures/oracle/toy_convergence.json` | the oracle's numbers (new) |

## Reuse (do NOT recreate)

- EPIC-127's `ExtensiveGame`, `TabularProfile`, `BestResponse`, `NashGap`.
- `src/analysis/gto/solver_config.rs:53-90` — `CfrVariant` and its default.
  Do not define a second enum.
- `src/games/kuhn.rs:664` — `KuhnStrategy::gto`, the analytic answer for
  the Kuhn tests.
- `src/analysis/equity/engine.rs:292` — the seeded `SmallRng` pattern.
- `examples/kuhn_cfr.rs` — the shape of a convergence demo.

## Compatibility

- **Preserves** `KuhnCfr`, the hold'em `Solver`, and every existing number.
- **Adds** the `tabular` feature and module, one constructor on
  `CfrVariant`, one example, one integration test, one fixture.
- **Breaks** nothing. A minor version bump.
- The default build and `--no-default-features` do not compile the module.
  No new dependency: `rand` is already a dependency (`Cargo.toml:159`).

## Dependencies

- **Blocks:** nothing. It is the reference EPIC-131 can test against on
  toy games.
- **Built on:** EPIC-127 (the trait, Leduc, best response), EPIC-16 (the
  `CfrVariant` enum and its DCFR formulas), EPIC-17 (Kuhn).
- **Related:** EPIC-131 (the fast engine; it re-implements the same
  variants with alternating updates,
  `docs/epics/EPIC-131_Vectorised_Engine.md:104-108`), EPIC-130 (block
  decision 3, "oracle, never source"), EPIC-129 (the same oracle idea for
  the river).

## Verification

```bash
make lint
cargo test --features full --lib -- analysis::tabular
cargo test --features full --lib -- analysis::gto::solver_config
cargo test --features full --doc -- analysis::tabular
cargo test --features full --test toy_convergence
cargo run --features full --example toy_bench -- --game kuhn --oracle
cargo run --features full --example toy_bench -- --game leduc --oracle
cargo check --no-default-features
make check-purity
```

Exit criteria:

1. Every algorithm in [Scope](#scope) runs on Kuhn and on Leduc through one
   `TabularSolver` loop.
2. `tests/toy_convergence.rs` is green: no deterministic row is worse than
   twice the oracle's at 1,600 iterations, except two rows on
   Leduc: plain CFR (limit 2.5) and simultaneous Linear CFR (limit 3) ([As built](#as-built), item 1).
3. On Kuhn, alternating CFR+ is at least ten times closer to equilibrium
   than vanilla CFR at 1,600 iterations.
4. Two runs with the same configuration, and the same seed where there is
   one, give equal bits.
5. Both convergence tables are in the analysis document beside the
   oracle's.
6. `make lint` and `make check-purity` are green. The lean build is
   unchanged.

---

## As built

Where the code differs from the sketches, and why.

1. **Plain CFR and Linear CFR, simultaneous, miss exit criterion 2 on Leduc.**
   At 1,600 iterations they are 2.31 and 2.51 times the oracle. The limit is 2. The freeze rule is the cause, and
   Risk 1 expected it. The proof is in the
   [analysis](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md), section "pkcore
   beside the reference". `tests/toy_convergence.rs` keeps each row in its
   own test. Every other row keeps the limit of 2. **Decided** (owner,
   2026-12-24): 2.5 for plain CFR and 3 for Linear CFR. D-3 in `GOALS.md` says the same.
2. **No `pending` buffer.** The solver reads all strategies before a walk
   starts. That gives the freeze rule without a second set of vectors.
3. **The game is laid out once.** `Cfr::new` builds a list of all states, and
   so it returns a `Result`. The game's rules are not asked again. This removes
   Risk 4.
4. **`TabularSolver` has six methods.** `states_visited` was missing from the
   sketch, and `ConvergencePoint` needs it.
5. **Item 2b's test was impossible.** It wanted a DCFR whose factors are all 1.
   At `t = 1` the regret factor is one half for every exponent. In its place:
   `discount_factors_match_the_paper` and
   `dcfr_halves_every_regret_after_the_first_iteration`.
6. **`current_strategy` is on `InfoNode`**, not on `InfoTable`.
7. **The bench has a third game**, `--game leduc-southey`, for item 5e. The
   published value, −0.085606, is inside the solver's range, and that range is
   narrower than `1e-3`.
8. **`FictitiousPlay` does not call `BestResponse::strategy`.** That routine
   lays the whole game out again on each call, which is too slow for thousands
   of calls. The solver has the same method on its own tree. The test
   `the_reply_is_as_good_as_the_public_best_response` holds the two together.
   `FictitiousPlay::new` calls the public routine once, because that one checks
   perfect recall.
9. **`ExternalSampling::new` and `FictitiousPlay::new` return a `Result`**, for
   the reason in item 3.
10. **MCCFR has no `UpdateOrder`.** It always does one walk per player.

---

## Risks

1. **The freeze rule converges more slowly than in-place updates on some
   games.** That is a result, not a defect. Item 5c records it. The bound
   in exit criterion 2 has a factor of two for this.
2. **Extensive-form Fictitious Play is easy to get wrong.** The plain
   per-set average looks right and converges on small games. Test 4a is
   there to make the difference visible.
3. **Monte Carlo tests can flake.** They use fixed seeds and a mean over
   ten of them. No test depends on one random run.
4. **The trait's `Vec` returns are slow.** If Leduc at 1,600 iterations
   takes more than a few seconds in a test, move the long runs to
   `tests/heavy_tests.rs` and keep short ones in the unit tests.
5. **Two CFRs for Kuhn.** `KuhnCfr` and `Cfr<KuhnGame>` will both exist.
   `KuhnCfr` is the teaching example; its docs gain one line that points
   here.

## References

- Zinkevich, M., et al. (2007). *Regret Minimization in Games with
  Incomplete Information.* NeurIPS. Vanilla CFR.
- Tammelin, O. (2014). *Solving Large Imperfect Information Games Using
  CFR+.* arXiv:1407.5042. CFR+ and alternating updates.
- Brown, N., & Sandholm, T. (2019). *Solving Imperfect-Information Games via
  Discounted Regret Minimization.* AAAI. DCFR and Linear CFR.
- Lanctot, M., et al. (2009). *Monte Carlo Sampling for Regret Minimization
  in Extensive Games.* NeurIPS. External sampling.
- Brown, G. W. (1951). *Iterative Solution of Games by Fictitious Play.*
- Heinrich, J., Lanctot, M., & Silver, D. (2015). *Fictitious Self-Play in
  Extensive-Form Games.* ICML. The reach-weighted average.
- `noambrown/poker_solver` @ `6a10442` (MIT). The oracle for the two
  convergence tables. Not a source for code.
