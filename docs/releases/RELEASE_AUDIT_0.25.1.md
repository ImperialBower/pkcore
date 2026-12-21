# pkcore 0.25.1 — Release Audit

**Date:** 2026-12-20
**Release notes:** none written. The source is the `## [0.24.0]` to
`## [0.25.1]` sections of [`CHANGELOG.md`](../../CHANGELOG.md),
[`DOWNSTREAM_MIGRATION_0.25.0`](DOWNSTREAM_MIGRATION_0.25.0.md) and
`git diff v0.23.1..HEAD -- src/`.
**pkcore under test:** `main` at `251e98b5` (crate `0.25.1`, on crates.io).
**Previous audit:** [`RELEASE_AUDIT_0.23.1`](RELEASE_AUDIT_0.23.1.md).
**Context:** this audit closes EPIC-124a Phase 4 (4c). Before it, four
consumers moved to `0.25.1` (4a, 4b): `pkcore.py`, `pktui`, `pkdealer` and
`pkarena0-web`. The audit read their working trees, with those upgrades in
place.

## Breaking Changes Audited

### New in 0.24.x / 0.25.x

| Old (0.23.1) | New (0.25.1) | Where |
|---|---|---|
| 18 `TableAction` cases: `Pause`, `SetButton`, `ForcedBets`, `ForcedBet`, `ForceDealt`, `SplitPots`, `MainPot`, `SidePot`, `SplitPot`, `TakeBoardCards`, `ClosesTheAction`, `Showdown`, `PlayerMucksCards`, `PlayerLosesSidePot`, `PlayerLosesMainPot`, `InvalidSeatNumber`, `InvalidAction`, `InvalidPlayerAction` | removed | `src/casino/action.rs` |
| `impl Default for TableAction` | removed | `src/casino/action.rs` |
| `PKError::TableActionOutOfOrder(TableAction)` | `PKError::TableActionOutOfOrder { seat, attempted }` | `src/lib.rs` |
| `SNAPSHOT_VERSION = 1` | `2`; version-1 snapshots refused with `SnapshotVersion` | `Table::restore`, `PokerSession::restore` |
| `session.table.button_up()` from a session | `PokerSession::advance_button()` (new; refuses with `HandInProgress` during a hand) | `src/casino/session.rs` |
| — | `PKError::HandInProgress` (new variant) | `src/lib.rs` |
| `rusqlite` 0.43 types in the `store` API | `rusqlite` 0.44 | `src/analysis/store/db/` |

0.24.1 to 0.24.4 change no public API (an example rename, CI publishing, a
test knob, a `perf/` lock).

### Carried from 0.23.1 and older (still unfixed downstream)

| Old | New | Where |
|---|---|---|
| `rand` 0.9 `Rng` bounds | `rand` 0.10 | `BotProfile::decide`, `PokerSession::start_hand_with`, `BotDecider::*` |
| YAML / file methods in the default build | behind a feature (lean default since 0.15.0) | `HandCollection::{from_yaml,to_yaml,save}`, `BotProfile::from_file` |
| `Cards::shuffle` always present | needs the `entropy` feature | `src/cards.rs` |
| `analysis::equity::compute` | removed; `EquityRequest` gains `dead` (EPIC-123) | `src/analysis/equity/` |

## Summary

| Tier | Repo | Pinned | 0.25.x hits | cargo check (resolved version) | Action required |
|------|------|--------|-------------|-------------------------------|-----------------|
| 1 | pkmental | `path`, lean | 0 | PASS @ `0.25.1` | none |
| 1 | pkrange | `git` (default branch) | 0 | FAIL @ `0.25.1` — not pkcore | its work tree is missing `src/combos.rs`, `src/ranges.rs` |
| 1 | pksrv | `git`, `branch = "main"` | 0 | PASS @ `0.25.1` | none |
| 1 | pkkuhn-mental | `0.23`, lean | 0 | PASS @ `0.25.1` | bump pin; add to the skill's table |
| 2 | pkdealer (7 crates) | `0.25.1` | 0 | PASS @ `0.25.1` | none — upgraded for 4b (`0.1.27`) |
| 2 | pkarena0-web | `0.25.1`, lean | 0 | PASS @ `0.25.1`, rayon=0 | none — upgraded for 4b (`0.2.3`) |
| 2 | pkwasm | `0.11.0`, lean | 0 | FAIL @ `0.25.1`, rayon=0 — older break | add `entropy` (`Cards::shuffle`, `src/lib.rs:98`) |
| 2 | pkgto-web | `0.11.0` | 0 | PASS @ `0.25.1`, rayon=0 | bump pin; see WASM note |
| 2 | pkkuhn-web | `0.11.0` | 0 | PASS @ `0.25.1`, rayon=0 | bump pin; see WASM note |
| 2 | pktui | `0.25.1` | 0 | PASS @ `0.25.1` | none — upgraded for 4b |
| 2 | pkcore.py | `0.25.1`, `store` | 0 | PASS @ `0.25.1` | none — upgraded for 4a |
| 2 | pkcore.js | `0.11.0`, `store` | 0 | PASS @ `0.25.1` | bump pin; `kind()`-style match, see detail |
| 2 | pkodds | `0.1.4`, `equity` | 0 | FAIL @ `0.25.1` — older break | **behavioural read done: no change** |
| 2 | pknotebook | (via pkcore.py) | 0 | N/A | none — pkcore.py is current |
| 2 | bowery | `0.20.0`, lean | **1** (`button_up` loop) | FAIL @ `0.25.1` — older break | `rand` 0.10; **replace the button loop** |
| 2 | bower | `0.20` + bowery `0.3` | 0 | FAIL @ `0.25.1` — two pkcores | moves with bowery |
| 3 | pkmentalold, cardroom (0.5.0), exgto (0.2.0), expkcalc (0.0.23), pkkuhn-orig (0.0.39), pktest (`=0.0.17`) | — | — | SKIP (stale/retired) | none |

**Main result:** the `0.25.0` break hits no consumer's build. No repo names a
removed `TableAction` case, `TableAction::default`, the old
`TableActionOutOfOrder` shape, or a snapshot. The four repos upgraded for
EPIC-124a Phase 4 all pass. Every failure is one the 0.23.1 audit already
found. The one real finding is behavioural: **bowery** walks the button with
repeated `button_up()` calls, which skips a big blind under the TDA Rule 32
button (see below).

**Consumer list.** The search found no consumer that the 0.23.1 audit did not
already list. `bower`, `bowery` and `pkkuhn-mental` are still missing from the
skill's table.

**WASM note.** All four WASM consumers resolve with `rayon = 0` against
`0.25.1`, because `parallel` has not been a default since `0.15.0`.
`pkgto-web` and `pkkuhn-web` still use default features at their `0.11.0`
pin, where the thread pool is linked. A bump to `0.25.1` alone fixes that.
Declaring `default-features = false` is still the safer form.

## Silent behavioural changes

I looked at each item below.

- **More event-log entries per session hand** (0.25.0). `PokerSession` now
  logs `ShuffleDeck` and `NewHand` at the start of each hand, `AllFoldedTo`
  on a fold-win, and `MoveButton` from `advance_button`. Inherited by
  everyone who reads `event_log`. `HandHistory` skips entries it does not
  convert, so recorded histories do not change. Line counts change:
  pkdealer's `GetEventLog` returns more lines (its tests use `>`). bowery
  slices the log from `event_log.len()` before `start_hand`
  (`src/game.rs:1419`), so its slices gain the two start entries.
- **A refusal no longer writes the log** (0.25.0 DEFECT_053, 0.25.1
  DEFECT_055). An out-of-turn action and a refused `end_hand` change
  nothing. Code that read "log grew" as "something happened" sees less.
- **A start during a hand is refused before it changes anything** (0.25.0
  DEFECT_052): `HandInProgress`, where it was `InsufficientChips` after a
  reshuffle of the live deck. pkdealer's racing `start_hand` callers inherit
  this as a fix.
- **A failed start refunds its blinds but stays in the log** (0.25.1
  DEFECT_054). Callers that slice the log per hand must move their slice
  start past a failed attempt. pkdealer `0.1.27` does. bowery takes
  `log_from` just before `start_hand` and should check its failure path.
- **The button reads the last big blind from the log.** `Table::button_up`
  (and so `advance_button`) finds the last `ForcedBetBigBlind` before the
  last `MoveButton`. A caller that clears `event_log` before moving the
  button falls back to the current big blind seat, which is wrong if that
  player just busted. pkarena0-web `0.2.3` moves the button first, then
  clears.
- **Repeated `button_up()` skips a big blind** (since 0.20.2 DEFECT_044,
  surfaced here). One call moves the big blind to the next player and may
  leave the button on an empty chair (a dead button). A loop that calls
  `button_up` again until the button sits on a player moves the big blind
  past a player. pkarena0-web had this loop and lost it in `0.2.3`.
  **bowery still has it** (`src/game.rs:1496`).
- **`EquityOptions::default()` did not change.** No file under
  `src/analysis/equity/` changed since `v0.23.1`. pkodds answers stay the
  same.
- **Seeded RNG streams did not change.** `git diff v0.23.1..HEAD -- src/bot/`
  touches only a test in `src/bot/sim.rs`.
- **Snapshots:** no consumer calls `snapshot`/`restore` or stores one, so
  `SNAPSHOT_VERSION` 2 reaches nobody.
- **`rusqlite` 0.44:** only pkcore.py and pkcore.js turn on `store`; neither
  names a `rusqlite` type.

## Per-Repo Detail

### pkmental

**Tier:** 1
**Pinned:** `path = "../pkcore"`, `default-features = false`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None.

---

### pkrange

**Tier:** 1
**Pinned:** `git = "ssh://git@github.com/ImperialBower/pkcore.git"`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** FAIL — not pkcore

#### Breakage hits

None.

#### cargo check output

```
error[E0583]: file not found for module `combos`  --> src/lib.rs:11:1
error[E0583]: file not found for module `ranges`  --> src/lib.rs:12:1
```

Same as 0.22.0 and 0.23.1. The local work tree is incomplete (`Cargo.toml`
and `src/` untracked, licenses staged for delete).

---

### pksrv

**Tier:** 1
**Pinned:** `git = "https://github.com/ImperialBower/pkcore.git", branch = "main"`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None.

---

### pkkuhn-mental

**Tier:** 1 (not in the skill's table)
**Pinned:** `pkcore = { version = "0.23", default-features = false }`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None. The code is compatible; the pin needs a bump to `0.25`.

---

### pkdealer

**Tier:** 2
**Pinned:** `0.25.1` in all 7 crates (workspace `0.1.27`)
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None. `advance_button` at `crates/pkdealer_service/src/main.rs` and
`crates/pkdealer_client/examples/demo.rs`.

---

### pkarena0-web

**Tier:** 2
**Pinned:** `0.25.1`, `default-features = false` (+ `entropy`)
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS (`wasm32-unknown-unknown`)
**rayon in tree:** `0`

#### Breakage hits

None. `HandBoundary::settle` calls `advance_button` once.

---

### pkwasm

**Tier:** 2
**Pinned:** `pkcore = { version = "0.11.0", default-features = false, … }`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** FAIL — older break
**rayon in tree:** `0`

#### Breakage hits

None from 0.25.x.

#### cargo check output

```
error[E0599]: no method named `shuffle` found for struct `pkcore::cards::Cards`
  --> src/lib.rs:98:25
```

`Cards::shuffle` needs `entropy` since 0.15.0.

---

### pkgto-web

**Tier:** 2
**Pinned:** `pkcore = "0.11.0"` (default features)
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS (`wasm32-unknown-unknown`)
**rayon in tree:** `0` at `0.25.1`

#### Breakage hits

None. Compatible; the pin needs a bump.

---

### pkkuhn-web

**Tier:** 2
**Pinned:** `pkcore = "0.11.0"` (default features; checked on branch `v021`)
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS (`wasm32-unknown-unknown`)
**rayon in tree:** `0` at `0.25.1`

#### Breakage hits

None. Compatible; the pin needs a bump.

---

### pktui

**Tier:** 2
**Pinned:** `0.25.1`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None. `advance_button` in `src/modes/play.rs` and `src/modes/arena.rs`.

---

### pkcore.py

**Tier:** 2
**Pinned:** `0.25.1`, features `store`, `persistence`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None. `TableAction` `kind()` names every current case; `advance_button`
wrapped (`src/session.rs`). Published as `pkcore` 0.25.1 on PyPI.

---

### pkcore.js

**Tier:** 2
**Pinned:** `pkcore = { version = "0.11.0", features = ["store"] }`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** PASS

#### Breakage hits

None. No grep hit on a removed case. It compiles, so any `TableAction`
match it has uses a wildcard arm. After the bump, check that the new cases
(`ShuffleDeck`, `NewHand`, `AllFoldedTo`, `MoveButton`, `HandAborted`) get
names rather than falling into that arm, as pkcore.py's `kind()` did.

---

### pkodds

**Tier:** 2
**Pinned:** `pkcore = { version = "0.1.4", features = ["equity"] }`
(`crates/pkodds_service/Cargo.toml`)
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** FAIL — older break

#### Breakage hits

None from 0.25.x.

#### cargo check output

```
error[E0432]: unresolved import `pkcore::analysis::equity::compute`
  --> crates/pkodds_service/src/main.rs:43:35
error[E0063]: missing field `dead` in initializer of `pkcore::analysis::equity::EquityRequest`
   --> crates/pkodds_service/src/main.rs:117:24
```

**Behavioural read:** `EquityOptions::default()` is unchanged since
`v0.23.1`. A client that omits a field gets the same answer as before.

---

### pknotebook

**Tier:** 2
**Pinned:** none (drives `pkcore.py`)

No notebook under `notebooks/` names `button_up`, `advance_button`,
`event_log`, `kind`, `restore` or a removed case. pkcore.py is current, so
pknotebook is unblocked.

---

### bowery

**Tier:** 2 (not in the skill's table)
**Pinned:** `pkcore = { version = "0.20.0", default-features = false, … }`
**Resolved under test:** `pkcore v0.25.1`
**cargo check:** FAIL — older break

#### Breakage hits

- `src/game.rs:1496-1505`, `move_button`: calls `table.button_up()` in a
  loop until the button sits on an occupied chair. Compiles, but under the
  Rule 32 button (0.20.2+, so already in the `0.20.x` it resolves today)
  each extra call skips a player's big blind. pkarena0-web had the same loop.
  Its test: four players, the small blind busts; the big blind must go to
  the next seat, and the loop gives it to the seat after.

#### cargo check output

```
error[E0277]: the trait bound `SmallRng: rand_core::Rng` is not satisfied
    --> src/game.rs:1341:60
    --> src/game.rs:1422:45
```

`rand` 0.10, as in 0.23.1.

---

### bower

**Tier:** 2 (not in the skill's table)
**Pinned:** `pkcore = { version = "0.20", … }` and `bowery = "0.3"`
**Resolved under test:** `pkcore v0.25.1` **and** `pkcore v0.20.10` (through
crates.io `bowery` 0.3)
**cargo check:** FAIL — two pkcores

#### Breakage hits

None.

#### cargo check output

```
error[E0308]: mismatched types
   --> bower/src/tables.rs:230:32
    expected `pkcore::hand_history::HandHistory`, found `HandHistory`
```

Not a pkcore break: bower's own pkcore and bowery's differ. It moves when
bowery does. Its `rust-toolchain.toml` (1.99.0) was removed in the scratch
copy; it must go to 1.100.1 too.

---

## Recommended Actions

- **bowery** (`src/game.rs:1496`): replace the `move_button` loop with a
  single `table.button_up()`, or with `session.advance_button()?` where a
  `PokerSession` exists. Add the four-player "small blind busts" test. Then
  `rand` 0.9 → 0.10 (`SmallRng` at `src/game.rs:1341`, `:1422`), pin
  `pkcore = "0.25.1"`, `rust-version` → `1.100.1`. Check the failed-start
  path against the `log_from` slice at `src/game.rs:1419`.
- **bower**: after bowery publishes, bump `bowery` and `pkcore = "0.25.1"`
  together; `rust-toolchain.toml` `channel` 1.99.0 → 1.100.1.
- **pkwasm** (`Cargo.toml`): add `"entropy"` to the pkcore features, pin
  `0.25.1`.
- **pkgto-web**, **pkkuhn-web** (`Cargo.toml`): `pkcore = "0.11.0"` →
  `pkcore = { version = "0.25.1", default-features = false, features = […] }`;
  `rust-version` → `1.100.1`.
- **pkcore.js** (`Cargo.toml`): `0.11.0` → `0.25.1`; give the new
  `TableAction` cases names in any `kind`-style match.
- **pkodds** (`crates/pkodds_service/src/main.rs`): `compute` →
  `EquityEngine::compute`; add `dead: Vec::new()` (or the request's dead
  cards) to `EquityRequest` at `:117`; pin `0.25.1`.
- **pkkuhn-mental** (`Cargo.toml`): `0.23` → `0.25`.
- **pkrange**: restore `src/combos.rs` and `src/ranges.rs`, or remove the
  `mod` lines; not a pkcore issue.
- **`audit-release` skill**: add `bower`, `bowery` and `pkkuhn-mental` to the
  tables; the previous audit asked for this too. The skill writes to
  `docs/RELEASE_AUDIT_<version>.md`, but the audits live in
  `docs/releases/`.
