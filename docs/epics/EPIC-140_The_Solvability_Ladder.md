# EPIC-140: The Solvability Ladder (LADDER)

> **Provenance.** Drafted 2026-12-24 against pkcore `EPIC-127` @ `e743781a`
> (`0.26.0`, `Cargo.toml:4`). Every Rust block is a sketch from before the
> code. [As built](#as-built) says what is different. This EPIC
> serves no deliverable in [`GOALS.md`](GOALS.md); all six of those are
> `shown`. It opens the fifth pkcore block, EPIC-140 through EPIC-149.

## Summary

- **Builds:** a harness that takes a ladder of small poker variants, solves
  each one, and prints one row per variant: how big it is, what it costs to
  solve, and how many hands a solver needs before its edge shows over luck.
- **Why:** a human who fears bots asks two questions. "Can a bot solve this
  game?" and "If it can, how fast does it beat me?" pkcore can solve Kuhn
  and Leduc (`src/games/kuhn.rs:1246`, `src/games/leduc.rs:418`), but it
  has two fixed games and no way to compare one variant with another.
- **Shape:** one parameterised game, `LadderGame`, whose rules are dials
  (ranks, copies, board card, raise cap, bet sizes). Three measures written
  once over `ExtensiveGame`: `GameSize`, `SolveCost`, `Matchup`. One
  `Solvability` row joins them into a class label.
- **Proves it:** `cargo run --features full --example variant_ladder`
  prints the table. The Kuhn rung and the Leduc rung must give the same
  information-set counts as `KuhnGame` and `LeducGame`.
- **Status:** Complete in `0.31.0`. What "optimal" means is deferred. See [As built](#as-built) and the
  [results](../EPIC-140_RESULTS.md).

---

## Context

**What pkcore has.**

- `ExtensiveGame` (`src/games/extensive.rs:114`): a game as states, chance
  outcomes, actions, information sets and payoffs. Two players only: a
  third player is an error (`src/games/extensive.rs:644`). Payoffs must be
  zero-sum for the solvers (`src/analysis/tabular/tree.rs:44-47`).
- Two games behind the trait: `KuhnGame` (`src/games/kuhn.rs:1246`) and
  `LeducGame` (`src/games/leduc.rs:418`).
- `LeducRules` already has four dials: `ante`, `small_bet`, `big_bet`,
  `max_bets_per_round` (`src/games/leduc.rs:132-141`). The deck is not a
  dial. `LeducRank` is three fixed ranks (`src/games/leduc.rs:50-54`), and
  so is `KuhnCard` (`src/games/kuhn.rs:57-61`).
- `BestResponse::nash_gap` (`src/games/extensive.rs:598`) gives a `NashGap`
  with `exploitability` (`src/games/extensive.rs:447-454`).
- `TabularSolver` (`src/analysis/tabular/mod.rs:54`) with `run`,
  `iteration`, `states_visited` and `average_profile`
  (`src/analysis/tabular/mod.rs:85-128`). Three solvers implement it: `Cfr`
  (`src/analysis/tabular/cfr.rs:216`), `ExternalSampling`
  (`src/analysis/tabular/external_sampling.rs:149`), `FictitiousPlay`
  (`src/analysis/tabular/fictitious_play.rs:275`).
- `Convergence::until` (`src/analysis/tabular/convergence.rs:107`) runs a
  solver until it reaches a target exploitability and returns a
  `ConvergencePoint` with `iterations`, `states_visited` and `gap`
  (`src/analysis/tabular/convergence.rs:25-32`).
- `examples/toy_bench.rs` compares **algorithms** on one game
  (`examples/toy_bench.rs:192-195`).

**What pkcore does not have.**

- **A game whose deck is a dial.** A variant with five ranks, or with a
  raise cap of four and no board card, cannot be built today.
- **A size measure.** The full tree exists, but `GameTree` is
  `pub(super)` (`src/analysis/tabular/tree.rs:22-25`). The only public
  count is `TabularProfile::len` (`src/games/extensive.rs:377`).
- **A way to play one strategy against another.** `BestResponse` plays the
  *best* reply to a profile. Nothing plays profile A against profile B and
  reports the mean and the spread of the result.
- **A comparison across variants.** `toy_bench` holds the game fixed and
  changes the algorithm. This EPIC holds the algorithm fixed and changes
  the game.
- **Any measure of luck.** A search of `src/` and `docs/` for
  "solvability" finds nothing.

### What this EPIC explicitly does NOT do

- It does **not** classify hold'em, Omaha, stud or razz. `GameType`
  (`src/games/mod.rs:125-132`) does not implement `ExtensiveGame`, and a
  table keyed by information set does not fit those games
  (`docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md:76-79`). The ladder
  measures **trends along a dial** in small games. Moving a trend up to a
  real game is a claim this EPIC does not make. See Deferred.
- It does **not** measure real bots. Real bots use abstraction, search and
  neural networks. `SolveCost` here is the cost of exact tabular solving.
  It is a lower rung of the same staircase, not the same number.
- It does **not** measure humans. The "novice" is a fixed strategy, not a
  person. No human play data is read.
- It does **not** cover three or more players. The trait is two-player
  (`src/games/extensive.rs:644`).
- It does **not** change `KuhnGame`, `LeducGame`, any solver, or any
  existing test.
- It does **not** add a dependency or change the default build.
- It does **not** touch the pksolver block (EPIC-130 to EPIC-139).

---

## Status

| Component | Status |
|---|---|
| `LadderRules` and `LadderGame` (`src/games/ladder.rs`) | Complete (`0.31.0`) |
| `GameSize` (`src/games/measure.rs`) | Complete (`0.31.0`) |
| `Matchup` (`src/games/measure.rs`) | Complete (`0.31.0`) |
| `SolveCost` and `Solvability` (`src/analysis/tabular/solvability.rs`) | Complete (`0.31.0`) |
| `SolvabilityClass` label | Complete (`0.31.0`) |
| `examples/variant_ladder.rs` | Complete (`0.31.0`) |
| `docs/EPIC-140_RESULTS.md` (the first measured table) | Complete (`0.31.0`) |
| Luck share by total variance | **Deferred** |
| Real variants by counting | **Deferred** |

---

## Goals

- **One game with dials**, so a variant is data and a comparison is a loop.
- **Three measures a person can read**: size, cost to solve, hands to show.
- **A class label** made of two parts, so no single number hides a
  trade-off.
- **Trends, not verdicts.** Each dial gets a row of rungs. The finding is
  how a measure moves when one dial moves.
- **Honest limits.** A rung that is too big to solve says so. It is not
  skipped in silence and it is not guessed.
- **Repeatable.** The same rules and the same solver give the same bits.

## Scope

The rules the harness must obey.

**The game.** Two players. Each pays `ante`. Each gets one private card.
There is one betting round, then, if `board_cards` is 1, one public card
and a second round. Bets are fixed size: `small_bet` in round one,
`big_bet` in round two. At most `max_bets_per_round` bets and raises in a
round. At showdown a private card that pairs the board wins. Otherwise the
higher rank wins. Equal hands split the pot.

**The deck.** `ranks` ranks, `copies` cards of each rank. Suits do not
matter, so there are no flushes.

**Known rungs.** `ranks 3, copies 1, board 0, cap 1, bets 1` is Kuhn
poker. `ranks 3, copies 2, board 1, cap 2, bets 2 and 4` is Leduc poker
(`LeducRules::southey`, `src/games/leduc.rs:154-161`).

**Ante is always 1 on the ladder.** Every result is then in antes, and
rungs can be compared.

**Size.** Count information sets for each player, decision states, chance
states and terminal states, by one walk of the tree.

**Solve cost.** Use one fixed solver for every rung. Run it until
exploitability is at most `target` antes. Report iterations and states
visited. `states_visited` is the cost; it does not depend on the machine.
The solver and the target are named in the report header.

**The solver's edge.** Play the solved profile against a reference
opponent in both seats and average. Report the mean result per hand
(`edge`) and its standard deviation (`spread`), both in antes.

**Hands to show.** `hands = (z × spread / edge)²`, rounded up, with
`z = 1.645`. This is how many hands the solver needs before its edge
stands clear of luck at 95%. A big number means luck hides the solver for
a long time. If `edge` is zero or less, there is no number, and the cell
says "never".

**Reference opponents.** Two, both made without human data:

- `Uniform`: every legal action with equal weight
  (`TabularProfile::uniform`, `src/games/extensive.rs:278`).
- `Early`: the same solver's average strategy after 25 iterations, the
  first checkpoint in `Convergence::CHECKPOINTS`
  (`src/analysis/tabular/convergence.rs:52`). It stands for a player who
  has studied a little.

**Mixing.** Count the share of information sets where the solved strategy
gives some action a weight between 0.05 and 0.95. A low share means a
human can learn the solution as a list of fixed plays.

**The class.** Two parts. `cost` is the power of ten of `states_visited`.
`shelter` is the power of ten of hands-to-show against `Early` (it was
`Uniform`; see [As built](#as-built), 11). A label
reads `C6-H3`: about a million states to solve, about a thousand hands to
show. No band is named "safe" or "good" by the code.

**Budget.** Size is counted before solving, with a state limit. A rung
over the limit reports its size, or "over budget" if even counting stops,
and no cost.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A poker variant as a set of dials | `LadderRules` | ✅ done |
| The variant as a playable game | `LadderGame: ExtensiveGame` | ✅ done |
| How big the game is | `GameSize` | ✅ done |
| What it costs to solve | `SolveCost` over `Convergence::until` | ✅ done |
| How far a strategy is from solved | `NashGap` | ✅ `src/games/extensive.rs:447` |
| One strategy against another | `Matchup` | ✅ done |
| A novice | `TabularProfile::uniform` | ✅ `src/games/extensive.rs:278` |
| A player who studied a little | 25-iteration average profile | ✅ done |
| How long luck hides the solver | `Matchup::hands_to_show` | ✅ done |
| The class of a variant | `SolvabilityClass` | ✅ done |

---

## Design

### `LadderRules` and `LadderGame`

`src/games/ladder.rs` (new, not feature-gated, like `leduc`,
`src/games/mod.rs:9`):

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LadderRules {
    pub ranks: u8,              // 2 or more
    pub copies: u8,             // cards of each rank, 1 or more
    pub board_cards: u8,        // 0 or 1
    pub ante: u32,
    pub small_bet: u32,
    pub big_bet: u32,
    pub max_bets_per_round: u8,
}

impl LadderRules {
    pub const fn kuhn() -> Self;
    pub const fn leduc() -> Self;
    pub fn with_ranks(self, ranks: u8) -> Self;   // one per dial
}

pub struct LadderGame { rules: LadderRules }

impl LadderGame {
    pub fn new(rules: LadderRules) -> Result<Self, PKError>;
    pub fn rules(&self) -> LadderRules;
}

impl ExtensiveGame for LadderGame { /* State, Action, InfoSet */ }
```

**Why a new game and not more fields on `LeducRules`.** `LeducRules` has
public fields and no `#[non_exhaustive]` (`src/games/leduc.rs:131-141`).
A new field breaks any downstream code that writes the struct in full. And
`LeducRank` is an enum of three (`src/games/leduc.rs:50-54`); a rank dial
needs a number. `LeducGame` stays as the game the oracle numbers are
pinned to.

**Chance by rank, not by card.** Leduc deals 30 ordered card pairs
(`src/games/leduc.rs:663-667`). `LadderGame` deals rank pairs with
weights. Thirteen ranks of four copies is then 169 deals, not 2,652. The
information sets already hold ranks only
(`docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md:295`), so nothing is
lost. The test for this is the Leduc rung: its information-set count must
be 288, the number pinned at `src/games/leduc.rs:832`.

**Why only one private card and at most one board card.** Two private
cards need a hand ranking with more than "pair or high card". That is a
new dial and a new kata. See Deferred.

### `GameSize`

`src/games/measure.rs` (new, not feature-gated; it needs no solver):

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameSize {
    pub info_sets: [usize; 2],
    pub decision_states: u64,
    pub chance_states: u64,
    pub terminal_states: u64,
}

impl GameSize {
    pub fn of<G: ExtensiveGame>(game: &G, state_limit: u64) -> Result<Self, PKError>;
    pub fn states(&self) -> u64;
}
```

**Why not make `GameTree` public.** `GameTree` holds every node in memory
and is shaped for the solvers (`src/analysis/tabular/tree.rs:22-25`).
Counting needs no storage beyond the set of information sets, and it must
be able to stop at a limit.

### `Matchup`

`src/games/measure.rs`:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matchup {
    pub edge: f64,     // mean result per hand for `hero`, seats averaged
    pub spread: f64,   // standard deviation of one hand's result
}

impl Matchup {
    pub const Z_95: f64 = 1.645;

    pub fn play<G: ExtensiveGame>(
        game: &G,
        hero: &TabularProfile<G::InfoSet>,
        villain: &TabularProfile<G::InfoSet>,
    ) -> Result<Self, PKError>;

    pub fn hands_to_show(&self, z: f64) -> Option<u64>;
}
```

`play` walks the tree twice, once per seat. Each walk sums `p × payoff`
and `p × payoff²` over the terminals. No sampling, so no seed and no
noise.

**Why hands-to-show and not a "luck percent".** A luck percent needs a
choice of what counts as luck, and people argue about that choice.
Hands-to-show is one formula over two numbers that the tree gives
exactly. It also answers the question the human asks: "how long before
the bot's edge is real money?" The luck-share measure is Deferred.

**Why no "chance the solver is ahead after N hands".** That needs the
normal distribution function, which `std` does not have. This EPIC adds
no dependency.

### `SolveCost`, `Solvability`, `SolvabilityClass`

`src/analysis/tabular/solvability.rs` (new, behind `tabular`,
`Cargo.toml:149`):

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolveCost {
    pub iterations: u64,
    pub states_visited: u64,
    pub reached: bool,          // false if the iteration cap came first
    pub gap: NashGap,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SolvabilityClass {
    pub cost: u8,               // power of ten of states_visited
    pub shelter: Option<u8>,    // power of ten of hands to show; None = never
}

#[derive(Clone, Debug, PartialEq)]
pub struct Solvability {
    pub size: GameSize,
    pub cost: SolveCost,
    pub versus_uniform: Matchup,
    pub versus_early: Matchup,
    pub mixed_share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolvabilityConfig {
    pub target: f64,            // exploitability in antes
    pub check_every: u64,
    pub max_iterations: u64,
    pub state_limit: u64,
}

impl Solvability {
    pub fn measure<G: ExtensiveGame + Clone>(
        game: &G,
        config: SolvabilityConfig,
    ) -> Result<Self, PKError>;

    pub fn class(&self) -> SolvabilityClass;
}
```

`SolvabilityClass` implements `Display` as `C6-H3`, or `C6-never`.

**One solver for every rung.** `measure` builds `Cfr` with one fixed
`CfrConfig` (`src/analysis/tabular/cfr.rs:64-69`). Which variant and
update order is set in item 3a, from the EPIC-128 tables. A deterministic
solver is required, so `ExternalSampling` is out
(`src/analysis/tabular/external_sampling.rs:75` takes a seed).

**Why powers of ten and no named bands.** There are no measured numbers
yet. A band called "bot-proof" written today would be a guess. Powers of
ten need no guess. Named bands, and what "optimal" means, wait for the
first table (Open decision 1, decided as option A).

### `examples/variant_ladder.rs`

Prints one Markdown table per dial. Rows are rungs. Columns are: rules,
information sets, states, iterations, states visited, edge and
hands-to-show against `Uniform`, the same against `Early`, mixed share,
class. Flags: `--dial ranks|copies|board|cap|bets|all`, `--target`,
`--state-limit`. It follows the shape of `examples/toy_bench.rs`.

The default ladder, one dial moved at a time from the Kuhn or Leduc rung:

| Dial | Rungs |
|---|---|
| `ranks` (from Kuhn) | 3, 4, 5, 6, 8, 13 |
| `copies` (from Leduc) | 2, 3, 4 |
| `board_cards` | Kuhn 0 and 1, Leduc 0 and 1 |
| `max_bets_per_round` (from Leduc) | 1, 2, 3, 4 |
| `small_bet` and `big_bet` (from Leduc) | 1 and 2, 2 and 4, 4 and 8 |

---

## Open decisions

1. **What "optimal" means.** The harness gives two axes. **Decided
   2026-12-24: option A.** Decide after the first table exists. Ship the
   two-part label with no named bands. Write the bands in
   `docs/EPIC-140_RESULTS.md` from real numbers (item 4d). The option not
   taken was to fix it now as "high cost, low hands-to-show".
2. **Who the novice is.** `Uniform` and `Early` are stand-ins. A profile
   fitted to real human play would be better. That needs data pkcore does
   not have. Deferred.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** Register EPIC-140 in `ROADMAP.md` (EPIC Numbering Policy)
  and `docs/BACKLOG.md`. Done with this draft.
- [x] **0b.** Read `PKError` and pick the variants to reuse.
  `InvalidBetSize` already covers a zero bet
  (`src/games/leduc.rs:395-401`). Decide whether "over budget" needs a new
  variant. A new variant on a public enum is a minor bump.
- [x] **0c.** Add `[[example]] name = "variant_ladder"` with
  `required-features = ["tabular"]`, beside `toy_bench`
  (`Cargo.toml:199-201`).
- [x] **0d.** `cargo check --no-default-features` and `make check-purity`
  stay green.

### Phase 1 — The game with dials

- [x] **1a.** `LadderRules`, its `kuhn()` and `leduc()` constructors, one
  `with_*` per dial, `Default`, `Display`.
- [x] **1b.** `LadderGame::new` rejects: `ranks < 2`, `copies == 0`,
  `board_cards > 1`, a zero bet or cap, a deck too small to deal, chips
  that do not fit in `u32`.
- [x] **1c.** `impl ExtensiveGame for LadderGame`, with chance by rank.
- [x] **1d.** Tests: the Kuhn rung has the same information-set count as
  `KuhnGame`; the Leduc rung has 288; chance weights sum to 1; payoffs are
  zero-sum; a tie splits the pot.
- [x] **1e.** Test: the solved Kuhn rung and solved `KuhnGame` have the
  same game value, and the same for the Leduc rung and `LeducGame`.
  `cargo test --features full --lib -- games::ladder`

### Phase 2 — Size and matchup

- [x] **2a.** `GameSize::of`, with the state limit.
- [x] **2b.** `Matchup::play` and `Matchup::hands_to_show`.
- [x] **2c.** Tests, see Test Plan.
  `cargo test --features full --lib -- games::measure`

### Phase 3 — The solvability row

- [x] **3a.** Pick the one solver configuration from the EPIC-128
  convergence tables. Record the choice and the reason in the module doc.
- [x] **3b.** `SolveCost` over `Convergence::until`
  (`src/analysis/tabular/convergence.rs:107`).
- [x] **3c.** `Solvability::measure`: size, then cost, then the two
  matchups, then the mixed share. The `Early` profile comes from a second
  solver run of 25 iterations.
- [x] **3d.** `SolvabilityClass` and its `Display`.
  `cargo test --features full --lib -- analysis::tabular::solvability`

### Phase 4 — The ladder and the first table

- [x] **4a.** `examples/variant_ladder.rs`.
- [x] **4b.** Run it. Write the output to `docs/EPIC-140_RESULTS.md` with
  the commit, the solver, the target and the state limit.
- [x] **4c.** Write what each dial did to each measure, in plain words.
  Name each rung that went over budget.
- [x] **4d.** *(Three bands are named. "Optimal" is deferred.)* With the developer, name the bands and say what "optimal"
  means, from the numbers in 4b (Open decision 1, option A).

### Phase 5 — Docs

- [x] **5a.** Bump `Cargo.toml` to `0.27.0` (new public API), then
  `cargo build`. Add the `CHANGELOG.md` entry under `## [0.27.0]`.
- [x] **5b.** Add the ladder to `.okf/modules/games.md`. Run
  `/okf:validate .okf --strict`.
- [x] **5c.** Flip the Status table. Write the "As built" section.

### Deferred

- **What "optimal" means.** Decided 2027-01-01: wait for bigger games. Only one
  rung is both costly and hidden. See the
  [results](../EPIC-140_RESULTS.md#no-optimal-yet).
- **Luck share by total variance.** Split the spread of a hand into the
  part from the deal and the part from the play. Needs chance outcomes
  with stable labels across the tree, which the trait does not give
  (`src/games/extensive.rs:157`).
- **Real variants by counting.** Information-set counts for hold'em, PLO,
  stud and razz from formulas, with no solving. A different kind of
  evidence, and a separate EPIC.
- **Two private cards**, more than one board card, pot-limit and no-limit
  betting, three or more players.
- **A novice fitted to human data.**
- **The sampling race along the ranks dial.** *Added 2026-12-28, from the
  measurements behind EPIC-141* (pkdocs
  [`cfr-sampling-reference.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/cfr-sampling-reference.md)
  § 3.7; a throwaway crate, not this game). On Leduc's rules with 3, 6 and 13
  ranks, the order of vanilla CFR and the sampling solvers turns over: with 3
  ranks vanilla leads from 10⁷ states, and with 13 it is behind external,
  chance and outcome sampling at 10⁹. Public chance sampling is not in front
  at any of the three. Two things follow for this EPIC, if the race is ever
  run on `LadderGame`. The default ladder moves `ranks` from the Kuhn rung,
  which has no board card; the race needs `ranks` moved from the Leduc rung.
  And `LadderGame` should override EPIC-141's `public_outcomes` when
  `board_cards` is 1. It deals by rank, so each branch of the board deal is
  its own public outcome. That method also gives the public deals the stable
  labels that "Luck share by total variance" above lacks.

---

## As built

Where the code differs from the plan above, the code is right.

1. **The version is `0.31.0`**, not `0.27.0`. Other work was released first.
2. **Item 0b: one new error**, `PKError::StateLimitReached`. No old one means "too
   big". `PKError` is `#[non_exhaustive]`, so this is a minor bump. A bad deck is
   `NotEnoughCards`, a second board card is `InvalidCardCount`, and a bad bet is
   `InvalidBetSize`.
3. **`LadderGame` uses `LeducAction`.** The betting is the same, so a second enum
   would say nothing new.
4. **`LadderGame` overrides `public_outcomes`**, which EPIC-141 added after this
   plan.
5. **The solver is alternating DCFR** (item 3a). On Leduc with the published bets
   it leads every other deterministic solver at each checkpoint. Alternating CFR+ is
   ahead on Kuhn, and the cost is in the big rungs.
6. **The target is 0.0001 antes.** At 0.001 the 13-rank rung stops at 25
   iterations, which is the `Early` player itself, so the cell said "never".
7. **`spread` leaves out the seat.** It is the luck inside each seat, averaged. The
   test plan asks for a spread of zero in a game with one fixed end, and there the
   two seats get opposite results.
8. **`Early` is a fixed 25 iterations**, so it is a weaker player in a bigger game.
   See the results for what that does to the table.
9. **`SolveCost::measure` is public.** It gives the cost with no matchups.
10. **The example prints `over budget` cells**, and counts up to ten times the
    state limit. The default rungs never need it. Use `--state-limit 5000` to see
    it.
11. **The class uses `Early`, not `Uniform`.** Decided 2027-01-01, from the first
    table. Against `Uniform` every game was `H1` or `H2`, so the label said
    nothing. Against `Early` the labels go from `H4` to `H7`.

## Test Plan

- `ladder_kuhn_rung_matches_kuhn_info_sets` — the dials can express Kuhn.
- `ladder_leduc_rung_has_288_info_sets` — chance by rank loses nothing
  (`src/games/leduc.rs:832`).
- `ladder_rungs_have_the_value_of_the_named_games` — same game, not just
  the same size.
- `ladder_rejects_a_deck_too_small_to_deal` — `ranks 2, copies 1,
  board 1` has two cards for three slots.
- `ladder_tie_splits_the_pot` — both players hold the same rank.
- `size_counts_the_coin_game_by_hand` — a game small enough to count on
  paper.
- `size_stops_at_the_state_limit` — returns an error, does not hang.
- `matchup_of_a_profile_with_itself_has_zero_edge` — seats averaged.
- `matchup_edge_is_antisymmetric` — `play(a, b).edge == -play(b, a).edge`.
- `matchup_spread_of_a_fixed_result_is_zero` — a game with one terminal.
- `hands_to_show_is_none_without_an_edge` — zero and negative edge.
- `hands_to_show_by_hand` — `edge 0.1, spread 1.0` gives 271.
- `solved_profile_does_not_lose_to_uniform` — edge is at least minus the
  target.
- `solve_cost_is_repeatable` — two runs give equal `SolveCost`.
- `solve_cost_reports_a_missed_target` — `reached` is false at the cap.
- `class_displays_as_cost_and_shelter` — `C6-H3` and `C6-never`.
- Doc tests on every public function and method, as `CLAUDE.md` requires.

## Key Files

| File | Role |
|---|---|
| `src/games/ladder.rs` | new: `LadderRules`, `LadderGame` |
| `src/games/measure.rs` | new: `GameSize`, `Matchup` |
| `src/games/mod.rs` | two `pub mod` lines |
| `src/analysis/tabular/solvability.rs` | new: `SolveCost`, `Solvability`, `SolvabilityClass` |
| `src/analysis/tabular/mod.rs` | one `pub mod` line |
| `examples/variant_ladder.rs` | new: the table |
| `Cargo.toml` | the `[[example]]` entry; version `0.27.0` |
| `docs/EPIC-140_RESULTS.md` | new: the first measured table |
| `CHANGELOG.md`, `ROADMAP.md`, `docs/BACKLOG.md`, `.okf/modules/games.md` | docs |

## Reuse (do NOT recreate)

- `src/games/extensive.rs:114` — `ExtensiveGame`. `LadderGame` implements
  it. Every measure is generic over it.
- `src/games/extensive.rs:278` — `TabularProfile::uniform`, the novice.
- `src/games/extensive.rs:598` — `BestResponse::nash_gap`.
- `src/analysis/tabular/convergence.rs:107` — `Convergence::until`. Do not
  write a second run-until-target loop.
- `src/analysis/tabular/cfr.rs:94` — `Cfr`. Do not write a solver.
- `src/games/leduc.rs:418-520` — the betting-round logic to model the
  ladder's rounds on. Read it; do not call into its private state.
- `examples/toy_bench.rs` — the table printing and flag parsing shape.

## Compatibility

- **Preserves** every existing public type, every Kuhn and Leduc test, the
  default build, and the `tabular` opt-in.
- **Adds** `games::ladder`, `games::measure`,
  `analysis::tabular::solvability`, one example, and maybe one `PKError`
  variant (item 0b). A minor bump: `0.27.0`.
- **Breaks** nothing.

## Dependencies

- **Blocks:** nothing.
- **Built on:** EPIC-127 (`ExtensiveGame`, best response), EPIC-128 (the
  tabular solvers and `Convergence`).
- **Related:** EPIC-131 (the fast engine would raise the state budget),
  EPIC-90 (superuser countermeasures, the other half of "humans worried
  about bots"), EPIC-141 (the sampling solvers; see Deferred, "The sampling
  race along the ranks dial").

## Verification

```bash
make lint
cargo test --features full --lib -- games::ladder
cargo test --features full --lib -- games::measure
cargo test --features full --lib -- analysis::tabular::solvability
cargo test --features full --doc -- ladder measure solvability
make check-purity
cargo run --features full --example variant_ladder
cargo run --features full --example variant_ladder -- --dial ranks
```

Exit criteria:

1. `variant_ladder` prints one table per dial. Each row has a size, a
   cost or "over budget", two hands-to-show cells, and a class.
2. The Kuhn rung and the Leduc rung match `KuhnGame` and `LeducGame` in
   information-set count and game value.
3. Two runs print the same bytes.
4. `docs/EPIC-140_RESULTS.md` holds the table and says, per dial, which
   way each measure moved.
5. No existing test changed. `make check-purity` is green. No new
   dependency in `Cargo.toml`.
