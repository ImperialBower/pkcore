# Backlog

> Refreshed by the `/backlog` skill on **2026-12-29** against `main` @
> `3d59acb6`, pkcore **`0.27.2`** (CI green, tagged on `main`; crates.io itself
> not read this pass). Working tree clean before this pass. `CHANGELOG.md` has
> no `[Unreleased]` section (house rule). Items tagged 🤖 are machine-proposed —
> review before adopting. Tech-debt detail lives in
> [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
>
> **What changed since the last pass (`29798db0`, 2026-12-28):**
>
> - **`0.27.2` is out.** It fixes DEFECT_067, 068 and 069, and
>   `make oracle-record`. The other two findings of the 2026-12-28 review are
>   not bugs.
> - **There is a new goal** (Goal 2, set 2026-12-28): the front door and the
>   raise. It now orders this list and parks some items.
> - **`pktoy-kuhn` and `pktoy-leduc` are now one repository, `pktoy`.**
> - **PR #195 is merged** (`reedline` 0.54). No pull request is open.
> - `fn test_` 328, `#[deprecated]` 31, issues unchanged (#49, #51).
>
> Older pass notes are in git history.

---

## Current goal

[`GOALS.md`](epics/GOALS.md), Goal 2: a stranger gets from pkcore's README to a
live page in two minutes, and pkcore's river solver solves a spot with a raise,
agrees with `noambrown/poker_solver` on it, and shows its speed beside it.

- **D-7** The README leads to the toy pages and the solver commands — todo
- **D-8** The README ends where the use ends — todo
- **D-9** The root holds project files only — todo
- **D-10** The security policy names the current version, and a check keeps it so — todo
- **D-11** A person sees how fast each solver is on the recorded spots — todo
- **D-12** pkcore's river tree has a raise, and the two solvers agree on it — todo

Goal 1 (D-1 to D-6) is met.

---

## Do next

The goal first, in `D-n` order. Then bugs, blockers and planned EPICs.

1. **D-7 — Put the play links and the solver commands near the top of
   `README.md`.** Written 2026-12-29; `/goal check` marks it
   as shown.
2. **D-8 — Move the notes to self out of `README.md`.** 798 lines now.
   🤖 The three sections the goal names (TODO, Potential Libraries, TMI) are
   only 66 lines, which leaves 732. The limit is 600, so more must move.
   `Resources` (`README.md:621`) is 102 lines; `Value Stories` and
   `Dependencies` come next.
3. **D-9 — Move the e-book and the two diaries to `docs/`.** 24 root files
   now, 21 allowed. `make diary-links` (`Makefile:283`) must follow.
4. **D-10 — Fix `SECURITY.md:9` and add `make check-docs`.** The file says
   `0.15.x`; the crate is `0.27.2`.
5. **D-11 — Add two time columns to `make oracle-river`**
   (`examples/oracle_river.rs`).
6. **D-12 — One raise on the river.**
   - `Subgame::to_solver_config` refuses `max_raises > 1`
     (`src/analysis/gto/subgame.rs:391`), and the tree has no re-raise
     (`src/analysis/gto/game_tree.rs:833`).
   - **Decided 2026-12-29:** the test `raises_are_refused_by_name`
     (`src/analysis/gto/subgame.rs:726`) now asks for `3`, so D-12 can allow
     `2`. This is the one exception to "do not change an existing test".
     D-12 must refuse `3` and more.
   - Needs a new recording, `tests/fixtures/oracle/river/6_*.json`.
   - [EPIC-132](epics/EPIC-132_Trees.md) needs a note: this raise is in pkcore.
7. **Bump the old consumer pins to `0.27.2`.** `bowery` `main` is on `0.27.1`,
   but its last tag (`v0.4.0`) is not: publish it, then bump `bower`. Any
   order: `pkdealer`, `pktui`, `pkarena0-web`, `pkkuhn-mental`, `pkgto-web`,
   `pkcore.js`.
8. **Run a new Aikido pentest of `main`** to check DEFECT_051 exit
   criterion 3 (F1–F6 are not raised again).
9. **Fourth-block EPICs** — all still Planned, asked for by bowery:
   [EPIC-120](epics/EPIC-120_Suit_Specific_Ranges.md),
   [EPIC-121](epics/EPIC-121_Hand_Categories.md),
   [EPIC-122](epics/EPIC-122_Exact_Equity.md). EPIC-122 Phase 4 is the
   same issue as the 🤖 "sequential seat sampling is not uniform" finding.
10. **[EPIC-141 — The Sampling Family](epics/EPIC-141_The_Sampling_Family.md)** —
    Planned, not blocked. `pktoy` EPIC-170 waits for it. Then
    **[EPIC-140 — The Solvability Ladder](epics/EPIC-140_The_Solvability_Ladder.md)**,
    also not blocked. `LadderGame` should override EPIC-141's
    `public_outcomes`, so 141 first is the easier order.
11. **[EPIC-126 Lean Proofs](epics/EPIC-126_Lean_Proofs.md)** — Phase 0 is a
    toolchain spike. Independent of the rest.
    [EPIC-125](epics/EPIC-125_Dioxus_Spike.md) is also free to start.
12. **EPIC-79d — Adversarial Kuhn** — decide Decision 5 (timing / group,
    with EPIC-79a) and Decision 10 (external review). Then Phase 1 in
    `pkkuhn-mental`. Work is outside pkcore, except one pkcore item:
    `KuhnState::new` (`src/games/kuhn.rs`) takes both cards up front, which
    no seat has before showdown (noted in EPIC-79).
13. **EPIC-81 — ckc-rs** — 16 rows Planned; blocker row is stale.
14. **Remove the deprecated wrappers.** 31 `#[deprecated]` attributes in
    `src/` (25 from `0.16.0`, the rest older). Breaking; pair it with the
    next breaking release.
15. **Kernel-purity fixes** #5, #6, #7, #13, and batch #9–#12
    ([`audits/KERNEL_PURITY_AUDIT.md`](audits/KERNEL_PURITY_AUDIT.md#ranked-fixes)).
16. **Carried, no movement:** EPIC-89 Phase 0, EPIC-84 Phase 1, EPIC-92
    Phase 0, EPIC-86.

Done since last pass: ~~DEFECT_067, 068, 069~~, ~~`make oracle-record` keeps the
old recording~~ and ~~release `0.27.2`~~ (tagged 2026-12-29).

---

## Release follow-through

- **`0.27.2` is the latest release**, tagged on `main`; the Release workflow
  passed. It changes results, not builds: the ante in Stud and Razz, the big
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
- **Missing tags:** `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`, `v0.25.4`.
- **Consumer pins** (read 2026-12-29): pkcore.py, bowery, pktoy
  `0.27.1`; pkdealer, pktui, pkarena0-web, bower
  `0.25.1`; pkkuhn-mental `0.23`; pkgto-web, pkcore.js `0.11.0`. pkmental
  and pksrv follow the source. Paused: pkwasm, pkodds, pkrange.
- **`0.21.0` changes results, not builds:** `act_*` now returns
  `NoActionPending` / `BettingNotReopened`; equal blinds start at UTG; a
  short all-in does not reopen; over-stack bets are refused.
- **`0.20.9` / `0.20.10` orphan every `SolverCache` entry.** A miss and a
  re-solve, not a wrong answer. `0.20.7` changes solver output where a bet
  tops the stack.
- **pkgto-web** still builds with default features on; switch to
  `default-features = false`. It becomes the pksolver app (EPIC-137).
- **pkdealer took `0.25.1` without settling `--preflop-charts solver`.**
  `pkdealer_agent_rules` does not turn on the `equity` feature, so the flag
  falls back in silence and does nothing. Add `equity` or refuse the flag
  ([`audits/RELEASE_AUDIT_0.12.1.md`](audits/RELEASE_AUDIT_0.12.1.md#recommended-actions)).

---

## Planned EPICs — not built

Read each EPIC before trusting it as a plan.

- **EPIC-120 / 121 / 122** — fourth block, see **Do next** #9.
- **EPIC-126 — Lean Proofs** — Planned, nothing built. A Lean 4
  model of one hand's betting in `proofs/lean/`, outside the cargo build.
  Proves INV-1–4 and INV-50–52. Phase 7 (Aeneas) is gated on Phase 6.
- The fourth block is full. The next free
  number is in pkdocs
  [`epic-numbering.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/epic-numbering.md).
- **[EPIC-140 — The Solvability Ladder](epics/EPIC-140_The_Solvability_Ladder.md)** —
  Planned, nothing built. A game with dials
  and a harness that compares small poker variants: size, cost to solve,
  and hands before a solver's edge shows over luck. Opens the fifth block.
- **[EPIC-141 — The Sampling Family](epics/EPIC-141_The_Sampling_Family.md)** —
  Planned, nothing built. Chance sampling, outcome sampling and public
  chance sampling behind `tabular`, plus a count of public states.
- **EPIC-125 — Dioxus Spike** — Planned, nothing built. Spike: example apps
  and a verdict, no pkcore API.
- **EPIC-130–139 — the pksolver block** — parked, see
  [Parked by the current goal](#parked-by-the-current-goal).
- **EPIC-81 — ckc-rs kernel** — 16 rows Planned, unblocked.
- **EPIC-89 / 90 / 91** — LITE, PEEK, KEEP. 91 Phase 5 waits on 89 Phase 1;
  90 Phase 5 waits on EPIC-86.
- **EPIC-92 — Elixir & Erlang bindings** — 12 rows Planned; repo not made.
- **EPIC-94 — OpenSSF Scorecard** — Phase 5′ shipped in `0.17.2`; 6 rows
  Planned.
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
  Decisions 2 and 9 made, 5 and 10 pending (see **Do next** #12). Work lands in `pkkuhn-mental`
  (Phase 1), `pkmental` (Phase 2) and a new `pkkuhn` crate. **EPIC-79d-A**
  (real money) is parked, reference only.
- **EPIC-82 — The Betting Kernel** — drafted on `origin/EPIC-79b`, never
  merged. The empty `docs/epics/EPIC-82_spike-kernel` directory is gone.

## Shipped, not `-CLOSED`-suffixed

EPIC-18, 29, 32, 36, 39, 83, 85, 87, 88, 93 (`0.17.0`), 123 (`0.20.0`),
124 (`0.25.0`), 124a (`0.25.1`), 127, 128 and 129 (`0.26.0`), 127a. The ontology CI gate is deferred by
decision.
Cosmetic.

## Meta / not allocatable work

`EPIC-00`, `-00c`–`-00g`, and `EPIC-95`–`99` + `EPIC-999` are meta
documentation. **EPIC-19a** is an exploratory note.

---

## Tech debt

Full detail in [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md). ~~Remove the `RUSTSEC-2026-0543` (`chrono`) ignore in
`deny.toml` by dropping the `clap-repl` dev-dependency~~ — done in `0.20.11`. No new
markers (2026-12-29). The six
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
- **`Seats::reset_state_in_hand` still clobbers all-in seats**
  (`src/casino/table/seats.rs:664`).
- **`examples/preflop.rs:210`** — `TODO TD DEFECT: Still doing double inserts.`
  🤖 Likely cause: `store` looks up each shift `s` but inserts `hup`
  (`:217`), not `s`. Read only, not run.
- **🤖 2026-10-17 review, still open** — about 60 findings. The ones that
  change results are fixed in `0.26.1` and `0.26.2` (DEFECT_057 to
  DEFECT_063). (The `HashSet` order issue is fixed in `0.20.9`.)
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

- 🤖 **Make three old `/deconstruct` vector files again** (Razz order, ladder,
  seeded sample). See [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
- 🤖 **Tag `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`, `v0.25.4`.**
- 🤖 **Flip the stale "Downstream migrated — Planned" row in EPIC-124a**
  (`docs/epics/EPIC-124a_TableAction_Event_Log.md:109`). Phase 4 is done.
- 🤖 **Remove the 5 pre-`0.16.0` deprecations** (`0.0.2`, `0.0.3`, `0.8.0`)
  in the same breaking release as the 25.
- 🤖 **Rename `EPIC-93`, `EPIC-123`, `EPIC-124a`, `EPIC-127`, `EPIC-128` and
  `EPIC-129` with `-CLOSED`.**
- 🤖 **Tag the merge commit, not the branch commit, when a PR is squashed.**
  `v0.27.1` is off `main` (see **Release follow-through**). Leave that tag
  where it is: it is published.
- 🤖 **Flip EPIC-81's blocker row**
  (`docs/epics/EPIC-81_Ckc_Rs_Dependency.md:15`). `ckc-rs` `0.2.0` has been
  on crates.io since 2026-09-19. Eighth pass open.
- 🤖 **Add the missing rows to `ROADMAP.md`'s pkcore Epics table** — 81, 83,
  84, 85, 88, 90, 91, 93, 94, 120–122, 124–129, and 130–141.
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

---

## Parked by the current goal

Not dropped. They come back when the goal changes. The quotes are from
"Not goals" in [`GOALS.md`](epics/GOALS.md).

- **EPIC-130–139 — the pksolver block.** "Do not build the fast loop … or any
  other part of the pksolver block." The raises of D-12 and D-17, and the fast
  river solver of D-13, are the exceptions.
  All Planned. [EPIC-130](epics/EPIC-130_Reference_Spot.md) gates the block and
  needs the `pksolver` repo (Work Item 0a); EPIC-129 supplies its items 1b and
  1d. 139 waits on pkmine Phase 5.
- **The `Pile` trait.** "Do not fix the `Pile` trait." Four 🤖 debt items touch
  it: `OmahaHigh`; `Board` and `HoleCards`; `Bard`; `Six` and `Seven`.
  **One is a known bug:** `Bard::contains_blank()` is always true and
  `is_dealt()` is always false. See [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
- **Split `src/games/razz/california.rs`** (17,601 lines). "Do not split large
  files." From the
  [pageant report](analysis/PAGEANT_PKCORE_VS_POKER_SOLVER.md).
- **The pageant's advice for the toy pages** (changelog, Dependabot, deploy
  after tests). "Do not change the toy repo (`pktoy`)."
