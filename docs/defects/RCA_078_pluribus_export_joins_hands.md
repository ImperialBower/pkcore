# RCA: the Pluribus export joins all the hands of a table

**Defect:** [DEFECT_078](DEFECT_078_pluribus_export_joins_hands.md)  
**Date:** 2027-01-01  
**Fixed by:** `d3a57569` fix: export only the latest hand to Pluribus (`0.30.0`, not tagged)  
**Introduced by:** `8993f780` Epic 87 Unumable (#132), 2026-08-29  
**Lived:** 125 days, in releases `v0.10.0` to `v0.29.1`  
**Found by:** automated review, 2026-12-19, by reading. Three of the four faults were found during the fix  
**Cause check:** confirmed by run. Five of the six new tests fail on `d3a57569^`. The sixth passed there by mistake. With its seed changed, it fails there too

## Root cause

1. **The test for a live table did not use a live table.** EPIC-87 asked for a hand
   that "never came from a log". The test used a hand from a log, and the item was
   ticked. So every export test had one hand, the button on the last seat, and
   10,000 chips each.
2. **Nothing says that `Table::event_log` holds every hand.** The field has no doc
   comment, and there is no method that gives the log of one hand. Each reader must
   know it and split the log itself.

## What happened

A live six-seat table was exported with `Pluribus::try_from(&Table)`. After a second
hand, the export gave `TooManyCards`. After the first hand, it could put names, cards
and winnings in the wrong order, with no error. An aborted hand came out as a real
one. Replayed Pluribus logs were right.

## Timeline

| Date | Commit | Event |
|---|---|---|
| 2026-08-19 | `1f49da32` | `HandAborted` is added to the log |
| 2026-08-29 | `8993f780` | The export is written. `NewHand`, `ResetTable` and `HandAborted` are skipped by name |
| 2026-12-19 | `e673ec6c` | `PokerSession` logs `NewHand`, so its hands have a clear start |
| 2026-12-19 | `a8cd4777` | The review puts the fault in the debt list, confidence 72% |
| 2026-12-24 | — | [DEFECT_060](DEFECT_060_act_posts_blinds_only_once.md): the same class, in `have_posted_blinds` |
| 2027-01-01 | `d3a57569` | Fixed |

## Why it was made

1. Why did a second hand break the export? Because `Harvest::from` read the full log
   and never started again (`src/analysis/nubibus.rs:509` at `d3a57569^`).
2. Why did it not start again? The code lists `NewHand` and `ResetTable` under
   "the format cannot express any of these". That is true of the format. But these
   events also say where a hand starts, and the design does not. Its table says
   "everything else: *(nothing)*" (`EPIC-87`, the `TableAction` mapping).
3. Why did the design miss it? It calls the log the "source of truth" and does not
   say that it holds the whole session. The field does not say so either
   (`src/casino/table.rs:121`).
4. Why the wrong seat order and winnings? The importer puts the button on the last
   seat and gives each seat 10,000 chips. The export took both as facts about every
   table. EPIC-87 told it to read the seat convention from the importer.

The seat rule was known. EPIC-87 and a test comment both say that the small blind
comes first. No code checked it.

Origin kind: written wrong.

## Why nothing caught it

| Guard | What it checked then | Why it missed |
|---|---|---|
| `dealt_hand_exports_and_reimports` | A hand "that never came from a log", by its comment | It starts with `Pluribus::from_str(CUMULATIVE)`, which is a log line |
| `six_max_only_is_enforced` | Two seats, and PLO, are refused. The comment names the seat order | It does not check the seat order |
| `pluribus__corpus_replays_and_re_exports` | 10,000 real hands | Each hand gets a new table from the importer |
| Re-import in the tests | The line reads back to the same line | A line with its players in the wrong order also reads back the same |
| The match with no `_` arm | Each event is named | It proves that an event was listed, not that it was handled right |

## Contributing factors

- The corpus test is large and passes. It looks like proof for every table.
- The export and the import share the same assumptions, so a round trip cannot see
  them.
- The debt note named one fault of four. The review read the code and ran nothing.

## Same fault in other places

| Where I looked | Result |
|---|---|
| `Streets::from_event_log` (`src/hand_history.rs:2186`) | **Same fault, confirmed by run.** Fixed in `0.30.0` ([DEFECT_079](DEFECT_079_streets_join_hands.md)). One hand gives 8 preflop actions. The log of two hands gives 16, in one hand. Its doc does not ask for one hand |
| `pkdealer`, `bowery` | Right. Each keeps its own index of where the hand starts (`hand_event_log_start`, `log_from`) |
| `HandHistory::from_table_state` | Its doc asks for a "per-hand slice". Since `0.30.0` a full log gives the right streets |
| `Table::have_posted_blinds`, `next_big_blind` | Right. They split the log (DEFECT_060, DEFECT_068) |
| `Table::event_count` | Counts the whole session. By reading, its doc fits |
| `Table::commentary_last_player_action` | Can name an action from the last hand before anyone acts in this one. By reading, its doc allows it |

## The fix against the cause

The first fix removed these faults only. Cause 1 is smaller: the new tests play live hands with
`PokerSession`. Cause 2 is smaller since DEFECT_079: the export and `Streets` share
one way to split the log. `have_posted_blinds` and `next_big_blind` have their own. `pkdealer` and
`bowery` each have one more.

## Prevention

| Action | Cause it stops | Kind | Status |
|---|---|---|---|
| Export tests that play live hands | 1 | test | done, `d3a57569` |
| Use another seed in `export__the_hand_after_an_aborted_hand`. Both hands had the same cards, so the old code passed | 1 | test | done in `0.30.0` |
| One function that gives the log of the latest hand, `TableAction::latest_hand` | 2 | code | done in `0.30.0`, inside the crate |
| Make it public, so that `pkdealer` and `bowery` need no index of their own | 2 | API | open |
| A doc comment on `Table::event_log`: it holds every hand | 2 | doc | done in `0.30.0` |
| `Streets::from_event_log` gives the latest hand | 2 | code | done in `0.30.0`, DEFECT_079 |

This class has come back: DEFECT_060, and now DEFECT_078. Use `/twice` for a check
that runs by itself.

## Not known

- If anyone exported a live table. None of the checked-out consumer repositories
  calls `Pluribus::try_from` on a table. Code outside them was not searched.
- Why the "never came from a log" item was ticked. The commit does not say.
