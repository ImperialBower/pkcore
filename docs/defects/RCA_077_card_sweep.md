# RCA: seven faults in the card kernel

**Defect:** [DEFECT_077](DEFECT_077_card_sweep.md). It holds seven faults. This RCA looks for the causes they share.  
**Date:** 2026-12-31  
**Fixed by:** `e8117676` 0.28.4: fix 31 solver, odds, bot and card faults (`0.28.4`, on `fix/casino-sweep`, not tagged)  
**Introduced by:** seven commits, see [Timeline](#timeline)  
**Lived:** 406 to 1,257 days. All are in `v0.28.1`, the latest release  
**Found by:** automated review, 2026-10-17  
**Cause check:** confirmed by run. The eight new tests failed on the old code

## Root cause

1. **A fault was fixed where it was found, not in the places with the same code.**
   The two worst faults were fixed for a neighbor months before.
2. **Small public helpers have no caller and only an example as a test.** The example
   shows the good case.

## What happened

A damaged hand in a file loaded as two blank cards, with no error. A hand with the
same card twice got a Razz rank; five of those cards make the best Razz hand. The
others are helpers that gave a wrong answer or stopped the program. No report from a
user was found.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2023-07-23 | `be778c11` | `Two` loads a bad hand as two blanks (1) |
| 2023-12-02 | `635cfeac` | `UNIQUE_PER_CARD_2_CARD_HANDS = 198` (5) |
| 2025-07-05 | `7514c1f3` | `{bits:13}` (6) |
| 2025-07-15 | `232f82c3` | `razz_hand_rank_and_hand` with no check (2) |
| 2025-10-31 | `ced3840a` | `are_unique` and `as_chunks` (3, 7) |
| 2025-10-31 | `a4ae57ba` | `Boxes::blanks`. An empty slot is now normal (3) |
| 2025-11-20 | `6f9f261b` | `box_up_horizontal` (4) |
| 2026-08-30 | `cf5f50f7` | EPIC-88: **the same fault as 1 is fixed in `Card`**, not in `Two` |
| 2026-10-19 | `f39f5d77` | All are in the debt list |
| 2026-10-28 | `178397c6` | DEFECT_048: **the same fault as 2 is fixed in the high-hand functions**, not in the Razz ones |
| 2026-12-31 | `e8117676` | Fixed |

## Why it was made

**The damaged hand (1).**

1. Why two blanks? The loader ended in `Err(_) => Ok([Card::BLANK, Card::BLANK])`.
2. Why was it still there? `EPIC-88` found this shape in `Card`: "`Card`'s
   deserializer swallows errors". It needed `Card` for snapshots, and fixed `Card`.
   Its text does not name `Two`.

**The Razz rank (2).**

1. Why did it rank a repeated card? It did not call `is_dealt()`.
2. Why not? DEFECT_048 added that call to `hand_rank_value` and
   `hand_rank_value_and_hand` in the same two files. The Razz function is next to
   them. The defect doc names only the two.
3. Why did the rule not reach it? `INV-31` and `INV-33` say "ranked only when dealt".
   Each is tied to a test of the high-hand function only.

**The count (5).** The line is a copy of the one for a rank, with the same comment:
`6 + (16 x 12) = 198`. Only the name is different.

**Empty slots (3).** `are_unique` compares a count with no blanks to a count with
blanks. Later on the same day, blanks became normal.

**The rest (4, 6, 7).** Written wrong. In fault 4 the doc promised an error and the
code dropped the result with `let _ =`.

Origin kind: 3 made wrong later, by `a4ae57ba`; all others written wrong.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| Tests of `Two` | Parsing | No test loads a `Two`. The debt list said so |
| `hand_rank_value__a_blank_slot_gets_no_rank` | High hands | Razz is not in it |
| The invariant ledger | Each rule has a test | One test is enough for it, even if two functions must obey |
| The `are_unique` example | Full boxes | No empty slot |
| The `box_up_horizontal` example | 12 cards in boxes of 2 | No card is left over |
| `src/lib.rs` constants | Nothing. A `TODO` asks for a check of the numbers | Nobody wrote it |
| `rank_bit_flags_pretty_format` | Nothing | No test and no caller |

## Contributing factors

- Most of these helpers have no caller in `src`, so no other test could show the fault.
- The debt list had each item for 73 days. It gave no order.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `Five` | **Fixed after this RCA**, as fault 8. Found by a run. Five cards with `A♠` twice loaded with no error. `Three`, `Four`, `Six` and `Seven` cannot be loaded, so they are safe |
| `BoxedCards::from_str` | Turns a bad card into an empty slot. Known, in the debt list |
| `HUPResult` and `SortedHeadsUp` suit shifts | An error becomes a default value (`src/analysis/store/db/hup.rs:608`, `:661`, `:668`). By reading. Likely cannot happen with a real hand |
| `POSSIBLE_UNIQUE_HOLDEM_HUP_MATCHUPS` | Counts each matchup twice. Known, needs a decision |
| The other counts in `src/lib.rs` | `UNIQUE_NON_POCKET_PAIRS` has the copied comment `13 x 6 = 78`. Its value, 1,248, is right |

## The fix against the cause

It removes the seven faults, not the causes. Cause 1 showed again in this same fix:
`Two` was right, and `Five` still loaded a hand with a repeated card. This RCA found it.

This is at least the third time for "fixed here, not in the copy": `EPIC-88`, then
`DEFECT_048`, and the two copies of the showdown code in
[RCA_073](RCA_073_table_engine_sweep.md). `/twice` is the right tool for this.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| A test for each of the seven faults | The faults | test | done, `e8117676` |
| One test that gives a bad value to every card type that can be loaded: `Card`, `Two`, `Five`, `Bard` | 1 | test | open |
| One test that gives a blank and a repeated card to every `HandRanker` function of `Five`, `Six` and `Seven` | 1 | test | open |
| A "same fault in other places" section in the `/defect-report` template | 1 | process | open |
| A test that counts hands for each constant in `src/lib.rs` | 2 | test | open |
| Remove public helpers with no caller, or mark them deprecated | 2 | code | open |

## Not known

- If a real file ever held a damaged `Two`. Only this repository was searched.
- If another repository uses `UNIQUE_PER_CARD_2_CARD_HANDS`. Not searched.
