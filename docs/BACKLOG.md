# Backlog

> Refreshed by the `/backlog` skill on **2026-12-27** (second pass) against
> `main` @ `7140b631`, pkcore **`0.27.1`** (CI green, tagged, Release workflow
> green; crates.io itself not read this pass).
> Working tree clean. `CHANGELOG.md` has no `[Unreleased]` section (house rule).
> Items tagged 🤖 are machine-proposed — review before adopting. Tech-debt
> detail lives in [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
>
> **What changed since the last pass (`2e7c0ae0`, earlier 2026-12-27):**
>
> - **`0.27.1` is released** (PR #194, DEFECT_066). The only code change.
> - **`pktoy-leduc` has a math page in its working tree, not committed.**
>   See **Do next** #1.
> - `fn test_` 328, `#[deprecated]` 31, no new markers, issues unchanged
>   (#49, #51). No open PRs.
>
> Older pass notes are in git history.

---

## Current goal — met

[`GOALS.md`](epics/GOALS.md): Kuhn and Leduc solved by every textbook
algorithm beside the reference numbers, and the river solver agrees with
`noambrown/poker_solver` on five fixed spots.

- **D-1** Leduc to walk and measure — shown 2026-12-24
- **D-2** One algorithm converges on Kuhn — shown 2026-12-24
- **D-3** Every algorithm on Leduc beside the oracle — shown 2026-12-24
- **D-4** River solver stops at its target — shown 2026-12-24
- **D-5** Best response agrees with the oracle from files — shown 2026-12-24
- **D-6** Live cross-check with one command — shown 2026-12-24

All six are shown, so this goal no longer orders or parks any item. Set the
next one with `/goal`.

---

## Do next

Started work first, then bugs, then blockers, then planned EPICs.

1. **Finish the `pktoy-leduc` math page.** 🤖 Seen in the working tree of
   `../pktoy-leduc`, not committed: `src/math.rs` (1,087 lines, uses
   `ProfileValue`), `www/math.html`, `www/math.css`, four changed source
   files, and the pin moved from `0.26.0` to `0.27.0`. Left: finish, pin
   `0.27.1`, commit, deploy. Not run or read in full this pass.
2. **Let Python users reach `Ev`.** `pkcore.py` `0.26.0` is on PyPI. 🤖 Left:
   `Ev`, `PotOdds`, `RangeEquity`, `BetSizings` and six more classes are
   missing from `python/pkcore/__init__.py` (read again on GitHub this
   pass); `WinLoseDraw` has no
   constructor, so the `Ev` example in the docs fails; the `Ev.numerator`
   help text has the old formula. Pin pkcore `0.27.1` at the same time.
3. **Bump the other consumer pins to `0.27.1`.** All passed `cargo check` on
   `0.26.0`; `0.26.1` to `0.26.3` change no API, `0.27.0` only
   adds to it, and `0.27.1` changes no API.
   `bowery` first (and publish it), then `bower`. Any order: `pkdealer`,
   `pktui`, `pkarena0-web`, `pktoy-leduc`, `pkkuhn-mental`, `pkgto-web`,
   `pkcore.js`.
4. **Run a new Aikido pentest of `main`** to check DEFECT_051 exit
   criterion 3 (F1–F6 are not raised again).
5. **Fourth-block EPICs** — all still Planned, asked for by bowery:
   [EPIC-120](epics/EPIC-120_Suit_Specific_Ranges.md),
   [EPIC-121](epics/EPIC-121_Hand_Categories.md),
   [EPIC-122](epics/EPIC-122_Exact_Equity.md). EPIC-122 Phase 4 is the
   same issue as the 🤖 "sequential seat sampling is not uniform" finding.
6. **[EPIC-140 — The Solvability Ladder](epics/EPIC-140_The_Solvability_Ladder.md)** —
   Planned. Builds on EPIC-127 and EPIC-128, which are done, so nothing
   blocks it.
7. **pksolver block start: [EPIC-130 Reference Spot](epics/EPIC-130_Reference_Spot.md)** —
   needs the `pksolver` repo (Work Item 0a). EPIC-129 now supplies its items
   1b and 1d. [EPIC-125](epics/EPIC-125_Dioxus_Spike.md) can run beside it.
8. **[EPIC-126 Lean Proofs](epics/EPIC-126_Lean_Proofs.md)** — Phase 0 is a
   toolchain spike. Independent of the rest.
9. **EPIC-79d — Adversarial Kuhn** — decide Decision 5 (timing / group,
    with EPIC-79a) and Decision 10 (external review). Then Phase 1 in
    `pkkuhn-mental`. Work is outside pkcore, except one pkcore item:
    `KuhnState::new` (`src/games/kuhn.rs`) takes both cards up front, which
    no seat has before showdown (noted in EPIC-79).
10. **EPIC-81 — ckc-rs** — 16 rows Planned; blocker row is stale.
11. **Remove the deprecated wrappers.** 31 `#[deprecated]` attributes in
    `src/` (25 from `0.16.0`, the rest older). Breaking; pair it with the
    next breaking release.
12. **Kernel-purity fixes** #5, #6, #7, #13, and batch #9–#12
    ([`audits/KERNEL_PURITY_AUDIT.md`](audits/KERNEL_PURITY_AUDIT.md#ranked-fixes)).
13. **Carried, no movement:** EPIC-89 Phase 0, EPIC-84 Phase 1, EPIC-92
    Phase 0, EPIC-86.

Done since last pass: ~~EPIC-127, 128, 129~~ (`0.26.0`); ~~EPIC-127a~~
(`pktoy-leduc` `v0.2.0`, live); ~~DEFECT_056~~
(`0.25.4`); ~~`pktoy-kuhn` pin and lean features~~;
~~DEFECT_057, 058, 059, 060~~ (`0.26.1`); ~~DEFECT_061, 062, 063~~ (`0.26.2`);
~~DEFECT_064, 065~~ (`0.26.3`); ~~DEFECT_066~~ (`0.27.1`);
~~release `0.27.1`~~ (tagged 2026-12-27).

---

## Release follow-through

- **`0.27.1` is the latest release**, tagged; the Release workflow passed.
  It changes stats by position, not builds.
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
- **Consumer pins** (read 2026-12-27, second pass): pktoy-kuhn `0.27.0`;
  pktoy-leduc `0.26.0` on GitHub (`0.27.0` in its working tree); pkcore.py
  `0.26.0`; pkdealer, pktui, pkarena0-web, bowery (`0.4.0`), bower
  `0.25.1`; pkkuhn-mental `0.23`; pkgto-web, pkcore.js `0.11.0`. pkmental
  and pksrv follow the source. Paused: pkwasm, pkodds, pkrange. None is on
  `0.27.1` yet.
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

- **EPIC-120 / 121 / 122** — fourth block, see **Do next** #5.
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
- **EPIC-125 — Dioxus Spike** — Planned, nothing built. Spike: example apps
  and a verdict, no pkcore API.
- **EPIC-130–139 — the pksolver block** — Reference Spot, Vectorised
  Engine, Trees, Isomorphism and Memory, Solve API, Browser Facade, Threads
  in the Browser, The App, Solve from a Hand, Bunching from Data. All
  Planned. 130 gates the block; 139 waits on pkmine Phase 5. Docs move to
  the `pksolver` repo when it exists.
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
  Decisions 2 and 9 made, 5 and 10 pending (see **Do next** #9). Work lands in `pkkuhn-mental`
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
markers (2026-12-27, second pass). **🤖 Review last re-run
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
- No open PRs. Dependabot PRs #176–#179 merged 2026-11-29.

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
- 🤖 **Review the `0.26.0`, `0.27.0` and `0.27.1` code.** About 5,400 new
  lines in `src/analysis/tabular/`, `src/analysis/gto/` and `src/games/`,
  plus the DEFECT_066 change in `src/analysis/player_stats.rs` and
  `src/hand_history.rs`. The last deep review (2026-12-19) did not see them.
- 🤖 **Tag the merge commit, not the branch commit, when a PR is squashed.**
  `v0.27.1` is off `main` (see **Release follow-through**). Leave that tag
  where it is: it is published.
- 🤖 **Pull the local `pkcore.py` checkout.** It is 5 commits behind
  `origin/main` and still shows pkcore `0.9.0`.
- 🤖 **Flip EPIC-81's blocker row**
  (`docs/epics/EPIC-81_Ckc_Rs_Dependency.md:15`). `ckc-rs` `0.2.0` has been
  on crates.io since 2026-09-19. Eighth pass open.
- 🤖 **Add the missing rows to `ROADMAP.md`'s pkcore Epics table** — 81, 83,
  84, 85, 88, 90, 91, 93, 94, 120–122, 124–129, and 130–140.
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
