# RCA: a `Five` and a `SortedHeadsUp` load with impossible cards

**Defect:** [DEFECT_077](DEFECT_077_card_sweep.md), faults 8 (`Five`) and 9 (`SortedHeadsUp`). Faults 1 to 7 are in [RCA_077](RCA_077_card_sweep.md).  
**Date:** 2026-12-31  
**Fixed by:** `20b784d7` 0.28.4: refuse a broken range and a repeated card on load (fault 8), and `7e19ba20` 0.28.4: refuse an impossible matchup on load (fault 9). Both `0.28.4`, on `fix/casino-sweep`, not tagged  
**Introduced by:** `920620a6` added winnings, 2026-03-21 (8), and `f4888728` Added SortedHeadsUp, 2023-07-17 (9)  
**Lived:** fault 8: 285 days, in releases `v0.0.19` to `v0.28.1`. Fault 9: 1,263 days, in releases `v0.0.11` to `v0.28.1`  
**Found by:** the search for the same fault in RCA_074 and RCA_077 (8), and in this RCA (9)  
**Cause check:** confirmed by run. Each new test failed before its fix

## Root cause

1. **`derive(Deserialize)` makes a second way to build a value, and that way has no
   rules.** It was added to `Five` so that another type could be saved. Nobody had to
   decide what a bad hand should do.
2. **The list of rules for `Five` does not say that its cards are all different.** So
   no test was asked for. `SortedHeadsUp` had a rule, `INV-37`, but it names only
   `new`. So its test covers only `new`.

## What happened

A `Five` in JSON with `A♠` twice loaded with no error. It then showed as four cards,
`A♠ K♠ Q♠ J♠`. The harm is small: `hand_rank_value` calls `is_dealt()`, which refuses
a repeated card, so the hand gets no rank. No code in this repository loads a `Five`
by itself. `Eval` holds one, and is loaded with it.

A `SortedHeadsUp` loaded with the lower hand first, or with one card in both hands.
In the wrong order it is not equal to the same matchup from `new`, so a lookup misses
it. This type is loaded from CSV files. All 21 matchup files in `data/csv` were loaded
with the fix, and no row was refused. So no shipped data was wrong.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2022-05-19 | `2bc2a941` | `Five` is added. It cannot be loaded |
| 2023-07-17 | `f4888728` | `SortedHeadsUp` is added, with `derive(Deserialize)` from the first day |
| 2023-08-13 | `3fd822e1` | `SortedHeadsUp::read_csv` loads matchup files |
| 2026-03-21 | `920620a6` | Winnings hold an `Eval`, and an `Eval` holds a `Five`. All get `derive(Serialize, Deserialize)` |
| 2026-08-30 | `cf5f50f7` | EPIC-88: `Card` refuses bad text. A repeated card is good text, so `Five` does not change |
| 2026-10-28 | `178397c6` | EPIC-124 lists the rules of each type. `Five` gets "five slots" and "ranked only when dealt". `SortedHeadsUp` gets `INV-37`: "`new` puts the higher `Two` first" |
| 2026-12-31 | `e8117676` | `Two` refuses a bad hand on load. `Five` is not checked |
| 2026-12-31 | `20b784d7` | Fault 8 fixed |
| 2026-12-31 | `7e19ba20` | Fault 9 fixed |

## Why it was made

1. Why did it load? The derive reads five cards and stops. Each card is good.
2. Why a derive? `920620a6` needed to save `Winnings`. That needs `Eval`, and so
   `Five`. The derive was the price of the compile, in five files at once.
3. Why did nobody add a check? `Five` has other ways in that do not check, such as
   `From<[Card; 5]>`. A `Five` may hold blanks, and a repeated card only means
   "not dealt". No doc says that it is an error.
4. Why was `Two` right and `Five` not? `INV-25` says that `Two::new` "rejects blanks
   and duplicates". `Five` has no such line.

**`SortedHeadsUp` (9).**

1. Why did a wrong order load? The order is set in `new`. The derive fills the two
   fields and does not call `new`.
2. Why did nobody see the gap? The program writes these files itself, from values
   that `new` made. So every file it reads is in order.
3. Why did one card in both hands load? No way in checks that, except text.
   `from_str` drops the repeated card, then has too few cards. No doc gives the rule.

Origin kind: 8 never specified. 9 written wrong for the order, and never specified for
the shared card.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| Tests of `Five` | Parsing, ranking, sorting | None loads a `Five` from JSON |
| `hand_rank_value__a_blank_slot_gets_no_rank` | No rank for a hand that is not dealt | The guard works, so it hides the bad hand |
| The invariant ledger | Each listed rule has a test | The rule was not listed |
| The 2026-10-17 review | It listed `Two` | It did not list `Five` |
| The test of `INV-37` (9) | `new` puts two hands in order | It does not load one |
| `distinct_from_csv_has_every_matchup_once` (9) | Each row of the shipped file is in order, and none is missing | It checks the data, not the loader. A good file passes |
| The 2026-10-17 review (9) | It said that `read_csv` cannot find a corrupt hand | That was the fault of `Two`. It did not look at the order |
| The fix of `Two` | `Two` only | Its defect doc did not look for other card types |

## Contributing factors

- `Five::from_str` drops a repeated card before it counts, so text input was safe. That
  made the type look safe.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `SortedHeadsUp`, loading | Found by a run in this RCA. Now fault 9, fixed |
| `SortedHeadsUp::new`, and `TryFrom` for two `Two` | **Live, by reading.** They accept one card in both hands. `new` cannot return an error |
| `SortedHeadsUp::try_from(&HUPResult)` | By reading. A bad hand becomes two blanks |
| `Two`, `Card`, `BetSize`, `ActionFrequencies`, `Percentage` | Safe. Each checks on load |
| `Three`, `Four`, `Six`, `Seven` | Safe. They cannot be loaded |
| `Bard` | Takes any number. By reading. Bits that are not a card are not refused |
| `TableState` | Not checked. It holds the cards of all seats |

## The fix against the cause

It removes these two faults only. The derive is still the easy way, and nothing warns when it
skips a rule. `SortedHeadsUp` showed that.

`Card`, `Two`, `BetSize`, `ActionFrequencies`, `SortedHeadsUp` and the ranges in
[RCA_076](RCA_076_broken_range_loads.md) had the same fault.
`/twice` is the right tool for this.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| `deserialize__repeated_card_is_an_error` | The fault | test | done, `20b784d7` |
| `deserialize__impossible_matchup_is_an_error` | The fault | test | done, `7e19ba20` |
| The `Five` doc says that `Deserialize` refuses the same card twice | 2 | doc | done, `20b784d7` |
| Make `SortedHeadsUp` load through a check: the right order, and four different cards | 1 | code | done, `7e19ba20` |
| A script in `make lint` that lists each type with an `INV-` line and a plain `derive(Deserialize)`, and fails if it is not on an allowed list | 1 | lint | open |
| Give the load rules of `Five` and `SortedHeadsUp` `INV-` numbers, so that the ledger needs a test for each | 2 | doc | open |

## Not known

- If a program outside this repository loads a `Five` or an `Eval`. Not searched.
- If a matchup file outside this repository has a wrong row. Not searched.
- If `TableState` refuses a card that is in two seats. It was not tested.
