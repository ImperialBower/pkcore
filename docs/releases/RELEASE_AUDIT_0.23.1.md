# pkcore 0.23.1 — Release Audit

**Date:** 2026-12-18
**Release notes:** none written. The source is the `## [0.23.0]` and
`## [0.23.1]` sections of [`CHANGELOG.md`](../../CHANGELOG.md) and
`git diff v0.22.0..HEAD`.
**pkcore under test:** `main` at `11948b5b` (crate `0.23.1`, on crates.io).
**Later change:** after this audit, Dependabot PR #181 moved `rusqlite` to
0.44, released as `0.24.0`. The same reasoning holds: no consumer names a
`rusqlite` type or has its own `rusqlite`, so no consumer breaks. Read
"0.43" below as "0.43 or later".
**Previous audit:** [`RELEASE_AUDIT_0.22.0`](RELEASE_AUDIT_0.22.0.md). Every
consumer still pins below `0.22.0`, so this audit checks the whole jump, not
only the `0.23.x` changes.

## Breaking Changes Audited

### New in 0.23.0 / 0.23.1

| Old (0.22.0) | New (0.23.x) | Where |
|---|---|---|
| `rusqlite` **0.34** types in the `store` API | `rusqlite` **0.43** types | `HUPResult::open_connection`, `HUPResult::read_db`, `Connect::in_memory_connection`, `Sqlable` methods (`src/analysis/store/db/`) |
| `rust-version = "1.99.0"` | `rust-version = "1.100.1"` | `Cargo.toml` |
| `itertools` 0.14, `zstd` 0.13 | `itertools` 0.15, `zstd` 0.14 | Not named in any public signature. No consumer impact found. |

The only `src/` change is `HUPResult::create_table`
(`src/analysis/store/db/hup.rs:428`), which now calls `execute_batch`.

### Carried from 0.22.0 and older (still unfixed downstream)

| Old | New | Where |
|---|---|---|
| `R: rand::Rng` = `rand` 0.9 | `rand` 0.10 | `BotProfile::decide` (`src/bot/profile.rs:967`), `PokerSession::start_hand_with` (`src/casino/session.rs:352`), `BotDecider::decide_seeded` / `on_new_hand_with_rng` (`&mut dyn rand::Rng`), and the rest of the 0.22.0 table |
| YAML / file methods in the default build | behind a feature (lean default since 0.15.0) | `HandCollection::{from_yaml,to_yaml,save}`, `BotProfile::from_file` |
| `Cards::shuffle` always present | needs the `entropy` feature | `src/cards.rs` |
| `Pluribus::read_in_log` | removed | `src/hand_history/pluribus.rs` |
| `analysis::equity::compute` | removed; `EquityRequest` gains `dead` (EPIC-123) | `src/analysis/equity/` |

## Summary

| Tier | Repo | Pinned | 0.23.x hits | cargo check (resolved version) | Action required |
|------|------|--------|-------------|-------------------------------|-----------------|
| 1 | pkmental | `path` | 0 | PASS @ `0.23.1` | none |
| 1 | pkrange | `git` (default branch) | 0 | FAIL @ `0.23.1` — not pkcore | its work tree is missing `src/combos.rs`, `src/ranges.rs` |
| 1 | pksrv | `git`, `branch = "main"` | 0 | PASS @ `0.23.1` | none |
| 1 *(new)* | pkkuhn-mental | `0.23`, lean | 0 | PASS @ `0.23.1` | none — add to the skill's table |
| 2 | pkdealer (7 crates) | `0.11.0` | 0 | FAIL @ `0.23.1` — older breaks | YAML/file feature; `rand` 0.10 in `pkdealer_client` example |
| 2 | pkarena0-web | `0.12.1` | 0 | FAIL @ `0.23.1`, rayon=0 — older breaks | add `entropy`, then `rand` 0.10; MSRV 1.94.1 → 1.100.1 |
| 2 | pkwasm | `0.11.0` | 0 | FAIL @ `0.23.1`, rayon=0 — older break | add `entropy` |
| 2 | pkgto-web | `0.11.0` | 0 | PASS @ `0.23.1`, rayon=0 | bump pin; MSRV 1.94.1 → 1.100.1; see WASM note |
| 2 | pkkuhn-web | `0.11.0` | 0 | PASS @ `0.23.1`, rayon=0 | bump pin; MSRV 1.94.1 → 1.100.1; see WASM note |
| 2 | pktui | `0.11.0` | 0 | FAIL @ `0.23.1` — older break | `rand` 0.10; MSRV 1.94.1 → 1.100.1 |
| 2 | pkcore.py | `0.11.0`, `store` | 0 | FAIL @ `0.23.1` — older break | `Pluribus::read_in_log` is gone |
| 2 | pkcore.js | `0.11.0`, `store` | 0 | PASS @ `0.23.1` | bump pin |
| 2 | pkodds | `0.1.4`, `equity` | 0 | FAIL @ `0.23.1` — older break | **behavioural read done: no change** |
| 2 | pknotebook | (via pkcore.py) | 0 | N/A | blocked by pkcore.py |
| 2 | bowery | `0.20.0` | **1 (MSRV)** | FAIL @ `0.23.1` | `rand` 0.10; `rust-version` 1.99.0 → 1.100.1 |
| 2 | bower | `0.20` + bowery `0.3` | **1 (MSRV)** | FAIL @ `0.23.1` — **new 0.23.0 break** | `rust-toolchain.toml` 1.99.0 → 1.100.1; then move with bowery |
| 3 | pkmentalold, cardroom (0.5.0), exgto (0.2.0), expkcalc (0.0.23), pkkuhn-orig (0.0.39), pktest (`=0.0.17`) | — | — | SKIP (stale/retired) | none |

**Main result:** the `rusqlite` 0.43 break hits no consumer. Only
`pkcore.py` and `pkcore.js` turn on `store`, and neither calls a method that
returns a `rusqlite` type. The only new 0.23.x break is the **MSRV**: `bower`
pins its toolchain to 1.99.0 and stops before compiling anything. Every other
failure is the same one the 0.22.0 audit found. No consumer has moved since.

**MSRV note.** pkcore 0.23.x needs rustc 1.100.1. `rust-version` is advice
for cargo, not a gate, except where a repo pins its toolchain. Only `bower`
pins its toolchain (`channel = "1.99.0"`). Six repos still declare a lower
`rust-version` (pkmental 1.94.1, pkrange 1.85.1, pkarena0-web, pkgto-web,
pkkuhn-web and pktui 1.94.1, bowery 1.99.0). They build here on 1.100.1, but
the number they declare is wrong once they bump. pkmental tracks the working
tree, so its `1.94.1` is already wrong today.

## Silent behavioural changes

I looked at each item below.

- **`HUPResult::create_table` now makes the two indexes.** Under `rusqlite`
  0.34, `execute` ran only the first statement of the SQL, so
  `nlh_headsup_result` was made without its two indexes. `execute_batch` runs
  all three. On the next call, an old database gets the indexes too
  (`create index if not exists`). Results do not change. Lookups get faster.
  It reaches pkcore.py and pkcore.js if they call `create_table`. Neither
  does.
- **`u64` columns:** `fallible_uint` keeps the 0.34 behaviour. A value above
  `i64::MAX` is an error, the same as before.
- **`EquityOptions::default()` did not change.** No file under
  `src/analysis/equity/` changed since `v0.22.0`. pkodds answers stay the
  same.
- **Seeded RNG streams did not change.** No RNG code changed since `v0.22.0`.
- **Carried from 0.21.0 and 0.22.0, still not adopted by anyone.** See the
  0.22.0 audit's list: `act_*` returns `NoActionPending` /
  `BettingNotReopened`; equal blinds start at UTG; a short all-in does not
  reopen; over-stack bets are refused; money values that are not finite are
  refused. pkdealer, pktui, pkarena0-web and bowery drive a `Table` and get all
  of these when they bump.

## Per-Repo Detail

### pkmental

**Tier:** 1
**Pinned:** `path = "../pkcore"`, `default-features = false`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS

#### Breakage hits

None. `rust-version = "1.94.1"` is below pkcore's 1.100.1.

---

### pkrange

**Tier:** 1
**Pinned:** `git = "ssh://git@github.com/ImperialBower/pkcore.git"`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — not pkcore

#### Breakage hits

None.

#### cargo check output

```
error[E0583]: file not found for module `combos`  --> src/lib.rs:11:1
error[E0583]: file not found for module `ranges`  --> src/lib.rs:12:1
```

Same as 0.22.0. The local work tree is incomplete (`Cargo.toml` shows as
untracked). Last commit 2025-07-25.

---

### pksrv

**Tier:** 1
**Pinned:** `git = "https://github.com/ImperialBower/pkcore.git", branch = "main"`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS

#### Breakage hits

None.

---

### pkkuhn-mental (new)

**Tier:** 1 (study crate, pins the newest minor)
**Pinned:** `pkcore = { version = "0.23", default-features = false }`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS

#### Breakage hits

None. It is not in the `/audit-release` consumer table yet. It already
declares `rust-version = "1.100.1"`.

---

### pkdealer

**Tier:** 2
**Pinned:** `0.11.0` in 7 crates
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older breaks

#### Breakage hits

None from 0.23.x. The 0.22.0 break is still there:
`crates/pkdealer_client/examples/demo.rs:97` hands a `rand` 0.9 `SmallRng` to
`BotProfile::decide`. (`cargo check --workspace` does not build examples, so
this one shows only under `--all-targets` once the libs compile.)

#### cargo check output (older breaks, there before 0.22.0)

```
error[E0599]: no associated function `from_yaml` for `HandCollection`
    --> crates/pkdealer_costsim/src/app.rs:129:21
    --> crates/pkdealer_boss/src/app.rs:86:25
error[E0599]: no associated function `from_file` for `BotProfile`
    --> crates/pkdealer_agent_rules/src/main.rs:851:20
error[E0599]: no method `to_yaml` for `HandCollection`
    --> crates/pkdealer_service/src/main.rs:1159:27, :2477:33
```

The 0.22.0 audit listed `pkdealer_boss/src/app.rs:103,154` and
`pkdealer_client/examples/demo.rs:344` (`save`) too. The compiler stops at the
first error per crate, so expect them again after the first fixes.

---

### pkarena0-web

**Tier:** 2
**Pinned:** `0.12.1`, `default-features = false`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older breaks
**rayon in tree:** `0`

#### Breakage hits

None from 0.23.x. `rust-version = "1.94.1"` must move to 1.100.1.
`decide_seeded` / `on_new_hand_with_rng` call sites: `src/lib.rs:1469`,
`:1888`, `:2733`, `:2776`, `:2781`, `:2982`, `:3111`, `:3112`.

#### cargo check output

As pinned (no `entropy`):

```
error: The wasm32-unknown-unknown targets are not supported by default; you
may need to enable the "wasm_js" configuration flag.
   --> getrandom-0.3.4/src/backends.rs:194:17
```

With `"entropy"` added to the pkcore features (tried in the scratch copy):

```
error[E0277]: the trait bound `SmallRng: DerefMut` is not satisfied
    --> src/lib.rs:1469:77
    --> src/lib.rs:1888:50
```

So: `entropy` fixes the getrandom shim, and then the `rand` 0.10 move is next.

---

### pkwasm

**Tier:** 2
**Pinned:** `0.11.0`, `default-features = false`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older break
**rayon in tree:** `0`

#### Breakage hits

None from 0.23.x.

#### cargo check output

```
error[E0599]: no method named `shuffle` found for struct `pkcore::cards::Cards`
  --> src/lib.rs:98:25
```

---

### pkgto-web

**Tier:** 2
**Pinned:** `0.11.0` (default features)
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS (wasm32)
**rayon in tree:** `0`

#### Breakage hits

None. Uses `HUPResult` as a value (`src/lib.rs:106`), not the `rusqlite`
methods. rayon is 0 because `parallel` left the default set; still declare
`default-features = false` (WASM rule). `rust-version` 1.94.1 → 1.100.1.

---

### pkkuhn-web

**Tier:** 2
**Pinned:** `0.11.0` (default features)
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS (wasm32)
**rayon in tree:** `0`

#### Breakage hits

None. Same WASM and `rust-version` notes as pkgto-web.

---

### pktui

**Tier:** 2
**Pinned:** `0.11.0`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older break

#### Breakage hits

None from 0.23.x. `rust-version` 1.94.1 → 1.100.1.

#### cargo check output

```
error[E0277]: the trait bound `SmallRng: rand_core::Rng` is not satisfied
   --> src/modes/arena.rs:335:80
   --> src/modes/play.rs:509:82
```

---

### pkcore.py

**Tier:** 2
**Pinned:** `0.11.0`, features `store`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older break

#### Breakage hits

None from 0.23.x. It wraps `HUPResult` (`src/lib.rs:23`, `:1639`) but calls
none of `open_connection`, `read_db`, `in_memory_connection` or `Sqlable`.

#### cargo check output

```
error[E0599]: no associated function `read_in_log` for `Pluribus`
    --> src/lib.rs:1888:21
```

---

### pkcore.js

**Tier:** 2
**Pinned:** `0.11.0`, features `store`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** PASS

#### Breakage hits

None. Turns on `store` but names no `rusqlite` type. Code is compatible; only
the pin needs bumping.

---

### pkodds

**Tier:** 2
**Pinned:** `0.1.4`, features `equity`
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL — older break

#### Breakage hits

None from 0.23.x.

#### cargo check output

```
error[E0432]: unresolved import `pkcore::analysis::equity::compute`
  --> crates/pkodds_service/src/main.rs:43:35
error[E0063]: missing field `dead` in initializer of `EquityRequest`
  --> crates/pkodds_service/src/main.rs:117:24
```

**Behavioural read:** no file under `src/analysis/equity/` changed between
`v0.22.0` and `0.23.1`, so `EquityOptions::default()` is unchanged. pkodds is
not a git repo locally.

---

### pknotebook

Depends on `pkcore.py`, which fails, so it is blocked. No `.ipynb` or `.py`
file names `HUPResult`, `open_connection`, `read_db` or `sqlite`.

---

### bowery

**Tier:** 2
**Pinned:** `0.20.0`, `default-features = false`, `rand` 0.9
**Resolved under test:** `pkcore v0.23.1`
**cargo check:** FAIL

#### Breakage hits

- MSRV: `rust-version = "1.99.0"` (0.23.0 needs 1.100.1).
- `rand` 0.10 (0.22.0): `src/game.rs:1341` (`BotProfile::decide`),
  `src/game.rs:1422` (`PokerSession::start_hand_with`).

#### cargo check output

```
error[E0277]: the trait bound `SmallRng: rand_core::Rng` is not satisfied
    --> src/game.rs:1341:60
    --> src/game.rs:1422:45
```

---

### bower

**Tier:** 2
**Pinned:** `pkcore = "0.20"`, `bowery = "0.3"` (workspace deps); toolchain
`1.99.0`
**Resolved under test:** `pkcore v0.23.1` (one copy, with bowery rewritten to
the local scratch copy)
**cargo check:** FAIL — **new 0.23.0 break**

#### Breakage hits

- `rust-toolchain.toml` `channel = "1.99.0"` and `rust-version = "1.99.0"`.

#### cargo check output

```
error: rustc 1.99.0 is not supported by the following package:
  pkcore@0.23.1 requires rustc 1.100.1
```

With `cargo +1.100.1`, it then fails in bowery with the two `rand` errors
above. bower has no pkcore code breaks of its own.

---

## Recommended Actions

Fix in this order. The first two need nothing but pins.

1. **pkcore.js** — `Cargo.toml`: `pkcore = { version = "0.23.1", features = ["store"] }`.
   Builds as is.
2. **pkgto-web, pkkuhn-web** — `Cargo.toml`: `pkcore = { version = "0.23.1",
   default-features = false, features = [...] }` listing only what they use;
   `rust-version = "1.100.1"`.
3. **pkwasm** — add `"entropy"` to the pkcore features (for
   `Cards::shuffle`, `src/lib.rs:98`); pin `0.23.1`.
4. **bowery** — `rand = "0.10"`; at `src/game.rs:1341` and `:1422`, build the
   `SmallRng` from `rand` 0.10; change `use rand::Rng` to `use rand::RngExt`
   where it calls `random` / `random_range`; `rust-version = "1.100.1"`; pin
   `0.23.1`. Publish it.
5. **bower** — `rust-toolchain.toml` `channel = "1.100.1"`,
   `rust-version = "1.100.1"`; workspace deps `pkcore = "0.23"` and the new
   bowery version. One pkcore copy then.
6. **pktui** — `rand = "0.10"`; fix `src/modes/arena.rs:335`,
   `src/modes/play.rs:509`; `rust-version = "1.100.1"`; pin `0.23.1`.
7. **pkarena0-web** — add `"entropy"` to the pkcore features; `rand = "0.10"`;
   `decide_seeded` / `on_new_hand_with_rng` now take `&mut dyn rand::Rng` —
   fix `src/lib.rs:1469`, `:1888` (and the test sites listed above); drop
   `getrandom` 0.2 if nothing else needs it; `rust-version = "1.100.1"`; pin
   `0.23.1`.
8. **pkdealer** — turn on pkcore's YAML/file feature in `pkdealer_costsim`,
   `pkdealer_boss`, `pkdealer_service`, `pkdealer_agent_rules` and
   `pkdealer_client` (for `HandCollection::{from_yaml,to_yaml,save}` and
   `BotProfile::from_file`); `rand = "0.10"` in `pkdealer_client` and fix
   `examples/demo.rs:97`; pin `0.23.1` in all 7 crates. Decide what
   `--preflop-charts solver` means first (RELEASE_AUDIT_0.12.1).
9. **pkcore.py** — replace `Pluribus::read_in_log` at `src/lib.rs:1888` with
   the current Pluribus reader; pin `0.23.1`. That unblocks pknotebook.
10. **pkodds** — replace the `analysis::equity::compute` import
    (`crates/pkodds_service/src/main.rs:43`) with the current equity entry
    point; add `dead: Cards::default()` (or the client's dead cards) to the
    `EquityRequest` at `:117`; pin `0.23.1`.
11. **pkmental** — `rust-version = "1.100.1"` (it builds the working tree).
12. **pkrange** — restore `src/combos.rs` and `src/ranges.rs`, or retire it to
    Tier 3.
13. **`/audit-release` skill** — add `pkkuhn-mental` to Tier 1 and `bowery` /
    `bower` to Tier 2. The 0.22.0 audit asked for the last two as well.

Every consumer that bumps also takes the 0.21.0 table-guard behaviour (see
*Silent behavioural changes*).
