# Downstream Migration — pkcore 0.25.0

**Status:** TODO — tracks the follow-up work in each ImperialBower repo that
depends on `pkcore`, once **0.25.0** is published.

`0.25.0` is a **breaking** release within the `0.x` line. It removes 18
`TableAction` cases that pkcore never logged, changes the shape of
`PKError::TableActionOutOfOrder`, and bumps `SNAPSHOT_VERSION` to 2
([EPIC-124a](../epics/EPIC-124a_TableAction_Event_Log.md), Phases 2–3). It
also makes the event log say more: a `PokerSession` now logs the start of a
hand, the button move and a fold-win.

The removal was planned as two releases: deprecate, then remove. Every
consumer is ours, so both steps ship in `0.25.0` and no release carries the
deprecations.

The per-repo facts come from the EPIC-124a Downstream table, read on
27 October 2026. Line numbers can have moved: check them before you edit.

---

## 0. In this repo first

- [x] Publish `pkcore 0.25.0` to crates.io (or tag it, for path/git consumers).
      *`0.25.1` is on crates.io.*

---

## 1. What changed (applies to every Rust consumer)

### Removed: 18 `TableAction` cases

pkcore never logged these, and they are gone:

`Pause`, `SetButton`, `ForcedBets`, `ForcedBet`, `ForceDealt`, `SplitPots`,
`MainPot`, `SidePot`, `SplitPot`, `TakeBoardCards`, `ClosesTheAction`,
`Showdown`, `PlayerMucksCards`, `PlayerLosesSidePot`, `PlayerLosesMainPot`,
`InvalidSeatNumber`, `InvalidAction`, `InvalidPlayerAction`.

What to do: delete every match arm that names one of them. No log ever held
these entries, so the arms never ran. A match on `TableAction` from another
crate keeps its `_` arm, because the enum is `#[non_exhaustive]`.

`TableAction` no longer implements `Default` (it returned `Pause`). Do not
call `TableAction::default()`.

### Changed: `PKError::TableActionOutOfOrder`

It was `TableActionOutOfOrder(TableAction::InvalidPlayerAction(seat,
attempted))`. It is now `TableActionOutOfOrder { seat, attempted }`. Match it
as `PKError::TableActionOutOfOrder { .. }`, or bind the fields. Its `Display`
text has not changed.

### Changed: `SNAPSHOT_VERSION` is 2

`Table::restore` and `PokerSession::restore` refuse a version-1 snapshot with
`PKError::SnapshotVersion { found: 1, expected: 2 }`. No downstream repo
stores snapshot bytes that we know of.

### New log entries from `PokerSession`

| Entry | When | Before 0.25.0 |
|---|---|---|
| `ShuffleDeck` | `start_hand`, `start_hand_with` | only `Dealer` logged it |
| `NewHand` | every `start_hand*` | only `Dealer` logged it |
| `MoveButton(seat)` | `advance_button` | only `Dealer`, `SimTable` |
| `AllFoldedTo(seat)` | `end_hand` after everyone folds to one seat | never logged |

A consumer that counts log lines, or prints every entry, sees these extra lines.

### New: `PokerSession::advance_button`

It moves the button between hands and logs `MoveButton`. During a hand it
returns `PKError::HandInProgress` and changes nothing. Use it in place of
`session.table.button_up()`. Never call both for one hand: the button would
move twice. Code that drives a bare `Table`, with no session, keeps
`Table::button_up`.

### Behaviour changes

- `start_hand`, `start_hand_with` and `start_hand_with_deck` return
  `PKError::HandInProgress` when a hand is in progress. Call `end_hand` or
  `abort_hand` first
  ([DEFECT_052](../defects/DEFECT_052_start_hand_during_a_hand.md)).
- A refused out-of-turn action writes nothing to the log. Before, it logged
  `InvalidPlayerAction`
  ([DEFECT_053](../defects/DEFECT_053_refused_action_writes_the_log.md)).

---

## 2. Per repo

### `pkcore.py` (on pkcore `0.11.0`)

- [x] `kind()` names 11 of the removed cases: `Pause`, `SetButton`,
      `ForcedBets`, `ForcedBet`, `ForceDealt`, `SplitPots`, `MainPot`,
      `SidePot`, `SplitPot`, `TakeBoardCards`, `ClosesTheAction` (about
      `:2693`–`:2729`). Delete those arms: they no longer compile.
- [x] Give `AllFoldedTo` a `kind()` name if the Python side should see
      fold-wins. *Done in `pkcore.py` `0.25.1` (2026-12-20), with every other
      current case, and `PokerSession.advance_button()` wrapped.*

### `pkcore.js` (on pkcore `0.11.0`)

- [ ] Nothing breaks: `kind` comes from `Debug`. The `ShuffleDeck` tests
      (`__test__/dealer.test.mjs:100`, `:108-110`) use `Dealer`, which still
      logs it.

### `pkdealer` (on pkcore `0.11.0`)

- [x] Replace `session.table.button_up()` with `session.advance_button()?`
      (`crates/pkdealer_service/src/main.rs:2049`,
      `crates/pkdealer_client/examples/demo.rs:309`).
- [x] `GetEventLog` sends each entry's `Display` text
      (`main.rs:2427-2441`). Check the tests that count lines
      (`:3992-4040`): a session hand now has more entries. *Both done
      2026-12-20 in pkdealer `0.1.27` (pkcore `0.11.0` → `0.25.1`); the line
      tests use `>` and still pass. Also fixed: a failed idle `start_hand`
      leaked its blind posts into the next hand's record.*

### `pkarena0-web` (on pkcore `0.12.1`)

- [x] Where a `PokerSession` drives the table, replace `table.button_up()`
      with `session.advance_button()` (`src/lib.rs:722`, `:741`, `:2712`,
      `:2956`, `:3697`). Fix the stale comment at `:723-728`.
- [x] The `Vec<TableAction>` it passes to `HandHistory` now holds the new
      entries. `HandHistory` skips entries it does not convert.
      *Both done 2026-12-20 in pkarena0-web `0.2.3` (pkcore `0.12.1` →
      `0.25.1`). The old walk-to-occupied-seat loop had to go: with the
      Rule 32 button it skipped a big blind. Also fixed: `next_hand` stuck
      after an aborted hand, since `end_hand` is now refused there.*

### `pktui` (on pkcore `0.11.0`)

- [x] Where a `PokerSession` drives the table, replace `button_up` with
      `advance_button` (`src/modes/play.rs:454`, `src/modes/arena.rs:365`,
      `:389`). *Done 2026-12-20 with the move from pkcore `0.11.0` to `0.25.1`
      (also `rand` 0.10, Rust 1.100.1).*

### `pkmental`, `pkwasm`, `pkgto-web`, `pkkuhn-web`, `pkodds`

- Nothing. `pkmental` names `TableAction` in doc comments only; the others do
  not use it.
