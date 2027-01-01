# Backlog

> Refreshed by the `/backlog` skill on **2027-01-01** (third pass) against
> `main` @ `c16b39e8`, pkcore **`0.30.0`** (released). `CHANGELOG.md` has no
> `[Unreleased]` section (house rule). Items tagged 🤖 are machine-proposed —
> review before adopting.
> Tech-debt detail lives in [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
>
> **What changed since the last pass (`7068b3f0`):**
>
> - `v0.30.0` is released, on GitHub and crates.io. It fixes
>   [DEFECT_078](defects/DEFECT_078_pluribus_export_joins_hands.md) and
>   [DEFECT_079](defects/DEFECT_079_streets_join_hands.md), and the sampling
>   solvers have `table()`.
> - `pkkuhn-mental` is on `0.30.0`. That opens the way for `pktoy`.
> - `fn test_` 328, `#[deprecated]` 31, no new code markers, issues unchanged
>   (#49, #51). No pull request is open. CI on `main` is green.
>
> Older pass notes are in git history.

---

## Current goal

None open. Goals 1, 2 and 3 in [`GOALS.md`](epics/GOALS.md) are met. Set a new
one with `/goal`.

---

## Do next

Bugs first, then blockers, then planned EPICs, then debt.

1. **Bump the consumers to `0.30.0`.** Follow
   [`RELEASE_AUDIT_0.29.0`](releases/RELEASE_AUDIT_0.29.0.md#recommended-actions).
   First `pktui`, `pkarena0-web` and `pkdealer`: on `0.25.1` they have wrong odds
   or wrong bot play. `pktui` and `pkarena0-web` each have one test to change.
   `pktoy` is free to go, and its EPIC-170 waits on it. `bowery` goes before
   `bower`. `pkkuhn-mental` is done.
2. **[EPIC-140 — The Solvability Ladder](epics/EPIC-140_The_Solvability_Ladder.md)** —
   Built in `0.31.0`. Only item 4d is open: name the bands and say what "optimal"
   means, from [`EPIC-140_RESULTS`](EPIC-140_RESULTS.md).
3. **Run a new Aikido pentest of `main`** to check DEFECT_051 exit
   criterion 3 (F1–F6 are not raised again).
4. **Fourth-block EPICs** — all still Planned, asked for by bowery:
   [EPIC-120](epics/EPIC-120_Suit_Specific_Ranges.md),
   [EPIC-121](epics/EPIC-121_Hand_Categories.md),
   [EPIC-122](epics/EPIC-122_Exact_Equity.md). `0.28.4`
   already fixed the bias that EPIC-122 Phase 4 wants to measure (DEFECT_075,
   fault 1). What is left there is the count of dropped samples.
5. **[EPIC-126 Lean Proofs](epics/EPIC-126_Lean_Proofs.md)** — Phase 0 is a
   toolchain spike. Independent of the rest.
   [EPIC-125](epics/EPIC-125_Dioxus_Spike.md) is also free to start.
6. **[EPIC-130 — Reference Spot](epics/EPIC-130_Reference_Spot.md)** — opens the
   pksolver block (EPIC-130 to 139), which no goal parks now. It needs the
   `pksolver` repo (Work Item 0a), which is not made.
7. **EPIC-79d — Adversarial Kuhn** — decide Decision 5 (timing / group,
   with EPIC-79a) and Decision 10 (external review). Then Phase 1 in
   `pkkuhn-mental`. Work is outside pkcore, except one pkcore item:
   `KuhnState::new` (`src/games/kuhn.rs`) takes both cards up front, which
   no seat has before showdown (noted in EPIC-79).
8. **EPIC-81 — ckc-rs** — 16 rows Planned; blocker row is stale.
9. **Remove the deprecated wrappers.** 31 `#[deprecated]` attributes in
    `src/` (25 from `0.16.0`, the rest older). Breaking; `0.28.0` did not take
    them, so pair it with the next breaking release.
10. **Kernel-purity fixes** #5, #6, #7, #13, and batch #9–#12
    ([`audits/KERNEL_PURITY_AUDIT.md`](audits/KERNEL_PURITY_AUDIT.md#ranked-fixes)).
11. **Advice from the
    [pageant report](analysis/PAGEANT_PKCORE_VS_POKER_SOLVER.md)**, no longer
    parked: split `src/games/razz/california.rs` (17,601 lines); give `pktoy` a
    changelog, Dependabot, and a deploy that waits for the tests.
12. **Carried, no movement:** EPIC-89 Phase 0, EPIC-84 Phase 1, EPIC-92
    Phase 0, EPIC-86.

Done since last pass: ~~release `0.30.0`~~. Before that: ~~the Pluribus export~~ (`0.30.0`, DEFECT_078 and DEFECT_079), ~~release `0.29.0` and `0.29.1`~~, ~~EPIC-141~~ (`0.29.0`), ~~release `0.28.4`~~, ~~the bug speedrun~~ (`0.28.4`), ~~release `0.28.1`~~,
~~run the 47,008 count in CI~~ (`0.28.3`), ~~`Bard::contains_blank()`~~ (DEFECT_071),
~~the `preflop` example does not save suit twins~~,
~~wrong rows in the preflop chart~~ (DEFECT_072),
~~`distinct_masked_shus.csv` misses matchups~~ and
~~old databases with wrong rows~~, all in `0.28.1`.

---

## Release follow-through

- **`0.30.0` is the latest release.** `table()` on the sampling solvers is new.
  `Pluribus::try_from(&Table)` and `Streets::from_event_log` read only the latest
  hand. No consumer audit has run on it.
- **`0.29.1`** changes CI only.
- **`0.29.0`** adds EPIC-141. It breaks code that implements
  `TabularSolver` or builds `ConvergencePoint`; no consumer does.
- **`0.28.4`** fixes 9 card faults (`DEFECT_077`), 8 bot faults (`DEFECT_076`),
  10 odds and stats faults (`DEFECT_075`),
  7 range and solver faults (`DEFECT_074`) and 16 table-engine faults
  ([DEFECT_073](defects/DEFECT_073_table_engine_sweep.md)). It changes results,
  not builds: `Dealer` refuses `Ready` during a hand, and Stud and Razz.
- `0.28.2` and `0.28.3` have no tag. They went out with `0.28.4`.
- **`0.28.1`** changes results, not builds:
  preflop odds, `shifts`, bots that use the chart, and `Bard::contains`. A
  `0.28.0` pin takes it with `cargo update`. An older pin does not: it must take
  the breaking `0.28.0` changes first. pktui and pkdealer use the
  default features, so they have the wrong chart now.
- **`0.28.0`** is tagged on `main`. **It breaks `Pile` users** (`add`, `swap`, `the_nuts` and `evals` moved
  to `PileAdd`, `PileSwap` and `PileNuts`), code that builds `BetSizings` by name,
  and code that names `Unsupported::Raises`. `SolverCache` entries miss once.
- **`0.27.2` changes results, not builds:** the ante in Stud and Razz, the big
  blind after an aborted hand, and solves with extreme weights. A `0.27.1` pin
  takes it with `cargo update`.
- **`0.27.1` changes stats by position, not builds.**
- **`v0.27.1` is not on `main`.** The tag is on `0e294b78`, the PR branch
  commit. `main` has the squash commit `7140b631`. The two trees are the
  same, so the release is right, but `git describe` on `main` says
  `v0.27.0-2`. `v0.27.0` and `v0.26.3` are on `main`.
- **`0.27.0`** is tagged and on crates.io. It adds an API and changes no
  results.
- **`0.26.3` changes play, not builds:** Omaha bots after the flop; bot
  positions with a dead small blind.
- **`0.26.2` changes play, not builds:** `Dealer` drops broke players; bot
  positions with a dead button; Omaha bots before the flop.
- **`0.26.1` changes results, not builds:** `Ev` with draws, turn odds,
  `EightOrBetter::from`. A `0.26.0` pin takes it with `cargo update`.
- **`0.26.0` changes results, not builds:** `Solver::solve` can stop early,
  and `SolverCache` entries miss once.
- **`0.25.0` breaks `TableAction` users** (18 cases removed, postcard
  indices move, `SNAPSHOT_VERSION` bumped) and adds
  `PKError::HandInProgress`. **`0.24.0` breaks `store` callers**
  (`rusqlite` 0.44).
- **`0.23.0` breaks `store`-feature callers** (`rusqlite` 0.43 types in
  `HUPResult`, `Connect`, `Sqlable`) and needs Rust 1.100.1. Consumers
  that use `store` must move to `rusqlite` 0.43 when they bump.
- **Missing tags:** `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`, `v0.25.4`,
  `v0.27.3`.
- **Consumer pins** (read 2027-01-01): pkcore.py `0.29.1`; pkgto-web `0.28.1`;
  bowery, pktoy `0.27.1`; pkkuhn-mental `0.30`; pkdealer, pktui, pkarena0-web,
  bower `0.25.1`; pkcore.js `0.11.0`. pkmental
  and pksrv follow the source. Paused: pkwasm, pkodds, pkrange.
- **`0.21.0` changes results, not builds:** `act_*` now returns
  `NoActionPending` / `BettingNotReopened`; equal blinds start at UTG; a
  short all-in does not reopen; over-stack bets are refused.
- **`0.20.9` / `0.20.10` orphan every `SolverCache` entry.** A miss and a
  re-solve, not a wrong answer. `0.20.7` changes solver output where a bet
  tops the stack.
- **pkgto-web** does not say `default-features = false`. No fault: the default
  has no thread pool since `0.15.0`. It becomes the pksolver app (EPIC-137).
- ~~pkdealer's `--preflop-charts solver` does nothing~~: not true since `0.15.0`,
  when `equity` became a default feature.

---

## Planned EPICs — not built

Read each EPIC before trusting it as a plan.

- **EPIC-120 / 121 / 122** — fourth block, see **Do next** #4.
- **EPIC-126 — Lean Proofs** — Planned, nothing built. A Lean 4
  model of one hand's betting in `proofs/lean/`, outside the cargo build.
  Proves INV-1–4 and INV-50–52. Phase 7 (Aeneas) is gated on Phase 6.
- The fourth block is full. The next free
  number is in pkdocs
  [`epic-numbering.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/epic-numbering.md).
- **[EPIC-140 — The Solvability Ladder](epics/EPIC-140_The_Solvability_Ladder.md)** —
  Built in `0.31.0`, item 4d open. A game with dials
  and a harness that compares small poker variants: size, cost to solve,
  and hands before a solver's edge shows over luck. Opens the fifth block.
- **EPIC-125 — Dioxus Spike** — Planned, nothing built. Spike: example apps
  and a verdict, no pkcore API.
- **EPIC-130–139 — the pksolver block** — Planned, see **Do next** #6. EPIC-130
  gates it; EPIC-129 supplies its items 1b and 1d. EPIC-131 and EPIC-132 have
  notes on what pkcore `0.28.0` already does. 139 waits on pkmine Phase 5.
- **EPIC-81 — ckc-rs kernel** — 16 rows Planned, unblocked.
- **EPIC-89 / 90 / 91** — LITE, PEEK, KEEP. 91 Phase 5 waits on 89 Phase 1;
  90 Phase 5 waits on EPIC-86.
- **EPIC-92 — Elixir & Erlang bindings** — 12 rows Planned; repo not made.
- **EPIC-94 — OpenSSF Scorecard** — Phase 5′ shipped in `0.17.2`; 6 rows
  say Planned, but Phases 2 and 3 look done and 4 half done (see below).
- **EPIC-84 — Sealed Table Cardpack** — Phase 0 done; 3 rows Not started.
- **EPIC-86 — Browser Bindings** — 9 rows Planned.
- **EPIC-34, 37, 38** — Variant Web Selection, Mobile Engine, Framework
  Observability. EPIC-92 names seams from 37 and 38 it lacks.
- **EPIC-50–53** (`pkgate`), **EPIC-60/61/66/67** (intent only),
  **EPIC-79a** (Proposed), **EPIC-79b** (superseded by EPIC-84, not marked).
- **EPIC_Pluribus.md / EPIC_FEATURE_wasm_wamr.md** — outside the `EPIC-NN`
  numbering; WAMR is a Proposal.

## In progress / spikes, nothing shipped

- **EPIC-79 — Mental Poker** — spike; work lands in `pkmental`.
- **EPIC-79d — Adversarial Play-Money Kuhn** — design only (2026-12-13);
  Decisions 2 and 9 made, 5 and 10 pending (see **Do next** #7). Work lands in `pkkuhn-mental`
  (Phase 1), `pkmental` (Phase 2) and a new `pkkuhn` crate. **EPIC-79d-A**
  (real money) is parked, reference only.
- **EPIC-82 — The Betting Kernel** — drafted on `origin/EPIC-79b`, never
  merged. The empty `docs/epics/EPIC-82_spike-kernel` directory is gone.

## Shipped, not `-CLOSED`-suffixed

EPIC-18, 29, 32, 36, 39, 83, 85, 87, 88, 93 (`0.17.0`), 123 (`0.20.0`),
124 (`0.25.0`), 124a (`0.25.1`), 127, 128 and 129 (`0.26.0`), 127a, 141 (`0.29.0`). The ontology CI gate is deferred by
decision.
Cosmetic.

## Meta / not allocatable work

`EPIC-00`, `-00c`–`-00g`, and `EPIC-95`–`99` + `EPIC-999` are meta
documentation. **EPIC-19a** is an exploratory note.

---

## Tech debt

Full detail in [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md). ~~Remove the `RUSTSEC-2026-0543` (`chrono`) ignore in
`deny.toml` by dropping the `clap-repl` dev-dependency~~ — done in `0.20.11`. No new
markers (2027-01-01). The six
findings of the 2026-12-28 review are closed. **🤖 Last full re-check
2026-12-19:** of 73 open findings, 0 fixed, several partly fixed (rescoped
in place); 6 new. The two confirmed by hand are fixed in `0.25.1`:
~~`PokerSession::begin_hand` is not atomic~~
([DEFECT_054](defects/DEFECT_054_failed_hand_start_keeps_the_blinds.md)) and
~~`Table::end_hand` logs `EndHand` before it checks~~
([DEFECT_055](defects/DEFECT_055_refused_end_hand_writes_the_log.md)).

The ones that read as more than cleanup:

- **EPIC-93 follow-ups**, all open: two readings of a recorded `call`;
  `validate()` rough edges; no cursor for partial records; fixed-limit
  replay posts no ante; Omaha results not checked.
- **🤖 2026-10-17 review, still open** — about 60 findings. The ones that
  change results are fixed in `0.26.1` and `0.26.2` (DEFECT_057 to
  DEFECT_063). (The `HashSet` order issue is fixed in `0.20.9`.)
- **🤖 Bugs left after the speedrun** (by reading, not proven by a test): Stud and
  Razz from `Table::from_seats` get bets of 0; tight ranges drop odds samples with no report.
- **Stud and Razz replay stops at 3rd street.** A record of a showdown cannot be
  replayed.
- **328 `fn test_` names** in `src/` against the no-prefix house rule.
- **New: free functions in `src/hand_history/check.rs`** (about 15, all
  private). Named by `DEFECT_051`. Not breaking to move.

---

## Open GitHub issues and PRs

- [#51 — Abuse Mode](https://github.com/ImperialBower/pkcore/issues/51)
  (`enhancement`, 2026-03-11).
- [#49 — Client Event Shorthand Message](https://github.com/ImperialBower/pkcore/issues/49)
  (2026-02-25).
- No open pull requests.

Neither issue is referenced by any EPIC. Confirm they are still wanted, or
close them.

---

## 🤖 Machine-proposed

Not authored by the user. Keep, edit, or delete.

- 🤖 **Do the open prevention rows of RCA_073 to RCA_077.** First: a lint that
  finds each type that has rules but loads without a check (`RCA_077`, fault 8). Six
  types had that fault, so `/twice` fits. Next: a full hand with antes and short
  stacks for each `GameType` (`RCA_073`).
- 🤖 **Put the breaking fixes in one release** with the deprecated wrappers:
  `Solver::new` refuses an empty range, `Sqlable::select_all` gives a `Result`,
  ranges are a checked type, and `SortedHeadsUp::new` refuses a shared card.
- 🤖 **Make three old `/deconstruct` vector files again** (Razz order, ladder,
  seeded sample). See [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
- 🤖 **Tag `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`, `v0.25.4`, `v0.27.3`.**
- 🤖 **Review the new `0.28.0`, `0.28.1`, `0.29.0` and `0.30.0` code**, first `src/analysis/gto/river_solver.rs`
  (917 lines). No `/backlog` review pass has seen it.
- 🤖 **Turn on the ignored suit-shift tests again.** Their reason, "iterates
  812k matchups", is not true since `0.28.1`. See
  [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
- 🤖 **Deprecate `Masked::my_shifts`.** It can still miss suit twins, and
  nothing calls it. See [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
- 🤖 **Flip the stale "Downstream migrated — Planned" row in EPIC-124a**
  (`docs/epics/EPIC-124a_TableAction_Event_Log.md:109`). Phase 4 is
  done, and `pkcore.py` is on `0.29.1`.
- 🤖 **Remove the 5 pre-`0.16.0` deprecations** (`0.0.2`, `0.0.3`, `0.8.0`)
  in the same breaking release as the 25.
- 🤖 **Rename `EPIC-93`, `EPIC-123`, `EPIC-124a`, `EPIC-127`, `EPIC-128`,
  `EPIC-129` and `EPIC-141` with `-CLOSED`.**
- 🤖 **Tag the merge commit, not the branch commit, when a PR is squashed.**
  `v0.27.1` is off `main` (see **Release follow-through**). Leave that tag
  where it is: it is published.
- 🤖 **Flip EPIC-81's blocker row**
  (`docs/epics/EPIC-81_Ckc_Rs_Dependency.md:15`). `ckc-rs` `0.2.0` has been
  on crates.io since 2026-09-19. Ninth pass open.
- 🤖 **Add the missing rows to `ROADMAP.md`'s pkcore Epics table** — 81, 83,
  84, 85, 88, 90, 91, 93, 94, 120–122, 124–129, and 130–141.
- 🤖 **Check the EPIC-94 rows for Phases 2, 3 and 4.** `release.yml` signs the
  build and publishes the crate, so 2 and 3 look done. `fuzz/` exists, but no
  workflow runs it, so 4 is half done. All three say Planned.
- 🤖 **Fix the header of DEFECT_079.** It says "not yet committed"
  (`docs/defects/DEFECT_079_streets_join_hands.md:7`), but it is released.
- 🤖 **Fix EPIC-85's stale npm row.**
- 🤖 **Mark `EPIC-79b_Sealed_Deck.md` as superseded.**
- 🤖 **`docs/sidequests/SQ_graphify_comments.md` looks like stray tool
  output.**
- 🤖 **Re-run `audits/TESTKIT_AUDIT.md`** (`/kernel-testkit`). Headed `0.8.0`.
- 🤖 **Split `KuhnState::new` so a seat can track betting without both
  cards** (`src/games/kuhn.rs`). EPIC-79 names the gap; `pkkuhn-mental`
  works around it. Would serve EPIC-79d Phase 2.
- 🤖 **Check whether `src/cards.rs:125` ("pass in burn cards") is covered by
  EPIC-123's `dead` field.** If so, delete the marker.
