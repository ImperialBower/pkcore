# RCA: sixteen small faults in the table engine

**Defect:** [DEFECT_073](DEFECT_073_table_engine_sweep.md). It holds 16 faults. This RCA looks for the causes they share. Faults 14 to 16 were added later the same day, as group D.  
**Date:** 2026-12-31  
**Fixed by:** `97f11099` 0.28.4: fix 13 table engine faults (`0.28.4`, on `fix/casino-sweep`, not tagged). Faults 14 to 16 by `050639af` 0.28.4: fix who acts first on a tie in Stud and Razz  
**Introduced by:** eight commits, see [Why it was made](#why-it-was-made). Eight faults are from `b44ed88c` More Games (#97), 2026-05-15  
**Lived:** 123 to 396 days. All 16 are in `v0.28.1`, the latest release  
**Found by:** automated review, from 2026-09-12. The bring-in fault (2) and the Razz fault (4) were found during the fix  
**Cause check:** confirmed by run. The new tests were run on the code of `ff4f83fd`, before the fix: all 14 failed. The tests for 14 to 16 were run on `97f11099`: all 3 failed

## Root cause

1. **A new case was tested at the step that makes it, not through the rest of the
   hand.** Antes, Stud and the shared card each came with tests. The tests stop
   before the next step that uses the new state.
2. **"A refused call changes nothing" is a rule for player actions only.** It was
   fixed one method at a time, and nothing checks it for every `Table` method.
3. **Known faults had no test and no deadline.** Eleven of the 13 were in the debt list
   for 73 to 110 days, as text that nobody had proved.
4. **The written rule was wrong, and the code followed it (14, 15).** The EPICs for
   Stud and Razz gave a tie rule with no source, and nobody checked it against a
   rulebook.

## What happened

The worst two stop a hand. If the ante takes the last chip of a blind, or of the
low card in Stud, the forced bet fails with `InsufficientChips`. A `PokerSession`
aborts the hand and fails the same way at the next start, until the button moves. The others give a wrong
return value, a wrong name for a hand, or a changed table after a refusal. In 14 to
16 the wrong player acts first in Stud and Razz. No
report from a real game was found.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2025-11-30 | `3f4ddcc7` | `PlayerState` gets an `Ord` that reads only the amount (11) |
| 2026-02-15 | `674dade2` | `bring_it_in` clears the bet before it checks (8); `reset_state_in_hand` (12). Present here; may be older |
| 2026-03-05 | `ec08c838` | `n - 1` with no check for 0 (13) |
| 2026-05-15 | `b44ed88c` | Stud, Razz, antes and limit games (1, 2, 3, 6, 9, 14, 15, 16) |
| 2026-07-05 | `77a1ee01` | The raise cap turns an all-in into a call (7). Also adds the test for a seat that the ante puts all-in |
| 2026-08-19 | `1f49da32` | DEFECT_018: the shared 7th-street card (4) |
| 2026-08-24 | `ba1dd3fc` | The celled table is removed, and a guard on `Ready` with it (5) |
| 2026-08-30 | `cf5f50f7` | Snapshots decode first and check the version after (10) |
| 2026-09-12 | `018f3e26` | Fault 12 is in the debt list |
| 2026-10-19 | `f39f5d77` | Ten more are in the debt list, from the 2026-10-17 review |
| 2026-12-19 | `8d82cf61` | Snapshot version 2. Fault 10 can now happen to a real version-1 snapshot |
| 2026-12-31 | `97f11099` | 1 to 13 fixed |
| 2026-12-31 | `050639af` | The developer gives the tie rules. 14 to 16 fixed, and the EPICs corrected |

## Why it was made

**Group A: a case was added, and a later step did not know it (1 to 6).**

1. Why did the hand not start? Because a blind of 0 is an error
   (`act_blind_or_all_in`, `src/casino/table/player.rs:465` at `ff4f83fd`), and the
   ante can leave 0 chips.
2. Why did the blind not expect that? Because `b44ed88c` put the antes in front of
   blind code that was written for a game with no antes.
3. Why did the others fail? The same shape, each time:
   - `b44ed88c` added Limit Hold'em to `GameType` with bet sizes of 0 as a
     placeholder. `from_seats` used them as real (3).
   - `Dealer::from_table` (`a59522d1`) is older than Stud, and `b44ed88c` gave it a
     table that it cannot deal (6).
   - `1f49da32` taught the showdown to count the shared card, in
     `razz_river_case_eval`. A second copy of that logic, `build_eval_for_seat_razz`,
     was not changed (4).
   - `ba1dd3fc` removed `PlayerStateCell::set`, which refused Fold to `Ready`. A
     new test then recorded the new behavior as right (5).
4. Why did nothing point to the later step? Because no list says which steps a new
   game or state must pass.

Origin kind: 1, 2 and 3 written wrong; 4, 5 and 6 made wrong later.

**Group B: the change came before the check (8, 9).** The code clears the bet or
draws the card, then calls something that can fail. Origin kind: written wrong.

**Group C: one-line faults (7, 10 to 13).** The doc or the trait says one thing and
the code does another. Origin kind: written wrong.

**Group D: who acts first (14 to 16).**

1. Why did a suit decide a Razz tie (15)? Because `EPIC-33` said "Tie break by suit
   (♠ > ♥ > ♦ > ♣ — inverted from Stud Hi)". The rule is that Razz ignores suits.
2. Why did equal boards go to the lowest seat (14)? `EPIC-32` said that a suit breaks
   the tie. The code did not do that, and did not say so. The seat loop starts at seat
   0 and keeps the first best hand, so the seat number decided.
3. Why did 2-2-A beat K-K-3 (16)? `visible_strength` sorted all the cards by rank, so
   the ace was compared before the pair. Its doc said the same: "the four highest
   ranks (descending) tie-break".

Origin kind: 14 and 15 wrong in the spec; 16 written wrong.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `stud_ante_that_felts_a_seat_transitions_it_all_in` | The ante puts a seat all-in | It stops after the antes. The next call, `act_bring_in`, is the one that could fail |
| `razz_river_case_eval_counts_the_community_card` | The showdown counts the shared card | It does not call the second copy |
| `fixed_limit_all_in_at_cap_degrades_to_call_not_error` | The all-in is accepted | It uses `apply_action` and does not look at the returned chips |
| `do_ready_moves_a_folded_player_all_the_way_to_ready` | Fold goes to `Ready` | No hand is in progress in the test |
| `restore_rejects_an_unknown_version`, `restore_rejects_a_version_1_snapshot` | The version is refused | They build a `TableState`. They never decode old bytes |
| `ord_compares_by_variant_then_amount` | Three pairs with different amounts | The equal-amount lines were commented out, and they expected the wrong thing |
| `assert_eq!(before, t)` tests (`DEFECT_051`, `053`, `055`) | Player actions and `end_hand` | `bring_it_in` and dealing are not in their lists |
| `razz_bring_in_is_highest_ace_low`, `razz_visible_order_prefers_ace_low` | Who acts first in Razz | No tie in either. No test called `best_visible_hand_seat` for Stud (14 to 16) |
| Full-hand replay tests (`tests/replay_consistency.rs`) | Many hands in each game | Each player starts with 5,000 chips. The blind games have no ante. So an ante seldom takes the last chip, and never from a blind |

## Contributing factors

- `b44ed88c` brought many games in one commit.
- The review gave these items a confidence, not a failing test. Nobody could tell
  the real ones from the rest without more work.

## Same fault in other places

By reading, not run:

| Where I looked | Result |
|---|---|
| `Table::deal_flop`, `deal_turn`, `deal_river` | **Same fault as group B.** They set the phase, and can burn a card, before the draw that can fail. Needs a deck that is nearly empty |
| `Table::inject_hole_cards` | **Same fault as group B.** If the second entry is bad, the first seat already has its new cards |
| `showdown_multiway` | It collects the bets before the hands are read, which can fail |
| `build_eval_for_seat_omaha` and `omaha_river_case_eval` | Two copies of one rule. They agree today |
| `Table::from_seats` for Stud and Razz | Still gets bet sizes of 0 |

## The fix against the cause

It removes the 16 faults, not causes 1 to 3. Cause 4 is gone for the tie rules: the
EPICs and the code now say the same. Two copies of the showdown logic are
still there. Each new refusal test covers one method. A new game can still miss a
step.

This is the fourth defect with "a refusal changes something", after `DEFECT_053`,
`DEFECT_054` and `DEFECT_055`. `DEFECT_055` already asked for tests that compare the
whole table. `/twice` is the right tool for this.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| A test for each of the 16 faults | The faults | test | done, `97f11099`, `050639af` |
| For each game rule in an EPIC, name the rulebook and the rule number | 4 | doc | open |
| One test that plays a full hand with antes and stacks of 1 to 20 chips, for each `GameType`, and checks the chips | 1 | test | open |
| One table of every `Table` method that can fail, with a bad call for each, and `assert_eq!(before, table)` | 2 | test | open |
| Make `build_eval_for_seat` read its hand from `river_case_eval_for_variant`, so that there is one copy | 1 | code | open |
| Keep the bytes of an old snapshot as a fixture, and restore it in a test | 1 | test | open |
| `/backlog` review items need a failing test before they enter the debt list, or a "not proven" mark | 3 | process | open |

## Not known

- If a real game met any of these faults. Only this repository was searched.
- The exact first commit of faults 8, 9 and 12. The commits above have them. The
  code before them was not searched.
- If the siblings above fail in play. They were read, not run.
