# pkcore 0.29.0 — Release Audit

**Date:** 2027-01-01
**Release notes:** none written. The source is the `## [0.26.1]` to
`## [0.29.0]` sections of [`CHANGELOG.md`](../../CHANGELOG.md).
**pkcore under test:** `0.29.0` at `1c002e6b` (`main`). **It is not released
yet**; the latest release is `0.28.4`.
**Previous audit:** [`RELEASE_AUDIT_0.26.0`](RELEASE_AUDIT_0.26.0.md).

**Main result:** nothing stops the release. 11 of 12 Rust repos build with no
change. `pktoy` (branch `mental-goal`) needs `pkkuhn-mental` to move first. One
test in `pktui` and one in `pkarena0-web` must change; the apps are right. The
bots and the odds give different results, and that is from fixes.

## Breaking Changes Audited

| Since | Old | New | Found downstream |
|---|---|---|---|
| `0.29.0` | `impl TabularSolver` | one more required method, `public_states_visited` | nowhere |
| `0.29.0` | `ConvergencePoint { .. }` by field name | new field `public_states_visited` | nowhere |
| `0.28.0` | `Pile::add`, `swap` | `PileAdd`, `PileSwap` | nowhere |
| `0.28.0` | `Pile::the_nuts`, `evals` | `PileNuts` | nowhere |
| `0.28.0` | `impl Pile` | the moved methods go to the new traits | nowhere |
| `0.28.0` | `Unsupported::Raises` | removed | nowhere |
| `0.28.0` | `BetSizings { .. }` by field name | new field `max_raises` | nowhere |

`pkcore.js` and `pkcore.py` import `Pile`, but use only methods that did not move.
`pktoy` `games/cycle/src/cycle.rs:130` implements `ExtensiveGame`. The new
`public_outcomes` has a default, so it needs no change.

## Summary

| Tier | Repo | Pinned | Hits | cargo check | Tests at `0.29.0` | Action required |
|---|---|---|---|---|---|---|
| 1 | pkmental | `path`, lean | 0 | PASS @ `0.29.0` | 91 pass | none |
| 1 | pksrv | `git`, `branch = "main"` | 0 | PASS @ `0.29.0` | it has none | none |
| 2 | pkdealer (7 crates) | `0.25.1` | 0 | PASS @ `0.29.0` | 443 pass | bump 7 pins |
| 2 | pkarena0-web | `0.25.1`, lean | 0 | PASS @ `0.29.0`, rayon=0 | 31 pass, **1 fails** | bump pin, **change one test** |
| 2 | pkgto-web | `0.28.1`, default features | 0 | PASS @ `0.29.0`, rayon=0 | 1 passes | bump pin |
| 2 | pktoy (4 crates) | `0.27.1`, lean | 0 | **FAIL** alone; PASS @ `0.29.0` with a bumped `pkkuhn-mental`, rayon=0 | 187 pass | bump **after** `pkkuhn-mental` |
| 2 | pktui | `0.25.1` | 0 | PASS @ `0.29.0` | 225 pass, **1 fails** | bump pin, **change one test** |
| 2 | pkcore.py | `0.27.1`, `store`, `persistence` | 0 | PASS @ `0.29.0` | 268 pytest pass | bump pin |
| 2 | pkcore.js | `0.11.0`, `store` | 0 | PASS @ `0.29.0` | not run (needs a Node build) | bump pin; **read the `Dealer` change** |
| 2 | pknotebook | via `pkcore.py` | 0 | N/A (Python) | — | run one notebook again |
| 2 | pkkuhn-mental | `0.27`, lean | 0 | PASS @ `0.29.0` | 166 pass with `solutions` | bump pin **before** `pktoy` |
| 2 | bowery | `0.27.1`, lean | 0 | PASS @ `0.29.0`, rayon=0 | 282 pass | bump pin, publish |
| 2 | bower | `0.25.1`, lean, and bowery `0.4` | 0 | PASS @ `0.29.0` (with local bowery) | 1306 pass | bump **after** bowery is published |
| 3 | pkmentalold (`path`), cardroom (0.5.0), exgto (0.2.0), expkcalc (0.0.23), pkkuhn-orig (0.0.39), pktest (`=0.0.17`), pkrange (`git`), pkwasm (0.11.0), pkodds (0.1.4) | — | — | SKIP (paused, stale or retired) | — | none |

The consumer search found no repo that the skill does not list. It found a new
crate in a known repo: `pktoy/games/mental`, on branch `mental-goal`.

## Silent behavioural changes

### `abort_hand` does not move the button (`0.27.2`, DEFECT_068)

After an aborted hand, the same player still owes the big blind, so the next
`button_up` leaves the button where it is. Two tests use `abort_hand` as a fast way
to end a hand, and then expect the button to move:

- `pkarena0-web` `src/lib.rs:4454`,
  `settle__small_blind_busts__big_blind_moves_one_player`
- `pktui` `src/modes/play.rs:1003`, `settle_between_hands_advances_the_button`

Both pass at `0.25.1` and fail at `0.29.0`. **Confirmed by run:** both pass at
`0.29.0` when each player but the big blind folds and the test calls `end_hand`.
The apps call `abort_hand` only after an engine error, where the new rule is right
(`pkdealer_service/src/main.rs:2295`, `pkarena0-web/src/lib.rs:1404`,
`pktui/src/modes/play.rs:576` and `arena.rs:384`).

### Bots play more hands (`0.28.4`, DEFECT_074)

`K2s+` gave no hands. It gives 44 now. Bot files in two repos use it:

| Range in the file | Combos at `0.25.1` | Combos at `0.29.0` |
|---|---|---|
| `22+, A2s+, K2s+, Q8s+, … K8o+, Q9o+` | 414 (31.2%) | 458 (34.5%) |
| `22+, A2s+, K2s+, Q8s+, … Q9o+, J9o+` | 438 (33.0%) | 482 (36.3%) |
| `22+, A2s+, K2s+, Q6s+, … K7o+, Q8o+` | 442 (33.3%) | 486 (36.7%) |

- **pkdealer:** `data/bots/strong_all_on.yaml`, `weak_all_off.yaml`.
- **pkarena0-web:** `data/bots/standard.yaml`, `strong.yaml`.

pkcore's own position charts have the same ranges
(`src/bot/position_ranges.rs:252`, `:345`, `:468`), so each bot that uses them
changes too. This is what the files always asked for. Do not compare bot win rates
from before and after the bump.

pkcore now refuses a bot file with a broken range. **All the bot files load:** 10 in
`pkdealer` and 25 profiles in `pkarena0-web`.

### Different numbers, no code to change

| Change | Who gets it |
|---|---|
| The heads-up preflop chart had 39,395 wrong rows (`0.28.1`) | `pkcore.py` (`hups_at_deal`), `pknotebook` (`expected_value.ipynb`), and `pkdealer` with `--preflop-charts hup`. `pkgto-web` has it already |
| Sampled odds with two or more range seats (`0.28.4`) | `pkcore.py` (`EquityRequest`); bots that have real equity turned on, in `pkdealer`, `pkarena0-web` and `pktui`. Not `bowery`: it asks only about exact hands (`src/odds.rs:169`) |
| `Ev` counts a draw (`0.26.1`) | `pkcore.py` (`Ev`) |
| Turn odds use the turn card (`0.26.1`) | `pkcore.py` (`combined_odds_at_turn`, `RangeEquity`) |
| PFR, check-raise and 4-bet counts (`0.28.4`), positions (`0.27.1`) | `pkdealer_agent_rules`, `pkarena0-web` |
| Bot positions with an empty button or small-blind chair (`0.26.2`, `0.26.3`) | `pkdealer`, `pkarena0-web`, `pktui` |
| `QJ+` gives A-K, not A-J. Dash ranges such as `K9s-K6s` give hands. `AKs-QJo` is an error (`0.28.4`) | `pkgto-web` (the user types the range; an error shows as a message), `pkcore.py` |

### `Dealer` refuses more (`0.26.2`, `0.28.4`)

`pkcore.js` and `pkcore.py` both wrap `Dealer`. `Ready` during a hand now gives
`HandInProgress`. `start_hand` for Stud and Razz gives `InvalidAction`, and it
leaves out players with no chips. A caller must handle these errors. Use
`PokerSession` for Stud and Razz.

## Per-Repo Detail

### pkmental

**Tier:** 1 · **Pinned:** `path`, lean (CURRENT)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

### pksrv

**Tier:** 1 · **Pinned:** `git`, `branch = "main"` (CURRENT, but its local
`Cargo.lock` still has `0.0.8`)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

It has no tests, so this proves only that it builds.

### pkdealer

**Tier:** 2 · **Pinned:** `0.25.1` in 7 crates (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

**Closes an old open item.** The `0.12.1` audit said that `--preflop-charts solver`
does nothing, because the crate does not turn on `equity`. That is not true now.
`equity` is a default feature since `0.15.0`, and `cargo tree -e features` shows it
in `pkdealer_agent_rules`.

### pkarena0-web

**Tier:** 2 · **Pinned:** `0.25.1`, lean (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None. One test fails, see `abort_hand` above.

### pkgto-web

**Tier:** 2 · **Pinned:** `0.28.1`, default features (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

**WASM note.** It still does not say `default-features = false`. Since `0.15.0` the
default has no thread pool, so there is no fault today. It is only safer.

### pktoy

**Tier:** 2 · **Pinned:** `0.27.1`, lean, `tabular` (BEHIND). Audited on branch
`mental-goal`, which is checked out. `main` does not have `games/mental`.
**Resolved under test:** `pkcore v0.29.0`, and `v0.27.2` beside it
**cargo check:** FAIL; PASS with a bumped `pkkuhn-mental`, rayon=0
**Breakage hits:** None in its own code

`games/mental/Cargo.toml:21` takes `pkkuhn-mental` from git at `d98f5002`, which
needs pkcore `0.27`. Bump only pkcore, and the build has two copies:

```
error[E0308]: mismatched types
  --> games/mental/src/dealer.rs:79:54
79 |  Self::Cheating => TrustedDealer::stacked(Self::STACK),
   |  expected `pkcore::games::kuhn::KuhnCard`, found `KuhnCard`
note: there are multiple different versions of crate `pkcore` in the dependency graph
```

### pktui

**Tier:** 2 · **Pinned:** `0.25.1` (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None. One test fails, see `abort_hand` above.

### pkcore.py

**Tier:** 2 · **Pinned:** `0.27.1`, `store`, `persistence` (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

It builds `BetSizings` with functions (`src/lib.rs:3463`, `:3472`), not by field
name. Python has no way to set `max_raises` yet.

### pkcore.js

**Tier:** 2 · **Pinned:** `0.11.0`, `store` (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

The oldest pin, so it gets every result change since `0.11.0`. The JavaScript tests
were not run.

### pknotebook

**Tier:** 2 · **Pinned:** via `pkcore.py`
**cargo check:** N/A
**Breakage hits:** None

`notebooks/expected_value.ipynb` uses `combined_odds_at_deal`. Run it again after
`pkcore.py` moves: its saved numbers can change.

### pkkuhn-mental

**Tier:** 2 · **Pinned:** `0.27`, lean (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS
**Breakage hits:** None

113 tests fail without `--features solutions`. Those are the learner's empty
exercises, on purpose.

### bowery

**Tier:** 2 · **Pinned:** `0.27.1`, lean (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS, rayon=0
**Breakage hits:** None

**Behavioural read:** `src/` has no `button_up` and no `abort_hand`, so the button
change does not touch it.

### bower

**Tier:** 2 · **Pinned:** `0.25.1`, lean, and bowery `0.4` (BEHIND)
**Resolved under test:** `pkcore v0.29.0` · **cargo check:** PASS (with local bowery)
**Breakage hits:** None

Toolchain channel `1.100.1`.

---

## Recommended Actions

0. **pkcore:** release `0.29.0`. Nothing here stops it.
1. **pkkuhn-mental, then pktoy:** set pkcore to `0.29` in `pkkuhn-mental/Cargo.toml`
   and push. Then set pkcore to `0.29.0` in `pktoy/Cargo.toml` and the new `rev` in
   `pktoy/games/mental/Cargo.toml`, together.
2. **pktui** and **pkarena0-web:** set pkcore to `0.29.0`. In the two tests named
   above, end the hand with folds and `end_hand`, not with `abort_hand`.
3. **pkdealer:** set pkcore to `0.29.0` in the 7 `crates/*/Cargo.toml`.
4. **pkcore.py:** set pkcore to `0.29.0` and publish. Then run
   `pknotebook/notebooks/expected_value.ipynb` again.
5. **bowery, then bower:** set pkcore to `0.29.0` in `bowery/Cargo.toml` and publish
   bowery. Then bump pkcore and bowery in `bower/Cargo.toml` together.
6. **pkgto-web:** set pkcore to `0.29.0`. Not urgent: it has the right chart.
7. **pkcore.js:** set pkcore to `0.29.0` from `0.11.0`, and run its own tests.

Do 2, 3 and 4 first if time is short: those repos have wrong odds or wrong bot play
now.

## How this was checked

Each repo was copied as it is on disk, without its lock file, and its pkcore
dependency was pointed at the local `0.29.0`. `cargo tree` showed the version for
each check. Browser repos were built for `wasm32-unknown-unknown`, and their tests
ran on the Mac. The two failed tests were also run at the repos' own pins. The combo
counts come from a small program built against `0.25.1` and `0.29.0`. The copies are
deleted, and no consumer repo was changed.
