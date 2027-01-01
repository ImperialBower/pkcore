# EPIC-141: The Sampling Family (SAMPLE)

> **Provenance.** Drafted 2026-12-28 against pkcore `main` @ `657ca1c2`
> (`0.27.1`, `Cargo.toml:4`). The algorithms are taken from their papers,
> listed under [References](#references); the three papers were read as PDFs
> on that date. The numbers come from a throwaway crate that was run on that
> date and not kept. They are recorded in pkdocs
> [`cfr-sampling-reference.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/cfr-sampling-reference.md)
> § 3. No Rust in this document has been compiled against pkcore. Every Rust
> block is a sketch.

## Summary

- **Builds:** the three missing members of the Monte Carlo CFR family, over
  the `ExtensiveGame` trait: chance sampling, outcome sampling and public
  chance sampling. Plus the one thing public chance sampling needs from a
  game: which deals everyone sees.
- **Why:** pkcore can show what discounting does (CFR, CFR+, Linear CFR,
  DCFR) but not what sampling does. It has one sampling solver. The four
  walks that the literature compares, and that lead from toy games to
  hold'em, cannot be put side by side.
- **Shape:** one type per algorithm in `analysis::tabular`, each a
  `TabularSolver`. One provided method on `ExtensiveGame`. A second cost
  counter, for public states. A record of what one iteration entered, so a
  page can draw it.
- **Proves it:** for each new solver, the walks over every possible draw,
  weighted by their odds, add up to one vanilla walk. With no public deal,
  public chance sampling equals vanilla. Each one solves Kuhn and Leduc
  within a measured bound.
- **Status:** Complete in `0.29.0`. See [As built](#as-built).

---

## Context

**What pkcore has.**

- Vanilla CFR, CFR+, Linear CFR and DCFR in one type, `Cfr`, with
  simultaneous or alternating updates (`src/analysis/tabular/cfr.rs:40-47`,
  `:221-232`). One walk enters every state (`:275-311`).
- One sampling solver, `ExternalSampling`
  (`src/analysis/tabular/external_sampling.rs:44-53`). Chance and the other
  player each pick one branch (`:124-137`). The updating player tries every
  action (`:138-144`).
- A cost counter that makes a sampled solver comparable with a full one:
  `TabularSolver::states_visited` (`src/analysis/tabular/mod.rs:114`).
- A game laid out once as a list of nodes
  (`src/analysis/tabular/tree.rs:9-26`). A chance node holds its children and
  their odds, and nothing else (`:12`).

**What pkcore does not have.**

- **Chance sampling, outcome sampling, public chance sampling.** EPIC-128
  left the first two out by name
  (`docs/epics/EPIC-128_The_Algorithm_Bench.md:92-93`).
- **A way for a game to say that a deal is public.**
  `ExtensiveGame::chance_outcomes` returns states and odds
  (`src/games/extensive.rs:157`). Leduc's two deals look the same to a solver:
  30 private deals of 1/30 (`src/games/leduc.rs:446-460`), then four public
  cards of 0.25 (`:462-474`).
- **A cost unit for a walk that handles all private hands at once.** There is
  only `states_visited`.

**What the throwaway crate found** (pkdocs reference, § 3):

| One walk on Leduc | States | Public states | Own info sets updated |
|---|---|---|---|
| Vanilla | 9,451 | 241 | 144 |
| Public chance sampling | 3,451 | 91 | 54 |
| Chance sampling | 91 | 91 | 18 |
| External sampling (exists) | 21.3 | not counted | not counted |
| Outcome sampling | 6.8 | 6.8 | 2.0 |

- On Kuhn, public chance sampling and vanilla gave the same value for every
  seed. Kuhn has no public deal.
- On Leduc, counted in states, the sampled solvers lead early and vanilla
  leads from 10⁷ states on. Counted in public states, public chance sampling
  is four to five times closer than chance sampling at every budget.
- The crate's vanilla walk matched `Cfr` (`Vanilla`, `Alternating`) to nine
  decimals after 50 iterations on both games.
- A longer deck does not put public chance sampling in front. On Leduc's
  rules with 6 and with 13 ranks it is still last counted in states, and
  vanilla still beats it counted in public states. What grows is its lead
  over chance sampling per public state: 4, 8 and 10 times for 3, 6 and 13
  ranks. With 13 ranks the three plain samplers all pass vanilla at 10⁹
  states (reference note, § 3.7).

**Two mistakes the crate made first.** Both become tests here.

1. It read regrets that the same walk had just changed. A walk meets one
   information set through several deals, and all of them must see one
   strategy. `Cfr` reads every strategy before the walk
   (`src/analysis/tabular/cfr.rs:158`).
2. It treated a chance branch as a public outcome. Two of Leduc's four public
   cards can show the same rank. Walking only the first one gave a solver that
   stopped improving near 0.47.

### What this EPIC explicitly does NOT do

- It does **not** build the vector walk or the `O(n)` showdown of the public
  chance sampling paper. Those are EPIC-131's ground
  (`docs/epics/EPIC-131_Vectorised_Engine.md:20-26`). Here the walk goes
  state by state, so it is easy to read and slow.
- It adds **no** opponent-public or self-public chance sampling. They need to
  know whose private card a deal is, and Leduc deals both at once.
- It adds **no** linear weighting, CFR+ or DCFR to the new solvers, and no
  pruning.
- It does **not** change what `ExternalSampling`, `Cfr` or `FictitiousPlay`
  compute. Each gains a counter.
- It does **not** solve hold'em, and it adds no game. A deck with more ranks
  is EPIC-140's ground.

---

## Status

| Component | Status |
|---|---|
| `ExtensiveGame::public_outcomes` and Leduc's override | ✅ done |
| Public states in `GameTree` | ✅ done |
| `TabularSolver::public_states_visited` | ✅ done |
| `ChanceSampling` | ✅ done |
| `PublicChanceSampling` | ✅ done |
| `OutcomeSampling` | ✅ done |
| `Traced`, `WalkTrace` and `GamePath` | ✅ done |
| `Convergence::at_states`, and the three rows in `examples/toy_bench.rs` | ✅ done |
| Convergence tests, Kuhn and Leduc | ✅ done |

---

## Goals

- **The four walks side by side**: vanilla, public chance sampling, chance
  sampling, outcome sampling, with external sampling as the fifth.
- **Each one provably the same on average.** The test is exact, not a
  statistical one.
- **A game says what is public**, in one optional method.
- **Two cost units**, states and public states, so a reader can see why
  public chance sampling exists.
- **A walk that can be drawn.** A solver can say which ends of the game one
  iteration reached.
- **Repeatable.** The same game, seed and iterations give the same bits.
- **No cost to anyone who does not ask.** Behind `tabular`, as before.

## Scope

The rules every new solver must obey.

1. **Alternate.** One walk updates one player. One iteration is one walk for
   each player, as in `ExternalSampling`
   (`src/analysis/tabular/external_sampling.rs:154-172`).
2. **One strategy per walk.** No update inside a walk changes a strategy that
   the same walk reads later.
3. **Right on average.** Take every draw a walk can make. Weight each walk's
   regret updates by the odds of its draw. The sum is the regret update of one
   vanilla walk.
4. **Seeded.** All random choices come from one seed.
5. **Count honestly.** `states_visited` goes up each time a walk enters a
   state. `public_states_visited` goes up once per walk for each public state
   the walk enters.

What each walk draws, seen from the updating player:

| Solver | Private deals | Public deals | Their actions | My actions |
|---|---|---|---|---|
| `Cfr` (exists) | all | all | all | all |
| `PublicChanceSampling` | all | one | all | all |
| `ChanceSampling` | one | one | all | all |
| `ExternalSampling` (exists) | one | one | one | all |
| `OutcomeSampling` | one | one | one | one |

The update rules, in words.

**Chance sampling.** At a chance node, pick one branch by its odds and walk
only that one. Regret at the updating player's node is
`their reach × (action value − node value)`. There is no chance factor: the
odds of the draw cancel it. Add `own reach × strategy` to the average at the
updating player's own nodes.

**Public chance sampling.** At a private deal, walk every branch, as vanilla
does. At a public deal, use the one outcome drawn for this walk, and walk
every branch that shows it. Each such branch is weighted by
`its odds ÷ the odds of the drawn outcome`. Regret is
`chance weight × their reach × (action value − node value)`. The average is
updated as in chance sampling. A deal whose private cards rule the drawn
outcome out has no branch to walk and is worth 0.

**Outcome sampling.** One path. Chance picks by its odds. The other player
picks by the current strategy. The updating player picks by
`ε ÷ actions + (1 − ε) × strategy`. At the end, divide the payoff by the
chance that the two players' picks led there. On the way back, at each of the
updating player's nodes, the picked action gets
`w × (1 − its probability)` and each other action gets
`−w × the picked action's probability`, where `w` is that payoff times their
reach times the strategy's probability of the rest of the path. At the other
player's nodes, add `their reach ÷ sample probability × strategy` to the
average.

**Why the average needs no correction in the first two.** A walk meets an
information set with a chance that does not change from one iteration to the
next. The factor is the same in every term of the sum, and it goes when the
row is divided by its total.

**Where a public outcome's odds come from.** They are the odds to someone who
sees no private card: for each branch that shows the outcome, the chance of
reaching its deal times the branch's odds, added up. For Leduc that is 1/3
for each rank. Any positive odds would be correct. These keep the weights
near 1.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A deal everyone sees | `ExtensiveGame::public_outcomes` | ✅ |
| What a spectator can tell apart | A public state id per node, in `GameTree` | ✅ |
| One deal, every action | `ChanceSampling` | ✅ |
| One board, every hand | `PublicChanceSampling` | ✅ |
| One played hand | `OutcomeSampling` | ✅ |
| One deal, one reply | `ExternalSampling` | ✅ |
| Everything | `Cfr` | ✅ |
| Cost of a walk, state by state | `TabularSolver::states_visited` | ✅ |
| Cost of a walk, in public states | `TabularSolver::public_states_visited` | ✅ |
| What one walk entered | `WalkTrace`, from `Traced::trace_iteration` | ✅ |
| An end of the game, as the way to it | `GamePath` | ✅ |

---

## Design

### `ExtensiveGame::public_outcomes` (`src/games/extensive.rs`)

```rust
pub trait ExtensiveGame {
    // ... as today ...

    /// What everyone sees of each outcome of a deal.
    ///
    /// `None` is a private deal. Otherwise there is one key for each entry of
    /// `chance_outcomes`, in the same order. Outcomes that look the same to
    /// someone who sees no private card share a key.
    fn public_outcomes(&self, state: &Self::State) -> Option<Vec<u32>> {
        None
    }
}
```

`LeducGame` overrides it. After the private deal it returns the rank of each
public card, so two Kings share a key. `KuhnGame` keeps the default.

**Why a provided method.** Every game written today keeps working, in pkcore
and outside it (`pktoy/games/cycle/src/cycle.rs:127`). A game that says nothing has
no public deal, and public chance sampling on it is vanilla.

**Why keys and not a flag.** A flag would say that Leduc's second deal is
public. It would not say that two of its branches show the same thing. That
was the crate's second mistake.

**Why not an associated type for the key.** An associated type has no default
on stable Rust, so it would break every game. The solver only compares keys.

**A deal is public or private, not both.** A game that deals a private and a
public card at once must split it into two chance states.

**A wrong key costs meaning, not correctness.** The weights make any grouping
of branches right on average. The keys decide only what "public" means.

### Public states in `GameTree` (`src/analysis/tabular/tree.rs`)

```rust
pub(super) enum TreeNode {
    Terminal(f64),
    Chance { children: Vec<(usize, f64)>, shown: Option<Shown> },
    Decision { player: usize, info: usize, children: Vec<usize> },
}

/// A public deal: which outcome each child shows.
pub(super) struct Shown {
    pub(super) deal: usize,        // index into `GameTree::public_deals`
    pub(super) keys: Vec<usize>,   // for each child, a position in that deal's `odds`
}

pub(super) struct GameTree {
    pub(super) nodes: Vec<TreeNode>,
    pub(super) root: usize,
    pub(super) public_of: Vec<u32>,        // the public state of each node
    pub(super) public_states: u32,
    pub(super) public_deals: Vec<Vec<f64>>, // odds of each outcome, per public deal
}
```

The public state of a child is fixed by its parent's public state and the
edge between them. A private deal's branches all lead to one public state. A
public deal's branches lead to one public state per key. Each action leads to
its own.

`GameTree::build` returns `PKError::Misaligned` if a game gives a number of
keys that differs from its number of outcomes.

`Cfr`, `ExternalSampling` and `FictitiousPlay` match on `TreeNode::Chance`
today (`cfr.rs:280`, `external_sampling.rs:125`, `fictitious_play.rs:156`).
Each match changes shape and nothing else.

### `TabularSolver::public_states_visited` (`src/analysis/tabular/mod.rs`)

```rust
pub trait TabularSolver<G: ExtensiveGame> {
    // ... as today ...

    /// How many public states all walks have entered, each counted once per
    /// walk. This is the fair unit for a walk that handles every private
    /// hand at one public state together.
    fn public_states_visited(&self) -> u64;
}
```

`Cfr` and `FictitiousPlay` add `public_states` per walk. A walk with one deal
enters each public state through one state, so `ChanceSampling`,
`ExternalSampling` and `OutcomeSampling` return `states_visited`. Only
`PublicChanceSampling` has to mark what it has seen.

**Why a required method.** A default would have to guess. Nothing outside
pkcore implements the trait: a search of every ImperialBower checkout on
2026-12-28 found three implementations, all in `src/analysis/tabular/`.

`ConvergencePoint` (`src/analysis/tabular/convergence.rs:25-32`) gains the
field `public_states_visited: u64`.

### `ChanceSampling` and `PublicChanceSampling`

`src/analysis/tabular/chance_sampling.rs` and
`src/analysis/tabular/public_chance_sampling.rs` (new). Both use one private
walk in `src/analysis/tabular/chance_walk.rs` (new), which differs only in
what it does at a chance node.

```rust
pub struct ChanceSampling<G: ExtensiveGame> { /* game, rng, tree, table, counters */ }

impl<G: ExtensiveGame> ChanceSampling<G> {
    pub fn new(game: G, seed: u64) -> Result<Self, PKError>;   // label "cs"
}

pub struct PublicChanceSampling<G: ExtensiveGame> { /* the same, plus the marks */ }

impl<G: ExtensiveGame> PublicChanceSampling<G> {
    pub fn new(game: G, seed: u64) -> Result<Self, PKError>;   // label "pcs"
}
```

**Why two types over one walk.** EPIC-128 gives each algorithm its own type,
so a table of solvers is a list of values. The walk is shared because the two
differ in one `match` arm.

**Why `PublicChanceSampling` reads every strategy first and `ChanceSampling`
does not.** With every private deal in one walk, an information set is met
once per card the other player can hold. With one deal, it is met once at
most. Reading all 288 strategies of Leduc before a walk of 91 states would
cost more than the walk.

### `OutcomeSampling` (`src/analysis/tabular/outcome_sampling.rs`, new)

```rust
pub struct OutcomeSampling<G: ExtensiveGame> { /* game, rng, tree, table, exploration, counters */ }

impl<G: ExtensiveGame> OutcomeSampling<G> {
    /// What the paper found to work well across its games.
    pub const EXPLORATION: f64 = 0.6;

    /// `exploration` is the share of picks the updating player makes evenly.
    ///
    /// # Errors
    /// `PKError::InvalidFrequency` unless `0 < exploration <= 1`.
    pub fn new(game: G, seed: u64, exploration: f64) -> Result<Self, PKError>;   // label "os"
}
```

**Why exploration cannot be 0.** An action with regret at or below 0 is never
picked by the strategy alone. Its regret would then never change.

### A source of picks that a test can script

```rust
/// Picks one position, given the odds of each.
pub(super) trait Picks {
    fn pick(&mut self, odds: &[f64]) -> usize;
}
```

`SmallRng` implements it with the rule `ExternalSampling::pick` has today
(`src/analysis/tabular/external_sampling.rs:90-105`), which moves here. A test
implements it with a list of positions. That is what makes Scope rule 3 an
exact test: the test makes every draw in turn.

### `Traced`, `WalkTrace` and `GamePath`

`src/analysis/tabular/trace.rs` (new):

```rust
/// What one walk entered.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkTrace {
    /// The player whose regrets the walk updated. `None` if it updated both.
    pub updating: Option<usize>,
    pub states: u64,
    pub public_states: u64,
    /// Information sets whose regrets the walk changed.
    pub info_sets_updated: u64,
    /// Every end the walk reached. An end is the branch taken at each state
    /// on the way from the root: a position in `chance_outcomes`, or in
    /// `legal_actions`.
    pub ends: Vec<Vec<usize>>,
}

/// A solver that can say what an iteration entered.
pub trait Traced<G: ExtensiveGame>: TabularSolver<G> {
    /// Does one iteration, exactly as `run(1)` does, and reports each walk.
    fn trace_iteration(&mut self) -> Result<Vec<WalkTrace>, PKError>;
}
```

`src/games/extensive.rs`:

```rust
pub struct GamePath;

impl GamePath {
    /// The state at the end of `path`.
    ///
    /// # Errors
    /// `PKError::InvalidPosition` if a position is past the last branch.
    pub fn state<G: ExtensiveGame>(game: &G, path: &[usize]) -> Result<G::State, PKError>;
}
```

`Cfr` and the four sampling solvers implement `Traced`. `FictitiousPlay` does
not.

**Why this is in pkcore.** pktoy EPIC-170 draws which deals, boards and
betting lines one walk reached. Only the solver knows. A page that copied the
solver's draws from outside would have to copy its order of work as well.

**Why ends, and why as paths.** The tree keeps odds, owners and payoffs, and
no game states (`src/analysis/tabular/tree.rs:9-19`). So a walk cannot hand
back states. It can hand back the way to each end, and `GamePath::state`
plays that way through the game's own rules. `GameTree` gains each node's
parent and branch position for this.

**Why a second entry point and not a flag.** `run` stays as fast as it is. A
test holds that `trace_iteration` and `run(1)` leave equal bits behind.

### `Convergence::at_states` and the bench

```rust
impl Convergence {
    /// Runs until `states_visited` reaches each budget in turn, and measures.
    pub fn at_states<G, S>(solver: &mut S, budgets: &[u64]) -> Result<Vec<ConvergencePoint>, PKError>;
}
```

`Convergence::table` stops at iteration counts
(`src/analysis/tabular/convergence.rs:72-85`). One iteration of vanilla costs
9,451 × 2 states on Leduc and one of outcome sampling costs about 14, so a
table by iteration says nothing about these solvers.

`examples/toy_bench.rs` gains `--algo cs`, `os` and `pcs` beside `mccfr`
(`examples/toy_bench.rs:55-59`), and `--by states` and `--by public`.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** EPIC-128 is done: `TabularSolver`, `Cfr`, `ExternalSampling`,
  `Convergence` (`docs/epics/EPIC-128_The_Algorithm_Bench.md:99-112`).
- [x] **0b.** Copy the tables of pkdocs `cfr-sampling-reference.md` § 3
  into `tests/fixtures/sampling/spike_2026-12-28.md`. They are the numbers the
  bounds below come from.

### Phase 1 — What is public

- [x] **1a.** `ExtensiveGame::public_outcomes`, with the default. Doc test
  with the coin game of `src/games/extensive.rs:77`.
- [x] **1b.** `LeducGame` overrides it (`src/games/leduc.rs:418`). Tests
  `the_private_deal_shows_nothing` and `two_kings_show_one_outcome`.
- [x] **1c.** `GameTree` holds public states and public deals. Tests
  `kuhn_has_10_public_states`, `leduc_has_241_public_states`,
  `each_public_rank_of_leduc_has_odds_one_third`,
  `a_wrong_number_of_keys_is_an_error`.
- [x] **1d.** `TabularSolver::public_states_visited` on `Cfr`,
  `ExternalSampling` and `FictitiousPlay`. Test
  `one_vanilla_walk_enters_every_public_state`.
- [x] **1e.** `cargo test --features full --lib -- analysis::tabular games`
  green. No existing number changes.

### Phase 2 — Chance sampling

- [x] **2a.** `Picks`, with `SmallRng` and a scripted form. Move
  `ExternalSampling::pick` to it. `same_seed_same_result` for
  `ExternalSampling` must still pass with its old values.
- [x] **2b.** The shared walk and `ChanceSampling`. Test
  `one_walk_enters_one_deal`: 10 states on Kuhn, 91 on Leduc.
- [x] **2c.** Test `every_deal_weighted_by_its_odds_adds_up_to_vanilla`, on
  Kuhn and on Leduc, within `1e-12`.
- [x] **2d.** Tests `same_seed_same_result` and `chance_sampling_solves_kuhn`.

### Phase 3 — Public chance sampling

- [x] **3a.** `PublicChanceSampling`. Test
  `one_walk_enters_one_board_and_every_deal`: 3,451 states and 91 public
  states on Leduc.
- [x] **3b.** Test `without_a_public_deal_it_is_vanilla`: on Kuhn, every
  regret equals that of `Cfr` (`Vanilla`, `Alternating`) within `1e-12`,
  after 1, 2 and 50 iterations. This also pins Scope rule 2, because Kuhn
  meets each information set through two deals.
- [x] **3c.** Test `every_board_weighted_by_its_odds_adds_up_to_vanilla`, on
  Leduc, within `1e-12`. This is the test the crate's second mistake fails.
- [x] **3d.** Tests `same_seed_same_result` and
  `public_chance_sampling_solves_leduc`.

### Phase 4 — Outcome sampling

- [x] **4a.** `OutcomeSampling`. Tests `exploration_must_be_above_zero` and
  `one_walk_is_one_path`.
- [x] **4b.** Test `every_path_weighted_by_its_odds_adds_up_to_vanilla`, on
  Kuhn, within `1e-12`. The scripted `Picks` makes each of the paths in turn.
- [x] **4c.** Tests `same_seed_same_result` and `outcome_sampling_solves_kuhn`.

### Phase 5 — The trace and the bench

- [x] **5a.** `GamePath::state`. Tests `an_empty_path_is_the_root`,
  `a_path_plays_to_its_state` and `a_position_past_the_end_is_an_error`.
- [x] **5b.** `WalkTrace` and `Traced`, on `Cfr` and the four sampling
  solvers. Tests `tracing_leaves_the_same_bits_as_running`, and per solver
  `the_ends_of_one_walk`: vanilla reaches every end; chance sampling reaches
  ends of one deal and one board; public chance sampling reaches ends of every
  deal and boards of one rank; outcome sampling reaches one end.
- [x] **5c.** `Convergence::at_states`, and the new field on
  `ConvergencePoint`.
- [x] **5d.** The three rows and the two views in `examples/toy_bench.rs`.
- [x] **5e.** Run the bench on Kuhn and Leduc, by states and by public
  states, with seeds 1 to 10. Put the tables beside the crate's in pkdocs
  `cfr-sampling-reference.md` § 3. Where they differ by more than the spread
  between seeds, say why.
- [x] **5f.** Integration tests in `tests/toy_convergence.rs`, one per row of
  [Verification](#verification) criterion 5. Long runs go in
  `tests/heavy_tests.rs`.

### Phase 6 — Records

- [x] **6a.** Run `make ontology`. `ExtensiveGame` has one more method.
- [x] **6b.** Add the three solvers to `.okf/modules/analysis.md:63-64`. Run
  `/okf:validate .okf --strict`.
- [x] **6c.** Bump the version (minor), add the `CHANGELOG.md` entry, flip
  this document's Status rows.
- [x] **6d.** In pkdocs: update `cfr-sampling-reference.md` § 5, which lists
  what pkcore lacks.

---

## Test Plan

- `every_deal_weighted_by_its_odds_adds_up_to_vanilla`,
  `every_board_weighted_by_its_odds_adds_up_to_vanilla`,
  `every_path_weighted_by_its_odds_adds_up_to_vanilla` — Scope rule 3, one
  per solver. Exact.
- `without_a_public_deal_it_is_vanilla` — the claim of the paper, and Scope
  rule 2.
- `two_kings_show_one_outcome` — a public outcome is not a chance branch.
- `one_walk_enters_one_deal`, `one_walk_enters_one_board_and_every_deal`,
  `one_walk_is_one_path` — Scope rule 5, and the numbers a page will show.
- `the_ends_of_one_walk`, per solver — the table in [Scope](#scope), row by
  row, read from the game and not from a count.
- `tracing_leaves_the_same_bits_as_running` — a trace is a view, not another
  algorithm.
- `same_seed_same_result`, per solver — Scope rule 4.
- `chance_sampling_solves_kuhn`, `outcome_sampling_solves_kuhn`,
  `public_chance_sampling_solves_leduc` and the rows of criterion 5 — each
  converges.
- `exploration_must_be_above_zero`, `a_wrong_number_of_keys_is_an_error` —
  the refusals.

## Key Files

| File | Role |
|---|---|
| `src/games/extensive.rs` | `ExtensiveGame::public_outcomes` (new method); `GamePath` (new) |
| `src/games/leduc.rs` | Leduc's override |
| `src/analysis/tabular/tree.rs` | Public states and public deals; each node's parent |
| `src/analysis/tabular/trace.rs` | `WalkTrace`, `Traced` (new) |
| `src/analysis/tabular/mod.rs` | `public_states_visited`; the new modules |
| `src/analysis/tabular/picks.rs` | `Picks` (new) |
| `src/analysis/tabular/chance_walk.rs` | The shared walk (new) |
| `src/analysis/tabular/chance_sampling.rs` | `ChanceSampling` (new) |
| `src/analysis/tabular/public_chance_sampling.rs` | `PublicChanceSampling` (new) |
| `src/analysis/tabular/outcome_sampling.rs` | `OutcomeSampling` (new) |
| `src/analysis/tabular/convergence.rs` | `at_states`, one more field |
| `examples/toy_bench.rs` | Three rows, two views |
| `tests/toy_convergence.rs` | The convergence bounds |

## Reuse (do NOT recreate)

- `src/analysis/tabular/info_table.rs:25-28`, `:139-142` — `InfoNode` and
  `InfoTable`. Every solver keeps its regrets and strategy sums here.
- `src/analysis/tabular/info_table.rs:87` — `current_strategy`, the regret
  matching rule.
- `src/analysis/tabular/tree.rs:28-75` — `GameTree::build`. It gains fields;
  it is not copied.
- `src/analysis/tabular/external_sampling.rs:90-105` — the pick rule,
  including what it does with a rounding crumb.
- `src/analysis/tabular/cfr.rs:275-311` — the full walk. The shared walk is
  this one with a different chance arm and one updating player.
- `src/games/extensive.rs:598` — `BestResponse::nash_gap`, the only judge.
- `src/analysis/tabular/convergence.rs:128-140` — `Convergence::measure`.

## Compatibility

- **Preserves** every number `Cfr`, `ExternalSampling` and `FictitiousPlay`
  give today, and every game written against the trait.
- **Adds** one provided method on `ExtensiveGame`, three solvers, `Traced`,
  `WalkTrace`, `GamePath`, one `Convergence` routine, three bench rows.
- **Breaks** two things, both inside the `tabular` feature: `TabularSolver`
  has one more required method, and `ConvergencePoint` has one more public
  field. Nothing outside pkcore implements the trait. A minor version bump.
- The default build and `--no-default-features` do not compile the module.
  No new dependency.

## Dependencies

- **Blocks:** pktoy EPIC-170 (the page that shows the four walks). It
  needs a release with this EPIC in it.
- **Built on:** EPIC-128 (the table, the trait, `Cfr`, `ExternalSampling`,
  the bench), EPIC-127 (`ExtensiveGame`, Leduc, best response).
- **Related:** EPIC-131 (the vector walk and the sorted showdown; public
  chance sampling at speed is that engine with the board drawn and not
  listed), EPIC-133 (1,980 runouts on a flop,
  `docs/epics/EPIC-133_Isomorphism_and_Memory.md:15`, which is what there is
  to draw from), EPIC-140 (a ranks dial; measured in a crate up to 13 ranks,
  it turns the order of vanilla and the plain samplers over, and it does not
  put public chance sampling in front; `LadderGame` should override
  `public_outcomes` when it has a board card).

## Verification

```bash
make lint
cargo test --features full --lib -- analysis::tabular
cargo test --features full --lib -- games::extensive games::leduc
cargo test --features full --doc -- analysis::tabular
cargo test --features full --test toy_convergence
cargo run --features full --example toy_bench -- --game leduc --algo pcs --by public
cargo check --no-default-features
make check-purity
```

Exit criteria:

1. For each new solver, the walks over every draw, weighted by their odds,
   add up to one vanilla walk within `1e-12`.
2. For each traced solver, the ends of one walk are the ones its row in
   [Scope](#scope) names, and tracing leaves the same bits as running.
3. On Kuhn, `PublicChanceSampling` equals alternating vanilla `Cfr` within
   `1e-12` at every information set.
4. Two runs with the same game, seed and iterations give equal bits.
5. Mean exploitability over seeds 1 to 10 is below the bound. Each bound is
   about twice the worst seed the crate saw at that cost.

   | Solver | Game | Iterations | Bound | Crate: mean, worst |
   |---|---|---|---|---|
   | `ChanceSampling` | Kuhn | 5,000 | 0.03 | 0.0104, 0.0182 |
   | `OutcomeSampling` | Kuhn | 12,000 | 0.06 | 0.0210, 0.0337 |
   | `ChanceSampling` | Leduc | 5,500 | 0.4 | 0.1605, 0.2076 |
   | `PublicChanceSampling` | Leduc | 150 | 1.0 | 0.4454, 0.5486 |
   | `PublicChanceSampling` | Leduc | 1,450 | 0.2 | 0.0869, 0.1121 |
   | `OutcomeSampling` | Leduc | 75,000 | 0.7 | 0.3172, 0.3634 |

6. `make lint` and `make check-purity` are green. Every test that passed
   before still passes with the same numbers.

---

## As built

Where the code differs from the plan above, the code is right.

1. **One deal is drawn once per walk, whatever the betting before it.** Leduc
   has five ways to bet the first round, so the public card is five chance nodes.
   The plan says "one deal and one board" per walk, but "pick one branch" at each
   node gives up to five boards. `GameTree` gives these nodes one number, and a
   walk draws once for each number. The same holds for a public deal.
2. **It makes chance sampling better on Leduc.** At 10⁵ states the mean gap is
   0.570, and the spike had 0.813. Kuhn has one deal, and there the two agree to
   four decimals. Likely: with one board, a walk compares two bets on the same
   card, so there is less noise.
3. **`ChanceSampling` keeps its regret changes back until the walk ends.** That
   holds Scope rule 2 for a game with hidden moves too, where one deal can meet
   an information set twice.
4. **Averages have an exact test too**, `every_path_weighted_by_its_odds_averages_like_vanilla`
   and `every_draw_weighted_by_its_odds_averages_like_vanilla`. Without them, a
   wrong weight in the average of outcome sampling passed every test.
5. **`Picks::pick` takes an iterator**, not a slice, so a pick needs no new list.
6. **More than planned:** `Convergence::at_public_states`, for `--by public`.
   Test 4b also runs on Leduc.
7. **`info_sets_updated` counts the sets that got an update**, also when the
   update is 0.
8. **Added in `0.30.0`:** `table()` on all four samplers. pktoy EPIC-170 shows one
   decision's regrets, averaged over many walks, and only `Cfr` had it.

**Measured** (2026-12-31, mean of seeds 1 to 10, published Leduc rules). The full
tables are in pkdocs `cfr-sampling-reference.md` § 3.8.

| Leduc, by states | 10⁵ | 10⁶ | 10⁷ | 10⁸ |
|---|---|---|---|---|
| Vanilla | 1.3047 | 0.1725 | 0.0214 | 0.0037 |
| Public chance sampling | 1.6840 | 0.4454 | 0.0869 | 0.0226 |
| Chance sampling | 0.5702 | 0.1355 | 0.0373 | 0.0110 |
| External sampling | 0.4286 | 0.0924 | 0.0270 | 0.0087 |
| Outcome sampling | 1.0359 | 0.3172 | 0.0806 | 0.0200 |

---

## Risks

1. **The bounds come from another stream of random numbers.** The crate and
   the real solvers will not make the same draws. Criterion 5 has a factor of
   two for this. If a bound fails, measure ten more seeds before changing
   either the code or the bound.
2. **Outcome sampling is easy to get subtly wrong.** A wrong weight still
   converges on Kuhn, more slowly. Test 4b is exact so that it cannot hide.
3. **"Bit for bit" between two solvers is fragile.** Criterion 3 asks for
   `1e-12`, not equal bits. Equal bits are asked only of one solver run
   twice.
4. **Long tests.** Leduc at 1,450 iterations of public chance sampling is
   10⁷ states per seed. In a debug build that is slow. It goes in
   `tests/heavy_tests.rs`.
5. **The counter slows `Cfr`.** It must not: `Cfr` adds a constant per walk
   and marks nothing.
6. **Public chance sampling will look bad on Leduc, and on a longer deck.**
   That is a result, and the reference note says why (§ 3.5, § 3.7). It is
   not a reason to tune the solver.

## References

- [1] Zinkevich, M., et al. (2007). *Regret Minimization in Games with
  Incomplete Information.* NIPS. Vanilla CFR; chance sampling in its
  experiments.
- [2] Lanctot, M., et al. (2009). *Monte Carlo Sampling for Regret
  Minimization in Extensive Games.* NIPS. The family; outcome sampling and
  external sampling; ε = 0.6.
- [3] Johanson, M., et al. (2012). *Efficient Nash Equilibrium Approximation
  through Monte Carlo Counterfactual Regret Minimization.* AAMAS. Public
  chance sampling.
- pkdocs
  [`cfr-sampling-reference.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/cfr-sampling-reference.md).
  The breakdown, the links and the measurements.
