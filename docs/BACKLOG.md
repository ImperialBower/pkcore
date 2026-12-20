# Backlog

> Refreshed by the `/backlog` skill on **2026-12-19** against `main` @
> `db901cc3`, pkcore **`0.25.0`**. Working tree clean. `v0.25.0` is tagged;
> its Release workflow (which publishes to crates.io since `0.24.3`) was
> still running at refresh time — crates.io showed `0.24.4`. `CHANGELOG.md`
> has no `[Unreleased]` section (house rule). Items tagged 🤖 are
> machine-proposed — review before adopting. Tech-debt detail lives in
> [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md).
>
> **What changed since the `11948b5b` pass (2026-12-18):**
>
> - **`0.24.0`** — `rusqlite` 0.44 (breaking for `store` callers).
>   `0.24.1`–`0.24.4`: `ckc` example rename, `make marathon` hand count,
>   crates.io publish from the release workflow, `serde_json` bump in
>   `perf/` (RUSTSEC-2026-0649/0650).
> - **`0.25.0` (breaking)** — EPIC-124a Phases 0–3 and 5 (minus CI):
>   18 never-logged `TableAction` cases removed; `PokerSession` now logs
>   `ShuffleDeck`, `NewHand`, `MoveButton` (`advance_button`) and
>   `AllFoldedTo`; new `PKError::HandInProgress`. `make ontology` exits 0
>   and is in `ayce`; `docs/PKCORE_LEDGER.md` is generated. Fixed
>   [DEFECT_052](defects/DEFECT_052_start_hand_during_a_hand.md) and
>   [DEFECT_053](defects/DEFECT_053_refused_action_writes_the_log.md).
>   EPIC-124 is complete; its CI gate is **deferred by decision**.
> - Markers 58, `fn test_` 329, `#[deprecated]` 31 — unchanged. Issues
>   unchanged (#49, #51). No open PRs.
>
> Older pass notes are in git history.

---

## Do next

Ranked by risk first, then by how cheap the fix is.

1. **Finish EPIC-124a — Phase 4, downstream** (in progress; the only open
   phase). 4a: `pkcore.py` drops the 11 removed arms from `kind()`. 4b:
   `pkdealer`, `pkarena0-web`, `pktui` use `session.advance_button()` in
   place of `table.button_up()`. 4c: run `audit release` for `0.25.0`.
   Migration note:
   [`DOWNSTREAM_MIGRATION_0.25.0`](releases/DOWNSTREAM_MIGRATION_0.25.0.md).
   Fold this into #2 — same repos.
2. **Fix the downstream consumers.** See
   [`RELEASE_AUDIT_0.23.1`](releases/RELEASE_AUDIT_0.23.1.md) for the ordered
   fix list. Every published consumer fails `cargo check`. Fix the four
   newest breaks first (bowery, pktui, pkarena0-web, pkdealer client: move
   to `rand` 0.10). The older breaks (pkcore.py `Pluribus::read_in_log`,
   pkwasm and pkarena0-web need the `entropy` feature, pkdealer YAML API)
   come next. Now add `0.24.0` (`rusqlite` 0.44 for `store` users) and
   `0.25.0` (removed `TableAction` cases, `HandInProgress`).
3. **Run a new Aikido pentest of `main`** to check DEFECT_051 exit
   criterion 3 (F1–F6 are not raised again). Also confirm `1329285080` is
   closed.
4. **Remove the deprecated wrappers.** 31 `#[deprecated]` attributes in
   `src/` (25 from `0.16.0`, the rest older). Breaking. `0.25.0` already
   broke consumers; pair it with the next breaking release.
5. **Fourth-block EPICs** — all still Planned, asked for by bowery:
   [EPIC-120](epics/EPIC-120_Suit_Specific_Ranges.md),
   [EPIC-121](epics/EPIC-121_Hand_Categories.md),
   [EPIC-122](epics/EPIC-122_Exact_Equity.md). EPIC-122 Phase 4 is the
   same issue as the 🤖 "sequential seat sampling is not uniform" finding.
6. **pksolver block start: [EPIC-130 Reference Spot](epics/EPIC-130_Reference_Spot.md)** —
   needs the `pksolver` repo (Work Item 0a).
   [EPIC-125](epics/EPIC-125_Dioxus_Spike.md) can run beside it.
7. **[EPIC-126 Lean Proofs](epics/EPIC-126_Lean_Proofs.md)** — Phase 0 is a
   toolchain spike (no Lean is installed yet). Independent of the rest.
8. **EPIC-79d — Adversarial Kuhn** — decide Decision 5 (timing / group,
   with EPIC-79a) and Decision 10 (external review). Then Phase 1 in
   `pkkuhn-mental`. Work is outside pkcore, except one pkcore item:
   `KuhnState::new` (`src/games/kuhn.rs`) takes both cards up front, which
   no seat has before showdown (noted in EPIC-79).
9. **EPIC-81 — ckc-rs** — 16 rows Planned; blocker row is stale.
10. **Kernel-purity fixes** #5, #6, #7, #13, and batch #9–#12
   ([`audits/KERNEL_PURITY_AUDIT.md`](audits/KERNEL_PURITY_AUDIT.md#ranked-fixes)).
11. **Carried, no movement:** EPIC-89 Phase 0, EPIC-84 Phase 1, EPIC-92
    Phase 0, EPIC-86.

Done since last pass: ~~EPIC-124a Phases 0–3, 5~~ (`0.25.0`); ~~EPIC-124
CI-gate unblock~~ (gate itself deferred by decision).

---

## Release follow-through

- **The repo is at `0.25.0`, tagged.** crates.io showed `0.24.4` while the
  `v0.25.0` Release run was in progress — confirm it published.
- **`0.25.0` breaks `TableAction` users** (18 cases removed, postcard
  indices move, `SNAPSHOT_VERSION` bumped) and adds
  `PKError::HandInProgress`. **`0.24.0` breaks `store` callers**
  (`rusqlite` 0.44).
- **`0.23.0` breaks `store`-feature callers** (`rusqlite` 0.43 types in
  `HUPResult`, `Connect`, `Sqlable`) and needs Rust 1.100.1. Consumers
  that use `store` must move to `rusqlite` 0.43 when they bump.
- **Missing tags:** `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`.
- **Consumer pins** (per `RELEASE_AUDIT_0.22.0`): bowery `0.20.0`; bower
  `0.20`; pkarena0-web `0.12.1`; pkdealer, pkwasm, pktui, pkcore.py
  `0.11.0`; pkodds `0.1.4` (behaviour read: no change). pkmental passes.
- **`0.21.0` changes results, not builds:** `act_*` now returns
  `NoActionPending` / `BettingNotReopened`; equal blinds start at UTG; a
  short all-in does not reopen; over-stack bets are refused.
- **`0.20.9` / `0.20.10` orphan every `SolverCache` entry.** A miss and a
  re-solve, not a wrong answer. `0.20.7` changes solver output where a bet
  tops the stack.
- **pkgto-web / pkkuhn-web** still build with default features on; switch
  to `default-features = false`. pkgto-web becomes the pksolver app
  (EPIC-137).
- **pkdealer** must decide what `--preflop-charts solver` means before it
  bumps ([`audits/RELEASE_AUDIT_0.12.1.md`](audits/RELEASE_AUDIT_0.12.1.md#recommended-actions)).

---

## Planned EPICs — not built

Read each EPIC before trusting it as a plan.

- **EPIC-120 / 121 / 122** — fourth block, see **Do next** #5.
- **EPIC-126 — Lean Proofs** — **new**, Planned, nothing built. A Lean 4
  model of one hand's betting in `proofs/lean/`, outside the cargo build.
  Proves INV-1–4 and INV-50–52. Phase 7 (Aeneas) is gated on Phase 6. Next
  free pkcore number: `EPIC-127`.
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
  Decisions 2 and 9 made, 5 and 10 pending (see **Do next** #8). Work lands in `pkkuhn-mental`
  (Phase 1), `pkmental` (Phase 2) and a new `pkkuhn` crate. **EPIC-79d-A**
  (real money) is parked, reference only.
- **EPIC-124a — TableAction Event Log** — Phases 0–3 and 5 shipped in
  `0.25.0`; Phase 4 (downstream) open. See **Do next** #1.
- **EPIC-82 — The Betting Kernel** — drafted on `origin/EPIC-79b`, never
  merged. `docs/epics/EPIC-82_spike-kernel` is still an empty directory.

## Shipped, not `-CLOSED`-suffixed

EPIC-18, 29, 32, 36, 39, 83, 85, 87, 88, 93 (`0.17.0`), 123 (`0.20.0`) and
124 (`0.25.0`, CI gate deferred by decision).
Cosmetic.

## Meta / not allocatable work

`EPIC-00`, `-00c`–`-00g`, and `EPIC-95`–`99` + `EPIC-999` are meta
documentation. **EPIC-19a** is an exploratory note.

---

## Tech debt

Full detail in [`docs/TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md). ~~Remove the `RUSTSEC-2026-0543` (`chrono`) ignore in
`deny.toml` by dropping the `clap-repl` dev-dependency~~ — done in `0.20.11`. No new
markers this pass (2026-12-19). **🤖 Review last re-run
2026-12-19:** of 73 open findings, 0 fixed, several partly fixed (rescoped
in place); 6 new. The two confirmed by hand are fixed in `0.25.1`:
~~`PokerSession::begin_hand` is not atomic~~
([DEFECT_054](defects/DEFECT_054_failed_hand_start_keeps_the_blinds.md)) and
~~`Table::end_hand` logs `EndHand` before it checks~~
([DEFECT_055](defects/DEFECT_055_refused_end_hand_writes_the_log.md)).

The ones that read as more than cleanup:

- ~~**🤖 `SolverCache` serves stale results**~~ — fixed in `0.20.9`
  (format version in each entry).
- ~~**🤖 `EquityEngine::compute` can panic**~~ — fixed in `0.20.9`
  (returns `NotEnoughCards`).

- **EPIC-93 follow-ups**, all open: two readings of a recorded `call`;
  `validate()` rough edges; no cursor for partial records; fixed-limit
  replay posts no ante; Omaha results not checked.
- **`Seats::reset_state_in_hand` still clobbers all-in seats**
  (`src/casino/table/seats.rs:658`).
- **`examples/preflop.rs:210`** — `TODO TD DEFECT: Still doing double inserts.`
- **🤖 2026-10-17 review, still open** — about 60 findings. The ones that
  change results: `Table::act()` posts no blinds after hand one; busted
  seats stay in the hand; `EightOrBetter` sees 6 of 57 lows; chop counted as
  zero EV; PLO bots get 0.0 preflop equity; dead button turns off every
  bot's position. (The `HashSet` order issue is fixed in `0.20.9`.)
- **329 `fn test_` names** in `src/` against the no-prefix house rule.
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

- ~~🤖 **Make `solve()` deterministic**~~ — done in `0.20.9`.
- ~~🤖 **Finish the `SolverCache` finding**~~ — done in `0.20.10`.
- ~~🤖 **Write one `RELEASE_AUDIT` with a real `cargo check`.**~~ — done:
  [`RELEASE_AUDIT_0.22.0`](releases/RELEASE_AUDIT_0.22.0.md).
- 🤖 **Tag `v0.17.4`, `v0.20.3`, `v0.20.6`, `v0.20.8`.** (`v0.20.11` is
  tagged now.)
- ~~🤖 **Write `RELEASE_AUDIT_0.23.0`**~~ — done as
  [`RELEASE_AUDIT_0.23.1`](releases/RELEASE_AUDIT_0.23.1.md) (2026-12-18).
- 🤖 **Add `bower` and `bowery` to the `/audit-release` skill's consumer
  table** (the `0.22.0` audit asks for this).
- 🤖 **Remove the 5 pre-`0.16.0` deprecations** (`0.0.2`, `0.0.3`, `0.8.0`)
  in the same breaking release as the 25.
- 🤖 **Rename `EPIC-93` and `EPIC-123` with `-CLOSED`.**
- 🤖 **Flip EPIC-81's blocker row**
  (`docs/epics/EPIC-81_Ckc_Rs_Dependency.md:15`). Fourth pass open.
- 🤖 **Add the missing rows to `ROADMAP.md`'s pkcore Epics table** — 83, 84,
  85, 88, 90, 91, 93, 94, 124, 124a, 125, and the 130–139 block.
- 🤖 **Fix EPIC-85's stale npm row.**
- 🤖 **Mark `EPIC-79b_Sealed_Deck.md` as superseded.**
- 🤖 **`docs/sidequests/SQ_graphify_comments.md` looks like stray tool
  output.**
- 🤖 **Re-check the `pkodds` `Method::Hup` `cargo check` failure.**
- 🤖 **Re-run `audits/TESTKIT_AUDIT.md`** (`/kernel-testkit`). Headed `0.8.0`.
- 🤖 **Split `KuhnState::new` so a seat can track betting without both
  cards** (`src/games/kuhn.rs`). EPIC-79 names the gap; `pkkuhn-mental`
  works around it. Would serve EPIC-79d Phase 2.
- 🤖 **Check whether `src/cards.rs:125` ("pass in burn cards") is covered by
  EPIC-123's `dead` field.** If so, delete the marker.
