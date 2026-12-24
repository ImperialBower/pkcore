# pkcore 0.26.0 — Release Audit

**Date:** 2026-12-24
**Release notes:** none written. The source is the `## [0.25.2]` to
`## [0.26.0]` sections of [`CHANGELOG.md`](../../CHANGELOG.md) and
`git diff v0.25.3..v0.26.0 -- src/`.
**pkcore under test:** `v0.26.0` at `44cff837`, which is on crates.io.
**Previous audit:** [`RELEASE_AUDIT_0.25.1`](RELEASE_AUDIT_0.25.1.md).

**Main result:** no consumer breaks. All 12 Rust repos build against `0.26.0`.
One consumer, `pkcore.py`, gets different solver results without a build error.

## Breaking Changes Audited

| Old | New | Found downstream |
|---|---|---|
| `SolverConfig { .. }` by field name | new field `check_every` | nowhere |
| `BetSizings { .. }` by field name | new field `all_in` | nowhere |
| `match` on every `gto::game_tree::Action` | new case `AllIn` | nowhere |
| `match` on every `SolverError` | new cases `Range`, `Profile` | nowhere |

`PlayerAction::AllIn` and `ActionType::AllIn` are other types. They did not
change.

## Summary

| Tier | Repo | Pinned | Hits | cargo check | Tests | Action required |
|---|---|---|---|---|---|---|
| 1 | pkmental | `path`, lean | 0 | PASS @ `0.26.0` | — | none |
| 1 | pksrv | `git`, `branch = "main"` | 0 | PASS @ `0.26.0` | — | none |
| 2 | pkdealer | `0.25.1` in 7 crates | 0 | PASS @ `0.26.0` | 443 tests pass | bump 7 pins |
| 2 | pkarena0-web | `0.25.1`, lean | 0 | PASS @ `0.26.0`, rayon=0 | 32 tests pass | bump pin |
| 2 | pkgto-web | `0.11.0`, default features | 0 | PASS @ `0.26.0`, rayon=0 | — | bump pin; WASM note |
| 2 | pkkuhn-web | `0.11.0`, default features | 0 | PASS @ `0.26.0`, rayon=0 | — | bump pin; WASM note |
| 2 | pktui | `0.25.1` | 0 | PASS @ `0.26.0` | 226 tests pass | bump pin |
| 2 | pkcore.py | `0.25.1`, `store`, `persistence` | 0 | PASS @ `0.26.0` | not run (needs maturin) | bump pin; **read the solver change** |
| 2 | pkcore.js | `0.11.0`, `store` | 0 | PASS @ `0.26.0` | — | bump pin |
| 2 | pknotebook | via `pkcore.py` | 0 | N/A (Python) | — | none |
| 2 | pkkuhn-mental | `0.23`, lean | 0 | PASS @ `0.26.0` | — | bump pin |
| 2 | bowery | `0.25.1`, lean | 0 | PASS @ `0.26.0`, rayon=0 | 282 tests pass | bump pin, publish |
| 2 | bower | `0.25.1`, lean, and bowery `0.4` | 0 | PASS @ `0.26.0` (with local bowery) | — | bump **after** bowery is published |
| 3 | pkmentalold (`path`), cardroom (0.5.0), exgto (0.2.0), expkcalc (0.0.23), pkkuhn-orig (0.0.39), pktest (`=0.0.17`), pkrange (`git`), pkwasm (0.11.0), pkodds (0.1.4) | — | — | SKIP (paused, stale or retired) | — | none |

The consumer search found no repo that the skill does not list.

**WASM note.** All four browser builds have no rayon at `0.26.0`. `pkgto-web`
and `pkkuhn-web` still pin `0.11.0` with default features, where the thread pool
is linked. The bump alone fixes that. `default-features = false` is still safer.

## Silent behavioural changes

- **`Solver::solve` can stop early.** The default target is 0.1 chips a hand.
  Before, a solve always ran `max_iterations`. **Inherited by `pkcore.py`**
  (`src/lib.rs:3606`), and no other consumer runs this solver. Python cannot set
  the target: its `SolverConfig` has no such method. Measured with stack 1000 and
  pot 200, `0.25.3` against `0.26.0`:

  | Spot | Iterations | Exploitability |
  |---|---|---|
  | KK+ vs AKs, 2h 3d 4c 5s 6h | 10,000 → 25 | 0.0000 → 0.0015 |
  | AA,QQ vs KK, Jd 8c 5h 3s 2d | 10,000 → 9,600 | 0.0956 → 0.0991 |
  | TT+,AQs+ vs 99+,AJs+, Kh 8d 5c 3s 2d | 10,000 → 10,000 | 0.1608 → 0.1608 |

  The caller must decide if 0.1 chips is good enough. If not, `pkcore.py` needs a
  way to set the target. `Solver::iterate` did not change.
- **A repeated card is refused** (`0.25.4`, [DEFECT_056](../defects/DEFECT_056_repeated_card_in_a_game.md)).
  In `pkcore.py`, `Game.flop_eval` and `Game.turn_eval` return `None`, and
  `turn_nuts_display` and `river_display` return an empty string. The docs there
  give a missing board card as the only reason. `Versus` odds at the flop and
  turn skip such deals. In `pktui` the odds panel shows nothing. How a table pays
  its pots did not change.
- **`SolverCache` entries miss once** after the upgrade. No consumer uses it.

## Per-Repo Detail

### pkmental

**Tier:** 1 · **Pinned:** `path`, lean (CURRENT)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

No use of the solver, `Game` odds or toy games.

### pksrv

**Tier:** 1 · **Pinned:** `git`, `branch = "main"` (CURRENT)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

No source file names pkcore, so this PASS proves only that the crate links. `src/`: no hit.

### pkdealer

**Tier:** 2 · **Pinned:** `0.25.1` in 7 crates (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

No hits. `BettingStructure`, `GamePhase` and `PlayerAction` did not change. `PreflopCharts::Solver` is a chart name, not the GTO solver.

### pkarena0-web

**Tier:** 2 · **Pinned:** `0.25.1`, lean (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

No breakage. It uses `BetSize` (`src/lib.rs:2108`), which did not change, and not `BetSizings`.

### pkgto-web

**Tier:** 2 · **Pinned:** `0.11.0`, default features (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

No hits.

### pkkuhn-web

**Tier:** 2 · **Pinned:** `0.11.0`, default features (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

Uses `KuhnCfr` and the Kuhn types (`src/lib.rs:1`, `:384`, `:435`). `src/games/kuhn.rs` only gained derives and new types. The training code did not change. Audited on branch `v021`, which is checked out.

### pktui

**Tier:** 2 · **Pinned:** `0.25.1` (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

`src/ui/odds.rs:106` calls `Game::street_equities(..).ok()?`. A repeated card now gives no odds. A real deal cannot have one.

### pkcore.py

**Tier:** 2 · **Pinned:** `0.25.1`, `store`, `persistence` (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

No breakage: it builds with `BetSizings::new` and `uniform` (`src/lib.rs:3446`, `:3454`) and `SolverConfig::new` (`:3493`), never by field name, and matches no `Action` or `SolverError`. Behaviour: see above.

### pkcore.js

**Tier:** 2 · **Pinned:** `0.11.0`, `store` (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

No hits.

### pknotebook

**Tier:** 2 · **Pinned:** via `pkcore.py` (—)
**cargo check:** N/A
**Breakage hits:** None

No notebook uses the river `Solver`. `expected_value.ipynb` uses Kuhn CFR and `combined_odds_at_deal`; neither changed.

### pkkuhn-mental

**Tier:** 2 · **Pinned:** `0.23`, lean (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS
**Breakage hits:** None

Uses the Kuhn types only. They gained `Ord`, which breaks nothing. `src/error.rs:73` names `PKError::DuplicateCard`, which is unchanged.

### bowery

**Tier:** 2 · **Pinned:** `0.25.1`, lean (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

No hits. **Behavioural read done:** `move_button` and `button_up` are gone. `src/game.rs:1403` sets the button from the file.

### bower

**Tier:** 2 · **Pinned:** `0.25.1`, lean, and bowery `0.4` (BEHIND)
**Resolved under test:** `pkcore v0.26.0` · **cargo check:** PASS (with local bowery)
**Breakage hits:** None

No hits. Toolchain channel `1.100.1`, the same as pkcore.

## Recommended Actions

1. **pkcore.py:** in `Cargo.toml`, set pkcore to `0.26.0`. In `src/lib.rs`, let
   `SolverConfig` set `target_exploitability` and `max_iterations`. Fix the doc at
   `:3561`: the unit is chips per hand, not milli-big-blinds. Add "or a card is
   repeated" to the docs of `flop_eval`, `turn_eval`, `turn_nuts_display` and
   `river_display`.
2. **bowery, then bower:** set pkcore to `0.26.0` in `bowery/Cargo.toml` and
   publish bowery. Then bump pkcore and bowery in `bower/Cargo.toml` together. If
   bower moves first, it holds two copies of pkcore.
3. **pkdealer** (7 `crates/*/Cargo.toml`), **pktui**, **pkarena0-web**,
   **pkkuhn-mental**: set pkcore to `0.26.0`. No code change is needed.
4. **pkgto-web**, **pkkuhn-web**, **pkcore.js**: set pkcore to `0.26.0` from
   `0.11.0`. They build. Add `default-features = false` to the two web crates.

None of these is urgent. A published pin does not move by itself.

## How this was checked

Each repo was copied, its pkcore dependency was pointed at `v0.26.0`, and its lock
file was removed. `cargo tree` showed `pkcore v0.26.0` before each check. The
copies are deleted, and no consumer repo was changed. In the browser repos, only
the library was built for `wasm32-unknown-unknown`.
