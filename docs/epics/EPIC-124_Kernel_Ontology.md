# EPIC-124: Kernel Ontology (ONTO)

## Summary

- **Builds:** `pkcore.ontology.toml` — one file at the crate root that writes
  down what the kernel promises: its invariants, each transition's
  preconditions and errors, the events it emits, how each argument enters, and
  what the shell must do.
- **Why:** the Rust signatures name the vocabulary but not the rules. An
  integrator (`pkdealer`, `pkcore.js`, `pkwasm`) cannot find them, so it
  guesses and re-checks them — `docs/KERNEL_ADR.md:130-161` records one such
  shadow copy already.
- **Shape:** the dkskills `/kernel-ontology` skill. A TOML file declares the
  contract; `check_ontology.py` checks it against the `# Domain` blocks and the
  tests in both directions (checks O1–O7), and prints an integrator ledger.
- **Proves it:** `check_ontology.py .` exits 0 with no HARD finding, and
  `--ledger` renders `docs/PKCORE_LEDGER.md`.
- **Status:** Complete, with CI deferred (`0.25.0`, 19 December 2026).
  `make ontology` (strict) exits 0 with 0 HARD and 0 WARN: EPIC-124a removed
  the last 18 event cases, and a `compile_fail` doc test pins INV-49.
  `make ayce` runs it, and `docs/PKCORE_LEDGER.md` is generated (8c). The
  check stays local: CI (8b) is deferred by decision, 19 December 2026. Phases 0–7 landed (0.20.3). Findings 6–8 fixed as DEFECT_048–050. Phase 8: Make targets and links
  done; CI and the ledger wait for the event clean-up. Grounded at `44b484ee`, 26 October 2026.
  3a (preconditions, as comments until the `PKError` split) done 19 December
  2026 at `c0a4e549`; it found Findings 10–12. 4c (`**Inputs:**` on the 20
  transition and read methods) done the same day.

---

## Context

The kernel boundary is already decided, and it is written down.
`docs/KERNEL_ADR.md:17-27` names it **one hand, one table**: `Table` and
`PokerSession` own everything that changes while one hand is played, and
"everything else belongs to a shell". The single all-or-nothing step is
`Table::apply_action` (`src/casino/table/transition.rs:147`).

The `# Domain` doc blocks are mostly in place. `../analysis/DOMAIN_ROLES_REPORT.md`
counts 195 of 254 `pub` types with a role (76%). Both aggregates carry their
invariants in prose: `Table` at `src/casino/table.rs:78-85` (chips conserved,
`legal_actions` accepted by `apply_action`, raise cap, street counters reset),
and `PokerSession` at `src/casino/session.rs:100-107`.

A first `--draft` run against `44b484ee` gives this baseline:

| Draft section | Count | Note |
|---|---:|---|
| concepts | 295 | every documented type in the crate, kernel or not |
| transitions | 0 | pkcore's transitions are methods; the draft does not find methods |
| reads | 0 | same reason |
| invariants | 87 | numbered from the `# Domain` blocks; none carry an `INV-n:` prefix today |
| obligations | 1 | a stub |

`/dddocs check --report .` reports **1 HARD** finding and **95 WARN**
(missing `# Domain` blocks). The HARD finding blocks every ontology check:
`src/analysis/store/embedded/hup_cache.rs:63 lookup_odds` — "first bullet
must be `- **Role:** <role>`". The 95 missing blocks sit mostly in
`src/analysis` (32), `src/bot` (28) and `src/casino` (11).

No source line carries `INV-n` and no test carries a `pins: INV-n` marker
(`grep -rn 'INV-[0-9]' src` and `grep -rn 'pins: INV' src tests` are both
empty).

Two error types and two event types carry kernel roles today, and each one
drives a hard requirement of check O2:

- `PKError` (`src/lib.rs:571`) — **55 variants, no `# Domain` block**. It
  mixes table rules (`InsufficientChips`, `InvalidBetSize`, `RaiseCapReached`,
  `TableActionOutOfOrder`, `AlreadyDealt`, `NotEnoughCards`) with shell
  failures (`DBConnectionError`, `SqlError`, `InvalidIO`, `SnapshotCorrupt`,
  `SnapshotVersion`, `TableNotFound`, `BcmUnavailable`, `NotImplemented`,
  `Fubar`).
- `DealerError` (`src/casino/dealer.rs:95`) — role `domain error`, 10 variants.
  `Dealer` is documented as "not the canonical driver" (`src/casino/dealer.rs:8`).
- `TableAction` (`src/casino/action.rs:82`) — role `domain event`, 58
  variants.
- `ReplayEvent` (`src/hand_history/replay.rs:42`) — role `domain event`.

**This EPIC does not** change kernel behaviour, split `PKError`, seal the 22
public mutable fields (purity audit fix 12), or start a WIT world
(`docs/KERNEL_ADR.md:11`). It writes the contract down, gates it, and lists
the code changes the contract exposes as follow-ups.

---

## Status

| Component | Status |
|---|---|
| dddocs HARD finding fixed (`hup_cache.rs:63`) | ✅ 0.20.3 |
| Kernel scope decided; `[[not-this-kernel]]` written | ✅ (B) default features; 11 entries |
| Surface decided (`Table` vs `PokerSession`) | ✅ `PokerSession` |
| Transitions and reads declared by hand | ✅ 14 transitions (`TR-advance_button` added by EPIC-124a 1c), 7 reads; the 25 unmapped event cases are settled by EPIC-124a (7 now emitted, 18 removed) |
| Error strategy for `PKError` decided | ✅ (A) ontology first, split later |
| Preconditions written (3a) | ✅ 26 tables on 7 transitions, 13 `PKError` cases; commented out until the split |
| Argument classes declared | ✅ in the file and in `**Inputs:**` on all 20 methods; agreement checked by script, not by O7 (Finding 4) |
| Invariants pruned, `INV-n:` prefixes in `# Domain` blocks | ✅ 87 → 49; all 49 cited |
| `pins: INV-n` markers in tests | ✅ 49 of 49 pinned; 20 new tests, plus a `compile_fail` doc test for INV-49 |
| Obligations and "does not answer" written | ✅ 6 obligations |
| `make ontology` target | ✅ `ontology`, `ontology-report`, `ontology-ledger`; in `ayce` since `0.25.0`; `make doctor` requires the dkskills checkout |
| CI gate | **Deferred** (19 Dec 2026): the check stays local (`make ontology`, `make ayce`); see 8b |
| `docs/PKCORE_LEDGER.md` generated | ✅ `make ontology-ledger`, 19 December 2026 (`0.25.0`) |

### Decisions taken (26 October 2026)

| Item | Choice | Note |
|---|---|---|
| 0b scope | **(B)** the default feature set | Not the recommendation. Kernel = `casino`, cards and arrays, `games` (not `kuhn`), `play`, `analysis` evaluation, equity, player stats and the HUP chart |
| 0c surface | `PokerSession` | plus `Table::from_seats_with_id`, the creator a session wraps |
| 0d `PKError` | (A) ontology first | no `fails-with` yet; each transition lists the cases it raises as comments |
| 0e `Dealer` | not this kernel | |
| 4b `apply_action(action)` | `judgment` | `seat` is `fact` |
| 4b `view(viewer)` | `selection` | |
| 4b `start_hand_with_deck(deck)` | `entropy` | |

Chosen without asking (not `judgment` or `private`): `set_blinds(forced)`
and `from_seats_with_id(game, forced)` are `selection`; `from_seats_with_id(seats)`
is `fact` and its `id` is `entropy`; `legal_actions(seat_id)` is `fact`.

### Findings

1. **25 `TableAction` cases no `PokerSession` step emits** (the 25 HARD).
   - **17 are built by no code at all:** `Pause`, `SetButton`,
     `ForcedBets`, `ForcedBet`, `ForceDealt`, `SplitPots`, `MainPot`,
     `SidePot`, `SplitPot`, `TakeBoardCards`, `ClosesTheAction`, `Showdown`,
     `PlayerMucksCards`, `AllFoldedTo`, `PlayerLosesSidePot`,
     `PlayerLosesMainPot`, `InvalidSeatNumber`. `analysis::nubibus` only
     reads them, to export a table to the Pluribus format
     (`src/analysis/nubibus.rs:510-635`). *(Corrected 27 October 2026; an
     earlier text said `nubibus` built them.)*
   - **5 are diagnostics on a failure path, not events of play:**
     `InvalidAction`, `InvalidPlayerAction`, `NotEnoughCards`,
     `TooManyCards`, `ChipAuditFailed`.
   - **3 are emitted only by drivers that are not the kernel:** `NewHand`,
     `ShuffleDeck` (`Dealer`), and `MoveButton` (`Dealer` and `SimTable`,
     `src/bot/sim.rs:617`).
   - Case-by-case breakdown and plan:
     [EPIC-124a](EPIC-124a_TableAction_Event_Log.md).
2. ✅ **`PokerSession` never moved the button** — fixed in `0.25.0` by
   EPIC-124a 1c: `PokerSession::advance_button`, and OB-6 is retired. Only `Dealer` called
   `Table::button_up`. Every session caller (`examples/bot_selfplay.rs:93`,
   `tests/replay_consistency.rs:152`) writes `session.table.button_up()` by
   hand. The file records this as OB-6.
3. ✅ **The driver table in `src/casino/mod.rs:38` was wrong** — fixed in
   `0.25.0` by EPIC-124a 1b: the session now does what the table says. It said
   `PokerSession::start_hand` composes `act_shuffle_deck` and `act_new_hand`.
   It calls neither: it shuffles the deck in place, so no `ShuffleDeck` or
   `NewHand` event is logged.
4. **The checker skips O7 for method refs.** It looks a ref up by bare item
   name, so `casino::session::PokerSession::apply_action` never meets its
   `# Domain` block. Roles and `**Inputs:**` on methods are not compared.
   This is a dkskills gap, not a pkcore one. *Found during 4c (19 December
   2026):* the cause is one layer down. The dddocs scanner records only
   top-level items; a method's `# Domain` block is format-checked but never
   recorded (`check_dddocs.py`, `scan_file`, `is_required = is_pub and
   top_level`). So no lookup fix in `check_ontology.py` alone can reach a
   method: the scanner must record methods that carry a block. Until then a
   scratch script did the O7 comparison for 4c (20 of 20 agree; a deliberate
   wrong class makes it fail).
5. **`analysis::player_stats` depends on `hand_history` and `bot::sim`**,
   which are not this kernel. Under scope (B) a kernel type reads shell types.
6. ✅ **INV-31 and INV-33 were not true** — fixed,
   [`DEFECT_048`](../defects/DEFECT_048_six_and_seven_rank_a_hand_with_a_blank.md). `Six::hand_rank_value`
   (`src/arrays/six.rs:124`) and `Seven::hand_rank_value`
   (`src/arrays/seven.rs:179`) have no `is_dealt` guard. A hand with a blank
   slot still ranks its real cards. `Five` has the guard. Both stay unpinned,
   with a `note`.
7. ✅ **`SevenEval` broke the `Ord`/`Eq` contract** — fixed,
   [`DEFECT_049`](../defects/DEFECT_049_seven_eval_ord_disagrees_with_eq.md). `Eq` compares `hand_rank`
   only (`src/analysis/eval.rs:503`), but `Ord` is derived and compares
   `seven` first. Two equal values can sort as unequal. The INV-17 test checks
   `==` only.
8. ✅ **`StartingHands: From<Vec<Two>>` panicked on more than nine hands** —
   fixed, [`DEFECT_050`](../defects/DEFECT_050_starting_hands_panics_past_nine_hands.md)
   (`src/arrays/hole_cards/twos.rs:321`, an index out of bounds in library
   code). INV-34 is pinned on the nine-slot array, not on this path.
9. ✅ **INV-49 needs a compile-fail test.** `Deck` has a private field and no
   constructor, so the compiler holds the rule. No `#[test]` can pin it.
   Fixed in `0.25.0` without trybuild: a rustdoc `compile_fail` example on
   `Deck` (`src/deck.rs`) tries `Deck(DECK_ARRAY)` and carries
   `// pins: INV-49`; a plain example beside it uses the same imports, so a
   typo cannot make the first one fail. Making the field `pub` turns the
   `compile_fail` test red (checked by hand).
10. ✅ **A second `start_hand` during a hand corrupted it** — fixed in
    `0.25.0`, [`DEFECT_052`](../defects/DEFECT_052_start_hand_during_a_hand.md). No transition
    refuses "a hand is in progress". `start_hand_with_deck` puts the new deck
    on the table (`src/casino/session.rs:405`) and `start_hand_with`
    reshuffles the live deck (`:353`) before `begin_hand` runs (`:411`). Then
    `act_forced_bets` (`:417`) fails: the small blind already has its bet in,
    so the post adds no chips and `act_bet_internal` returns
    `InsufficientChips` (`src/casino/table/player.rs:307`). A scratch program
    showed it on 19 December 2026: the deck went from 46 to 52 cards, and the
    error named the wrong rule. The fix adds `PKError::HandInProgress` and
    a guard before the deck is touched.
11. **An invariant breach is not a precondition.** `ChipAuditFailed`
    (INV-1) and `Fubar` (`src/casino/table.rs:3115`) report that the kernel
    broke its own rule. No caller rule can prevent them, so no `fails-with`
    fits. O2 still demands that a `fails-with` name every case of a
    `domain error`. When `PKError` splits, these cases need a home outside the
    kernel's `domain error`, or the dkskills format needs a field for them.
    A dkskills gap, like Finding 4.
12. ✅ **Two `# raises:` comments named cases that are never returned.**
    `next_actor` named `AlreadyDealt`; the hole-card deal raises
    `NoBlankSlots` (`src/arrays/sliced.rs:67`) and the board deal checks
    nothing. `apply_action` named `InvalidBetSize`; `validate_raise` raises
    `InsufficientIncrement` (`src/casino/table/actions.rs:366`). Both fixed in
    the file by 3a.
13. **The case reader misreads a wrapped attribute.** `item_cases` in
    `check_ontology.py` skips a line only when it starts with `#[`. When
    rustfmt wraps a long `#[deprecated(...)]` on an enum case over several
    lines, the inner lines (`since = ...`, `note = ...`) are read as cases. On
    `TableAction` this left two cases, `since` and `note`, and the report went
    from 18 to 86 HARD. pkcore keeps each note short enough to stay on one
    line (EPIC-124a 2a). A dkskills gap, like Finding 4.

### Follow-ups

- Decide the 25 event cases: see
  [EPIC-124a](EPIC-124a_TableAction_Event_Log.md).
- Report findings 4, 11 and 13 to dkskills.
- When `PKError` splits: uncomment the 3a precondition tables and point each
  `fails-with` at the kernel error.
- Once the event cases are fixed: add `ontology` to `ayce` and to CI (8b),
  and run `make ontology-ledger` (8c).

---

## Goals

- One **`pkcore.ontology.toml`** that is the kernel's single ID space
  (`INV-n`, `TR-…`, `RD-…`, `OB-n`), which the sibling skills (`/dddocs`,
  `/kernel-testkit`, `/domain-kernel`, `/reusability`) read first.
- Every **invariant** pinned by at least one named test.
- Every **error case** of the kernel tied to the rule it stands for.
- An **Obligations** list that tells `pkdealer` and the bindings what they must
  do, and what they must not re-check.
- A **gate** so the file and the code cannot drift.

## Scope

- Rules are prose plus the tests that pin them. No predicates in the file
  (a file the kernel evaluates turns the kernel into a rules engine).
- Roles and pins stay in the code. The file never copies them.
- One kernel, one file. The analysis engines (equity, GTO) do not share it.
- Never guess an argument class of `judgment` or `private` — decide each one.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| The hand-in-progress aggregate | `Table` (`src/casino/table.rs:102`) | ✅ role + 4 invariants |
| The hand-sequencing aggregate | `PokerSession` (`src/casino/session.rs:126`) | ✅ role + 4 invariants |
| The all-or-nothing step | `Table::apply_action` (`src/casino/table/transition.rs:147`) | 🟡 exists; not declared as a transition |
| What a seat may do | `Table::legal_actions` (`src/casino/table/transition.rs:63`) | 🟡 exists; not declared as a read |
| Chip conservation check | `Table::audit_chip_total` (`src/casino/table.rs:3121`) | 🟡 exists; no pin marker |
| The redacted projection | `PokerSession::view` (`src/casino/session.rs:951`) | 🟡 exists; argument class undecided |
| Kernel rule errors | `PKError` (`src/lib.rs:571`) | ❌ no role; mixed with shell errors |
| The event log | `TableAction` (`src/casino/action.rs:96`) | 🟡 role set; no transition `emits` it |

---

## Design

### The file

`pkcore.ontology.toml` (new, at the crate root, beside `Cargo.toml`):

```toml
package = "pkcore"          # no WIT world yet (docs/KERNEL_ADR.md:11)
world = "none"
summary = """One hand at one table: who may act, what each action does to \
chips, pot and board, and who wins. Storage, transport, accounts and \
scheduling are the shell's."""

[[not-this-kernel]]
ref = "analysis"
why = "equity and GTO engines; they read hands but never change a table"

[[transitions]]
id = "TR-apply-action"
ref = "casino::table::Table::apply_action"
doc = "One seat acts. Changes one seat, the bet and the street counters; never the pot or the phase."
emits = ["Check", "Bet", "Call", "Raise", "AllIn", "Fold"]
[[transitions.preconditions]]
doc = "a raise under fixed limit stays under the street's cap"
fails-with = "RaiseCapReached"

[[reads]]
id = "RD-legal-actions"
ref = "casino::table::Table::legal_actions"
answers = "which actions this seat may take now"
```

The shapes above are examples. Each field is defined in the dkskills
`skills/kernel-ontology/references/format.md`.

### The checker

The checker lives in the dkskills repo, not in pkcore:

```sh
python3 $DKSKILLS/skills/kernel-ontology/scripts/check_ontology.py [--report] [--draft | --ledger] .
```

`[[not-this-kernel]]` needs dkskills at or after commit `3e6bb4d`. Earlier
checkers ignore it, and O2 then demands every module in the crate.

### Why `Table`'s methods, not a new `apply(state, action)`

The ontology declares what exists. `EPIC-82 The Betting Kernel` proposes a
pure `apply`; when it lands, the transition `ref`s move and the IDs stay. The
IDs are the stable part, which is the point of the file.

---

## Work Items

### Phase 0 — Prerequisites and decisions

- [x] **0a.** Fix the dddocs HARD finding: `src/analysis/store/embedded/hup_cache.rs:63`
  `lookup_odds` — make the first bullet `- **Role:** <role>`. Check:
  `python3 $DKSKILLS/skills/dddocs/scripts/check_dddocs.py --report .` shows `HARD (fix first): 0`.
- [x] **0b.** **Decide the kernel scope.** Two readings exist:
  - **(A) The ADR reading** — `docs/KERNEL_ADR.md:17-27`: one hand, one table.
    The kernel is `casino` (table, session, actions) plus the card and
    evaluation value objects it uses. `analysis`, `bot`, `pokerbench`,
    `hand_history`, `games` (Kuhn) and `play` are shells or siblings.
  - **(B) The purity reading** — `Cargo.toml` `[features]`: the default
    feature set is "the kernel" — table engine, evaluation, equity, player
    stats and the heads-up chart.

  Recommended: **(A)**. The ADR is the accepted boundary record. (B) answers
  "what is pure", not "what does the kernel promise". Equity can stay pure and
  still be not-this-kernel.
- [x] **0c.** **Decide the surface.** One `transitions` list only. Either the
  `Table` methods (`apply_action`, `bring_it_in`, `deal_*`, `showdown`,
  `end_hand`) or the `PokerSession` methods (`start_hand*`, `apply_action`,
  `end_hand`, `abort_hand`). Recommended: **`PokerSession`** as the surface,
  because it is the canonical driver (`src/casino/dealer.rs:8`) and it keeps
  the half-step `advance_street` private (`docs/KERNEL_ADR.md:105-118`).
  `Table` methods then appear as concepts, not transitions.
- [x] **0d.** **Decide the `PKError` strategy.** O1 requires every
  `fails-with` to name a case of a `domain error`, and O2 requires every case
  of a `domain error` to be named. `PKError` has 55 cases, several of them
  shell failures (see Context).
  - **(A) Ontology first, split later.** Leave `PKError` untagged for now.
    Declare preconditions only where `DealerError` or a new kernel error can
    carry them. Record the split as a follow-up. Lands fast; preconditions stay
    thin.
  - **(B) Split first.** Use `/domain-kernel` to split `PKError` into a kernel
    rule error and a shell error, then tag the kernel one `domain error`.
    Breaking change: note it in `CHANGELOG.md`.

  Recommended: **(A)**, then (B) as its own EPIC. Do not block the gate on a
  breaking change.
- [x] **0e.** Decide whether `Dealer` and `DealerError` (`src/casino/dealer.rs`)
  are kernel or `[[not-this-kernel]]`. If `Dealer` stays in the kernel, every
  `DealerError` case needs a precondition.

### Phase 1 — Draft

- [x] **1a.** Generate the skeleton:
  `python3 $DKSKILLS/skills/kernel-ontology/scripts/check_ontology.py --draft . > pkcore.ontology.toml`.
- [x] **1b.** Add one `[[not-this-kernel]]` entry per module from 0b, each with a
  `why`. Delete their concepts from the draft. Check: the checker prints no
  "`not-this-kernel` ref matches no kernel item" WARN.
- [x] **1c.** Fill `package`, `world`, `summary`. Fill `doc` on each remaining
  concept.

### Phase 2 — Transitions and reads (by hand)

- [x] **2a.** Declare each transition on the surface chosen in 0c, with a method
  ref (`casino::session::PokerSession::apply_action`). Candidates:
  `start_hand` (`src/casino/session.rs:321`), `start_hand_with` (`:352`),
  `start_hand_with_deck` (`:401`), `apply_action` (`:582`), `end_hand` (`:667`),
  `abort_hand` (`:701`), `set_blinds` (`:232`), `eliminate_busted` (`:263`).
- [x] **2b.** Declare each read: `view` (`:951`), `is_hand_complete` (`:458`),
  `is_hand_in_progress` (`:488`), `count_funded` (`:286`), and
  `Table::legal_actions` (`src/casino/table/transition.rs:63`). Note that
  `next_actor` (`:527`) and `next_step` (`:623`) take `&mut self` — decide
  whether each is a read or a transition.
- [x] **2c.** Write `answers` for each read and one `does-not-answer` per read
  where a reader would expect more (e.g. `view` does not answer who is winning).
- [x] **2d.** Map every `TableAction` case (`src/casino/action.rs:96`) to the
  transition that `emits` it. O2 is HARD on any case no transition emits.
  Cases that are not events of play (`DeckPassesAudit`, `ChipAuditFailed`,
  `InvalidAction`) are a sign the enum mixes events with diagnostics — record
  them as a follow-up rather than force a mapping.

### Phase 3 — Preconditions

- [x] **3a.** For each error case the 0d choice keeps in the kernel, write the
  rule it stands for as a precondition on the transition that raises it.
  *Done as commented-out tables:* 0d chose (A), so `PKError` carries no
  `domain error` role and O1 refuses a live `fails-with`. Each transition also
  lists the cases it returns that are not preconditions (a guard behind a
  guard, an invariant breach, or shell). An uncommented copy parses as TOML
  with 26 tables and 13 distinct cases (`HandInProgress` added by DEFECT_052).
- [x] **3b.** An error with no rule belongs to the shell. List it in the
  follow-up for the `PKError` split.

### Phase 4 — Argument classes

- [x] **4a.** Give every transition and read argument a class: `state`, `fact`,
  `judgment`, `selection`, `private`, `clock`, `entropy`.
- [x] **4b.** Decide these by hand — do not let anyone guess them:
  - `PokerSession::apply_action(seat, action)` — is `action` a `judgment`
    (a player's choice made outside the kernel)?
  - `PokerSession::view(viewer: Option<Principal>)` — `selection` or `private`?
  - `start_hand_with(rng)` and `Table::act_shuffle_deck_with(rng)`
    (`src/casino/table.rs:1621`) — `entropy`.
  - `start_hand_with_deck(deck)` — `fact` (a replayed deck) or `entropy`?
- [x] **4c.** Make the `**Inputs:**` bullets in the `# Domain` blocks agree
  (check O7). *Done 19 December 2026:* all 20 transition and read methods
  had no `# Domain` block; each now has a role (`creator (DDD: factory)`,
  `decider`, `specification` or `read model`) and `**Inputs:**`. One rule for
  the receiver: every method that takes `self` lists `self: state`, so 12
  file entries gained that argument. O7 cannot see methods (Finding 4), so
  the agreement was checked by a script; `/dddocs` reports 0 HARD.
  `legal_actions` needs `#[allow(clippy::doc_markdown)]`, because the
  `**Inputs:**` bullet must name `seat_id` without backticks.

### Phase 5 — Invariants

- [x] **5a.** Prune the 87 drafted invariants to the kernel scope from 0b.
- [x] **5b.** Add the `INV-n:` prefix to each kept invariant in its `# Domain`
  block, starting with `Table` (`src/casino/table.rs:81-85`) and
  `PokerSession` (`src/casino/session.rs:103-107`). Use `/dddocs write`.

### Phase 6 — Pins

- [x] **6a.** For each invariant, find the test that proves it and add a
  `pins: INV-n` marker in the test's source. Start with chip conservation:
  the tests that call `audit_chip_total` (`src/casino/table.rs:3121`).
- [x] **6b.** An invariant with no test is a gap. Write the test (this is the
  kata loop: a failing test first), or move the invariant to Obligations if the
  kernel cannot enforce it.
- [ ] **6c.** Run with `--report` while pins are incomplete (unpinned is then
  WARN). Drop `--report` when every invariant is pinned.

### Phase 7 — Obligations

- [x] **7a.** Write `[[obligations]]` from the ADR. Seeds:
  - The shell writes no table state; it asks through `view`
    (`docs/KERNEL_ADR.md:130-161`).
  - The shell must not re-check a rule the kernel enforces.
  - The kernel reads no clock; the shell owns time.
- [x] **7b.** Record the known "can half-happen" step — `advance_street`
  (`docs/KERNEL_ADR.md:105-127`, purity audit fix 5) — as a `does-not-answer`
  or an obligation until `Table::advance_street` lands.

### Phase 8 — Gate and ledger

- [x] **8a.** Add a `make ontology` target that runs the checker on `.`, with
  `DKSKILLS` as a Make variable. Add it to `ayce` (`Makefile:262`).
  *In `ayce` since `0.25.0` (19 December 2026), once it went green.*
- [ ] **8b.** Add a CI step once the file is stable. CI must fetch the dkskills
  checker (a pinned checkout of `folkengine/dkskills`). **Deferred, 19
  December 2026:** the check stays a local command (`make ontology`, also run
  by `make ayce`). `folkengine/dkskills` is private and pkcore is public, so
  a CI job would need a read-only `DKSKILLS_TOKEN` secret. If it is taken up:
  one `ubuntu-latest` job, no Rust toolchain, Python 3.11+ standard library
  only, checker pinned at `fdac82a`, skipped on fork pull requests.
- [x] **8c.** Generate `docs/PKCORE_LEDGER.md` with `--ledger`. Mark it
  generated at the top; regenerate it, never edit it. *Done 19 December
  2026 (`0.25.0`) with `make ontology-ledger`. Its pin column cites line
  numbers, so regenerate it when the code moves.*
- [x] **8d.** Link `pkcore.ontology.toml` and the ledger from
  `docs/KERNEL_ADR.md` §7 and from `README.md`.

---

## Test Plan

- The checker is the test of the file. Exit 0 with no HARD finding is the bar.
- Each `pins: INV-n` marker is a claim that a test proves the rule. O3 finds
  the marker; it does not run the test. `cargo test` runs it.
- New tests from 6b — one failing test per unpinned invariant, then the code
  or the doc that makes it pass.

## Key Files

| File | Role |
|---|---|
| `pkcore.ontology.toml` | new — the contract |
| `docs/PKCORE_LEDGER.md` | new — generated integrator ledger |
| `src/casino/table.rs`, `src/casino/session.rs` | `INV-n:` prefixes, `**Inputs:**` bullets |
| `src/lib.rs` | `PKError` — the error strategy from 0d |
| `src/casino/action.rs` | `TableAction` — the events transitions `emit` |
| `src/analysis/store/embedded/hup_cache.rs` | the dddocs HARD fix |
| `Makefile` | `ontology` target |
| `.github/workflows/ci.yml` | the gate (Phase 8b) |

## Reuse (do NOT recreate)

- `docs/KERNEL_ADR.md` — the boundary, the all-or-nothing step and the
  ownership rule. The ontology cites it; it does not restate it.
- `../analysis/DOMAIN_ROLES_REPORT.md` — the role inventory.
- The `# Domain` blocks — roles and invariants already live in the code.
- `Table::audit_chip_total` (`src/casino/table.rs:3121`) — the chip
  conservation check to pin.

## Compatibility

- **Preserves** the public Rust API. Phases 0–8 add a file, doc-comment text
  and test markers only.
- **Adds** `pkcore.ontology.toml`, `docs/PKCORE_LEDGER.md`, a Make target.
- **Breaks** nothing — unless 0d chooses (B), which splits `PKError` and needs
  a `CHANGELOG.md` entry.

## Dependencies

- **Built on:** `docs/KERNEL_ADR.md`, `../audits/KERNEL_PURITY_AUDIT.md`,
  `../analysis/DOMAIN_ROLES_REPORT.md`; dkskills `kernel-ontology` and `dddocs`.
- **Related:** EPIC-82 (The Betting Kernel — transition refs move when it
  lands), EPIC-88 (Table Snapshot & Restore — `snapshot`/`restore` are reads
  or transitions to classify), EPIC-38 (Observability — `TableAction` events).
- **Blocks:** a WIT world (`/domain-kernel` Mode C takes its exports from the
  ontology's `transitions` and `reads`).

## Verification

```bash
export DKSKILLS=/path/to/folkengine/dkskills
python3 $DKSKILLS/skills/dddocs/scripts/check_dddocs.py --report .
python3 $DKSKILLS/skills/kernel-ontology/scripts/check_ontology.py --report .
python3 $DKSKILLS/skills/kernel-ontology/scripts/check_ontology.py .
python3 $DKSKILLS/skills/kernel-ontology/scripts/check_ontology.py --ledger . > docs/PKCORE_LEDGER.md
cargo test --all-features
make ayce
```

Exit criteria:

1. `check_dddocs.py --report .` reports 0 HARD.
2. `check_ontology.py .` (without `--report`) exits 0: every invariant pinned,
   every kernel item declared, every error and event case accounted for.
3. `docs/PKCORE_LEDGER.md` exists and is regenerated, not hand-edited.
4. `cargo test --all-features` and `make ayce` stay green; no public API change
   unless 0d chose (B).

---

## References

The ontology file is not a new idea. Each part of it comes from older work.
This section names that work, so a reader can learn the theory behind each
field. Links checked 19 December 2026.

### Map: file part → theory

| Part of `pkcore.ontology.toml` | Theory | Read first |
|---|---|---|
| `[[transitions.preconditions]]`, `fails-with` | Design by Contract; Hoare logic | Meyer 1992 |
| `INV-n` invariants | Class and aggregate invariants | Meyer 1992; Evans 2003 |
| `emits` | Domain events; event sourcing | Evans 2003; Fowler 2005 |
| Argument classes (`state`, `fact`, `judgment`, `entropy`, `clock`, …) | Functional core, imperative shell; sans-I/O; essential vs accidental state | Bernhardt 2012; Moseley & Marks 2006 |
| `[[obligations]]`, "the shell must not re-check" | Consumer-driven contracts; ports and adapters | Robinson 2006; Cockburn 2005 |
| `does-not-answer`, `[[not-this-kernel]]` | Information hiding; bounded contexts | Parnas 1972; Evans 2003 |
| `pins: INV-n` markers | Requirements traceability | Gotel & Finkelstein 1994 |
| The file as one shared ID space | Ontology as a shared, explicit vocabulary | Gruber 1993 |
| INV-49, held by the compiler | Make illegal states unrepresentable | Minsky 2011; King 2019 |

### Contracts: preconditions, postconditions, invariants

- C. A. R. Hoare (1969), *An Axiomatic Basis for Computer Programming*,
  Communications of the ACM 12(10) —
  <https://doi.org/10.1145/363235.363259>. The `{P} S {Q}` triple: a
  precondition, a step, a postcondition. Each `[[transitions]]` entry is the
  prose form of one triple.
- Bertrand Meyer (1992), *Applying "Design by Contract"*, IEEE Computer
  25(10) — <https://doi.org/10.1109/2.161279>. Preconditions are the caller's
  duty; postconditions and invariants are the supplier's. This split is the
  line between `[[obligations]]` (the shell) and `INV-n` (the kernel).
- Bertrand Meyer (1997), *Object-Oriented Software Construction*, 2nd ed.,
  Prentice Hall. Chapter 11 is the full treatment of contracts and class
  invariants.
- Barbara Liskov and Stephen Zilles (1974), *Programming with Abstract Data
  Types*, ACM SIGPLAN Notices 9(4) — <https://doi.org/10.1145/942572.807045>.
  A type is defined by its operations and their rules, not by its fields. This
  is why the ontology lists transitions and reads, not struct layouts.

### Domain-Driven Design: aggregates, events, boundaries

- Eric Evans (2003), *Domain-Driven Design: Tackling Complexity in the Heart
  of Software*, Addison-Wesley. The source of the role words the `# Domain`
  blocks use: value object, aggregate (consistency boundary), domain event,
  bounded context. Overview: <https://martinfowler.com/bliki/DomainDrivenDesign.html>.
- Vaughn Vernon (2011), *Effective Aggregate Design*, parts I–III —
  <https://www.dddcommunity.org/library/vernon_2011/>. One aggregate holds its
  invariants inside one transaction. `Table` and `PokerSession` are the two
  aggregates; `apply_action` is the one all-or-nothing step.
- Vaughn Vernon (2013), *Implementing Domain-Driven Design*, Addison-Wesley.
  Chapter 8 covers domain events.
- Scott Wlaschin (2018), *Domain Modeling Made Functional*, Pragmatic
  Bookshelf — <https://pragprog.com/titles/swdddf/domain-modeling-made-functional/>.
  DDD with types: workflows as functions from command to events, errors as
  data. The nearest book to how a Rust kernel states its rules.
- Martin Fowler (2005), *Event Sourcing* —
  <https://martinfowler.com/eaaDev/EventSourcing.html>. The event log is the
  record of every change. Why O2 wants every `TableAction` case emitted by some
  transition, and why
  [EPIC-124a](EPIC-124a_TableAction_Event_Log.md) separates events from
  diagnostics.

### Kernel and shell: what crosses the boundary

- Gary Bernhardt (2012), *Boundaries* (talk) —
  <https://www.destroyallsoftware.com/talks/boundaries>, and *Functional Core,
  Imperative Shell* (screencast) —
  <https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell>.
  The kernel decides; the shell does I/O. The origin of the kernel/shell words
  in `docs/KERNEL_ADR.md`.
- Alistair Cockburn (2005), *Hexagonal Architecture* (ports and adapters) —
  <https://alistair.cockburn.us/hexagonal-architecture/>. The shell talks to
  the kernel only through declared ports. Transitions and reads are those
  ports.
- Ben Moseley and Peter Marks (2006), *Out of the Tar Pit* —
  <https://curtclifton.net/papers/MoseleyMarks06a.pdf>. Splits essential state
  and input from accidental state. The argument classes are one way to name
  each input: a player's `judgment`, the shell's `entropy`, a `clock` the
  kernel never reads itself.
- *Writing I/O-Free (Sans-I/O) Protocol Implementations* —
  <https://sans-io.readthedocs.io/>. A protocol core that takes bytes, time
  and randomness as arguments. The same reason `start_hand_with(rng)` takes
  `entropy` from the caller.
- David L. Parnas (1972), *On the Criteria to Be Used in Decomposing Systems
  into Modules*, Communications of the ACM 15(12) —
  <https://doi.org/10.1145/361598.361623>. A module hides a decision. A
  `does-not-answer` entry states, on purpose, what the kernel hides or does
  not know.
- Michael Nygard (2011), *Documenting Architecture Decisions* —
  <https://www.cognitect.com/blog/2011/11/15/documenting-architecture-decisions>.
  The ADR form `docs/KERNEL_ADR.md` follows. The ontology cites the ADR; it
  does not restate it.

### Contracts between teams and repos

- Ian Robinson (2006), *Consumer-Driven Contracts: A Service Evolution
  Pattern* — <https://martinfowler.com/articles/consumerDrivenContracts.html>.
  Consumers state what they rely on; the provider keeps it true. The ledger
  (`docs/PKCORE_LEDGER.md`) is the provider side of that for `pkdealer`,
  `pkcore.js` and `pkwasm`.
- WIT, the WebAssembly Interface Type language —
  <https://component-model.bytecodealliance.org/design/wit.html>. The
  `world` field waits for this. A WIT world carries types, not rules; the
  ontology carries the rules.

### Ontology and traceability

- Thomas R. Gruber (1993), *A Translation Approach to Portable Ontology
  Specifications*, Knowledge Acquisition 5(2) —
  <https://doi.org/10.1006/knac.1993.1008>. The classic definition: "an
  explicit specification of a conceptualization". Here the conceptualization
  is one hand at one table; the file is its explicit form.
- Orlena Gotel and Anthony Finkelstein (1994), *An Analysis of the
  Requirements Traceability Problem*, ICRE '94 —
  <https://doi.org/10.1109/ICRE.1994.292398>. A requirement must link both
  ways: to its source and to its proof. O3 checks one direction (each `INV-n`
  has a `pins:` test); the `# Domain` citation checks the other.

### Rules the compiler holds

- Yaron Minsky (2011), *Effective ML Revisited* —
  <https://blog.janestreet.com/effective-ml-revisited/>. "Make illegal states
  unrepresentable." INV-49 (`Deck` has a private field and no constructor) is
  held this way, which is why no `#[test]` can pin it (Finding 9).
- Alexis King (2019), *Parse, Don't Validate* —
  <https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/>.
  Turn a checked fact into a type, so no later code re-checks it. The same aim
  as the obligation "the shell must not re-check a rule the kernel enforces".
- rustdoc `compile_fail` doc tests —
  <https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html>,
  and the `trybuild` crate — <https://github.com/dtolnay/trybuild>. Two ways
  to pin a compiler-held invariant such as INV-49.

### Checking rules beyond tests

These go past this EPIC. They show where a pinned invariant can go next.

- Koen Claessen and John Hughes (2000), *QuickCheck: A Lightweight Tool for
  Random Testing of Haskell Programs*, ICFP —
  <https://doi.org/10.1145/351240.351266>. An invariant stated as a property
  over random inputs. A `pins:` test can be a property test.
- Leslie Lamport (2002), *Specifying Systems* (TLA+) —
  <https://lamport.azurewebsites.net/tla/book.html>. A state machine as
  states, actions and invariants: the same three parts as transitions,
  `emits` and `INV-n`, but checked by a model checker.
- Daniel Jackson (2012), *Software Abstractions*, rev. ed., MIT Press; Alloy —
  <https://alloytools.org/>. Light formal models of structure and rules.
- [EPIC-126 Lean Proofs](EPIC-126_Lean_Proofs.md) — the pkcore plan to prove
  some invariants in Lean, not only test them.

### Formats and project sources

- TOML v1.0.0 — <https://toml.io/en/v1.0.0>. The file format.
- Rust API Guidelines — <https://rust-lang.github.io/api-guidelines/>.
  C-FAILURE asks that each error condition be documented, the same goal as
  `fails-with`.
- dkskills `skills/kernel-ontology/references/format.md` — the field
  definitions and checks O1–O7. dkskills `skills/dddocs` — the `# Domain`
  block format and role words.
- [`docs/KERNEL_ADR.md`](../KERNEL_ADR.md) — the kernel boundary.
- [`docs/audits/KERNEL_PURITY_AUDIT.md`](../audits/KERNEL_PURITY_AUDIT.md) —
  what the lean build may and may not touch.
- [`docs/analysis/DOMAIN_ROLES_REPORT.md`](../analysis/DOMAIN_ROLES_REPORT.md) —
  the role inventory.
