# EPIC-127a: Leduc in the Browser (LEDUC-WEB)

> **Renamed 2026-12-26.** `pkleduc-web` is now `pktoy-leduc`, and `pkkuhn-web`
> is now `pktoy-kuhn`. The text below keeps the old names.
>
> **Moved 2026-12-28.** Both were moved into
> [`pktoy`](https://github.com/ImperialBower/pktoy), and the old repositories
> are archived. The Leduc code is in `games/leduc/`, its pages in `www/leduc/`.

> **Provenance.** Drafted 2026-12-24 against pkcore branch `EPIC-127` @
> `baeccdf2` (`0.26.0`) and `pkkuhn-web` @ `c853b72`. `kw:` marks a path
> inside the sibling repo `pkkuhn-web`. The code goes in a new sibling repo,
> `pkleduc-web`. This document stays in pkcore, because the app exists to show
> pkcore. No Rust in this document has been compiled. Every Rust block is a
> sketch.
>
> **Not part of the current goal.** This EPIC serves no deliverable in
> [`GOALS.md`](GOALS.md). Phases 3 and 4 need solver work that is part of D-2.

## Summary

- **Builds:** `pkleduc-web`, a one-page Leduc trainer in the browser. You play
  either seat against a pkcore strategy, see what that strategy does with your
  hand, and watch the strategy learn. It is `pkkuhn-web` for Leduc.
- **Why:** Leduc now exists in pkcore (EPIC-127), but only a terminal example
  shows it. Kuhn has a page that anyone can open.
- **Shape:** the same as `pkkuhn-web`: a thin Rust shim, JSON across the
  boundary, one HTML page, Playwright tests. One part is new. Kuhn has a
  formula for perfect play and Leduc does not, so the opponent is a strategy
  that pkcore trains in a Web Worker.
- **Proves it:** a Playwright suite plays hands to every kind of ending, and a
  check that the page's scores equal the numbers pkcore pins in its own tests.
- **Status:** Complete (2026-12-24, on pkcore `0.26.0`), released as `v0.2.0`. Now
  live in `pktoy` at <https://imperialbower.github.io/pktoy/leduc/>.

---

## Context

**What `pkkuhn-web` is.** One Rust file of 444 lines and one HTML file of
1,579 lines, with 134 Playwright tests. It exports seven functions:
`deal`, `apply_action`, `gto_action`, `p0_hint`, `full_strategy_table`,
`run_cfr` and `exploitability_at` (`kw:src/lib.rs:154`, `:185`, `:254`,
`:299`, `:340`, `:383`, `:434`). Each takes numbers and strings and returns a
JSON string. The Rust side keeps no state: `apply_action` replays the hand from
the start on each call (`kw:src/lib.rs:203-213`).

**What the page has.**

| Feature | Where |
|---|---|
| Play a hand, with wins, losses and chips | `kw:www/index.html:742-770` |
| Play as either seat | `kw:www/index.html:737-738` |
| The opponent's probabilities after it acts | `kw:www/index.html:776` |
| Your own best probabilities after you act | `kw:www/index.html:782` |
| A slider that changes the strategy | `kw:www/index.html:793` |
| A table of the strategy at all 12 information sets | `kw:www/index.html:804` |
| A CFR panel: run, step, and compare with the exact answer | `kw:www/index.html:816-833` |

**What pkcore gives today.** `LeducGame` has the rules
(`src/games/leduc.rs:373`). `TabularProfile` holds a strategy and can build
the random one (`src/games/extensive.rs:251`, `:278`). `BestResponse` finds
the best reply, and `NashGap` says how far a strategy is from perfect
(`src/games/extensive.rs:513`, `:447`).

**Three ways Leduc is not Kuhn.**

1. **There is no formula.** `KuhnStrategy::gto` is a closed form
   (`src/games/kuhn.rs:665`). The Kuhn page uses it for the opponent, the
   hint, the slider and the "Nash" column. Leduc has nothing like it. Someone
   must solve the game first.
2. **pkcore cannot solve it yet.** `KuhnCfr` plays Kuhn only. CFR over
   `ExtensiveGame` is EPIC-128, and it is planned, not built.
3. **It is bigger.** Leduc has 288 information sets, not 12, and 5,520
   endings, not 30. A flat table does not fit on a page.

**How long training takes (estimate).** One `nash_gap` call, which walks the
tree twice, took 3 to 4 ms in a native release build on 2026-12-24. An
alternating CFR iteration also walks the tree twice. So 100 iterations should
take about half a second natively. WebAssembly will be slower. In the reference
solver, 100 iterations of alternating CFR+ reach `0.0111` and 400 reach
`0.0009` on half-bet Leduc
([analysis](../analysis/ANALYSIS_Noam_Brown_Poker_Solver.md)). Item 3a measures
the real numbers.

### What this EPIC explicitly does NOT do

- It adds **no solver** to the web repo. Training code belongs to EPIC-128. An
  early review of the Kuhn page found its strategy copied into the shim, and
  called that the main fault (`kw:docs/demo-evaluation.md`). This page does not
  repeat it.
- It adds **no API to pkcore**. Everything in Phases 0 to 2 uses `0.26.0`.
- It does **not** change `pkkuhn-web`, and does not merge the two pages.
- It does **not** offer the half-bet rules, more players, accounts, a server,
  or real money.

---

## Status

| Component | Status |
|---|---|
| `pkleduc-web` repo, build and CI | Built 2026-12-24; CI green |
| Shim: deal, act, legal actions, payoff | Built 2026-12-24 |
| The table: play a full two-round hand, either seat | Built 2026-12-24 |
| Opponents that need no solver: random, and best reply to random | Built 2026-12-24 |
| Strategy grid: 18 cells at a time | Built 2026-12-24 |
| Training in a Web Worker | Built 2026-12-24 |
| Trained opponent, hints and strength control | Built 2026-12-24 |
| Live on GitHub Pages | Live 2026-12-24, `v0.2.0` |
| pkcore records: release audit, OKF, ROADMAP | Built 2026-12-24 |

---

## Goals

- A person who has never seen Leduc can **play a hand in one minute**, with
  the rules on the page.
- Every rule and every number **comes from pkcore**. The page only draws.
- The page is **honest about "perfect"**. A trained strategy is close to
  equilibrium, not equal to it. The page always shows how close.
- The page **never freezes** while it trains.
- Someone who knows `pkkuhn-web` **finds everything in the same place**.

## Scope

**The game.** The published rules, `LeducRules::southey()`: ante 1, bets 2 and
4, at most two bets in a round (`src/games/leduc.rs:154`).

**Playing.**

- You choose player 0 or player 1. A change in the middle of a hand starts a
  new hand.
- Your card is face up. The other card is face down until the hand ends, then
  the page shows it, even after a fold. The Kuhn page does the same
  (`kw:www/index.html:1350-1356`). It is a trainer, so seeing the card helps.
- The score bar counts wins, losses and chips, as on the Kuhn page. Leduc also
  has split pots, so this page counts splits too.
- The public card appears between the rounds. The page shows which round it is
  and the bet size in that round.
- Buttons come from `legal_actions`. The page never works out for itself what
  is legal.
- The pot comes from `LeducState::chips` (`src/games/leduc.rs:281`). The Kuhn
  page adds it up in JavaScript (`kw:www/index.html:985`). This page does not.

**The opponent.** One control sets its strength, in place of Kuhn's α slider.

| Setting | Strategy | Needs |
|---|---|---|
| Random | `TabularProfile::uniform` | `0.26.0` |
| Beats random | `BestResponse::strategy` against the random profile | `0.26.0` |
| Trained, 10 / 100 / 400 iterations | a saved point of the training run | EPIC-128 |

"Beats random" wins the most against a random player and is easy to beat. That
makes it a good lesson: a best reply is not a safe strategy.

**Hints.** After you act, the page shows the probabilities the most trained
strategy gives your hand. Before Phase 3 there is no such strategy, so there is
no hint.

**The strategy grid.** Leduc's information sets fall into equal blocks. Round
one has 6 betting spots × 3 cards = 18 cells. Round two has the same 18 cells
for each of 3 public ranks × 5 ways through round one. So the page shows one
18-cell grid and two pickers: public card, and how round one went. 16 blocks ×
18 = 288.

**Training.**

- Alternating CFR+. It is the fastest on both games in the reference numbers.
- It runs in a Web Worker, in small steps. After each step the worker sends the
  iteration and the `NashGap`.
- The page labels the number `NashGap::exploitability` and gives the unit:
  chips a hand. The Kuhn page shows the sum, which is twice as big. The help
  text says so.
- There is no "exact" column. In its place the page shows the range that the
  value of the game must be in. For player 0 that range is
  `[-best_response[1], best_response[0]]`, and it shrinks as training goes on.
  The published value, −0.0856, is shown beside it (Lanctot et al. 2017).

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| The rules of Leduc | `LeducGame` (`src/games/leduc.rs:373`) | ✅ done |
| What a player knows | `LeducInfoSet` (`src/games/leduc.rs:329`) | ✅ done |
| A strategy | `TabularProfile` (`src/games/extensive.rs:251`) | ✅ done |
| Distance from perfect play | `NashGap` (`src/games/extensive.rs:447`) | ✅ done |
| A solver that learns Leduc | EPIC-128 `Cfr` | ✅ done |
| A hand in progress, as text | `HandText` in the shim | ✅ done |
| An opponent you can play | `LeducOpponent` in the shim | ✅ done |
| A training run you can watch | `LeducTrainer` in the shim | ✅ done |

---

## Design

### The repo

```text
pkleduc-web/
  Cargo.toml          cdylib, pkcore with default-features = false
  rust-toolchain.toml the same pin as pkcore
  src/lib.rs          exports only
  src/hand_text.rs    text <-> LeducState
  src/opponent.rs     LeducOpponent
  src/trainer.rs      LeducTrainer (Phase 3)
  www/index.html      the page
  www/worker.js       the training worker (Phase 3)
  tests/*.spec.ts     Playwright
```

```toml
pkcore = { version = "0.26", default-features = false }
```

- **`default-features = false` from the first commit.** The browser has no
  threads, and pkcore's release audit flags `pkkuhn-web` for this every time
  (`.claude/skills/audit-release/SKILL.md:62-68`).
- **No random numbers in Rust.** The page passes `Math.random()` in, as the
  Kuhn page does (`kw:src/lib.rs:154`). Tests then pick the cards by replacing
  one function (`kw:tests/helpers.ts:26`). pkcore's `entropy` feature stays off.
- **Exports are methods, not free functions.** `pkkuhn-web` exports free
  functions. The house Rust rule since then puts every function in an `impl`.
  `wasm-bindgen` supports that.
- **No `unwrap` or `expect`.** The Kuhn shim has a few
  (`kw:src/lib.rs:166`, `:358`, `:406`). Here every failure returns
  `{"error": "..."}`.

### A hand as text (`src/hand_text.rs`)

```rust
/// Deal, public card and betting, as the page holds them.
/// `private` is "QK". `public` is "" or "J". `history` is "Bet,Call|Check".
pub struct HandText { /* the three strings, checked */ }

impl HandText {
    pub fn parse(private: &str, public: &str, history: &str) -> Result<Self, ShimError>;
    /// Replays the hand through `LeducGame` and returns where it stands.
    pub fn state(&self, game: &LeducGame) -> Result<LeducState, ShimError>;
}
```

`LeducState` can only be made by the game, on purpose. So the shim finds the
right deal in `chance_outcomes` by rank, applies the actions, and finds the
public card the same way. An impossible hand (three Jacks) has no matching
outcome, so it is an error without any extra check.

### Exports for play (`src/lib.rs`)

```rust
#[wasm_bindgen]
pub struct LeducTable;

#[wasm_bindgen]
impl LeducTable {
    /// `rand` in [0, 1) picks one of the 30 deals.
    pub fn deal(rand: f64) -> String;
    /// `rand` picks one of the 4 cards left.
    pub fn reveal(private: &str, history: &str, rand: f64) -> String;
    pub fn apply(private: &str, public: &str, history: &str, action: &str) -> String;
}
```

Every answer has the same shape, so the page has one way to draw a hand:

```json
{ "private": "QK", "public": "J", "history": "Bet,Call|Check",
  "turn": "player1", "chips": [3, 3], "legal_actions": ["Check", "Bet"],
  "payoff": null }
```

`turn` is `player0`, `player1`, `chance` or `terminal`. `chance` is the new
one. Kuhn has no card in the middle of a hand, so its page never needed it.

### The opponent (`src/opponent.rs`)

```rust
#[wasm_bindgen]
pub struct LeducOpponent { /* TabularProfile<LeducInfoSet> */ }

#[wasm_bindgen]
impl LeducOpponent {
    pub fn random() -> Result<LeducOpponent, JsError>;
    pub fn beats_random() -> Result<LeducOpponent, JsError>;
    /// Loads rows sent by the worker. Each row is checked on the way in.
    pub fn from_json(rows: &str) -> Result<LeducOpponent, JsError>;
    /// Picks an action, and says how likely each one was.
    pub fn act(&self, private: &str, public: &str, history: &str, rand: f64) -> String;
    /// The probabilities only. Used for the hint.
    pub fn probabilities(&self, private: &str, public: &str, history: &str) -> String;
    /// One 18-cell block of the grid.
    pub fn grid(&self, public: &str, round_one: &str) -> String;
    pub fn nash_gap(&self) -> String;
}
```

- **A handle, not a pure function.** The Kuhn shim builds its strategy again on
  every call, which is cheap for 12 rows. A trained Leduc strategy is not cheap,
  so Rust holds it. The *hand* is still plain text on the page.
- **"Beats random" needs both seats.** `BestResponse::strategy` returns one
  player's rows, so the shim joins two replies into one profile.
- **A missing row is an error.** `TabularProfile::get` returns `None`
  (`src/games/extensive.rs:345`), and the shim reports it. It does not fall back
  to random.

### The trainer (`src/trainer.rs`, `www/worker.js`)

```rust
#[wasm_bindgen]
pub struct LeducTrainer { /* EPIC-128 Cfr<LeducGame>, CFR+, alternating */ }

#[wasm_bindgen]
impl LeducTrainer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<LeducTrainer, JsError>;
    /// Runs `iterations` more. Returns the iteration and the `NashGap`.
    pub fn step(&mut self, iterations: u32) -> String;
    /// All 288 rows, for `LeducOpponent::from_json`.
    pub fn snapshot(&self) -> String;
}
```

- **Why a worker.** The Kuhn page trains on the main thread, because 12
  information sets are quick. Leduc is far bigger, and a frozen page looks
  broken.
- **Why send rows as JSON.** The worker and the page are two WebAssembly
  instances with separate memory. JSON is the boundary the project already
  uses, and `TabularProfile::set` checks each row as it comes in
  (`src/games/extensive.rs:325`).
- **Alternative: ship a solved strategy as a file.** The page would be strong
  at once. But the file can go stale, and the learning is the lesson. Item 3a
  keeps this open: if 100 iterations take more than 5 seconds in the browser,
  ship the file and keep the trainer as a demo.

---

## Work Items

### Phase 0 — The repo

- [x] **0a.** Owner: create the `pkleduc-web` repo beside `pkkuhn-web`, and
  choose the licence. pkcore and `pkkuhn-web` (since `0.3.0`) are MIT or
  Apache-2.0, and the files use the same.
- [x] **0b.** Owner: publish pkcore `0.26.0`. Until then use a `path`
  dependency on a branch only.
- [x] **0c.** `Cargo.toml`, `rust-toolchain.toml`, `Makefile` (`build`,
  `serve`, `lint`, `test`, with a `help` target), `.gitignore`. Copy the
  shape from `kw:Makefile`.
- [x] **0d.** CI: `kw:.github/workflows/playwright.yml` and `deploy.yml` as the
  start. Pin each action to a commit SHA, as pkcore does. CI also runs
  `cargo fmt --check`, `clippy` and `cargo test`, which `pkkuhn-web` does not.
- [x] **0e.** `cargo tree -e normal --target wasm32-unknown-unknown` shows no
  `rayon`. Make it a CI step. `getrandom` 0.4 does show, through `cardpack`.
  The lean pkcore build passes `cargo check` for this target with it
  (2026-12-24). Confirm that a real `wasm-pack` build also loads in a browser.

### Phase 1 — Play a hand

- [x] **1a.** `HandText`. Native Rust tests: `every_state_survives_a_round_trip`
  walks all 9,451 states and turns each into text and back;
  `three_of_a_rank_is_an_error`; `an_illegal_history_is_an_error`.
- [x] **1b.** `LeducTable::deal`, `reveal`, `apply`. Tests: 30 even steps of
  `rand` give 30 deals; 4 even steps give 4 public cards; `rand = 1.0` does
  not go out of range.
- [x] **1c.** `LeducOpponent::random`, `beats_random`, `act`,
  `probabilities`. Test `opponent_covers_every_info_set`: 288 rows.
- [x] **1d.** The table on the page: two private cards, one public card, round
  marker, chips, pot, history for each round, actions, score with splits.
- [x] **1e.** Both seats. Playwright, for each seat: a fold in round one, a fold
  in round two, a win with a pair, a win with a high card, a split.
- [x] **1f.** A short rules panel, open on the first visit.

### Phase 2 — The strategy grid

- [x] **2a.** `LeducOpponent::grid` and `nash_gap`. Rust test
  `random_opponent_matches_pkcore`: `nash_conv` is 4.747222, the number pkcore
  pins in `src/games/leduc.rs`
  (`leduc_uniform_nash_conv_matches_two_other_programs`).
- [x] **2b.** The grid panel with its two pickers. During a hand it moves to the
  block that hand is in, and marks the live cell.
- [x] **2c.** Playwright: each of the 16 blocks shows 18 cells, and each cell's
  probabilities add up to 100%.
- [x] **2d.** The page works at phone width. Copy the approach of
  `kw:tests/mobile.spec.ts`.

### Phase 3 — Training (waits on EPIC-128 Phases 0 to 2)

- [x] **3a.** Measure 10, 100 and 400 iterations in Chrome. Write the times and
  the exploitability here. Then choose: train live, or ship a file.
  **Measured 2026-12-24** (Chromium, release build, main thread):

  | Iterations | Time from the start | Exploitability, chips a hand |
  |---|---|---|
  | 10 | 8 ms | 0.610439 |
  | 100 | 31 ms | 0.013416 |
  | 400 | 101 ms | 0.001222 |

  **Choice: train live.** It is so fast that the worker waits 40 ms between
  steps, so that a person can watch the line fall. A full run takes about 4 s.
- [x] **3b.** Turn on pkcore's `tabular` feature. `LeducTrainer` and `www/worker.js`. Test
  `trained_opponent_survives_json`: a snapshot loaded by `from_json` has the
  same `nash_gap`, bit for bit.
- [x] **3c.** The training panel: run, pause, reset, a line of exploitability
  against iterations, and the value range.
- [x] **3d.** Playwright: exploitability after 100 iterations is below 0.1 and
  below the value at 10. A click on a button works while training runs.
- [x] **3e.** Rust test `value_range_holds_the_published_value`: −0.085606 is
  inside the range after 100 iterations.

### Phase 4 — The trained opponent

- [x] **4a.** The strength control, with one setting for each saved point.
- [x] **4b.** The hint panel after each of your actions, with the
  exploitability of the strategy it comes from.
- [x] **4c.** Playwright: a setting that is not trained yet is disabled and says
  why. A change of strength starts at the next hand, not in the middle.

### Phase 5 — Publish and record

- [x] **5a.** Owner: turn on GitHub Pages. Check the live page plays a hand.
  Checked 2026-12-24 on `v0.2.0`: training ran to 400 iterations, and a full
  hand against the trained opponent ended with a result.
- [x] **5b.** README: what it is, how to run it, links to Leduc sources, and a
  link to and from `pkkuhn-web`.
- [x] **5c.** pkcore: add `pkleduc-web` to
  `.claude/skills/audit-release/SKILL.md` and
  `.okf/ecosystem/downstream-repos.md`. Run `/okf:validate .okf --strict`.
- [x] **5d.** Update this Status table, `ROADMAP.md` and `docs/BACKLOG.md`.

---

### As built

- `serde_json` needs its `float_roundtrip` feature. Without it a strategy can
  change in its last digit on the way from the worker, and "bit for bit" fails.
- `LeducTable::round_one_lines` gives the page the five ways through round one,
  so the page holds no list of its own.
- The grid marks a cell only when it is your turn. A mark during the
  opponent's turn would show its card.
- `LeducOpponent::from_json` accepts only the 288 rows Leduc has, each with the
  right length.
- The `strength` and `seat` tests are in `training.spec.ts` and
  `controls.spec.ts`; phone width is tested in both.

---

## Test Plan

Rust, native, no browser:

- `every_state_survives_a_round_trip` — text and state agree everywhere.
- `three_of_a_rank_is_an_error`, `an_illegal_history_is_an_error` — bad input
  gives an error, not a panic.
- `opponent_covers_every_info_set` — no missing row in any opponent.
- `random_opponent_matches_pkcore` — the page's number is pkcore's number.
- `trained_opponent_survives_json` — nothing is lost between worker and page.
- `value_range_holds_the_published_value` — the solver and the paper agree.

Playwright, in the browser: `game`, `seat`, `grid`, `training`, `strength`,
`mobile`. `Math.random` is replaced, so each test picks its cards. No test
checks a single trained probability. Leduc can have more than one equilibrium,
so those numbers may change while the strategy stays good.

## Key Files

| File | Role |
|---|---|
| `pkleduc-web/src/hand_text.rs` | text to `LeducState` (new) |
| `pkleduc-web/src/opponent.rs` | the strategies you play against (new) |
| `pkleduc-web/src/trainer.rs` | training, over EPIC-128 (new) |
| `pkleduc-web/www/index.html` | the page (new) |
| `pkleduc-web/www/worker.js` | keeps training off the main thread (new) |
| `.claude/skills/audit-release/SKILL.md` | the new consumer (edit) |
| `.okf/ecosystem/downstream-repos.md` | the new consumer (edit) |

## Reuse (do NOT recreate)

- `src/games/leduc.rs` — all rules, legal actions, chips and payoffs.
- `src/games/extensive.rs:513` — best reply and `NashGap`.
- EPIC-128 `Cfr` — the only solver. Do not write CFR in the web repo.
- `kw:www/index.html` — the layout, card styles, probability bars and score bar.
- `kw:tests/helpers.ts:26` — `mockRandom`.
- `kw:Makefile`, `kw:playwright.config.ts`, `kw:.github/workflows/` — the build.

## Compatibility

- **Preserves** all of pkcore and `pkkuhn-web`. No code changes in either.
- **Adds** one downstream consumer, so one more repo in each release audit.
- **Breaks** nothing. The pkcore edits are documents, with no version bump.

## Dependencies

- **Built on:** EPIC-127 (Leduc, profiles, best response).
- **Waits on:** EPIC-128 Phases 0 to 2 for this EPIC's Phases 3 and 4. The
  EPIC-128 work must be in a published pkcore release.
- **Blocks:** nothing.
- **Related:** EPIC-17 (Kuhn, the source of `pkkuhn-web`); EPIC-86 (a general
  browser package, which could replace this shim later); EPIC-137 (the pksolver
  app, which also needs a solver in a worker).

## Verification

In `pkleduc-web`:

```bash
make lint
cargo test
cargo tree -e normal --target wasm32-unknown-unknown | grep -c rayon   # 0
make test      # builds the WebAssembly, then runs Playwright
make serve     # then open http://localhost:8080 and play a hand
```

Exit criteria:

1. A person can play a full hand from either seat, and the chips are right.
2. The random opponent shows a NashConv of 4.747222, the same as
   `cargo run --features full --example leduc_tree` in pkcore.
3. The page responds to clicks while it trains.
4. The page shows an exploitability number wherever it shows a trained
   strategy.
5. No rule, payoff or solver code exists in `pkleduc-web`.

---

## Risks

1. **EPIC-128 is late.** Phases 0 to 2 still give a page worth opening: two
   opponents, the full game and the grid. Publish that first.
2. **Training is too slow in the browser.** Item 3a measures it before any page
   work. The fallback is a solved file.
3. **The page is too busy.** Leduc has two rounds, a public card and 24 times
   as many information sets as Kuhn. The grid shows 18 cells, never 288, and
   panels start closed.
4. **"Trained" looks like "perfect".** Exit criterion 4 is the guard.

## References

- Southey, F., et al. (2005). *Bayes' Bluff: Opponent Modelling in Poker.*
  UAI. <https://arxiv.org/abs/1207.1411>
- Lanctot, M., et al. (2017). *A Unified Game-Theoretic Approach to Multiagent
  Reinforcement Learning.* NeurIPS. Gives the value of Leduc.
  <https://arxiv.org/abs/1711.00832>
- `pkkuhn-web` @ `c853b72`, and its `docs/EPIC-WEB-01` to `EPIC-WEB-04`.
