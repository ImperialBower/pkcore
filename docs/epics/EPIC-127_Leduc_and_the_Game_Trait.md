# EPIC-127: Leduc Poker and the Game Trait (LEDUC)

> **Provenance.** Drafted 2026-12-24 against pkcore `main` @ `682f4ddf`
> (`0.25.4`, `Cargo.toml:4`). It comes from the gap analysis in
> [`ANALYSIS_Noam_Brown_Poker_Solver.md`](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md),
> which compared pkcore with `noambrown/poker_solver` @ `6a10442`. The rules
> of Leduc and the best-response method come from the literature listed
> under [References](#references). `ps:` marks a path inside that repo.
> The Rust blocks are the sketches from before the build. The code is the
> authority.

## Summary

- **Builds:** Leduc poker as a second toy game, and one small trait,
  `ExtensiveGame`, that Kuhn and Leduc both implement. With it comes one
  exact best-response routine that works for any game behind the trait.
- **Why:** pkcore has one toy game and it is wired to one solver. `KuhnCfr`
  can only solve Kuhn (`src/games/kuhn.rs:827`). Its best response lists all
  64 pure policies (`src/games/kuhn.rs:1075`), which does not scale past
  Kuhn. Leduc is the next game every CFR paper uses, and EPIC-131 already
  needs it for its tests (`docs/epics/EPIC-131_Vectorised_Engine.md:176-177`).
- **Shape:** the trait describes a game as states, chance outcomes, actions,
  information sets and payoffs. Nothing in it knows about cards. Kuhn gets a
  thin adapter. Leduc is new code. Best response is written once, against
  the trait.
- **Proves it:** the Kuhn analytic equilibrium has zero exploitability
  through the new generic routine, and the routine agrees with the old
  64-policy one. Leduc's information-set count and payoffs are pinned by
  tests.
- **Status:** Complete in `0.26.0`. [As built](#as-built) lists where the
  code differs from the sketches.

---

## Context

**One toy game, one fixed solver.** `src/games/kuhn.rs` holds the whole of
Kuhn poker: the state (`KuhnState`, `src/games/kuhn.rs:330`), the closed-form
equilibrium (`KuhnStrategy::gto`, `:664`), and a vanilla CFR trainer
(`KuhnCfr`, `:827`, `train` at `:878`). The module is not feature-gated
(`src/games/mod.rs:7`). The trainer walks Kuhn's own types. It cannot be
pointed at another game.

**No shared game abstraction.** There is no `trait` in `src/games/` or in
`src/analysis/gto/`. `KuhnCfr` and the hold'em `Solver`
(`src/analysis/gto/solver.rs:634`) are two separate implementations of CFR.
A fix in one does not reach the other.

**Best response by brute force.** `KuhnStrategy::best_response_value`
enumerates all `2^6 = 64` pure policies (`src/games/kuhn.rs:1073-1076`).
That is correct and easy to read. It is also the reason no bigger game can
reuse it.

**Two meanings of "exploitability".** `KuhnCfr::exploitability` is the
**sum** of the two best-response values (`src/games/kuhn.rs:963-966`). The
hold'em solver reports **half the gap** (`src/analysis/gto/solver.rs:1086-1089`).
The numbers differ by a factor of two for the same quality of strategy.

**No Leduc.** A search for `leduc` in `src/`, `tests/` and `examples/` finds
nothing. The only mentions are in EPIC-131, which plans to test the new
engine on "Kuhn poker (3 cards) and Leduc (6 cards, two rounds) via a tiny
adapter" (`docs/epics/EPIC-131_Vectorised_Engine.md:176-177`). That adapter
needs a Leduc to adapt.

**The compared repo has both.** `noambrown/poker_solver` defines Kuhn and
Leduc behind one informal game interface and runs every algorithm on both
(`ps:python/src/games/kuhn.py`, `ps:python/src/games/leduc.py`,
`ps:python/src/cli/run_exploitability.py:91-94`). Its Leduc uses
bets of 1 and 2 (`ps:python/src/games/leduc.py:71`), half the size of the
published game. See [Scope](#scope).

### What this EPIC explicitly does NOT do

- It adds **no solver**. CFR, CFR+, DCFR, Monte Carlo CFR and Fictitious
  Play over the trait are EPIC-128.
- It does **not** change the hold'em solver in `src/analysis/gto/`. That
  solver does not implement the trait. A river spot has about a thousand
  hands per player; a table keyed by information set is the wrong shape for
  it. EPIC-131 owns that engine.
- It does **not** change what `KuhnCfr`, `KuhnStrategy` or `KuhnState` do,
  or what `KuhnCfr::exploitability` returns.
- It does **not** add three-player Kuhn, Rhode Island hold'em, or any other
  toy game.

---

## Status

| Component | Status |
|---|---|
| `ExtensiveGame` trait and `Turn` (`src/games/extensive.rs`) | Complete (`0.26.0`) |
| `KuhnGame` adapter over the existing Kuhn types | Complete (`0.26.0`) |
| `LeducRules`, `LeducState`, `LeducGame` (`src/games/leduc.rs`) | Complete (`0.26.0`) |
| `TabularProfile` (a strategy keyed by information set) | Complete (`0.26.0`) |
| `BestResponse` and `NashGap`, generic over the trait | Complete (`0.26.0`) |
| `examples/leduc_tree.rs` | Complete (`0.26.0`) |
| Ontology rows, OKF concept, ROADMAP row | Complete (`0.26.0`) |

---

## Goals

- One **`ExtensiveGame`** trait small enough to read in a minute.
- **Leduc** with its rules as data (`LeducRules`), so the published game and
  the half-bet game are both one constructor away.
- One **exact best response** for any two-player zero-sum game behind the
  trait. It must respect hidden information: one choice per information
  set, not one per state.
- One **named result**, `NashGap`, that carries both conventions so no
  reader has to guess which one a number is.
- **No behaviour change** for today's Kuhn users.

## Scope

The rules the code must obey.

**Leduc (Southey et al. 2005).**

- The deck has six cards: two Jacks, two Queens, two Kings. Suits do not
  matter.
- Two players. Each antes one chip. Each gets one private card.
- Round one: betting with a fixed bet size. Then one public card is dealt.
  Round two: betting with a bigger fixed bet size.
- At most two bets in a round: one bet and one raise.
- Player 0 acts first in both rounds.
- At showdown a private card that pairs the public card wins. If neither or
  both pair, the higher private card wins. Equal cards split the pot.
- `LeducRules::southey()` is ante 1, bets 2 and 4. This is the published
  game.
- `LeducRules::half_bet()` is ante 1, bets 1 and 2. This is the game the
  compared repo solves. It exists so EPIC-128 can check pkcore's numbers
  against that repo's numbers on the same game.

**The trait.**

- A state is exactly one of: a chance node, a decision node for player 0 or
  1, or terminal.
- Chance outcomes carry probabilities that sum to 1.
- Payoffs are net chips for each player. They sum to zero.
- Two states of one player are in the same information set if and only if
  that player cannot tell them apart. The game supplies the key.
- The games are perfect-recall. The best-response routine relies on it and
  says so in its docs.

**Best response.**

- The responder picks one action per information set. The choice maximises
  value summed over every state in the set, each weighted by the chance and
  opponent probability of reaching it.
- `NashGap::nash_conv` is `br_0 + br_1` for a zero-sum game (the gain of
  both responders added). `NashGap::exploitability` is half of that.
  `KuhnCfr::exploitability` (`src/games/kuhn.rs:963`) equals `nash_conv`.
  The hold'em solver's number equals `exploitability`.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A game in extensive form | `trait ExtensiveGame` | ✅ done |
| Whose turn it is | `enum Turn { Chance, Player(usize), Terminal }` | ✅ done |
| What a player knows | `ExtensiveGame::InfoSet` | ✅ done |
| Kuhn poker | `KuhnState` (`src/games/kuhn.rs:330`) | ✅ done |
| Kuhn as an `ExtensiveGame` | `KuhnGame` | ✅ done |
| Leduc rules | `LeducRules` | ✅ done |
| Leduc position | `LeducState` | ✅ done |
| A strategy for a whole game | `TabularProfile<I>` | ✅ done |
| Best response | `BestResponse` | ✅ done |
| Distance from equilibrium | `NashGap` | ✅ done |

---

## Design

### `ExtensiveGame` (`src/games/extensive.rs`, new)

```rust
/// Whose move it is at a state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Turn {
    Chance,
    Player(usize),
    Terminal,
}

/// A two-player zero-sum game in extensive form with perfect recall.
pub trait ExtensiveGame {
    type State: Clone;
    type Action: Copy + Eq + std::fmt::Debug;
    type InfoSet: Clone + Ord + std::fmt::Debug;

    fn root(&self) -> Self::State;
    fn turn(&self, state: &Self::State) -> Turn;

    /// Child states of a chance node, each with its probability.
    fn chance_outcomes(&self, state: &Self::State) -> Vec<(Self::State, f64)>;

    /// Legal actions at a decision node, in a fixed order.
    fn legal_actions(&self, state: &Self::State) -> Vec<Self::Action>;

    fn apply(&self, state: &Self::State, action: Self::Action) -> Result<Self::State, PKError>;

    /// What `player` knows at `state`.
    fn info_set(&self, state: &Self::State, player: usize) -> Self::InfoSet;

    /// Net chips for player 0 and player 1 at a terminal state.
    fn payoff(&self, state: &Self::State) -> Result<[f64; 2], PKError>;
}
```

Why this shape.

- **`InfoSet: Ord`, not `Hash`.** Tables keyed by information set are
  `BTreeMap`s. Iteration order is then fixed, so two runs give the same
  bits. The hold'em solver learned this the hard way: hash-set order made
  `solve()` differ from run to run until `0.20.9`
  (`docs/TECHNICAL_DEBT.md:460`).
- **Chance returns child states, not actions.** A deal is not a player
  action. Keeping it out of `Action` means `KuhnAction`
  (`src/games/kuhn.rs:93`) is reused as it is, with no "deal" case added.
- **`payoff` is `f64`.** Kuhn's `payoff` returns `[i32; 2]`
  (`src/games/kuhn.rs:538`). A split pot in the half-bet Leduc can be half a
  chip, so the trait cannot use integers.
- **`Result` on `apply` and `payoff`.** Library code does not panic.
  `KuhnState::apply` already returns `Result` (`src/games/kuhn.rs:493`).
- **No `num_players`.** Two, by definition. Three-player games are a
  different problem (CFR has no guarantee there) and a different EPIC.

### `KuhnGame` (`src/games/kuhn.rs`, added)

```rust
/// Kuhn poker as an `ExtensiveGame`. The deal is the root chance node.
#[derive(Clone, Copy, Debug, Default)]
pub struct KuhnGame;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KuhnNode {
    Deal,
    Dealt(KuhnState),
}

impl ExtensiveGame for KuhnGame {
    type State = KuhnNode;
    type Action = KuhnAction;
    type InfoSet = KuhnInfoSet;
    // ...
}
```

`KuhnState::new` takes the two cards (`src/games/kuhn.rs:351`), so today a
Kuhn state always starts after the deal. The adapter adds the one chance
node in front. `KuhnInfoSet` needs `Ord`; item 1b adds the derive.

### Leduc (`src/games/leduc.rs`, new)

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum LeducRank { Jack, Queen, King }

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum LeducAction { Check, Bet, Call, Raise, Fold }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LeducRules {
    pub ante: u32,
    pub small_bet: u32,
    pub big_bet: u32,
    pub max_bets_per_round: u8,
}

impl LeducRules {
    pub const fn southey() -> Self;    // 1, 2, 4, 2
    pub const fn half_bet() -> Self;   // 1, 1, 2, 2
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeducState { /* private cards, public card, rounds, chips in */ }

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct LeducInfoSet { /* own rank, public rank if dealt, action history */ }

#[derive(Clone, Copy, Debug)]
pub struct LeducGame { rules: LeducRules }

impl LeducGame {
    pub fn new(rules: LeducRules) -> Result<Self, PKError>;
}
```

- **Rules as data.** The compared repo fixes bets at 1 and 2. The
  literature uses 2 and 4. Both are needed: the first to compare numbers,
  the second to compare with papers. A struct with two constructors costs
  less than two games.
- **Ranks, not cards, in the information set.** The two Jacks are the same
  card to a player. The deal still draws from six physical cards so the
  probabilities are right: a pair in the hole is impossible to hold, but
  the public card can match.
- **Five named actions.** `KuhnAction` names `Check`, `Bet`, `Call` and
  `Fold` separately (`src/games/kuhn.rs:93-98`). Leduc follows it and adds
  `Raise`. `legal_actions` returns only the ones that are legal: `Check` and
  `Bet` when nothing is owed; `Fold`, `Call` and, under the cap, `Raise`
  when a bet is owed.
- **`LeducGame::new` returns `Result`.** A zero bet or a zero cap is not a
  game.

### `TabularProfile` and best response (`src/games/extensive.rs`)

```rust
/// A behaviour strategy: for each information set, one probability per
/// legal action, in `legal_actions` order.
#[derive(Clone, Debug, Default)]
pub struct TabularProfile<I: Ord> {
    probs: BTreeMap<I, Vec<f64>>,
}

impl<I: Ord + Clone> TabularProfile<I> {
    pub fn set(&mut self, info_set: I, probs: Vec<f64>) -> Result<(), PKError>;
    pub fn get(&self, info_set: &I) -> Option<&[f64]>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

/// How far a profile is from equilibrium.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NashGap {
    /// Value the best responder gets as player 0, then as player 1.
    pub best_response: [f64; 2],
    /// `best_response[0] + best_response[1]` for a zero-sum game.
    pub nash_conv: f64,
    /// `nash_conv / 2`.
    pub exploitability: f64,
}

pub struct BestResponse;

impl BestResponse {
    /// Value of the best pure reply by `player` to `profile`.
    pub fn value<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
        player: usize,
    ) -> Result<f64, PKError>;

    /// The reply itself, as a profile that plays one action with probability 1.
    pub fn strategy<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
        player: usize,
    ) -> Result<TabularProfile<G::InfoSet>, PKError>;

    pub fn nash_gap<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
    ) -> Result<NashGap, PKError>;
}
```

- **How it works.** Pass one walks the tree and groups the responder's
  states by information set, each with the probability that chance and the
  opponent reach it. Pass two works from the leaves up: at each information
  set it sums, over the states in the set, reach times the value of each
  action, and keeps the best action. With perfect recall the choice at a
  set does not depend on choices above it, so one bottom-up pass is exact.
- **Why not keep the 64-policy enumeration.** Leduc has hundreds of
  information sets. `2^n` policies is not an option.
- **A missing information set is an error, not "uniform".** The hold'em
  solver treats missing profile entries as uniform and that is logged as a
  fail-open defect (`docs/TECHNICAL_DEBT.md:465`). The new code does not
  repeat it. `TabularProfile::set` rejects rows that do not sum to 1.
- **`strategy` is public.** Fictitious Play in EPIC-128 needs the reply, not
  only its value. The hold'em solver keeps its best response private
  (`src/analysis/gto/solver.rs:1388`), which is why nothing else can use it.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** Re-read Southey et al. 2005 and one second source. Confirm the
  Leduc rules in [Scope](#scope): ante, bet sizes, cap, who acts first, how
  ties pay. Record the two sources under [References](#references).
- [x] **0b.** Confirm the published game value of Leduc for player 0 and
  record it with its source. It is used as a check in EPIC-128, not here.
  **Value: −0.085606424078** chips a hand for player 0, `southey()` rules
  (Lanctot et al. 2017, sequence-form linear programming).
- [x] **0c.** Decide the module path. Default: `src/games/extensive.rs` and
  `src/games/leduc.rs`, ungated, beside `kuhn` (`src/games/mod.rs:7`).
  Run `make check-purity` after 1a to confirm the lean build is still pure.

### Phase 1 — The trait and the Kuhn adapter

- [x] **1a.** Add `Turn` and `ExtensiveGame` in `src/games/extensive.rs`.
  Doc test: a two-state coin-flip game written inline implements the trait.
- [x] **1b.** Derive `Ord, PartialOrd` on `KuhnCard`, `KuhnAction`,
  `KuhnHistory` and `KuhnInfoSet` (`src/games/kuhn.rs:56`, `:93`, `:138`,
  `:265`). Additive.
- [x] **1c.** Add `KuhnNode` and `KuhnGame`. Tests in
  `games__kuhn__game_tests`: the root is a chance node with six outcomes of
  probability 1/6; every terminal payoff equals `KuhnState::payoff`
  (`src/games/kuhn.rs:538`) as `f64`.
- [x] **1d.** `cargo test --features full --lib -- games::kuhn` is green.

### Phase 2 — Profile and best response

- [x] **2a.** Add `TabularProfile`. Tests: `set` rejects a row whose length
  is wrong or whose sum is not 1 within `1e-9`; `get` returns what was set.
- [x] **2b.** Add `From<&KuhnStrategy> for TabularProfile<KuhnInfoSet>`,
  built from `KuhnStrategy::action_probs` (`src/games/kuhn.rs:691`).
- [x] **2c.** Add `BestResponse` and `NashGap`. Tests:
  `kuhn_analytic_equilibrium_has_zero_nash_conv` for `alpha` in
  `{0, 1/6, 1/3}`; `generic_best_response_matches_the_enumeration` compares
  with `KuhnStrategy::best_response_value` (`src/games/kuhn.rs:1073`) on the
  uniform strategy and on ten fixed mixed strategies.
- [x] **2d.** Test `nash_gap_carries_both_conventions`: `nash_conv` equals
  `KuhnCfr::exploitability()` after 1,000 iterations, and `exploitability`
  is half of it.
- [x] **2e.** Test `a_profile_with_a_missing_info_set_is_an_error`.

### Phase 3 — Leduc

- [x] **3a.** Add `LeducRank`, `LeducAction`, `LeducRules`. Tests:
  `southey` and `half_bet` hold the documented numbers; `LeducGame::new`
  rejects a zero bet and a zero cap.
- [x] **3b.** Add `LeducState`, `LeducInfoSet`, `LeducGame`. Tests, one
  scenario each: the deal has 30 ordered outcomes of probability 1/30; the
  public card has four outcomes of probability 1/4; a third raise in a round
  is not legal; check-check ends round one; fold pays the pot to the other
  player; a paired card beats a higher unpaired card; equal ranks split.
- [x] **3c.** Test `leduc_payoffs_sum_to_zero_at_every_terminal`, by full
  enumeration, for both rule sets.
- [x] **3d.** Test `leduc_info_set_count_is_pinned`: count the information
  sets by enumeration, assert the number, and record it here. The count is
  the same for both rule sets (bet size does not change the tree's shape).
  **Count: 288**, or 144 for each player. Round one: 3 ranks × 6 betting
  spots = 18. Round two: 3 private ranks × 3 public ranks × 5 ways through
  round one × 6 spots = 270. OpenSpiel says 936 because its default tells
  suits apart: 6 × 6 + 6 × 5 × 5 × 6.
- [x] **3e.** Test `leduc_uniform_profile_is_exploitable`: the uniform
  profile has `nash_conv > 0`, and `BestResponse::strategy` returns one
  action per information set.
- [x] **3f.** `cargo test --features full --lib -- games::leduc` is green.

### Phase 4 — Example and records

- [x] **4a.** Add `examples/leduc_tree.rs`, the twin of
  `examples/kuhn_tree.rs`: print the rules, the information-set count, and
  the uniform profile's `NashGap`.
- [x] **4b.** Add `games::leduc` and `games::extensive` to the
  `[[not-this-kernel]]` list in `pkcore.ontology.toml`, beside the
  `games::kuhn` entry (`pkcore.ontology.toml:33-35`). They are toy games,
  not table rules. Run `make ontology`.
- [x] **4c.** Add the trait and Leduc to `.okf/modules/games.md`. Run
  `/okf:validate .okf --strict`.
- [x] **4d.** Bump the version (minor: new public API), add the
  `CHANGELOG.md` entry, flip this document's Status rows and the ROADMAP row.

---

## Test Plan

- `kuhn_game_root_is_a_six_way_deal` — the adapter's chance node is right.
- `kuhn_game_payoffs_match_kuhn_state` — the adapter changes no payoff.
- `kuhn_analytic_equilibrium_has_zero_nash_conv` — the generic routine
  agrees with the closed form.
- `generic_best_response_matches_the_enumeration` — new code agrees with
  old code on Kuhn.
- `nash_gap_carries_both_conventions` — the factor of two is pinned.
- `a_profile_with_a_missing_info_set_is_an_error` — no fail-open.
- `leduc_deal_has_thirty_outcomes`, `leduc_public_card_has_four_outcomes` —
  chance is right.
- `leduc_third_raise_is_not_legal`, `leduc_check_check_ends_the_round`,
  `leduc_fold_pays_the_other_player`, `leduc_pair_beats_high_card`,
  `leduc_equal_ranks_split` — one rule each.
- `leduc_payoffs_sum_to_zero_at_every_terminal` — zero-sum, both rule sets.
- `leduc_info_set_count_is_pinned` — the tree has the expected size.
- `leduc_uniform_profile_is_exploitable` — best response works on Leduc.

Every public function also gets a doc test, as `CLAUDE.md` requires.

## Key Files

| File | Role |
|---|---|
| `src/games/extensive.rs` | the trait, `Turn`, `TabularProfile`, `BestResponse`, `NashGap` (new) |
| `src/games/leduc.rs` | Leduc (new) |
| `src/games/kuhn.rs` | `KuhnGame`, `KuhnNode`, four `Ord` derives, one `From` (edit) |
| `src/games/mod.rs` | two `pub mod` lines (edit) |
| `examples/leduc_tree.rs` | the demo (new) |
| `pkcore.ontology.toml` | two `not-this-kernel` rows (edit) |
| `.okf/modules/games.md` | the trait and Leduc (edit) |

## Reuse (do NOT recreate)

- `src/games/kuhn.rs:330-586` — `KuhnState` and its rules. The adapter
  wraps them. It does not copy them.
- `src/games/kuhn.rs:664` — `KuhnStrategy::gto`, the closed-form
  equilibrium. It is the oracle for Phase 2.
- `src/games/kuhn.rs:1073` — the 64-policy best response. Keep it. It is
  the independent check on the new routine.
- `src/lib.rs:571` — `PKError`. Add variants only if no existing one fits.
- `examples/kuhn_tree.rs` — the layout for `leduc_tree.rs`.

## Compatibility

- **Preserves** every existing Kuhn type, function and number.
  `KuhnCfr::exploitability` still returns the sum.
- **Adds** two modules, one trait, about ten public types, four derives on
  Kuhn types, one example.
- **Breaks** nothing. A minor version bump.
- The new modules are pure: no I/O, no randomness, no new dependency.
  `make check-purity` must stay green.

## Dependencies

- **Blocks:** EPIC-128 (the algorithms run on this trait). It also supplies
  the Leduc that EPIC-131's test plan needs
  (`docs/epics/EPIC-131_Vectorised_Engine.md:176-177`).
- **Built on:** EPIC-17 (Kuhn).
- **Supplement:** [EPIC-127a](EPIC-127a_Leduc_Web.md), a Leduc trainer page.
- **Related:** EPIC-79d (adversarial Kuhn in the mental-poker work uses the
  Kuhn types; they do not change), EPIC-130 (block decision 3, "oracle,
  never source", `docs/epics/EPIC-130_Reference_Spot.md:214-220`: this EPIC
  takes Leduc's rules from the paper, not from the compared repo's code).

## Verification

```bash
make lint
cargo test --features full --lib -- games::extensive
cargo test --features full --lib -- games::kuhn
cargo test --features full --lib -- games::leduc
cargo test --features full --doc -- games::
cargo run --features full --example leduc_tree
make check-purity
make ontology
```

Exit criteria:

1. Kuhn and Leduc both implement `ExtensiveGame`, and one
   `BestResponse::nash_gap` call works on both.
2. The Kuhn analytic equilibrium has `nash_conv < 1e-12` through the
   generic routine.
3. The generic routine and the 64-policy routine agree within `1e-12` on
   every Kuhn test strategy.
4. Leduc's information-set count is pinned by a test and written in this
   document.
5. No existing Kuhn test changed. `make lint` and `make check-purity` are
   green.

---

## As built

Where the code differs from the sketches, and why.

- **`info_set` returns a `Result`.** Before the deal a player holds no card, so
  there is no information set to return.
- **`TabularProfile::set` cannot see a row that is too long or too short.** It
  does not know the game. It rejects an empty row. `BestResponse` rejects a
  row that does not match the legal actions.
- **Added `TabularProfile::uniform` and `iter`.** The tests and the example
  need them. The length of the uniform profile is the information-set count.
- **`BestResponse` checks perfect recall.** Every state in a set must have the
  same previous set and action of the responder. If not, it returns
  `PKError::Misaligned`.
- **`KuhnCard` already had `Ord`.** Item 1b added it to the other three types.

Checks against other programs, uniform profile:

| Game | pkcore `nash_conv` | Other program |
|---|---|---|
| Kuhn | 11/12 | OpenSpiel: 11/12 |
| Leduc, `southey()` | 4.747222 | OpenSpiel: 4.747222 |
| Leduc, `half_bet()` | 2.898611 | `poker_solver`: 1.449306, which is half |

## Risks

1. **The trait is too small for the hold'em solver.** That is by design. If
   a later EPIC wants one trait for both, it will need a public-state view
   and range vectors. That is EPIC-131's shape, not this one.
2. **`Vec` returns allocate on every call.** Acceptable for games this
   size. EPIC-128 measures it. If it hurts, the trait can gain
   `*_into(&mut Vec)` twins without breaking callers.
3. **Leduc rules differ between sources.** Bet sizes do (2/4 against 1/2).
   Item 0a settles the rest before any code.
4. **Scope creep into solvers.** The trait makes a solver easy to start.
   It belongs in EPIC-128.

## References

- Kuhn, H. W. (1950). *A simplified two-person poker.* Contributions to the
  Theory of Games.
- Southey, F., et al. (2005). *Bayes' Bluff: Opponent Modelling in Poker.*
  UAI. Defines Leduc hold'em. <https://arxiv.org/abs/1207.1411>
- OpenSpiel, `leduc_poker.h` and `exploitability_test.py`. The second source
  for the rules, and for the uniform profile's NashConv.
  <https://github.com/google-deepmind/open_spiel>
- Lanctot, M., et al. (2017). *A Unified Game-Theoretic Approach to Multiagent
  Reinforcement Learning.* NeurIPS. Gives the value of Leduc.
  <https://arxiv.org/abs/1711.00832>
- Zinkevich, M., et al. (2007). *Regret Minimization in Games with
  Incomplete Information.* NeurIPS. Defines exploitability for these games.
- Johanson, M., et al. (2011). *Accelerating Best Response Calculation in
  Large Extensive Games.* IJCAI.
- `noambrown/poker_solver` @ `6a10442` (MIT). Compared in
  [`ANALYSIS_Noam_Brown_Poker_Solver.md`](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md).
  Used as an oracle for numbers. Not a source for code.
